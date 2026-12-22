#!/usr/bin/env python3
"""Offline tests of script/import_old_data.py: a fake server in memory.

Run: python3 -I -B script/test_import_old_data.py
"""

import contextlib
import copy
import importlib.util
import io
import json
import sys
import unittest
from pathlib import Path
from urllib.parse import parse_qs

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("import_old_data", HERE / "import_old_data.py")
im = importlib.util.module_from_spec(spec)
sys.modules["import_old_data"] = im
spec.loader.exec_module(im)

PASSWORD = "a-password-nobody-may-see"
TOKEN = "a-token-nobody-may-see"
ENV = {"IMPORT_ADMIN_EMAIL": "admin@example.org", "IMPORT_ADMIN_PASSWORD": PASSWORD}
VIDEOS, LINKS = im.recorded()


class FakeServer:
    """Just enough of the API; records every call."""

    def __init__(self):
        self.calls, self.items, self.logins = [], {}, 0
        # Paths that answer 429 once, and how many writes each token allows.
        self.limited, self.writes_per_token, self.writes = {}, None, 0
        self.old = None

    def __call__(self, url, host=None, timeout=30):
        real = im.Server(url, host, timeout)
        server = FakeHandle(self, url)
        server.may_be_sent_a_password = real.may_be_sent_a_password
        return server

    def send(self, url, method, path, headers, body):
        headers = headers or {}
        self.calls.append((url, method, path))
        if (method, path) in self.limited:
            return 429, {"retry-after": str(self.limited.pop((method, path)))}, b""
        if self.old is not None and url == "https://api.romanillos.net":
            assert method == "GET", "the old API is only read"
            return 200, {}, json.dumps(self.old[path]).encode()
        if path == "/oauth/token":
            form = parse_qs(body)
            if form["password"] != [PASSWORD]:
                return 400, {}, b'{"error":"invalid_grant"}'
            self.logins += 1
            self.writes = 0
            return 200, {}, json.dumps({"access_token": f"{TOKEN}-{self.logins}"}).encode()
        _, _, collection, *rest = path.split("/")
        if method == "GET":
            if rest[0] not in self.items:
                return 404, {}, b'{"errors":[{"code":"not-found"}]}'
            return 200, {}, json.dumps({"data": {"id": rest[0], "attributes": self.items[rest[0]]}}).encode()
        assert headers["Content-Type"] == "application/vnd.api+json"
        expired = self.writes_per_token is not None and self.writes >= self.writes_per_token
        if headers["Authorization"] != f"Bearer {TOKEN}-{self.logins}" or expired:
            return 401, {}, b'{"errors":[{"code":"unauthenticated"}]}'
        self.writes += 1
        data = json.loads(body)["data"]
        assert data["type"] == collection
        if method == "POST":
            if data["id"] in self.items:
                return 409, {}, b'{"errors":[{"code":"video-already-exists"}]}'
            stamps = {"createdAt": "2026-12-22T00:00:00Z", "updatedAt": "2026-12-22T00:00:00Z"}
            self.items[data["id"]] = {**data["attributes"], **stamps}
            return 201, {}, b""
        assert method == "PATCH" and rest == [data["id"]]
        self.items[data["id"]].update(data["attributes"])
        return 200, {}, b""

    def writes_made(self):
        return [(method, path) for _, method, path in self.calls if method != "GET" and path != "/oauth/token"]


class FakeHandle:
    def __init__(self, server, url):
        self.server, self.url = server, url

    def send(self, method, path, headers=None, body=None):
        return self.server.send(self.url, method, path, headers, body)


def run(server, *args, env=ENV, to="http://localhost:9"):
    """(exit code, everything printed)."""
    out = io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
        code = im.main(["--to", to, *args], environment=env, server=server)
    return code, out.getvalue()


class Ids(unittest.TestCase):
    def test_vectors(self):
        # The UUIDs are those of crates/domain/src/old_id.rs; the short text
        # is the one the server redirects the first recorded video to.
        import uuid
        self.assertEqual(im.shortuuid(uuid.UUID(int=0)), "2" * 22)
        self.assertEqual(im.shortuuid(uuid.UUID(int=57)), "2" * 20 + "32")
        for prefix, collection, expected in (
            ("vid", "video", "af63716a-5667-539d-8fef-835e59070f1b"),
            ("link", "link", "3f424272-b6d9-5a54-a1e2-70cee49fdcbc"),
        ):
            for old_id in ("69cf954f55998a1d94caca2c", "69CF954F55998A1D94CACA2C"):
                made = im.new_id(prefix, collection, old_id)
                self.assertEqual(made, f"{prefix}_{im.shortuuid(uuid.UUID(expected))}")
        self.assertEqual(im.video_id(VIDEOS[0]), "vid_ZDi4wktmjopHQN4CnxpcWn")

    def test_only_an_old_id_is_one(self):
        for text in ("", "69cf954f55998a1d94caca2", "69cf954f55998a1d94caca2g", None):
            with self.assertRaises(im.Failure):
                im.new_id("vid", "video", text)


class Mapping(unittest.TestCase):
    def test_a_video(self):
        old = VIDEOS[0]
        new = im.video_attributes(old)
        self.assertEqual(new["title"], old["title"])
        self.assertEqual(new["videoUrl"], old["url"])
        self.assertEqual(new["postUrl"], old["postURL"])
        self.assertEqual(new["position"], {"latitude": old["latlng"][0], "longitude": old["latlng"][1]})
        self.assertEqual(new["downloadUrl"], "https://descarga-fake.romanillos.net")
        self.assertEqual(new["videoLinks"], [])
        self.assertNotIn("\\n", new["description"])
        self.assertEqual(new["description"].count("\n"), old["description"].strip().count("\\n"))
        self.assertEqual(set(new), {"title", "description", "imageUrl", "videoUrl", "position",
                                    "downloadUrl", "postUrl", "qrCode", "videoLinks"})

    def test_links(self):
        new = im.link_attributes(LINKS[0])
        self.assertEqual(new["kind"], LINKS[0]["type"])
        self.assertNotIn("type", new)
        self.assertIsNone(new["description"])
        with_links = next(video for video in VIDEOS if video["link"])
        self.assertEqual(im.video_attributes(with_links)["videoLinks"][0]["kind"], "video")
        self.assertIsNone(im.video_attributes(with_links)["videoLinks"][0]["description"])
        self.assertEqual(im.link_attributes({**LINKS[0], "description": "a\\nb"})["description"], "a\nb")

    def test_everything_recorded(self):
        items = im.items_of(VIDEOS, LINKS)
        self.assertEqual([c for c, _, _ in items], ["videos"] * 8 + ["links"] * 4)
        self.assertEqual(len({item_id for _, item_id, _ in items}), 12)

    def test_old_data_of_another_shape_is_said(self):
        with self.assertRaises(im.Failure):
            im.items_of([{"id": "69cf954f55998a1d94caca2c"}], [])


class Comparison(unittest.TestCase):
    def test_every_field(self):
        expected = im.video_attributes(VIDEOS[4])
        found = {**copy.deepcopy(expected), "createdAt": "x", "updatedAt": "y"}
        self.assertEqual(im.differences(expected, found), [])
        found["position"]["latitude"] += 0.1
        found["videoLinks"][0]["name"] = "Otro"
        del found["qrCode"]
        lines = im.differences(expected, found)
        self.assertEqual([line.split(":")[0] for line in lines],
                         ["position.latitude", "qrCode", "videoLinks[0].name"])
        self.assertEqual(len(im.differences(expected, {**expected, "videoLinks": []})), 1)


class Import(unittest.TestCase):
    def test_imports_then_changes_nothing(self):
        server = FakeServer()
        code, said = run(server)
        self.assertEqual(code, 0, said)
        self.assertEqual(len(server.items), 12)
        self.assertEqual(len(server.writes_made()), 12)
        self.assertEqual(server.logins, 1)
        server.calls.clear()
        code, said = run(server)
        self.assertEqual(code, 0, said)
        self.assertEqual(server.writes_made(), [])
        self.assertIn("12 already equal", said)
        self.assertNotIn("/oauth/token", [path for _, _, path in server.calls])

    def test_a_correction_is_reported_and_kept_unless_asked(self):
        server = FakeServer()
        run(server)
        first = im.video_id(VIDEOS[0])
        server.items[first]["title"] = "Corregido"
        server.calls.clear()
        code, said = run(server)
        self.assertEqual(code, 1, said)
        self.assertEqual(server.writes_made(), [])
        self.assertIn('title: server has "Corregido"', said)
        self.assertEqual(server.items[first]["title"], "Corregido")
        code, said = run(server, "--overwrite")
        self.assertEqual(code, 0, said)
        self.assertEqual(server.writes_made(), [("PATCH", f"/api/videos/{first}")])
        self.assertEqual(server.items[first]["title"], VIDEOS[0]["title"])

    def test_a_qr_code_changed_by_the_admin_needs_an_option_of_its_own(self):
        first, old = im.video_id(VIDEOS[0]), VIDEOS[0]["qr"]
        for code_there in ("codigo-nuevo", None):
            server = FakeServer()
            run(server)
            server.items[first].update(title="Corregido", qrCode=code_there)
            shown = f"qrCode: server has {json.dumps(code_there)}, old data has {json.dumps(old)}"
            code, said = run(server, "--overwrite", "--dry-run")
            self.assertEqual((code, server.items[first]["title"]), (1, "Corregido"), said)
            self.assertIn(shown, said)
            code, said = run(server, "--overwrite")
            self.assertEqual(code, 1, said)
            self.assertIn(shown, said)
            self.assertIn("--overwrite-qr-codes", said)
            self.assertEqual(server.items[first]["title"], VIDEOS[0]["title"])
            self.assertEqual(server.items[first]["qrCode"], code_there)
            # Nothing else is different: nothing is sent.
            server.calls.clear()
            self.assertEqual(run(server, "--overwrite")[0], 1)
            self.assertEqual(server.writes_made(), [])
            code, said = run(server, "--overwrite", "--overwrite-qr-codes")
            self.assertEqual(code, 0, said)
            self.assertEqual(server.items[first]["qrCode"], old)
        with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()):
            im.main(["--to", "http://localhost", "--overwrite-qr-codes"], environment=ENV)

    def test_nothing_is_ever_deleted(self):
        server = FakeServer()
        server.items["vid_of_the_admin"] = {"title": "Nuevo"}
        run(server)
        run(server, "--overwrite")
        self.assertIn("vid_of_the_admin", server.items)
        self.assertNotIn("DELETE", [method for _, method, _ in server.calls])

    def test_dry_run_writes_nothing_and_needs_no_password(self):
        server = FakeServer()
        code, said = run(server, "--dry-run", env={}, to="http://app.example.org")
        self.assertEqual(code, 0, said)
        self.assertEqual({method for _, method, _ in server.calls}, {"GET"})
        self.assertIn("12 to add", said)

    def test_a_token_that_expires_midway(self):
        server = FakeServer()
        server.writes_per_token = 5
        code, said = run(server)
        self.assertEqual(code, 0, said)
        self.assertEqual(server.logins, 3)

    def test_429_is_waited_for(self):
        server = FakeServer()
        server.limited = {("POST", "/oauth/token"): 7, ("POST", "/api/links"): 3}
        waited = []
        api = im.Api(server("http://localhost:9"), ENV["IMPORT_ADMIN_EMAIL"], PASSWORD, sleep=waited.append)
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(im.run(api, im.items_of(VIDEOS, LINKS)), 0)
        self.assertEqual(waited, [7, 3])

    def test_an_item_the_server_refuses_fails_the_run(self):
        server = FakeServer()
        send = server.send

        def refusing(url, method, path, headers, body):
            if method == "POST" and path == "/api/links":
                return 409, {}, b'{"errors":[{"code":"taken","source":{"pointer":"/data/id"}}]}'
            return send(url, method, path, headers, body)

        server.send = refusing
        code, said = run(server)
        self.assertEqual(code, 1)
        self.assertIn("409 taken at /data/id", said)
        self.assertIn("4 of 12 items", said)

    def test_from_the_old_api_only_reads_it(self):
        server = FakeServer()
        server.old = {"/video": VIDEOS, "/link": LINKS}
        code, said = run(server, "--from", "https://api.romanillos.net")
        self.assertEqual(code, 0, said)
        self.assertEqual(len(server.items), 12)
        old = {(method, path) for url, method, path in server.calls if url.startswith("https:")}
        self.assertEqual(old, {("GET", "/video"), ("GET", "/link")})


class Refusals(unittest.TestCase):
    def test_no_password_without_https(self):
        for to in ("http://app.example.org", "http://192.168.1.4:8080", "http://localhost.example.org"):
            server = FakeServer()
            code, said = run(server, to=to)
            self.assertEqual(code, 2, said)
            self.assertEqual(server.calls, [])
        for to in ("https://app.example.org", "http://127.0.0.1:9", "http://[::1]:9"):
            self.assertEqual(run(FakeServer(), to=to)[0], 0)

    def test_the_password_comes_from_the_environment_only(self):
        code, said = run(FakeServer(), env={})
        self.assertEqual(code, 2)
        self.assertIn("IMPORT_ADMIN_PASSWORD", said)
        with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()):
            im.main(["--to", "http://localhost", "--password", "x"], environment=ENV)

    def test_addresses_that_are_not_a_server(self):
        for to in ("localhost:8080", "ftp://localhost", "https://me:secret@example.org", "https://example.org/api", "http://localhost:x"):
            code, said = run(FakeServer(), to=to)
            self.assertEqual(code, 2, said)
            self.assertNotIn("secret", said)

    def test_no_secret_is_ever_printed(self):
        said = []
        server = FakeServer()
        said.append(run(server)[1])
        server.items[im.video_id(VIDEOS[0])]["title"] = "x"
        server.writes_per_token = 0
        said.append(run(server, "--overwrite")[1])
        said.append(run(FakeServer(), env={**ENV, "IMPORT_ADMIN_PASSWORD": "wrong-and-secret"})[1])
        self.assertIn("could not sign in", said[-1])
        for text in said:
            self.assertNotIn(PASSWORD, text)
            self.assertNotIn(TOKEN, text)
            self.assertNotIn("wrong-and-secret", text)


if __name__ == "__main__":
    unittest.main()
