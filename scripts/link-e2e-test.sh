#!/bin/sh
# A tunnel through another machine with real Docker
# (crates/crake/src/e2e_link_test.rs). On a network of its own, Docker's
# and internal (no way out): two company servers (10.40.1.14 and .16, port
# 8080) and a client container standing in for a VPN client, its eth0 on
# that network. The test runs as root in a container with no network
# (tun, nftables and routing of its own, the host's tools read-only), with
# Docker's socket: it plays the app, which starts the helper beside the
# client. Everything it starts is removed at the end; Crake's helper image
# (crake-link:<version>) is removed and made again by the test, as the
# app's first switch-on makes it. Needs Docker, and pulls python:3-alpine
# and alpine:3.
set -eu
cd "$(dirname "$0")/.."
: "${CARGO_PROFILE_DEV_OPT_LEVEL:=0}"
export CARGO_PROFILE_DEV_OPT_LEVEL
# The helper, static as the packages build it: it runs alone in its image.
MUSL="$(uname -m)-unknown-linux-musl"
rustup target add "$MUSL" >/dev/null
# Built without the coverage run's flags: they'd ask musl's standard library
# for a profiler it may not have, and the helper's lines are measured by its
# own tests (crake-link's both_ends.rs).
HELPER=$(env -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS cargo build -p crake-link --bin crake-link --target "$MUSL" --message-format=json 2>/dev/null \
  | sed -n 's/.*"executable":"\([^"]*\/crake-link\)".*/\1/p')
[ -n "$HELPER" ] || { echo "could not build the static crake-link" >&2; exit 1; }
# shellcheck disable=SC2086
BIN=$(cargo test ${PRACTICES_CARGO_SCOPE:--p crake} --no-run --message-format=json 2>/dev/null \
  | sed -n 's/.*"executable":"\([^"]*\/deps\/crake-[^"]*\)".*/\1/p' | head -n1)
[ -n "$BIN" ] || { echo "could not build the tests" >&2; exit 1; }

ID=$$
NET=crake-link-corp-$ID
CLIENT=crake-link-client-$ID
WORK=$(mktemp -d "${TMPDIR:-/tmp}/crake-link.XXXXXX")
cleanup() {
  docker rm -f "$CLIENT" "crake-link-web14-$ID" "crake-link-web16-$ID" crake-link-acme >/dev/null 2>&1 || true
  docker network rm "$NET" >/dev/null 2>&1 || true
  rm -rf "$WORK"
}
trap cleanup EXIT
docker network create --internal --subnet 10.40.0.0/16 "$NET" >/dev/null
for host in 14 16; do
  docker run -d --name "crake-link-web$host-$ID" --network "$NET" --ip "10.40.1.$host" python:3-alpine \
    python3 -c "
import socket
s = socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
s.bind(('0.0.0.0', 8080)); s.listen(8)
while True:
    c, _ = s.accept(); c.sendall(b'hi from inside\n'); c.close()
" >/dev/null
done
docker run -d --name "$CLIENT" --network "$NET" --ip 10.40.255.7 alpine:3 sleep infinity >/dev/null

# /host/run is the container's own (this computer's holds its system bus),
# with Docker's socket in it: the test starts the helper as the app would.
docker run --rm --network none --cap-add NET_ADMIN --device /dev/net/tun \
  -v /:/host:ro -v "$WORK:/host/mnt" --tmpfs /host/run \
  -v /var/run/docker.sock:/host/run/docker.sock -e DOCKER_HOST=unix:///run/docker.sock \
  -e CRAKE_LINK_HELPER="$HELPER" -e CRAKE_LINK_CLIENT="$CLIENT" \
  -e TMPDIR=/mnt -e LLVM_PROFILE_FILE=/dev/null \
  alpine:3 chroot /host "$BIN" e2e_link_test --test-threads=1 --nocapture "$@"
