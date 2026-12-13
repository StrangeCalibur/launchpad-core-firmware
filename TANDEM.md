# Tandem for Launchpad X

Play harmony with the left hand and keep a melody going with the right. The Launchpad runs the note mapping, latching, pressure and tuning controls itself. Connect its MIDI port to a synth or DAW for sound.

This is experimental firmware for **Launchpad X**. Physical USB, pad response, flash installation and recovery still need verification.

## First play

A fresh install opens in C major in **Lead**. Both sides use four columns. The left side starts at C1 and the right at C3. Moving up one row advances three scale steps, sharing a note with the row below. All 64 pads play in this starting layout. Previously saved tunings take precedence.

1. Press **Note** for Hold. Select **I** on the right edge, one button up from the bottom.
2. Tap the first three pads along the bottom. They latch C1, E1 and G1.
3. Tap the sixth pad for D3. Choose **V**, then **IV**, then **I**. D3 stays put as the harmony changes. Common notes keep sounding without a second attack.
4. Tap a lit held pad to unlatch it. **Capture MIDI** stops everything.

When a pitch has multiple pads, one MIDI note sounds until the last pad lets go. The strongest live pressure controls that pitch. Pressing harder brightens the pad. A latched note stays dimmer when you lift your finger. CoreFW velocity settings and off, polyphonic or channel pressure apply in Tandem.

| Physical control | In Tandem |
| --- | --- |
| Up / Down | Move an octave, within octaves 0–8 |
| Left / Right | Transpose by one semitone, including across B and C |
| Note | Toggle Hold. Turning Hold off leaves fingers still touching the grid playing |
| Custom, tap | Cycle through eight scales |
| Custom, hold for 0.3 s | Show tuning controls until you let go |
| Bottom right-edge button | Return to scale notes |
| Other right-edge buttons, bottom to top | Select degrees I–VII. Dark buttons are unavailable |
| Capture MIDI | Stop every voice and write pending tuning changes |
| Session, hold for 0.5 s | Enter CoreFW Setup. Select pad 14 on the initial page and press Session to return to Tandem |

Seven-note scales use diatonic triads. The two pentatonic scales offer five three-note shapes built by skipping a scale step between notes. Chromatic has no chord selection. Pads outside MIDI 0–127 go dark and any note on them is released.

## Tuning and eight presets

Keep **Custom** down until it turns white. Count rows from the bottom and columns from the left. Release Custom to return to the playing surface.

| Row | From left to right |
| --- | --- |
| 8 | Recall slots 1–8. Empty slots are dim. White means the stored tuning matches |
| 7 | Hold the pad under a slot for 0.6 s to store or replace it. Release early to cancel |
| 6 | Octave 1–8. The bar shows the current octave. Use Down from 1 for octave 0 |
| 5 | Split with overlapping rows, Split without overlap, Lead |
| 4 | Use the full eight columns, advancing by 1–8 scale steps per row. Choose column 7 for the original layout |
| 3 | Major, natural minor, chromatic, Dorian, Mixolydian, harmonic minor, minor pentatonic, major pentatonic |
| 2 | Sharps C♯, D♯, F♯, G♯ and A♯ above their natural keys |
| 1 | C, D, E, F, G, A, B |

**Split** changes both sides with the chord buttons. **Lead** changes only the four left columns. In all split layouts, the left side sits two octaves below the right in scale mode. Key, scale, octave and layout are stored. Hold and chord are session controls.

An amber Capture light means a write is pending. Leave the editor and allow one quiet second, use Capture MIDI, or leave Tandem before unplugging. During playing, automatic writes wait so a flash erase cannot interrupt a phrase. The active tuning retains the original TND1 offset and checksum. Each preset has a separate checksum following that record. Existing CoreFW palette and settings offsets are unchanged.

## Calidaw on Mac and iPhone

Connect from Tandem or during startup. Finish CoreFW Setup or palette editing first. Calidaw requests Programmer mode on the musical MIDI port. A request during startup ends the animation before the first LED frame. The firmware releases local voices and hands the pads to the app. Calidaw now chooses the layout, controls and lights. Session acts as a Calidaw button. The normal mode restore command releases held inputs and returns to Tandem. Reconnect through Calidaw after losing USB.

## Offline playing preview

Install the Rust target with `rustup target add wasm32-unknown-unknown`. Run `sh tools/build-tandem-preview.sh` and open `build/tandem.html` in a browser. This compiles the Tandem Rust application and simulated MIDI, LED and flash driver to WebAssembly. The page needs no server, hardware, MIDI permission or network connection. A small browser synth plays the outgoing MIDI. Drag up for pressure. **Edit tuning** holds Custom for you. **Restart** simulates a clean restart. Reloading the page clears the simulated storage. CoreFW Setup and USB are outside the preview.

| Computer key | Action |
| --- | --- |
| A S D F G H J K | Bottom pad row |
| Q W E R T Y U I | Second pad row |
| 1–8 | Scale, then I–VII |
| Space / Escape | Toggle Hold / stop all |
| Arrows / left Shift | Transpose / Custom |

## Build and verification

Use stable Rust with the thumbv7em-none-eabihf target, rust-src and llvm-tools components. Run `cargo lpx` for `build/core-launchpad-x.syx` and `build/lpx/manifest.json`. Run `sh tools/test-tandem.sh` for the firmware contract and USB regression suites. These run the real dispatcher, note and LED logic and USB packet handling against simulated hardware.

Before a hardware trial, record the unit’s stock firmware and check both hosts with stock firmware. Verify the stock recovery path before installing an experimental image. Novation documents bootloader entry by holding Capture MIDI while connecting USB. [Novation firmware restoration](https://support.novationmusic.com/hc/en-gb/articles/360002211360-Updating-firmware-using-Novation-Components)

This fork builds on CoreFW commit 9fdc7bc54abac5e450be3cc5555b65b6522055e3 and retains its GPL-3.0-only license and copyright notices. Tandem modifications are Copyright 2026 Jason Maitland.
