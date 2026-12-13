// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2025-2026 Anthony Hofmeister

use crate::app::apptrait::App;
use crate::app::events::{AftertouchEvent, MidiEvent, SurfaceEvent};
use crate::driver;
use crate::sys::midi::MidiPort;
use crate::sys::{led, settings};

pub struct ProgrammerApp {
    down: [bool; 100],
    rotation: crate::sys::rotation::Rotation,
}

impl ProgrammerApp {
    pub const fn new() -> Self {
        Self {
            down: [false; 100],
            rotation: crate::sys::rotation::Rotation::Default,
        }
    }
}

impl App for ProgrammerApp {
    fn on_enter(&mut self) {
        self.rotation = crate::sys::rotation::get();
        crate::sys::rotation::set(crate::sys::rotation::Rotation::Default);
        led::clear();
    }

    fn on_exit(&mut self) {
        for index in 0..100 {
            if self.down[index] {
                let status = if index % 10 == 9 || index >= 90 {
                    0xb0
                } else {
                    0x90
                };
                driver::send_midi(MidiPort::Midi, &[status, index as u8, 0]);
            }
        }
        self.down.fill(false);
        crate::sys::rotation::set(self.rotation);
    }

    fn on_surface(&mut self, event: SurfaceEvent) {
        if event.index as usize >= self.down.len() {
            return;
        }
        self.down[event.index as usize] = event.pressed;
        let velocity = if event.pressed {
            if settings::with(|s| s.velocity_enabled) != 0 {
                event.value.min(127)
            } else {
                127
            }
        } else {
            0
        };

        driver::send_midi(
            MidiPort::Midi,
            &[
                if event.index % 10 == 9 || event.index >= 90 {
                    0xb0
                } else {
                    0x90
                },
                event.index,
                velocity,
            ],
        );
    }

    fn on_midi(&mut self, event: MidiEvent) {
        if event.port != MidiPort::Midi {
            return;
        }

        let idx = event.data1;

        match event.status {
            0x90 => {
                if idx != 0 {
                    led::set_palette(idx, event.data2);
                }
            }
            0x80 => {
                if idx != 0 {
                    led::set_palette(idx, 0);
                }
            }
            0xb0 => {
                if (90..=99).contains(&event.data1) {
                    led::set_palette(event.data1, event.data2);
                }
            }
            _ => {}
        }
    }

    fn on_aftertouch(&mut self, event: AftertouchEvent) {
        match settings::with(|s| s.aftertouch_mode) {
            1 => driver::send_midi(MidiPort::Midi, &[0xa0, event.index, event.value]),
            2 => driver::send_midi(MidiPort::Midi, &[0xd0, event.value]),
            _ => {}
        }
    }

    fn on_tick(&mut self) {}
}
