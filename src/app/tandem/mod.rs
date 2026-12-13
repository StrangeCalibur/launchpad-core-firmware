// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Jason Maitland

use crate::app::{AftertouchEvent, App, MidiEvent, SurfaceEvent};
use crate::driver;
use crate::sys::midi::MidiPort;
use crate::sys::{led, settings};

pub fn grid_slot(address: u8) -> Option<usize> {
    let row = address / 10;
    let col = address % 10;
    if (1..=8).contains(&row) && (1..=8).contains(&col) {
        Some(((row - 1) * 8 + col - 1) as usize)
    } else {
        None
    }
}

pub fn pitch(config: [u8; 4], slot: usize, chord: u8) -> Option<u8> {
    const MAJOR: [u8; 7] = [0, 2, 4, 5, 7, 9, 11];
    const MINOR: [u8; 7] = [0, 2, 3, 5, 7, 8, 10];
    let degree = slot / 8 * config[3] as usize + slot % 8;
    let note = if config[1] == 2 {
        degree
    } else {
        let scale = if config[1] == 0 { MAJOR } else { MINOR };
        let degree = if chord == 0 {
            degree
        } else {
            degree / 3 * 7 + degree % 3 * 2 + chord as usize - 1
        };
        degree / 7 * 12 + scale[degree % 7] as usize
    } + (config[2] as usize + 1) * 12
        + config[0] as usize;
    (note < 128).then_some(note as u8)
}

const COLOURS: [[u8; 3]; 12] = [
    [126, 62, 93],
    [74, 118, 102],
    [55, 89, 127],
    [124, 77, 71],
    [127, 110, 41],
    [93, 77, 127],
    [103, 117, 66],
    [46, 112, 75],
    [117, 72, 124],
    [127, 76, 48],
    [76, 77, 127],
    [51, 114, 119],
];

pub struct TandemApp {
    notes: [Option<u8>; 64],
    down: [bool; 64],
    hold: bool,
    chord: u8,
    save_ticks: u16,
}

impl TandemApp {
    pub const fn new() -> Self {
        Self {
            notes: [None; 64],
            down: [false; 64],
            hold: false,
            chord: 0,
            save_ticks: 0,
        }
    }

    fn release(&mut self, slot: usize) {
        if let Some(note) = self.notes[slot].take() {
            // Overlapping rows can own the same pitch. Release its last owner.
            if !self.notes.contains(&Some(note)) {
                driver::send_midi(MidiPort::Midi, &[0x80, note, 0]);
            }
        }
    }

    fn release_all(&mut self) {
        for slot in 0..64 {
            self.release(slot);
        }
        self.down.fill(false);
    }

    fn draw(&self) {
        let config = settings::with(|s| s.tandem);
        for slot in 0..64 {
            let address = ((slot / 8 + 1) * 10 + slot % 8 + 1) as u8;
            let Some(note) = pitch(config, slot, self.chord) else {
                led::set_raw(address, 0);
                continue;
            };
            let colour = COLOURS[note as usize % 12];
            let tint = if self.notes[slot].is_some() {
                127
            } else {
                18 + note / 12
            };
            let c = colour.map(|v| ((v as u32 * tint as u32 * 63 + 8064) / 16129) as u8);
            led::set_rgb_raw(address, c[0], c[1], c[2]);
        }
        for i in 0..8 {
            led::set_raw(
                19 + i * 10,
                if self.chord == i { 0x30c090 } else { 0x082018 },
            );
        }
        for i in 91..=94 {
            led::set_raw(i, 0x203050);
        }
        led::set_raw(96, if self.hold { 0x30f090 } else { 0x082018 });
        led::set_raw(97, [0x2050c0, 0x8040c0, 0xc08020][config[1] as usize]);
        led::set_raw(
            98,
            if self.save_ticks > 0 {
                0xc08020
            } else {
                0x103020
            },
        );
    }
}

impl App for TandemApp {
    fn on_enter(&mut self) {
        self.draw();
    }
    fn on_exit(&mut self) {
        self.release_all();
        if self.save_ticks > 0 {
            settings::save();
            self.save_ticks = 0;
        }
    }
    fn on_surface(&mut self, event: SurfaceEvent) {
        if let Some(slot) = grid_slot(event.index) {
            if event.pressed {
                if self.down[slot] {
                    return;
                }
                self.down[slot] = true;
                if self.hold && self.notes[slot].is_some() {
                    self.release(slot);
                } else if let Some(note) = pitch(settings::with(|s| s.tandem), slot, self.chord) {
                    let already_playing = self.notes.contains(&Some(note));
                    self.notes[slot] = Some(note);
                    if !already_playing {
                        driver::send_midi(MidiPort::Midi, &[0x90, note, event.value.clamp(1, 127)]);
                    }
                }
            } else {
                self.down[slot] = false;
                if !self.hold {
                    self.release(slot);
                }
            }
            self.draw();
            return;
        }
        if !event.pressed {
            return;
        }
        match event.index {
            96 => {
                self.hold = !self.hold;
                if !self.hold {
                    self.release_all();
                }
            }
            19 | 29 | 39 | 49 | 59 | 69 | 79 | 89 => {
                self.release_all();
                self.chord = (event.index - 19) / 10;
            }
            91..=94 | 97 => {
                self.release_all();
                settings::update(|s| match event.index {
                    91 => s.tandem[2] = (s.tandem[2] + 1).min(8),
                    92 => s.tandem[2] = s.tandem[2].saturating_sub(1),
                    93 => s.tandem[0] = (s.tandem[0] + 11) % 12,
                    94 => s.tandem[0] = (s.tandem[0] + 1) % 12,
                    _ => s.tandem[1] = (s.tandem[1] + 1) % 3,
                });
                self.save_ticks = 1000;
            }
            98 => {
                self.release_all();
                settings::save();
                self.save_ticks = 0;
            }
            _ => {}
        }
        self.draw();
    }
    fn on_aftertouch(&mut self, event: AftertouchEvent) {
        if let Some(slot) = grid_slot(event.index) {
            if let Some(note) = self.notes[slot] {
                driver::send_midi(MidiPort::Midi, &[0xa0, note, event.value.min(127)]);
            }
        }
    }
    fn on_midi(&mut self, event: MidiEvent) {
        if event.status & 0xf0 == 0xb0 && matches!(event.data1, 120 | 123) {
            self.release_all();
            self.draw();
        }
    }
    fn on_tick(&mut self) {
        if self.save_ticks > 0 {
            self.save_ticks -= 1;
            if self.save_ticks == 0 {
                settings::save();
                self.draw();
            }
        }
    }
}
