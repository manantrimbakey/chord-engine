# Chord engine

Circle-of-fifths chord generator: a Python engine for the Raspberry Pi with a React UI.

    engine/   chord logic, MIDI playback, HTTP API, Pi setup
    ui/       React + TypeScript (Vite)

## Run on your laptop

    cd ui && npm install && npm run build
    cd ../engine
    python -m venv .venv && source .venv/bin/activate    # Windows: .venv\Scripts\activate
    pip install -r requirements.txt
    python -m chord_engine.server

Open http://127.0.0.1:8000. Without `--port` the UI plays sound in the browser only.
To send MIDI, add `--port NAME` (list names with `python -m chord_engine --list-ports`).

For UI development, keep the server running and use `npm run dev` in `ui/`.

## Raspberry Pi (Zero 2 W or Pi 4)

1. Copy the repo to `/home/pi/chord-engine`, with `ui/dist` built on your laptop.
2. Create the venv in `engine/` as above.
3. `sudo sh engine/pi/setup-gadget.sh`, then reboot.
4. Connect the Pi's USB data port to the computer. A laptop port may not power a Pi 4.
5. `python -m chord_engine.server --host 0.0.0.0 --port f_midi`, then open `http://<pi-address>:8000`.

`--host 0.0.0.0` has no login: anyone on the same network can control it.

Autostart: copy `engine/pi/chord-engine.service` to `/etc/systemd/system/`, adjust the user and
paths, then `sudo systemctl enable --now chord-engine`.

## Command line

    python -m chord_engine --key A --scale minor --seventh --export prog.mid

## Tests

    cd engine && python -m unittest
