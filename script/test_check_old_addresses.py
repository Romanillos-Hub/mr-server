#!/usr/bin/env python3
"""Offline tests of script/check_old_addresses.py: a fake old and new server.

Run: python3 -I -B script/test_check_old_addresses.py
"""

import contextlib
import importlib.util
import io
import json
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("check_old_addresses", HERE / "check_old_addresses.py")
co = importlib.util.module_from_spec(spec)
spec.loader.exec_module(co)
old_data = co.old_data

ANSWERS = json.loads(old_data.BASELINE.read_text("utf-8"))["answers"]
VIDEOS, LINKS = old_data.recorded()


def document(data, **more):
    return 200, {"content-type": "application/vnd.api+json"}, json.dumps({"data": data, **more}).encode()


def old_server():
    """path -> answer, as recorded."""
    answers = {}
    for answer in ANSWERS:
        headers = {"content-type": answer["contentType"]}
        if answer["location"]:
            headers["location"] = answer["location"]
        body = b"" if answer["json"] is None else json.dumps(answer["json"]).encode()
        answers[answer["path"]] = (answer["status"], headers, body)
    return answers


def new_server():
    """path -> answer, as agreed, with the lists two items a page."""
    answers = old_server()
    for collection, old_path, items in (("videos", "/video", VIDEOS), ("links", "/link", LINKS)):
        resources = []
        for item_id, old in zip([i for c, i, _ in old_data.items_of(VIDEOS, LINKS) if c == collection], items):
            key = "title" if collection == "videos" else "name"
            resources.append({"id": item_id, "attributes": {key: old[key]}})
        path = f"/api/{collection}"
        for start in range(0, len(resources), 2):
            here = f"{path}?page={start}" if start else path
            more = f"{path}?page={start + 2}" if start + 2 < len(resources) else None
            answers[here] = document(resources[start:start + 2], links={"next": more})
        for resource in resources:
            answers[f"{path}/{resource['id']}"] = document(resource)
        answers[old_path] = (307, {"location": path}, b"")
        for old, resource in zip(items, resources):
            for name in (old["id"], old.get("qr")):
                if name and f"{old_path}/{name}" in answers:
                    answers[f"{old_path}/{name}"] = (307, {"location": f"{path}/{resource['id']}"}, b"")
    return answers


class Fake:
    def __init__(self, answers):
        self.answers, self.asked, self.host = answers, [], None

    def __call__(self, url, host=None, timeout=30):
        self.host = host
        return self

    def send(self, method, path, headers=None, body=None):
        assert method == "GET", "only GET"
        self.asked.append(path)
        return self.answers.get(path, (404, {}, b""))


def run(answers, *args):
    out = io.StringIO()
    server = Fake(answers)
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
        code = co.main(["--base", "http://localhost:9", *args], server=server)
    return code, out.getvalue(), server


def failed(said):
    return [line.split(":")[0].removeprefix("FAIL ") for line in said.splitlines() if line.startswith("FAIL ")]


class Addresses(unittest.TestCase):
    def test_all_thirty_five_pass_as_agreed(self):
        code, said, server = run(new_server())
        self.assertEqual(code, 0, said)
        self.assertIn("35 of 35", said)
        self.assertEqual({a["path"] for a in ANSWERS} - set(server.asked), set())

    def test_the_old_behaviour(self):
        code, said, _ = run(old_server(), "--old")
        self.assertEqual(code, 0, said)
        self.assertIn("35 of 35", said)
        self.assertEqual(run(new_server(), "--old")[0], 1)
        self.assertEqual(run(old_server())[0], 1)

    def test_a_deleted_video_fails_by_every_way_to_it(self):
        answers = new_server()
        gone = VIDEOS[1]
        item = f"/api/videos/{old_data.video_id(gone)}"
        del answers[item]
        status, headers, body = answers["/api/videos"]
        page = json.loads(body)
        page["data"] = [r for r in page["data"] if r["id"] != old_data.video_id(gone)]
        answers["/api/videos"] = (status, headers, json.dumps(page).encode())
        code, said, _ = run(answers)
        self.assertEqual(code, 1)
        self.assertEqual(failed(said), ["/video", f"/video/{gone['id']}", f"/video/{gone['qr']}"])

    def test_each_kind_of_difference(self):
        panel = f"/siempre-abierto/video/qr/{VIDEOS[0]['qr']}"
        link = f"/link/{LINKS[0]['id']}"
        for path, answer in (
            (panel, (307, {"location": "https://blog.romanillos.net/museo"}, b"")),
            ("/siempre-abierto/video/qr/unknown-code", (302, {"location": "https://blog.romanillos.net"}, b"")),
            ("/.well-known/assetlinks.json", (200, {"content-type": "application/json"}, b"[]")),
            ("/links", (200, {}, b"<html>")),
            (link, (301, {"location": f"/api/links/{old_data.link_id(LINKS[0])}"}, b"")),
        ):
            code, said, _ = run({**new_server(), path: answer})
            self.assertEqual((code, failed(said)), (1, [path]), said)
        renamed = new_server()
        renamed[f"/api/links/{old_data.link_id(LINKS[0])}"] = document(
            {"id": old_data.link_id(LINKS[0]), "attributes": {"name": "Otro"}})
        self.assertEqual(failed(run(renamed)[1]), [link])

    def test_the_host_header_is_passed_on(self):
        _, said, server = run(new_server(), "--host", "api.romanillos.net")
        self.assertEqual(server.host, "api.romanillos.net")
        self.assertIn("Host api.romanillos.net", said)

    def test_429_is_waited_for_within_the_deadline(self):
        now, waited = [0.0], []

        def sleep(seconds):
            waited.append(seconds)
            now[0] += seconds

        class Limited:
            def __init__(self, waits):
                self.waits = waits

            def send(self, method, path):
                if self.waits:
                    return 429, {"retry-after": str(self.waits.pop(0))}, b""
                return 200, {}, b""

        asking = co.Asking(Limited([2, 3]), clock=lambda: now[0], sleep=sleep)
        self.assertEqual(asking.get("/x")[0], 200)
        self.assertEqual(waited, [2, 3])
        with self.assertRaises(co.Wrong):
            co.Asking(Limited([60]), clock=lambda: now[0], sleep=sleep).get("/x")

    def test_a_server_that_does_not_answer(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = co.main(["--base", "http://127.0.0.1:1"])
        self.assertEqual(code, 1)
        self.assertIn("0 of 35", out.getvalue())


if __name__ == "__main__":
    unittest.main()
