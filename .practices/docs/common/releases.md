# Releases

A release is one command, and it refuses until it is safe. It releases only
a commit that passed CI on main, takes its text from the changelog, sets
the version everywhere, and can be re-run after an interruption. The
release workflow checks all of it again. The shared release scripts arrive
in phase 2. Until then, the reference is Crake's `scripts/release.sh` and
`.github/workflows/release.yml`.

## Every version is semver

**What.** A version is MAJOR.MINOR.PATCH ([semver.org 2.0.0](https://semver.org/spec/v2.0.0.html)),
in every place it is written, in every kind of product: native, web,
mobile, a library, this kit.
- The tag is `vX.Y.Z`; another build of a released version is
  `vX.Y.Z+N` ([mobile/releases.md](../mobile/releases.md#another-build-of-the-same-version-n)).
- The changelog's heading, the release commit (`<Product> X.Y.Z`), the
  manifests (Cargo.toml, package.json, `MARKETING_VERSION`,
  `versionName`, `CFBundleShortVersionString`, pubspec.yaml) say X.Y.Z.
- So do the store's version record (App Store Connect, Google Play), the
  website and the about screen.
- Never "1.0", "1.0.0.1" or a date. A pre-release is written as semver
  writes it, `1.0.0-rc.1` (Python's `1.0.0rc1` is the same version to
  pip). Build metadata is only `+N`, a number: the build of a release.
- A major alias tag, `v1`, which GitHub Actions read, is a pointer the
  release moves, not a version. It is the one tag of one number.

**Why.** On 12 Dec 2026 App Store Connect named an iOS app's first
version "1.0" by itself. Its release pipeline made the app's record and
left it, while the app, its tags and its changelog said 0.1.0. A sister
app's first build was "1.0" too, from xcodegen's default in each
Info.plist. The owner: "we use semver everywhere, it should be 1.0.0".
Two forms of one version can't be compared, sorted or matched to a tag.

**Apply.**
- Write three numbers from the start: a new project is `0.1.0`, never
  `1.0` or `0.1`. A native placeholder the build overrides is `0.0.0`
  ([mobile/releases.md](../mobile/releases.md#the-version-comes-from-the-tag-native-files-are-never-edited)).
- Name the files that carry the product's own version in the
  `VERSION_FILES` setting of check-version; they must agree. Name the
  product in `VERSION_PRODUCT`, so "Acme 1.0" is read as a release.
- A version that isn't the product's (a vendored SDK's record) is left
  out with `VERSION_EXCLUDE`. One line is marked on it or the line above:
  `practices-allow version: <a reason of three words or more>`.
- `.practices/bin/check-version --list` shows every version the project
  writes, with where; adopt-practices fixes the two-part ones.
- A store fills in its own record: the release names it
  ([mobile/releases.md](../mobile/releases.md#the-stores-version-record-says-the-tags-version)).
- A tool's default is read, never trusted: Xcode, xcodegen and App Store
  Connect all start at "1.0".

**Check.** `check-version` reads every version the project writes:
Cargo.toml, pyproject.toml, package.json, plugin.json, Expo's app.json,
`MARKETING_VERSION` in an Xcode project or an .xcconfig, XcodeGen's
project.yml, any `*Info.plist`, Gradle's `versionName`, pubspec.yaml and
the changelog's headings. Each must be X.Y.Z, a pre-release as
`X.Y.Z-rc.1`, a build only as `+N`. The `VERSION_FILES` must agree.
It leaves out `VERSION_EXCLUDE` and a line marked `practices-allow
version:`. It runs in lint (claude-hook, CI) and on every commit.

A release commit is one whose changelog gains one version's section, or
whose subject is `VERSION_PRODUCT` and a version. The section may
replace Unreleased, or sit below a kept `## [Unreleased]`; it is newer
than every other heading. A changelog added whole, several sections at
once, a section backfilled below newer ones, or "## 0.1" rewritten as
"## 0.1.0" is no release. The
commit-msg hook refuses its subject unless it is `<Product> X.Y.Z`: the
product's name (`VERSION_PRODUCT`, or else capitalised words), then the
section's version. "Update Node 20" releases nothing and isn't read. A
merge, cherry-pick, revert or rebase brings a release made elsewhere,
and isn't judged. CI reads each pushed commit's own changelog diff
(`.practices/bin/ci`). The pre-push hook judges each tag by the name the remote gets.
One that starts with a digit, or v or V and a digit, must be `vX.Y.Z`,
`vX.Y.Z+N` or a major alias `vN`. A store's record is read by the
release, not by the kit.

## Only a green main is released

**What.** The release script refuses to start until CI on main's latest
commit has finished successfully: every job, every OS. Then it tags
exactly the commit CI passed, not whatever HEAD is by then.

**Why.** Two incidents.
- Crake's script tagged HEAD after waiting for CI. A commit made while it
  waited would have shipped untested
  ([1b4096b](https://github.com/dorhawk-software/crake/commit/1b4096b)).
- For 0.7.0, the release started about 15 minutes after a push. The
  version commit cancelled the CI run still going below it, and a new
  test then failed on Windows and macOS on the release commit itself
  ([f5a4efc](https://github.com/dorhawk-software/crake/commit/f5a4efc),
  asked for 2026-10-14).

Locally only Linux tests run. Windows and macOS tests exist only in CI.

**Apply.** Before releasing: `gh run list --workflow ci.yml --branch main
--limit 1` must show success. Don't push anything else to main while the
script waits; CI's cancel-in-progress would cancel the run it waits for.

**Check.** The script refuses otherwise. The release workflow's first job
runs `gh run list --workflow ci.yml --commit $SHA --status success` and
fails on an empty result.

## One command from Unreleased to the tag

**What.** `scripts/release.sh [--dry-run] X.Y.Z`:
1. requires a clean tree with main equal to origin/main;
2. refuses an empty Unreleased section, or a change outside the
   changelog's kinds;
3. dates the section and sets the version in every file that carries it;
4. commits `<Product> X.Y.Z` with the notes as its body, and pushes;
5. waits for CI on that commit, then pushes an annotated tag on it.

Run again with the same version after an interruption, and it picks up
where it stopped.

**Why.** Crake's 0.2.0 was bumped and tagged by hand, and the release
asked for a script
([a7186e1](https://github.com/dorhawk-software/crake/commit/a7186e1),
2026-10-13). `release.sh 0.7.0 --dry-run` once released for real, so
`--dry-run` must come first and anything after the version is refused.
GNU `sed -i` broke the script on macOS; it edits with `perl -pi` now
([eb13f5b](https://github.com/dorhawk-software/crake/commit/eb13f5b)).

**Apply.** Run `--dry-run` first and read the diff. Run the real release
in the background; it waits for CI. Phase 2 makes the script take its
product name, repository, CI workflow, branch and version files (path and
pattern pairs) from configuration.

**Check.** `git show --stat vX.Y.Z` touches only version files and
CHANGELOG.md. The workflow refuses a tag whose version files disagree.

## The workflow re-checks, then publishes in safe order

**What.** On a `v*` tag:
1. The `notes` job checks that a dated changelog section exists, that
   every version file agrees with the tag, and that the tagged SHA passed
   CI. It writes the notes and the download guide.
2. The package builds run in parallel.
3. `publish` writes SHA256SUMS and runs `gh release create --verify-tag`.
4. Then come the package managers' jobs and `tidy`, which deletes the
   run's artifacts once everything is out.

Optional secrets mean "skip with a message", never "fail".

**Why.** The first release built every package and published nothing: the
checksum step got folders instead of files
([aed1687](https://github.com/dorhawk-software/crake/commit/aed1687)). For
0.15.0, a post-publish job ran a script without a checkout. The release
was up, but the cask, the apt repository and the AUR were then done by
hand ([9867560](https://github.com/dorhawk-software/crake/commit/9867560)).
Rule: everything needed after publishing is produced before it.

**Apply.** Produce every text file in the first job and pass it on as an
artifact. Name artifacts per run attempt. Use `concurrency: release` with
`cancel-in-progress: false`.

**Check.** The rehearsal below.

## A rehearsal that publishes nothing

**What.** Running the release workflow by hand (`workflow_dispatch`)
builds and tests everything and publishes nothing.

**Why.** Otherwise a change to the release workflow is first exercised at
a real release, with users waiting. Crake added the rehearsal along with
the per-architecture macOS build that cut 22 of 24 minutes
([7f45835](https://github.com/dorhawk-software/crake/commit/7f45835)).

**Apply.** Gate every publishing step on `github.event_name == 'push'`.

**Check.** After any edit to release.yml, run the rehearsal before the
next release.

## Build numbers come from the CI run

**What.** A build number that a store or a package's metadata needs comes
from the release workflow's run, never from a file someone edits. It only
goes up.

**Why.** Stores refuse a build number that doesn't rise, and a
half-finished run (one store uploaded, the other failed) must not reuse a
number already spent. Obálka ships to TestFlight and Google Play from one
workflow.

**Apply.** Take the numbers in the first job and pass them to every
build.
- iOS: the build is the workflow's run number.
- Android: `versionCode` is run number × 100 + attempt.
- The run number counts per workflow file. Renaming or recreating
  `release.yml` restarts it, and the stores then refuse every build.
  Write that next to the workflow's name.

**Check.** Review: the stores' build list rises by one per release. No
script checks the workflow yet.

## Check the artefact before the store or registry sees it

**What.** Before an upload, a step checks the built artefact for what
must be inside it and what must not: optional native parts present, every
architecture there, nothing the store refuses. A failure stops the
upload.

**Why.** An Obálka Android release once shipped without its native
transfer library: the feature hid itself, as designed, so nothing failed.
Apple refuses bitcode, which one native toolchain embeds by default. A
Crake Windows build didn't start on a fresh Windows 11, which had no
`VCRUNTIME140.dll`
([rust/conventions.md](../rust/conventions.md#windows-the-c-runtime-linked-in)).

**Apply.** A script per kind of artefact; fail the job on any miss.
- iOS (`.ipa`, `.xcarchive`): `.practices/bin/check-ios-artefact` reads
  each bundle's device families and each binary's entitlements
  ([mobile/app-review.md](../mobile/app-review.md#every-binary-carries-the-entitlements-its-frameworks-need));
  `otool -l | grep __LLVM` finds bitcode.
- Android (`.aab`): look for the native module's symbols in each
  architecture.
- Windows (`.exe`): no `VCRUNTIME140` in the binary.

**Check.** Build once without the optional part: the check fails.
`check-ios-artefact` runs from claude-hook after the agent archives, and
before an upload the agent starts. Bitcode, Android, Windows and an
upload by CI or by hand aren't checked by the kit yet
([ROADMAP.md](../ROADMAP.md)).

## Slow external steps get honest timeouts

**What.** Waits on outside services have limits set from what was
measured. When a limit is hit, the step says which outcome it was: "not
finished yet" or "refused".

**Why.** Crake's first notarization ran out of its 30 minutes, because a
team's first submissions take hours
([1646ea7](https://github.com/dorhawk-software/crake/commit/1646ea7)). It
now waits up to two hours and prints Apple's log on a refusal.

**Apply.** Measure the step, then set the limit at a comfortable multiple.
Make the failure message distinguish slow from refused.

**Check.** The step's log on failure says which one it was.

## Dependencies: the platform's packages, or bundle and own the updates

**What.** Where a platform has a package manager, depend on its packages
(deb, rpm, Arch, Nix, Homebrew). Where it doesn't, bundle, and take
responsibility for following upstream security releases.

**Why.** Bundling system software into Linux packages means shipping old
copies with known holes. On Windows there is no package manager, so the
bundle is yours to keep current.

**Apply.** List the bundled components in the packaging docs, with where
each one's security announcements come from.

**Check.** In review of a packaging change: is anything bundled that the
platform's package manager provides?
