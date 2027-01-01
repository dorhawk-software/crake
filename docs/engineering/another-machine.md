# A tunnel that is another machine: the engine underneath (plan, 2026-12-04)

Groundwork for not-now.md's "A VPN client in a container" (designs A, C, E, G, I, K, M, O
decided 2026-12-01). Read from the code at 2ab916b and from crate sources (crates.io tarballs,
read only). "Not verified" marks what wasn't read or run.
Built so far: slice 1, the wire protocol (`crake-proto::link`, 2026-12-04);
slice 2, `crake-link` (2026-12-04): the helper's `serve` and craked's
`Session` in one crate, tested against each other over an in-memory stream
with loopback servers (connected, refused, half-close, several flows, UDP,
another version, a helper gone, no answer on Linux). Found on the way:
macOS answers a full listen queue with a reset (ECONNRESET), which the
helper reads as refused, like ECONNREFUSED; Linux drops the SYN. Not yet:
musl static builds, and the gateways read from inside (host routes through
a router) tried on a real client.
Slice 3, the engine in craked (2026-12-04, `craked/src/link/`): `gate.rs`
(the SYN gate, pure), `reply.rs` (RST|ACK for refused and a helper that
couldn't try, ICMP host/address unreachable quoting the SYN), `pipe.rs`
(ipstack's device: one packet per read and write), `relay.rs` (the loop:
gate, `Session::open`, ipstack's streams joined to the helper's) and
`closing.rs`. Tested by the gate's unit tests (IPv4 and IPv6) and
`tests/link_engine.rs`: packets in on a channel, the real helper over an
in-memory stream, loopback servers (connected with a held retransmitted
SYN, refused, UDP). Found on the way: ipstack 1.0.1 sends its FIN only when
nothing it sent is unacknowledged, and an ACK wakes its writer, never a
waiting shutdown: a link that ended while its last bytes were in flight
left the app's connection open for good (failed 2 runs in 3);
`closing.rs` asks again every 20 ms, and the test holds its ACK back to
prove it (without it: 3 failures in 3).
Slice 4, the tunnel kind on Linux (2026-12-04): `protocol = "link"`
(`Protocol::Link`, switched on from the app only, like OpenVPN 3),
`Manager::link(name, stream)` (`manager/link.rs`), which slice 5's join
will call with the app's stream: the helper's Hello within 10 s, then a tun
device craked opens itself (`link/tun.rs`, `crake_os::linux::open_tun`;
the kernel removes it when the engine ends), its addresses
(`link/address.rs`: the first free of 198.18.0.0/15 and of Crake's
unique local fd5f:9b2c:1d3e::/48, decided 2026-12-04 without the user:
nobody sees them), MTU 1500, and `tunnel_up` with the Hello's DNS servers,
domains and every gateway it reports (until 2026-12-05 only the first
of each family was kept direct: a client with a second gateway, for
failover or over IPv6, could have had it routed into the link, its own
packets looping back; `TunnelInfo::more_gateways`, and the hosts' guard,
the full-tunnel exceptions and the probe's skip list now take
`TunnelInfo::gateways()`, all of them; `link.rs`'s test). Proven by `tests/link_netns.rs` (Linux only: CI's check job runs it through scripts/netns-test.sh; passed on its first run, 934e704, 2026-12-04, in 2.4 s): the
other machine and the company behind it are namespaces of their own,
crake-link runs in one over `ip netns exec`; a host added by hand is
reached, one that refuses is refused to the app, one that doesn't answer
directly is learned by probing, switching off removes the device and ends
the helper. Since 2026-12-05 the same test proves the DNS rescue through
the link: public DNS (a namespace of its own) says a name doesn't exist,
the company's DNS, which the helper read where resolved keeps it, is
asked through the link and knows it, and its address is in the learned
set before the app's first packet, which then reaches the server at once.
That query's UDP flow found a defect: it kept the link, and the helper
on the other machine, up after the tunnel was switched off, until the
flow timed out (fixed the same day; link_engine checks that the link
ends with the engine after every kind of flow).
IPv6 too, the same day: an IPv6 host added by hand is reached through
the link (the company and the other machine on fd40::/48); one not
added is learned by probing (fd40::16: no answer directly, through the
link in 2 ms) and the app's own connection goes through; a name's IPv6
address only the company's DNS knows (db.example.cloud's AAAA) is
routed before the first packet, as its IPv4 one is. The test's network
needed an IPv6 router for it: without one the kernel's neighbour
discovery went unanswered and the app's connection failed "No route to
host" before the learned host was routed. The AAAA step was seen red
with the record taken away. Run in a throwaway Linux container on the
Mac (rust:1-bookworm, the repo copied in, ~5 min the first time).
Seen once, not found (2026-12-05): the AAAA step's connection to
fd40::17 got no answer within its 500 ms in one run of about thirteen
(its message wasn't kept: the run's output was filtered); eight runs in
a row after it passed. If it comes back, keep the log and the reached
error before anything else.

## 1. How craked models a tunnel today, and where a new kind plugs in

- **Config:** `config.rs` `TunnelConfig` with `protocol: Protocol` (anyconnect, gp, pulse, nc,
  fortinet, f5, array, openvpn3, openvpn, ipsec). `gateway` is overloaded already (openvpn3:
  a profile name). A new `Protocol::Link` (name to settle) can carry the machine in
  `gateway` ("container:acme-vpn", "ssh:acme-vm") or in a field of its own (`machine`).
  `deny_unknown_fields`, so a new field is added to the struct, not smuggled.
- **Starting:** `manager/tunnels.rs` `connect_with` branches per protocol and spawns a
  supervisor: `supervise` (openconnect), `supervise_openvpn` (manager/openvpn/run.rs),
  `supervise_ipsec` (Linux). openvpn3 is different: the *app* runs the session and hands
  craked the device over D-Bus (`manager/attached.rs` `attach`). A link tunnel needs a
  `supervise_link(config, stop_rx)` beside them, and, because the app runs docker/ssh
  (below), an `attach`-like call from the app too.
- **The one shared entry:** every engine ends in `Manager::tunnel_up(name, display, info:
  TunnelInfo, first)` (manager/tunnels.rs:180). It checks clashes (`clash`, `own_net`),
  routes the DNS servers to the device (`net.route_dns`), applies routing
  (`apply_routing` → `Routing::up(&Plan)`), tracks traffic by device, re-syncs the SYN
  race, registers DNS (`register_dns` → `resolved.set_link(device, servers, domains)`),
  updates the hush, logs "X is up". The down path is `finish(name, label, state, reason)`.
- **What a tunnel must provide: `info.rs` `TunnelInfo`**: `device`, `address`/`prefix`,
  `mtu`, `dns`/`dns6`/`servers`, `domains`, `address6`, `gateway`/`gateway6`,
  `split_include`/`exclude`. For a link tunnel: device = Crake's own tun; address = one
  Crake picks (a /32, so `own_net` can't clash; range to decide, e.g. 100.64.0.0/10 or
  198.18.0.0/15; not decided); servers + domains = what the helper reports from inside;
  gateway = the VPN gateway's address if the helper can tell it (needed to keep it direct;
  see risks).
- **Routing is per device on every system, so it is reused whole:**
  - Linux (`sys/linux/routing.rs`): nftables `inet crake` sets per tunnel, a mark, `ip rule
    fwmark → table`, the table's default via the device.
  - macOS (`sys/macos/routing.rs`): per-host routes on the device, a scoped default for
    sockets bound to it (`route_add_scoped`), pf NAT per device (`nat()`); `set_path(mark,
    device)` names the device for probes.
  - Windows (`sys/windows/routing.rs`): IP Helper routes by the adapter's LUID, a
    high-metric default for bound sockets, `set_path` likewise.
  - Probes (`probe.rs` `Attempt::through`, by mark) and the DNS rescue
    (`manager/naming.rs` `ask_within`: UDP socket + `sys::bind_device`) reach a tunnel by
    its device. So anything that answers *correctly* on the device works with probing,
    the first-SYN race, the rescue, split-horizon and the DNS checks unchanged.
- **DNS registration per OS** takes the device: Linux systemd-resolved per link, macOS
  /etc/resolver + craked's DNS server (`sys/dns_server.rs`, `dns_links.rs`), Windows NRPT +
  craked's DNS server. Nothing link-specific needed if the tunnel's DNS servers' addresses
  are reached through the device.
- **Constraint found:** craked can't run docker or ssh itself on Linux: craked.service has
  `ProtectHome=yes`, the AppArmor profile (`packaging/apparmor/usr.sbin.craked`) allows
  only `ip`, `nft`, `ss`, `resolvectl`, `openconnect`, `sh`, the hook and `openvpn` to
  execute, and nothing for /run/docker.sock; the user's ssh config, keys and agent are in
  their home. On macOS the Docker socket is the user's too (Colima's or Docker Desktop's,
  in the home folder). This matches design C ("Crake uses your Docker while its app runs;
  quit the app and this tunnel stops"): **the app runs `docker`/`ssh`, craked runs the
  engine.**
  Quitting does it since 2026-12-31 (issue #33: until then the tunnel and its helper went
  on by themselves): `requests/quit.rs` switches these tunnels off and waits for their
  helpers before the app goes; Restart does the same and names them to the new Crake
  (`CRAKE_SWITCH_ON`), which switches them on again. Not covered: an app that is killed
  or crashes (not-now.md).

## 2. How connections reach the helper: recommendation (a)

**(a) A tun device of Crake's own + a userspace TCP/IP stack in craked. Recommended.**
- It needs no new routing code (section 1): learned/pinned hosts go to the device as for
  any tunnel, on all three systems.
- Candidates, read from their sources:
  - `ipstack` 1.0.1 (Apache-2.0, 3.1 k lines, tokio, IPv4+IPv6, TCP+UDP, unknown transports
    as raw; `IpStack::new(config, device: AsyncRead+AsyncWrite)`; deps etherparse, rand,
    ahash, log, thiserror; updated 2026-07, 129 k downloads). README still says "Unstable,
    under development".
  - `netstack-smoltcp` 0.2.5 (MIT OR Apache-2.0, 1.4 k lines over smoltcp 0.14, tokio;
    updated 2026-11, 262 k downloads).
  - `smoltcp` 0.14 (0BSD) directly: most mature, most code to write (socket set, polling).
  - Licences all in deny.toml's allow list. `tun` (WTFPL) and `tun2` (WTFPL) are **not**.
- **A finding that decides the design: both stacks answer a SYN at once.** ipstack's TCP
  stream sends SYN|ACK when the stream is created (src/stream/tcp.rs ~l.515-534), before
  `accept()`'s caller has connected anything; netstack-smoltcp puts a smoltcp socket in
  `listen` per SYN (src/tcp.rs l.149), which also answers at once. With either as is,
  **every probe through a link tunnel would "answer"** and Crake would learn every host.
  So craked keeps a **SYN gate** between the device and the stack: a new flow's SYN is
  held; craked asks the helper to connect; connected → the SYN is fed to the stack (which
  now answers); refused → craked writes a RST back to the device; unreachable → an ICMP
  unreachable (or RST); no answer → nothing (the client's own SYN retries keep waiting,
  held ones are dropped). The stack's device is then an in-memory duplex fed by the gate,
  which ipstack's `AsyncRead+AsyncWrite` device parameter allows. craked already parses
  SYNs (`packet.rs`, `probe::syn_flow`); writing a RST needs a small builder (etherparse
  comes with ipstack).
- Pick **ipstack** (whole streams, tokio-native, IPv6, UDP; the gate covers its one
  problem). Keep the stack behind one module so smoltcp can replace it.
- **The device:** `tun-rs` 2.8.20 (Apache-2.0, updated 2026-12-02, 884 k downloads;
  `async_tokio` feature): Linux tun (via nix, /dev/net/tun, which craked's AppArmor
  profile already allows), macOS utun (named by the system, utunN, as for openconnect:
  `sys/macos/mod.rs` already treats utun devices), Windows: **tap-windows6** through its
  `tap` module (`TapDevice::open("tap0901", name, …)`, the hardware ID of the adapter
  craked already makes with tapctl, `sys/windows/adapters.rs`), never its Wintun path
  (wintun.dll was dropped for SignPath, 0.20.1). **Not verified:** that tun-rs puts
  tap-windows6 in TUN mode (IP packets, not Ethernet frames); its `tap` is layer 2, and
  ipstack wants IP packets. Windows comes last for that reason. tun-rs has its own unsafe
  (536 matches, an external crate); Crake's own code stays without unsafe.

**(b) A transparent-proxy redirect per OS. Not recommended.** Linux has nftables `redirect`/
`tproxy` (and craked owns `inet crake`), macOS pf `rdr` (craked already runs pf for NAT), but
Windows has nothing short of the WFP driver not-now.md already defers. Routing by device would
fork into a second mechanism per OS, probing/rescue would need special cases, and UDP/DNS
redirection differs per system.

Slice 5, the app's side (being built, 2026-12-04). Part 1, the join: craked's
`OpenLink` (`dbus/mod.rs`, `link/stream.rs`) and the app's `Command::OpenLink`;
switching a link tunnel on in the app runs `docker run -i --rm --name
crake-link-<tunnel> --network container:<client> --cap-drop ALL --user
65534:65534 --read-only --security-opt no-new-privileges crake-link:<version>`
(`crake/src/link/`, the gateway written `container:<client>`) and hands craked
the other end; switching off lets craked close its end, so the helper's stdin
ends and `--rm` removes it (stopped after 10 s if it doesn't). Tested by
`wire_tests.rs`'s `linked` step (Linux): a real socketpair over real D-Bus,
crake-link's serve in-process, craked past the Hello. Part 2: the read end
of docker's stderr crosses in the same call (`link/said.rs`); a link that
ends in trouble quotes its last line ("The other machine ended the link
before it said what it is. It said: “docker: Error response from daemon:
No such container: acme-vpn.”"); the wire step proves it with docker's
words on a pipe. Part 3, the image (`crake/src/link/image.rs`, `tar.rs`):
`crake-link:<version>` is made the first time it's needed, from the static
helper (`/usr/libexec/crake/crake-link`, or a development build's
`target/<arch>-unknown-linux-musl/<profile>/crake-link`), as a one-file tar
written here (ustar, read back by the system's tar in its test) piped into
`docker import --change 'ENTRYPOINT ["/crake-link"]'`; nothing comes from a
registry. The gateway names the VPN's device inside when it isn't tun0
(`container:acme-vpn/ppp0`); the helper gets `--device`. The packages ship
the static helper (.deb and RPM, Arch; docs/engineering/packaging.md); not
NixOS yet. Not verified: that AppArmor lets craked read a pipe the app
passed (its profile allows `network unix stream`, which covers the link
itself; the VM test with AppArmor will say). The press answers at once: the app shows the
tunnel connecting while the image is made and the helper started (a
second or two the first time), and off again with the reason if that
fails; craked's state takes over once it has the link. Not yet: the
scenario suite's link scenario (on every
system once slices 6 and 7 bring the others). Proven with real Docker by
`scripts/link-e2e-test.sh` (CI's check job; first passed in run
47310071511, 6.9 s): the image made, a host added by hand and one
learned through the client's network, the client's restart heard and
the tunnel back. Part 4, restarts
(`crake/src/link/restarts.rs`): while the tunnel is on, `docker events
--filter container=<client> --filter event=start` runs beside the helper;
each start asks for the tunnel off and on again (the app's Reconnect), as
the helper is left in the client's old network; switching off stops it. Nothing in the app makes such a tunnel yet (New
tunnel's design is slice 7's), so there is no CHANGELOG line.

Slice 6, macOS (being built, 2026-12-04). craked's side: the link's device
is a utun craked opens itself (crake-os's `open_utun`, the kernel control
API openconnect uses, not tun-rs: one more dependency for twenty lines
already there), named by the kernel ("utun7"), so the tunnel's device is
whatever name it got. A utun puts the packet's address family (4 bytes)
before each packet; `link/frame.rs` takes it off what's read and puts the
right one on what's written. Everything else (addresses, routes, the
resolver files) is the macOS code every tunnel uses. Tested as root on
CI's Mac (`craked/tests/macos_link.rs`): the utun made, its addresses, two
added hosts (IPv4 and IPv6) routed to it, and each connection answered by
the engine through it (the helper in-process can't keep to a device on
macOS, so each is refused, which the app hears at once; without the link
it would wait). The app's side is the Linux one (`crake/src/link/` is
Unix's, the descriptors cross macOS' app socket as they cross the system
bus): Docker on a Mac runs Linux in a machine of its own (Colima or Docker
Desktop), so Crake.app carries the static helper for both kinds of that
machine (`Contents/Resources/crake-link/linux-aarch64`, `linux-x86_64`,
cross-built and linked by rust-lld) and the app picks by `docker info`'s
architecture (`link/image.rs`). Not yet: tried on a real Mac with Docker
(CI's Mac has no Docker), and the scenario.

Slice 6, Windows (built 2026-12-04, decided then without the user:
nothing anyone sees differs from the other systems). The device is a
tap-windows6 adapter, `crake-<tunnel>`, made with tapctl as openconnect's
is, opened by craked in TUN mode as openconnect opens it (crake-os's
`windows/tap.rs`: `\\.\Global\{GUID}.tap`, CONFIG_TUN with network and
mask 0.0.0.0 so the driver answers ARP for every address, media
connected), read and written with overlapped I/O by a thread each
(`craked/src/link/tap.rs`), removed when the tunnel ends; IPv6 goes via
the driver's fe80::8 as for openconnect. The join: Windows' loopback
D-Bus can't carry a handle, so the app sends the values of its handles
to docker's stdin, stdout and stderr in `OpenLink` and craked, the
service, takes them over from the caller's process, whose id the
connection vouches for (crake-os's `windows/handles.rs`, DuplicateHandle;
`link/handles.rs`), as Unix passes descriptors; tokio reads and writes
the anonymous pipes on its blocking threads. The installer carries the
static helper for Docker Desktop's Linux machine of its kind
(`crake-link\linux-x86_64`, or `linux-aarch64` on Windows on ARM), built
on Linux and linked by rust-lld; every docker the app starts has no
console window. Tested in CI's windows-gateways job against the
installed service (`crake/src/windows_link_test.rs`): the test plays the
app with pipes of its own and serves the helper in-process, so the
handles taken over, the adapter in TUN mode, two hosts (IPv4 and IPv6)
routed to it and each connection answered through it are proven; Docker
isn't there for Linux on GitHub's Windows runners. First run is CI's.
Not yet: tried with Docker Desktop on a real Windows.

Slice 7, the machine over ssh (built 2026-12-04, decided then without
the user: nothing anyone sees changes until the UI). A tunnel's gateway
`ssh:<host>` (an alias of the person's ssh config, a name or
`user@name`), or `ssh:<host>/<device>` when the VPN there has a device
of its own. The app (`crake/src/link/ssh.rs`) runs the system's `ssh`
as the person (their config, keys and agent; `BatchMode`, so a machine
that wants a password says so instead of waiting for one; a name that
starts with `-` is refused, so it can't be read as an option), asks
`uname -m`, copies the static helper for that kind once per version to
`~/.cache/crake-link/crake-link-<version>` (written to a `.part` file
and moved into place), then runs it with `ssh -T` as the link, keeping
to the device named or, with none, `--source auto`: the address the
machine's default route leaves from (the helper asks the kernel with a
UDP socket "connected" to a documentation address; nothing is sent).
That's FortiClient in a VM (a /32 on eth0 and a default route by it).
Since 2026-12-05 `auto` is looked at every second, as a device is: up
while a VPN holds the way to the internet (the IPv4 route the kernel
takes there, longest prefix then lowest metric, is anything but a
default through a router: FortiClient's on-link default ahead of the
old one, a client's device taking the default or OpenVPN's two
halves), down otherwise, and each new connection leaves from the
address of that moment (`serve::keeping`). Until then it was resolved
once, when the helper started: switched on before the person signed in
there, it took the VM's own address on its network, called the VPN up
at once (no "Waiting for you") and kept sending from that address after
the sign-in; and a VPN back with another address (FortiClient's changes
each session: 172.20.104.168, then 172.20.105.70, the colleague's VM)
needed the helper started again. Not handled: a VPN that swaps the
default for its own through a router, or routes by marks in a table of
its own (WireGuard): there the person names its device. Proven by
hello.rs's route shapes (red with the metric ignored: FortiClient's
default then ties with the machine's own) and serve.rs's test; not yet
on a real VM.
craked's side is the container's: the same `OpenLink` and engine.
Nothing follows a machine's restarts, as `docker events` does for a
container: a VM restarts its VPN on its own, and ssh ends with the
machine (`ServerAliveInterval` 10 s, 3 missed). Tested with real ssh in
`scripts/link-e2e-test.sh`: a stand-in machine (sshd in a container,
its default route by its own address with no gateway) reached as
`acme-vm` through an ssh config of the test's own; the helper copied
there, two hosts reached through it (one added, one learned), the
helper gone on the machine once switched off, and on again with the
copy kept. Not yet: a real VM, the colleague's FortiClient one; the UI
for it (below).

Slice 7, New tunnel for a container (built 2026-12-04, as the
prototype draws A, C, E, G: `crake/src/new_tunnel/machine.rs`). "Another
machine" is the last of the protocols, under "Connected by another
program"; chosen, the gateway's field gives way to Machine, the
containers Docker has (`link/containers.rs`: `docker ps -aq`, then
`docker inspect`; Crake's own `crake-link-*` and those on the host's
network left out; one that isn't privileged and has no NET_ADMIN, or
shares another's network, is "usually can't hold a VPN", hidden behind "Show them"; asked again every
3 s while Docker is off). Sign-in is the "You sign in inside acme-vpn"
step with the amber notice about the company's check; Routing offers no
Everything, and craked refuses `full` for a link tunnel too. Switching
on starts a stopped container (`docker start`, G; the Docker e2e stops
its client first). The helper's container is `crake-link-<client>`.
Copy the design doesn't have, written then: Docker with no containers
("Docker has no containers here yet. Your VPN client's appears once
it's made."), a stopped container that can't hold a VPN ("Container,
not running · usually can't hold a VPN"), and no Docker without the
prototype's "a virtual machine doesn't" (no VM row yet). Proven by
headless window tests (`new_tunnel/tests_machine.rs`: the whole flow to
AddTunnel's fields) and by screenshots of `CRAKE_DEMO=1
CRAKE_SHOW=newtunnel:<step>:link` beside the prototype's, dark, all
three steps. Built since (below and in later slices): the VM's row,
the panel's states and the machine's name in its line (M), tunnel
detail's and Settings' facts, Traffic's frame (O). Not yet: a
container's VPN device other than tun0 (none is asked; the gateway may
name one).

The VM's row in New tunnel (Q, built 2026-12-04). The prototype's "You
run one command in it" was the port-and-code way that ssh replaced; its
own proposal, design/proposals/another-machine-vm.html, Q picked by the
user on 2026-12-04 ("Q lgtm") after three independent reviews. "A
virtual machine" follows the containers (alone, all corners round, when
none are listed; without Docker it's the one choice: "Crake didn't find
Docker here. A container needs it; a virtual machine doesn't."). Its
hosts are the `Host` names of `~/.ssh/config` without `*`, `?` or `!`,
`Include` followed 16 deep as ssh does, each resolved with `ssh -G`
(address, user, port); a host whose user is `git` is a code host, not a
machine, and is left out (`link/ssh_hosts.rs`). One whose address is
on a network of this computer comes first, the rest in the fold (Unix:
the interfaces' own networks; Windows doesn't tell yet, so every host
is in the fold there). Picked, the machine is asked at once and nothing
is copied (`ssh -T -o BatchMode=yes -o ConnectTimeout=10 <host> 'uname
-s; cat /etc/os-release'`, `link/ssh_look.rs`; the tunnel's own ssh
waits 10 s too since then): Linux answers with its distribution;
macOS, Windows or another system says so and can't be chosen; each way
ssh turns Crake away has its own amber notice or line: a key turned
down (`ssh-copy-id <host>`, then "If it says you have no key, run
ssh-keygen first"; no command on Windows, whose ssh has none), a
machine ssh hasn't met (`ssh <host>` once, answered there: Crake never
answers that for you), a changed key (`ssh-keygen -R`, `[address]:port`
off port 22), no ssh server (`sudo apt install openssh-server`), no
answer in 10 seconds, anything else in ssh's last line; each with Ask
again. Continue waits for an answer ("Crake needs build-01 to answer
first."). Edited, an `ssh:` tunnel has its machine picked and asked
again. One departure from the mock: the command's Copy is DESIGN.md's
joined Copy (IPsec's install line), the component the app has, not
the mock's separate button. Demo mode: `CRAKE_SHOW=newtunnel:1:link:ssh:<host>`
opens scrolled to the answer. Proven by headless window tests
(`new_tunnel/tests_machine.rs`: a host picked to AddTunnel's
`ssh:acme-box`; a refusal holding step 1, its Copy and Ask again; a
name typed and asked on Enter; each refusal's command; an edited
tunnel's machine), unit tests of reading the settings and ssh's answers
(a fake ssh), a step in all three journeys
(`journey_kit::a_virtual_machine_on_the_way`), and screenshots of each
state beside the proposal's mocks, both themes. Not yet: a host the
settings name only with a pattern (typed instead), a VM running macOS
or Windows (the helper needs Linux), a real VM.

The sign-in relay for a container's client Crake doesn't know (I and
K's "raw" board, built 2026-12-04;
design/proposals/another-machine-sign-in.html). New tunnel's step 2 for
a container asks "How does the client connect?": the command, in mono,
as one would type it in a terminal (`crake_proto::link::command`: words
apart at spaces, quotes and backslashes as a terminal reads them, one
line, 400 characters at most, an unclosed quote refused). Empty, the
person signs in inside the container, as before (E). craked keeps it as
the person's own setting (`own.rs`'s `command`: only for a
`container:` gateway, never from IT's files) and gives it back for Edit.
Switched on, the app starts the helper as before and opens the sign-in
window, which runs `docker exec -i -t <container> <words>` as arguments
(no shell) on a pseudo-terminal of the app's own (`crake_os::unix::
open_pty`, `link/relay.rs`). What the client writes is read as its
terminal shows it (colours and cursor moves dropped, a carriage return
writing over its line, a backspace taking a letter back, the last 40
lines), and each time it is quiet for 400 ms the window shows its words
and one field ("Crake doesn't know this client. Its own words:", "Your
answer", Continue, Don't connect). An answer is typed into the terminal
with Enter: never on a command line, never in a log. The command runs as
long as the tunnel is on (a client like openconnect holds its VPN in the
foreground): the window may go once the tunnel is up, and what the
client says after is read and let go; switched off, or Don't connect,
it ends (Don't connect switches the tunnel off too). Ended well, the
window waits for the VPN ("Bringing the tunnel up"); ended otherwise, it
shows the proposal's "fail" card for a client Crake doesn't know (built
2026-12-05, the prototype's source): "Couldn't connect Nordbank", "The
command in nordbank-vpn ended. Its own words are below.", the steps
(Asked the client in nordbank-vpn, Connection failed) and "The client
said: "Login failed."", with Copy for helpdesk (which keeps the whole
sentence), Try again and Close; never a gateway's words, as Crake never
saw the gateway (until then the gateway's card said "ACME's gateway
didn't accept the sign-in" and "openconnect said:"; `client::failure`,
`Spec::program` names "The client"). Two departures from the proposal,
written down here and in not-now.md: the dots come from the question's
words (password, passcode, passphrase, secret or PIN; since 2026-12-06
read by `link::asked`, which also names the field, puts a yes-or-no form
first and asks the certificate and yes-or-no questions in Crake's words:
design/proposals/client-asks.html, A, proven by `asked.rs`'s tests,
`signin_view/tests_asks.rs` and the VPN e2e answering by what was
recognised), not from whether
the client echoes, since docker puts this end of the terminal raw and
the container's own terminal does the echoing (the trial of 2026-12-01
read `stty` inside the container, which needs a shell there); the steps
say "Reaching acme-vpn" until the client first speaks. Windows has no pseudo-terminal for it yet: New tunnel
shows E's "You sign in inside" there and keeps a command made elsewhere.
Proven by unit tests (`relay_tests.rs`: the terminal's text, the dots'
words, a run through a real pseudo-terminal against a fake docker that
reads with `stty -echo`, its failure), crake-os's pseudo-terminal test,
craked's (`own.rs`: kept, given back, refused for a machine over ssh,
an unclosed quote), New tunnel's (`tests_machine.rs`: refused, sent,
given back on Edit, none for a VM), the sign-in window's against a fake
docker (`signin_view/tests_client.rs`: the user, then the password in
dots, Ran, up; a failure in the client's words; Don't connect switching
the tunnel off, a mutation proving it), and against real Docker in CI
(`e2e_link_test.rs`, an Alpine shell playing a client: the password not
echoed back). Step 2 matched to i.webp by screenshot, both themes (the
window's own frame is the app's); the question matched to raw.webp the
same way (`CRAKE_DEMO=machine CRAKE_SHOW=signin:acme
CRAKE_DOCKER=<a stand-in client>`, the window in front, the person
asked first: macOS doesn't redraw a window behind the front app), at
the sign-in window's own width (340, design/screens/sign-in.html),
where the proposal drew it 452 wide.

The browser relay (K's "tab", being built from 2026-12-05, the way the
trial of 2026-12-01 went, not-now.md): a client that signs in through a
browser runs `xdg-open <page>`; Crake puts its helper, named `xdg-open`,
first in the PATH of the command it runs in the container, and the
helper writes the page's address to the client's terminal in a sequence
of Crake's own (`crake_proto::link::page`: an operating system command
numbered 7301; only an https page with a host, at most 8 KiB). The relay
reads it there and opens it in the person's browser, once per sign-in
(the trial's rule "its host shown" isn't met yet: the approved tab card
has no place for it; design/proposals/sign-in-page-host.html, 2026-12-05,
draws five ways: in the sentence, in the row it waits on, asked every
time, asked the first time per host, or opened at once on the tunnel's
own gateway and asked otherwise; the user picked E with D the same day:
the host in the row it waits on, a question for a host the tunnel
hasn't opened, remembered per tunnel and listed in Edit; E's opening at
once on the tunnel's own gateway waits for K's known clients, which
know the gateway, and until then every container's client is D). The page's
answer comes back to a port the client listens on at 127.0.0.1 in the
container: `crake-link --listening`, run in the client's network, names
the new port there and `crake-link --carry <port>` carries each
connection Crake takes on that port here, for that sign-in only (until
2026-12-05 planned through the helper's own container). In four parts:
(1) the helper's three modes (built 2026-12-05: `crake_link::sign_in`,
`main.rs`'s `Mode`, unit tests for each: the sequence, the listeners
read from a container's /proc/net/tcp, a connection carried both ways,
the names it answers to); (2) the relay: the stand-in placed, the
sequence read, the "tab" card ("Asked the client in acme-vpn", "Waiting
for you in Firefox", Open the page again) (built 2026-12-05:
`link::stand_in` copies the helper for Docker's machine in with `docker
cp` to /tmp/crake-sign-in and runs the command with that folder first
in the image's PATH and BROWSER set; the relay's `Screen` takes the
sequence out of the client's words, the first page of a sign-in opens,
a second doesn't; while it's open the client's quiet isn't taken
for a question unless it stops mid-line, as a program waiting for a
typed answer does; without a helper, or when Docker refuses the copy,
the command runs as before, said with CRAKE_DEBUG: the client's own
opener then fails in its own words, which the window shows); (3) the answer's way back:
this computer's listener on the same port and each connection through
the client's container (built 2026-12-05, `link::answer`: the helper
goes in beside the stand-in as /tmp/crake-sign-in/crake-link, which
shares the client's network as the helper's own container would and
doesn't depend on that container being up yet; `--listening` runs
before the command and again when the page opens, and only a port
opened between the two is carried, through `docker exec -i <container>
…/crake-link --carry <port>` per connection, until the sign-in ends; a
port taken here fails the sign-in in words that say which; a client
whose page needs no answer that way opens no port and nothing is
carried); (4) a test against real Docker in CI (built 2026-12-05:
e2e_link_test's `a_container_s_client_signs_in_through_the_person_s_browser`,
run by scripts/link-e2e-test.sh, whose client container is
python:3-alpine since: a client that listens on a random port at
127.0.0.1, opens its page with xdg-open and waits; the test, as the
browser, answers at the address the page names, and the client signs in
and ends well, and Crake's copies are gone from the container). When
the sign-in ends, however it ends, Don't connect included, Crake's
copies leave the container (`docker exec <container> rm -rf
/tmp/crake-sign-in`, before the window hears the end; the user,
2026-12-05: "If it does not need to be approved by a user then remove
them. So that the container is clean."). Ended from Crake (switched
off, Don't connect, a sign-in opened anew), the client is sent Ctrl-C
through its terminal, which the container's terminal turns into an
interrupt, and given 5 s to end before docker's end here is killed
(since 2026-12-05: killing `docker exec` alone left the client running
in its container, as Docker doesn't pass that on, so a switched-off
tunnel's openconnect held the VPN on there; relay_tests.rs's
`ended_from_crake_the_client_is_interrupted_in_its_container`, red
before). A client that ignores Ctrl-C (or puts its terminal raw) still
goes on in its container: not yet handled. A real client (2026-12-05):
the stock openconnect in a container, against ocserv as the company's
gateway on a Docker network of their own (scripts/link-e2e/, built from
ubuntu:26.04), signed in through the relay as typed in New tunnel
(`openconnect 198.51.100.10`: its own questions, trust the certificate,
the user, the password, answered one at a time), the VPN up inside, the
tunnel connected, a host behind the gateway learned through it, and,
switched off, the client's VPN gone too (e2e_link_test/vpn.rs, run by
scripts/link-e2e-test.sh in CI). Not yet: K's known clients (Cisco
Secure Client first, its words unknown until it is tried), a client
other than openconnect.

Slice 7, the VPN's state (built 2026-12-04, as the prototype's panel
states need it; decided then without the user, nothing on screen
changed yet). Until then the Hello said what the VPN was even before
anyone had signed in inside, and the tunnel was "Connected" with no VPN
behind it. Link protocol 2: the Hello says only what the helper is and
how it keeps to the VPN; the first stream then says `Vpn::Up(Inside)`
(addresses, DNS, domains, gateways) or `Vpn::Down` at once and again on
every change (the helper looks every second: a device is up while it
has an address, a given source address always is). craked makes its
device at the Hello and stays Connecting (since 0: the panel's "Waiting
for you") until the first Up, which connects the tunnel as before; Down
after Up keeps what was routed (never sent around the VPN meanwhile),
is Connecting with `since` kept ("Its VPN is down") and logs "The VPN in
acme-vpn is down."; Up again is "ACME is back." A client that stops
reads as Down (its device went with it) until the app hears it start
and switches the tunnel off and on. Proven by both_ends.rs (each state
heard, in order, and the watch closing with the link) and macos_link.rs
as root (waiting, connected, down with its host still routed, back).
A VPN that changes while it stays up (its DNS, its domains, its
gateways; a client's reconnect too quick to be seen as down) is
followed at once since 2026-12-05 (`vpn_changed`): its DNS servers
routed, its routing applied as its gateways now allow, its DNS asked
for its domains, without a word in the log, as nothing went down
(until then only once it went down and up). Proven in link_netns.rs:
the company's DNS moves to another server and a second gateway appears
while up; a name only the new server knows is routed first, a network
covering the new gateway is refused, the log has no "is back"; red with
the change ignored ("the new DNS wasn't followed").

Slice 7, the panel's part (built 2026-12-04, as the prototype draws it
and M, `crake/src/model/machine.rs`). A link tunnel that waits reads
"Waiting for you" with "Sign in inside acme-vpn." under its profile
line, and the tray's amber badge; one whose VPN went down reads "Its VPN
is down" with "If acme-vpn asks, sign in there. What goes through it
can’t be reached until it’s back.", no badge; either way the header
still says Listening (the tunnel is on and Crake listens; it isn't
coming up). Otherwise the profile line ends " · in acme-vpn" (M), cut
with the line. craked's first line for it is the prototype's "ACME
connected." / "The VPN in acme-vpn is up. Names under acme.internal are
asked there."; the Log window draws the machine's name in mono. Proven
by `panel/tests_machine.rs` (headless, each state's words and badge) and
screenshots of `CRAKE_DEMO=machine-waiting|machine-down|machine
CRAKE_SHOW=panel` beside the prototype's (`?view=panel&tun=wait|lost|on`),
dark, row by row.

Stopped and Starting… (built 2026-12-04, the prototype's `tun=stopped`
and `tun=start`, G). The app follows the client's ends as well as its
starts (`docker events`, `event=start` and `event=die`: a stop, a crash
and a restart's first half all end in `die`; `link/restarts.rs`) and
keeps what it heard with the tunnel while it's on
(`model::machine::Running`; craked doesn't know it). Stopped: "Stopped"
with Dismiss (switches it off), "acme-vpn isn't running. What goes
through it can't be reached until it's back." and Start it, which runs
`docker start` and shows "Starting…" with the dashed head and "Then you
sign in inside acme-vpn." until Docker's start is heard (then off and on
again, as before) or `docker start` fails (Stopped again, and why). The
badge is the red one, and the header says Trouble, as for any tunnel that
stopped on its own; the prototype's header is the same "Listening" in
every state, not a choice for this one. Proven by
`panel/tests_machine.rs` (the words, the badge, Start it and Dismiss
pressed), `model/machine.rs`'s and `link/restarts.rs`'s unit tests,
`e2e_link_test.rs` (a real `docker restart` heard as a stop, then a
start) and screenshots of `CRAKE_DEMO=machine-stopped|machine-starting`
beside the prototype's, dark. The stop said in the Log window, as the
prototype says it ("acme-vpn stopped.", with "What goes through ACME
can't be reached until it runs again. Everything else is as it was."),
since 2026-12-05: craked doesn't hear Docker, so the app tells it
(`MachineStopped`, D-Bus); craked says it once for a tunnel that's
connecting or connected (a restart's first half is a `die` too), and the
VPN going down with it isn't said again ("The VPN in acme-vpn is
down."); back, "ACME is back." as before. Proven by `link_netns.rs`
(said twice, logged once, the VPN's own line not logged) and a step in
`wire_tests.rs` (the call over D-Bus; a tunnel in trouble: nothing).
Not yet: a VM's or an ssh machine's stop (no events to follow: there
the VPN is down, which is what it says).

Tunnel detail and Settings (built 2026-12-04, as the reviewed mocks
another-machine/detail and through-a-machine.html say). Tunnel detail's
facts: Protocol "Its own VPN client", and "Container" (or "Machine", over
ssh) with the machine's name in place of the gateway; its title row says
what the tunnel waits for, as the panel does (Stopped with the red dot);
the policy box is the person's, "Your profile, learning as it goes." (or
asking before each host, or sending only what you list) over "The
company's check sees acme-vpn, not this computer.". Settings → Tunnels
shows "acme-vpn · Its own VPN client" where other tunnels show their
gateway, from tunnel detail's protocol names (Settings' copy of the table
went). Proven by unit tests (`tunnel_detail/facts.rs`,
`model/machine.rs`) and screenshots of `CRAKE_DEMO=machine
CRAKE_SHOW=detail:acme` and `settings:tunnels` beside the mock, dark: the
same facts and policy box.

Traffic's frame (built 2026-12-04, O): a tunnel through another machine
stands in a frame named after the machine (`traffic_view/mod.rs`,
`frame`; the geometry is the mock's source: 6 px each side and below,
22 px above for the name, radius 14, the `line` tone), and its lines end
at the frame's edges (`graph::paths`). Proven by a unit test (the lines'
ends with and without a frame) and crops of `CRAKE_DEMO=machine
CRAKE_SHOW=traffic` beside t-o.webp, light and dark, at full size.
Where things go (the same page, 2): a tunnel's hosts while its VPN is
down read "ACME's VPN is down: not reached until it's back", while its
container is stopped or starting "acme-vpn isn't running: not reached
until it's back", since "direct for now" would be untrue there; waiting
for the first sign-in stays "isn't connected: direct for now" (craked
routes nothing for it until the VPN is first up). Proven by
`traffic_view/tables.rs`'s test.
Decided with the user (2026-12-04, asked in the questionnaire): the
prototype's tunnel events ("ACME connected.", "The VPN in acme-vpn is
down.") stay in the Log window; the panel's What Crake did keeps to
decisions, for every tunnel, as the row already says the state. The
prototype differs there on purpose.

## 3. The stream between craked and the helper

- **One byte stream:** `docker run -i` / `ssh -T` stdio (no shell, no port, as the design
  keeps). Multiplexing and per-connection flow control are needed: one slow download must
  not stall the rest or buffer without bound.
- **Recommended: `yamux` 0.14.1** (Apache-2.0 OR MIT, paritytech/libp2p, 33.7 M downloads,
  updated 2026-09; 256 KiB credit per stream by the spec, 512 streams default, settable).
  It is futures-io based: wrap tokio's halves with `tokio-util`'s `compat` (MIT).
  `tokio-yamux` (MIT, nervos) is an alternative native to tokio; not read.
- **On top, Crake's own small protocol** (serde_json or a fixed binary header; versioned),
  in crake-proto so both ends share it:
  - Stream 0 / first frames: `Hello { version, helper, via: device or source address }`
    from the helper, then the VPN's state (`Up { addresses, dns, domains, gateways }` or
    `Down`) at once and on each change (link protocol 2, 2026-12-04; until then the Hello
    carried what the VPN was); a version mismatch is a sentence
    ("crake-link 0.21 talks to Crake 0.20: …").
  - Per TCP flow, one yamux stream: `Connect { dst, port, family }` → `Connected` |
    `Refused` | `Unreachable` | `NoAnswer(after)` (these map one to one onto `probe::Direct`
    and the gate's answers), then raw bytes; half-close as yamux close.
  - Per UDP flow, one yamux stream with length-prefixed datagrams (DNS rides this: the
    tunnel's DNS servers are routed to the device like any host).
  - Errors as sentences (practices: "Errors are sentences").
- Plain length-prefixed frames of our own instead of yamux: ~300 lines plus credit-based
  flow control written and tested by hand; only if yamux proves awkward.

## 4. The helper `crake-link`

- A new workspace crate `crates/crake-link`: a static binary (musl) for linux x86_64 and
  aarch64 (Docker on a Mac runs an aarch64 or x86_64 Linux VM; a VM can be either).
  Its only jobs: say Hello, open connections bound to the VPN, copy bytes, answer UDP.
  No listener, no shell, no file access beyond reading the system's DNS settings.
- **Container (design C):** the app runs, as the person, roughly
  `docker run -i --rm --name crake-link-<tunnel> --network container:<client>
  --cap-drop ALL --user 65534:65534 --read-only --security-opt no-new-privileges
  crake-link:<version>`. Proven 2026-12-01 (not-now.md): such a container, all caps dropped
  and not root, sees the client's link, routes, DNS server and domains, answers over
  `docker run -i`, and a TCP socket bound to the stand-in link (`SO_BINDTODEVICE`) went
  nowhere else. The image without a registry: a tar of `/crake-link` piped into `docker
  import - crake-link:<version>` (**not verified**). The restart trap: after the client's
  container restarts, the helper is in the old network namespace; the app watches
  `docker events` for the client and starts the helper again.
- **VM (a colleague's case, Nordbank's FortiClient in a VM):** the app runs `ssh -T <host alias> <path>/crake-link
  --source <VPN address>` with the person's own ssh config and agent. The binary goes there
  over the same ssh (`ssh <alias> 'mkdir -p ~/.cache/crake-link && cat > …'`, arch from
  `uname -m`), versioned by name. FortiClient there makes **no tun device**: its address is
  a /32 on the VM's ethernet with a default route by it, so the helper binds to the
  **source address**, not a device (seen 2026-12-02: a request bound to that address
  reached the company's server; public names resolve through its DNS). DNS settings read
  from systemd-resolved's files or `/etc/resolv.conf` inside (which works where: **not
  verified**).
- **App → craked (built 2026-12-04, decided then without the user: nothing
  anyone sees changes):** the app makes a socketpair, gives one end to
  `docker run -i` as its stdin and stdout, and passes the other to craked as a
  descriptor in the D-Bus call `OpenLink(tunnel, h, h)` (the stream, and docker's stderr) (zbus carries it on the
  system bus and on macOS' app socket; polkit-guarded like the rest). craked
  reads and writes the helper's stream itself: no token, no socket of its own
  for others to find, and the bytes don't pass through the app. Windows'
  loopback port can't carry a descriptor: there, slice 6 takes the plan below.
  Until 2026-12-04 the plan for every system was this: a D-Bus call (polkit-guarded like the rest, `dbus/guard.rs`) `OpenLink(name)`
  returns a one-time token; the app connects to a local socket of craked's (Unix socket in
  /run/crake, Windows named pipe, like `hook_server.rs`), presents the token, and copies
  bytes both ways. Later, on Unix, the child's fds could be passed (SCM_RIGHTS) to skip the
  copy; that is unsafe code and would live in crake-os.

## 5. Build order, slice by slice

Each slice: red before green, the size/lint/magic-number rules, coverage floors kept.
New D-Bus calls get a `wire_tests.rs` step; new entry points a journey step; new behaviour
a scenario (one per test, `not_here` where a system can't run it).

1. **The wire protocol** (crake-proto `link` module, shared). Unit tests: Hello round trip,
   version refusal sentence, each Connect outcome, UDP framing, bounds (frame size, stream
   count). Files: `crates/crake-proto/src/link.rs`.
2. **`crake-link` itself** (new crate, workspace member, lints and `forbid(unsafe_code)`).
   Unit tests over an in-memory duplex with a local TCP/UDP server: connected/refused/no
   answer/half-close; binding to a device (Linux) and to a source address. Add to
   `.practices/coverage-floors` and the magic-numbers list.
3. **The engine in craked, no OS device yet** (`craked/src/link/`: `gate.rs`, `stack.rs`,
   `relay.rs`, each under 700 lines): ipstack over an in-memory device, the SYN gate, the
   relay to a yamux session. Unit tests feed packets: SYN to a refusing host → RST; to a
   silent host → nothing; to a listening one → SYN|ACK only after `Connected`, data both
   ways; UDP round trip; IPv6.
4. **The tunnel kind on Linux** (`config.rs` Protocol, `manager/link.rs` with
   `supervise_link` → `tunnel_up`, the tun device behind `sys/linux/`), driven in tests by
   a helper run in another namespace over pipes (`ip netns exec client crake-link`), a
   stand-in for docker. netns test (`crates/craked/tests/link_netns.rs`, its own fresh
   container per `scripts/netns-test.sh`): a "client" namespace with a stand-in VPN link
   and a server only it reaches; assert a pinned host is reached, a probe learns a host that
   only answers inside, a refused host isn't learned, the rescue finds a name only the
   inside DNS knows, nothing leaves past the stand-in link.
5. **The app side and the D-Bus join** (`OpenLink`, the local socket, token, the app
   running `docker run -i …`, `docker import`, `docker events` for restarts). wire_tests
   step; a Linux CI job with Docker (a client container with a stand-in VPN, the restart
   trap); the scenario suite's first link scenario.
6. **macOS** (a utun of craked's own, Docker in Colima or Docker Desktop), then **Windows**
   (tap-windows6 in TUN mode, after checking it gives IP packets; Docker Desktop).
7. **The VM over ssh** (copy the binary, `--source`, Hello from resolved's settings), tried
   with that colleague. Then the sign-in relay (I, K) and the UI already decided (A, C,
   E, G, M, O).

## Risks and unknowns

- ipstack's "unstable" label and its SYN-at-once behaviour (the gate answers the second;
  a soak test answers the first). `unmaintained = "workspace"` in deny.toml applies to it
  as a direct dependency.
- Loops: the VPN gateway's own address must stay direct on this computer, or the client's
  packets (which leave through Docker's VM or the VM's NAT, looking like this computer's)
  would be routed back into the link. The helper must report the gateway, or Crake must
  refuse to learn addresses the client itself is talking to. How the helper finds the
  gateway (openconnect/FortiClient routes inside) is **not verified**.
- **Half-close: carried since 2026-12-05, on ipstack's main.** ipstack 1.0.1
  answered the app's FIN with its own at once (`stream/tcp.rs`, "we don't wait"), so an
  app that sends its request, shuts down writing and then reads the answer (`nc -N`,
  some HTTP/1.0 clients) got nothing back; and a FIN carrying the app's last data
  (ACK|PSH|FIN in one segment) was dropped whole ("unnormal case, we do nothing").
  Upstream fixed both in November (#126, #127), unreleased; Crake vendors its main
  until 1.0.2 (`vendor/ipstack/CRAKE-VENDOR.md`, the user's choice). Proven by
  link_engine.rs's `the_answer_comes_after_the_app_closed_its_side` and
  `a_request_that_carries_the_fin_is_answered`, red with 1.0.1.
- UDP: ipstack keeps per-flow state with a timeout; QUIC through the link is untested.
  ICMP isn't carried (ping fails; the proposal says "only outgoing connections").
- tap-windows6 TUN mode through tun-rs (not verified); musl static builds of crake-link for
  two architectures shipped in every package, Mac and Windows installers included (new CI
  targets, and the Windows inventory grows).
- The app must run for a link tunnel to work (design C's stated cost); the bytes go through
  the app once (one more copy; the 2026-12-01 trial measured 104 MB/s through Docker alone).
- Docker's `container:` network mode copying the client's resolv.conf is what the
  2026-12-01 trial saw on Colima; Docker Desktop and Linux Docker are not tried.
