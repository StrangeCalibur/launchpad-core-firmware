#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
set -eu
cd "$(dirname "$0")/.."
mkdir -p tests/sys
binary=$(mktemp "${TMPDIR:-/tmp}/corefw-tandem.XXXXXXXX")
trap 'rm -f "$binary"' EXIT
for suite in tandem_contract usb_control_abort usb_reenumeration; do
    CARGO_PKG_VERSION_MAJOR=1 CARGO_PKG_VERSION_MINOR=2 CARGO_PKG_VERSION_PATCH=0 rustc --edition=2024 --test \
        --cfg 'feature="launchpad-x"' --cfg 'feature="no-setup-btn"' \
        --cfg 'feature="rgb-color"' --cfg 'feature="pressure-sensitive"' \
        "tests/$suite.rs" -o "$binary"
    "$binary" --test-threads=1
done
