# Crake

A smart VPN client for Linux (Ubuntu first), written in Rust. It connects to
AnyConnect-compatible gateways (and the other protocols openconnect speaks),
**routes nothing by default**, and learns, per host, what needs a tunnel: when a
host doesn't answer directly but answers through a tunnel, Crake routes just that
host through it and tells the user. Several tunnels can be up side by side.

Everything Crake decides happens on the user's machine. Nothing is sent anywhere.

Part of dorhawk.software (siblings: tern, Obálka, KNOT). Each app has its own
visual identity; Crake's is documented in `design/DESIGN.md`.

## Git rules

- Commit as `ondrej@dorhawk.software` (set as `user.email` in this repo;
  never use another address).
- Never include a Claude session ID or session URL in commit messages or PR
  descriptions. Never, under any circumstances.
- The repository is public: github.com/dorhawk-software/crake. The user
  allows pushing once work is done and tested (2026-10-11); push with
  `git push` (this repository's credential helper is gh's, the user's
  personal account).
- Nothing customer-specific is ever committed: no real gateways, company
  names, hosts or addresses of the user's clients, in code, tests, demo
  data, designs or these notes. Use ACME, Nordbank, Globex, Initech,
  `*.example` / `*.internal` names and documentation addresses
  (192.0.2.x, 198.51.100.x, 203.0.113.x). What was learned on the real
  gateways lives in `CLAUDE.local.md` (git-ignored).
  `.practices/bin/check-private` (run by the lint gate and both git hooks;
  it fails closed) refuses the names listed in `dev/private-terms`
  (git-ignored). Once per clone: `.practices/bin/install-hooks`.

## Read first

- `design/DESIGN.md`: identity, tokens, type, icons, chart rules, copy voice,
  and the directions that were rejected. Follow it; don't redesign.
- `design/screens/*.html`: the approved screens. Open in a browser
  (`?dark=true` for dark). They are the spec for the UI.
- `design/icons/`: tray icon states as symbolic SVGs.
- `docs/engineering/`: the detail CLAUDE.md summarises (milestones,
  platforms, packaging, testing). Read the part for the area you change.

## Keeping this file small (the user's rule, 2026-10-20)

CLAUDE.md stays under 150k characters (what an agent's context takes in
whole; `wc -c CLAUDE.md`). When it nears that, decompose it: move a long
section's detail into the documentation it belongs to (a file of its own
under `docs/engineering/`, or next to the code), leave here the rules and
a short summary with a pointer, and say so in the moved file. Nothing is
dropped in the move. New detail goes to those files from the start;
CLAUDE.md gets the rule or the one line that points there.

## Architecture (plan)

Two processes, split by privilege:

1. **`craked`**: system daemon (systemd service, `CAP_NET_ADMIN`). Runs
   openconnect, owns routing, DNS, probing, policy and the log. Exposes a D-Bus
   API on the system bus, e.g. `software.dorhawk.Crake1`, guarded by polkit.
2. **`crake`**: user-session UI. Tray icon (StatusNotifierItem), the drop-down
   panel, the windows (log, settings, tunnel detail, new tunnel, sign-in),
   notifications, keyring access. Talks to `craked` over D-Bus.

### Tunnels: wrapping openconnect

Start with the stock `openconnect` binary, one process per tunnel. Don't
reimplement the protocols.

- `openconnect --protocol=<anyconnect|gp|pulse|nc|fortinet|f5|array>
  --interface=crake-<name> --script=/usr/libexec/crake/hook <gateway>`
- The hook replaces vpnc-script. openconnect calls it with `reason`
  (pre-init, connect, disconnect, reconnect, attempt-reconnect) and env vars
  such as `TUNDEV`, `VPNGATEWAY`, `INTERNAL_IP4_ADDRESS`,
  `INTERNAL_IP4_NETMASK`, `INTERNAL_IP4_DNS`, `CISCO_DEF_DOMAIN`,
  `CISCO_SPLIT_DNS`, and the `CISCO_SPLIT_INC_*` / `CISCO_SPLIT_EXC_*` lists.
  The hook forwards them to `craked` over a Unix socket and exits.
- `craked` assigns the address and installs **no routes** except a /32 to the
  tunnel's DNS servers. Pushed split-include networks and DNS domains are
  **hints**, shown in the UI and used as seeds, routed up front only if the user
  or policy says so.
- Sign-in: browser SSO, password plus one-time code, or certificate
  (PKCS#11 / keyring / file). Check what the installed openconnect supports for
  SSO (`--external-browser` in recent versions) before building helpers;
  `--authenticate` plus `--cookie-on-stdin` lets the UI handle auth separately
  from the connection.
- Later, optionally: link libopenconnect via FFI for tighter control (its
  auth-form callbacks would let Crake's own sign-in window render the
  gateway's prompts). Reimplementing the protocols natively is not planned:
  Crake's value is the routing, and openconnect covers seven protocols on
  Linux, Windows and macOS.

### Routing

- nftables table `inet crake`. Per tunnel: an address set with per-element
  timeouts (`flags timeout`) for learned hosts, a static set for pinned ones,
  and a rule that sets a per-tunnel `meta mark` for destinations in either set.
- Per tunnel: `ip rule fwmark <mark> lookup <table>`, and that table's default
  route goes via the tunnel interface.
- Learning adds an element; forgetting removes it; expiry is the set timeout
  (default 7 days without traffic, refreshed on use).
- Policy decides which destinations may be learned for a tunnel (e.g. only
  `**.acme.internal` and `10.40.0.0/16`); outside that scope Crake leaves the
  host direct even if it doesn't answer.

### Detecting "needs a tunnel"

Two signals, in order of value:

1. **DNS.** Tunnel DNS servers are registered with systemd-resolved per link,
   with the pushed domains as routing domains (D-Bus, `org.freedesktop.resolve1`).
   Unknown names that fail publicly are asked of each tunnel's DNS in try-order.
   A name only a tunnel knows is routed **before the first packet**. With
   "keep internal names private" on, internal suffixes never go to public DNS.
2. **Connection probing.** Watch new outbound TCP connections (conntrack events
   or NFQUEUE). If a SYN gets no answer within the configured wait (1/2/3/5 s,
   default 3), or gets refused or ICMP-unreachable, probe the same IP and port
   through each eligible tunnel (socket bound with `SO_BINDTODEVICE`). If one
   answers, add the host to that tunnel's set and log it. If none answer, leave
   it alone and log "No answer just then, directly or through ACME.
   Nothing was changed." (until 2026-10-16 "Probably down.", which read as
   a verdict on a host that answered fine a moment later).

When two tunnels answer: ask the user (default), use the faster, or use the
first in order. Never route hosts on the user's "never send through a tunnel"
list.

**First-SYN race (built, Linux).** Even the first connection to a host that
needs a tunnel succeeds: craked holds the first SYN in NFQUEUE (an `syn_race`
`type route hook output` chain, queue 7301, `bypass`), races a direct attempt
against the tunnels (`direct_first`), learns the host if a tunnel takes it, then
lets the SYN through — the output chain marks it and re-routes it through the
tunnel (the re-injected SYN really does re-route; netns-proven, and a mutation
makes the first connection take the probe wait again). Direct is preferred when
it answers within a round trip (`DIRECT_WAIT` 400 ms); past that only a tunnel
might reach it. Only SYNs worth racing are held: a tunnel's `Only` scope, its
pushed split-include networks, or the private ranges for a learn-anything
tunnel (fc00::/7 for IPv6), minus the local networks and the gateways
(`sync_syn_race` keeps the `syn_watch`/`syn_skip` sets, and `syn_watch6`/
`syn_skip6`, in step as tunnels come and go, and once more when a tunnel's
pushed networks are known; the sets `auto-merge`, since nft refuses
overlapping intervals and a pushed 10.40.0.0/16 inside 10.0.0.0/8 had
silently kept the race's update out). IPv6 SYNs are raced too. Off with
`race_first_syn = false` (default on); passive conntrack probing still handles
anything not held. Windows' equivalent is a WFP callout driver (not built; the
first probed connection there is still reset). The tunnel race and learn/log
are shared with passive probing (`try_tunnels`).

### Managed (IT) profiles

- Read-only TOML in `/etc/crake/managed.d/*.toml`: gateway, protocol, group,
  sign-in method, and a learning policy (`learn = ["**.acme.internal",
  "10.40.0.0/16"]`, or `full_tunnel = true`).
- **A star, everywhere names are written (the user, 2026-12-02: "this is
  gonna be confusing, that in one place * means any depth and in another
  it does not"):** `*` is one part of a name (or letters within one),
  `**` any number of parts, none too: `*.acme.example`, `*ppt*.acme.example`,
  `**.acme.example` (it and every name under it). The same in things
  added by hand, the never list, "Only what I list" and IT's `learn`
  (`pattern.rs`). Until 0.20.0 `*.x` meant any depth; what the person had
  written is rewritten once as `**.x` (`stars.rs`); IT's files aren't.
  An OpenVPN tunnel names its `.ovpn` profile instead of a gateway (7i).
- The user can switch a managed tunnel on and off, but can't edit it or widen
  its scope. The UI shows the policy in plain words.

### Log and privacy

- Append-only JSON lines in craked's state directory (`crake_proto::LOG_PATH`:
  `/var/lib/crake/log` on Linux), which craked closes to itself at start
  (`config::own_state_dir`; until 2026-10-21 every user could read it). Reading
  craked's API is guarded like changing it, and its signals go only to
  callers let in (`dbus/guard.rs`). Retention
  configurable (default 30 days). Each entry is a decision: routed, left alone,
  undone, or a system event, with the reason and timing.
- "Copy for helpdesk" produces a readable plain-text summary; optionally with
  host names replaced by tunnel plus timing.
- No telemetry. Ever.

## Suggested crates (verify before committing)

tokio, serde + toml, tracing, zbus (D-Bus: own API, resolved, notifications),
rtnetlink (addresses, rules, routes), nftables (JSON via `nft`) or a netlink
nftables crate, a conntrack/netlink crate or `nfq` for NFQUEUE, socket2
(`bind_device`), hickory-resolver / hickory-server (DNS), ksni (tray),
gtk4 + relm4 or libadwaita (UI), oo7 (Secret Service keyring).

## UI implementation notes

- **Permanent brand invariant (approved 2026-12-24):** every future design
  and implementation keeps the Crex crex routed mark in `design/DESIGN.md`:
  equal 3 px strokes, 11/8 px heights, 2 px gap, semicircular tops and a
  shared flat baseline. Scale uniformly. Only plotted events keep their
  chart height, with the 11:8 ratio, 3 px widths and 2 px gap.

- Build the UI from `design/screens/`. They're HTML mockups, not code to ship;
  translate them into the chosen toolkit faithfully (spacing, sizes, copy).
- The tray panel is Crake's own popover window under the tray icon. The native
  AppIndicator menu stays as a plain fallback.
- **How the panel is placed (decided with the user):** GNOME Wayland won't let
  an app place windows, so `crake` runs through XWayland (it unsets
  `WAYLAND_DISPLAY`; `CRAKE_WAYLAND=1` opts out). The tray extension's
  `Activate(x, y)` gives the click position; `place.rs` opens the panel next
  to it: upward from a bottom bar (the user runs Dash to Panel), downward from
  a top bar, within that monitor. It closes on focus loss. Placement needs a
  small patch to GPUI's X11 backend, vendored in `vendor/gpui-pre-linux`
  (see its `CRAKE-PATCH.md`; it also makes GPUI follow Xft.dpi while
  running, found 2026-10-14: a laptop at 100% docked to a HiDPI monitor
  opened every window at half size; `scripts/x11-test.sh` proves it on
  Xvfb). Crake's own XRandR monitors are divided by that scale
  (`sys::monitors`): the tray's click comes in logical pixels. Kept current (requested, 2026-10-12: no
  stale dependencies): the patch is `vendor/gpui-pre-linux.patch`,
  `scripts/update-gpui.sh` re-applies it to the newest gpui-kit's GPUI
  (and drops the vendored copy once upstream has the change), the weekly
  `.github/workflows/gpui.yml` opens a pull request or an issue, and the
  lint gate fails if Cargo stopped using the patched copy
  (`scripts/check-gpui-patch.sh`: a mismatched `[patch]` is only a Cargo
  warning). Dependabot (`.github/dependabot.yml`) keeps every other crate
  and the actions current, weekly, grouped; it leaves GPUI alone. A GNOME Shell extension would be the most native
  option; not now.
- UI is GPUI via `gpui-kit` 0.7, like the sibling app tern
  (`~/RustroverProjects/tern`); follow its patterns. `CRAKE_DEMO=1` shows the
  design's sample data for side-by-side checks with `design/screens/`
  (render those with headless Chrome; capture the app via the screenshot
  portal, crop to the panel, delete full-screen captures).
- Follow the system light/dark preference; tokens for both are in DESIGN.md.
- Copy voice is part of the spec. Reuse the sentences from the screens.

## Milestones

What each milestone built, how it's proven and what was found on real
gateways: **docs/engineering/milestones.md** (read the milestone's part
before changing that area; add to it as CLAUDE.md was added to). In
short:

1. Hook plus daemon around stock openconnect: no routes, D-Bus state,
   log. Done (real gateway).
2. nftables sets with fwmark routing; add, pin, forget. Done.
3. DNS learning via systemd-resolved, routed before the first packet;
   the public-NXDOMAIN rescue, split-horizon, keep names private
   (crake-hush), over TCP, IPv6. Built, netns- and real-gateway-tested.
   Short names ("expert"): asked which tunnel's, then answered by craked;
   never a search domain (it would complete `wpad` too).
4. Connection probing and learning; Undo; the first-SYN race; ICMP
   unreachable; a network in trouble; public hosts rechecked; UDP. Built.
5. Several tunnels: try order, "when two answer", collisions, one
   address for two companies. Built.
6. UI: tray, panel, notifications, log, sign-in, Settings, New tunnel,
   tunnel detail, Traffic, help cards, no tray, Beta protocols. Built.
7. IT's managed tunnels and their scope; helpdesk copies; reports
   (Settings → Diagnostics). Built.
7b UDP-blocking networks (over TCP, remembered) · 7c animations ·
7d AnyConnect-only gateways · 7e certificates in the keyring ·
7f Fortinet (SSL-VPN sign-in; EMS: never spoof, see
   [[fortinet-ems-no-spoofing]]) · 7g OpenVPN 3 · 7h a tunnel's DNS that
   stops answering (crake-keep) · 7i OpenVPN with `openvpn` on every
   system · 7j real gateways in CI through Cloudflare, the Doctor ·
   7k IPsec (IKEv2) with strongSwan, Linux.
8. Someday: other platforms (Windows and macOS are built: below).

## A newer Crake

`versions.rs`: "Crake was updated to X. Restart it to finish." when a
package updated craked (Restart starts the new binary), "Crake X is out."
where nothing else updates Crake (once a day, versions.json; Settings →
General switches it off), then What's new once updated (`whats_new/`).
Detail: **docs/engineering/releases.md**.

## Not now (written down to come back to)

**The rule (the user, 2026-10-14): whatever we decide not to do right now
is written down, in docs/engineering/not-now.md or next to the code it
concerns, in the same commit.** A doc comment on a stub isn't enough;
prefer code that fails loudly over a silent stub. Done items leave the
list. Each item's history and detail: **docs/engineering/not-now.md**; in
one line each:

- Move, Undo and Redo of hosts: refused until blocking is proven on each
  system; they return before the next feature release.
- Protection of what a tunnel owned: a model in tests only, waiting for an
  independent human review; nothing enforces or builds on it yet.
- ipstack vendored from its main (the half-close container tunnels need)
  until its 1.0.2 is released: then drop `vendor/ipstack`.
- Zed upstream, GPUI change 3 (Xft.dpi at runtime): the branch is ready;
  the user files the issue and PR in their own words (Zed's AI policy).
- openvpn3 leaves a session's process running: detected and shown (built);
  not a process left from before the app started.
- macOS: craked registered by the app (approval, launchd, an upgrade's
  restart): tried on a real Mac only.
- Unsafe code behind one safe layer (`crake-os`): done; not yet unit tests
  of its Windows and macOS parts on their runners.
- Small screens: partly fixed; open: hundreds of hosts in tunnel detail,
  resizable windows, the work area, tall windows (scrollbars: done).
- The sign-in window once drawn taller than it was, after a restart: not
  reproduced; what to capture next time.
- Ubuntu 22.04's resolved once dropped the hush's domains: set again,
  logged; its cause still unknown.
- A kept sign-in that ran out: built and tested; not yet a scenario
  (no test gateway forgets a session soon enough).
- Display scale changes on Windows and macOS: not tried.
- winget for Windows; Undo in macOS notifications.
- No-tray's one-line command: no scrollbar (it would cover the text).
- OpenVPN 3 sessions whose device openvpn3 doesn't name, under the package.
- Rust 1.100: pinned at 1.99.1 until the tests meet the floors on
  1.100's stricter coverage (toolchain.yml's pull request waits for it).
- rustls: held at 0.23.47 until its cryptography moves from ring to aws-lc-rs.
- The private names in CI: only with a PRIVATE_TERMS secret (the user's
  call); until then CI warns, the hooks check locally.
- IPv6-only hosts on a network without IPv6: decided, left as it is.
- Windows on ARM64: built; not yet a real Windows on ARM.
- `windows_tests.rs` has no runner (only the old notebook's libvirt
  VM script sets CRAKE_E2E=1); CI's Windows journey runs instead.
- Browser sign-in on Windows (openconnect without `--external-browser`).
- A scenario for a gateway that passes nothing for a while after its
  sign-in (craked holds the DNS question; CI's gateways can't hold yet).
- Windows: a tunnel's DNS set without PowerShell (3 s a connection;
  run behind, CI got a wrong answer: put back 2026-12-07).
- Linux: a name left out of a tunnel ("Never send through Nordbank") is
  still asked of its DNS when the gateway hands over its domain.
- One name with several addresses gives rows that look alike (one row
  for the name needs a proposal first).
- Performance: never measured; measure before claiming numbers.
- A bigger Nix cache (Cloudflare R2), if Cachix's free 5 GB runs out.
- CI's fake servers, one set per system (Cloudflare hostnames, the
  user's dashboard); until then the Mac and Windows take turns (`Held`).
- Three CI failures seen once each on 2026-12-04 (an IPsec journey after
  "Trust it", a Windows scenario's add, the Mac's names refused by
  craked's DNS): read so far, not found.
- A colleague's requests (Traffic, the split as a whole, "Is it safe?",
  the profile editor): built; the Traffic window's open ends are listed.
- New tunnel's protocol list folded (the user, on a Mac): a proposal first.
- The explainers (docs/explainers.md); the website's version number.
- The reference pass's open ends: the panel on a single click under GNOME's
  AppIndicator extension (it opens its menu; needs Crake's own extension),
  platform notes to try (Windows' AUMID, side bars, the Mac's notch…).
- After a wake: probes before the network is back read as verdicts; the
  stand-in DNS once bound to a gone utun's address. A token turned down
  mid-session isn't tested through Cloudflare (shared gateways).
- Short names on Windows with no network DNS suffix: only once Windows
  takes the tunnel adapter's (11 s to over a minute).
- Amber notices' button edges, quiet boxes' and choice rows' edges are
  under 3:1 (a token of their own, via a proposal).
- Windows code signing: SignPath Foundation declined on visibility
  (2026-12-03; reapply once Crake is better known); other ways open,
  not paid ones in the hundreds a year (the user). Unsigned, said
  plainly on the site and README.
- What the identity pass's inventory found in the app (no pressed look,
  New tunnel without the keyboard, nothing said when the service is out of reach…): not fixed yet.
- The symbolic icons' grass on the bird; a scrollbar with nothing to scroll.
- Sign-in: a card without a username still speaks of one; dark boxes on tint.
- The practices' baselines: 504 simple-code findings, 968 known guards,
  3926 types that don't say what they hold; since 1.33.0 (2026-12-06),
  63 findings on the design screens (scale, shape, concentric, near),
  and the checks that don't read GPUI yet (the kit's ROADMAP); since
  1.36.0, the few parts that still go in one frame ("Forget all").
- A colleague's Mac where Crake doesn't work (2026-11-27): cause
  unknown; waiting for their Diagnostics report.
- The update notification ("once, then a week later"; Crake downloads
  and opens the installer): decided 2026-12-03, designed 2026-12-04
  (A, C, G, E); being built (the notifications since 2026-12-05).
- A VPN client in a container (or VM) as a tunnel, a colleague's idea, on
  the user's roadmap: designed, decided (A, C, E, G, I, K, M, O), being built
  (docs/engineering/another-machine.md, slices 1 to 6 of 7 built, 7's ssh half, New tunnel for a container, the panel's states (Stopped and Start it too), tunnel detail, Settings and Traffic; the VM's row (Q); a container's client signed in from Crake (I, "raw"); the rest, not); Crake says
  what its check vouches for, the person decides.
- Whether a tunnel's key exchange is post-quantum: a line in tunnel
  detail and Diagnostics, read from the engines' logs (a proposal first).
- Security: ten steps in order (SECURITY.md, daily advisories and pinned
  actions: done but for GitHub's settings, the user's; next fuzzing, a
  threat model, an independent review last).
- A tunnel made with the removed "System keyring": Edit says it's kept.
- Untried on real systems: the checklist below.

## Tried by real people (a checklist, ticked one by one)

Asked for by the user, 2026-10-14: what someone has used Crake for on a
real machine (not a VM made for tests), each item ticked with the date and
who (a role, not a name), and what was found and fixed:
**docs/engineering/tried-by-people.md** (tick items there). Windows has
(a colleague's Windows 11 since October, their only VPN client by
December; Norton needs Crake excepted); the other Linux desktops haven't
met a real person yet; macOS has (a
colleague's Mac in October, the user's own daily since 2026-10-29: every
macOS item ticked 2026-11-27, but it doesn't work on the colleague's Mac
now, cause unknown); Ubuntu 26.04 with GNOME was the user's
notebook until October 2026.

## Lints are errors

Any lint stops the build; fix it and build again, never silence it.
The checks come from the shared practices kit
(github.com/dorhawk-software/practices, the user's, 2026-11-11, grown
from this file): `.practices/bin/` is synced from there by pull request
(never edit it here; change it there), and what is Crake's own is
`.practices/config` (unsafe in crake-os, the coverage harness left out),
`.practices/coverage-floors` and `.practices/lint.d/` (the GPUI patch
check, the magic numbers, third-party actions pinned by commit). Read .practices/README.md.
- `Cargo.toml` `[workspace.lints]`: every rustc warning (unused imports
  included) and every clippy lint is `deny`.
- `.practices/bin/lint` (the gate): `cargo fmt --check` (run `cargo fmt`), clippy (all
  targets), `cargo deny check` (`deny.toml`:
  known vulnerabilities anywhere, unmaintained crates Crake uses directly,
  licences compatible with GPL-3.0-or-later, crates.io only) and
  `cargo machete` (unused dependencies). Tools in `~/.cargo/bin`.
- Size (requested): at most 700 lines of code per source file (its tests
  not counted) and 1000 per integration test file (`.practices/bin/check-size`),
  at most 200 lines per function (`clippy::too_many_lines`, `clippy.toml`).
  Only an inline test module (`#[cfg(test)]` over `mod x {`) isn't
  counted: until 2026-10-19 any `#[cfg(test)]` was taken as the start of
  the tests, and new_tunnel/mod.rs's `mod tests;` near the top had let it
  reach 736 lines unseen.
  Past that, split by topic: a folder module with one file per part (the
  pattern of `manager/`, `new_tunnel/`, `settings_view/`, `panel/`), or a
  function's parts into named helpers.
- Magic numbers (requested 2026-10-12): `crates/lint-literals`, run by
  the gate (`.practices/lint.d/magic-numbers`), fails on a number in a crate's own code (not its
  tests) that has no name. Name it (a const, a static, an enum
  discriminant), or keep it with `// literal: <reason>` on its line or
  alone on the line above; a reason alone above an item (fn, impl,
  `mod x;`) keeps the whole item, for data copied from elsewhere (the
  design's drawings, demo data, a protocol's table). Free without a name:
  0, 1, 2, and UI layout inside `px(..)`/`rgb(..)`/`rgba(..)` (it mirrors
  design/screens and DESIGN.md's tokens). It follows each crate's module
  tree from its roots, so `#[cfg(test)]` modules are left out. A crate
  is in the list in lint.d/magic-numbers: every crate (crake-proto, craked, crake and
  the tool itself) is clean.
- `.claude/settings.json`: a PostToolUse hook (`.practices/bin/claude-hook`)
  runs the gate after every building cargo command from Claude Code
  (build, test, check, clippy, run) and blocks on failure; until
  2026-11-11 only after `cargo build` / `cargo test`. It also keeps the
  disk's floor (`.practices/bin/disk-guard`).
  Since practices 1.16 (2026-11-27) it also runs before a Bash command,
  after edits and when a turn ends, with the page, copy and voice checks.
  Since 1.17.1 (2026-11-27) a turn may not end on a question asked in
  prose: feedback goes through the question dialog (`check-asked`).
- Since practices 1.23.1 (2026-11-30) the gate also keeps functions simple
  (`check-simple`) and asks the `claude` CLI for guards a contract already
  rules out (`check-contracts`). What was there that day is the baseline
  (`.practices/simple-baseline`, `contracts-baseline`), which only shrinks;
  how it runs and what it costs:
  docs/engineering/testing.md, "The contracts check".
- Since practices 1.24.4 (2026-12-01) types say what they hold
  (`check-types`, baseline `.practices/types-baseline`, which only
  shrinks), what a script writes is removed (`check-scratch`), a check is
  benchmarked (`check-cost`), and the contracts are asked of Sonnet before
  a commit only, 20 times at most. `vendor/` is named in `.gitattributes`.
  1.24.5 (the same day): `--write-baseline` holds each of several alike guards.
- Since practices 1.33.0 (2026-12-06) a project with a UI has a DESIGN.md
  in Google's format (`check-design`, no switch): `design/DESIGN.md`'s
  front matter holds the tokens (theme.rs's colours, the type, radii and
  spacing steps, agreed by the user that day), with a Do and a Don't per
  colour. A change to theme.rs changes the tokens in the same commit:
  the kit doesn't read GPUI's Rust yet, so nothing else catches the drift.
- Since practices 1.36.0 (2026-12-12) `check-motion` reads GPUI: a look or
  a part switched by a state eases, with `motion.rs`'s helpers (`inked`,
  `comes`, `arrives`, `toward`; `controls::copy_word`, `tick_box`), never
  by hand; what takes another's place `turns`, a row that goes `folds`.
  A selection is at once: name its flag `selected`. What can't
  change while it's shown says so (`// practices-allow pop: <reason>`).
  The screens in `design/screens/` cross-fade too (`support.js`). What
  the check doesn't see: docs/engineering/not-now.md.
- The design and copy gates' settings are Crake's (`.practices/config`):
  check-ui measures `design/screens/`; check-page reads proposal pages
  written from 2026-11-27 on (the 68 older ones are listed in
  `.practices/pages-before-the-rule`, which only shrinks); copy that
  names no language is English (`COPY_LANG=en`). A new proposal page is
  for a desktop window (measured at 1100 and 1440 px, `PAGE_WIDTHS`): no
  phone pictures, Crake will never run on a phone (the user, 2026-12-30;
  until then the pages were phone-wide). Its mocks are marked `data-mock`
  and `data-reviewed`.
- Coverage (`.practices/bin/check-coverage`, cargo-llvm-cov, about a minute):
  each crate's share of lines run by the tests stays at or above its floor
  (crake 73%, craked 63%, crake-proto 98%, lint-literals 82% as of Oct 2026;
  macOS has lower floors of its own; all in `.practices/coverage-floors`,
  and CI refuses a floor lowered against the base; crake's
  without the tests that need a real gateway, the scenario suite, e2e tests,
  journeys and their helpers: test code measured by running it, 2026-10-20). The pre-commit
  hook runs the gate and coverage when Rust files are committed (until
  2026-11-11 coverage only). Raise a floor as tests grow;
  never lower one to let a change through.

## Testing without installing anything

The user doesn't want development builds installed on their machine.
How each kind of test works, the scenario suite's design and what it
found, the e2e containers, CI's jobs and caches:
**docs/engineering/testing.md**. The rules:

- **The journey suite is the regression suite: it stays green; every
  change (refactors above all) runs it, and every new entry point of the
  app gets a step in it.** It runs on every supported system after every
  change (every Linux distribution's package test, Windows, macOS).
- **The scenario suite (`crates/crake/src/scenarios/`): one scenario per
  test, written once, run on every system against every kind of gateway**
  (AnyConnect, OpenVPN, IPsec on Linux; Globex, certificates, codes,
  groups, IT's tunnels, IPv6). A scenario a system can't run says so
  (`not_here`), never passes quietly. New behaviour gets a scenario.
- Tests never touch this computer: e2e and netns tests run in containers
  with no network (`scripts/e2e-test.sh`, `CRAKE_E2E_FILTER`,
  `CRAKE_E2E_KEEP`; `scripts/netns-test.sh`); the one exception is
  `scripts/link-e2e-test.sh`, given Docker's socket (CI runs it); AppArmor only in VMs
  (`scripts/vm-test.sh`); Windows in its VM (`scripts/windows-vm-test.sh`).
- A new D-Bus call gets a step in `wire_tests.rs`; every window has
  headless window tests (`.test_support()` makes an element clickable).
- Daily use, nothing installed: `sudo ./target/debug/craked --config
  dev/<yours>.toml --dev`, then `./target/debug/crake`; or `--connect
  <tunnel>` from a terminal. Demo mode: `CRAKE_DEMO=1`, `CRAKE_SHOW=…`.
- Screenshots: `scripts/xwin.py` (no flash); the portal flashes the
  screen, so one or two, never a burst.
- CI caches are saved by main only and pruned; GitHub's 10 GB can't be
  raised; Nix goes to Cachix (`crake`).

## Releases (decided with the user, 2026-10-13)

`CHANGELOG.md`, written by hand for the people using Crake, in its copy
voice (not generated from commits): **every user-facing change adds a line
under "Unreleased" in the same commit**, dependency updates too (what was
updated and what it means for the people using Crake; a security fix in a
dependency warrants at least a hotfix release). Each change goes under its
kind: `### New`, `Better`, `Changed`, `Fixed`, `Underneath` (what Crake is
built on; a dependency's security fix is Fixed), the headings the app's
What's new shows (`whats_new/`, the changelog built in; a test reads it
whole). To release: `scripts/release.sh <version>` (`--dry-run` first): it
refuses an empty "Unreleased", a change outside its kinds or a patch
version for a New line (a feature is a minor version), dates it,
sets the version everywhere, commits and pushes, waits for CI and pushes
the tag; run it again with the same version after an interruption. Don't
push anything else to main while it waits. The release workflow, the
Homebrew tap, the apt/dnf repository (dorhawk-software/packages) and the
AUR: **docs/engineering/releases.md**.

## Packaging and dependencies (decided with the user)

Rule: **where the platform has a package manager, depend on its packages;
where it doesn't, bundle, and own the updates.** Never bundle openconnect
or other system software in Linux packages. The .deb (built on 22.04 for
every Ubuntu and Debian), RPM, Arch, NixOS, AppArmor, SELinux, upgrades
that keep tunnels up, Ubuntu 22.04's limits, the engine checks:
**docs/engineering/packaging.md**. Not Flatpak or Snap (craked needs the
host's network).

## Other platforms: Windows and macOS

Windows first, then macOS (decided with the user, 2026-10-11); both built
and tested in CI. The phases, how each OS part works (tap-windows6, IP Helper,
NRPT and craked's DNS server, the service, the installer; utun, routes,
/etc/resolver, pf, the dynamic store, SMAppService, signing), what can't
work there without a WFP driver, and the open decisions:
**docs/engineering/platforms.md**. Rules from it that hold everywhere:
Windows draws its own window frames (never Crake's rounding there);
no Windows code signing yet (SignPath declined 2026-12-03); never revoke the
Apple certificates unless a key leaked.

## Someday: other platforms

Keep the split that makes them possible: decisions (host store, expiry,
policy, log, probing logic) stay portable; everything that touches the OS
stays behind small modules (`net`, `routing`, DNS, tray). The notes per
system: **docs/engineering/platforms.md**, "Someday: other platforms".

## Practices

The shared practices, a line per rule:
@.practices/rules.md
