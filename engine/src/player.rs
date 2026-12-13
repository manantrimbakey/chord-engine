//! Plays the progression on a background thread.
use crate::midi::{events, Output};
use crate::settings::Settings;
use crate::theory;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub type Port = Arc<Mutex<dyn Output>>;

struct Shared {
    settings: Mutex<Settings>,
    index: AtomicI64,
}

pub struct Player {
    port: Option<Port>,
    shared: Arc<Shared>,
    thread: Option<(Sender<()>, JoinHandle<()>)>,
}

impl Player {
    pub fn new(port: Option<Port>, settings: Settings) -> Self {
        let shared = Arc::new(Shared {
            settings: Mutex::new(settings),
            index: AtomicI64::new(-1),
        });
        Player {
            port,
            shared,
            thread: None,
        }
    }

    pub fn state(&self) -> Value {
        let settings = self.shared.settings.lock().unwrap().clone();
        let chords: Vec<Value> = settings
            .chords()
            .iter()
            .map(|c| json!({ "name": theory::chord_name(c), "notes": c }))
            .collect();
        json!({
            "settings": settings,
            "chords": chords,
            "midi": self.port.is_some(),
            "playing": self.thread.as_ref().is_some_and(|(_, t)| !t.is_finished()),
            "index": self.shared.index.load(Ordering::Relaxed),
        })
    }

    /// Takes effect from the next chord.
    pub fn update(&self, changes: &Value) -> Result<(), String> {
        let mut settings = self.shared.settings.lock().unwrap();
        *settings = settings.updated(changes)?;
        Ok(())
    }

    pub fn start(&mut self) -> Result<(), String> {
        self.spawn(None)
    }

    pub fn trigger(&mut self, index: usize) -> Result<(), String> {
        if index >= self.shared.settings.lock().unwrap().chords().len() {
            return Err("invalid chord index".into());
        }
        self.spawn(Some(index))
    }

    pub fn stop(&mut self) {
        if let Some((sender, thread)) = self.thread.take() {
            let _ = sender.send(());
            let _ = thread.join();
        }
        self.shared.index.store(-1, Ordering::Relaxed);
    }

    fn spawn(&mut self, single: Option<usize>) -> Result<(), String> {
        let port = self
            .port
            .clone()
            .ok_or("no MIDI output; start the server with --port")?;
        self.stop();
        let shared = self.shared.clone();
        let (sender, stopped) = mpsc::channel();
        let thread = std::thread::spawn(move || run(&shared, &port, &stopped, single));
        self.thread = Some((sender, thread));
        Ok(())
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Every event is timed from a running chord start, so delays do not add up.
fn run(shared: &Shared, port: &Port, stopped: &Receiver<()>, single: Option<usize>) {
    let mut start = Instant::now();
    let mut held = BTreeSet::new();
    let mut position = 0;
    'playing: loop {
        let settings = shared.settings.lock().unwrap().clone();
        let chords = settings.chords();
        let index = single.unwrap_or(position) % chords.len();
        shared.index.store(index as i64, Ordering::Relaxed);
        let beat = Duration::from_secs_f64(60.0 / settings.bpm as f64);

        for event in events(&chords[index], settings.style, settings.beats) {
            let wait = (start + beat.mul_f64(event.beat)).saturating_duration_since(Instant::now());
            if stopped.recv_timeout(wait) != Err(RecvTimeoutError::Timeout) {
                break 'playing;
            }
            port.lock().unwrap().send(&event.bytes());
            if event.on {
                held.insert(event.note);
            } else {
                held.remove(&event.note);
            }
        }
        if single.is_some() {
            break;
        }
        start += beat * settings.beats;
        position = index + 1;
    }
    let mut port = port.lock().unwrap();
    for note in held {
        port.send(&[0x80, note, 0]);
    }
}
