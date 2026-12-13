import { useEffect, useState } from 'react'
import { api, type Settings, type State } from './api'
import * as synth from './synth'

const KEYS = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B']

export default function App() {
  const [state, setState] = useState<State>()
  const [output, setOutput] = useState<'browser' | 'midi'>('browser')
  const [preview, setPreview] = useState<number | null>(null) // null = preview stopped
  const [error, setError] = useState('')

  const call = (path: string, body?: object) =>
    api(path, body).then((s) => { setState(s); setError('') }, (e: Error) => setError(e.message))

  useEffect(() => {
    void call('state')
    return synth.stop
  }, [])

  // Follow the Pi's position while it is the output.
  useEffect(() => {
    if (output !== 'midi') return
    const id = window.setInterval(() => void call('state'), 250)
    return () => window.clearInterval(id)
  }, [output])

  // Restart the preview when settings change.
  const looping = preview !== null
  const signature = JSON.stringify(state?.settings)
  useEffect(() => {
    if (looping && state) synth.loop(state.chords, state.settings, setPreview)
    return synth.stop
  }, [looping, signature])

  if (!state) return <main>{error || 'Connecting…'}</main>

  const { settings, chords } = state
  const midi = output === 'midi'
  const playing = midi ? state.playing : looping
  const active = midi ? state.index : preview
  const set = <K extends keyof Settings>(name: K, value: Settings[K]) => void call('settings', { [name]: value })

  const stopAll = () => {
    synth.stop()
    setPreview(null)
    if (state.playing) void call('stop', {})
  }
  const toggle = () => {
    if (playing) stopAll()
    else if (midi) void call('play', {})
    else setPreview(-1)
  }
  const tap = (index: number) => {
    if (midi) return void call('chord', { index })
    setPreview(null)
    synth.playChord(chords[index], { ...settings, beats: 2 })
  }

  const select = (label: string, value: string, options: string[], onChange: (v: string) => void) => (
    <label>
      {label}
      <select value={value} onChange={(e) => onChange(e.target.value)}>
        {options.map((o) => <option key={o}>{o}</option>)}
      </select>
    </label>
  )
  const slider = (name: 'bpm' | 'beats', label: string, min: number, max: number) => (
    <label>
      {label}: {settings[name]}
      <input type="range" min={min} max={max} value={settings[name]} onChange={(e) => set(name, Number(e.target.value))} />
    </label>
  )

  return (
    <main>
      <h1>Chord Engine</h1>
      <div className="pads">
        {chords.map((chord, i) => (
          <button key={i} className={i === active ? 'lit' : ''} onClick={() => tap(i)}>{chord.name}</button>
        ))}
      </div>
      <button className="play" onClick={toggle}>{playing ? 'Stop' : 'Play'}</button>
      {error && <p role="alert">{error}</p>}
      <div className="controls">
        {select('Output', output, state.midi ? ['browser', 'midi'] : ['browser'], (v) => { stopAll(); setOutput(v as 'browser' | 'midi') })}
        {select('Key', settings.key, KEYS, (v) => set('key', v))}
        {select('Scale', settings.scale, ['major', 'minor', 'chromatic'], (v) => set('scale', v as Settings['scale']))}
        {select('Direction', settings.direction, ['falling', 'rising'], (v) => set('direction', v as Settings['direction']))}
        {select('Style', settings.style, ['block', 'strum', 'arp'], (v) => set('style', v as Settings['style']))}
        {select('Chords', settings.seventh ? 'sevenths' : 'triads', ['triads', 'sevenths'], (v) => set('seventh', v === 'sevenths'))}
        {slider('bpm', 'Tempo', 60, 180)}
        {slider('beats', 'Beats per chord', 1, 8)}
      </div>
    </main>
  )
}
