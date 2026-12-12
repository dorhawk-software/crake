#!/bin/sh
# Every third-party GitHub action is named by its full commit, the version
# as a comment: a tag or a branch can be moved to other code, which would
# then run in CI with what the job may reach. GitHub's own (actions/*) and
# dorhawk-software's are left out, and so is an action in this repository
# (./…). Dependabot moves the commits and their comments. Run by
# .practices/bin/lint (.practices/lint.d/actions-pinned).
#   scripts/check-actions-pinned.sh [folder]
set -eu
cd "$(dirname "$0")/.."
folder=${1:-.github}
files=$(find "$folder" -name '*.yml' -o -name '*.yaml')
if [ -z "$files" ]; then
  echo "no workflows under $folder: nothing was checked"
  exit 1
fi
# shellcheck disable=SC2086 # workflow names have no spaces
loose=$(awk '
  /^[[:space:]]*(-[[:space:]]+)?uses:/ {
    line = $0
    sub(/^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]*/, "", line)
    gsub(/["\047]/, "", line)
    split(line, part, /[[:space:]]+/)
    if (part[1] ~ /^(actions\/|dorhawk-software\/|\.\/)/) next
    if (part[1] ~ /@[0-9a-f]+$/ && length(part[1]) - index(part[1], "@") == 40 && part[2] == "#" && part[3] != "") next
    print "  " FILENAME ":" FNR ": " line
  }' $files)
[ -z "$loose" ] && exit 0
echo "Third-party actions not pinned to a commit:"
echo "$loose"
echo "Write the commit its tag points to, and the version: uses: owner/action@<40 hex digits> # v1.2.3"
echo "(gh api repos/owner/action/commits/v1.2.3 --jq .sha)"
exit 1
