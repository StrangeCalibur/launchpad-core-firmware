// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Jason Maitland

use super::pitch;
use crate::app::performance::apply_velocity_curve;
use crate::driver;
use crate::sys::{midi::MidiPort, settings};

#[derive(Clone, Copy)]
pub(super) struct Touch {
    pub down: bool,
    pub velocity: u8,
    pub pressure: u8,
}

const EMPTY: Touch = Touch {
    down: false,
    velocity: 0,
    pressure: 0,
};

#[derive(Clone, Copy, Default)]
struct Voice {
    velocity: u8,
    pressure: u8,
}

pub(super) struct Voices {
    pub pads: [Touch; 64],
    pub pitches: [Option<u8>; 64],
    sounding: [Voice; 128],
    channel_pressure: u8,
}

impl Voices {
    pub const fn new() -> Self {
        Self {
            pads: [EMPTY; 64],
            pitches: [None; 64],
            sounding: [Voice {
                velocity: 0,
                pressure: 0,
            }; 128],
            channel_pressure: 0,
        }
    }

    pub fn remap(&mut self, config: [u8; 4], chord: u8) {
        for i in 0..64 {
            self.pitches[i] = pitch(config, i, chord);
            if self.pitches[i].is_none() {
                // A latch that went out of range must not reappear later.
                self.pads[i] = EMPTY;
            }
        }
        self.sync();
    }

    pub fn press(&mut self, slot: usize, value: u8, hold: bool) {
        let pad = &mut self.pads[slot];
        if pad.down || self.pitches[slot].is_none() {
            return;
        }
        pad.down = true;
        pad.velocity = if hold && pad.velocity != 0 {
            0
        } else {
            settings::with(|s| {
                if s.velocity_enabled == 0 {
                    127
                } else {
                    apply_velocity_curve(s.velocity_curve, value).max(1)
                }
            })
        };
        self.sync();
    }

    pub fn lift(&mut self, slot: usize, hold: bool) {
        let pad = &mut self.pads[slot];
        pad.down = false;
        pad.pressure = 0;
        if !hold {
            pad.velocity = 0;
        }
        self.sync();
    }

    pub fn pressure(&mut self, slot: usize, value: u8) {
        let pad = &mut self.pads[slot];
        if pad.down && pad.velocity != 0 && pad.pressure != value {
            pad.pressure = value.min(127);
            self.sync();
        }
    }

    pub fn release_latches(&mut self) {
        for pad in &mut self.pads {
            if !pad.down {
                *pad = EMPTY;
            }
        }
        self.sync();
    }

    pub fn silence(&mut self) {
        self.pads.fill(EMPTY);
        self.sync();
    }

    pub fn playing(&self) -> bool {
        self.pads.iter().any(|pad| pad.velocity != 0)
    }

    // Resolve the entire next chord before touching MIDI. Different fingers can
    // take ownership of a common tone, even when they exchange pitches.
    fn sync(&mut self) {
        let mut next = [Voice::default(); 128];
        let mut channel_pressure = 0;
        for (pad, pitch) in self.pads.iter().zip(self.pitches.iter()) {
            if let Some(note) = pitch {
                let voice = &mut next[*note as usize];
                voice.velocity = voice.velocity.max(pad.velocity);
                voice.pressure = voice.pressure.max(pad.pressure);
                channel_pressure = u8::max(channel_pressure, pad.pressure);
            }
        }
        for (i, old) in self.sounding.iter().enumerate() {
            if old.velocity != 0 && next[i].velocity == 0 {
                driver::send_midi(MidiPort::Midi, &[0x80, i as u8, 0]);
            }
        }
        let mode = settings::with(|s| s.aftertouch_mode);
        for (i, voice) in next.iter().enumerate() {
            if voice.velocity == 0 {
                continue;
            }
            let old = self.sounding[i];
            if old.velocity == 0 {
                driver::send_midi(MidiPort::Midi, &[0x90, i as u8, voice.velocity]);
            }
            if mode == 1 && old.pressure != voice.pressure {
                driver::send_midi(MidiPort::Midi, &[0xa0, i as u8, voice.pressure]);
            }
        }
        if mode == 2 && self.channel_pressure != channel_pressure {
            driver::send_midi(MidiPort::Midi, &[0xd0, channel_pressure]);
        }
        self.channel_pressure = channel_pressure;
        self.sounding = next;
    }
}
