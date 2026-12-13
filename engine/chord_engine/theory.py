"""Pure chord logic: no MIDI or hardware dependencies."""

NOTES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]
FLATS = {"DB": "C#", "EB": "D#", "GB": "F#", "AB": "G#", "BB": "A#"}
SCALES = {"major": [0, 2, 4, 5, 7, 9, 11], "minor": [0, 2, 3, 5, 7, 8, 10]}


def key_number(name: str) -> int:
    name = name.strip().upper()
    name = FLATS.get(name, name)
    if name not in NOTES:
        raise ValueError(f"unknown key: {name}")
    return NOTES.index(name)


def voice(pcs: list[int]) -> list[int]:
    """Bass note, then upper notes kept in one octave (F#3-F4) for smooth voice leading."""
    bass = 36 + pcs[0]
    return [bass] + sorted(54 + (pc - 54) % 12 for pc in pcs)


def diatonic(key: int, scale: str, direction: str, seventh: bool) -> list[list[int]]:
    """Seven chords that stay in key, roots moving by fifths."""
    steps = SCALES[scale]
    move = 3 if direction == "falling" else 4  # scale degrees per chord
    size = 4 if seventh else 3
    chords = []
    for i in range(7):
        degree = (i * move) % 7
        pcs = [(key + steps[(degree + 2 * s) % 7]) % 12 for s in range(size)]
        chords.append(voice(pcs))
    return chords


def chromatic(key: int, direction: str, seventh: bool) -> list[list[int]]:
    """All twelve roots. Major triads, or dominant 7ths."""
    move = 5 if direction == "falling" else 7  # semitones per chord
    shape = [0, 4, 7] + ([10] if seventh else [])
    return [voice([(key + i * move + x) % 12 for x in shape]) for i in range(12)]


def chord_name(chord: list[int]) -> str:
    """Name a chord from voice() output: bass is the root."""
    root = chord[0] % 12
    tones = {(n - root) % 12 for n in chord[1:]}
    if 6 in tones:
        quality = "m7b5" if 10 in tones else "dim"
    elif 3 in tones:
        quality = "m7" if 10 in tones else "m"
    else:
        quality = "maj7" if 11 in tones else "7" if 10 in tones else ""
    return NOTES[root] + quality
