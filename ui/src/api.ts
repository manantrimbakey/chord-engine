export type Settings = {
  key: string
  scale: 'major' | 'minor' | 'chromatic'
  direction: 'falling' | 'rising'
  seventh: boolean
  style: 'block' | 'strum' | 'arp'
  bpm: number
  beats: number
}
export type Chord = { name: string; notes: number[] }
export type State = {
  settings: Settings
  chords: Chord[]
  midi: boolean
  playing: boolean
  index: number
}

export async function api(path: string, body?: object): Promise<State> {
  const response = await fetch(`/api/${path}`, body && {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  })
  const data = await response.json()
  if (!response.ok) throw new Error(data.error)
  return data
}
