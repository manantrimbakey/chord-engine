"""HTTP API for the React UI, using only the standard library."""
import argparse
import json
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from .player import Player

DIST = Path(__file__).resolve().parents[2] / "ui" / "dist"


def make_server(player, host, port, static=DIST):
    class Handler(SimpleHTTPRequestHandler):
        def __init__(self, *args, **kwargs):
            super().__init__(*args, directory=str(static), **kwargs)

        def log_message(self, *args):
            pass

        def reply(self, status, body):
            data = json.dumps(body).encode()
            self.send_response(status)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

        def do_GET(self):
            if self.path == "/api/state":
                return self.reply(200, player.state())
            super().do_GET()

        def do_POST(self):
            # Requiring JSON stops other websites from posting here without a CORS preflight.
            if self.headers.get("Content-Type") != "application/json":
                return self.reply(415, {"error": "send application/json"})
            try:
                length = int(self.headers.get("Content-Length", 0))
                if not 0 <= length <= 4096:
                    raise ValueError("bad request size")
                body = json.loads(self.rfile.read(length) or b"{}")
                if not isinstance(body, dict):
                    raise ValueError("expected an object")
                if self.path == "/api/settings":
                    player.update(body)
                elif self.path == "/api/play":
                    player.start()
                elif self.path == "/api/stop":
                    player.stop()
                elif self.path == "/api/chord":
                    player.trigger(body.get("index"))
                else:
                    return self.reply(404, {"error": "not found"})
            except ValueError as error:
                return self.reply(400, {"error": str(error)})
            self.reply(200, player.state())

    return ThreadingHTTPServer((host, port), Handler)


def main():
    p = argparse.ArgumentParser(prog="chord_engine.server")
    p.add_argument("--host", default="127.0.0.1", help="0.0.0.0 to allow other devices")
    p.add_argument("--http-port", type=int, default=8000)
    p.add_argument("--port", help="part of the MIDI port name; omit for UI preview only")
    args = p.parse_args()

    midi = None
    if args.port:
        import mido
        from .__main__ import find_port
        midi = mido.open_output(find_port(args.port))
    player = Player(midi)
    server = make_server(player, args.host, args.http_port)
    print(f"http://{args.host}:{args.http_port}")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        player.stop()
        if midi:
            midi.close()


if __name__ == "__main__":
    main()
