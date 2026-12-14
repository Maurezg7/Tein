#!/bin/sh
# Builds Tein for FreeBSD x86-64, opens it on a virtual screen and packs the tarball.
# Runs as root inside a disposable FreeBSD 14 VM: the BSD and "Publicar versión" workflows call it.
set -eu
pkg install -y rust pkgconf bzip2 freetype2 alsa-lib alsa-plugins fontconfig libxkbcommon mesa-libs libX11 libxcb \
    libXcursor libXrandr libXi libXrender libXinerama libXext libxkbfile bash xorg-vfbserver xkeyboard-config mesa-dri dejavu
# Some images ship fontconfig's pkg-config file without the bzip2.pc it requires.
if ! pkg-config --libs fontconfig >/dev/null 2>&1; then
    printf 'prefix=/usr\nlibdir=/usr/lib\nincludedir=/usr/include\nName: bzip2\nDescription: bzip2\nVersion: 1.0.8\nLibs: -lbz2\nCflags:\n' \
        > /usr/local/libdata/pkgconfig/bzip2.pc
fi
cargo build --locked --release --bin tein-desktop

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
dir="tein-$version-freebsd-x86_64"
rm -rf "$dir"
mkdir -p "$dir/licencias"
cp target/release/tein-desktop "$dir/tein"
cp LICENSE packaging/desktop/tein.desktop docs/logo.svg "$dir/"
# The fonts are built into the executable; their licenses travel with it.
cp ui/fonts/*-OFL.txt "$dir/licencias/"
ldd "$dir/tein"

Xvfb :99 -screen 0 1280x800x24 >/dev/null 2>&1 &
xvfb=$!
trap 'kill "$xvfb" 2>/dev/null || :' EXIT
sleep 3
DISPLAY=:99 SLINT_BACKEND=winit-software bash packaging/desktop/smoke.sh "$PWD/$dir/tein"
tar -cJf "$dir.tar.xz" "$dir"
sha256 "$dir.tar.xz"
