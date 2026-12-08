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

# ZIP estándar, sin entradas "./" ni campos Unix: el Explorador de Windows
# es más estricto que bsdtar y puede rechazar el archivo.
python3 - "$out" "$work" <<'PY'
import os
import sys
import zipfile

out, work = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
    for name in ("LarpLauncher.exe", "LEEME.txt"):
        path = os.path.join(work, name)
        info = zipfile.ZipInfo(name)
        info.date_time = (2026, 1, 1, 0, 0, 0)
        info.compress_type = zipfile.ZIP_DEFLATED
        # FILE_ATTRIBUTE_ARCHIVE (0x20) y permisos Unix legibles si se
        # extrae fuera de Windows; 0o20 octal era el atributo de directorio.
        info.external_attr = (0o100644 << 16) | 0x20
        with open(path, "rb") as source:
            archive.writestr(info, source.read())
PY
sha256sum "$out"
