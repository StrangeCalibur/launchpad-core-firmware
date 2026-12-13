// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Jason Maitland
// Compile the contract harness for WebAssembly. Only the simulated driver,
// browser event adapter and read-only pad labels live outside the firmware.
use super::*;
use app::{App, tandem::TandemApp};
use std::cell::RefCell;

thread_local! {
    static PLAYER: RefCell<TandemApp> = const { RefCell::new(TandemApp::new()) };
}

#[unsafe(no_mangle)]
pub extern "C" fn boot() {
    PLAYER.with_borrow_mut(|app| {
        app.on_exit();
        settings::load();
        *app = TandemApp::new();
        app.on_enter();
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn surface(index: u8, value: u8, pressure: bool) {
    PLAYER.with_borrow_mut(|app| {
        if pressure {
            app.on_aftertouch(AftertouchEvent { index, value });
        } else {
            app.on_surface(SurfaceEvent {
                index,
                pressed: value != 0,
                value,
            });
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn advance(ms: u32) {
    PLAYER.with_borrow_mut(|app| {
        for _ in 0..ms {
            app.on_tick();
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn light(address: usize) -> u32 {
    let [r, g, b] = driver::LED.lock().unwrap()[address];
    u32::from_be_bytes([0, r, g, b])
}

#[unsafe(no_mangle)]
pub extern "C" fn tuning(slot: usize) -> u32 {
    settings::with(|s| {
        u32::from_le_bytes(if slot == 0 {
            s.tandem
        } else {
            s.tandem_presets[slot - 1]
        })
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn label(slot: usize, chord: u8) -> i32 {
    app::tandem::pitch(settings::with(|s| s.tandem), slot, chord)
        .map(i32::from)
        .unwrap_or(-1)
}

#[unsafe(no_mangle)]
pub extern "C" fn next_midi() -> u32 {
    let mut queue = driver::MIDI.lock().unwrap();
    if queue.is_empty() {
        return 0;
    }
    let (_, msg) = queue.remove(0);
    u32::from_be_bytes([0, msg[0], msg[1], msg.get(2).copied().unwrap_or(0)])
}
