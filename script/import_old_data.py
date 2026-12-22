#!/usr/bin/env python3
"""Bring the videos and links of the old API into this server, through its own API.

    python3 -I -B script/import_old_data.py --to <url> [--from <old API url>]
                                            [--dry-run]
                                            [--overwrite [--overwrite-qr-codes]]

Reads script/qr-baseline.json (the old API's answers of its last day), or the
old API itself with --from: GET only. The admin signs in with
IMPORT_ADMIN_EMAIL and IMPORT_ADMIN_PASSWORD, never with arguments.

Safe to run again: what is there and equal is left alone, what differs is
reported and only written with --overwrite, and nothing is ever deleted. Not
even --overwrite touches the `qrCode` of a video that is there: a panel with it
may be on a wall. It stays reported, and --overwrite-qr-codes writes it too. The
ids come from the old ones, so two runs cannot make two of anything. At the end
every item is read back and compared, field by field.

Exit code: 0 the server says what the old data says; 1 it does not; 2 it could
not be tried.
"""

import argparse
import http.client
import json
import os
import ssl
import sys
import time
import uuid
from pathlib import Path
from urllib.parse import urlencode, urlsplit

BASELINE = Path(__file__).resolve().parent / "qr-baseline.json"
# Part of the formula of the ids, wherever the old or the new server is.
OLD_API = "https://api.romanillos.net"
MEDIA_TYPE = "application/vnd.api+json"
# shortuuid's default alphabet (crates/common/src/prefixed_id.rs).
ALPHABET = "23456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
LOCAL_HOSTS = ("localhost", "127.0.0.1", "::1")
EMAIL_VARIABLE, PASSWORD_VARIABLE = "IMPORT_ADMIN_EMAIL", "IMPORT_ADMIN_PASSWORD"
# How many times a 429 is waited for, and the longest single wait.
RATE_LIMIT_TRIES, LONGEST_WAIT = 20, 120


class Failure(Exception):
    """Something that stops the run, said in one line."""


def shortuuid(value):
    number, short = value.int, ""
    for _ in range(22):
        number, place = divmod(number, len(ALPHABET))
        short = ALPHABET[place] + short
    return short


def new_id(prefix, collection, old_id):
    """The id this server's redirect from the old address looks for."""
    hexadecimal = "0123456789abcdefABCDEF"
    if not (isinstance(old_id, str) and len(old_id) == 24 and all(c in hexadecimal for c in old_id)):
        raise Failure(f"not an old id: {old_id!r}")
    made = uuid.uuid5(uuid.NAMESPACE_URL, f"{OLD_API}/{collection}/{old_id.lower()}")
    return f"{prefix}_{shortuuid(made)}"


def video_id(old):
    return new_id("vid", "video", old["id"])


def link_id(old):
    return new_id("link", "link", old["id"])


def text(value):
    """The server trims every text, so what it will say is trimmed."""
    return value.strip() if isinstance(value, str) else value


def link_attributes(old):
    """What the old API said about a link, in this one's words."""
    description = old.get("description")
    if isinstance(description, str):
        # A backslash and an `n` where a line ends.
        description = description.replace("\\n", "\n").strip() or None
    return {
        "kind": text(old["type"]),
        "name": text(old["name"]),
        "icon": text(old["icon"]),
        "href": text(old["href"]),
        "description": description,
    }


def video_attributes(old):
    latitude, longitude = old["latlng"]
    return {
        "title": text(old["title"]),
        "description": old["description"].replace("\\n", "\n").strip(),
        "imageUrl": text(old["image"]),
        "videoUrl": text(old["url"]),
        "position": {"latitude": latitude, "longitude": longitude},
        "downloadUrl": text(old["downloadLink"]),
        "postUrl": text(old["postURL"]),
        "qrCode": text(old.get("qr")) or None,
        # `null` when it had none.
        "videoLinks": [link_attributes(link) for link in old.get("link") or []],
    }


def items_of(videos, links):
    """(collection, id, attributes) of everything, in the old order."""
    try:
        return [("videos", video_id(old), video_attributes(old)) for old in videos] + [
            ("links", link_id(old), link_attributes(old)) for old in links
        ]
    except (KeyError, TypeError, ValueError, AttributeError) as error:
        raise Failure(f"the old data is not as expected: {type(error).__name__}: {error}") from None


def differences(expected, found, path=""):
    """One line for every value that is not the same."""
    if isinstance(expected, dict) and isinstance(found, dict):
        lines = []
        for name in expected:
            where = f"{path}.{name}" if path else name
            if name in found:
                lines += differences(expected[name], found[name], where)
            else:
                lines.append(f"{where}: is missing")
        return lines
    if isinstance(expected, list) and isinstance(found, list):
        if len(expected) != len(found):
            return [f"{path}: {len(found)} on the server, {len(expected)} in the old data"]
        return [line for i, pair in enumerate(zip(expected, found)) for line in differences(*pair, f"{path}[{i}]")]
    return [] if expected == found else [f"{path}: server has {shown(found)}, old data has {shown(expected)}"]


def shown(value):
    written = json.dumps(value, ensure_ascii=False)
    return written if len(written) <= 100 else f"{written[:100]}... ({len(written)} characters)"


class Server:
    """One origin, one request at a time. It follows no redirect, so nothing
    that is sent ever goes anywhere else."""

    def __init__(self, url, host=None, timeout=30):
        try:
            parts = urlsplit(url)
            port = parts.port
        except ValueError:
            raise Failure("that is not an address") from None
        if parts.scheme not in ("http", "https") or not parts.hostname:
            raise Failure("an address must be http://host or https://host")
        if parts.username or parts.password:
            raise Failure("an address must not carry a user or a password")
        if parts.path.strip("/") or parts.query or parts.fragment:
            raise Failure("give the server's address without a path")
        self.scheme, self.hostname, self.port = parts.scheme, parts.hostname, port
        self.host, self.timeout = host, timeout

    def may_be_sent_a_password(self):
        return self.scheme == "https" or self.hostname in LOCAL_HOSTS

    def send(self, method, path, headers=None, body=None):
        """(status, headers with lower-case names, body)."""
        headers = {"User-Agent": "mr-server-script", **(headers or {})}
        if self.host:
            headers["Host"] = self.host
        if self.scheme == "https":
            connection = http.client.HTTPSConnection(
                self.hostname, self.port, timeout=self.timeout, context=ssl.create_default_context())
        else:
            connection = http.client.HTTPConnection(self.hostname, self.port, timeout=self.timeout)
        try:
            connection.request(method, path, body=body, headers=headers)
            response = connection.getresponse()
            return response.status, {k.lower(): v for k, v in response.getheaders()}, response.read()
        except (OSError, http.client.HTTPException) as error:
            raise Failure(f"{method} {path}: no answer from {self.hostname}: {type(error).__name__}: {error}") from None
        finally:
            connection.close()


def retry_after(headers):
    try:
        return max(1, int(headers.get("retry-after", "")))
    except ValueError:
        return 5


def parsed(body):
    try:
        return json.loads(body)
    except ValueError:
        return None


def refusal(document):
    """What an error document says, without repeating anything that was sent."""
    if isinstance(document, dict) and isinstance(document.get("errors"), list):
        said = []
        for error in document["errors"]:
            pointer = (error.get("source") or {}).get("pointer")
            said.append(f"{error.get('code')}" + (f" at {pointer}" if pointer else ""))
        return ", ".join(said)
    if isinstance(document, dict) and isinstance(document.get("error"), str):
        return document["error"]
    return "no error document"


class Api:
    """The server's API, waiting when told to and signing in when needed."""

    def __init__(self, server, email=None, password=None, sleep=time.sleep):
        self.server, self.email, self.password, self.sleep = server, email, password, sleep
        self.token = None

    def patiently(self, method, path, headers=None, body=None):
        for _ in range(RATE_LIMIT_TRIES):
            status, answered, content = self.server.send(method, path, headers, body)
            if status != 429:
                return status, parsed(content)
            wait = retry_after(answered)
            if wait > LONGEST_WAIT:
                break
            print(f"too many requests: waiting {wait} s", file=sys.stderr)
            self.sleep(wait)
        raise Failure(f"{method} {path}: the server keeps answering 429")

    def sign_in(self):
        form = urlencode({"grant_type": "password", "username": self.email, "password": self.password})
        status, document = self.patiently(
            "POST", "/oauth/token", {"Content-Type": "application/x-www-form-urlencoded"}, form)
        token = document.get("access_token") if isinstance(document, dict) else None
        if status != 200 or not token:
            raise Failure(f"could not sign in as the admin: {status} {refusal(document)}")
        self.token = token

    def read(self, collection, item_id):
        """The item's attributes, or None if there is none."""
        path = f"/api/{collection}/{item_id}"
        status, document = self.patiently("GET", path, {"Accept": MEDIA_TYPE})
        if status == 404:
            return None
        try:
            if status == 200:
                return document["data"]["attributes"]
        except (KeyError, TypeError):
            pass
        raise Failure(f"GET {path}: {status} {refusal(document)}")

    def write(self, method, collection, item_id, attributes):
        path = f"/api/{collection}" + (f"/{item_id}" if method == "PATCH" else "")
        body = json.dumps({"data": {"type": collection, "id": item_id, "attributes": attributes}})
        if self.token is None:
            self.sign_in()
        for again in (True, False):
            headers = {"Accept": MEDIA_TYPE, "Content-Type": MEDIA_TYPE, "Authorization": f"Bearer {self.token}"}
            status, document = self.patiently(method, path, headers, body.encode())
            # The token lasts minutes: a run that waited may outlive it.
            if status != 401 or not again:
                break
            self.sign_in()
        if status not in (200, 201):
            raise Failure(f"{method} {path}: {status} {refusal(document)}")


def run(api, items, dry_run=False, overwrite=False, overwrite_qr_codes=False):
    """Returns the process's exit code."""
    added = changed = same = 0
    kept, failed = [], []
    for collection, item_id, attributes in items:
        name = f"{collection}/{item_id} ({attributes.get('title') or attributes.get('name')})"
        try:
            found = api.read(collection, item_id)
            if found is None:
                if not dry_run:
                    api.write("POST", collection, item_id, attributes)
                added += 1
                print(f"{'would add' if dry_run else 'added'}: {name}")
                continue
            # What is written, and what is only reported. An attribute that is
            # not sent stays as it is.
            sent = attributes if overwrite else {}
            if not overwrite_qr_codes:
                sent = {key: value for key, value in sent.items() if key != "qrCode"}
            lines = differences(sent, found)
            left = differences({key: value for key, value in attributes.items() if key not in sent}, found)
            if lines:
                if not dry_run:
                    api.write("PATCH", collection, item_id, sent)
                changed += 1
                print(f"{'would overwrite' if dry_run else 'overwritten'}: {name}")
                print("".join(f"    {line}\n" for line in lines), end="")
            if left:
                kept.append(name)
                print(f"differs, not overwritten: {name}")
                print("".join(f"    {line}\n" for line in left), end="")
            if not lines and not left:
                same += 1
        except Failure as failure:
            failed.append(name)
            print(f"failed: {name}: {failure}", file=sys.stderr)

    verb = "to add" if dry_run else "added"
    print(f"{added} {verb}, {changed} {'to overwrite' if dry_run else 'overwritten'}, "
          f"{same} already equal, {len(kept)} different and left alone, {len(failed)} failed")
    if dry_run:
        print("dry run: nothing was written")
        return 1 if kept or failed else 0

    wrong = 0
    for collection, item_id, attributes in items:
        found = api.read(collection, item_id)
        lines = ["is not there"] if found is None else differences(attributes, found)
        if lines:
            wrong += 1
            print(f"read back: {collection}/{item_id}: " + "; ".join(lines), file=sys.stderr)
    if wrong or failed:
        option = "--overwrite-qr-codes writes the old QR codes" if overwrite else "--overwrite writes the old data"
        print(f"IMPORT NOT COMPLETE: {wrong} of {len(items)} items on the server are not as in the old data"
              + (f" ({option} over them)" if kept else ""), file=sys.stderr)
        return 1
    print(f"read back: all {len(items)} items are as in the old data")
    return 0


def recorded(path=BASELINE):
    """(videos, links) of the baseline."""
    answers = {answer["path"]: answer["json"] for answer in json.loads(Path(path).read_text("utf-8"))["answers"]}
    return answers["/video"], answers["/link"]


def fetched(api, url):
    """(videos, links) of the old API. GET only."""
    lists = []
    for path in ("/video", "/link"):
        status, document = api.patiently("GET", path, {"Accept": "application/json"})
        if status != 200 or not isinstance(document, list) or not document:
            raise Failure(f"GET {url.rstrip('/')}{path}: {status}, and not a list of items")
        lists.append(document)
    return lists


def main(argv=None, environment=os.environ, server=Server):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--to", required=True, metavar="URL", help="the server to write to")
    parser.add_argument("--from", dest="source", metavar="URL", help="the old API, instead of the recorded answers")
    parser.add_argument("--dry-run", action="store_true", help="write nothing")
    parser.add_argument("--overwrite", action="store_true", help="write over items that differ, except their QR codes")
    parser.add_argument("--overwrite-qr-codes", action="store_true",
                        help="with --overwrite: the QR codes too, though printed panels may have the ones that are there")
    args = parser.parse_args(argv)
    if args.overwrite_qr_codes and not args.overwrite:
        parser.error("--overwrite-qr-codes goes with --overwrite")
    try:
        target = server(args.to)
        email = password = None
        if not args.dry_run:
            if not target.may_be_sent_a_password():
                raise Failure("refusing to send the admin's password without https (only localhost may be http)")
            email, password = environment.get(EMAIL_VARIABLE), environment.get(PASSWORD_VARIABLE)
            if not email or not password:
                raise Failure(f"set {EMAIL_VARIABLE} and {PASSWORD_VARIABLE} to the admin's")
        videos, links = fetched(Api(server(args.source)), args.source) if args.source else recorded()
        items = items_of(videos, links)
        print(f"{len(videos)} videos and {len(links)} links from {args.source or BASELINE.name}")
        return run(Api(target, email, password), items, args.dry_run, args.overwrite, args.overwrite_qr_codes)
    except Failure as failure:
        print(f"error: {failure}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    # So that what goes to each stream stays in order when both are kept.
    sys.stdout.reconfigure(line_buffering=True)
    sys.exit(main())
