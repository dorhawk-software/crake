#!/bin/sh
# Crake's ipstack is the vendored copy from upstream's main
# (vendor/ipstack/CRAKE-VENDOR.md): Cargo.lock's ipstack has no `source`.
# Otherwise Cargo quietly drops the [patch] (a warning, not an error) and
# builds 1.0.1 from crates.io, without the half-close the container
# tunnels need. Run by .practices/bin/lint.
set -eu
cd "$(dirname "$0")/.."
# Once a release has the fixes, nothing is vendored and nothing to check.
[ -d vendor/ipstack ] || exit 0
entry=$(awk '/^\[\[/ {p=0} /^name = "ipstack"$/ {p=1} p' Cargo.lock)
if [ -z "$entry" ]; then
  echo "ipstack isn't in Cargo.lock"
  exit 1
fi
if echo "$entry" | grep -q '^source = '; then
  echo "Cargo.lock takes ipstack from crates.io, not vendor/ipstack. If that is"
  echo "1.0.2 or later, follow vendor/ipstack/CRAKE-VENDOR.md (delete the copy and"
  echo "its [patch] line); otherwise run cargo update -p ipstack."
  exit 1
fi
