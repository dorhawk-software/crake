"""check-unused's reading half (common/simple-code.md): what Kotlin, Swift, Rust, TypeScript and JavaScript code
declares and no main code names. In Rust, a `pub` item (the compiler finds the rest); in TypeScript and JavaScript, an
export (tsc and ESLint find the rest).

  unused-audit.py --files LIST --also LIST --baseline FILE [--write-baseline]
  --files: the source files, read together, since Swift calls Kotlin or Rust and no IDE sees both
  --also: other files that may name a declaration (a manifest, a plist, a build file); they declare nothing

A name counts as used when main code holds it anywhere but at its declarations, so two classes' functions of one name
hide each other. Python 3, standard library only."""
import collections
import os
import re
import sys

sys.dont_write_bytecode = True   # nothing left beside the kit's scripts in a project
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import code_scan  # noqa: E402

RULE = "What nobody calls is deleted"
DOC = "common/simple-code.md"
MARK = re.compile(r'practices-allow unused:\s*(.*?)\s*(\*/|-->|$)')
TEST = re.compile(r'(^|/)(\w*[tT]ests?|__tests__|benches|e2e)/|(Test|Tests|Spec)\.\w+$|\.(test|spec|stories)\.[mc]?[jt]sx?$')
# Files whose exports a tool reads, not code: type declarations and configuration.
SKIPPED = re.compile(r'\.d\.[mc]?ts$|(^|/)[\w.-]+\.config\.[mc]?[jt]s$')
WORD = re.compile(r'\w+')
DECLARED = {
    'kotlin': re.compile(r'(?<!:)\b(?:fun|val|var|class|object|interface|typealias)\s+(?:<[^>\n]*>\s*)?(?:[\w<>?,* ]+(?:\.[\w<>?,* ]+)*\.)?(\w+)'),
    'swift': re.compile(r'(?m)^[ \t]*(?:@\w+(?:\([^)\n]*\))?[ \t]+)*(?:\w+(?:\(set\))?[ \t]+)*?(?:func|var|let|class|struct|enum|actor|protocol|typealias)[ \t]+(\w+)'),
    # Rust: what a pub item gives the rest of the workspace; rustc's dead_code finds the private ones.
    'rust': re.compile(r'\bpub(?:\([^)\n]*\))?[ \t]+(?:(?:const|async|unsafe|extern(?:[ \t]+"[^"\n]*")?)[ \t]+)*'
                       r'(?:fn|struct|enum|trait|type|static|mod|union|const)[ \t]+(\w+)'),
    # An export with its own name (a default export is imported under any name).
    'ts': re.compile(r'(?m)^[ \t]*export[ \t]+(?:declare[ \t]+)?(?:async[ \t]+)?(?:abstract[ \t]+)?'
                     r'(?:const[ \t]+enum|function\*?|class|const|let|var|interface|type|enum|namespace)[ \t]+(\w+)'),
}
DECLARED['js'] = DECLARED['ts']
NOT_NAMES = code_scan.KEYWORDS | {'class', 'interface', 'object', 'companion', 'static', 'final', '_'}
# Whose declaration something outside the code calls: a supertype, the language, the system.
CALLED = re.compile(r'\b(override|operator|external|actual|expect)\b')
ENTRY = re.compile(r'@(main|objc|objcMembers|IBAction|IBOutlet|UIApplicationMain|NSApplicationMain|Test|Suite|_cdecl)\b')
# Annotations that say nothing about who calls it.
PLAIN = set('Suppress Deprecated JvmStatic JvmField JvmOverloads JvmName Throws Composable Stable Immutable Volatile '
            'PublishedApi Serializable Transient VisibleForTesting OptIn'.split())
# Swift's own protocols: the system calls what implements them.
WITNESSES = set('body previews makeBody makeUIView updateUIView dismantleUIView makeUIViewController updateUIViewController '
                'makeNSView updateNSView makeCoordinator sizeThatFits placeSubviews path transferRepresentation '
                'appendInterpolation appendLiteral animatableData perform placeholder getSnapshot getTimeline '
                'configurationDisplayName main isDiscoverable openAppWhenRun authenticationPolicy'.split())
DELEGATE = re.compile(r'\bfunc\s+\w+\s*\(\s*_\s+\w+\s*:')
# App Intents: iOS reads what a type that conforms to one of these declares (Shortcuts, Siri, Spotlight, a Focus
# filter, a widget's configuration). Until 1.30.2 an app's appShortcuts and displayRepresentation were "unused".
INTENT_TYPES = re.compile(r'(?m)^[ \t]*(?:@\w+(?:\([^)\n]*\))?[ \t]+)*(?:\w+[ \t]+)*?(?:struct|class|enum|actor|extension)[ \t]+\w+'
                          r'(?:<[^>\n]*>)?[ \t]*:[^{\n]*\b(?:AppIntent|AppShortcutsProvider|AppEntity|TransientAppEntity|IndexedEntity|'
                          r'AppEnum|EntityQuery|EntityStringQuery|EntityPropertyQuery|EnumerableEntityQuery|UniqueAppEntityQuery|'
                          r'SetFocusFilterIntent|WidgetConfigurationIntent|ControlConfigurationIntent|LiveActivityIntent|'
                          r'AudioPlaybackIntent|ForegroundContinuableIntent|OpenIntent|DeleteIntent|URLRepresentableIntent|'
                          r'DynamicOptionsProvider|AppShortcutProviding)\b')
# Their requirements, which iOS calls by name.
INTENT_WITNESSES = set('appShortcuts shortcutTileColor updateAppShortcutParameters title description '
                       'displayRepresentation typeDisplayRepresentation typeDisplayName caseDisplayRepresentations '
                       'defaultQuery suggestedEntities entities defaultResult results perform parameterSummary '
                       'openAppWhenRun isDiscoverable authenticationPolicy appContext makeConfiguration '
                       'suggestedFocusFilters target value persistentIdentifier id'.split())
# Rust attributes that say nothing about who calls it; any other (#[no_mangle], #[uniffi::export], #[tauri::command]) does.
PLAIN_RUST = set('derive inline must_use allow expect warn deny deprecated doc cfg cfg_attr track_caller cold '
                 'non_exhaustive repr serde'.split())
# Rust's inline tests: a #[cfg(test)] module.
TEST_MOD = re.compile(r'#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*\{')
# What a web framework calls by its name: Next.js, Remix and Expo Router's route exports, a route handler's methods.
FRAMEWORK = set('getStaticProps getStaticPaths getServerSideProps getInitialProps generateMetadata generateStaticParams '
                'generateViewport generateImageMetadata generateSitemaps metadata viewport revalidate dynamic dynamicParams '
                'runtime preferredRegion maxDuration fetchCache config middleware GET POST PUT PATCH DELETE HEAD OPTIONS '
                'loader action meta links headers handle shouldRevalidate ErrorBoundary HydrateFallback unstable_settings '
                'onRequest onRequestGet onRequestPost'.split())


class Source:
    """A Kotlin or Swift file: its code with comments and strings blanked, and the names it holds."""

    def __init__(self, path, text):
        self.path, self.raw = path, text.split('\n')
        self.lang = code_scan.LANG[os.path.splitext(path)[1]]
        self.code = code_scan.strip(text, self.lang)
        self.test = bool(TEST.search(path))
        self.skipped = bool(SKIPPED.search(path))
        named = code_scan.strip(text, self.lang, True)
        # The bodies of App Intents conformers: the requirements iOS calls are read as called there, and only there.
        self.intent_bodies = []
        for t in (INTENT_TYPES.finditer(self.code) if self.lang == 'swift' else ()):
            brace = self.code.find('{', t.end())
            if brace != -1:
                self.intent_bodies.append((brace, code_scan.match_close(self.code, brace, '{', '}')))
        self.test_words = collections.Counter()
        if self.lang == 'rust':   # an inline test module is tests: blanked from the main code, its words the tests'
            for start, end in reversed(self._test_mods()):
                self.test_words.update(WORD.findall(self.code[start:end]))
                blank = re.sub(r'[^\n]', ' ', self.code[start:end])
                self.code, named = self.code[:start] + blank + self.code[end:], named[:start] + blank + named[end:]
        # Kotlin's names as Swift writes them: a clash ends in "_".
        self.words = collections.Counter(w.rstrip('_') or w for w in WORD.findall(named))
        self.words.update(re.findall(r'"(\w+)"', text))        # a name in a string: a key path, a selector
        if self.lang == 'kotlin':
            self.words.update(re.findall(r'\$(\w+)', text))     # "$name"
        if self.lang == 'rust':
            self.words.update(re.findall(r'(?<!\{)\{([A-Za-z_]\w*)', text))   # format!("{name}")

    def _test_mods(self):
        spans = []
        for m in TEST_MOD.finditer(self.code):
            if not spans or m.start() >= spans[-1][1]:
                spans.append((m.start(), code_scan.match_close(self.code, m.end() - 1, '{', '}') + 1))
        return spans

    def declarations(self):
        """(name, line, called): called when something outside the project's code calls it."""
        for m in DECLARED[self.lang].finditer(self.code):
            name = m.group(1)
            if name in NOT_NAMES or name.isdigit():
                continue
            line = self.code.count('\n', 0, m.start(1)) + 1
            yield name, line, self._called(name, line, m)

    def _called(self, name, line, m):
        lines = self.code.split('\n')
        head = [lines[line - 1][:m.end() - self.code.rfind('\n', 0, m.end()) - 1]]
        for above in reversed(lines[:line - 1]):     # its annotations, each on a line of its own
            if not above.strip().startswith('@'):
                break
            head.append(above)
        said = ' '.join(head)
        if CALLED.search(said) or name == 'main':
            return True
        if self.lang == 'rust':
            attrs = []
            for above in reversed(lines[:line - 1]):
                if not above.strip().startswith('#['):
                    break
                attrs += re.findall(r'#\[\s*([\w:]+)', above)
            return any(a.split('::')[0] not in PLAIN_RUST for a in attrs) or 'extern' in said
        if self.lang in ('ts', 'js'):
            return name in FRAMEWORK
        if self.lang == 'kotlin':
            return any(a not in PLAIN for a in re.findall(r'@(?:\w+:)?(\w+)', said))
        if self.lang == 'swift' and INTENT_TYPES.search(lines[line - 1]):
            return True       # the conformer itself: iOS finds it
        if name in INTENT_WITNESSES and any(a < m.start(1) < b for a, b in self.intent_bodies):
            return True
        return bool(ENTRY.search(said)) or name in WITNESSES or bool(DELEGATE.search(lines[line - 1]) and 'Delegate' in self.code)

    def marked(self, line):
        """The declaration's marker: its reason and line, on its own line or one of the three above."""
        for ln in range(max(1, line - 3), line + 1):
            m = MARK.search(self.raw[ln - 1])
            if m:
                return m.group(1), ln
        return None, None


def read(path):
    with open(path, encoding='utf-8') as f:
        return f.read()


def load(paths):
    """The sources, and the paths that couldn't be read."""
    sources, broken = [], []
    for p in paths:
        try:
            sources.append(Source(p, read(p)))
        except (OSError, UnicodeDecodeError) as e:
            broken.append(f"{p}: {e}")
    return sources, broken


def words_of(paths):
    out = set()
    for p in paths:
        try:
            out.update(WORD.findall(read(p)))
        except (OSError, UnicodeDecodeError):
            continue      # a binary plist names nothing this can read
    return out


def unused(sources, also):
    """What main code declares and no main code names: (path, line, name, only tests, source)."""
    main, tests = collections.Counter(), collections.Counter()
    for s in sources:
        (tests if s.test else main).update(s.words)
        tests.update(s.test_words)
    declared = collections.defaultdict(list)
    for s in sources:
        if not s.test and not s.skipped:
            for name, line, called in s.declarations():
                declared[name].append((s, line, called))
    for name in sorted(declared):
        places = declared[name]
        if main[name] > len(places) or name in also:
            continue
        for s, line, called in places:
            if not called:
                yield s.path, line, name, tests[name] > 0, s


def findings(sources, also):
    """The findings by their baseline key, and the markers' own findings."""
    found, marks = {}, []
    for path, line, name, tested, source in unused(sources, also):
        reason, at = source.marked(line)
        if reason is not None:
            if len(reason.split()) < 3:
                marks.append(f"{path}:{at} the marker for {name} has no reason: say who calls it, in three words or more.")
            continue
        what = ("only tests use it: delete it with its test, or move it to the tests" if tested
                else "nothing uses it: delete it")
        found[f"{path}\t{name}"] = f"{path}:{line} {name}: {what}."
    return found, marks


def held(path):
    if not os.path.isfile(path):
        return set()
    return {line for line in read(path).split('\n') if line and not line.startswith('#')}


def write(path, found):
    with open(path, 'w', encoding='utf-8') as out:
        out.write("# What nobody calls yet (common/simple-code.md): \"path<tab>name\". A line goes once its name is used or deleted.\n"
                  "# Written by check-unused --write-baseline; when it is empty, delete the file.\n")
        out.writelines(k + '\n' for k in sorted(found))
    print(f"check-unused: wrote {path}, {len(found)} names.")
    return 0


def report(lines, count):
    if lines:
        print(f"\n[unused] {len(lines)} finding{'s' if len(lines) > 1 else ''}. Rule: {RULE} ({DOC}).")
        print("  Called by a framework, the system or another project: mark its line or one of the three above, practices-allow unused: <who calls it>.")
        for line in lines:
            print(f"  - {line}")
    print(f"\ncheck-unused: {count} files: {len(lines) or 'no'} finding{'' if len(lines) == 1 else 's'}.")


def listed(path):
    return [p for p in read(path).split('\n') if p]


def main(argv):
    opts, flags = {}, set()
    it = iter(argv)
    for a in it:
        if a == '--write-baseline':
            flags.add(a)
        else:
            opts[a] = next(it)
    sources, broken = load(listed(opts['--files']))
    if broken:
        print("check-unused could not read these, so it can't say what they use:")
        for b in broken:
            print(f"  - {b}")
        return 2
    found, marks = findings(sources, words_of(listed(opts['--also'])))
    if '--write-baseline' in flags:
        return write(opts['--baseline'], found)
    known = held(opts['--baseline'])
    gone = [f"{k.replace(chr(9), ' ')}: used again, or gone: remove its line from {opts['--baseline']}." for k in sorted(known - set(found))]
    lines = gone + [found[k] for k in sorted(found) if k not in known] + marks
    report(lines, len(sources))
    return 1 if lines else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
