#!/usr/bin/env python3
"""Ask a running server for every address the old API answered. GET only.

    python3 -I -B script/check_old_addresses.py --base <url> [--host <name>] [--old]

The addresses and their answers are in script/qr-baseline.json. By default the
server is this one, and each must answer as agreed (docs/domain.md, "Permanent
addresses"). With --old it is the old API, and each must answer as recorded:
what a rollback has to bring back. --host sends another Host header, to ask a
server before its name points at it.

A line per address that fails. Exit code: 0 all pass; 1 some do not; 2 it
could not be tried.
"""

import argparse
import importlib.util
import json
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
# Under `-I` the script's folder is not searched for imports.
spec = importlib.util.spec_from_file_location("import_old_data", HERE / "import_old_data.py")
old_data = importlib.util.module_from_spec(spec)
spec.loader.exec_module(old_data)

AT_ONCE = 4
# Everything, waits included, and one request.
DEADLINE, TIMEOUT = 50, 10
ASSETLINKS = "/.well-known/assetlinks.json"


class Wrong(Exception):
    pass


def expect(what, found, expected):
    if found != expected:
        raise Wrong(f"{what} is {old_data.shown(found)}, expected {old_data.shown(expected)}")


class Asking:
    def __init__(self, server, clock=time.monotonic, sleep=time.sleep):
        self.server, self.clock, self.sleep = server, clock, sleep
        self.deadline = clock() + DEADLINE

    def get(self, path):
        """(status, headers, body), waiting on a 429 while there is time."""
        while True:
            if self.clock() >= self.deadline:
                raise Wrong(f"not asked: the {DEADLINE} s for the whole check ran out")
            status, headers, body = self.server.send("GET", path)
            if status != 429:
                return status, headers, body
            wait = old_data.retry_after(headers)
            if self.clock() + wait >= self.deadline:
                raise Wrong(f"429, and waiting {wait} s would pass the {DEADLINE} s of the whole check")
            self.sleep(wait)

    def document(self, path):
        status, _, body = self.get(path)
        expect(f"status of {path}", status, 200)
        document = old_data.parsed(body)
        if not isinstance(document, dict) or "data" not in document:
            raise Wrong(f"{path} is not a JSON:API document")
        return document

    def redirect(self, path, to):
        status, headers, _ = self.get(path)
        expect("status", status, 307)
        expect("Location", headers.get("location"), to)


def title_or_name(attributes):
    return attributes["title"] if "title" in attributes else attributes["name"]


def check_agreed(asking, answer):
    """One recorded address against what this server has to answer."""
    path, recorded = answer["path"], answer["json"]
    if path in ("/videos", "/links"):
        expect("status", asking.get(path)[0], 404)
    elif path.startswith("/siempre-abierto/"):
        status, headers, _ = asking.get(path)
        expect("status", status, answer["status"])
        expect("Location", headers.get("location"), answer["location"])
    elif path == ASSETLINKS:
        status, headers, body = asking.get(path)
        expect("status", status, 200)
        expect("Content-Type", headers.get("content-type", "").split(";")[0].strip(), "application/json")
        expect("JSON", old_data.parsed(body), recorded)
    elif path in ("/video", "/link"):
        collection = "videos" if path == "/video" else "links"
        asking.redirect(path, f"/api/{collection}")
        found, page = {}, f"/api/{collection}"
        while page:
            document = asking.document(page)
            found.update({item["id"]: title_or_name(item["attributes"]) for item in document["data"]})
            page = document["links"]["next"]
        identify = old_data.video_id if path == "/video" else old_data.link_id
        for old in recorded:
            expected = title_or_name(old).strip()
            expect(f"{identify(old)} in the list", found.get(identify(old)), expected)
    elif path.startswith(("/video/", "/link/")):
        is_video = path.startswith("/video/")
        item_id = old_data.video_id(recorded) if is_video else old_data.link_id(recorded)
        location = f"/api/{'videos' if is_video else 'links'}/{item_id}"
        asking.redirect(path, location)
        data = asking.document(location)["data"]
        expect("id", data.get("id"), item_id)
        expect("title or name", title_or_name(data["attributes"]), title_or_name(recorded).strip())
    else:
        raise Wrong("nothing was agreed about this address")


def check_old(asking, answer):
    """One recorded address against the old API's own answer."""
    status, headers, body = asking.get(answer["path"])
    expect("status", status, answer["status"])
    expect("Location", headers.get("location"), answer["location"])
    if answer["status"] == 200:
        expect("Content-Type", headers.get("content-type"), answer["contentType"])
        found = old_data.parsed(body)
        if found != answer["json"]:
            raise Wrong("JSON: " + "; ".join(old_data.differences(answer["json"], found)[:3] or ["has more than recorded"]))


def check(asking, answers, old=False):
    """One line for every address that fails, in the baseline's order."""
    one = check_old if old else check_agreed

    def failure(answer):
        try:
            one(asking, answer)
        except (Wrong, old_data.Failure) as wrong:
            return f"FAIL {answer['path']}: {wrong}"
        except (KeyError, TypeError, AttributeError) as error:
            return f"FAIL {answer['path']}: the answer is not as expected ({type(error).__name__}: {error})"
        return None

    with ThreadPoolExecutor(max_workers=AT_ONCE) as pool:
        return [line for line in pool.map(failure, answers) if line]


def main(argv=None, server=old_data.Server):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--base", required=True, metavar="URL", help="the server to ask")
    parser.add_argument("--host", metavar="NAME", help="send this Host header")
    parser.add_argument("--old", action="store_true", help="expect the old API's behaviour, as recorded")
    args = parser.parse_args(argv)
    try:
        asking = Asking(server(args.base, host=args.host, timeout=TIMEOUT))
        answers = json.loads(old_data.BASELINE.read_text("utf-8"))["answers"]
    except (old_data.Failure, OSError, ValueError, KeyError) as failure:
        print(f"error: {failure}", file=sys.stderr)
        return 2
    started = time.monotonic()
    failures = check(asking, answers, args.old)
    for line in failures:
        print(line)
    behaviour = "the old API's recorded behaviour" if args.old else "what was agreed"
    print(f"{len(answers) - len(failures)} of {len(answers)} addresses answer {behaviour} "
          f"({time.monotonic() - started:.1f} s, {args.base}{f', Host {args.host}' if args.host else ''})")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
