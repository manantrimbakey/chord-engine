import type { Chord, Settings } from './api'

/** Browser preview, so progressions can be heard without MIDI hardware. */
let ac: AudioContext | undefined
let bus: GainNode
let timer: number | undefined

function reset() {
  ac ??= new AudioContext()
  void ac.resume()
  bus?.disconnect()
  bus = ac.createGain()
  const filter = ac.createBiquadFilter()
  filter.frequency.value = 1800
  bus.connect(filter).connect(ac.destination)
  return ac
}

function note(midi: number, start: number, length: number) {
  const osc = ac!.createOscillator()
  const gain = ac!.createGain()
  osc.type = 'sawtooth'
  osc.frequency.value = 440 * 2 ** ((midi - 69) / 12)
  gain.gain.setValueAtTime(0, start)
  gain.gain.linearRampToValueAtTime(0.1, start + 0.015)
  gain.gain.setTargetAtTime(0, start + length, 0.06)
  osc.connect(gain).connect(bus)
  osc.start(start)
  osc.stop(start + length + 0.5)
}

function schedule({ notes }: Chord, s: Settings, start: number) {
  const beat = 60 / s.bpm
  const length = s.beats * beat
  if (s.style === 'arp') {
    note(notes[0], start, length)
    const upper = notes.slice(1)
    for (let i = 0; i < s.beats * 2; i++) note(upper[i % upper.length], start + (i * beat) / 2, beat * 0.45)
  } else {
    notes.forEach((n, i) => {
      const delay = s.style === 'strum' ? i * 0.04 * beat : 0
      note(n, start + delay, length - delay - 0.05)
    })
  }
  return length
}

export function stop() {
  window.clearInterval(timer)
  bus?.disconnect()
}

export function playChord(chord: Chord, settings: Settings) {
  stop()
  schedule(chord, settings, reset().currentTime + 0.02)
}

export function loop(chords: Chord[], settings: Settings, onChord: (index: number) => void) {
  stop()
  const context = reset()
  let next = context.currentTime + 0.05
  let count = 0
  const queue: { at: number; index: number }[] = []
  timer = window.setInterval(() => {
    while (next < context.currentTime + 0.15) {
      const index = count++ % chords.length
      queue.push({ at: next, index })
      next += schedule(chords[index], settings, next)
    }
    while (queue.length && queue[0].at <= context.currentTime) onChord(queue.shift()!.index)
  }, 25)
}
