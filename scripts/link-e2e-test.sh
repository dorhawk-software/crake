#!/bin/sh
# A tunnel through another machine with real Docker
# (crates/crake/src/e2e_link_test.rs). On a network of its own, Docker's
# and internal (no way out): two company servers (10.40.1.14 and .16, port
# 8080), a client container standing in for a VPN client, its eth0 on
# that network, and a stand-in virtual machine running sshd, whose
# default route goes by its eth0's address with no gateway (FortiClient's
# in a VM, seen 2026-12-02). The tests run as root in a container with no
# network (tun, nftables and routing of its own, the host's tools
# read-only), with Docker's socket: they play the app, which starts the
# helper beside the client, or copies it over ssh to the machine and runs
# it there. ssh reaches the machine as `acme-vm` through a config of the
# test's own (a key made here, and `docker exec … nc` for the way there:
# the tests' container has no network), as the person's ssh config would.
# Everything it starts is removed at the end; Crake's helper image
# (crake-link:<version>) is removed and made again by the test, as the
# app's first switch-on makes it. Needs Docker and ssh, and pulls
# python:3-alpine and alpine:3 (and openssh into an image of its own).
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
VM=crake-link-vm-$ID
VM_IMAGE=crake-link-vm:$ID
# The real VPN (scripts/link-e2e/): its gateway, and the client's container
# where the stock openconnect runs, on a network of their own.
VPN_NET=crake-link-inet-$ID
VPN_IMAGE=crake-link-vpn:$ID
GW=crake-link-gw-$ID
VPN_CLIENT=crake-link-vpnclient-$ID
WORK=$(mktemp -d "${TMPDIR:-/tmp}/crake-link.XXXXXX")
# The helper where the app looks beside its own binary (as beside
# crake.exe), for the machine over ssh.
BESIDE="$(dirname "$BIN")/crake-link"
TESTS=crake-link-tests-$ID
cleanup() {
  docker rm -f "$TESTS" "$CLIENT" "$VM" "crake-link-web14-$ID" "crake-link-web16-$ID" "crake-link-$CLIENT" \
    "$GW" "$VPN_CLIENT" "crake-link-$VPN_CLIENT" >/dev/null 2>&1 || true
  docker rmi -f "$VM_IMAGE" "$VPN_IMAGE" >/dev/null 2>&1 || true
  docker network rm "$NET" "$VPN_NET" >/dev/null 2>&1 || true
  rm -rf "$WORK" "$BESIDE"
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
# Python for the client that signs in through a browser (the sign-in
# tests); its sh and stty are busybox's, as alpine's.
docker run -d --name "$CLIENT" --network "$NET" --ip 10.40.255.7 python:3-alpine sleep infinity >/dev/null
docker build -q -t "$VPN_IMAGE" scripts/link-e2e >/dev/null
docker network create --internal --subnet 198.51.100.0/24 "$VPN_NET" >/dev/null
docker run -d --name "$GW" --network "$VPN_NET" --ip 198.51.100.10 --cap-add NET_ADMIN \
  --device /dev/net/tun "$VPN_IMAGE" sh /gateway.sh >/dev/null
docker run -d --name "$VPN_CLIENT" --network "$VPN_NET" --ip 198.51.100.7 --cap-add NET_ADMIN \
  --device /dev/net/tun "$VPN_IMAGE" sleep infinity >/dev/null

mkdir -p "$BESIDE"
cp "$HELPER" "$BESIDE/linux-$(uname -m)"
printf 'FROM alpine:3\nRUN apk add --no-cache openssh-server openssh-keygen iproute2\n' \
  | docker build -q -t "$VM_IMAGE" - >/dev/null
ssh-keygen -q -t ed25519 -N '' -f "$WORK/key"
docker run -d --name "$VM" --network "$NET" --ip 10.40.255.9 --cap-add NET_ADMIN \
  -e KEY="$(cat "$WORK/key.pub")" "$VM_IMAGE" sh -c '
    ip route replace default dev eth0 src 10.40.255.9
    ssh-keygen -A >/dev/null
    sed -i "s/^root:[^:]*:/root:*:/" /etc/shadow
    mkdir -p -m 700 /root/.ssh && echo "$KEY" > /root/.ssh/authorized_keys
    chmod 600 /root/.ssh/authorized_keys
    exec /usr/sbin/sshd -D -e' >/dev/null
mkdir -p "$WORK/bin"
cat > "$WORK/ssh_config" <<EOF
Host acme-vm
  User root
  IdentityFile /mnt/key
  IdentitiesOnly yes
  StrictHostKeyChecking no
  UserKnownHostsFile /dev/null
  LogLevel ERROR
  ProxyCommand docker exec -i $VM nc 127.0.0.1 22
EOF
SSH=$(command -v ssh)
printf '#!/bin/sh\nexec %s -F /mnt/ssh_config "$@"\n' "$SSH" > "$WORK/bin/ssh"
chmod 755 "$WORK/bin/ssh"

# /host/run is the container's own (this computer's holds its system bus),
# with Docker's socket in it: the test starts the helper as the app would.
# At most 5 minutes (both tests take about 10 s): on 2026-12-04 the
# container test hung after the client's restart for 37 minutes without a
# word, and check has no limit of its own short of GitHub's 6 hours. Past
# it, what Docker had then is printed.
LIMIT_SECONDS=300
status=0
timeout --kill-after=10 "$LIMIT_SECONDS" \
docker run --rm --name "$TESTS" --network none --cap-add NET_ADMIN --device /dev/net/tun \
  -v /:/host:ro -v "$WORK:/host/mnt" --tmpfs /host/run \
  -v /var/run/docker.sock:/host/run/docker.sock -e DOCKER_HOST=unix:///run/docker.sock \
  -e CRAKE_LINK_HELPER="$HELPER" -e CRAKE_LINK_CLIENT="$CLIENT" -e CRAKE_LINK_VM="$VM" \
  -e CRAKE_LINK_VPN_CLIENT="$VPN_CLIENT" \
  -e PATH="/mnt/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin" \
  -e TMPDIR=/mnt -e LLVM_PROFILE_FILE=/dev/null \
  alpine:3 chroot /host "$BIN" e2e_link_test --test-threads=1 --nocapture "$@" || status=$?
if [ "$status" -eq 124 ] || [ "$status" -eq 137 ]; then
  echo "The tests didn't end within $LIMIT_SECONDS s. Docker's containers then:" >&2
  docker ps -a --format '{{.Names}} {{.Status}} {{.Image}}' >&2
  for c in $(docker ps -aq --filter name=crake-link-); do
    echo "--- the last of $(docker inspect -f '{{.Name}}' "$c")'s output:" >&2
    docker logs --tail 20 "$c" 2>&1 | sed 's/^/  /' >&2
  done
  echo "--- the tests' processes:" >&2
  docker top "$TESTS" -o pid,stat,wchan:20,args 2>&1 | sed 's/^/  /' >&2 || true
  # The tests run as the container's first process, which SIGTERM
  # doesn't end: still there to be looked at. Each thread, what it waits
  # in, and where (run 47344128547's hang showed only the main thread's
  # futex). Root's, through sudo where it's allowed without a password
  # (CI); gdb is fetched there if the runner lacks it.
  pid=$(docker inspect -f '{{.State.Pid}}' "$TESTS" 2>/dev/null || echo 0)
  if [ "$pid" -gt 0 ] && sudo -n true 2>/dev/null; then
    echo "--- every thread of the tests (id, name, waits in):" >&2
    for t in /proc/"$pid"/task/*; do
      printf '  %s %s %s\n' "${t##*/}" "$(sudo -n cat "$t/comm")" "$(sudo -n cat "$t/wchan")" >&2
    done
    command -v gdb >/dev/null \
      || { sudo -n apt-get update -qq && sudo -n apt-get install -y -qq gdb; } >/dev/null 2>&1 \
      || true
    if command -v gdb >/dev/null; then
      echo "--- where each thread is (gdb):" >&2
      sudo -n timeout 60 gdb -batch -nx -p "$pid" -ex 'thread apply all bt 25' 2>&1 \
        | grep -E '^(Thread|#)' | sed 's/^/  /' >&2 || true
    fi
  fi
fi
exit "$status"
