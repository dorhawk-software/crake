#!/bin/sh
# Release Crake VERSION (docs/engineering/releases.md): CHANGELOG.md's "Unreleased"
# section becomes "## VERSION (today)", the version goes into Cargo.toml
# (and Cargo.lock), the Nix package and the PKGBUILD, that is committed
# and pushed to main, and once CI has passed on the commit the tag
# vVERSION is pushed: .github/workflows/release.yml takes it from there
# (builds, signs, publishes, the cask, packages.dorhawk.software).
# Interrupted while waiting for CI, or after pushing a fix CI asked for,
# run it again with the same VERSION: it waits for CI on main's latest
# commit and tags that one.
# The version is committed only on a commit CI has passed: a release
# commit pushed earlier cancels the run still going, so what's being
# released was never seen green on Windows and macOS (0.7.0, 2026-10-14).
#   scripts/release.sh VERSION            e.g. scripts/release.sh 0.3.0
#   scripts/release.sh --dry-run VERSION  the changes made here and shown;
#                                         nothing committed or pushed
set -eu
cd "$(dirname "$0")/.."
DRY=
if [ "${1:-}" = --dry-run ]; then
    DRY=1
    shift
fi
V=${1:?usage: scripts/release.sh [--dry-run] VERSION}
fail() {
    echo "release: $*" >&2
    exit 1
}
# "VERSION --dry-run" released for real once (2026-10-14): nothing else
# is taken after the version.
[ $# -eq 1 ] || fail "usage: scripts/release.sh [--dry-run] VERSION (--dry-run goes first)"
echo "$V" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$' || fail "$V isn't a version like 0.3.0"
git rev-parse -q --verify "refs/tags/v$V" >/dev/null && fail "v$V is tagged already"
[ "$(git branch --show-current)" = main ] || fail "not on main"
git fetch -q origin main
current=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)

if [ "$current" = "$V" ]; then
    [ -z "$DRY" ] || fail "the version is $V already: nothing to try"
    [ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ] || fail "push main first"
    echo "Crake $V is committed already: waiting for CI on main's latest commit."
else
    [ -z "$(git status --porcelain)" ] || fail "uncommitted changes"
    [ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ] || fail "main isn't the same as origin/main"
    # CI has passed on what's released, before the version is committed.
    head=$(git rev-parse HEAD)
    passed=$(gh run list --workflow ci.yml --commit "$head" --json status,conclusion \
        --jq '.[0] | "\(.status) \(.conclusion)"')
    [ "$passed" = "completed success" ] ||
        fail "CI hasn't passed on $head (${passed:-no run}): wait for it, or fix it, first"
    # What "Unreleased" says: the release's text. Refused when empty.
    notes=$(awk '/^## Unreleased/ { on = 1; next } on && /^## / { exit } on { print }' CHANGELOG.md)
    [ -n "$(printf '%s' "$notes" | tr -d '[:space:]')" ] ||
        fail "CHANGELOG.md has nothing under \"## Unreleased\": write what changed for users first"
    # Each change under its kind: the app's What's new shows them so
    # (design/proposals/whats-new.html, 4).
    outside=$(printf '%s\n' "$notes" | awk '
        /^### / { k = substr($0, 5); ok = (k == "New" || k == "Better" || k == "Changed" || k == "Fixed" || k == "Underneath"); next }
        /^- / && !ok { print }')
    [ -z "$outside" ] ||
        fail "CHANGELOG.md: a change under \"## Unreleased\" outside ### New, Better, Changed, Fixed or Underneath: $outside"
    # Something new is a minor version, never a patch (the user,
    # 2026-12-07: "this is a new feature so it should be released as
    # minor, not patch"; 0.21.6 was planned for a New line, 0.22.0 it is).
    if printf '%s\n' "$notes" | grep -q '^### New$' &&
        [ "${V%.*}" = "${current%.*}" ]; then
        minor=${current#*.}
        fail "\"## Unreleased\" has ### New: release it as a minor version, ${current%%.*}.$((${minor%.*} + 1)).0, not $V"
    fi
    # perl -pi, not sed -i: GNU's and BSD's (macOS') differ, and only
    # GNU's has 0,/re/ and \n in a replacement.
    TODAY=$(date +%F) CUR=$current V=$V
    export TODAY CUR V
    perl -pi -e 's/^## Unreleased$/## Unreleased\n\n## $ENV{V} ($ENV{TODAY})/' CHANGELOG.md
    # Only the first: the workspace's own version, not a dependency's.
    perl -pi -e '$done ||= s/^version = "\Q$ENV{CUR}\E"/version = "$ENV{V}"/' Cargo.toml
    perl -pi -e 's/^( *version = )"\Q$ENV{CUR}\E";/$1"$ENV{V}";/' packaging/nix/package.nix
    perl -pi -e 's/^pkgver=\Q$ENV{CUR}\E$/pkgver=$ENV{V}/' packaging/arch/PKGBUILD
    cargo metadata --format-version 1 >/dev/null
    # The release workflow's own check, before anything is pushed.
    scripts/release-notes.sh "$V" >/dev/null
    if [ -n "$DRY" ]; then
        git --no-pager diff --stat
        git --no-pager diff CHANGELOG.md
        echo "Dry run: the changes above are in the working tree; \"git checkout -- .\" takes them back."
        exit 0
    fi
    git add CHANGELOG.md Cargo.toml Cargo.lock packaging/nix/package.nix packaging/arch/PKGBUILD
    printf 'Crake %s\n\n%s\n' "$V" "$(printf '%s' "$notes" | sed -e '/./,$!d')" | git commit -q -F -
    git push -q origin main
    echo "Crake $V committed and pushed: waiting for CI."
fi

sha=$(git rev-parse HEAD)
# CI's run for the commit (it may take a moment to appear), then its end.
run=""
while [ -z "$run" ]; do
    run=$(gh run list --workflow ci.yml --commit "$sha" --json databaseId --jq '.[0].databaseId // empty')
    [ -n "$run" ] || sleep 15
done
echo "CI: https://github.com/dorhawk-software/crake/actions/runs/$run"
while [ "$(gh run view "$run" --json status --jq .status)" != completed ]; do
    sleep 60
done
if [ "$(gh run view "$run" --json conclusion --jq .conclusion)" != success ]; then
    gh run view "$run" --json jobs --jq '.jobs[] | select(.conclusion != "success") | "  \(.name): \(.conclusion)"' >&2
    fail "CI didn't pass on $sha (no tag was pushed): push a fix to main, then run this again"
fi
# The commit CI passed, whatever was committed here meanwhile.
git tag -a "v$V" -m "Crake $V" "$sha"
git push -q origin "v$V"
echo "v$V pushed: the release workflow publishes it."
echo "  https://github.com/dorhawk-software/crake/actions/workflows/release.yml"
