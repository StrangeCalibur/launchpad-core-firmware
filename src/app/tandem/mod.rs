// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Jason Maitland

mod layout;
mod lights;
mod voices;

use crate::app::{AftertouchEvent, App, MidiEvent, SurfaceEvent};
use crate::sys::settings;
use layout::{SCALES, chords, transpose};
pub use layout::{grid_slot, pitch};
use voices::Voices;

const EDIT_TICKS: u16 = 300;
const STORE_TICKS: u16 = 600;
const SAVE_TICKS: u16 = 1000;
const ROOT_KEYS: [u8; 12] = [11, 21, 12, 22, 13, 14, 24, 15, 25, 16, 26, 17];

pub struct TandemApp {
    voices: Voices,
    hold: bool,
    chord: u8,
    custom_ticks: Option<u16>,
    store: Option<(u8, u16)>,
    save_ticks: u16,
}

impl TandemApp {
    pub const fn new() -> Self {
        Self {
            voices: Voices::new(),
            hold: false,
            chord: 0,
            custom_ticks: None,
            store: None,
            save_ticks: 0,
        }
    }

    fn editing(&self) -> bool {
        self.custom_ticks == Some(EDIT_TICKS)
    }

    fn change_tuning(&mut self, config: [u8; 4]) {
        if config == settings::with(|s| s.tandem) {
            return;
        }
        settings::update(|s| s.tandem = config);
        self.save_ticks = SAVE_TICKS;
        self.remap();
    }

    fn remap(&mut self) {
        let config = settings::with(|s| s.tandem);
        if self.chord > chords(config[1]) {
            self.chord = 0;
        }
        self.voices.remap(config, self.chord);
        self.draw();
    }

    fn save_pending(&mut self) {
        if self.save_ticks != 0 {
            settings::save();
            self.save_ticks = 0;
        }
    }

    fn edit_pad(&mut self, address: u8) {
        self.store = None;
        let mut config = settings::with(|s| s.tandem);
        match address {
            31..=38 => config[1] = address - 31,
            41..=48 => config[3] = address - 40,
            51..=53 => config[3] = address - 42,
            61..=68 => config[2] = address - 60,
            71..=78 => self.store = Some((address, STORE_TICKS)),
            81..=88 => {
                let preset = settings::with(|s| s.tandem_presets[(address - 81) as usize]);
                if preset[3] != 0 {
                    config = preset;
                }
            }
            _ => {
                if let Some(root) = ROOT_KEYS.iter().position(|&key| key == address) {
                    config[0] = root as u8;
                }
            }
        }
        if config == settings::with(|s| s.tandem) {
            self.draw();
        } else {
            self.change_tuning(config);
        }
    }

    fn grid_event(&mut self, slot: usize, event: SurfaceEvent) {
        // A finger put down before opening the editor still owns its release.
        if !event.pressed && self.voices.pads[slot].down {
            self.voices.lift(slot, self.hold);
        } else if self.editing() {
            if event.pressed {
                self.edit_pad(event.index);
            } else if self
                .store
                .is_some_and(|(address, _)| address == event.index)
            {
                self.store = None;
                self.draw();
            }
            return;
        } else if event.pressed {
            self.voices.press(slot, event.value, self.hold);
        }
        if !self.editing() {
            self.draw_pad(slot);
        }
    }
}

impl App for TandemApp {
    fn on_enter(&mut self) {
        self.remap();
    }

    fn on_exit(&mut self) {
        self.voices.silence();
        self.custom_ticks = None;
        self.store = None;
        self.save_pending();
    }

    fn on_surface(&mut self, event: SurfaceEvent) {
        if let Some(slot) = grid_slot(event.index) {
            self.grid_event(slot, event);
            return;
        }
        let mut config = settings::with(|s| s.tandem);
        if event.index == 97 {
            if event.pressed {
                self.custom_ticks.get_or_insert(0);
            } else if let Some(elapsed) = self.custom_ticks.take() {
                self.store = None;
                if elapsed < EDIT_TICKS {
                    config[1] = (config[1] + 1) % SCALES.len() as u8;
                    self.change_tuning(config);
                } else {
                    self.draw();
                }
            }
            return;
        }
        if !event.pressed {
            return;
        }
        self.store = None;
        match event.index {
            96 => {
                self.hold = !self.hold;
                if !self.hold {
                    self.voices.release_latches();
                }
                self.draw();
            }
            19 | 29 | 39 | 49 | 59 | 69 | 79 | 89 => {
                let chord = (event.index - 19) / 10;
                if chord <= chords(config[1]) {
                    self.chord = chord;
                    self.remap();
                }
            }
            91..=94 => {
                let delta = [12, -12, -1, 1][(event.index - 91) as usize];
                transpose(&mut config, delta);
                self.change_tuning(config);
            }
            98 => {
                self.voices.silence();
                self.save_pending();
                self.draw();
            }
            _ => {}
        }
    }

    fn on_aftertouch(&mut self, event: AftertouchEvent) {
        if let Some(slot) = grid_slot(event.index) {
            self.voices.pressure(slot, event.value);
            if !self.editing() {
                self.draw_pad(slot);
            }
        }
    }

    fn on_midi(&mut self, event: MidiEvent) {
        if event.status & 0xf0 == 0xb0 && matches!(event.data1, 120 | 123) {
            self.voices.silence();
            self.draw();
        }
    }

    fn on_tick(&mut self) {
        if let Some(elapsed) = self.custom_ticks {
            if elapsed < EDIT_TICKS {
                self.custom_ticks = Some(elapsed + 1);
                if self.editing() {
                    self.draw();
                }
            }
        }
        if let Some((address, remaining)) = self.store {
            if remaining == 1 {
                settings::update(|s| s.tandem_presets[(address - 71) as usize] = s.tandem);
                self.save_ticks = SAVE_TICKS;
                self.store = None;
                self.draw();
            } else {
                self.store = Some((address, remaining - 1));
            }
        }
        // External flash erases block input scanning. Wait for a quiet second.
        if self.save_ticks != 0 {
            if self.voices.playing() || self.editing() {
                self.save_ticks = SAVE_TICKS;
            } else if self.save_ticks == 1 {
                self.save_pending();
                self.draw();
            } else {
                self.save_ticks -= 1;
            }
        }
    }
}
