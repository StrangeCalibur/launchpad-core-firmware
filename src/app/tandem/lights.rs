// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Jason Maitland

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

use super::{
    ROOT_KEYS, TandemApp,
    layout::{address, chords},
};
use crate::sys::{led, settings};

const SCALE_LIGHTS: [u32; 8] = [
    0x2050c0, 0x8040c0, 0xc08020, 0x00c090, 0xc0c020, 0xd04050, 0x40a0e0, 0xf08030,
];

fn pitch_light(address: u8, note: u8, intensity: u8) {
    let c = COLOURS[note as usize % 12]
        .map(|v| ((v as u32 * intensity as u32 * 63 + 8064) / 16129) as u8);
    led::set_rgb_raw(address, c[0], c[1], c[2]);
}

impl TandemApp {
    pub(super) fn draw_pad(&self, slot: usize) {
        let index = address(slot);
        let Some(note) = self.voices.pitches[slot] else {
            led::set_raw(index, 0);
            return;
        };
        let pad = self.voices.pads[slot];
        let intensity = if pad.velocity == 0 {
            18 + note / 12
        } else if !pad.down {
            55
        } else {
            76 + pad.velocity / 8 + pad.pressure * 2 / 7
        };
        pitch_light(index, note, intensity);
    }

    fn draw_editor(&self, [root, scale, octave, layout]: [u8; 4]) {
        for slot in 0..64 {
            led::set_raw(address(slot), 0);
        }
        for (note, &key) in ROOT_KEYS.iter().enumerate() {
            pitch_light(
                key,
                note as u8,
                if note == root as usize { 127 } else { 30 },
            );
        }
        for i in 0..8 {
            led::set_raw(
                31 + i,
                if scale == i {
                    0xffffff
                } else {
                    SCALE_LIGHTS[i as usize]
                },
            );
            led::set_raw(41 + i, if layout == i + 1 { 0x30ffd0 } else { 0x083828 });
            led::set_raw(61 + i, if i < octave { 0x4090e0 } else { 0x081828 });
            let armed = self.store.is_some_and(|(key, _)| key == 71 + i);
            led::set_raw(71 + i, if armed { 0xff9020 } else { 0x501808 });
            let preset = settings::with(|s| s.tandem_presets[i as usize]);
            if preset[3] == 0 {
                led::set_raw(81 + i, 0x0c1010);
            } else if preset == [root, scale, octave, layout] {
                led::set_raw(81 + i, 0xffffff);
            } else {
                pitch_light(81 + i, preset[0], 80);
            }
        }
        for i in 0..3 {
            led::set_raw(51 + i, if layout == 9 + i { 0xff88cc } else { 0x482038 });
        }
    }

    pub(super) fn draw(&self) {
        let config = settings::with(|s| s.tandem);
        if self.editing() {
            self.draw_editor(config);
        } else {
            for slot in 0..64 {
                self.draw_pad(slot);
            }
        }
        for i in 0..8 {
            let colour = if self.chord == i {
                0x30c090
            } else if i <= chords(config[1]) {
                0x082018
            } else {
                0
            };
            led::set_raw(19 + i * 10, colour);
        }
        for i in 91..=94 {
            led::set_raw(i, 0x203050);
        }
        led::set_raw(96, if self.hold { 0x30f090 } else { 0x082018 });
        led::set_raw(
            97,
            if self.editing() {
                0xffffff
            } else {
                SCALE_LIGHTS[config[1] as usize]
            },
        );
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
