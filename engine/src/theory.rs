//! Pure chord logic.

pub const NOTES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
const MAJOR: [u8; 7] = [0, 2, 4, 5, 7, 9, 11];
const MINOR: [u8; 7] = [0, 2, 3, 5, 7, 8, 10];

/// Bass note, then upper notes kept in one octave (F#3-F4) for smooth voice leading.
fn voice(pcs: &[u8]) -> Vec<u8> {
    let mut upper: Vec<u8> = pcs.iter().map(|pc| 54 + (pc + 6) % 12).collect();
    upper.sort_unstable();
    upper.insert(0, 36 + pcs[0]);
    upper
}

/// Seven chords that stay in key, roots moving by fifths.
pub fn diatonic(key: u8, minor: bool, rising: bool, seventh: bool) -> Vec<Vec<u8>> {
    let scale = if minor { MINOR } else { MAJOR };
    let step = if rising { 4 } else { 3 };
    let size = if seventh { 4 } else { 3 };
    (0..7)
        .map(|i| {
            let degree = (i * step) % 7;
            let pcs: Vec<u8> = (0..size)
                .map(|s| (key + scale[(degree + 2 * s) % 7]) % 12)
                .collect();
            voice(&pcs)
        })
        .collect()
}

/// All twelve roots. Major triads, or dominant 7ths.
pub fn chromatic(key: u8, rising: bool, seventh: bool) -> Vec<Vec<u8>> {
    let step = if rising { 7 } else { 5 };
    let shape: &[u8] = if seventh { &[0, 4, 7, 10] } else { &[0, 4, 7] };
    (0..12u8)
        .map(|i| {
            let pcs: Vec<u8> = shape.iter().map(|x| (key + i * step + x) % 12).collect();
            voice(&pcs)
        })
        .collect()
}

/// Name a chord from voiced notes: the bass is the root.
pub fn chord_name(chord: &[u8]) -> String {
    let root = chord[0] % 12;
    let has = |interval: u8| chord[1..].iter().any(|n| (n + 12 - root) % 12 == interval);
    let quality = if has(6) {
        if has(10) {
            "m7b5"
        } else {
            "dim"
        }
    } else if has(3) {
        if has(10) {
            "m7"
        } else {
            "m"
        }
    } else if has(11) {
        "maj7"
    } else if has(10) {
        "7"
    } else {
        ""
    };
    format!("{}{quality}", NOTES[root as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(chords: Vec<Vec<u8>>) -> Vec<String> {
        chords.iter().map(|c| chord_name(c)).collect()
    }

    #[test]
    fn c_major_falling_and_rising() {
        assert_eq!(
            names(diatonic(0, false, false, false)),
            ["C", "F", "Bdim", "Em", "Am", "Dm", "G"]
        );
        assert_eq!(
            names(diatonic(0, false, true, false)),
            ["C", "G", "Dm", "Am", "Em", "Bdim", "F"]
        );
    }

    #[test]
    fn chromatic_visits_all_keys() {
        let mut roots: Vec<u8> = chromatic(0, false, true).iter().map(|c| c[0]).collect();
        roots.sort_unstable();
        roots.dedup();
        assert_eq!(roots.len(), 12);
    }
}
