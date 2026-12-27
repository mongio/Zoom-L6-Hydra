#!/usr/bin/env bash
# Costruisce L6 Extended dal L6.BIN 1.20 originale di Zoom.
#   scripts/build.sh /percorso/L6.BIN [uscita]
set -euo pipefail
BIN=${1:?"uso: scripts/build.sh /percorso/L6.BIN [uscita]"}; OUT=${2:-out}
HERE=$(cd "$(dirname "$0")/.." && pwd); TOOLKIT=${TOOLKIT:-$HERE/.toolkit}
COMMIT=ed61c7859099a0774c8878f77145d0135dfefa19
SHA=0517813eca54f29f6bb70d2010d9b34642c16613bea3e7c8c9e6d73bf1c5ba60
[ "$( (sha256sum "$BIN" 2>/dev/null || shasum -a 256 "$BIN") | cut -d' ' -f1)" = "$SHA" ] || { echo "Serve il L6.BIN 1.20 originale" >&2; exit 1; }
[ -d "$TOOLKIT/.git" ] || git clone -q https://github.com/derekstavis/zoom-l6-hacks "$TOOLKIT"
git -C "$TOOLKIT" fetch -q origin "$COMMIT" 2>/dev/null || true
git -C "$TOOLKIT" checkout -q -f "$COMMIT"; git -C "$TOOLKIT" clean -fdq patches
git -C "$TOOLKIT" apply "$HERE/scripts/toolkit.patch"
rm -rf "$TOOLKIT/patches/l6-extended"; cp -R "$HERE/patches/l6-extended" "$TOOLKIT/patches/"
mkdir -p "$OUT"; OUT=$(cd "$OUT" && pwd); W=$(mktemp -d); BIN=$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN")
cd "$TOOLKIT"
rustup run nightly-2026-08-05 rustc --version >/dev/null 2>&1 || export RUSTUP_TOOLCHAIN=stable RUSTC_BOOTSTRAP=1
cargo build --release -q -p l6fw -p l6patch
target/release/l6fw unpack "$BIN" "$W/stock" >/dev/null
python3 "$HERE/scripts/bindings.py" "$TOOLKIT" "$W/stock/main_firmware.bin"
# La versione resta 1.20: ZOOM L6 Editor la controlla.
target/release/l6patch firmware "$W/stock" "$W/fw" --patch l6-extended --version 0120
cp "$W/fw/L6.BIN" "$OUT/"; rm -rf "$W"; sha256sum "$OUT/L6.BIN" 2>/dev/null || shasum -a 256 "$OUT/L6.BIN"
