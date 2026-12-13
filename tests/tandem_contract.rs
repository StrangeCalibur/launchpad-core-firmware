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
        3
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
    reset();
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
    press(&mut host, 97, false);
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
    assert_eq!(settings::with(|s| s.tandem), [0, 0, 3, 11]);
    for root in 0..12 {
        for scale in 0..8 {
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

fn tick(host: &mut AppHost, count: usize) {
    for _ in 0..count {
        host.route_tick_event();
    }
}

#[test]
fn initial_frame_survives_boot_and_pending_session_hold() {
    for initial in [AppId::Boot, AppId::Tandem] {
        settings::load();
        let mut host = AppHost::new(initial);
        host.init();
        if initial == AppId::Tandem {
            press(&mut host, 95, true);
            tick(&mut host, 499);
        }
        messages();
        mode(&mut host, None);
        assert_eq!(messages()[0].1[7], 0);
        mode(&mut host, Some(1));
        assert!(host.current == AppId::Programmer);
        let mut frame = vec![240, 0, 32, 41, 2, 12, 3];
        for address in 11..=99 {
            if app::tandem::grid_slot(address).is_some() || address % 10 == 9 || address >= 91 {
                frame.extend([3, address, 127, 64, 0]);
            }
        }
        frame.push(247);
        assert_eq!(frame.len(), 413);
        let mut packets = [midi::UsbMidiPacket::empty(); 150];
        let count = midi::encode_usb_midi_packets(1, &frame, &mut packets).unwrap();
        assert_eq!(count, 138);
        let mut rx = midi::SysexReceiver::new();
        let mut completed = 0;
        for packet in &packets[..count] {
            midi::parse_usb_midi_packet(
                &packet.data,
                &mut rx,
                &mut |_| panic!("unexpected MIDI"),
                &mut |msg| {
                    assert_eq!(msg.port, MidiPort::Midi);
                    assert_eq!(&msg.data[..msg.len], frame.as_slice());
                    host.receive_sysex(msg.port, &msg.data[..msg.len]);
                    completed += 1;
                    true
                },
            );
        }
        assert_eq!(completed, 1);
        tick(&mut host, 6000);
        assert!(host.current == AppId::Programmer);
        for data in frame[7..].chunks_exact(5) {
            assert_eq!(driver::LED.lock().unwrap()[data[1] as usize], [63, 32, 0]);
        }
        mode(&mut host, Some(0));
        assert!(host.current == AppId::Tandem);
    }
}

#[path = "../src/sys/driver/common/usb/midi.rs"]
mod midi;
#[path = "../src/sys/driver/common/usb/queues.rs"]
mod queues;

fn reset() {
    driver::FLASH.lock().unwrap().fill(255);
    sys::led::clear();
    settings::load();
    // Keep regression exercises on the first release's exact geometry.
    settings::update(|s| s.tandem = [0, 0, 3, 7]);
    settings::save();
    messages();
}

fn instrument() -> AppHost {
    reset();
    let mut host = AppHost::new(AppId::Tandem);
    host.init();
    host
}

fn tap(h: &mut AppHost, index: u8) {
    press(h, index, true);
    press(h, index, false);
}

fn pressure(h: &mut AppHost, index: u8, value: u8) {
    h.route_aftertouch_event(AftertouchEvent { index, value });
}

fn expect(expected: &[[u8; 3]]) {
    let actual = messages();
    let wanted: Vec<_> = expected
        .iter()
        .map(|b| (MidiPort::Midi, b.to_vec()))
        .collect();
    assert_eq!(actual, wanted);
}

fn editor(h: &mut AppHost) {
    press(h, 97, true);
    tick(h, 300);
}

#[test]
fn shared_tones_survive_live_revoicing_and_latched_changes() {
    let mut h = instrument();
    tap(&mut h, 29); // C E G
    for i in 11..=13 {
        h.route_surface_event(SurfaceEvent {
            index: i,
            pressed: true,
            value: 60 + i,
        });
    }
    pressure(&mut h, 13, 90);
    expect(&[[144, 48, 71], [144, 52, 72], [144, 55, 73], [160, 55, 90]]);
    tap(&mut h, 49); // E G B. E and G change owner with no new attack.
    expect(&[[128, 48, 0], [160, 55, 0], [144, 59, 73], [160, 59, 90]]);
    tap(&mut h, 49);
    expect(&[]);
    tap(&mut h, 96);
    for i in 11..=13 {
        press(&mut h, i, false);
    }
    expect(&[[160, 59, 0]]);
    tap(&mut h, 29);
    expect(&[[128, 59, 0], [144, 48, 71]]);
    press(&mut h, 14, true);
    expect(&[[144, 60, 83]]);
    tap(&mut h, 96);
    expect(&[[128, 48, 0], [128, 52, 0], [128, 55, 0]]);
    press(&mut h, 14, false);
    expect(&[[128, 60, 0]]);
}

#[test]
fn overlap_uses_strongest_pressure_and_releases_last_owner() {
    let mut h = instrument();
    press(&mut h, 18, true);
    let strike = driver::LED.lock().unwrap()[18];
    press(&mut h, 21, true);
    pressure(&mut h, 18, 110);
    assert!(driver::LED.lock().unwrap()[18][0] > strike[0]);
    pressure(&mut h, 21, 42);
    pressure(&mut h, 18, 110);
    expect(&[[144, 60, 83], [160, 60, 110]]);
    press(&mut h, 18, false);
    pressure(&mut h, 18, 127);
    expect(&[[160, 60, 42]]);
    press(&mut h, 21, false);
    expect(&[[128, 60, 0]]);
    settings::update(|s| {
        s.aftertouch_mode = 2;
        s.velocity_enabled = 0;
    });
    press(&mut h, 11, true);
    press(&mut h, 12, true);
    pressure(&mut h, 11, 99);
    pressure(&mut h, 12, 75);
    press(&mut h, 11, false);
    tap(&mut h, 98);
    assert_eq!(
        messages().into_iter().map(|m| m.1).collect::<Vec<_>>(),
        vec![
            vec![144, 48, 127],
            vec![144, 50, 127],
            vec![208, 99],
            vec![128, 48, 0],
            vec![208, 75],
            vec![128, 50, 0],
            vec![208, 0]
        ]
    );
}

#[test]
fn split_retunes_harmony_while_melody_keeps_playing() {
    let mut h = instrument();
    editor(&mut h);
    tap(&mut h, 53);
    press(&mut h, 97, false);
    expect(&[]);
    press(&mut h, 12, true);
    press(&mut h, 16, true);
    expect(&[[144, 26, 83], [144, 50, 83]]);
    tap(&mut h, 29);
    expect(&[[128, 26, 0], [144, 28, 83]]);
    tap(&mut h, 69);
    expect(&[[128, 28, 0], [144, 35, 83]]);
    editor(&mut h);
    press(&mut h, 12, false); // original player still owns this release
    expect(&[[128, 35, 0]]);
    tap(&mut h, 51); // both halves now follow V
    expect(&[[128, 50, 0], [144, 59, 83]]);
    press(&mut h, 97, false);
    press(&mut h, 16, false);
    expect(&[[128, 59, 0]]);
}

#[test]
fn transposition_crosses_octaves_and_invalid_latches_never_resurrect() {
    let mut h = instrument();
    tap(&mut h, 96);
    tap(&mut h, 11);
    tap(&mut h, 93);
    assert_eq!(settings::with(|s| s.tandem), [11, 0, 2, 7]);
    tap(&mut h, 94);
    expect(&[
        [144, 48, 83],
        [128, 48, 0],
        [144, 47, 83],
        [128, 47, 0],
        [144, 48, 83],
    ]);
    tap(&mut h, 98);
    tap(&mut h, 92);
    tap(&mut h, 78);
    assert!(messages().iter().any(|(_, b)| b == &[144, 120, 83]));
    tap(&mut h, 91);
    expect(&[[128, 120, 0]]);
    assert_eq!(driver::LED.lock().unwrap()[78], [0; 3]);
    tap(&mut h, 92);
    expect(&[]);
}

#[test]
fn presets_survive_reboot_and_corruption_is_isolated() {
    let mut h = instrument();
    let original = *driver::FLASH.lock().unwrap();
    editor(&mut h);
    for (i, key) in [11, 21, 12, 22, 13, 14, 24, 15].into_iter().enumerate() {
        tap(&mut h, key);
        tap(&mut h, 31 + i as u8);
        tap(&mut h, 41 + i as u8);
        tap(&mut h, 61 + i as u8);
        let store = 71 + i as u8;
        press(&mut h, store, true);
        tick(&mut h, 599);
        assert_eq!(settings::with(|s| s.tandem_presets[i]), [0; 4]);
        tick(&mut h, 1);
        press(&mut h, store, false);
        assert_eq!(
            settings::with(|s| s.tandem_presets[i]),
            [i as u8, i as u8, i as u8 + 1, i as u8 + 1]
        );
    }
    tap(&mut h, 81);
    press(&mut h, 78, true);
    tick(&mut h, 599);
    press(&mut h, 97, false);
    press(&mut h, 78, false);
    expect(&[]);
    press(&mut h, 11, true);
    tick(&mut h, 2000);
    assert_eq!(*driver::FLASH.lock().unwrap(), original);
    press(&mut h, 11, false);
    tick(&mut h, 1000);
    assert_eq!(driver::FLASH.lock().unwrap()[..1169], original[..1169]);
    settings::load();
    assert_eq!(settings::with(|s| s.tandem), [0, 0, 1, 1]);
    assert_eq!(settings::with(|s| s.tandem_presets[7]), [7, 7, 8, 8]);
    driver::FLASH.lock().unwrap()[1169 + 12 + 5] ^= 1;
    settings::load();
    assert_eq!(settings::with(|s| s.tandem_presets[0]), [0; 4]);
    assert_eq!(settings::with(|s| s.tandem_presets[7]), [7, 7, 8, 8]);
    h = AppHost::new(AppId::Tandem);
    h.init();
    editor(&mut h);
    tap(&mut h, 88);
    tap(&mut h, 81);
    press(&mut h, 97, false);
    assert_eq!(settings::with(|s| s.tandem), [7, 7, 8, 8]);
}

#[test]
fn cycle_scales_and_cancel_editor_on_host_takeover() {
    let mut h = instrument();
    for i in 1..=8 {
        tap(&mut h, 97);
        assert_eq!(settings::with(|s| s.tandem[1]), i % 8);
        if i == 2 || i == 6 || i == 7 {
            assert_eq!(driver::LED.lock().unwrap()[89], [0; 3]);
            tap(&mut h, 89);
            tap(&mut h, 11);
            expect(&[[144, 48, 83], [128, 48, 0]]);
        }
    }
    editor(&mut h);
    press(&mut h, 71, true);
    tick(&mut h, 599);
    mode(&mut h, Some(1));
    tick(&mut h, 600);
    mode(&mut h, Some(0));
    press(&mut h, 97, false);
    press(&mut h, 71, false);
    tap(&mut h, 11);
    expect(&[[144, 48, 83], [128, 48, 0]]);
    assert_eq!(settings::with(|s| s.tandem_presets[0]), [0; 4]);
}

#[cfg(target_arch = "wasm32")]
#[path = "../tools/tandem-preview.rs"]
mod preview;

#[test]
fn fresh_install_plays_all_pads_and_v1_settings_retain_geometry() {
    reset();
    driver::FLASH.lock().unwrap()[1181..].fill(255);
    settings::load();
    assert_eq!(settings::with(|s| s.tandem), [0, 0, 3, 7]);
    assert_eq!(settings::with(|s| s.tandem_presets), [[0; 4]; 8]);
    driver::FLASH.lock().unwrap().fill(255);
    settings::load();
    let mut h = AppHost::new(AppId::Tandem);
    h.init();
    let config = settings::with(|s| s.tandem);
    assert_eq!(config, [0, 0, 3, 11]);
    for slot in 0..64 {
        let key = (11 + slot / 8 * 10 + slot % 8) as u8;
        let note = app::tandem::pitch(config, slot, 0).unwrap();
        assert_ne!(driver::LED.lock().unwrap()[key as usize], [0; 3]);
        tap(&mut h, key);
        expect(&[[144, note, 83], [128, note, 0]]);
    }
    for chord in 1..8 {
        for slot in (0..64).filter(|i| i % 8 >= 4) {
            assert_eq!(
                app::tandem::pitch(config, slot, 0),
                app::tandem::pitch(config, slot, chord)
            );
        }
    }
}

#[test]
fn dense_retunes_fit_usb_and_leave_no_orphan_notes() {
    let mut h = instrument();
    editor(&mut h);
    tap(&mut h, 33); // chromatic, no overlap, MIDI 12..75
    tap(&mut h, 48);
    for _ in 0..3 {
        tap(&mut h, 92);
    }
    press(&mut h, 97, false);
    for i in 0..64 {
        let key = 11 + i / 8 * 10 + i % 8;
        press(&mut h, key, true);
        pressure(&mut h, key, 127);
    }
    let mut active = [false; 128];
    let mut verify = |events: Vec<(MidiPort, Vec<u8>)>| {
        let mut q = queues::UsbQueues::new();
        for (port, msg) in events {
            let mut encoded = [midi::UsbMidiPacket::empty(); 1];
            assert_eq!(
                midi::encode_usb_midi_packets(port.as_cable(), &msg, &mut encoded),
                Ok(1)
            );
            assert!(q.midi_tx.push(encoded[0]));
            let on = &mut active[msg[1] as usize];
            match msg[0] {
                128 => {
                    assert!(*on);
                    *on = false;
                }
                144 => {
                    assert!(!*on);
                    *on = true;
                }
                160 => assert!(*on),
                _ => panic!("unexpected event"),
            }
        }
        active.iter().filter(|&&on| on).count()
    };
    assert_eq!(verify(messages()), 64);
    for key in [91, 91, 91, 91, 92, 93, 94, 97, 29, 69, 49, 19] {
        tap(&mut h, key);
        verify(messages());
    }
    h.route_midi_event(app::MidiEvent {
        port: MidiPort::Midi,
        status: 176,
        data1: 123,
        data2: 0,
    });
    assert_eq!(verify(messages()), 0);
}
