"""Holds the settings and plays the progression on a MIDI port."""
import threading
from dataclasses import asdict, dataclass, replace

from . import theory
from .__main__ import events, message

CHOICES = {
    "key": theory.NOTES,
    "scale": ["major", "minor", "chromatic"],
    "direction": ["falling", "rising"],
    "style": ["block", "strum", "arp"],
}
RANGES = {"bpm": (60, 180), "beats": (1, 8)}


@dataclass(frozen=True)
class Settings:
    key: str = "C"
    scale: str = "major"
    direction: str = "falling"
    seventh: bool = False
    style: str = "block"
    bpm: int = 100
    beats: int = 4

    def updated(self, changes: dict) -> "Settings":
        for name, value in changes.items():
            if name in CHOICES:
                ok = value in CHOICES[name]
            elif name in RANGES:
                low, high = RANGES[name]
                ok = type(value) is int and low <= value <= high
            else:
                ok = name == "seventh" and type(value) is bool
            if not ok:
                raise ValueError(f"invalid {name}: {value!r}")
        return replace(self, **changes)

    def chords(self):
        key = theory.key_number(self.key)
        if self.scale == "chromatic":
            return theory.chromatic(key, self.direction, self.seventh)
        return theory.diatonic(key, self.scale, self.direction, self.seventh)


class Player:
    def __init__(self, port=None):
        self.port = port  # anything with send() and reset(); None disables MIDI
        self.settings = Settings()
        self.index = -1
        self._lock = threading.RLock()
        self._stop = threading.Event()
        self._thread = None

    def state(self):
        return {
            "settings": asdict(self.settings),
            "chords": [{"name": theory.chord_name(c), "notes": c} for c in self.settings.chords()],
            "midi": self.port is not None,
            "playing": self._thread is not None and self._thread.is_alive(),
            "index": self.index,
        }

    def update(self, changes):
        with self._lock:
            self.settings = self.settings.updated(changes)  # applies from the next chord

    def start(self):
        with self._lock:
            self._require_port()
            self.stop()
            self._spawn(self._loop)

    def trigger(self, index):
        with self._lock:
            self._require_port()
            chords = self.settings.chords()
            if type(index) is not int or not 0 <= index < len(chords):
                raise ValueError("invalid chord index")
            self.stop()
            self._spawn(lambda stop: self._play_one(index, stop))

    def stop(self):
        with self._lock:
            self._stop.set()
            if self._thread:
                self._thread.join()
            self._thread = None
            self.index = -1

    def _require_port(self):
        if self.port is None:
            raise ValueError("no MIDI output; start the server with --port")

    def _spawn(self, target):
        self._stop = threading.Event()
        self._thread = threading.Thread(target=target, args=(self._stop,), daemon=True)
        self._thread.start()

    def _loop(self, stop):
        position = 0
        while not stop.is_set():
            count = len(self.settings.chords())
            self._play_one(position % count, stop)
            position += 1

    def _play_one(self, index, stop):
        s = self.settings
        chord = s.chords()[index]
        self.index = index
        seconds, now = 60 / s.bpm, 0
        try:
            for offset, kind, note in events(chord, s.style, s.beats):
                if stop.wait((offset - now) * seconds):
                    return
                now = offset
                self.port.send(message(kind, note))
        finally:
            self.port.reset()
