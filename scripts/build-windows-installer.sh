#!/bin/sh
# Crake's Windows installer (packaging/windows/crake.nsi), built with NSIS
# in a throwaway container: target/windows/crake-setup-<version>.exe.
# Unsigned (signing is decided before a release, CLAUDE.md).
#
#   scripts/build-windows-installer.sh [DIR]
#
# DIR holds crake.exe, craked.exe and crake-hook.exe (default
# target/windows/app: CI's crake-windows artifact, `gh run download -n
# crake-windows -D target/windows/app`; crake.exe needs a Windows runner,
# GPUI's shaders need the Windows SDK). openconnect comes from
# target/windows/openconnect (scripts/build-openconnect-windows.sh), OpenVPN
# from target/windows/openvpn (scripts/fetch-openvpn-windows.sh). The static
# Linux helper for tunnels through another machine is built here (rustup).
# CRAKE_WINDOWS_ARCH=arm64 builds Crake for Windows on ARM64 from
# target/windows-arm64/ instead (its openconnect built on an ARM64 runner,
# scripts/build-openconnect-windows-arm64.sh), as crake-setup-<version>-arm64.exe.
# The script inside the container is single-quoted: no apostrophes in it.
set -eu
cd "$(dirname "$0")/.."
ARCH=${CRAKE_WINDOWS_ARCH:-amd64}
case "$ARCH" in
  amd64) BASE=target/windows SUFFIX= ;;
  arm64) BASE=target/windows-arm64 SUFFIX=-arm64 ;;
  *) echo "CRAKE_WINDOWS_ARCH is amd64 or arm64" >&2; exit 2 ;;
esac
DIR=${1:-$BASE/app}
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)
for f in crake.exe craked.exe crake-hook.exe; do
  [ -f "$DIR/$f" ] || { echo "no $DIR/$f" >&2; exit 1; }
done
if [ ! -f "$BASE/openconnect/openconnect.exe" ]; then
  [ "$ARCH" = amd64 ] || { echo "no $BASE/openconnect: built on an ARM64 runner" >&2; exit 1; }
  scripts/build-openconnect-windows.sh
fi
[ -f "$BASE/openvpn/bin/openvpn.exe" ] || scripts/fetch-openvpn-windows.sh "$ARCH"
STAGE=$(mktemp -d "${TMPDIR:-/tmp}/crake-setup.XXXXXX")
trap 'rm -rf "$STAGE"' EXIT
cp "$DIR/crake.exe" "$DIR/craked.exe" "$DIR/crake-hook.exe" packaging/windows/crake-hook.js \
  assets/icons/app/crake.ico "$STAGE/"
cp LICENSE "$STAGE/LICENSE.txt"
cp -r "$BASE/openconnect" "$STAGE/openconnect"
cp -r "$BASE/openvpn" "$STAGE/openvpn"
cp packaging/windows/crake.nsi "$STAGE/"
# The helper for tunnels through another machine: a static Linux binary
# for Docker's Linux machine, of this Windows' kind (Docker Desktop runs
# it in WSL 2: arm64 on Windows on ARM; crake/src/link/image.rs), linked
# by rust-lld.
case "$ARCH" in
  amd64) LINUX=x86_64 ;;
  arm64) LINUX=aarch64 ;;
esac
MUSL=$LINUX-unknown-linux-musl
rustup target add "$MUSL" >/dev/null
env "CARGO_TARGET_$(echo "$MUSL" | tr 'a-z-' 'A-Z_')_LINKER=rust-lld" \
  cargo build --release --locked -p crake-link --bin crake-link --target "$MUSL"
mkdir -p "$STAGE/crake-link"
cp "target/$MUSL/release/crake-link" "$STAGE/crake-link/linux-$LINUX"
# No Wintun: its licence keeps SignPath Foundation from signing an
# installer with it (platforms.md, Signing); openconnect uses the
# tap-windows6 adapter craked makes. A stale build mustn't bring it back.
if [ -n "$(find "$STAGE" -iname "*wintun*" | head -n1)" ]; then
  find "$STAGE" -iname "*wintun*" >&2
  echo "Wintun is in the installer's files: rebuild openconnect (scripts/build-openconnect-windows.sh)" >&2
  exit 1
fi
# Nor in what the installer says: 0.20.1's welcome page still named it.
said=$(grep -n -i wintun packaging/windows/crake.nsi | grep -v -E '^[0-9]+:[[:space:]]*;' || true)
if [ -n "$said" ]; then
  echo "$said" >&2
  echo "crake.nsi names Wintun outside a comment, which the installer no longer holds: take it out of that text" >&2
  exit 1
fi
docker run --rm -v "$STAGE:/stage" -e VERSION="$VERSION" -e ARCH="$ARCH" -e HOST_UID="$(id -u)" debian:bookworm sh -euc '
  apt-get update -qq >/dev/null && apt-get install -y -qq --no-install-recommends nsis >/dev/null
  cd /stage
  makensis -V2 -DVERSION="$VERSION" -DARCH="$ARCH" -DSRC=/stage -DOUT=/stage/crake-setup.exe crake.nsi
  chown "$HOST_UID" crake-setup.exe'
mkdir -p "$BASE"
cp "$STAGE/crake-setup.exe" "$BASE/crake-setup-$VERSION$SUFFIX.exe"
ls -la "$BASE/crake-setup-$VERSION$SUFFIX.exe"
