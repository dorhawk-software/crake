#!/bin/sh
# openconnect for Windows, cross-built in a Fedora container with MinGW (as
# openconnect's own Windows builds are): openconnect.exe and the DLLs it
# needs in target/windows/openconnect/. No Wintun: craked makes each
# tunnel's tap-windows6 adapter, which openconnect opens by name; until
# 2026-12-02 wintun.dll was shipped beside it, and its licence kept
# SignPath Foundation from signing the installer (platforms.md, Signing).
# Wintun's header is still fetched: openconnect needs it to compile
# (GPL-2.0 OR MIT, declarations only; nothing of Wintun is shipped).
# openconnect is LGPL-2.1; Crake changes one thing, its output buffering
# (scripts/windows/openconnect-unbuffered.c). The script inside the
# container is single-quoted: no apostrophes in it.
set -eu
cd "$(dirname "$0")/.."
VERSION=${OPENCONNECT_VERSION:-9.12}
OUT=$PWD/target/windows/openconnect
# Afresh: an earlier build's wintun.dll mustn't reach the installer.
rm -rf "$OUT"
mkdir -p "$OUT"
docker run --rm -v "$OUT:/out" -v "$PWD/scripts/windows:/crake:ro" -e VERSION="$VERSION" -e HOST_UID="$(id -u)" fedora:44 sh -euc '
  dnf install -y -q mingw64-gcc mingw64-gnutls mingw64-libxml2 mingw64-zlib \
    mingw64-gettext mingw64-winpthreads-static make pkgconf curl xz tar gettext unzip >/dev/null
  cd /tmp
  curl -fsSL -o wintun.zip https://www.wintun.net/builds/wintun-0.14.1.zip
  unzip -q wintun.zip
  sh /crake/openconnect-source.sh "$VERSION"
  cd "openconnect-$VERSION"
  cp /tmp/wintun/include/wintun.h .
  # The one change Crake makes (scripts/windows/openconnect-unbuffered.c).
  cat /crake/openconnect-unbuffered.c >> main.c
  # openconnect 9.12 predates GCC 14, which made these errors.
  LENIENT="-Wno-error=incompatible-pointer-types -Wno-error=int-conversion -Wno-error=implicit-function-declaration"
  mingw64-configure CFLAGS="$(rpm --eval %{mingw64_cflags}) $LENIENT" --disable-nls --without-libpskc --without-stoken --without-libproxy --without-lz4 \
    --with-vpnc-script=crake-hook.js >/dev/null
  make -j"$(nproc)" >/dev/null
  cp .libs/openconnect.exe .libs/libopenconnect-5.dll /out/
  # Their licences, and where the source is (LGPL-2.1: shipped beside them).
  cp COPYING.LGPL /out/openconnect-LICENSE.txt
  printf "openconnect %s, built by Crake from https://www.infradead.org/openconnect/download/openconnect-%s.tar.gz\nwith one change: https://github.com/dorhawk-software/crake/blob/main/scripts/windows/openconnect-unbuffered.c\n" "$VERSION" "$VERSION" > /out/SOURCE.txt
  # The DLLs it needs from MinGW, followed through their own needs.
  SYS=/usr/x86_64-w64-mingw32/sys-root/mingw/bin
  todo="/out/openconnect.exe /out/libopenconnect-5.dll"
  while [ -n "$todo" ]; do
    next=
    for f in $todo; do
      for dll in $(x86_64-w64-mingw32-objdump -p "$f" | sed -n "s/.*DLL Name: //p"); do
        if [ -f "$SYS/$dll" ] && [ ! -f "/out/$dll" ]; then
          cp "$SYS/$dll" /out/
          next="$next /out/$dll"
        fi
      done
    done
    todo=$next
  done
  chown -R "$HOST_UID" /out'
ls "$OUT"
