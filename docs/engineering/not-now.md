# Not now (written down to come back to)

Moved here from CLAUDE.md on 2026-10-21 (the user's rule on keeping CLAUDE.md small: detail lives in the documentation it belongs to; CLAUDE.md keeps the rule and a pointer). Nothing was dropped in the move; add to this file from now on.

**The rule (the user, 2026-10-14): whatever we decide not to do right now
is written down, here or next to the code it concerns, in the same
commit.** A doc comment on a stub isn't enough; prefer code that fails
loudly over a silent stub. Done items leave this list. Others are
recorded where they belong: the WFP driver and OpenVPN on Windows
(Other platforms), Windows code signing, bundling openconnect on macOS,
"Start at login" on macOS (Releases), distros without systemd-resolved,
the AUR account, Fortinet's tests (7f, CLAUDE.local.md).

- **ipstack vendored from its main until 1.0.2 (the user, 2026-12-05).**
  1.0.1 carries no half-close, which container and VM tunnels need;
  upstream fixed it in November, unreleased. Once 1.0.2 is on crates.io,
  drop `vendor/ipstack` and its `[patch]` line
  (`vendor/ipstack/CRAKE-VENDOR.md`); the lint gate fails while Cargo
  doesn't use the copy (`scripts/check-ipstack-vendor.sh`).
- **Zed upstream, GPUI change 3 (Xft.dpi at runtime; 2026-10-14).** The
  branch is ready (github.com/ondrej-simon/zed, `x11-follow-xft-dpi`, one
  commit); the user files the issue and opens the PR in their own words
  (Zed's AI policy: no agent-written PRs or descriptions). Related, not a
  duplicate: zed-industries/zed#21851. See CRAKE-PATCH.md.
- **openvpn3 leaves a session's process running (2026-10-14/15, v27.1).**
  Cause found: openvpn3's session manager gives a new session's process
  5 s to answer Connect; when two front-ends told the same new session to
  connect at once (Crake and openvpn3-indicator, which acts on every
  session), the call ran out ("Async call failed … Connect … Timeout was
  reached" in the journal), openvpn3 later stopped and dropped the
  session, and the process (openvpn3-service-client, user `_openvpn`)
  kept running: invisible to `sessions-list`, reconnecting on its own for
  days, each reconnect rewriting the other tunnels' DNS ("~." and the
  default route). Of 25 sessions in two days, exactly the two with that
  timeout were left over; none since the indicator was removed. Built
  (2026-10-15): Crake doesn't send Connect to a session already under way
  (`ovpn3/connect.rs`), waits out the timeout instead of giving up, and
  ends a session it started whenever it can't follow it; the app notices a
  process it saw belong to one of the user's sessions running a minute
  after its session went (`ovpn3/leftover.rs`) and craked logs it with
  `sudo kill -9 <pid>` (D-Bus `LeftRunning`, a notification too), and the
  panel shows it until the process ends or "Got it"
  (design/proposals/leftover-openvpn3.html, A2: the command with Copy and
  Got it on its line; leftover-warning.html, 3: tinted amber, the bird's
  head with an amber triangle, also on the tray's head, where a red trouble
  badge wins; `panel/leftover.rs`, `tray::Badge`; `CRAKE_DEMO=leftover`).
  Crake doesn't end the process itself (the user: not Crake's to kill;
  craked could, with an AppArmor rule to signal outside its profile). Not now: a
  process left from before the app started isn't recognised (telling it
  from another user's session needs root: craked can't see the user's
  sessions, the app can't see others'); worth reporting to OpenVPN (a
  Connect that times out shouldn't orphan the process).
- **macOS: what CI can't check of craked registered by the app.** The
  user's approval (no runner can click it), so craked under launchd from
  Crake.app, and an upgrade's restart of a registered craked
  (`launchctl kickstart -k`, the tunnels handed over) are tried on a real
  Mac only: the colleague's, first with 0.7. Homebrew's cask upgrade
  (found by the user, 2026-10-26) never gets that far: the cask's
  `uninstall launchctl:` runs on every upgrade (Homebrew skips only
  `signal`; flight blocks aren't told it's an upgrade), so craked stops
  without the handover (tunnels logged off) and isn't loaded again;
  macOS still says "enabled", and `launchctl bootstrap` of the app's
  launchd file fails (5: Input/output error; `BundleProgram` is
  SMAppService's to load). The app now registers it again once it stays
  out of reach (`service::revive`, then unregister and register); it did
  on the user's 0.15.4 → 0.16.0 upgrade (2026-10-27: up again in 23 s). The
  tunnels kept across a Homebrew upgrade (decided by the user, 2026-10-27):
  the cask's `uninstall_preflight_steps` leaves the handover flag before
  `launchctl` stops craked, on every uninstall, since Homebrew doesn't tell
  a cask it's upgrading; a real `brew uninstall` then leaves the sessions
  to time out on the gateways instead of logging them off (routes, DNS
  and pf rules still go). Telling the two apart (the brew process's own
  command line) was offered and declined as too fragile. A cask change
  reaches only upgrades *from* the version that ships it: Homebrew runs
  the installed copy's uninstall, so 0.16.0 → the next is the first kept
  upgrade (0.15.5 was released as 0.16.0); still to be seen on a real Mac
  then.
- **New tunnel's protocol list, folded (asked for by the user,
  2026-10-26, on a Mac).** All nine protocols show open below "Detect
  automatically", as design/screens/new-tunnel.html has it, which the
  user found unfriendly. A design change: it goes through a proposal
  (two assessments and a confirmation pass, before/after), not into a
  bug-fix release.
- **All unsafe code behind one safe layer (asked for by the user,
  2026-10-14). Done 2026-10-19.** `crates/crake-os` holds every unsafe
  call Crake makes, each behind a safe function whose contract the crate
  keeps itself, with its `// SAFETY:` reasoning: Unix and Linux
  (getifaddrs, interface names and indexes, signals, socket options,
  netlink sockets, tun devices for tests, tokio's `AsyncFd::register` only
  for `OwnsFd` types, WAYLAND_DISPLAY unset only while /proc says the app
  has one thread), macOS (sysctl, link counters, CoreFoundation's arrays,
  dictionaries and run loop, utun devices for tests; with `app`,
  SMAppService and the displays), Windows (IP Helper, adapters, interface
  counters, the TCP tables and their statistics, the registry, Credential
  Manager, the service manager, console events and sessions; with `app`,
  monitors, window placement and frames by the handle's value). crake,
  craked, crake-hook, crake-proto and lint-literals `#![forbid(unsafe_code)]`;
  `.practices/bin/check-unsafe` (lint gate) fails on `unsafe` anywhere else,
  tests included (they no longer set the environment: fake scripts get
  their paths written in). Not yet: unit tests of crake-os's Windows and
  macOS parts on their CI runners beyond what the journeys exercise.
- **Small screens (audit 2026-10-19, the user's question; fixed then:
  Settings capped to its screen, the panel's middle scrolls with its
  header and footer fixed, the sign-in card stops at its screen's bottom
  and scrolls, New tunnel's dropdowns scroll; `panel::tests::
  many_tunnels_keep_the_panel_on_its_screen`).** Not yet: tunnel detail
  puts "Add a host" after its rows, far down with hundreds of hosts
  ("Add a host" above the list: a design question, through a proposal;
  the rows themselves are built only in view since 2026-10-27,
  `tunnel_detail::hosts::rows_in_view`: 500 rows took 20 ms a frame, 2000
  took 89, now under 2 ms either way); no window but the
  profile editor can be resized (`is_resizable: false`); the panel's
  scrolling middle showed
  no sign it scrolls but its cut-off last row (done 2026-10-21: every
  scrolling area has a scrollbar while the pointer is over it). Done
  2026-10-27: windows open in the primary monitor's work area
  (`place::window_area`: Windows' rcWork, the Mac's visible frame, X11's
  `_NET_WORKAREA` cut to the monitor and believed only when it leaves room
  for some bar, else the 120 px kept before), and Traffic and the profile
  editor at their own height (`place::window_height`).
- **Ubuntu 22.04's resolved dropping the hush's domains (CI's VM,
  2026-10-26, once).** Right after ACME was switched off, craked made
  crake-hush and gave it acme.internal; resolved then listed the link with
  no domains for 20 s and more, so ACME's names went public (the package
  test's "ACME's names are refused at once"). Not seen on 24.04 or newer,
  nor since. craked now checks the link every 2 s and sets the domains
  again (`refresh_hush`, a warning in its journal: "resolved dropped
  crake-hush's domains"); the package test notes each time it happened and,
  on a failure, prints resolved's journal. Cause unknown: likely resolved
  249 re-reading a fresh link's settings (networkd's state, or its own
  saved file) after craked's D-Bus calls. Next time the note shows, the
  two journals' timings say which.
  On 2026-12-01 (0.19.0's CI, the same VM) the other side of it showed:
  SetLinkDomains on the link just made was refused, "LinkBusy: Link
  crake-hush is managed.", as resolved counts a link networkd hasn't yet
  said isn't its own as networkd's. craked set it 2 s later; since then it
  tries again every 100 ms, for a second (`resolved/busy.rs`). Not yet
  known whether the dropped domains have the same cause.
- **Traffic's rows don't add up to their way's speed (2026-12-01).** A
  row's speed is its average over about 20 s, and a new connection's
  starts at its first second's; a way's box follows about 3 s. After a
  burst the two differ: 311 KB/s in the rows beside "Direct 21 KB/s" on
  the user's Mac. The rows' average is there to keep them from trading
  places (the critique of 2026-10-15), so ordering by the long average and
  showing the short one would bring back rows that show more than the one
  above. The user's to choose.
- **A kept sign-in that ran out, as a scenario (2026-10-28).** Built and
  tested with craked's fake openconnect (`lifecycle.rs`,
  `a_kept_sign_in_that_ran_out_asks_for_a_new_one`) and in the app
  (`windows.rs`, `a_sign_in_that_ran_out_opens_again_when_just_switched_on`),
  not against a real gateway: none of the test gateways forgets a session
  soon enough (ocserv keeps a cookie 300 s, `cookie-timeout`, and the other
  scenarios switch on again within that). An ocserv of its own with a
  `cookie-timeout` of a few seconds (extras.sh, like the groups' one, and
  on CI's gateway VM) would let a scenario wait it out.
- **Display scale changes on Windows and macOS: not tried.** GPUI follows
  them natively there (WM_DPICHANGED, backing scale), and Crake's monitor
  lists are logical; no one has docked a running Crake to a monitor with
  another scale on either.
- **`windows_tests.rs` has no runner (found 2026-12-06).** Its tests
  run only with `CRAKE_E2E=1`, which only `scripts/windows-vm-test.sh`
  sets, and that script drives libvirt on the Ubuntu notebook the user
  no longer works on. CI runs `windows_journey` through Cloudflare
  instead, so `windows_tests` (OpenVPN on its own adapter, the second
  round whose profile turns offload off, IPv6, the link tunnel) skip
  themselves there and print "skipped". Found when the fix for openvpn
  turning offload off itself (0.21.3) was said to be proven by CI and
  wasn't. Ways: a CI job with the gateways a Windows runner can reach,
  or the script made to drive the Mac's UTM VM (its AppleScript runs
  commands in the guest). Until then the proof on Windows is a walk.
- **Windows: a tunnel's DNS set without PowerShell (2026-12-07).** Each
  connection waits for PowerShell's DNS module (3.2 s in the user's
  Windows 11 VM) to give the tunnel's adapter craked's DNS server and the
  short names' suffix (`short_suffix` in craked's windows/resolved.rs),
  so the sign-in window lingers that long after the browser sign-in. Run
  behind the connection instead (e1e069a), CI's Windows got a public
  answer for a name ACME answers privately, 5 s after connecting
  (scenario a_public_name_with_a_private_address_goes_through), and it
  was put back the same day. The faster way, not built: the adapter's DNS
  server through IP Helper (SetInterfaceDnsSettings, Windows 10 2004 and
  later) and its suffix in the same call, then `ipconfig /flushdns`,
  all before the tunnel is said to be up; tried in the VM and in CI's
  Windows scenarios first.
- **A profile from an address, taken again before each connection
  (2026-12-07, design/proposals/ovpn-from-address.html).** Proposed:
  once, as a file (the copy changes only when imported again). Not
  proposed: getting it again at each connection. craked connects by
  itself (at login, after a network change, with the app closed), so
  craked would fetch it, as root, and keep an address that may carry a
  token. Come back to it if IT asks for profiles that follow theirs.
- **The uninstaller can't forget another account's sign-ins.** "Remove
  them too" runs `crake --forget-sign-ins` as the account uninstalling;
  an administrator's account over a standard user's reaches its own
  Credential Manager, not that user's. Left as it is (2026-12-06): the
  common case is one person, their own administrator.
- **winget for Windows.** The in-app "Crake X is out" notice is built
  (`versions.rs`); Windows users would rather be updated by winget, like
  Homebrew's cask on a Mac. Then `versions::updated_elsewhere` should
  know a winget install.
- **Undo in macOS notifications.** "Use Nordbank" / Undo exist only in
  the panel on a Mac. Until 2026-12-04 this said notify-rust has no actions
  there; since 4.18 it has (found reviewing the update notification's
  proposal): one action shows as a button beside macOS's Close, several as
  an "Options" menu, and a click is reported (`wait_for_action`, which
  needs the main run loop). Not tried on a Mac yet; the update
  notification's proposal asks whether its Mac notification uses one.
- **OpenVPN 3 sessions whose device openvpn3 doesn't name, under the
  package (2026-10-15).** craked finds such a device from the session's
  process (`/proc/<pid>/fdinfo`), which the packaged service can't read
  (openvpn3 runs as `_openvpn`; no CAP_SYS_PTRACE, and AppArmor would need
  a rule). Seen only with an Azure gateway's profile, which the user's
  company is dropping. Options if it matters: the capability and an
  AppArmor rule (a wide permission for one case), or matching the
  session's address to a tun device's.
- **Rust 1.100 and its stricter coverage (2026-11-16).** Rust is pinned
  at 1.99.1 in rust-toolchain.toml since 2026-11-16 (until then each
  build took the newest stable; this item said "each package build's own
  toolchain checked first": the .deb, Windows and macOS builds take the
  pin through rustup, the .deb's container by RUSTUP_TOOLCHAIN since its
  cargo runs outside /src; Arch's and Nix's builds use their
  distribution's Rust and ignore it). Pinned because 1.100 counts about
  1000 fewer lines as run than 1.99.1 (25016 to 23979 of about 43700;
  in lint-literals, match arms no test reaches, which 1.99.1 had counted
  as run), and every crate fell under its floor, here and in CI (crake-os
  68% against Linux's 70; crake-proto 93 against macOS's 98). The move
  to 1.100 is toolchain.yml's weekly pull request; it goes in once tests
  bring every crate back to its floor on 1.100's measure. Floors aren't
  lowered for it.
- **The private names in CI (2026-11-11).** CI's lint gate checks the
  names in dev/private-terms only when the repository has them as the
  PRIVATE_TERMS secret; until the user decides to store them there, the
  step warns that they weren't checked (the hooks check every commit
  locally).
- **IPv6 hosts on a network without IPv6 (Linux; found 2026-10-20 by
  the scenario suite).** Crake routes by mark, after the system's own
  route lookup; on a network with no IPv6 route at all (much office
  Wi-Fi), an app's connection to an IPv6 address fails at once
  ("Network is unreachable"), so an IPv6-only internal host (a name with
  only an AAAA record) can't be reached through a tunnel there, and
  there's no packet to probe from. macOS' scoped default route has the
  same effect, and macOS' resolver asks no AAAA at all there (CI's Mac:
  an IPv6-only name came back empty); Windows' tunnel default route
  (metric 9000) is taken by all IPv6 there instead. Fixing it on Linux means a main-table route of
  Crake's (e.g. IPv6 default via the tunnel, unmarked packets refused),
  which goes against "no routes but the DNS's". **Decided with the user
  (2026-10-20): left as it is** (IPv6-only internal hosts are rare;
  dual-stack names work). If a real gateway shows one: a lowest-priority
  IPv6 default route into the tunnel only while the network has no IPv6
  of its own, with anything unmarked refused at once. The e2e network has
  IPv6 (as most do); the probe scenario says `not_here` where the
  runner's network has none.
- **Windows on ARM64 (planned with the user, 2026-10-20).** The user's
  coming Apple Silicon Mac runs Windows 11 for ARM in a VM, which runs
  x64 programs emulated but never x64 drivers, and Crake for Windows is
  x64 throughout (its programs, openconnect, Wintun, ovpn-dco,
  tap-windows6). An ARM64 build: `aarch64-pc-windows-*` for crake,
  craked and the hook, openconnect built for ARM64
  (scripts/build-openconnect-windows.sh), Wintun's and OpenVPN's ARM64
  drivers (both ship them), an installer per architecture (or one
  choosing at install), and CI building and testing it (GitHub has
  Windows ARM64 runners). Detail in docs/engineering/platforms.md when
  started.
  **Built 2026-10-20** (docs/engineering/platforms.md, "Windows on
  ARM64"): the programs, openconnect (MSYS2 CLANGARM64), OpenVPN's and
  Wintun's ARM64 files, `crake-setup-<version>-arm64.exe`, installed and
  removed on CI's `windows-11-arm` and in each release; the gateway
  tests on ARM64 by hand through the Doctor (system `windows-arm64`,
  first passed 2026-10-21). Not yet: a real Windows on ARM (the user's
  Mac). **Used with real gateways in the user's Windows 11 ARM VM (UTM
  on their Mac), 0.22.x, 2026-12-07 and 08:** Initech (OpenVPN, browser
  sign-in, tap-windows6) and, on 0.22.3, ACME added from New tunnel
  with a certificate file, AnyConnect through openconnect, connected.
  Still a VM, so not yet a real Windows on ARM machine.
- **Browser sign-in on Windows.** The openconnect Crake builds for
  Windows has no `--external-browser`; New tunnel and sign-in say so
  (2026-10-20). Building it in (and an opener there: `BROWSER` is
  xdg-open on every system but macOS) is for when someone needs it.
- **Untried on real systems:** see "Tried by real people" below, a
  checklist of its own.
- **Performance: never measured.** Believed negligible (NFQUEUE holds
  only DNS answers and racing SYNs); measure before claiming numbers.
- **A colleague's requests (they run OpenVPN 3 profiles daily,
  2026-10-14).** For every user, not only experts, except where said:
  1. *See the traffic, animated* ("packets ticking by"), their first and
     main wish: a live graph of what goes direct and what through each
     tunnel, with tables of hosts and connections only as the detail.
     **Built 2026-10-14** (Traffic, milestone 6; the user and the
     colleague liked design/proposals/traffic-window.html).
     The colleague found the first dots too fast and distracting; the
     proposal now moves them as fast as each path's traffic (a trickle
     crawls, a big download about twice as fast) and sends one per
     ~250 KB, between one every four seconds and two a second.
  2. *See the split as a whole*: every rule in one place (learned,
     pinned, never, direct by Undo, everything else), the "tree" they'd
     otherwise keep in a config file (that proposal's "Where things go"
     table: built with it).
  3. *"How is it secured, can it break my traffic?"*: **built
     2026-10-15** as "Is it safe?" in Settings → About
     (design/proposals/how-secure.html, A, chosen by the user; four
     questions and answers between the links and the coffee); the same
     words can go on the website with the explainers below.
  4. **The power user feature:** *edit an OpenVPN 3 profile in Crake*:
     **built 2026-10-15** (design/proposals/edit-ovpn-profile.html,
     option A, chosen by the user; `profile_editor/`, `ovpn3/profile.rs`).
     Tunnel detail's Profile fact has "Edit…" on its label row ("Locked"
     when openvpn3's `locked_down` hides the text; a long name is cut and
     shown whole on hover, as the Gateway's). The editor window shows the
     text as openvpn3's Fetch gives it, line numbers, each inline block
     folded into a muted line ("<ca> certificate, 31 lines, kept as they
     are </ca>", put back byte for byte; deleting the line drops the
     block, changing it is refused before openvpn3 sees anything),
     changed lines tinted. "Save and reconnect" imports the new text under
     the same name (persistent as the old one), sets the old one's tags
     and overrides on it, then removes the old one; openvpn3's refusal is
     said under the text and nothing changes. A tunnel that's on is
     switched off and on again (`Request::Reconnect`). GPUI's editor: the
     folded lines are text, not chips; the tint covers a line's text, not
     the whole line. Tests: fold/unfold units, window tests with a
     stand-in for openvpn3, a journey step (its container has no openvpn3:
     the window says it couldn't read the profile), and
     `ovpn3::profile::tests` against a real openvpn3 with a throwaway
     profile of its own (CRAKE_OPENVPN3_TEST=1; not in CI).
- **The Traffic window's open ends (built 2026-10-14; left for later):**
  - *UDP on Windows, and unconnected UDP on macOS:* Windows' UDP table
    has local endpoints only, so UDP conversations (QUIC, HTTP/3) aren't
    listed there; on macOS only sockets connected to one address are.
    Their bytes still count in each way's rate. Windows would need a
    packet-level view (ETW's network events or the WFP driver noted under
    Other platforms).
  - *Windows and macOS' connection lists: built 2026-10-15, tested by CI
    only* (a loopback connection's bytes, on the runners); not yet seen
    on a real PC or Mac (the checklist under "Tried by real people").
  - *Connections shorter than a look* (found 2026-12-06 by the user, on a
    Mac, `nc` to a test server that says one line and closes): craked
    lists the open connections only when the window asks, once a second
    (`manager/live.rs`; macOS reads `pcblist_n`, which the probing also
    polls only every 250 ms), so a connection of a few milliseconds is
    never seen. Its bytes count in its way's rate, so a dot reaches the
    tunnel's box, but no path goes on to the destination and "Right now"
    never lists it. Most real traffic stays open longer. Showing them
    would mean keeping the connections that closed between two looks
    (Linux: conntrack's destroy events, with `nf_conntrack_acct`'s bytes;
    macOS and Windows: no such events). Not decided.
  - *A connection missing from one look* (2026-12-06, read in
    `Live::rates_since`, not seen happen): one that isn't in the
    previous look counts all its bytes so far as that second's. Right
    for a new connection; a long one the list missed once would show a
    burst it never had. Not fixed without a case of it.
  - *Which app opened a connection* (the proposal's "App" column): a
    connection to its process (Linux: the socket's inode in /proc/*/fd,
    root only); not built.
  - *Pointing at a path or destination* to name it and its rate, and
    clicking one to find it in the table (the proposal's notes): not built.
  - *AppArmor:* the profile now allows `nf_conntrack_acct`; not yet run in
    `scripts/vm-test.sh` (AppArmor enforced, KVM; not in CI).
- **The explainers** (docs/explainers.md): written down, not yet drawn or
  published anywhere.
- **The website's version number** (dorhawk-website): visitors get the
  live one from versions.json; the page's fallback is bumped by hand at
  each release. Automating it (the packages workflow updating the page, or
  Cloudflare filling it in) was offered, not decided.
- **The sign-in window drawn taller than it was (2026-10-21, the user's
  notebook, right after a restart and login).** An OpenVPN tunnel's browser sign-in
  window showed its card cut at the bottom: no bottom border, Cancel and
  "Open the page again" cut in half. Not a window the window manager
  didn't grow: then GPUI knows the window is short, and the card shrinks
  and scrolls inside it
  (`signin_view::tests::a_window_left_short_keeps_its_card_inside`). So
  GPUI drew for a taller window than the one on screen, an X11/XWayland
  mismatch, likely while the session's scale was still settling (Crake
  started at login). Not reproduced; on the next connect the window was
  fine. If it comes back: `xwininfo -id <the window>` (its real size)
  beside CRAKE_DEBUG=1's output, and whether moving the window redraws it
  whole.
- **No-tray's command line has no scrollbar (2026-10-21).** Every other
  scrolling area shows one while the pointer is over it
  (`controls::over`); the one-line install command in the no-tray
  notice scrolls sideways under 6 px of padding, where a bar would sit
  over the text. Its Copy is the way to the whole line.
- **A bigger Nix cache, if Cachix's free 5 GB runs out (2026-10-28).**
  Since 2026-10-27 the nixos job pushes only the dependency builds
  (testing.md), which may fit; watch the cache's size on Cachix first. If
  it doesn't, the user's choice is **Cloudflare R2** as a plain Nix binary
  cache: a public bucket, `nix copy --to 's3://…?endpoint=…&region=auto'`
  signed with Crake's own key (a repo secret), CI substituting over
  `https://` with the public key, so forks still pull. $0.015/GB-month
  past 10 GB free (100 GB ≈ $1.35/month), downloads free, which matters
  since every nixos run pulls a few GB. Nothing evicts on its own: a
  lifecycle rule (e.g. 30 days) does, and the dependency layers are
  pushed again after it. Also weighed: Hetzner Object Storage (the same
  setup, ~€6.49/month for 1 TB), a Hetzner VPS with Attic (least recently
  used eviction like Cachix's, but a server to keep), Cachix Starter
  (50 GiB, the dearest). Moving means the nixos job's substituter, key
  and push step, testing.md and CLAUDE.md's "Nix goes to Cachix".
- **"Refused directly" on a Mac is often an app giving up (2026-10-28).**
  macOS has no conntrack events: craked reads the kernel's connection
  list four times a second, and a connection that leaves it before it's
  answered is taken as refused (`probe.rs`, `Kind::Destroy`). Apps on a
  Mac race several attempts and drop the slower ones, so the user's log
  had "Left github.com alone. Refused directly. It answered directly when
  Crake tried again" for a dozen public sites in an hour. The direct
  second try catches them all (nothing was routed), but the reason is
  wrong. The list alone can't tell a reset from an app closing its
  socket; telling them apart needs something that sees the packets (pf
  logging, or a network extension). Windows polls the same way.
- **Waking up: probes before the network is back (2026-11-04).** The
  user's Mac woke at 05:58 and Crake logged four "Left … alone. Refused
  directly, and no answer through Initech." within a second (api.anthropic.com,
  web.whatsapp.com, ACME's gateway): the network wasn't back yet, and the
  tunnel had been gone for hours (milestones.md, 7i, "A night on the
  user's Mac"). Nothing was routed, but the lines read as verdicts on the
  hosts. Not looked into: whether "a network in trouble" (manager/mod.rs)
  should have held them, or craked should wait out a wake (macOS'
  power notifications, the network's reachability) before probing.
- **The stand-in DNS answering for a tunnel whose device is gone
  (2026-11-04).** In the same night, "answering from memory: Can't assign
  requested address (os error 49)" (outage.rs) at 05:27: it answered for
  a tunnel that was still "Connected" with its utun gone. A tunnel that
  loses its gateway is now "trying again" instead; whether the stand-in
  still binds to an address that's gone, there or after a restart's new
  utun, wasn't checked.
- **A token turned down mid-session, through Cloudflare (2026-11-04).**
  Tested on Linux's e2e (sso.py's `/expire` restarts the gateway, so its
  tokens are turned down); CI's Mac restarts openvpn but doesn't expire
  tokens, because the Mac and Windows jobs share the Cloudflare gateways
  and a gateway restart would cut the other job's tunnels. A gateway of
  the Mac job's own (or an `/expire` that only forgets one user's tokens,
  e.g. `auth-gen-token … external-auth` with sso.py deciding) would let
  it run there.
- **Short names on Windows, on a network with no DNS suffix
  (2026-11-04).** Windows completes "git" with the network adapter's
  own suffix at once, and craked takes git.<that suffix> for the short
  name (`dns::SYSTEM_SUFFIXES`). With no suffix there, only the tunnel
  adapter's `crake.internal` brings it to craked, and Windows started
  using that 11 s to over a minute after the tunnel was up (CI; a probe
  of craked's own measured it, then went). Until then a short name
  doesn't resolve. Not understood yet: what Windows waits for (the
  adapter's network being identified is a guess). Also untried: a
  domain-joined machine's primary suffix, which GetAdaptersAddresses
  doesn't list (usually the adapter's suffix too).
- **The reference pass's open ends (2026-10-29).** The pass
  (design/proposals/reference-pass.html, the studies in design/research/)
  was taken whole and built, sign-in's checks of a gateway that didn't
  answer included, and a routed host's notification is Normal urgency
  (GNOME showed a Low one only under the clock; the user's call). Left:
  - *The panel on a single click with GNOME's AppIndicator extension.*
    The user wants a single click to open the panel and a double-click
    the menu. The extension (v53 to master, `indicatorStatusIcon.js`)
    does the opposite and Crake can't swap it: a primary click waits the
    double-click time and opens the extension's own menu if the item has
    one; a double-click calls `Activate(x, y)` (Crake's panel). Crake
    chooses only whether it has a menu and whether it takes `Activate`:
    no menu makes a single click do nothing. Swapping them needs
    Crake's own GNOME Shell extension (already "not now", CLAUDE.md), or
    a change in the AppIndicator extension upstream (an option for
    activate-on-click).
  - *Platform notes that need a real system*
    (design/research/crake-vs-references.md, "Platform notes"):
    1. Dash to Panel's bar on the left or right edge: `place.rs` knows
       top and bottom only; untried.
    2. Windows' toasts: the default action shows as an "Open Crake"
       button; needs Undo alone, and the Reminder scenario for a
       stopped tunnel; check on a real Windows. (Credited to "Windows
       PowerShell" until 2026-12-05, when Crake registered its own
       AppUserModelID, `sys/windows/app_id.rs`.)
    3. Windows starts a new tray icon under the ^ overflow; a first-run
       note for Windows is new work, not drawn.
    4. Windows 11 rounds flyouts at 8 px, not DESIGN.md's 10, if DWM
       draws the panel's corner.
    5. Quick Settings can't host Crake's switch without a Shell extension
       (already "not now").
    6. A Mac's bird hidden behind the notch can't open the panel; how to
       say so is a Mac decision.
  - *The reconnect's log lines* ("Its 5 hosts can't be reached until it's
    back", "Gone for 42 s") are proven by a Linux test with a fake
    openconnect (`craked/tests/lifecycle_reconnect.rs`); no real gateway
    has dropped one yet.
- **Amber notices' button edges (2026-11-04).** A notice's bordered
  buttons are drawn in warningLine on warningSoft: 1.8:1 in dark and
  1.3:1 in light, under WCAG's 3:1 for a control's edge (their words
  carry them, so 1.4.11 passes on the label). Measured in the review of
  design/proposals/waiting-for-you.html. Every amber notice shares the
  tokens (leftover, staying, a short name's question), so a darker edge
  token (about #A8823A light, #94783A dark) is its own change, through a
  proposal.
- **Quiet buttons' and choice rows' edges (2026-12-06).** The same gap
  outside the amber notices: a quiet box's `line` border measures 1.30:1
  light and 1.35:1 dark against the panel, and a choice row's `surface`
  fill 1.13:1 and 1.18:1, under WCAG's 3:1 for a control's edge (their
  words carry them, as the amber ones'). Measured in the review of
  design/proposals/client-asks.html, which draws them as the window
  does. A darker edge for every quiet control is its own change, through
  a proposal, with the amber one.
- **For SignPath (2026-11-04; their second answer seen 2026-12-02):
  openconnect on tap-windows6, then the application.** Built 2026-12-02
  (platforms.md, "openconnect on tap-windows6") and released in 0.20.1
  (2026-12-03, no Wintun in either installer, checked in the published
  files). The website's Crake page states the code signing policy
  SignPath asks for (#signing, 2026-12-03), and the dependency
  inventory is written (windows-inventory.md). The user sent the
  application on 2026-12-03 (signpath.org/apply); SignPath declined it
  the same day on public visibility ("a certain level of public trust
  and visibility": stars, forks, contributors, articles, discussions;
  "not a judgment on the quality"), welcoming a new application once
  Crake is better known, or their paid subscription. The user
  declined paying ("hundreds of euros every year ... is unreasonable",
  no sponsoring) and looks at other ways. The website and README say
  plainly that the installers are unsigned (the owner's pick,
  2026-12-03). Tap-windows6 and the inventory stay: right either way.
  **Then decided (the user, 2026-12-03): Certum's Open Source code
  signing certificate in its cloud (SimplySign), signed in CI.**
  Researched that day (sources in the commit): for an individual in the
  EU it's the only option under about EUR 100 a year (EUR 49; issued to
  individuals only, ID and a utility bill, valid a year, "Open Source
  Developer" in the subject, revoked if it signs commercial software).
  Azure Artifact Signing takes individuals from the US and Canada only
  and EU organisations with a legal entity; OV certificates elsewhere
  cost USD 150-300 and most keep the key on a USB token; the Microsoft
  Store refuses non-Microsoft drivers and NT services (policy 10.2.4).
  Certum's limit, read on its shop page: 5,000 signatures a month in the
  cloud; a release signs 12 files (Crake's three programs, openconnect,
  the uninstaller and the installer, both architectures) or about 43
  with openconnect's DLLs, so only releases are signed (not every CI
  run). Signing from CI has no official way: the unofficial `ssign`
  (MIT, one maintainer, since 2026-07; read at ssign 0.1.11 with
  ssign-core 0.1.8 on 2026-12-03) speaks SimplySign's protocol with the
  account and its one-time-code seed, which is as powerful as the key.
  What the reading found: it talks only to Certum
  (cloudsign.webnotarius.pl, and time.certum.pl for the timestamp, its
  tests refusing look-alike hosts); only a file's SHA-256 leaves the
  runner, never the file; the PE hash is Authenticode's (the whole file
  with NSIS's appended data, less the checksum and the security
  directory, padded to 8 bytes, a test against osslsigncode); it
  refuses a file already signed, so OpenVPN's stay as they are; the
  seed comes from the environment and is zeroed after use; the help
  never prints a secret's value; its session token (good for about 30
  minutes) is cached owner-only. It prints the account's email. Not
  read line by line: auth.rs and otp.rs. Use: an exact version
  (`cargo install --locked ssign@0.1.11`), the seed and email in a
  GitHub Environment that waits for the user's approval, only on
  release jobs. The seed is the secret in SimplySign's setup QR code
  (an otpauth:// URI); Certum issues a new one if it leaks. The product
  is "Open Source Code Signing in the Cloud" (EUR 49, USD 58), not the
  cheaper "code" for owners of Certum's card and reader. Left: the
  user buys it and passes Certum's checks; the release workflow signs
  before NSIS packs and the installer after. SignPath: reapply once
  Crake is better known. Its form refuses
  every dorhawk.software address with a path ("Must be a valid URL
  format."), so it points at GitHub: the repository as the homepage,
  the README's #code-signing-policy as the download page and its
  #privacy. SignPath's terms ask
  for MFA on GitHub and on SignPath for everyone on the team: the
  dorhawk-software organisation requires it since 2026-12-03 (the user
  turned it on; the API confirms it), and the user's SignPath account
  gets it once there is one. Not recorded yet: which versions of Fedora's
  and MSYS2's packages a build takes for openconnect's libraries
  (most DLLs carry none); the build could write them into
  `SOURCE.txt` if SignPath asks. SignPath
  Foundation won't sign an installer with Wintun's prebuilt DLL in it
  (platforms.md, Signing). The plan the user gave them: craked makes each
  openconnect tunnel's adapter with tapctl, as for OpenVPN, and the
  installer drops wintun.dll (first a Windows CI test that openconnect
  9.12 takes a TAP adapter when wintun.dll is absent). Their second
  answer: the modified openconnect (scripts/windows/openconnect-unbuffered.c)
  may stay in the installer unsigned, documented and open source, so
  offering the fix upstream is still worth doing but no longer holds up
  the application. Once a release without Wintun is out: apply through
  signpath.org/apply, with a dependency inventory ready (every bundled
  binary, its licence, source, version and who signed it), since they
  review the release, the inventory, the build workflow and the network
  functions.

- **What the identity pass's inventory found in the app (2026-11-27)**,
  not fixed yet (the two notifications that ignored "Say nothing" are,
  2026-12-12); each with its place in the code under "Found on
  the way" in `design/identity-inventory.md`: no pressed look on any
  control; New tunnel can't be worked from the keyboard beyond its text
  fields; two checkboxes that differ (New
  tunnel's and sign-in's); the help text for "Try tunnels in this order"
  has nowhere to show; Settings, the log, tunnel detail and Traffic say
  nothing when the service is out of reach (an open tunnel detail goes
  blank; a removed tunnel's closes since 2026-12-01); no word when the app fails to start, a window fails to open
  or a Restart doesn't start; reduced motion is read from GNOME only
  (never on Windows or macOS); the Restart notice can't be put away.
  They are fixed with the identity's build, or sooner if one bites.
- **The log's line, what isn't built of it (2026-11-30).** The rows are
  on the line (the tick's branch, the bar, the return, the dot), and
  since 2026-12-01 a tunnel lost is a dotted stretch and an opened row
  shows its race (entries written before then have neither). Still as
  before: the day's summary without "ACME gone for 42 s", "Show in ACME" as underlined
  words where the canvas has a small box.
- **The practices' baselines (2026-11-30).** 1.23.1 was adopted with what
  it found that day as the baseline: 504 simple-code findings in 175 files
  (`.practices/simple-baseline`) and 968 rows of known guards
  (`.practices/contracts-baseline`). 1.24.4 (2026-12-01) added 3926 types
  that don't say what they hold in 284 files (`.practices/types-baseline`;
  no boundary file is named yet, so it also holds the raw values of the
  files that read craked's log, D-Bus and the engines' output). All only
  shrink. Nothing was removed
  from the code because of them; each guard needs a look of its own.
- **What practices 1.33.0 found, held (2026-12-06).** The kit went from
  1.24.5 to 1.33.0. Fixed at once: two pieces of dead code
  (`Ipv4::header_len`, deleted; crake-os's `read_within`, used only by
  craked's macOS test, marked: its unsafe code stays in crake-os). Held in
  `.practices/ui-baseline` (only falls; `check-ui --held` lists each),
  63 findings on the 8 agreed screens in `design/screens/`, each with
  its verdict:
  - scale, 53: paddings, margins and gaps that aren't a step of
    DESIGN.md's spacing (1 px hairline insets 13 times, 40, 22, 18, 28,
    11, 9, 7, 13 and others). Verdict: the steps were drafted from the
    code on 2026-12-06 and aren't agreed yet; once the owner settles the
    scale, the screens follow it (a touch-up each, before and after) or
    the steps grow.
  - shape, 8: four are the panel's tunnel switches, which the check
    reads as buttons though they're `role="switch"` (wrong for Crake: a
    switch is the platform's pill, rounded.switch); four are the
    windows' round × (log, New tunnel, Settings, tunnel detail), drawn
    round on purpose. Verdict: right as drawn; marked once the kit reads
    switches, or the owner says the × is a button like the others.
  - concentric, 1: the panel (10 px) over its footer row (0 px, 1 px in).
    Verdict: small, the footer's bottom corners to take 9 px; a touch-up.
  - near, 1: sign-in's "Passcode" label 2 px right of the text above it.
    Verdict: a real 2 px misalignment; a touch-up.
  What the new checks don't see in Crake (they read Swift, Kotlin, CSS
  and HTML, not GPUI's Rust), so these are checked by review only, and
  each is a gap for the kit's ROADMAP: check-design's drift (theme.rs's
  colours against DESIGN.md's tokens; it also reads no CSS inside the
  boards' HTML, so it compared nothing), check-scale, check-views
  (contrast, shape, action, palette), check-motion (Crake's fades and the
  panel's motion; since 1.36.0 it reads them in part, below), and
  check-ui's action and palette rules, which skip
  the screens because a desktop window isn't a marked screen
  (`data-frame`, or a phone frame). Found on the way: check-ui's scale
  reader drops a quoted step name (`"8": 8px`) without a word, which
  check-design accepts; and check-unused's fix for a function only tests
  use ("move it to the tests") would move unsafe code out of crake-os.
- **What practices 1.36.0 doesn't see of what pops (2026-12-12).** Its
  `pop` rule found 57 places in the app and 12 on the screens, all dealt
  with that day (no baseline kept). It reads a style or a child switched
  by `.when` or `if`, not a part that is simply no longer drawn, so these
  still change in one frame: a row that goes after Forget, Undo's new
  words in the panel, New tunnel's next step after Continue, sign-in's
  card from one stage to the next, "Copy for helpdesk" turning to Copied
  (panel, log). A row that goes needs its height folded as well as its
  fade; nothing in `motion.rs` folds yet. Also open:
  - The kit's other answers for this, not built: a watcher in debug builds
    that reports what popped (its rust/gpui.md), and cold reads
    (`check-cold-read`: a fresh model says what a screen is about), off
    until `COLD_READ_SHOTS` names captures of the app; there is no script
    that makes them yet.
  - For the kit: check-ui's `pop` calls what left "vanished" even when a
    View Transition fades it, which its own docs recommend; and
    check-motion took an `if` inside a scrollbar's `with_animation` for a
    switched style.
- **What the captures of sign-in's boxes showed (2026-11-30).** The six
  boxes match the board in both themes. Beside them: a card that asked for
  no username still says "Nordbank didn't accept that username or
  password.", and a dark box in a tinted block is hard to tell from the
  block.
- **The whole-bird symbolic icons' grass (2026-12-01).**
  `crake-*-symbolic.svg` (CRAKE_TRAY=bird, `tray/family.rs`) still have the
  older grass, whose inner blades lie on the bird's base, as the first run's
  did until then. And the profile editor shows a scrollbar with nothing to
  scroll (seen in demo mode, macOS).
- **A colleague's Mac where Crake doesn't work (reported by the user,
  2026-11-27).** Crake doesn't work on a colleague's Mac (the one many
  of October's macOS fixes came from), still unfixed; where it fails
  (the service, connecting, or the hosts once connected) isn't known
  yet. Next: the colleague's report (Settings → Diagnostics, or
  `crake report`), then a test that fails the same way before the fix.
  Until then, nothing public says macOS works beyond the user's own Mac.
- **A tunnel made with "System keyring" (removed 2026-12-01).** Its
  configuration says the certificate is kept though none is, so Edit shows
  "Kept in your keyring" until a file is chosen; switching it on says "No
  certificate for ACME" and offers it.
- **The update notification and "Download and install" (asked for and
  decided 2026-12-03; releases.md, "A notification, and Crake installs
  it").** Its design was chosen on 2026-12-04 (A, C, G, E:
  design/proposals/update-notification.html); built 2026-12-05 but for
  the tries on real systems (releases.md lists them): the Mac's marked
  package and the installer's wait haven't met a real Mac.
- **A VPN client in a container (a colleague's idea; the user, 2026-12-01:
  on the roadmap).** Crake on the machine, the vendor's own client in a
  container per company (`container-acme`, `container-nordbank`), and Crake
  sends the hosts that need it to that container, as through any tunnel.
  Worth it where no engine of Crake's can connect and the vendor's client
  must run (FortiClient under EMS: 7f, next to adopting its interface on
  the machine itself); the seven protocols openconnect speaks, OpenVPN and
  IPsec gain nothing from it. The same tunnel kind would reach a VM, what
  that colleague uses today, so the first thing to build is "a tunnel that
  is another machine": its address, its DNS, the domains it knows. Being
  built from 2026-12-04 (the user: "maybe we could start hacking away at
  the containerized connection now?"), slice by slice as planned in
  docs/engineering/another-machine.md; slices 1 (the wire protocol), 2 (the helper, `crake-link`), 3 (the engine in craked) and 4 (the tunnel kind on Linux, proven in a netns test) done; 5 (the app's side, Linux) built, its Docker test added to CI; 6 (macOS and Windows) built, tested in CI without Docker (macOS as root, Windows against the installed service); tried on a real Mac with Docker (Colima) by the user on 2026-12-06 against a test gateway (tried-by-people.md), not yet on Windows with Docker or against a real company's gateway. 7: the machine over ssh built (`ssh:<host>`, the helper copied once per version, `--source auto`), tested with real ssh against a stand-in machine in CI; not yet a real VM. New tunnel for a container built (A, C, E, G); the VPN's state inside followed (waiting for the sign-in, down, back, a change while up; `--source auto` looked at every second since 2026-12-05: another-machine.md); the panel's states and M built, Stopped with Start it and Starting…, tunnel detail's and Settings' facts and Traffic's frame (O) too (the container's stop in the Log window since 2026-12-05; not yet: a VM's or ssh machine's stop; tunnel events stay in the Log, decided 2026-12-04). The VM's row in New tunnel: built (Q, the user, 2026-12-04: "Q lgtm"; design/proposals/another-machine-vm.html); not yet: a host the ssh settings name only with a pattern (typed in instead), a VM running macOS or Windows (Crake's helper needs Linux; New tunnel says so), which hosts are on this computer's networks on Windows (every host is folded there: no interface list in crake-os's Windows part yet), a real VM. The sign-in relay for a client Crake doesn't know: built (I, and K's "raw" board; another-machine.md; since 2026-12-05 a sign-in ended from elsewhere, switched off or opened anew, closes its window, which until then waited on); not yet: whether the client echoes, read from the container's own terminal (`stty` there, which needs a shell in the container; until then a question's words decide the dots), Windows (no pseudo-terminal there yet: ConPTY; New tunnel shows E there), K's known clients (Cisco first), a client other than openconnect (the stock openconnect in a container is tried in CI since 2026-12-05), one that ignores Ctrl-C when switched off (it goes on in its container). The browser relay ("tab") is built, and its page's host as the user chose (E with D, 2026-12-05, design/proposals/sign-in-page-host.html): a page on a new host is asked about, remembered once opened, listed in Edit with Forget; not yet: E's opening at once on the tunnel's own gateway, which needs K's known clients.
  To find out first:
  - Whether the client runs there at all: FortiClient for Linux wants
    systemd, its registration with EMS and a browser for SAML, and EMS
    reads the kernel and the antivirus process it finds (on a Mac or
    Windows, Docker's own VM's).
  - How the packets get there. Until 2026-12-01 thought to need a WireGuard
    link, as Docker on macOS and Windows doesn't route to a container.
    Proven that day (Docker in Colima on a Mac, throwaway containers, a
    stand-in for the VPN): a container of Crake's own started with
    `--network container:<the client's>`, every capability dropped and not
    root, sees the client's link, routes, DNS server and domains, and
    answers over Docker's own stream (`docker run -i`) with no port opened,
    also when the client takes every route: 0.27 ms there and back
    (median of 280), 104 MB/s or more. A TCP connection bound to a stand-in
    link (`SO_BINDTODEVICE`) went nowhere else. **Trap:** after the
    client's container restarts, the helper stays in the old network, and
    a container made anew is another one (Docker keeps its ID, not its
    name). Not tried: both together, UDP, IPv6, Linux, Docker Desktop on
    Windows, a VM, a real client. Crake must keep to the VPN's link, or a
    host the client leaves direct comes back to Crake.
  - Which containers can hold a VPN: `NET_ADMIN` with `/dev/net/tun` finds
    most; `mknod`, kernel WireGuard and PPP need no tun, so "usually".
    One on `--network host` mustn't be offered.
  - The design: design/proposals/another-machine.html. Decided (the user,
    2026-12-01): A, last in New tunnel's opened list, under "Connected by
    another program"; C, Crake puts its container there when the tunnel is
    added, and again after a restart; E, the amber notice with Continue
    open, no tick; G, switching on starts a stopped container (never a
    virtual machine). Not built; the page lists what is answered only then.
  - **Nothing for the person to do in the container** (the user, 2026-12-01:
    "i would not want to do the user anything in the container, crake should
    communicate with it through cli on its own"; agreed the same day):
    Crake runs the client's own command in its container (`docker exec` with
    a terminal) and shows what it asks in Crake's sign-in window. It relays
    the person's answers; it answers no check, and keeps no one-time code.
    A virtual machine still signs in inside it. Cisco first (documented in
    Docker from 5.1.10); FortiClient only after a trial shows its command
    line can sign in (single sign-on there isn't documented).
    Tried that day with stand-in clients: username, password and code
    asked and answered; wrong ones end with the client's words and exit
    code; `stty` says when the answer isn't echoed (a password; a code is).
    The typed password is neither on the screen nor in Docker's events; on
    a command line it is in the events, so never there. A client that logs
    what is typed keeps it. A question can't be told from a pause for sure:
    the kernel shows a reader (`wchan` wait_woken) and a sleeper apart, but
    a client waiting for the network looks like a reader, and one in select
    looks like neither (one kernel, Colima's). So known clients by their exact words, every other
    as its text and one field. The browser: a stand-in `xdg-open` first in
    the exec's PATH gives the address, the new listener on 127.0.0.1 is
    read from the helper's /proc/net/tcp, the answer is carried by a
    script in the helper (0.09 s once the address is known; another script
    stood in for the browser).
    **Limits:** a client whose service opens the browser by itself, or by a
    full path; the port must be free here; a later, `::1` or 0.0.0.0
    listener; uutils' `tty` writes no newline. (Until this correction, the
    same evening, the note said the password was in none of `docker logs`
    and `inspect`: those can't hold it, so it proved nothing.) Design:
    design/proposals/another-machine-sign-in.html, with what Crake must
    keep to (https only, one port, own settings, no shell). Decided (the
    user, 2026-12-01): I, a field for the command of a client Crake doesn't
    know (empty: signed in inside); K, a known client's questions in
    Crake's own window, its text and one field when the words changed.
    Not built.
  - **Seen apart from a direct tunnel** (the user, 2026-12-01: "distinguish
    in the design whether the connection goes from host --> vpn directly or
    through host --> container/vm --> vpn"; design/proposals/
    through-a-machine.html): M, the machine's name ends the panel's line
    ("Your profile · Learn as it goes · in acme-vpn"; left out while the
    line under it names the machine); O, in Traffic's graph a frame in the
    `line` tone, named after the machine, with the tunnel's box in it. A
    cut name shows whole when pointed at. A tunnel whose machine stopped
    or whose VPN is down leaves the graph, and Where things go doesn't say
    "direct for now" of its hosts. Settings → Tunnels: the machine's name in
    the gateway's place. IT's and full tunnels aren't offered this way. Not
    built. DESIGN.md's panel line and "boxes by tone" change with it.
  - **A real client in a VM (a colleague, 2026-12-02, screenshots):**
    Nordbank's FortiClient connected inside an Ubuntu 26.04 VM (arm64)
    under Parallels on a Mac, full tunnel. With it up, the Mac and the VM
    still reach each other on Parallels' own network (the colleague's
    remote development depends on it), and a Mac browser sent through the
    VM (`ssh -D`, a SOCKS proxy: a stand-in for Crake's routing) got
    Nordbank's on-prem GitHub. Two things a VM tunnel must answer, seen
    there: the company's CA isn't trusted on the Mac, so its pages fail
    TLS (net_error -202) until the person or IT installs it (Crake routes,
    it doesn't touch trust: say so); and some names the browser asked
    for didn't resolve in the VM (which ones, not known). Also seen: the
    VPN's default route names the VM's ethernet (`default dev eth0 scope
    link src <the VPN's address>`), no tun device, so "keep to the VPN's
    link" needs another way to tell the VPN's traffic there. Not known:
    whether that FortiClient was managed by EMS; how packets would reach
    the VM without SSH (a route through it needs forwarding in the VM).
    Asked the same day: the VM has **no tunnel device at all** with the
    VPN up. FortiClient adds its address (a /32, `noprefixroute`) to the
    VM's ethernet and a default route by it, so the only thing telling
    the VPN's traffic apart there is that source address: a helper would
    bind to the address, not to a device. Its DNS server replaces the
    ethernet's and takes every name (no routing domains); the company's
    own names answered in 24 ms. Still not known: whether public names
    resolve there. EMS does manage that client: FortiClient's Linux window
    in the VM says "Centrally Managed by EMS" and the VPN shows as EMS's,
    so a company's EMS can admit its client in a Linux VM on a Mac.
    Asked once more (2026-12-02, afternoon): public names resolve there
    too (the VPN's DNS answers them, 15 ms); a request from a program in
    the VM bound to the VPN address answered (HTTP 302 from the
    company's own server). So a helper in the VM can be a plain relay
    that opens connections there itself, as `ssh -D` did, with no
    forwarding through the VM (whose forward policy is drop, Docker's).
    The client steers packets with a policy rule (`fwmark 0x1 lookup
    100`), a default route by its address with no metric, and a mangle
    table of its own (`fct_mangle`: UDP only, its own sockets' packets
    marked for local delivery; TCP untouched); the VM's MTU drops to
    1280 with it up. Its sign-in is only an OAuth popup in its window:
    Crake can't sign in for it there, so the person signs in in the VM
    and Crake uses what is up.
- **Added names' open ends (2026-12-01).** An added name unused for more
  than 7 days says no time of use. AAAA and HTTPS records are left out only
  of answers on the public path (a tunnel's own DNS answers as it does).
  Names added before the change stay as they were, learned addresses: add
  them again. An app that asks its DNS past the system (DNS over HTTPS in a
  browser, an emulator) isn't seen, so its addresses aren't followed.
- **Windows' OpenVPN sign-in once never asked for the user (2026-12-02,
  run 46831268587).** `scenarios::openvpn::tunnel_detail_lists_what_was_learned`
  waited 30 s for openvpn's username question, which comes before it
  connects anywhere; once in 40 runs, and its 30 s weren't in the job's
  last 60 lines of craked's log. Not diagnosed: a failure now uploads the
  whole log (`craked-log-<half>-<attempt>`) and its message names each
  tunnel's state. Next time: read that log first.
- **The Mac's IT OpenVPN tunnel once didn't come back on (2026-12-02,
  run 46853478656).** `scenarios::it_openvpn::it_s_tunnel_cant_be_changed_or_removed`
  switched it off and on with its kept sign-in, and it wasn't connected
  in 60 s. Windows' OpenVPN half had finished 11 minutes before, nothing
  restarted the gateway, and its token lasts an hour. The scenarios' craked
  runs in the test process there and nothing printed its lines; it does
  now (info), and "never saw" names each tunnel's state. **Found
  (2026-12-04, run 47427401388, the same scenario):** switched off 4 ms
  after it connected, before craked had read openvpn's token, it logged
  off and dropped the token, and switching on asked for the password
  again. Fixed (`manager/stop.rs`: OpenVPN keeps its sign-in whether or
  not the token was read; a token said by the stop is still kept), with
  a test for each part.
- **The Mac's names once refused by craked's own DNS (2026-12-04, run
  47434918657, db92d80).** Eight name scenarios failed in one run
  (AnyConnect's and OpenVPN's tunnel names, the rescue, public names,
  short names), others like them passing in between (the rescue at
  22:16:45, public names at 22:21:06): dig through 127.53.0.1 got REFUSED
  at once, while Crake's /etc/resolver file for the tunnel (utun4) was
  there. So craked's in-process table of links (`sys::dns_links`, one for
  the whole process) had no utun4 and no public names right then: what
  `revert` leaves when it runs between `set_link`'s table entry and its
  file, or what another craked in the same process (the scenarios run
  one after another there, each tunnel on utun4) would leave by reverting
  utun4 late. Within one craked both run under its operations lock, so
  no second party was found. Since then the Mac's diagnosis prints what
  craked's DNS server knows (`dns_links::described`). Next time: read it.
- **The Mac's public name once got SERVFAIL from craked's DNS (2026-12-05,
  run 47511302092, 6398945).** `scenarios::anyconnect::a_public_name_with_another_public_address_goes_through`:
  dig through 127.53.0.1 for www.dorhawk.software got SERVFAIL in 256 ms,
  while craked's DNS server knew utun4 and public names (not the REFUSED
  of 2026-12-04). A public name goes to the system's own servers (the
  runner's router), and craked answers SERVFAIL when they gave no answer,
  or passes theirs on; which one wasn't printed. Since then the Mac's
  name diagnosis asks those servers directly. Next time: read whether
  they failed too (then it's the runner's network, not Crake).
- **Two IPsec journeys once never connected after "Trust it" (2026-12-04,
  run 47287132632, 127ef30).** `journey_ipsec::an_ipsec_gateway_with_a_certificate_trusted_in_the_sign_in_window`
  and `an_ipsec_tunnel_with_the_users_own_certificate`, in the same run:
  craked asked to trust the gateway's certificate (07:19:08), the
  journey saw the question and clicked "yes", and charon never tried
  again for 30 s: craked was still waiting for the answer. Both passed
  on the runs before and after (8f460b2, 934e704); nothing between them
  touches sign-in. Read so far: craked drops an answer whose id isn't
  the question's without a word (`ipsec.rs`, `answer_more`), so an
  answer with the previous question's id (the key's password, 117 ms
  before) would look exactly like this; the app sets the id it answers
  with (`openvpn::show`) before it shows the question, so how that could
  happen isn't found. Since then craked traces an answer it drops, with
  both ids (IPsec and OpenVPN alike). **Seen again (2026-12-08, run
  48003354521, the 0.22.3 release commit 31ea270)**, both journeys,
  the same way: Trust asked 98 ms after the password, then nothing from
  charon for 30 s. Nothing traced, but the trace was at debug and CI's
  output prints no craked debug, and an answer whose id isn't the
  question's is refused earlier, in `Manager::answer`, without a word
  (the app's `Update::Failed`, not printed). Since then both say so at
  INFO with both ids, and the app prints any request craked refuses on
  stderr. Next time: read which one, if either.
- **A split-horizon name once went public on a colleague's Mac
  (2026-12-08, reported 12-09).** A colleague on ACME (macOS, a
  guest Wi-Fi in ACME's building) reached an internal service on port
  3000 whose name, under ACME's own domain, publicly points (a CNAME,
  TTL 3 h) at a cloud sign-in proxy where 3000 isn't open: it went to
  the proxy over Wi-Fi and timed out, and worked through the company's
  own client. On the user's Mac Crake answers that name with ACME's
  private address, which answers 443 and 3000 through the tunnel. Not
  known: what craked answered on the colleague's Mac when it failed
  (asked of the colleague: craked's answer, the system's, the route,
  the ports, the Log, a report made then). Two weak spots read in the
  code, not yet proven the cause, at first decided with the user to
  wait for that data: `split_horizon` remembered a name for 5 min (as a real
  "no split") when `route_own`'s check through the tunnel (443, 80)
  got no answer, though a silent tunnel DNS is remembered for 5 s
  only; and a public answer left standing kept its TTL, so the
  system may answer it from its own cache for hours. Both changed on
  2026-12-10 (the user: "might as well incorporate the possible fix"):
  no answer through the tunnel is remembered 1 min (`UNREACHED_FOR`:
  each check holds the app's answer up to 2 s, so not every 5 s), and
  a public answer left standing is kept by the system no longer than
  craked waits (`dns::capped`). Still not known whether that was the
  cause on the colleague's Mac: the data asked for stands, and the
  entry leaves once the colleague's service works through Crake. No
  scenario for it yet: CI's gateways have no name whose company
  address is silent through the tunnel; dns_netns'
  office.acme.example covers it on Linux, the unit tests elsewhere.
- **A container sign-in test once couldn't start its fake docker
  (2026-12-08, the pre-commit hook's full run on the Mac).**
  `signin_view::tests::client::a_sign_in_ended_from_elsewhere_closes_its_window`
  ended at "Crake couldn't run docker: Device not configured (os error
  6)": ENXIO from `open_pty` or the spawn on its terminal
  (`link/relay.rs`, `run`), among 562 tests run at once. It passed alone
  right after, with and without that commit's change. Not read yet:
  whether the Mac ran out of pseudo-terminals (other tests' children
  could hold one open in the moment between `openpty` and
  `FD_CLOEXEC`), or a terminal closed before docker's start.
- **A Windows scenario once never saw its tunnel added (2026-12-04, run
  47293613367, 934e704).** `scenarios::anyconnect::everything_goes_through_a_full_tunnel`
  (not run on Windows: it failed in the shared setup) sent AddTunnel and
  heard nothing for 5 s; craked's uploaded log is silent from 08:12:30 to
  08:12:41, and it logged nothing for an add then. Since then craked
  traces each tunnel added (debug) and "never saw" counts the updates
  that came meanwhile. **Seen again (2026-12-08, run 48010140826,
  43563e3)**, `everything_goes_through_a_full_tunnel` again, right after
  the scenario before it removed its tunnel (07:39:26.6): "never saw
  added in 5 s (8 updates from craked meanwhile)", the model with no
  tunnel at all, and craked traced no add until the next test's, 17 s
  later. Read, and not the cause: `add_tunnel` waits on nothing slow
  (its locks are short, its files small), the hush on Windows only
  writes the registry, `Diagnostics` and the traffic calls are quick,
  and craked wasn't restarted. Left: the app's calls go to craked one at
  a time (`client::session`), so a slow call before it would hold the
  add back unseen. Since then the app says on stderr any call craked
  takes over a second to answer, as it passes the second and when it's
  answered, and craked traces AddTunnel as it arrives, before the
  guard. Next time: read which call was slow, and whether the add
  arrived.
- **The Docker test once hung after the client's restart (2026-12-04,
  run 47316174863, 6d54f7b).** `e2e_link_test::a_tunnel_through_a_container_reaches_what_only_it_reaches`
  printed `docker restart`'s answer at 10:55:14 and nothing more until
  the run was cancelled at 11:32 (check had no time limit). Every wait
  after the restart has a timeout of its own (hearing it 20 s, off 10 s,
  on 20 s, the answer 10 s), so none of them firing reads as the test's
  runtime (2 workers, craked's manager on it too) blocked whole. It
  passed on the run before (fe7e03b). Not found in the code read so far
  (craked's link drives the stream and the device without blocking; the
  app's channels are unbounded). Since then the test names each step
  it reaches, the script stops it after 5 minutes and prints Docker's
  containers, their last output and the test's processes with what
  each waits in, and check stops at 60 minutes. Next time: read those.
  **Seen again (2026-12-04, run 47344128547, 3dc67d6), the ssh test this
  time:** `a_tunnel_through_a_machine_over_ssh_reaches_what_only_it_reaches`
  reached "ACME off" (the first switch-off) and nothing more; the stand-in
  machine's sshd had accepted and closed 5 connections (the first on's
  look, copy and helper; the second on's look and helper), so the
  second switch-on's helper ran and ended, yet `within`'s 20 s never
  fired. The test process sat in `futex_do_wait` (ps): read as its
  runtime blocked on a lock, not waiting on a timer, the same class as
  the hang after the container's restart (both on a second start of a
  link to the same tunnel). The test passed in the two runs before
  (3a77b4d, d236729) and nothing on its way changed in 3dc67d6. Not
  retried (no retries for flaky tests); main is red until it's found,
  and nothing after 3dc67d6 was pushed with it. Read again the same
  evening: every ssh connection ended "disconnected by user" (ssh closed
  it itself, once craked let its end go and the helper ended), and no
  ssh was left in the tests' container, not even exited and unreaped: the
  test had already reaped them, which only the last switch-off does. So
  the test's body most likely ran to its end (no step was named after
  "ACME off" then) and the hang was its runtime ending, which waits for
  every blocking task, or something dropped there. Not found in the code
  read (the stderr pipe is read without blocking; conntrack's delete asks
  for and gets its ack; no lock taken in two orders turned up). Since
  then the test names its last steps, and the script, when it stops the
  tests, prints each thread with what it waits in and gdb's backtrace of
  every thread (through sudo on CI, gdb fetched if missing). Not yet
  seen working: it needs a hang to show.
  **A hang of this kind found (2026-12-05):** craked's
  `tests/link_engine.rs` hung on CI's Mac in run 47344128547 (the ssh
  test's run above) and 47440969231, six hours each, and here every time. Its
  body had ended; the runtime's shutdown dropped a connection the engine
  still carried, and ipstack's `IpStackTcpStream::drop` waits for the
  stream's own task (`block_in_place`, `block_on`): on a single-threaded
  runtime nothing else could run it. Fixed in that test (multi-threaded,
  as the other link tests were; it waits for the engine to end); 100 of
  100 runs pass. The e2e tests' hang was on two workers and a Linux
  runner, so it isn't shown to be this; the same drop at their runtime's
  end is the first thing to look for next time.
  **Found (2026-12-05, run 47547346530, 4e6ee94):** the container test
  hung after "ACME on again", its last step line; the test process, its
  two workers and its main thread all sat in `futex_do_wait`, no blocking
  thread left: the body done, the runtime's shutdown stuck. The engine
  spawned each connection's task detached, so a connection could outlive
  the engine (ipstack lingers in its FIN states), and the shutdown then
  dropped its ipstack stream, whose drop waits for a task the shutdown
  never runs. The same would hang craked's own exit. Now the engine keeps
  its connections in a JoinSet and ends them with itself, and each holds
  a token (`link::Alive`) the manager waits on (5 s at most) after
  stopping it. Proven by link_engine, which now checks every connection
  is gone with the engine: red with them left running (two of its three
  tests, `Elapsed`), green with the fix. The e2e test also names its end
  ("ACME off again; the test's end"): a hang after that line is
  somewhere else.
- **Removing a connected tunnel took over 5 s once on Windows
  (2026-12-05, run 47547346530).** The scenarios' clean-up waited 5 s for
  acme to go, right after an OpenVPN tunnel had been turned away for a
  clash; openconnect had exited at once, and craked logged nothing more.
  craked allows 15 s for the log-off, so the clean-up now waits 20 s, and
  craked logs (debug) how long each removal's log-off took. Why it was
  slow that once: not known; read that line next time.
- **A Windows OpenVPN scenario stuck "connecting" once (2026-12-07,
  cdcdbe0).** `switching_on_again_uses_what_was_kept` on
  windows-gateways (openvpn): switched on with the kept token, the
  tunnel stayed connecting for 60 s; 49 others passed. craked's log of
  that minute isn't in the job's output (only a later tail is). That
  commit added the wait for a connecting tunnel's names, whose lookup
  took two locks nested; the next commit takes one at a time. If it
  comes back: keep craked's whole log as the job's artifact.

- **Windows, OpenVPN on tap-windows6: the hook's step took 16-25 s
  (2026-12-07, 0.22.2, the user's VM).** Switched off and on with the
  kept token, openvpn ran the hook at 14:14:04.8 and finished at
  14:14:29.5 (16.6 s the time before, after the update; 2.1 s that
  morning on 0.22.1, a tunnel just added, no known hosts). craked logs
  nothing in between. Candidates, not told apart: the adapter's DHCP
  (it holds a 169.254 address meanwhile, the cause of the wrong route
  fixed the same day), PowerShell's DNS settings, or 0.22.2's wait for
  a connecting tunnel's names, if anything in the hook's step looks up
  one of them (each waits up to 10 s). Since 2026-12-08 each step
  that takes over a second says so in craked's log at INFO ("slow to
  come up: … took …", `manager/timed.rs`): the next slow reconnect on
  the VM names the step. **Not seen on 0.22.3 (2026-12-08, the same
  VM):** signed in through the browser, the step took 2.8 s, 1.8 of
  them handing the DNS to Windows (PowerShell, the item "Windows: a
  tunnel's DNS set without PowerShell"); switched off and on with the
  kept token, 1.3 s, nothing slow. The user: GitLab opened about 3 s
  after each, every load after that at once. Which of 0.22.3's changes
  cured it (the route no longer via 169.254, a lost DNS question asked
  again) isn't proven. If it comes back, the log names the step.

- **CI's way to the gateways (Cloudflare) stalls at times (2026-12-02).**
  One sign-in went quiet for 20 s in 4 of 5 runs that day (the Mac and
  Windows). With CRAKE_DEBUG on, openconnect's lines showed where: at TLS
  ("SSL negotiation", nothing back) or at the HTTP answer after it, and
  the runner's cloudflared then logged its own connection to Cloudflare
  reset. Not Crake, not the gateways. Decided with the user that day:
  a quiet sign-in is asked once more, said in the log, and twice quiet
  fails (`test_app::sign_in_within`, its two tests). Still open: a slow
  hop also fails what has a deadline of its own, e.g. the rescue
  (run 46917702564: TLS took 9 s, and `a_name_public_dns_doesnt_know_is_rescued`
  got nothing within craked's 800 ms for a tunnel's DNS). Not retried:
  that deadline is the product's. It recurred on 2026-12-03 (run
  47077054775, the same scenario, the same empty answer), and craked's
  log said nothing about the rescue either time. Since then the rescue
  logs (debug, which CI's scenarios print) each tunnel it asked, what it
  said and in how long, a name it skipped as lately unknown, and a DNS
  server it couldn't ask. Next time: read those lines; if it's the
  800 ms, it's the hop, and a real tunnel's DNS that slow would fail
  the same way (the open question of 2026-12-01's report too).
  Read on 2026-12-07 (run 47841427288, Windows, AnyConnect): ACME's
  DNS answered the AAAA in 41 ms and never the A asked beside it: one
  lost datagram, not a slow hop. craked asked once; since then it
  asks again every 250 ms within the wait (`naming::exchange`, its
  test drops the first question). Windows' own retries came within the
  5 s a silence keeps a name unasked, so they couldn't help.
- **cache.nixos.org cut one file short for GitHub's runners (2026-12-02).**
  ring 0.17.14's crate package (`0g8rbfwr…nar.zst`, 1,384,511 bytes)
  broke off at exactly 1 MiB on 3 of 4 NixOS runs; Nix's resume got
  HTTP 416 and the build failed. From elsewhere it came whole over
  HTTP/2, an edge cache's copy (a HIT, hours old) is the likely cause.
  `http2 = false` and `fallback = true` didn't help; Cachix now keeps
  the crate sources, but skips those cache.nixos.org has, ring's
  included. Since 2026-12-03 (the user's pick): ring's source is kept in
  GitHub's cache and put in the store before the build (ci.yml, "Crate
  sources kept in GitHub's cache"); another crate that breaks the same
  way is one more word in its SEED. The first save needs one run that
  got ring whole. If many crates do: a Nix cache of Crake's own in
  Cloudflare R2 (the "bigger Nix cache" item), which keeps what it's
  given whatever cache.nixos.org has.
- **Fake servers of their own for the Mac and for Windows (the user,
  2026-12-02: "add it to not now or roadmap or something to split the
  fake servers per system").** CI's Mac and Windows sign in through one
  set of openconnect's fake servers (Fortinet, GlobalProtect, F5,
  Juniper), one Cloudflare route each, and those servers' `/CONFIGURE`
  switches are global. Since 2026-12-02 they take turns
  (`e2e_protocols::Held`, sso.py's `/hold`): correct, but one waits for
  the other's minute of sign-ins, and a job that dies holding them
  delays the other by up to the 5-minute lease. The split: `ci-start.sh`
  starts a second set on 4441-4444 for Windows; Cloudflare gets four more
  hostnames (crake-ci-fortinet-win and so on, TCP routes of the tunnel
  and in the Access application: the user's dashboard, as the first
  four were); `ci-through-cloudflare.sh` picks the set by `$SYSTEM`, and
  `e2e_protocols.rs` takes the ports from an environment variable
  instead of its constants. Then `Held` can go, with its note in
  milestones.md.
- **Security: the steps (the user, 2026-12-01: "add necessary steps to
  roadmap"), in order.** What is there: cargo deny at every gate run,
  unsafe in crake-os only, craked's few capabilities with AppArmor or
  SELinux on Linux, every call to craked checked, no telemetry.
  1. **A way to report a hole.** SECURITY.md is written (2026-12-12: the
     newest release is supported, reports go to the maintainer's address
     the packages already carry; it promises no dates, those are the
     user's to promise). Left, the user's to switch on in the repository's
     settings: private vulnerability reporting (off, read that day),
     secret scanning with push protection, Dependabot's security updates.
     Then SECURITY.md points to "Report a vulnerability" first. Done:
     GitHub's Security tab offers it.
  2. **Advisories every day.** Built 2026-12-12 (`advisories.yml`, the
     kit's reusable check, then an issue unless one is open). Proven here:
     cargo deny fails on a known-bad crate (time 0.1.43) and passes on
     Crake's, and the issue's step ran against a stand-in gh. Not yet
     seen: an issue GitHub itself opened (none was made just to try it,
     the repository is public).
  3. **Actions pinned by commit.** Done 2026-12-12: 18 uses of five
     third-party actions went by tag or branch. Four are pinned, Dependabot
     moves them; dtolnay/rust-toolchain is gone (rust-toolchain.toml says
     which Rust, `rustup toolchain install` fetches it). The lint gate's
     `actions-pinned` refuses one that isn't: it failed on those 18 first.
     dorhawk-software's own go by `v1`, GitHub's by version.
  4. **Fuzzing what comes from outside**, cargo-fuzz targets, first in what
     runs privileged: DNS messages and what craked's DNS server answers
     from (`dns.rs`, `dns_ask.rs`, `dns_tcp.rs`, `packet.rs`), the hook's
     socket (`hook_server.rs`), the engines' output (openconnect, OpenVPN's
     management `openvpn/mgmt.rs`, charon's), the systems' tools' output
     (`sys/output.rs`, conntrack, adapters), settings and IT's TOML; then
     the app's .ovpn and profile readers. Short on each push, hours every
     week; a crash becomes a test. Done: each target ran 24 h in all.
  5. **A code scanner.** CodeQL for Rust and for the workflows (check what
     its Rust support finds before keeping it). Done: it runs weekly and
     its findings are answered or said to be wrong, each with the reason.
  6. **crake-os.** Unit tests of its Windows and macOS parts on their
     runners, Miri where no system call is made, and one line at each
     `unsafe` block on why it holds (clippy's
     `undocumented_unsafe_blocks`). 110 lines name it today.
  7. **Less power on macOS and Windows.** craked runs there without
     Linux's confinement. Find out what each allows (a sandbox profile for
     a launchd daemon; a service with its own account and only the
     privileges it needs, where tap-windows6 and NRPT allow it); Linux: more of
     systemd's (`systemd-analyze security craked` says what's left).
  8. **The Windows installer signed**: SignPath's item above.
  9. **A threat model, written.** Who is on the other side (another user of
     the computer, a gateway that lies, a network in between, a .ovpn file
     from a stranger), what each could reach, what stops it, per system.
     `docs/engineering/security.md`; then a review against it.
  10. **An independent review**, of craked first, after 1-9: somebody not
     its author. Free for open source where it can be had (look at what
     OSTIF, the Open Technology Fund and NLnet offer then), paid otherwise:
     the user's call. Every finding is fixed or written down.
- **Whether a tunnel's key exchange is post-quantum (the user,
  2026-12-04: "add it to the roadmap").** On 2 December 2026 the NSA
  urged a faster move to post-quantum cryptography ("harvest now,
  decrypt later": traffic recorded today, read once a quantum computer
  can). Crake does no VPN cryptography itself; openconnect (GnuTLS or
  OpenSSL), OpenVPN 2.x and openvpn3 (OpenSSL), strongSwan and, for a
  machine reached over ssh, OpenSSH do, and the key exchange is only
  post-quantum when the gateway offers it too: IT's to change, not
  Crake's. What Crake can do is say which a tunnel got: a line in tunnel
  detail and in Diagnostics' report, "Its key exchange is post-quantum
  (X25519MLKEM768)." or "Its key exchange isn't post-quantum yet: the
  gateway's to change.", so the person, and their IT, see which gateways
  still need it. Where it would come from: the group the engines log
  (openconnect's "Connected to HTTPS … with ciphersuite" line, OpenVPN's
  "Control Channel: TLSv1.3 … peer temp key" line, strongSwan's
  IKE proposal with its additional key exchanges); which version of each
  library names the hybrid group, and how, to be read on real logs
  before a word is written (no engine's output is guessed). Crake's own
  TLS (rustls with ring, only to read a gateway certificate's expiry
  date, nothing secret sent) and the update check (the system's curl,
  a public version number) carry nothing a recording would expose.
  A proposal first (where the line sits, its words for each engine).

- **A scenario for a gateway that passes nothing for a while after the
  sign-in (2026-12-07).** Initech's gateway passed no traffic for ~12 s
  after a browser sign-in (captured in the Windows VM with pktmon:
  openvpn sent, nothing came back), so craked now holds a question for
  a tunnel's DNS for 30 s after it comes up (Windows and macOS,
  `dns_server.rs`'s `held`, unit-tested with paused time). Not yet a
  scenario: CI's fake gateways (ocserv, openvpn with sso.py) pass
  traffic at once; one would need a hold after sign-in (a firewall rule
  sso.py lifts late). Linux: resolved asks the tunnel's DNS itself, with
  its own retries; not seen failing there, not checked. Nor does
  Linux's hush (`hush::serve`) hold a name of a tunnel that is
  connecting, as Windows and macOS do since 2026-12-07: it would have to
  forward the question once the tunnel is up; refused at once there.
  A tunnel added just now has no domains known before its first
  connection, so its names go public until it's up (Initech's GitLab
  has a public address): nothing to hold them by.
