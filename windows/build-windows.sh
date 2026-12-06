#!/bin/sh
# Compila Larp Launcher para Windows desde Linux (target GNU + MinGW).
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$root"

if ! rustup target list --installed | grep -qx 'x86_64-pc-windows-gnu'; then
  rustup target add x86_64-pc-windows-gnu
fi

# Evita rutas del usuario en los binarios publicados.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/build"
cargo build --release --target x86_64-pc-windows-gnu

exe="target/x86_64-pc-windows-gnu/release/LarpLauncher.exe"
out="$root/Larp-Launcher-Windows-x86_64.zip"
work="$root/target/windows-package"

rm -rf "$work"
mkdir -p "$work"
cp "$exe" "$work/LarpLauncher.exe"
cp packaging/README-WINDOWS.txt "$work/LEEME.txt"
chmod -R a+rX "$work"

( cd "$work" && bsdtar -a -cf "$out" . )
sha256sum "$out"
