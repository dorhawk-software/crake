# Releases and newer versions

Moved here from CLAUDE.md on 2026-10-21 (the user's rule on keeping CLAUDE.md small: detail lives in the documentation it belongs to; CLAUDE.md keeps the rule and a pointer). Nothing was dropped in the move; add to this file from now on.

## Releases (decided with the user, 2026-10-13)

`CHANGELOG.md`, written by hand for the people using Crake, in its copy
voice (not generated from commits, which are written for developers):
**every user-facing change adds a line under "Unreleased" in the same
commit.** Dependency updates too (asked by the user, 2026-10-19): a
merged Dependabot update, or one fixed by hand, gets a line saying what
was updated and what it means for the people using Crake, since a
security fix in a dependency warrants at least a hotfix release, and
release.sh refuses an "Unreleased" with nothing in it, and a change outside
its kinds: `### New`, `Better`, `Changed`, `Fixed`, `Underneath` (what Crake
is built on; a dependency's security fix is Fixed), the headings the app's
What's new shows (`whats_new/`, the changelog built in; a test reads it
whole). To release, `scripts/release.sh <version>` (asked for by the
user, 2026-10-13; `--dry-run` first shows the changes and pushes
nothing): it refuses an empty "Unreleased", and a patch version when
"Unreleased" has a `### New` line (a new feature is a minor version: the
user, 2026-12-07, when 0.21.6 was planned for the profile from an
address; until then nothing checked it), dates it
(`## <version> (<YYYY-MM-DD>)`), puts the version into Cargo.toml (and
Cargo.lock), packaging/nix/package.nix and packaging/arch/PKGBUILD,
commits "Crake <version>" and pushes, waits for CI on that commit and
pushes the tag `v<version>`. Interrupted, or after a fix CI asked for, run
it again with the same version: it waits on main's latest commit and tags
it. Don't push anything else to main while it waits (a push cancels the
CI run it's waiting for).
`.github/workflows/release.yml` refuses a tag without its section, with a
version that disagrees, or on a commit CI hasn't passed
(`scripts/release-notes.sh`); it builds the .deb and RPM, the Windows
installer (openconnect included, unsigned) and the macOS package (signed,
notarized, installed and removed on the runner) in release mode with the
same scripts CI uses, and publishes them with SHA256SUMS as the GitHub
release, its text the changelog's section. Then the Homebrew cask
(`packaging/macos/crake.rb.in`, the version and the package's checksum
filled in) is pushed to **dorhawk-software/homebrew-tap** (public, created
with the user's go-ahead 2026-10-13; `brew install --cask
dorhawk-software/tap/crake` installs Homebrew's openconnect with it) with
a write deploy key of that repository only (secret
HOMEBREW_TAP_DEPLOY_KEY; the organisation had deploy keys off, the user
switches them on). **The apt/dnf repository (built 2026-10-13; moved to its own
repository the same day, asked for by the user: no app should own what
the apps share):** `packages.dorhawk.software` is published by
**dorhawk-software/packages** (local: ~/Programming/Personal/dorhawk-packages):
the R2 bucket `dorhawk-packages` (the user's Cloudflare account; custom
domain, TLS 1.2 minimum, the r2.dev URL off; `/` serves index.html
through a URL rewrite rule on the dorhawk.software zone), its signing key
("dorhawk.software packages", B17A7118E97736C202AD5EAFF1D152DA1BBD1C97,
RSA 4096, signing only, no expiry; private half only in the user's
password manager and that repository's secret), the R2 token, the start
page and the scripts all live there, with `apps.json` listing the apps
(Crake for now). Its workflow fetches each app's latest release, tests
the repository in no-network containers with a throwaway key, signs the
RPMs, builds and signs the indexes, uploads them in order and installs
from the live site; it runs when an app's release asks
(`repository_dispatch` "release"), on a push, by hand, and hourly (stopping
at once when nothing is new). Crake's release only asks, in its
`packages` job, with the optional secret PACKAGES_DISPATCH_TOKEN (a
fine-grained token of the user's: Contents read/write on that repository
only; without it the hourly run finds the release). Crake's own release
RPM is no longer signed; the repository signs what it serves. The
README's "Installing" has the commands. **The AUR (2026-10-13):** the
release's `aur` job runs `scripts/aur-publish.sh <version>` (the PKGBUILD
with the version and the tag's source tarball's real checksum, its install
script and a .SRCINFO made in an Arch container, where makepkg checks the
checksum; pushed to ssh://aur@aur.archlinux.org/crake.git with the secret
AUR_SSH_KEY; `--dry-run` pushes nothing). Skipped while there's no secret:
AUR registration was closed that day (bot sign-ups); once the user has an
account with the key, publish the current release by hand with the
script, then releases keep it current. "Start at login" on macOS is
the app's own login agent, registered with SMAppService (from 0.7; a
LaunchAgent in ~/Library/LaunchAgents before).

**When GitHub has no runner (0.20.0, 2026-12-02).** The release's
Apple Silicon build waited 15 minutes and was cancelled: "The job was
not acquired by Runner of type hosted even after multiple attempts",
with GitHub's notice that macOS arm64 runners were short. The jobs that
publish need every build, so nothing went out, and the tag was right.
`gh run rerun <the release run> --failed` runs that build again, then
the jobs after it, on the same tag. Don't move or push the tag again,
and don't run release.sh again: the version commit is already on main.

**When packages.dorhawk.software stays on the old version (0.22.5,
2026-12-14).** GitHub had switched off dorhawk-software/packages'
Publish workflow (`disabled_inactivity`): it does that to a scheduled
workflow after 60 days without activity in its repository, and the
release's ask then starts nothing, while its `packages` job is green.
`gh workflow list --all -R dorhawk-software/packages` shows it;
`gh workflow enable publish.yml` and `gh workflow run publish.yml` there
(the user's yes first), then look at versions.json. After every release,
look at versions.json before saying it's out.

## A newer Crake (built 2026-10-14; design/proposals/new-version.html)
`versions.rs`. (1) craked's D-Bus `Version` is newer than the app (a
package updated it; the app reads it when it connects, and on the system
bus it watches craked's name change owner (`client::owner_changes`) and
reads everything again: until 2026-10-15 a craked restarted by the
package went unnoticed, since the bus connection stays up, and the notice
never came; the tests' private socket drops, so they hadn't seen it):
the panel says "Crake was updated to X. Restart it to
finish."; Restart starts the new binary (Linux: the path without
" (deleted)") with `CRAKE_RESTARTING`, which waits up to 10 s for the old
one's single-instance socket or pipe to go (`single::taken`), and quits.
(2) Where nothing else updates Crake (`updated_elsewhere`: not the
dorhawk apt/dnf repository, pacman, the Nix store, Homebrew's cask),
once a day (looked at hourly, the time in app.json) the app asks
https://packages.dorhawk.software/versions.json with the system's curl and
says "Crake X is out. You have Y." with Download (the release page) and
Not now (`version:X`, so the next version is said again). On by default
(decided by the user: "automatic updates are amazing"); Settings → General
"Tell me when there's a new version" switches it off and is only shown
where it applies.

### A notification, and Crake installs it (asked for by the user, 2026-12-03)

The user: "new version available system pop up, so users are prompted
and informed whether they want to download and install the new version"
(open then: how often). The panel's notice is seen only by someone who
opens the panel. Decided the same day, in two questions:
- **How often:** "Once, then a week later": a system notification when
  the version is found, one reminder a week later if it's still not
  installed, then only the panel's notice. Not now, on either, stops it
  for that version (the panel's notice too, as today). Never while a
  sign-in or a tunnel's connection is under way.
- **The button:** "Crake downloads and opens it" on Mac and Windows
  installs nothing else updates: "Download and install" fetches this
  computer's installer, checks it against the release's SHA256SUMS and
  opens it; the system installer asks for the admin password. On the Mac
  its postinstall quits the old Crake and opens the new one; on Windows
  the installer closes Crake and its last page offers to run it; the
  tunnels are handed over on both. A .deb or .rpm installed from a file
  keeps opening the release page.
The proposal (design/proposals/update-notification.html, reviewed
mock by mock) asked four questions; the user chose each recommendation
on 2026-12-04:
- **The Mac (A):** words only, as Crake's Mac notifications are; a click
  opens the panel at its notice (notify-rust 4.19 reports the click; Crake
  doesn't listen for it yet).
- **The download (C):** "Download and install", pressed in a notification
  or the panel, opens the panel at its notice: the dashed bird,
  "Downloading Crake X…", "14 of 38 MB", "Stop downloading".
- **The installer (G):** waits for a press. "Crake X is ready to
  install." in the panel and a notification, "Install now" / "Not now";
  asked again because the 3 December "opens it" could bring Windows'
  User Account Control up minutes later, over a call. While a tunnel
  connects or signs in, only the installer waits ("It waits until ACME
  has connected"). The installer's notice goes back to "ready to
  install" if it closes without installing.
- **The switch (E):** "Tell me when there's a new version" alone governs
  these notifications; "Say nothing" stays about hosts.
Built with it: an app ID for Crake's Windows notifications (today they
say "Windows PowerShell"); the upgrade's "Open Crake" ticked on
Windows; the Mac download marked as downloaded, so its notarization is
checked; the bird before "Restart to finish" and What's new; the Settings
row saying Crake downloads from GitHub.

Built so far (2026-12-05), in `crake/src/update/`: when it's said
(`told::next`: found, a last reminder a week later, then never; kept
in prefs as `told`; `told::may_tell`: newer, not Not now'd, the
switch on), held back while a tunnel connects or signs in (`busy`: a
link tunnel waiting for its person or its machine doesn't count, it
may wait for days; looked at again a minute later), and the
notifications' words and buttons per system (`told::words`,
`notify::new_version`): Windows "Download and install", Linux "Open
its page", the Mac words only, a click opening the panel.

Then the rest (the same day): the panel's notice in DESIGN.md's shape
with the bird before it (`update::step` says each step's words and
buttons; `panel/version.rs` draws them; the dashed bird goes round
while it downloads, `update::bird`), Restart and What's new with the
bird too; the download (`update::flow`, `update::download`): curl into
Crake's cache (~/Library/Caches/software.dorhawk.Crake/updates, or
%LOCALAPPDATA%\Crake\updates; emptied at start, before a download
and on Not now), its size from the server's Content-Length, its
progress read from the file every 250 ms, Stop downloading, then the
SHA-256 against the release's SHA256SUMS (ring); "Install now"
(`update::install`) opens the installer and waits for it: on a Mac
`open -W` after marking the file as downloaded (the quarantine mark,
so Gatekeeper checks its notarization), on Windows `Start-Process
-Wait` with /OPENCRAKE, which ticks the finish page's "Open Crake"
(crake.nsi, FinishShow). It closes without installing: "ready to
install" again. G's notification once it's ready, unless a tunnel is
connecting. The Settings row says GitHub sees a download. Demo:
`CRAKE_DEMO=1 CRAKE_SHOW=version:<out|downloading|failed|broken|ready|waits|open>`.
Windows' app ID (the same day): `software.dorhawk.Crake`, registered
for the user under HKCU\Software\Classes\AppUserModelId (its name
and crake.ico; `sys/windows/app_id.rs`) the first time Crake notifies,
removed by the uninstaller; one it couldn't register stays PowerShell's
(an ID with no name would show as itself). Proven on CI's Windows
runner: the name and icon written where Windows looks for an unpackaged
app's, and Windows taking notifications under Crake's ID. Found there
too: Windows keeps a notification under an ID nobody registered (the
first try assumed it dropped them). Not yet: the name and bird seen on
a real Windows; the marked .pkg and the installer's wait tried on a
real Mac. Compared with the proposal's
mocks by screenshot (2026-12-05, a Mac, light and dark, every step):
the same but for the trouble badge, which the notice now rings in its
own colour as the mock does (`notice-ring.svg` and the mock's wider
mark); `CRAKE_MOTION=off` captures a demo panel that never redraws
unfocused.
