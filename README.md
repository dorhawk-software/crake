<p align="center">
  <img src="docs/media/banner.png" alt="Crake: your VPN, only where it's needed. A VPN client for Linux, with Windows and macOS in preview, that learns which hosts only answer from inside, and stays out of the way everywhere else." width="760" />
</p>

<p align="center">
  <a href="#how-it-looks"><strong>How it looks</strong></a> &middot;
  <a href="#what-it-does"><strong>What it does</strong></a> &middot;
  <a href="#privacy"><strong>Privacy</strong></a> &middot;
  <a href="#status"><strong>Status</strong></a> &middot;
  <a href="#building-and-trying-it"><strong>Development</strong></a> &middot;
  <a href="https://dorhawk.software/crake/"><strong>Website</strong></a>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-GPL--3.0-0F766E?style=flat-square" alt="Licence GPL-3.0" /></a>
  <a href="#building-and-trying-it"><img src="https://img.shields.io/badge/platform-Linux%20%C2%B7%20Ubuntu%20%C2%B7%20Debian%20%C2%B7%20Fedora%20%C2%B7%20Arch%20%C2%B7%20NixOS%20%C2%B7%20Windows%20%C2%B7%20macOS%20%28preview%29-115E59?style=flat-square" alt="Platform: Linux, Ubuntu, Debian, Fedora, Arch and NixOS; Windows and macOS in preview" /></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-2024%20%C2%B7%20GPUI-0F766E?style=flat-square" alt="Rust 2024 and GPUI" /></a>
  <a href="https://github.com/dorhawk-software/crake/releases/latest"><img src="https://img.shields.io/github/v/release/dorhawk-software/crake?style=flat-square&label=release&color=5A5F64" alt="Latest release" /></a>
  <a href="#built-with-ai"><img src="https://img.shields.io/badge/built%20with-Claude-5A5F64?style=flat-square" alt="Built with Claude" /></a>
</p>

<br/>

# Your VPN, only where it's needed.

A VPN client for Linux, with Windows and macOS in preview. It connects to your company VPNs, sends nothing through them until a host
only answers from inside, and then routes just that host and tells you why, in one sentence.

**Company VPNs either take all your traffic, or only the networks someone wrote into a list years
ago. Neither knows what you actually open.**

<p align="center">
  <a href="https://youtu.be/VRwNp1UAEfM"><img src="docs/media/video.jpg" alt="Crake in ninety seconds: a narrated video on YouTube. Watch where everything goes. Most of it, straight out." width="760" /></a>
</p>

|        | Step                 | How                                                                                       |
| ------ | -------------------- | ----------------------------------------------------------------------------------------- |
| **01** | Switch a tunnel on   | Sign in with your browser, a password and one-time code, or a certificate in your keyring. |
| **02** | Work as usual        | Nothing goes through the tunnel yet. A host that only answers from inside gets routed, and only that host. |
| **03** | Read why             | "Sent git.acme.internal through ACME. It didn't answer directly. Through ACME it answered in 38 ms." Undo is one click. |

<br/>

<div align="center">
<table>
  <tr>
    <td align="center"><strong>Speaks</strong></td>
    <td align="center"><sub>Cisco AnyConnect<br/>ocserv</sub></td>
    <td align="center"><sub>Palo Alto<br/>GlobalProtect<br/><em>beta</em></sub></td>
    <td align="center"><sub>Ivanti Connect Secure<br/>(Pulse)<br/><em>beta</em></sub></td>
    <td align="center"><sub>Juniper<br/>Network Connect<br/><em>beta</em></sub></td>
    <td align="center"><sub>Fortinet<br/>SSL VPN<br/><em>beta</em></sub></td>
    <td align="center"><sub>F5<br/>BIG-IP<br/><em>beta</em></sub></td>
    <td align="center"><sub>Array<br/>Networks<br/><em>beta</em></sub></td>
    <td align="center"><sub>OpenVPN<br/>.ovpn profiles</sub></td>
  </tr>
</table>

<em>Every protocol openconnect speaks, plus OpenVPN, which Crake runs itself from your .ovpn file.
Beta: openconnect speaks it, but Crake hasn't been used against a real gateway of that kind yet.</em>

</div>

<br/>

## Crake is for you if

- ✅ you're connected to **more than one company VPN**, for an employer, a client, a home lab
- ✅ you don't want **everything you do** going through someone else's network
- ✅ your company's split-tunnel list is **out of date**, and you find out when something doesn't open
- ✅ you'd like to know **why** a host goes through a tunnel, and **undo** it when it shouldn't
- ✅ your IT wants **rules it can rely on**, and you want to see them in plain words
- ✅ you use **Linux** on your work machine

<br/>

## How it looks

<div align="center">

| The panel | The log | Tunnel detail |
|:---:|:---:|:---:|
| <img src="docs/screenshots/panel-light.webp" width="230"> | <img src="docs/screenshots/log-light.webp" width="300"> | <img src="docs/screenshots/detail-light.webp" width="300"> |
| Drops from the tray. The last hour, what Crake did with Undo, your tunnels with their rules. | Every decision as a sentence, with its reason, on a day chart that zooms. | Who decides, today's traffic through it, its hosts: learned, pinned, from the gateway. |

| Tunnels | New tunnel | Sign-in |
|:---:|:---:|:---:|
| <img src="docs/screenshots/tunnels-light.webp" width="300"> | <img src="docs/screenshots/newtunnel-light.webp" width="260"> | <img src="docs/screenshots/signin-light.webp" width="260"> |
| In the order traffic tries them, drag to change it. A full tunnel waits underneath. | Type the gateway: Crake asks it what it speaks and which groups it offers. | The gateway's questions in plain words. Browser sign-in for SSO; a certificate's password from the keyring. |

| Traffic | Managed by IT | Is it safe? |
|:---:|:---:|:---:|
| <img src="docs/screenshots/traffic-light.webp" width="260"> | <img src="docs/screenshots/managed-light.webp" width="300"> | <img src="docs/screenshots/safe-light.webp" width="300"> |
| Where everything goes right now: each tunnel and direct, the busiest places, packets on every path. | Tunnels your IT set up, and what they allow, in plain words. You switch them on and off; they stay as IT made them. | Four plain answers in Settings → About: what leaves this computer, whether Crake can break your internet, what your company sees, who can change what. |

<br/>

**Light and dark, following your desktop.**

<img src="docs/screenshots/panel-light.webp" width="230"> <img src="docs/screenshots/panel-dark.webp" width="230">

<sub>Every name, host and address in the screenshots is made up (<code>crates/crake/src/model/demo.rs</code>). Run <code>CRAKE_DEMO=1 ./target/debug/crake</code> to see them yourself.</sub>

</div>

<br/>

## What it does

<table>
<tr>
<td align="center" width="33%">
<h3>📇 Learns from DNS</h3>
A name only the company's DNS knows is routed <strong>before the first packet</strong>. Names public DNS has never heard of are asked of your tunnels too.
</td>
<td align="center" width="33%">
<h3>🔁 Learns from silence</h3>
A host that doesn't answer directly is tried through each tunnel. The one that answers gets it, and you get a sentence saying so.
</td>
<td align="center" width="33%">
<h3>↩️ Undo, always</h3>
Every decision can be undone where it's shown. Sent direct, it stays direct until you say otherwise.
</td>
</tr>
<tr>
<td align="center">
<h3>🧭 Several tunnels at once</h3>
In the order you set. When two answer for the same host, Crake asks you, takes the faster, or keeps to the order.
</td>
<td align="center">
<h3>🏢 Rules from IT</h3>
A managed profile says what a tunnel may learn, or asks for a full tunnel. Crake shows it in plain words and nobody can widen it.
</td>
<td align="center">
<h3>🔒 Public name, private address</h3>
When a company serves its own staff a different address for a public name, Crake asks the company's DNS and routes the private one.
</td>
</tr>
<tr>
<td align="center">
<h3>📶 Networks that block UDP</h3>
Crake notices, falls back to TCP on the same session, and remembers the network for next time.
</td>
<td align="center">
<h3>🔑 Keyring, not files</h3>
Passwords and certificates live in your system's keyring (GNOME keyring, Credential Manager, the Keychain). Import a certificate once, then delete the file.
</td>
<td align="center">
<h3>🧾 Copy for helpdesk</h3>
What happened today in plain text, with names and addresses left out if you like, ready to paste into a ticket. For someone helping you, Settings → Diagnostics saves a fuller report.
</td>
</tr>
<tr>
<td align="center">
<h3>📈 Traffic, live</h3>
Each tunnel and the direct way out, the busiest places each one reaches, and packets ticking along every path.
</td>
<td align="center">
<h3>🌐 Public sites stay direct</h3>
One lost packet isn't the company's: a public site is tried directly again before anything goes through a tunnel.
</td>
<td align="center">
<h3>📄 OpenVPN from your .ovpn file</h3>
Import it beside Gateway: Crake picks OpenVPN, takes the gateway and a name from the file, and runs it itself.
</td>
</tr>
</table>

<br/>

## What Crake solves

| Problem | What Crake does about it |
| --- | --- |
| ❌ A full tunnel sends your video calls, updates and personal browsing through the company, slowly. | ✅ Nothing goes through a tunnel until a host needs it. Everything else takes the usual way. |
| ❌ The split-tunnel list is years old. A new internal service doesn't open, and nobody knows why. | ✅ Crake learns the host the first time it only answers from inside, and logs the reason. |
| ❌ Two company VPNs up at once fight over routes and DNS. | ✅ Each host goes through the one tunnel that answers for it, in an order you choose. |
| ❌ With a VPN off, your laptop asks the public internet about the company's internal names. | ✅ "Keep internal names private": with its tunnel off, a company name fails at once, quietly. |
| ❌ Something broke, and the helpdesk asks what your VPN did. | ✅ Every decision is a sentence with a reason and a time, and one button copies the day as text. |

<br/>

## Privacy

Crake sits between you and your network. It's built accordingly.

|                                  |                                                                                                   |
| -------------------------------- | ------------------------------------------------------------------------------------------------- |
| **Nothing leaves your machine.** | No account, no server, no telemetry. Ever. Every decision is made on your computer.               |
| **The log stays here.**          | Kept by Crake's service, readable by it alone, 30 days by default or only in memory. Clearing it takes one click. |
| **Secrets in your keyring.**     | Passwords and certificates go to your system's keyring, never to Crake's own files.                |
| **Internal names stay internal.**| With a tunnel off, its company's names aren't asked of public DNS.                                 |
| **Sharing can be anonymous.**    | One switch, "Hide names and addresses when sharing", leaves them out of helpdesk copies and reports. A report is saved on your computer for you to read first; Crake sends it nowhere. |

<br/>

## Nothing to clean up

Switch it off, and your computer is as it was. Crake keeps to its own corner of the system and takes
it with it when it goes.

| What Crake uses | What it never touches |
| --- | --- |
| Its own firewall table, `inet crake`, marking only the hosts it learned | Your default route |
| Its own routing tables, one per tunnel | `/etc/resolv.conf` |
| Each tunnel's DNS, per link in systemd-resolved, gone with the tunnel | NetworkManager's connections and your firewall rules |
| The tunnel device openconnect or OpenVPN creates, there only while it's on | Kernel modules and drivers |

**Stop Crake, and all of it goes.** A tunnel switched off takes its routes and DNS with it; stopping
Crake removes its table, rules and links. The namespace tests check that nothing of Crake's is left.

<br/>

## What Crake isn't

|                                       |                                                                                            |
| ------------------------------------- | ------------------------------------------------------------------------------------------ |
| **Not a VPN service.**                | It doesn't sell you a tunnel or an exit country. It connects to the VPNs you already have. |
| **Not a reimplementation.**           | The protocols are openconnect's and OpenVPN's. Crake's part is the routing.                |
| **Not a way around your company.**    | It doesn't fake a compliance check or hide what it does. A managed rule is kept, and shown. |
| **Not an official client.**           | It isn't made by Cisco, Palo Alto, Ivanti, Fortinet, F5, Array or OpenVPN Inc.             |

<br/>

## Technology

| | |
|---|---|
| **Daemon** | `craked`: Rust, tokio; runs openconnect or openvpn per tunnel |
| **Routing** | nftables sets with per-element timeouts, fwmark policy routing, a table per tunnel |
| **DNS** | systemd-resolved per link, answers held in NFQUEUE until their route is in |
| **Probing** | conntrack events, `SO_BINDTODEVICE` probes through each tunnel |
| **App** | `crake`: Rust, GPUI, StatusNotifierItem tray, Secret Service keyring |
| **Between them** | D-Bus on the system bus, polkit for what changes routing |

<br/>

## Installing

**Ubuntu 22.04 and newer, Debian 12 and 13:** from Crake's own signed repository, so updates come
with the rest of the system's.

```sh
sudo install -d /etc/apt/keyrings
curl -fsSL https://packages.dorhawk.software/key.asc | sudo tee /etc/apt/keyrings/dorhawk.asc >/dev/null
curl -fsSL https://packages.dorhawk.software/apt/dorhawk.sources | sudo tee /etc/apt/sources.list.d/dorhawk.sources >/dev/null
sudo apt update && sudo apt install crake
```

**Fedora 43 and newer:**

```sh
sudo dnf config-manager addrepo --from-repofile=https://packages.dorhawk.software/rpm/dorhawk.repo
sudo dnf install crake
```

The repository is signed with the key `B17A 7118 E977 36C2 02AD 5EAF F1D1 52DA 1BBD 1C97`
(dorhawk.software packages).

**macOS on Apple Silicon and Intel (preview):** `brew install --cask dorhawk-software/tap/crake`, which brings
openconnect and OpenVPN along. The installer is signed and notarized. Crake opens when it's installed and asks you to switch its
service on once: in System Settings, under Login Items & Extensions, where it's listed as Crake.

**Windows 11 (preview):** the installer from [Releases](https://github.com/dorhawk-software/crake/releases),
openconnect and OpenVPN included: `crake-setup-<version>.exe` for Intel and AMD processors,
`crake-setup-<version>-arm64.exe` for Windows on ARM. It isn't code-signed yet, so Windows asks before running it
(see the [code signing policy](#code-signing-policy)).

**Arch Linux:** the PKGBUILD in `packaging/arch` (the AUR is coming).

**NixOS:** the flake's module.

```nix
# flake.nix
{
  inputs.crake.url = "github:dorhawk-software/crake";
  outputs = { nixpkgs, crake, ... }: {
    nixosConfigurations.laptop = nixpkgs.lib.nixosSystem {
      modules = [
        ./configuration.nix
        crake.nixosModules.default
        { services.crake.enable = true; }
      ];
    };
  };
}
```

<br/>

## Building and trying it

Nothing needs installing: it runs from `target/`.

```bash
cargo build
CRAKE_DEMO=1 ./target/debug/crake            # the app with made-up data, no daemon needed

sudo ./target/debug/craked --config <yours>.toml --dev
./target/debug/crake                          # the app, talking to that daemon
```

On NixOS, from the flake:

```nix
# flake.nix: inputs.crake.url = "github:dorhawk-software/crake";
# and in the system's modules:
crake.nixosModules.default
{ services.crake.enable = true; }
# IPsec (IKEv2) tunnels too, with strongSwan:
{ services.crake.ipsec = true; }
```

Tests and checks:

```bash
cargo test                                    # unit, lifecycle, D-Bus and headless window tests
scripts/e2e-test.sh                           # the app and craked end to end, the journey suite included
scripts/netns-test.sh                         # real nftables and routing, in a throwaway container
.practices/bin/lint                           # rustfmt, clippy, cargo-deny, cargo-machete, private names, sizes, magic numbers, unsafe only in crake-os
.practices/bin/check-coverage                 # each crate's tested share of lines stays above its floor
scripts/build-deb.sh                          # the .deb, built in an Ubuntu 22.04 container
scripts/build-rpm.sh                          # the RPM for Fedora, from the same files
scripts/build-arch.sh                         # the Arch package, from source in an Arch container
scripts/nix-test.sh                           # the Nix build and a NixOS VM test of the module
scripts/deb-test.sh [release...]              # install and use it in containers: 22.04 … debian:12 … fedora:44
scripts/vm-test.sh [release]                  # the same in a throwaway VM: AppArmor (Ubuntu) or SELinux (fedora:44) enforcing
```

- **Needs:** openconnect, or openvpn for .ovpn profiles; nftables, iproute2, systemd-resolved, and a
  tray: GNOME with the AppIndicator extension, or KDE (without one, Crake says what would bring the
  bird back). OpenVPN 3 only for tunnels that stay on it.
- **Config:** `packaging/craked.toml.example`.
- **The design:** `design/DESIGN.md` and the approved screens in `design/screens/`, open in a browser.

<br/>

## Quality

**Every warning is an error.** Clippy with all lints denied, `cargo-deny` (known vulnerabilities,
licences, sources), `cargo-machete` (unused dependencies) and a check that nothing customer-specific
is ever committed all have to pass; a failure stops the build. No source file is over 700 lines (1000
for an integration test), no function over 200, and a number without a name fails the build. All
unsafe code sits in one crate, `crake-os`, behind safe functions; every other crate forbids it. Each
crate's tested share of lines stays above its floor, and floors only rise.

**The journey runs everywhere Crake ships.** A day in the real app against a real craked, on every
Linux distribution, Windows and macOS, after every change. On macOS and Windows, CI connects to real
AnyConnect and OpenVPN gateways, and checks sign-in against openconnect's own test servers for
Fortinet, GlobalProtect, F5 and Pulse.

Routing is tested where it can't lie: the namespace tests run real nftables and policy routing in a
disposable container, with a fake gateway that drops packets not from the tunnel, the way a real one
does. Several tests guard decisions rather than behaviour: that an answer is never released before
its route is in, that a full tunnel never takes the local network, that a stuck connection is
forgotten so the app's next try goes through.

<br/>

## Status

**In daily use, and released: the [release notes](https://github.com/dorhawk-software/crake/releases) say what each version changed.**

- ✅ Per-host learning from DNS and from probing, with undo
- ✅ Several tunnels side by side, try order, when two answer
- ✅ Managed profiles and full tunnels, policy shown in plain words
- ✅ Public name, private address (split-horizon DNS)
- ✅ Internal names kept private while a tunnel is off
- ✅ Gateways that only admit Cisco's client, said openly
- ✅ OpenVPN, run by Crake itself from your .ovpn file, on Linux, Windows and macOS; OpenVPN 3
  tunnels move to it
- ✅ A report for whoever helps you: Settings → Diagnostics, or `crake report` in a terminal;
  passwords, sign-ins and keys are never in it, and Crake sends it nowhere
- ✅ Traffic: a live view of what goes direct and what goes through each tunnel
- ✅ Tray, panel, log, settings, new tunnel, sign-in, tunnel detail; light and dark; usable from
  the keyboard
- ✅ A desktop that shows no tray icons: said so, with the extension switched on in one click
  where it can be
- ✅ Networks that block UDP: noticed, run over TCP on the same session, and remembered for next
  time — tested on a real network that blocks it
- 🟡 GlobalProtect, Ivanti/Pulse, Juniper, Fortinet, F5 and Array: spoken through openconnect,
  marked Beta in the app until each has been used against a real gateway
- ✅ Tunnels that can't be up together: refused with the reason, before they half-work
- ✅ A tunnel's DNS that stops answering: said so, known names keep working
- ✅ One `.deb` for Ubuntu 26.04, 24.04 and 22.04 (password or certificate sign-in there: its
  openconnect is too old for the browser) and Debian 13 and 12, each installed and tested;
  a systemd service, polkit, an AppArmor profile; upgrades keep tunnels signed in
- ✅ An RPM for Fedora 45, 44 and 43, the same binaries, tested the same way (and in a VM with
  SELinux enforcing)
- ✅ An Arch package (PKGBUILD for the AUR), tested the same way
- ✅ NixOS: a flake with the package and a module (`services.crake.enable`), tested in NixOS VMs
- ✅ IPv6 alongside IPv4: learned, routed, kept from going around a full tunnel
- 🟡 Windows 11: an installer with openconnect and OpenVPN included, tested in a VM and on GitHub's
  Windows runners against real AnyConnect and OpenVPN gateways (not code-signed yet: applied for)
- 🟡 macOS on Apple Silicon and Intel: a signed and notarized installer; the journey and real
  AnyConnect and OpenVPN gateways on GitHub's Macs, and in use on a colleague's Mac

<br/>

## Built with AI

Crake was written largely by an AI, [Claude](https://claude.ai) by Anthropic. It's said here plainly:
without that help it wouldn't exist yet, and there's no reason to hide it.

What that means in practice:

- **A person decides what gets built and what ships.** The plan, the decisions and what isn't done
  yet are written down in [`CLAUDE.md`](CLAUDE.md) and [`design/DESIGN.md`](design/DESIGN.md).
- **Nothing ships because it looks finished.** Tests, the lint gate, real routing in a namespace, and
  use against real company gateways every day.
- **Decisions are written down, not just made.** Comments explain why, especially where something
  looks like needless complication: why a DNS answer is held until its route is in, why Crake never
  scans a network, why a tick in a chart keeps clear of the bars.

A bug in Crake is on the people who released it. AI helping doesn't excuse it, and isn't used as an
excuse here.

<br/>

## Support

Crake is and will stay free and open source. If it saved you a helpdesk ticket and you'd like to say
thanks, you can [buy the developers a coffee](https://buymeacoffee.com/software.dorhawk). Nothing gets
unlocked; it's a thank-you, not a subscription.

<br/>

## Code signing policy

The Windows installers will be signed through SignPath Foundation once it accepts Crake; until then
they're unsigned.

- Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).
- Each release is built by [GitHub Actions](https://github.com/dorhawk-software/crake/actions/workflows/release.yml)
  from this repository, and signed only once approved by hand.
- Committers, reviewers and approvers: [ondrej-simon](https://github.com/ondrej-simon).
- Privacy: what Crake keeps and what it sends is under [Privacy](#privacy), above. The openconnect and
  OpenVPN it brings along talk only to the gateways you set up.
- What the installer holds, file by file: [docs/engineering/windows-inventory.md](docs/engineering/windows-inventory.md).

<br/>

## Licence

[GPL-3.0-or-later](LICENSE). Crake is an independent client. It isn't made by, or affiliated with,
any VPN vendor, and it connects only to gateways you're allowed to use.

<br/>

---

<p align="center">
  <sub>Named after the corncrake, <em>Crex crex</em>: a meadow bird heard far more often than seen.
  Part of <a href="https://dorhawk.software">dorhawk.software</a>.</sub>
</p>
