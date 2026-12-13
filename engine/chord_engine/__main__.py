import argparse
import time

import mido

from . import theory

TICKS = 480  # per beat


def events(notes, style, beats):
    """One chord as (beat_offset, type, note), sorted by time."""
    if style == "arp":
        step = 0.5
        count = int(beats / step)
        upper = notes[1:]
        out = [(0, "note_on", notes[0]), (beats, "note_off", notes[0])]
        for i in range(count):
            n = upper[i % len(upper)]
            out += [(i * step, "note_on", n), ((i + 1) * step, "note_off", n)]
    else:
        gap = 0.04 if style == "strum" else 0
        out = []
        for i, n in enumerate(notes):
            out += [(i * gap, "note_on", n), (beats, "note_off", n)]
    # at equal times, release before retriggering
    return sorted(out, key=lambda e: (e[0], e[1] != "note_off"))


def message(kind, note, ticks=0):
    return mido.Message(kind, note=note, velocity=90, time=ticks)


def export(path, chords, args):
    mid = mido.MidiFile(ticks_per_beat=TICKS)
    track = mido.MidiTrack()
    mid.tracks.append(track)
    track.append(mido.MetaMessage("set_tempo", tempo=mido.bpm2tempo(args.bpm)))
    now = 0
    for index, notes in enumerate(chords):
        for offset, kind, note in events(notes, args.style, args.beats):
            at = round((index * args.beats + offset) * TICKS)
            track.append(message(kind, note, at - now))
            now = at
    mid.save(path)


def find_port(wanted):
    names = mido.get_output_names()
    if wanted is None:
        return None
    for name in names:
        if wanted.lower() in name.lower():
            return name
    raise SystemExit(f"no MIDI port matching '{wanted}'. Available: {names}")


def play(chords, args):
    seconds = 60 / args.bpm
    with mido.open_output(find_port(args.port)) as out:
        try:
            start = time.monotonic()
            index = 0
            while True:
                for offset, kind, note in events(chords[index % len(chords)], args.style, args.beats):
                    due = start + (index * args.beats + offset) * seconds
                    time.sleep(max(0, due - time.monotonic()))
                    out.send(message(kind, note))
                index += 1
        except KeyboardInterrupt:
            pass
        finally:
            out.reset()
            out.panic()


def main():
    p = argparse.ArgumentParser(prog="chord_engine", description="Circle-of-fifths chord engine")
    p.add_argument("--key", default="C")
    p.add_argument("--scale", choices=["major", "minor"], default="major")
    p.add_argument("--direction", choices=["falling", "rising"], default="falling")
    p.add_argument("--chromatic", action="store_true", help="all 12 keys (ignores --scale)")
    p.add_argument("--seventh", action="store_true")
    p.add_argument("--style", choices=["block", "strum", "arp"], default="block")
    p.add_argument("--bpm", type=float, default=100)
    p.add_argument("--beats", type=int, default=4, help="beats per chord")
    p.add_argument("--port", help="part of the MIDI port name")
    p.add_argument("--export", metavar="FILE.mid", help="write one cycle to a file")
    p.add_argument("--list-ports", action="store_true")
    args = p.parse_args()

    if args.list_ports:
        print("\n".join(mido.get_output_names()))
        return
    if args.bpm <= 0 or args.beats <= 0:
        p.error("--bpm and --beats must be positive")
    try:
        key = theory.key_number(args.key)
    except ValueError as error:
        p.error(str(error))

    if args.chromatic:
        chords = theory.chromatic(key, args.direction, args.seventh)
    else:
        chords = theory.diatonic(key, args.scale, args.direction, args.seventh)

    if args.export:
        export(args.export, chords, args)
        print(f"wrote {args.export}")
    else:
        play(chords, args)


if __name__ == "__main__":
    main()
