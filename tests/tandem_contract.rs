// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Jason Maitland
#![allow(dead_code, unused_imports)]
#[path = "../src/app/mod.rs"]
mod app;
#[path = "../src/utils/mod.rs"]
mod utils;
mod sys {
    pub mod midi {
        include!("../src/sys/midi.rs");
    }
    pub mod rotation {
        include!("../src/sys/rotation.rs");
    }
    pub mod settings {
        include!("../src/sys/settings.rs");
    }
    pub mod led {
        include!("../src/sys/led.rs");
    }
    #[path = "../../src/sys/sysex/mod.rs"]
    pub mod sysex;
}
mod driver {
    use crate::sys::midi::MidiPort;
    use std::sync::Mutex;
    pub static MIDI: Mutex<Vec<(MidiPort, Vec<u8>)>> = Mutex::new(Vec::new());
    pub static LED: Mutex<[[u8; 3]; 128]> = Mutex::new([[0; 3]; 128]);
    pub static FLASH: Mutex<[u8; 6144]> = Mutex::new([255; 6144]);
    pub fn send_midi(port: MidiPort, data: &[u8]) {
        MIDI.lock().unwrap().push((port, data.to_vec()));
    }
    pub fn fill(_: u32) {
        LED.lock().unwrap().fill([0; 3]);
    }
    pub fn set_led(i: u8, c: u32) {
        set_rgb_led(
            i,
            (c >> 18) as u8 & 63,
            (c >> 10) as u8 & 63,
            (c >> 2) as u8 & 63,
        );
    }
    pub fn set_rgb_led(i: u8, r: u8, g: u8, b: u8) {
        LED.lock().unwrap()[i as usize] = [r, g, b];
    }
    pub fn set_led_raw(i: u8, r: u8, g: u8, b: u8) {
        set_rgb_led(i, r, g, b);
    }
    pub fn brightness() -> u8 {
        7
    }
    pub fn set_brightness(_: u8) {}
    pub fn highspeed_leds_enabled() -> bool {
        false
    }
    pub fn device_id() -> u8 {
        12
    }
    pub fn flash_size() -> u32 {
        6144
    }
    pub fn prepare_settings_storage(_: usize, _: fn(&[u8]) -> bool) {}
    pub fn read_flash(offset: u32, out: &mut [u8]) {
        out.copy_from_slice(&FLASH.lock().unwrap()[offset as usize..offset as usize + out.len()]);
    }
    pub fn write_flash(offset: u32, data: &[u8]) {
        FLASH.lock().unwrap()[offset as usize..offset as usize + data.len()].copy_from_slice(data);
    }
}
use app::{AftertouchEvent, AppHost, AppId, SurfaceEvent};
use sys::{midi::MidiPort, settings};
fn press(h: &mut AppHost, index: u8, down: bool) {
    h.route_surface_event(SurfaceEvent {
        index,
        pressed: down,
        value: 83,
    });
}
fn messages() -> Vec<(MidiPort, Vec<u8>)> {
    std::mem::take(&mut *driver::MIDI.lock().unwrap())
}
fn mode(h: &mut AppHost, value: Option<u8>) {
    let mut q = vec![240, 0, 32, 41, 2, 12, 14];
    if let Some(v) = value {
        q.push(v)
    }
    q.push(247);
    h.receive_sysex(MidiPort::Midi, &q);
}
#[test]
fn tandem_and_calidaw_shared_mac_iphone_protocol() {
    settings::load();
    let mut host = AppHost::new(AppId::Tandem);
    host.init();
    press(&mut host, 11, true);
    host.route_aftertouch_event(AftertouchEvent {
        index: 11,
        value: 99,
    });
    press(&mut host, 11, false);
    let m = messages();
    assert!(m.contains(&(MidiPort::Midi, vec![144, 48, 83])));
    assert!(m.contains(&(MidiPort::Midi, vec![160, 48, 99])));
    assert!(m.contains(&(MidiPort::Midi, vec![128, 48, 0])));
    // Duplicate boundary pitch has two owners and one final release.
    press(&mut host, 18, true);
    press(&mut host, 21, true);
    press(&mut host, 18, false);
    let m = messages();
    assert_eq!(m.iter().filter(|(_, b)| b == &vec![144, 60, 83]).count(), 1);
    assert!(!m.iter().any(|(_, b)| b[0] == 128));
    press(&mut host, 21, false);
    assert!(messages().contains(&(MidiPort::Midi, vec![128, 60, 0])));
    press(&mut host, 96, true);
    press(&mut host, 11, true);
    press(&mut host, 11, false);
    messages();
    // Calidaw queries the musical port, enables Programmer mode, then receives raw pad/CC input.
    mode(&mut host, None);
    assert_eq!(
        messages(),
        vec![(MidiPort::Midi, vec![240, 0, 32, 41, 2, 12, 14, 0, 247])]
    );
    mode(&mut host, Some(1));
    assert!(host.current == AppId::Programmer);
    assert!(messages().contains(&(MidiPort::Midi, vec![128, 48, 0])));
    mode(&mut host, None);
    assert_eq!(
        messages(),
        vec![(MidiPort::Midi, vec![240, 0, 32, 41, 2, 12, 14, 1, 247])]
    );
    for address in 11..=98 {
        if app::tandem::grid_slot(address).is_some() || address % 10 == 9 || address >= 91 {
            press(&mut host, address, true);
            press(&mut host, address, false);
        }
    }
    let m = messages();
    assert!(m.contains(&(MidiPort::Midi, vec![144, 11, 83])));
    assert!(m.contains(&(MidiPort::Midi, vec![176, 19, 83])));
    assert!(m.contains(&(MidiPort::Midi, vec![176, 96, 83])));
    press(&mut host, 95, true);
    for _ in 0..600 {
        host.route_tick_event();
    }
    assert!(host.current == AppId::Programmer);
    press(&mut host, 95, false);
    host.receive_sysex(
        MidiPort::Midi,
        &[240, 0, 32, 41, 2, 12, 3, 3, 11, 127, 64, 0, 247],
    );
    assert_eq!(driver::LED.lock().unwrap()[11], [63, 32, 0]);
    host.receive_sysex(MidiPort::Midi, &[240, 0, 32, 41, 2, 12, 3, 2, 99, 5, 247]);
    for _ in 0..500 {
        host.route_tick_event();
    }
    assert!(driver::LED.lock().unwrap()[99][0] > 0);
    // Restoration releases raw held pads before returning to local notes.
    press(&mut host, 11, true);
    messages();
    mode(&mut host, Some(0));
    assert!(messages().contains(&(MidiPort::Midi, vec![144, 11, 0])));
    assert!(host.current == AppId::Tandem);
    press(&mut host, 94, true);
    press(&mut host, 97, true);
    press(&mut host, 91, true);
    for _ in 0..1000 {
        host.route_tick_event();
    }
    let saved = settings::with(|s| s.tandem);
    settings::update(|s| s.tandem = [0, 0, 3, 7]);
    settings::load();
    assert_eq!(settings::with(|s| s.tandem), saved);
    // Legacy image has no Tandem extension and retains its existing custom settings.
    driver::FLASH.lock().unwrap()[1169..].fill(255);
    settings::load();
    assert_eq!(settings::with(|s| s.tandem), [0, 0, 3, 7]);
    for root in 0..12 {
        for scale in 0..3 {
            for octave in 0..9 {
                for slot in 0..64 {
                    for chord in 0..8 {
                        if let Some(n) = app::tandem::pitch([root, scale, octave, 7], slot, chord) {
                            assert!(n < 128);
                        }
                    }
                }
            }
        }
    }
}
