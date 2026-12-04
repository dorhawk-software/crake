#!/bin/sh
# Run the nftables/routing test in a throwaway network namespace: a disposable
# container with no network, the host filesystem read-only, and the test using
# the host's own nft and ip. Nothing on the host's network is touched.
set -eu
cd "$(dirname "$0")/.."
# These tests exercise craked's routing logic, not interactive GPUI, so the dev
# profile's opt-level 1 only slows the build. Unoptimised workspace crates build
# far faster; dependencies keep their opt-level and stay cached.
# (CI's check job builds the whole workspace once, measured, and hands its
# own settings here: PRACTICES_CARGO_SCOPE=--workspace reuses that build, as a
# `-p craked` build would unify dependencies' features differently.)
: "${CARGO_PROFILE_DEV_OPT_LEVEL:=0}"
export CARGO_PROFILE_DEV_OPT_LEVEL
# shellcheck disable=SC2086
BINS=$(cargo test ${PRACTICES_CARGO_SCOPE:--p craked} --test netns --test dns_netns --test probe_netns --test link_netns --no-run --message-format=json 2>/dev/null \
  | sed -n 's/.*"executable":"\([^"]*netns-[^"]*\)".*/\1/p')
[ -n "$BINS" ] || { echo "could not build the tests" >&2; exit 1; }
# The helper that runs on the other machine, for link_netns.
LINK=$(cargo build -p crake-link --bin crake-link --message-format=json 2>/dev/null \
  | sed -n 's/.*"executable":"\([^"]*\/crake-link\)".*/\1/p')
[ -n "$LINK" ] || { echo "could not build crake-link" >&2; exit 1; }
WORK=$(mktemp -d "${TMPDIR:-/tmp}/crake-netns.XXXXXX")
trap 'rm -rf "$WORK"' EXIT
# One fresh container (fresh namespace) per test binary.
for BIN in $BINS; do
  echo "== $(basename "$BIN")"
  # link_netns makes namespaces of its own (`ip netns`: the other machine
  # and the company behind it), which mounts: CAP_SYS_ADMIN, and Docker's
  # AppArmor profile off, for that test only. Its mounts stay in the
  # container's own mount namespace; this computer's / is still read-only.
  case "$BIN" in
    *link_netns-*) MORE="--cap-add SYS_ADMIN --security-opt apparmor=unconfined" ;;
    *) MORE="" ;;
  esac
  # Strict reverse-path filtering, as on Fedora (the tests check it's on).
  # /host/run is the container's own: this computer's /run holds its system
  # bus (openvpn3, resolved), which a test running as root must never reach.
  # shellcheck disable=SC2086
  docker run --rm --network none --cap-add NET_ADMIN $MORE --device /dev/net/tun \
    --sysctl net.ipv4.conf.all.rp_filter=1 --sysctl net.ipv4.conf.default.rp_filter=1 \
    --sysctl net.netfilter.nf_conntrack_acct=1 \
    -v /:/host:ro -v "$WORK:/host/mnt" --tmpfs /host/run \
    -e CRAKE_NETNS_TEST=1 -e CRAKE_LINK="$LINK" -e TMPDIR=/mnt -e LLVM_PROFILE_FILE=/dev/null \
    alpine:3 chroot /host "$BIN" --test-threads=1 "$@"
done
