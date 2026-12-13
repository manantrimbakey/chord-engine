//! Note events, MIDI output and .mid export.
use crate::settings::{Settings, Style};
use midir::{MidiOutput, MidiOutputConnection};

const TICKS: u16 = 480;
const VELOCITY: u8 = 90;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    pub beat: f64,
    pub on: bool,
    pub note: u8,
}

impl Event {
    pub fn bytes(&self) -> [u8; 3] {
        [if self.on { 0x90 } else { 0x80 }, self.note, VELOCITY]
    }
}

/// One chord's events, with beat offsets from the chord's start.
pub fn events(notes: &[u8], style: Style, beats: u32) -> Vec<Event> {
    let end = beats as f64;
    let mut out = Vec::new();
    let mut add = |note, from, to| {
        out.push(Event {
            beat: from,
            on: true,
            note,
        });
        out.push(Event {
            beat: to,
            on: false,
            note,
        });
    };
    if style == Style::Arp {
        add(notes[0], 0.0, end);
        let upper = &notes[1..];
        for i in 0..beats as usize * 2 {
            add(upper[i % upper.len()], i as f64 * 0.5, (i + 1) as f64 * 0.5);
        }
    } else {
        let gap = if style == Style::Strum { 0.04 } else { 0.0 };
        for (i, &note) in notes.iter().enumerate() {
            add(note, i as f64 * gap, end);
        }
    }
    // At equal times, release before retriggering.
    out.sort_by(|a, b| a.beat.total_cmp(&b.beat).then(a.on.cmp(&b.on)));
    out
}

/// Something that accepts raw MIDI messages.
pub trait Output: Send {
    fn send(&mut self, message: &[u8]);
}

impl Output for MidiOutputConnection {
    fn send(&mut self, message: &[u8]) {
        if let Err(error) = MidiOutputConnection::send(self, message) {
            eprintln!("MIDI send failed: {error}");
        }
    }
}

fn client() -> Result<MidiOutput, String> {
    MidiOutput::new("chord-engine").map_err(|e| e.to_string())
}

pub fn port_names() -> Result<Vec<String>, String> {
    let out = client()?;
    Ok(out
        .ports()
        .iter()
        .filter_map(|p| out.port_name(p).ok())
        .collect())
}

/// Connect to the first port whose name contains `wanted`.
pub fn connect(wanted: &str) -> Result<MidiOutputConnection, String> {
    let out = client()?;
    let needle = wanted.to_lowercase();
    let port = out.ports().into_iter().find(|p| {
        out.port_name(p)
            .is_ok_and(|n| n.to_lowercase().contains(&needle))
    });
    match port {
        Some(port) => out.connect(&port, "chords").map_err(|e| e.to_string()),
        None => Err(format!(
            "no MIDI port matching '{wanted}'. Available: {:?}",
            port_names()?
        )),
    }
}

fn delta(bytes: &mut Vec<u8>, mut value: u32) {
    let mut stack = vec![(value & 0x7f) as u8];
    value >>= 7;
    while value > 0 {
        stack.push((value & 0x7f) as u8 | 0x80);
        value >>= 7;
    }
    bytes.extend(stack.iter().rev());
}

/// One cycle of the progression as a standard MIDI file.
pub fn smf(settings: &Settings) -> Vec<u8> {
    let mut track = vec![0, 0xff, 0x51, 0x03];
    track.extend(&(60_000_000 / settings.bpm).to_be_bytes()[1..]);
    let mut now = 0;
    for (index, chord) in settings.chords().iter().enumerate() {
        for event in events(chord, settings.style, settings.beats) {
            let beat = (index as u32 * settings.beats) as f64 + event.beat;
            let at = (beat * TICKS as f64).round() as u32;
            delta(&mut track, at - now);
            track.extend(event.bytes());
            now = at;
        }
    }
    track.extend([0, 0xff, 0x2f, 0]);

    let mut file = b"MThd\0\0\0\x06\0\0\0\x01".to_vec();
    file.extend(TICKS.to_be_bytes());
    file.extend(b"MTrk");
    file.extend((track.len() as u32).to_be_bytes());
    file.extend(track);
    file
}
