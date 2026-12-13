# Tandem for Launchpad X

This fork adds an on-device Tandem playing mode and the stock MIDI messages used by Calidaw on Mac and iPhone. It is experimental firmware awaiting physical Launchpad X qualification.

The Launchpad X boots into Tandem. The first layout is C major, starting at MIDI note 48, with eight columns and overlapping rows. Notes use Calidaw pitch colours. Press velocity and polyphonic pressure are sent over the MIDI USB port. A USB host and sound generator are required.

| Control | Action |
| --- | --- |
| Up / Down | Octave up / down |
| Left / Right | Root down / up one semitone |
| Note | Toggle Tap / Hold, releasing latched notes when leaving Hold |
| Custom | Cycle major, natural minor and chromatic |
| Right edge, bottom button | Scale notes |
| Right edge, remaining seven | Diatonic triads I through VII in major or minor |
| Capture MIDI | Release every note and save the current tuning |
| Hold Session for half a second | CoreFW setup |
| Setup pad 14 | Select Tandem |

Changing tuning or chord releases sounding notes before the layout changes. Tuning is saved after one second without a further tuning change, on Capture MIDI, and when leaving Tandem. Hold and chord selection are session state. The existing settings and palettes retain their original byte offsets and checksum. Tandem tuning uses a separate versioned, checksummed extension. Old settings load with Tandem defaults.

Calidaw queries the current mode on the musical MIDI port and enables Programmer mode. Pads then send their physical addresses, edge buttons send CC messages, and Calidaw owns the note layout and LEDs. The stock mode restore message returns to Tandem and releases held input. While Calidaw owns the surface, holding Session continues to act as a Calidaw button. Reconnect through Calidaw after a USB disconnect.

## Build and verify

Install stable Rust with the thumbv7em-none-eabihf target, rust-src and llvm-tools components. Run `cargo lpx` to build `build/core-launchpad-x.syx`. Run `sh tools/test-tandem.sh` for the host contract test. The test compiles the real application dispatcher, Tandem mode, Programmer mode, settings and LED parser against a simulated hardware driver. It checks tuning, pressure, overlapping-note ownership, Tap/Hold cleanup, mode queries and restoration, buttons, RGB, pulse and saved settings.

The fork adds these changes to upstream commit 9fdc7bc54abac5e450be3cc5555b65b6522055e3. The first increment has three scales and fixed eight-by-eight geometry. Calidaw continues to supply its full workspace layout while connected.

Physical USB operation, pad response, LED colour accuracy, flash installation and stock restoration require testing on the incoming unit. First record its stock firmware and test it with Calidaw on both hosts. Novation's documented bootloader entry is Capture MIDI held while connecting USB. Components offers stock firmware reinstallation from that bootloader.

[Novation firmware restoration](https://support.novationmusic.com/hc/en-gb/articles/360002211360-Updating-firmware-using-Novation-Components)

This fork retains CoreFW's GPL-3.0-only license and copyright notices. Tandem modifications are Copyright 2026 Jason Maitland.
