#!/bin/sh
# Rebuilds assets/zrox/zrox-pad.exe (no_std x86-64 PE) used to publish the
# controller state to Z-ROX when the host is not VIctory.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
work=$root/target/zrox-pad
mkdir -p "$work/stubs"
for lib in libgcc_eh.a libpthread.a libmingwex.a libmingw32.a libgcc.a; do
  [ -f "$work/stubs/$lib" ] || ar rcs "$work/stubs/$lib"
done
rustc --target x86_64-pc-windows-gnu -O -C panic=abort -C linker=rust-lld \
  -C link-arg=-L/usr/lib/wine/x86_64-windows \
  -C link-arg=-L"$work/stubs" \
  -C link-arg=--entry=mainCRTStartup \
  "$root/tools/zrox-pad.rs" -o "$root/larp-launcher-core/assets/zrox/zrox-pad.exe"
