#!/bin/sh
# Development fallback when libpipewire-0.3-dev cannot be installed system-wide:
# downloads the Debian dev packages into target/devroot and exports the variables
# needed to build the PipeWire backend against them.
# Usage: . scripts/devroot-env.sh
ROOT="$(cd "$(dirname "$0")/.." && pwd)/target/devroot"
if [ ! -f "$ROOT/usr/lib/x86_64-linux-gnu/pkgconfig/libpipewire-0.3.pc" ]; then
    mkdir -p "$ROOT/debs" && (cd "$ROOT/debs" && apt-get download libpipewire-0.3-dev libspa-0.2-dev) || return 1
    for d in "$ROOT"/debs/*.deb; do dpkg-deb -x "$d" "$ROOT"; done
    ln -sf /usr/lib/x86_64-linux-gnu/libpipewire-0.3.so.0 "$ROOT/usr/lib/x86_64-linux-gnu/libpipewire-0.3.so.0"
    sed -i "s|^prefix=.*|prefix=$ROOT/usr|" "$ROOT"/usr/lib/x86_64-linux-gnu/pkgconfig/*.pc
fi
export PKG_CONFIG_PATH="$ROOT/usr/lib/x86_64-linux-gnu/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
if [ -z "$LIBCLANG_PATH" ]; then
    for d in /usr/lib/llvm-*/lib; do [ -e "$d/libclang.so.1" ] && LIBCLANG_PATH="$d"; done
    export LIBCLANG_PATH
fi
