#!/bin/sh
# openconnect's released source, checked: openconnect-<version>/ in this
# folder. Debian's archive first, byte for byte the release; infradead.org
# stalled for minutes (2026-12-01) and failed CI twice in a row.
#   scripts/windows/openconnect-source.sh 9.12
set -eu
VERSION=$1
case "$VERSION" in
  9.12) SHA256=a2bedce3aa4dfe75e36e407e48e8e8bc91d46def5335ac9564fbf91bd4b2413e ;;
  *)
    echo "openconnect $VERSION: add its release's SHA-256 to scripts/windows/openconnect-source.sh" >&2
    exit 1
    ;;
esac
for url in \
  "https://deb.debian.org/debian/pool/main/o/openconnect/openconnect_$VERSION.orig.tar.gz" \
  "https://www.infradead.org/openconnect/download/openconnect-$VERSION.tar.gz"; do
  if curl -fsSL --retry 2 --connect-timeout 20 --max-time 180 -o oc.tar.gz "$url" \
    && echo "$SHA256  oc.tar.gz" | sha256sum -c - >&2; then
    tar xzf oc.tar.gz
    rm oc.tar.gz
    exit 0
  fi
done
echo "openconnect $VERSION: no source had the release" >&2
exit 1
