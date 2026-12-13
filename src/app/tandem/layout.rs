// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Jason Maitland

// Stored scale IDs 0..2 and layout IDs 1..8 retain their original meanings.
pub(super) const SCALES: [&[u8]; 8] = [
    &[0, 2, 4, 5, 7, 9, 11],                 // major
    &[0, 2, 3, 5, 7, 8, 10],                 // natural minor
    &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], // chromatic
    &[0, 2, 3, 5, 7, 9, 10],                 // Dorian
    &[0, 2, 4, 5, 7, 9, 10],                 // Mixolydian
    &[0, 2, 3, 5, 7, 8, 11],                 // harmonic minor
    &[0, 3, 5, 7, 10],                       // minor pentatonic
    &[0, 2, 4, 7, 9],                        // major pentatonic
];
pub(super) const SPLIT_OVERLAP: u8 = 9;
pub(super) const SPLIT_SEPARATE: u8 = 10;
pub(super) const SPLIT_MELODY: u8 = 11;

pub(super) fn chords(scale: u8) -> u8 {
    if scale == 2 {
        0
    } else {
        SCALES[scale as usize].len() as u8
    }
}

pub fn grid_slot(address: u8) -> Option<usize> {
    let row = address / 10;
    let col = address % 10;
    if (1..=8).contains(&row) && (1..=8).contains(&col) {
        Some(((row - 1) * 8 + col - 1) as usize)
    } else {
        None
    }
}

pub(super) fn address(slot: usize) -> u8 {
    (11 + slot / 8 * 10 + slot % 8) as u8
}

pub fn pitch([root, scale, octave, layout]: [u8; 4], slot: usize, chord: u8) -> Option<u8> {
    if slot >= 64 || scale as usize >= SCALES.len() || chord > chords(scale) {
        return None;
    }
    let intervals = SCALES[scale as usize];
    let row = slot / 8;
    let col = slot % 8;
    let split = layout >= SPLIT_OVERLAP;
    let step = match layout {
        SPLIT_OVERLAP | SPLIT_MELODY => 3,
        SPLIT_SEPARATE => 4,
        _ => layout as usize,
    };
    let cell = row * step + if split { col % 4 } else { col };
    let degree = if chord == 0 || (layout == SPLIT_MELODY && col >= 4) {
        cell
    } else {
        cell / 3 * intervals.len() + cell % 3 * 2 + chord as usize - 1
    };
    let mut note = (octave as i16 + 1) * 12
        + root as i16
        + (degree / intervals.len()) as i16 * 12
        + intervals[degree % intervals.len()] as i16;
    if split && col < 4 {
        note -= 24;
    }
    // Keep missing pitches dark. Folding them onto the endpoints creates
    // whole rows that appear playable but all strike the same note.
    (0..=127).contains(&note).then_some(note as u8)
}

// A semitone across B/C must cross the octave boundary too.
pub(super) fn transpose(config: &mut [u8; 4], change: i16) {
    let base = config[2] as i16 * 12 + config[0] as i16 + change;
    if (0..108).contains(&base) {
        config[0] = (base % 12) as u8;
        config[2] = (base / 12) as u8;
    }
}
