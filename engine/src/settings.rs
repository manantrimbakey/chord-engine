use crate::theory;
use clap::{Args, ValueEnum};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, ValueEnum, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Scale {
    Major,
    Minor,
    Chromatic,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, ValueEnum, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Falling,
    Rising,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, ValueEnum, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    Block,
    Strum,
    Arp,
}

#[derive(Clone, Serialize, Deserialize, Args, Debug)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// C, C#, D ... (sharps)
    #[arg(long, default_value = "C")]
    pub key: String,
    #[arg(long, value_enum, default_value = "major")]
    pub scale: Scale,
    #[arg(long, value_enum, default_value = "falling")]
    pub direction: Direction,
    #[arg(long)]
    pub seventh: bool,
    #[arg(long, value_enum, default_value = "block")]
    pub style: Style,
    #[arg(long, default_value_t = 100)]
    pub bpm: u32,
    /// beats per chord
    #[arg(long, default_value_t = 4)]
    pub beats: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            key: "C".into(),
            scale: Scale::Major,
            direction: Direction::Falling,
            seventh: false,
            style: Style::Block,
            bpm: 100,
            beats: 4,
        }
    }
}

impl Settings {
    pub fn validate(&self) -> Result<(), String> {
        if !theory::NOTES.contains(&self.key.as_str()) {
            return Err(format!("invalid key: {}", self.key));
        }
        if !(60..=180).contains(&self.bpm) {
            return Err("bpm must be 60-180".into());
        }
        if !(1..=8).contains(&self.beats) {
            return Err("beats must be 1-8".into());
        }
        Ok(())
    }

    /// Apply a partial JSON object; nothing changes if any field is invalid.
    pub fn updated(&self, changes: &Value) -> Result<Settings, String> {
        let mut merged = serde_json::to_value(self).map_err(|e| e.to_string())?;
        let changes = changes.as_object().ok_or("expected an object")?;
        let target = merged.as_object_mut().ok_or("expected an object")?;
        for (name, value) in changes {
            target.insert(name.clone(), value.clone());
        }
        let next: Settings = serde_json::from_value(merged).map_err(|e| e.to_string())?;
        next.validate()?;
        Ok(next)
    }

    pub fn chords(&self) -> Vec<Vec<u8>> {
        let key = theory::NOTES
            .iter()
            .position(|n| *n == self.key)
            .unwrap_or(0) as u8;
        let rising = self.direction == Direction::Rising;
        match self.scale {
            Scale::Chromatic => theory::chromatic(key, rising, self.seventh),
            scale => theory::diatonic(key, scale == Scale::Minor, rising, self.seventh),
        }
    }
}
