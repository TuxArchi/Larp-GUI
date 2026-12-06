#!/bin/sh
# Construye el AppImage de Larp Launcher desde `launcher/`.
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
out=${1:-$root/Larp-Launcher-x86_64.AppImage}
work=$root/target/appimage
pkg=$root/launcher/packaging/appimage
appdir=$work/AppDir

# Evita rutas del usuario en los binarios publicados.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/build"
cargo build --release --manifest-path "$root/launcher/Cargo.toml"

rm -rf "$work"
mkdir -p \
  "$appdir/usr/bin" \
  "$appdir/usr/share/applications" \
  "$appdir/usr/share/icons/hicolor/256x256/apps"

cp "$root/launcher/target/release/larp-launcher" "$appdir/usr/bin/larp-launcher"
chmod 755 "$appdir/usr/bin/larp-launcher"

cp "$pkg/AppRun" "$appdir/AppRun"
chmod 755 "$appdir/AppRun"
cp "$pkg/larp-launcher.desktop" "$appdir/larp-launcher.desktop"
cp "$pkg/larp-launcher.desktop" "$appdir/usr/share/applications/"
cp "$pkg/larp-launcher.svg" "$appdir/"
cp "$pkg/larp-launcher.png" "$appdir/"
cp "$pkg/larp-launcher.png" "$appdir/usr/share/icons/hicolor/256x256/apps/"
ln -sf larp-launcher.png "$appdir/.DirIcon"

chmod -R a+rX "$appdir"

tool=${APPIMAGETOOL:-$HOME/AppImages/.larp-appimage/tools/appimagetool-x86_64.AppImage}
if [ ! -x "$tool" ]; then
  tool=$work/appimagetool-x86_64.AppImage
  echo "descargando appimagetool…"
  curl -fsSL -o "$tool" \
    https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
  chmod +x "$tool"
fi

ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$tool" "$appdir" "$out"
chmod +x "$out"
sha256sum "$out"
