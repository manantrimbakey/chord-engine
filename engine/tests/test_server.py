import json
import threading
import time
import unittest
import urllib.error
import urllib.request

from chord_engine.player import Player
from chord_engine.server import make_server


class FakePort:
    def __init__(self):
        self.held = set()
        self.count = 0

    def send(self, m):
        if m.type == "note_on":
            self.held.add(m.note)
            self.count += 1
        else:
            self.held.discard(m.note)

    def reset(self):
        self.held.clear()


class ServerTest(unittest.TestCase):
    def setUp(self):
        self.port = FakePort()
        self.player = Player(self.port)
        self.server = make_server(self.player, "127.0.0.1", 0)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.url = f"http://127.0.0.1:{self.server.server_address[1]}/api/"

    def tearDown(self):
        self.player.stop()
        self.server.shutdown()
        self.server.server_close()

    def post(self, path, body=None, kind="application/json"):
        request = urllib.request.Request(self.url + path, json.dumps(body or {}).encode(),
                                         {"Content-Type": kind})
        try:
            with urllib.request.urlopen(request) as response:
                return response.status, json.load(response)
        except urllib.error.HTTPError as error:
            with error:
                return error.code, json.load(error)

    def test_settings(self):
        status, state = self.post("settings", {"key": "A", "scale": "minor"})
        self.assertEqual((status, state["chords"][0]["name"]), (200, "Am"))

    def test_rejects_bad_input(self):
        for body in ({"bpm": 0}, {"key": "H"}, {"nope": 1}, {"seventh": "yes"}):
            self.assertEqual(self.post("settings", body)[0], 400, body)
        self.assertEqual(self.post("chord", {"index": 99})[0], 400)
        self.assertEqual(self.post("play", kind="text/plain")[0], 415)

    def test_play_and_stop_leaves_no_notes(self):
        self.assertTrue(self.post("play")[1]["playing"])
        time.sleep(0.1)
        self.assertFalse(self.post("stop")[1]["playing"])
        self.assertGreater(self.port.count, 0)
        self.assertEqual(self.port.held, set())


if __name__ == "__main__":
    unittest.main()
