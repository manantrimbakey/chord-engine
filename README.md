# Chord engine

Circle-of-fifths chord generator: a Rust engine for the Raspberry Pi with a React UI.

    engine/   chord logic, MIDI playback, HTTP API, Pi setup (Rust)
    ui/       React + TypeScript (Vite)

## Run on your laptop

Needs Rust and Node. On Linux also: `sudo apt install libasound2-dev pkg-config`.

    cd ui && npm install && npm run build
    cd ../engine
    cargo run --release -- serve

Open http://127.0.0.1:8000. Without `--port` the UI plays sound in the browser only.
To send MIDI, add `--port NAME` (list names with `cargo run --release -- ports`).
On Windows, create a virtual port with loopMIDI first.

For UI development, keep the server running and use `npm run dev` in `ui/`.

## Raspberry Pi (Zero 2 W or Pi 4)

1. Copy the repo to `/home/pi/chord-engine`, with `ui/dist` built on your laptop.
2. Install Rust, `libasound2-dev` and `pkg-config`, then `cargo build --release` in `engine/`.
   On a Zero 2 W memory is tight: use `cargo build --release -j 1`.
3. `sudo sh engine/pi/setup-gadget.sh`, then reboot.
4. Connect the Pi's USB data port to the computer. A laptop port may not power a Pi 4.
5. From `engine/`: `target/release/chord-engine serve --host 0.0.0.0 --port f_midi`,
   then open `http://<pi-address>:8000`.

`--host 0.0.0.0` has no login: anyone on the same network can control it.

Autostart: copy `engine/pi/chord-engine.service` to `/etc/systemd/system/`, adjust the user and
paths, then `sudo systemctl enable --now chord-engine`.

## Command line

    cargo run --release -- export prog.mid --key A --scale minor --seventh
    cargo run --release -- play --port NAME --style strum --bpm 130

## Tests

    cd engine && cargo test
