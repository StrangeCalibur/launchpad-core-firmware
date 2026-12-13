#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p tests/sys
binary=$(mktemp -t corefw-tandem)
trap 'rm -f "$binary"' EXIT
CARGO_PKG_VERSION_MAJOR=1 CARGO_PKG_VERSION_MINOR=2 CARGO_PKG_VERSION_PATCH=0 rustc --edition=2024 --test \
 --cfg 'feature="launchpad-x"' --cfg 'feature="no-setup-btn"' \
 --cfg 'feature="rgb-color"' --cfg 'feature="pressure-sensitive"' \
 tests/tandem_contract.rs -o "$binary"
"$binary" --test-threads=1
