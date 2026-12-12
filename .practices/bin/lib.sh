# shellcheck shell=bash disable=SC2034 # (settings read by the scripts that source this)
# Sourced by every script in .practices/bin: finds the project's root,
# loads its settings (.practices/config) over the defaults below, and
# gives the helpers the checks share.
#
# Written for bash 3.2 (macOS' /bin/bash) and BSD tools as much as GNU
# ones: no mapfile, no associative arrays, no GNU-only flags. A check that
# can't do its work fails; it never reports "clean" (in Crake until
# 2026-10-26, a privacy check let every commit through on macOS that way).

set -uo pipefail

PRACTICES_BIN=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# The project is the repository this kit sits in (.practices/bin), not
# the one the caller happens to be in. In a git hook, git sets GIT_DIR and
# runs the hook at the top of the tree being committed, which may be a
# linked worktree whose hooks are the main tree's (core.hooksPath): there,
# `git -C .practices/bin rev-parse --show-toplevel` answers .practices/bin
# itself, and every check ran from the wrong folder (Scops, 2026-11-22).
if [ -n "${GIT_DIR:-}" ]; then
    ROOT=$(git rev-parse --show-toplevel 2>/dev/null) || { echo "practices: run this inside the project's git repository" >&2; exit 2; }
elif ! ROOT=$(git -C "$PRACTICES_BIN" rev-parse --show-toplevel 2>/dev/null); then
    echo "practices: run this inside the project's git repository" >&2
    exit 2
fi
cd "$ROOT" || exit 2

# Defaults. A project overrides any of them in .practices/config (shell
# KEY=value lines, sourced here).

# Git pathspecs (space separated) left out of every check: vendored code
# isn't the project's to fix.
EXCLUDE=':!vendor'
# Lines of code per source file, and per test file, in every language
# size_files reads (check-size says which files are tests). A Rust file's
# inline #[cfg(test)] module isn't counted.
SIZE_CODE=700
SIZE_TESTS=1000
# Folders where code may step past its compiler's checks (check-unsafe:
# Rust's unsafe, Swift's force unwraps and unsafe memory, Kotlin's !!, a
# @ts- comment), space separated; empty: nowhere. And the ratchet of the
# escapes there were when the check came in (check-unsafe --write-baseline).
UNSAFE_ALLOWED=''
UNSAFE_BASELINE='.practices/unsafe-baseline'
# The git-ignored list of names that must never be committed (clients,
# their hosts and addresses), one PCRE pattern per line. "none" says the
# project has no such names: the check then passes on purpose.
PRIVATE_TERMS=dev/private-terms
# Each disk the builds write to keeps at least this many GB free (or a third
# of the disk, where that is less: disk-guard).
DISK_FLOOR_GB=300
# Files (a regex on paths relative to the root) left out of the coverage
# share: test harness code that only runs outside `cargo test`.
COVERAGE_EXCLUDE=''
# check-coverage for JavaScript and TypeScript: a command that writes
# coverage-summary.json into $COVERAGE_DIR, when the test script runs neither
# Jest nor Vitest. For Swift: the .xcresult of the project's last test run.
COVERAGE_JS=''
COVERAGE_XCRESULT=''
# Files (a regex on paths from the root) the size limit skips: generated
# code nobody edits by hand.
SIZE_EXCLUDE=''
# A JavaScript/TypeScript project (a package.json at the root): the npm
# scripts the lint gate runs after `tsc --noEmit`, and the one the
# pre-commit hook runs when JS/TS files are committed (empty: none).
NPM_CHECKS='lint'
NPM_TEST='test'
# The UI gate (check-ui): the HTML design boards it renders (git
# pathspecs; git-ignored ones too: leave a folder out with an exclude),
# the widths (px) and themes it renders each at, what counts
# as a separate target and as a state class, and Chrome's path (empty:
# found in the usual places).
UI_BOARDS=':(glob)design/**/*.html'
UI_WIDTHS='1100 1440'
# The folder a site is served from, when its pages link from the root ("/app/app.css"); empty: boards open as files.
UI_ROOT=''
# Files the design tool supplies when it shows a board, by name ("support.js"): not missing when they don't load here.
UI_SUPPLIED=''
UI_THEMES='light dark'
UI_TARGETS='button, a[href], [role=button], input, select, textarea, summary'
UI_STATES='focus hover active pressed'
UI_CHROME=''
# The page gate (check-page): the proposal and review pages the owner
# reads on a phone (git pathspecs; empty: none), and the widths (px) each
# is read at. Crake keeps its proposals in design/proposals/, Scops its
# in design/changes/.
UI_PAGES=':(glob)design/proposals/**/*.html :(glob)design/changes/**/*.html'
PAGE_WIDTHS='375 390'
# The phone widths check-ui renders a page that fits the screen (width=device-width) at,
# beside UI_WIDTHS: its own setting, so a project reading its pages at desktop widths
# (PAGE_WIDTHS) still has its site measured on a phone.
UI_PHONE_WIDTHS='375 390'
# The voice gate (check-voice): the files that hold the copy people see
# (git pathspecs; tests and generated files left out), and more first-person plural words to flag, as a regex
# alternation (a language the check doesn't know). The changelog is What's new
# and the release notes, and a content/ folder holds a FAQ or help pages: until
# 1.6.1 neither was read, and a FAQ's "not even us" passed.
VOICE_FILES=':(glob)CHANGELOG*.md :(glob)**/content/**/*.ts :(glob)**/content/**/*.tsx :(glob)**/content/**/*.js :(glob)**/content/**/*.json :(glob)**/content/**/*.md :(glob)**/i18n/** :(glob)**/locales/** :(glob)**/l10n/** :(glob)**/*.lproj/*.strings :(glob)**/*.xcstrings :(glob)**/*.ftl :(glob)**/*.po :(glob)**/*.arb :(glob)**/res/values*/strings.xml :(glob)fastlane/metadata/**/*.txt :(exclude,glob)**/__tests__/** :(exclude,glob)**/*.test.* :(exclude,glob)**/*.spec.* :(exclude,glob)**/tests/** :(exclude,glob)**/*.generated.*'
VOICE_WORDS=''
# The copy gate (check-copy): the files it reads (git pathspecs; empty: the
# design boards and the copy files, UI_BOARDS and VOICE_FILES), the
# language of copy that names none (empty: such copy is a finding, never a
# guess; check-voice reads it too, for the -me verbs a language carries),
# and the folder of the project's own copy-rules/<lang>.mjs files,
# which add to the kit's (cs, en, es) and add languages.
COPY_FILES=''
COPY_LANG=''
COPY_RULES='.practices/copy-rules'
# The project's own checks (git pathspecs: a lint.d script, a scanner's
# rules). A commit that adds or changes one says, in a "Proven:" line, how
# the check was broken once and its test failed (check-proven,
# common/gates.md). Empty: off. The environment may set it, as the
# practices repository's own commit-msg hook does.
CHECK_FILES=${CHECK_FILES-}
# What bench measured of each, a line per check (check-cost).
COSTS=${COSTS:-.practices/costs}
# The permission-button gate (check-permission-words): the code files it
# reads besides the copy files (VOICE_FILES), tests left out, and more
# verbs and permission nouns as regex alternations (a language it doesn't
# know: it knows English, Czech, Spanish and Vietnamese).
PERMISSION_FILES=':(glob)**/*.swift :(glob)**/*.kt :(glob)**/*.java :(glob)**/*.ts :(glob)**/*.tsx :(glob)**/*.js :(glob)**/*.jsx :(glob)**/*.dart :(exclude,glob)**/*Tests/** :(exclude,glob)**/*Tests.swift :(exclude,glob)**/__tests__/** :(exclude,glob)**/*.test.* :(exclude,glob)**/*.spec.* :(exclude,glob)**/tests/** :(exclude,glob)**/test/** :(exclude,glob)**/androidTest/** :(exclude,glob)**/e2e/**'
PERMISSION_VERBS=''
PERMISSION_NOUNS=''
# The Xcode gate (check-xcode, check-ios-artefact): the device families
# the app ships for (TARGETED_DEVICE_FAMILY's form: 1 iPhone, 2 iPad,
# "1,2" both; empty: the project-level setting in the .xcodeproj), and
# more frameworks that need an entitlement, as Framework=entitlement pairs.
DEVICE_FAMILY=''
ENTITLED_FRAMEWORKS=''
# The UI-test gate (check-ui-tests): the launch arguments that pin the
# app's language (a regex; add the app's own switch, "-AcmeLanguage").
UITEST_LANGUAGE='-AppleLanguages|-AppleLocale'
# ... and the launch argument that starts the app offline, its own
# networking stubbed (a regex; any "-...Offline" by default).
UITEST_OFFLINE='"-[A-Za-z]*Offline"'
# ... the switches that launch the app in one of its screen states (an
# ERE whose first quoted string is the switch), each passed by an audited
# test; and the ratchet listing states from before that rule.
UITEST_STATES='arguments\.contains\("-[A-Za-z][A-Za-z0-9]*"\)'
UITEST_STATES_BASELINE='.practices/unaudited-states'
# The motion gate (check-motion) and the views gate (check-views): the
# Swift files they read, tests left
# out, and more names of selection states (a regex, matched whole, added
# to selected..., selection..., highlighted..., ...Selection, ...Selected).
MOTION_FILES=':(glob)**/*.swift :(exclude,glob)**/*Tests/** :(exclude,glob)**/*Tests.swift'
MOTION_SELECTION=''
# check-motion: more names of the states a view swaps screens on (a regex),
# beside page, screen, route, step, destination and names ending in one.
MOTION_PLACES=''
# The website gate (check-site, common/product-site.md): the paths left out
# (git pathspecs, excludes: the kit's own folders, test fixtures and design).
SITE_EXCLUDE=':(exclude,glob).practices/** :(exclude,glob)**/node_modules/** :(exclude,glob)**/tests/** :(exclude,glob)**/fixtures/** :(exclude,glob)design/**'
# The English gate (check-english, common/english-code.md): the word list
# of the product's language (one lowercase word per line; no file: only
# letters outside ASCII are checked, and the check says so), the files
# left out (git pathspecs, excludes: the kit's own synced folders and
# lockfiles; add to it, ENGLISH_EXCLUDE="$ENGLISH_EXCLUDE :!legacy"), the
# translation files whose values are copy (git pathspecs), the ratchet of
# names not renamed yet, and a reason, three words or more, that turns
# the whole check off (empty: on).
ENGLISH_WORDS='.practices/foreign-words'
ENGLISH_EXCLUDE=':(exclude,glob).practices/bin/** :(exclude,glob).practices/hooks/** :(exclude,glob).practices/docs/** :(exclude,glob)**/package-lock.json :(exclude,glob)**/*.lock'
ENGLISH_TRANSLATIONS=':(glob)**/*.xcstrings :(glob)**/*.lproj/*.strings :(glob)**/res/values*/strings.xml :(glob)**/i18n/** :(glob)**/locales/** :(glob)**/l10n/** :(glob)**/*.arb :(glob)**/*.po :(glob)**/*.ftl'
ENGLISH_BASELINE='.practices/english-baseline'
ENGLISH_OFF=''
# The simplicity gate (check-simple, common/simple-code.md): the ceilings per
# function, main code and tests alike (complexity, nesting, lines of code,
# parameters), the code files read (git pathspecs; generated code and the
# kit's own folders left out: add to it, SIMPLE_EXCLUDE="$SIMPLE_EXCLUDE
# :!legacy"), the ratchet of functions not simple yet, and a reason, three
# words or more, that turns the whole check off (empty: on).
SIMPLE_CCN=10
SIMPLE_NESTING=3
SIMPLE_LINES=60
SIMPLE_PARAMS=4
SIMPLE_EXCLUDE=':(exclude,glob).practices/** :(exclude,glob)**/node_modules/** :(exclude,glob)**/generated/** :(exclude,glob)**/build/** :(exclude,glob)**/target/** :(exclude,glob)**/*.min.js :(exclude,glob)**/*.generated.* :(exclude,glob)**/vendor/**'
SIMPLE_BASELINE='.practices/simple-baseline'
SIMPLE_OFF=''
# The types gate (check-types, common/typed-code.md): the files that read an
# outside format, each with its reason; more names that carry a closed set,
# and more that are wording; the ratchet of lines not typed yet; a reason that turns it off. No
# exclude hides a file from it (types_files).
TYPES_BOUNDARY='.practices/types-boundary'
TYPES_CLOSED=''
TYPES_WORDING=''
TYPES_BASELINE='.practices/types-baseline'
TYPES_OFF=''
# The disk-writes gate (check-scratch, common/scratch.md): the scripts read
# are the shell, JavaScript and Python files git tracks; a reason that turns
# it off.
SCRATCH_OFF=''
# The dead-code gate (check-unused, common/simple-code.md): the ratchet of
# names nobody calls yet, and a reason, three words or more, to turn it off.
UNUSED_BASELINE='.practices/unused-baseline'
UNUSED_OFF=''
# check-warnings: stacks left out of "warnings fail", each with its reason:
# "xcode: React Native's template target warns in its own code; ..."
# (rust, js, xcode, swiftpm, kotlin).
WARNINGS_OFF=''

# The contracts gate (check-contracts, common/simple-code.md): the model it
# asks (empty: the claude CLI's own default), its time per call in seconds, how
# many files it asks about at once, how many lines a call judges, the
# project's specifications (git pathspecs), and a reason that turns it off.
# The verdicts are cached by content in the git directory.
CONTRACTS_MODEL='sonnet'
CONTRACTS_TIMEOUT=900
CONTRACTS_JOBS=4
CONTRACTS_PART=25
CONTRACTS_CALLS=${CONTRACTS_CALLS:-20}
CONTRACTS_SPECS=':(icase,glob)**/spec*.md :(exclude,glob).practices/** :(exclude,glob)**/node_modules/**'
CONTRACTS_BASELINE='.practices/contracts-baseline'
CONTRACTS_OFF=''

if [ -f .practices/config ]; then
    # shellcheck source=/dev/null
    . .practices/config
fi

has_rust() { [ -f "$ROOT/Cargo.toml" ]; }
has_node() { [ -f "$ROOT/package.json" ]; }

# A GPUI app: Cargo.lock holds a gpui crate (gpui, gpui-kit, gpui-fast,
# gpui-pre…), or a Cargo.toml, tracked or new, names one as a dependency.
uses_gpui() {
    local spec manifest
    has_rust || return 1
    if [ -f "$ROOT/Cargo.lock" ] && grep -Eq '^name = "gpui([-_][A-Za-z0-9_-]+)?"$' "$ROOT/Cargo.lock"; then
        return 0
    fi
    read -r -a spec <<<"$EXCLUDE"
    while IFS= read -r manifest; do
        [ -f "$manifest" ] &&
            grep -Eq '^[[:space:]]*(gpui([-_][A-Za-z0-9_-]+)?[[:space:]]*[=.]|\[([a-z-]+\.)?(dev-|build-)?dependencies\.gpui)' "$manifest" &&
            return 0
    done < <(git ls-files --cached --others --exclude-standard -- 'Cargo.toml' '*/Cargo.toml' ${spec[@]+"${spec[@]}"})
    return 1
}

# The project's Rust files, tracked or new, without the excluded ones.
rust_files() {
    local spec
    read -r -a spec <<<"$EXCLUDE"
    git ls-files --cached --others --exclude-standard -- '*.rs' ${spec[@]+"${spec[@]}"}
}

# The project's JavaScript and TypeScript files, tracked or new, without
# the excluded ones (none in a project without a package.json).
js_files() {
    local spec
    has_node || return 0
    read -r -a spec <<<"$EXCLUDE"
    git ls-files --cached --others --exclude-standard -- \
        '*.ts' '*.tsx' '*.js' '*.jsx' '*.mjs' '*.cjs' ${spec[@]+"${spec[@]}"}
}

# The files check-voice reads: tracked or new, matching VOICE_FILES, and
# the design boards (UI_BOARDS): a board's copy is the product's copy.
# Until 1.7.3 the boards were read for grammar but never for "we".
voice_files() {
    local spec
    {
        if [ -n "$VOICE_FILES" ]; then
            read -r -a spec <<<"$VOICE_FILES $EXCLUDE"
            git ls-files --cached --others --exclude-standard -- "${spec[@]}"
        fi
        [ -z "$UI_BOARDS" ] || ui_boards
    } | awk '!seen[$0]++'
}

# The files check-copy reads: tracked or new, matching COPY_FILES, or the
# boards and the copy files when it is empty.
copy_files() {
    local spec
    if [ -z "$COPY_FILES" ]; then
        { ui_boards; voice_files; } | awk '!seen[$0]++'
        return 0
    fi
    read -r -a spec <<<"$COPY_FILES $EXCLUDE"
    git ls-files --cached --others --exclude-standard -- "${spec[@]}"
}

# The files check-permission-words reads: the copy files (VOICE_FILES,
# without the boards) and the code files in PERMISSION_FILES. Prose (a
# changelog, a FAQ page, store notes) holds no buttons and is left out.
permission_files() {
    local spec
    {
        if [ -n "$VOICE_FILES" ]; then
            read -r -a spec <<<"$VOICE_FILES $EXCLUDE"
            git ls-files --cached --others --exclude-standard -- "${spec[@]}"
        fi
        if [ -n "$PERMISSION_FILES" ]; then
            read -r -a spec <<<"$PERMISSION_FILES $EXCLUDE"
            git ls-files --cached --others --exclude-standard -- "${spec[@]}"
        fi
    } | grep -vE '\.(md|txt|html?)$' | awk '!seen[$0]++'
}

# The Swift files check-motion and check-views read: tracked or new,
# matching MOTION_FILES.
motion_files() {
    local spec
    [ -n "$MOTION_FILES" ] || return 0
    read -r -a spec <<<"$MOTION_FILES $EXCLUDE"
    git ls-files --cached --others --exclude-standard -- "${spec[@]}"
}

# The files whose change can change what check-xcode and check-ui-tests
# find: Xcode projects, XcodeGen specs, entitlements, Info.plists, Swift
# and Objective-C sources, test plans, scripts and workflows.
xcode_files() {
    local spec
    read -r -a spec <<<"$EXCLUDE"
    git ls-files --cached --others --exclude-standard -- '*.pbxproj' 'project.yml' '*/project.yml' \
        '*.entitlements' '*Info.plist' '*.swift' '*.m' '*.mm' '*.xctestplan' '*.xcconfig' \
        '*.sh' '.github/workflows/*' 'Makefile' 'fastlane/Fastfile' ${spec[@]+"${spec[@]}"} | awk '!seen[$0]++'
}

# The Xcode projects: each tracked or new .xcodeproj, without CocoaPods'.
xcode_projects() {
    local spec
    read -r -a spec <<<"$EXCLUDE"
    git ls-files --cached --others --exclude-standard -- '*.xcodeproj/project.pbxproj' ':!Pods/**' ':!**/Pods/**' \
        ':!**/node_modules/**' ${spec[@]+"${spec[@]}"} | sed 's|/project\.pbxproj$||'
}

# The drawn files a gate renders: tracked, new, and git-ignored. A board is
# shown to someone whether or not git keeps it. Until 2026-11-29 an ignored
# design folder (the kit adopted privately, in someone else's repository)
# was "nothing to measure", and passed.
drawn_files() { # PATHSPEC...
    git ls-files --cached --others --exclude-standard -- "$@"
    git ls-files --others --ignored --exclude-standard -- "$@" ':(exclude,glob)**/node_modules/**'
}

# The proposal and review pages check-page reads: tracked, new or ignored,
# matching UI_PAGES.
ui_pages() {
    local spec
    [ -n "$UI_PAGES" ] || return 0
    read -r -a spec <<<"$UI_PAGES $EXCLUDE"
    drawn_files "${spec[@]}"
}

# The design boards check-ui renders: tracked, new or ignored, matching UI_BOARDS.
ui_boards() {
    local spec
    [ -n "$UI_BOARDS" ] || return 0
    read -r -a spec <<<"$UI_BOARDS $EXCLUDE"
    drawn_files "${spec[@]}"
}

# The files check-english reads: every tracked or new file, its path and,
# in code, its names; without ENGLISH_EXCLUDE and EXCLUDE. Paths as they
# are: git quotes a name with a letter outside ASCII ("Noc\304\215..."),
# and the very names this check looks for would be missed.
english_files() {
    local spec
    read -r -a spec <<<"$ENGLISH_EXCLUDE $EXCLUDE"
    git -c core.quotePath=false ls-files --cached --others --exclude-standard -- . ${spec[@]+"${spec[@]}"}
}

# The code files check-size reads: every language the kit reads, tracked or
# new, without EXCLUDE, minified files, and code a .gitattributes names
# linguist-vendored or linguist-generated (SIZE_EXCLUDE is check-size's own).
# Until 1.30 only Rust, and JavaScript and TypeScript beside a package.json:
# an iPhone app's or a plain site's files had no limit.
size_files() {
    local spec
    read -r -a spec <<<"$EXCLUDE"
    git -c core.quotePath=false ls-files --cached --others --exclude-standard -- \
        '*.rs' '*.swift' '*.kt' '*.kts' '*.java' '*.go' '*.py' '*.dart' '*.js' '*.jsx' '*.mjs' '*.cjs' '*.ts' '*.tsx' '*.mts' '*.cts' \
        ':(exclude,glob).practices/**' ':(exclude,glob)**/node_modules/**' ':(exclude,glob)**/*.min.js' ${spec[@]+"${spec[@]}"} |
        git -c core.quotePath=false check-attr --stdin linguist-vendored linguist-generated |
        awk -F': linguist-' '{ split($2, v, ": "); if (!($1 in own)) order[++n] = $1; own[$1] += (v[2] == "set" || v[2] == "true") }
            END { for (i = 1; i <= n; i++) if (!own[order[i]]) print order[i] }'
}

# The code files check-simple and check-contracts read: tracked or new, in
# a language code_scan.py reads, without SIMPLE_EXCLUDE and EXCLUDE.
simple_files() {
    local spec
    read -r -a spec <<<"$SIMPLE_EXCLUDE $EXCLUDE"
    git -c core.quotePath=false ls-files --cached --others --exclude-standard -- \
        '*.java' '*.kt' '*.kts' '*.swift' '*.rs' '*.go' '*.js' '*.jsx' '*.mjs' '*.cjs' '*.ts' '*.tsx' '*.mts' '*.cts' '*.py' \
        ${spec[@]+"${spec[@]}"}
}

# The code files check-types reads. A project's excludes don't apply: they
# would leave a file out unsaid. Code that isn't the project's own is named
# in .gitattributes, linguist-vendored or linguist-generated.
types_files() {
    git -c core.quotePath=false ls-files --cached --others --exclude-standard -- \
        '*.java' '*.kt' '*.kts' '*.swift' '*.rs' '*.js' '*.jsx' '*.mjs' '*.cjs' '*.ts' '*.tsx' '*.mts' '*.cts' \
        ':(exclude,glob).practices/**' ':(exclude,glob)**/node_modules/**' ':(exclude,glob)**/build/**' ':(exclude,glob)**/target/**' ':(exclude,glob)**/*.min.js' |
        git -c core.quotePath=false check-attr --stdin linguist-vendored linguist-generated |
        awk -F': linguist-' '{ split($2, v, ": "); if (!($1 in own)) order[++n] = $1; own[$1] += (v[2] == "set" || v[2] == "true") }
            END { for (i = 1; i <= n; i++) if (!own[order[i]]) print order[i] }'
}

# The code check-unused reads: types_files' Kotlin, Swift, Rust, JS and TS.
unused_files() { types_files | grep -E '\.(kts?|swift|rs|[mc]?[jt]sx?)$' || true; }

# The scripts check-scratch reads: the shell, JavaScript and Python files git
# knows, by their ending or their first line, without the kit's own.
scratch_files() {
    local spec f
    read -r -a spec <<<"$SIMPLE_EXCLUDE $EXCLUDE"
    git -c core.quotePath=false ls-files --cached --others --exclude-standard -- . ${spec[@]+"${spec[@]}"} | while IFS= read -r f; do
        case $f in
        *.sh | *.bash | *.zsh | *.mjs | *.cjs | *.js | *.ts | *.mts | *.py) printf '%s\n' "$f" ;;
        */*.* | *.*) ;;
        *) [ -f "$f" ] && grep -q '^#!' <<<"$(LC_ALL=C head -c 2 "$f" 2>/dev/null)" && printf '%s\n' "$f" ;;
        esac
    done
}

# left_out LIST NAME: the files LIST (simple_files) would read without NAME
# (SIMPLE_EXCLUDE) and EXCLUDE, counted by folder; nothing when none. The
# kit's own files and installed packages aren't the project's: not counted.
left_out() {
    local kept
    kept=$("$1" | LC_ALL=C sort)
    local EXCLUDE='' "$2=:(exclude,glob).practices/** :(exclude,glob)**/node_modules/**"
    "$1" | LC_ALL=C sort | LC_ALL=C comm -23 - <(printf '%s\n' "$kept") | awk -v name="$2" '
        { n++; dir = $0; if (!sub(/\/[^\/]*$/, "", dir)) dir = "."; if (!(dir in by)) order[++k] = dir; by[dir]++ }
        END {
            if (!n) exit
            for (i = 1; i <= k && i <= 5; i++) list = list (i > 1 ? ", " : "") (order[i] " " by[order[i]])
            if (k > 5) list = list ", and " (k - 5) " more folders"
            printf "Left out: %d file%s by %s or EXCLUDE (%s).\n", n, (n == 1 ? "" : "s"), name, list
        }'
}

# The specifications check-contracts shows the model (CONTRACTS_SPECS).
contract_specs() {
    local spec
    read -r -a spec <<<"$CONTRACTS_SPECS $EXCLUDE"
    git -c core.quotePath=false ls-files --cached --others --exclude-standard -- ${spec[@]+"${spec[@]}"}
}

# The website files check-site reads: each page with JSON-LD, each
# robots.txt and llms.txt, without SITE_EXCLUDE and EXCLUDE.
site_files() {
    local spec f
    read -r -a spec <<<"$SITE_EXCLUDE $EXCLUDE"
    git -c core.quotePath=false ls-files --cached --others --exclude-standard -- \
        ':(glob)**/robots.txt' ':(glob)**/llms.txt' ${spec[@]+"${spec[@]}"} || return 1
    git -c core.quotePath=false ls-files --cached --others --exclude-standard -- \
        '*.html' '*.htm' ${spec[@]+"${spec[@]}"} | while IFS= read -r f; do
        if [ -f "$f" ] && LC_ALL=C grep -aqi 'application/ld+json' "$f"; then printf '%s\n' "$f"; fi
    done
}

# The translation files: their values are the product's copy (check-english).
english_translations() {
    local spec
    [ -n "$ENGLISH_TRANSLATIONS" ] || return 0
    read -r -a spec <<<"$ENGLISH_TRANSLATIONS $EXCLUDE"
    git -c core.quotePath=false ls-files --cached --others --exclude-standard -- "${spec[@]}"
}
