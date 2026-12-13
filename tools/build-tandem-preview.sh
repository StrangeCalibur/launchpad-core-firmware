#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
set -eu
cd "$(dirname "$0")/.."
mkdir -p build tests/sys
CARGO_PKG_VERSION_MAJOR=1 CARGO_PKG_VERSION_MINOR=2 CARGO_PKG_VERSION_PATCH=0 rustc --edition=2024 \
 --target wasm32-unknown-unknown --crate-type cdylib -C opt-level=s -C panic=abort -C strip=symbols \
 --cfg 'feature="launchpad-x"' --cfg 'feature="no-setup-btn"' \
 --cfg 'feature="rgb-color"' --cfg 'feature="pressure-sensitive"' \
 tests/tandem_contract.rs -o build/tandem.wasm
python3 - <<'PY'
from pathlib import Path
from base64 import b64encode
page = Path("tools/tandem-preview.html").read_text()
wasm = b64encode(Path("build/tandem.wasm").read_bytes()).decode("ascii")
Path("build/tandem.html").write_text(page.replace("__FIRMWARE__", wasm))
PY
