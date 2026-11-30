#!/usr/bin/env python3
"""check-english's reading half: names in code that aren't English.

    english-audit.py [--words FILE] [--catalogs LIST] [--baseline FILE]
                     [--whole] [--write-baseline] --files LIST

LIST is a file with one path per line. Each path's folder and file names
are read; a code file's identifiers and string literals too (Swift,
Kotlin, Java, Python, JavaScript, TypeScript, Rust, Go, shell, and JSON's
keys and values; an Xcode string catalog's keys). Comments are never read,
nor the translation files' values (--catalogs): they are the product's
copy. Their keys are names.

Two rules:
1. A name with a letter outside ASCII ("nočníRežim", a file "Noční.swift").
2. With a word list (--words: one lowercase word per line, # comments, a
   trailing * for a stem), a name with a listed word in it. Names are
   split into words at camelCase, snake_case, kebab-case, dots, slashes
   and digits; a word matches only whole ("den" never hits "hidden"),
   diacritics folded ("nastavení" is "nastaveni"). String literals are
   read too when they have no whitespace (a localization key "akce.title",
   a story "zacatekNarozeni", an event "akce_set"), unless the string is
   a value of the translation files ("Noc", the label a UI test taps).
   A string with whitespace is copy and isn't read.

A line marked "practices-allow english: <reason>", or the line under such
a mark, passes; the reason has three words or more. --baseline is the
ratchet for a project that can't rename yet: "path count" per line, the
count of names it may still have, only ever lowered.

Exit 0 clean, 1 findings, 2 a file it couldn't read.
Why: common/english-code.md, "Code is in English, even when the product isn't".
"""
import bisect
import importlib.util
import os
import re
import sys
import unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
DOC = ".practices/docs/common/english-code.md"
RULE = "Code is in English, even when the product isn't"
ALLOW = re.compile(r"practices-allow\s+english\s*:\s*(.*)")
IDENT = re.compile(r"[^\W\d]\w*")
LETTERS = re.compile(r"[^\W\d_]+")
CHAR = re.compile(r"'(?:\\(?:x[0-9A-Fa-f]{2}|u\{[0-9A-Fa-f]+\}|u[0-9A-Fa-f]{4}|.)|[^\\'\n])'")


class Lang:
    def __init__(self, name, line="//", block=True, nested=False, quotes='"', triple=(), char=False,
                 backtick=None, interp=None, swift_raw=False, rust_raw=False, heredoc=False, regex=False):
        self.name, self.line, self.block, self.nested = name, line, block, nested
        self.quotes, self.triple, self.char, self.backtick = quotes, triple, char, backtick
        self.interp, self.swift_raw, self.rust_raw, self.heredoc = interp, swift_raw, rust_raw, heredoc
        self.regex = regex
        starts = []
        if line == "#sh":  # a shell comment starts a word
            starts.append(r"(?:^|(?<=[\s;&|(]))#")
        elif line:
            starts.append(re.escape(line))
        if block:
            starts.append(r"/\*")
        if heredoc:
            starts.append(r"<<(?!<)-?[ \t]*(['\"]?)[A-Za-z_]\w*\1")
        if swift_raw:
            starts.append(r'#+"')
        if rust_raw:
            starts.append(r'(?<![\w])b?r#*"')
        starts += [re.escape(t) for t in triple]
        starts += [re.escape(q) for q in quotes]
        if backtick:
            starts.append("`")
        if regex:
            starts.append("/")
        self.starts = re.compile("|".join(starts), re.M)


C_LIKE = dict(line="//", block=True)
LANGS = {
    "swift": Lang("swift", nested=True, triple=('"""',), backtick="ident", interp="\\(", swift_raw=True),
    "kotlin": Lang("kotlin", nested=True, triple=('"""',), char=True, backtick="ident", interp="${"),
    "java": Lang("java", triple=('"""',), char=True),
    "js": Lang("js", quotes="\"'", backtick="template", interp="${", regex=True),
    "rust": Lang("rust", nested=True, char=True, rust_raw=True),
    "go": Lang("go", char=True, backtick="raw"),
    "python": Lang("python", line="#", block=False, quotes="\"'", triple=('"""', "'''")),
    "shell": Lang("shell", line="#sh", block=False, quotes="\"'", heredoc=True),
    "json": Lang("json", quotes='"'),
}
EXT = {
    "swift": "swift", "kt": "kotlin", "kts": "kotlin", "java": "java", "py": "python",
    "js": "js", "mjs": "js", "cjs": "js", "jsx": "js", "ts": "js", "tsx": "js", "mts": "js", "cts": "js",
    "rs": "rust", "go": "go", "sh": "shell", "bash": "shell", "zsh": "shell", "json": "json",
}


def lang_of(path):
    ext = path.rsplit(".", 1)[-1].lower() if "." in os.path.basename(path) else ""
    if ext in EXT:
        return LANGS[EXT[ext]]
    if ext:
        return None
    try:  # a script with no extension says what it is on its first line
        with open(path, "rb") as f:
            first = f.readline(200).decode("utf-8", "replace")
    except OSError:
        return None
    if first.startswith("#!"):
        if re.search(r"\b(?:ba|z|k|da)?sh\b", first):
            return LANGS["shell"]
        if "python" in first:
            return LANGS["python"]
        if re.search(r"\b(?:node|deno|bun)\b", first):
            return LANGS["js"]
    return None


def blank(s):
    return re.sub(r"[^\n]", " ", s)


def skip_balanced(text, i, opener, closer):
    """text[i] is just past an opener: the index past its matching closer."""
    depth, n = 1, len(text)
    while i < n and depth:
        c = text[i]
        if c == opener:
            depth += 1
        elif c == closer:
            depth -= 1
        i += 1
    return i


def read_string(text, j, lang, tok):
    """A string literal starting at j: (index past it, its content, interpolations left out)."""
    n = len(text)
    if lang.swift_raw and tok.startswith("#"):
        hashes = len(tok) - 1
        triple = text.startswith('"""', j + hashes)
        open_len = hashes + (3 if triple else 1)
        end_mark = ('"""' if triple else '"') + "#" * hashes
        end = text.find(end_mark, j + open_len)
        end = n if end < 0 else end
        return end + len(end_mark), text[j + open_len:end]
    if lang.rust_raw and tok.lstrip("b").startswith("r"):
        hashes = tok.count("#")
        end_mark = '"' + "#" * hashes
        end = text.find(end_mark, j + len(tok))
        end = n if end < 0 else end
        return end + len(end_mark), text[j + len(tok):end]
    if tok.startswith("<<"):  # a shell here-document: its lines are data
        word = re.sub(r"^<<-?[ \t]*['\"]?|['\"]$", "", tok)
        nl = text.find("\n", j)
        if nl < 0:
            return None
        m = re.compile(r"^[ \t]*" + re.escape(word) + r"[ \t]*$", re.M).search(text, nl + 1)
        if not m:
            return None
        return m.end(), text[nl + 1:m.start()]
    close = tok
    multiline = len(tok) == 3 or tok == "`" or lang.name == "shell"
    raw = tok == "`" and lang.backtick == "raw" or (lang.name == "shell" and tok == "'")
    i, buf = j + len(tok), []
    while i < n:
        if text.startswith(close, i):
            return i + len(close), "".join(buf)
        c = text[i]
        if c == "\n" and not multiline:
            return i, "".join(buf)
        if c == "\\" and not raw and i + 1 < n:
            if lang.interp == "\\(" and text[i + 1] == "(":
                i = skip_balanced(text, i + 2, "(", ")")
                continue
            buf.append(" " if text[i + 1] in "nrt\n" else text[i + 1])
            i += 2
            continue
        if lang.interp == "${" and text.startswith("${", i) and (tok == "`" or lang.name == "kotlin"):
            i = skip_balanced(text, i + 2, "{", "}")
            continue
        if lang.name == "kotlin" and c == "$" and i + 1 < n and (text[i + 1].isalpha() or text[i + 1] == "_"):
            m = IDENT.match(text, i + 1)
            i = m.end()
            continue
        buf.append(c)
        i += 1
    return n, "".join(buf)


REGEX_AFTER = re.compile(r"(?:^|[(,=:\[!&|?{};~+\-*%<>^]|\b(?:return|typeof|case|in|of|void|delete|throw|yield|await))\s*$")


def regex_end(text, j):
    """A JavaScript regex literal starting at j: the index past it and its flags, or None for a division."""
    if not REGEX_AFTER.search(text[max(0, j - 40):j]):
        return None
    k, n, in_class = j + 1, len(text), False
    while k < n:
        c = text[k]
        if c == "\\":
            k += 2
            continue
        if c == "\n":
            return None
        if c == "[":
            in_class = True
        elif c == "]":
            in_class = False
        elif c == "/" and not in_class:
            k += 1
            while k < n and text[k].isalpha():
                k += 1
            return k
        k += 1
    return None


def scan(text, lang):
    """(code with strings and comments blanked, [(start, end, string)], [(offset, quoted identifier)])."""
    out, strings, quoted = [], [], []
    i, n = 0, len(text)
    while i < n:
        m = lang.starts.search(text, i)
        if not m:
            out.append(text[i:])
            break
        j, tok = m.start(), m.group(0)
        out.append(text[i:j])
        if tok in ("//", "#"):
            end = text.find("\n", j)
            end = n if end < 0 else end
            out.append(blank(text[j:end]))
            i = end
            continue
        if tok == "/*":
            k, depth = j + 2, 1
            while k < n and depth:
                if lang.nested and text.startswith("/*", k):
                    depth, k = depth + 1, k + 2
                elif text.startswith("*/", k):
                    depth, k = depth - 1, k + 2
                else:
                    k += 1
            out.append(blank(text[j:k]))
            i = k
            continue
        if tok == "`" and lang.backtick == "ident":
            end = text.find("`", j + 1)
            nl = text.find("\n", j + 1)
            if end < 0 or (0 <= nl < end):
                out.append(tok)
                i = j + 1
                continue
            quoted.append((j + 1, text[j + 1:end]))
            out.append(blank(text[j:end + 1]))
            i = end + 1
            continue
        if tok == "/":  # a regex literal is a pattern, often of the copy it finds; a division is code
            end = regex_end(text, j)
            if end is None:
                out.append(tok)
                i = j + 1
            else:
                out.append(blank(text[j:end]))
                i = end
            continue
        if tok == "'" and lang.char:
            c = CHAR.match(text, j)
            if c:
                out.append(blank(c.group(0)))
                i = c.end()
            else:  # a Rust lifetime or label
                out.append(tok)
                i = j + 1
            continue
        got = read_string(text, j, lang, tok)
        if got is None:
            out.append(tok)
            i = j + len(tok)
            continue
        end, content = got
        strings.append((j, end, content))
        out.append(blank(text[j:end]))
        i = end
    return "".join(out), strings, quoted


def fold(word):
    return "".join(c for c in unicodedata.normalize("NFKD", word) if not unicodedata.combining(c)).lower()


def words(name):
    """A name's words: camelCase, PascalCase, snake_case, kebab-case, dots, digits and spaces split it."""
    out = []
    for part in LETTERS.findall(name):
        cur = ""
        for k, ch in enumerate(part):
            if cur and ch.isupper() and (not cur[-1].isupper() or (k + 1 < len(part) and part[k + 1].islower())):
                out.append(cur)
                cur = ""
            cur += ch
        if cur:
            out.append(cur)
    return out


def load_words(path):
    exact, stems = set(), []
    with open(path, encoding="utf-8") as f:
        for line in f:
            w = line.split("#", 1)[0].strip()
            if not w:
                continue
            w = fold(w)
            if w.endswith("*"):
                stems.append(w[:-1])
            else:
                exact.add(w)
    return exact, stems


def load_voice():
    sys.dont_write_bytecode = True  # nothing left behind in .practices/bin
    spec = importlib.util.spec_from_file_location("voice_audit", os.path.join(HERE, "voice-audit.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def catalog_values(paths, broken):
    """Every value of the translation files: the product's copy, in whatever language."""
    values = set()
    if not paths:
        return values
    voice = load_voice()
    import json
    for path in paths:
        try:
            if path.endswith(".xcstrings"):
                data = json.load(open(path, encoding="utf-8"))
                for entry in (data.get("strings") or {}).values():
                    locs = entry.get("localizations") if isinstance(entry, dict) else None
                    for unit in (locs or {}).values():
                        values.update(v.strip() for v in voice.catalog_values(unit))
                continue
            _, strings = voice.read(path)
            values.update(s.strip() for _, s, _ in strings)
        except (OSError, UnicodeDecodeError, ValueError) as e:
            broken.append(f"{path}: {e}")
    values.discard("")
    return values


class Audit:
    def __init__(self, listed, values):
        self.exact, self.stems = listed if listed else (set(), [])
        self.has_list = bool(listed)
        self.values = values
        self.found = {}  # key -> {name: [line, more, why, kind]}
        self.marks = []  # (path, line, reason) of marks with too short a reason

    def why(self, name, string=False):
        """The reasons a name isn't English, or [] when it is."""
        reasons = []
        if not string:
            odd = [c for c in name if c.isalpha() and ord(c) > 127]
            if odd:
                reasons.append("a letter outside ASCII (" + ", ".join(f"\"{c}\"" for c in dict.fromkeys(odd)) + ")")
        if self.has_list:
            hit = []
            for w in words(name):
                f = fold(w)
                if f in self.exact or any(f.startswith(s) for s in self.stems):
                    hit.append(f)
            if hit:
                reasons.append("the word" + ("s " if len(set(hit)) > 1 else " ") +
                               ", ".join(f"\"{h}\"" for h in dict.fromkeys(hit)) + " from the word list")
        return reasons

    def add(self, key, name, line, reasons, kind):
        names = self.found.setdefault(key, {})
        if name in names:
            names[name][1] += 1
        else:
            names[name] = [line, 0, reasons, kind]

    def path(self, path):
        parts = path.split("/")
        for k, seg in enumerate(parts):
            reasons = self.why(seg)
            if reasons:
                key = "/".join(parts[:k + 1]) + ("/" if k < len(parts) - 1 else "")
                self.add(key, seg, None, reasons, "folder" if k < len(parts) - 1 else "file")
            else:  # read and clean: a baseline line for it can be lowered
                self.found.setdefault("/".join(parts[:k + 1]) + ("/" if k < len(parts) - 1 else ""), {})

    def code(self, path, text, lang):
        code, strings, quoted = scan(text, lang)
        nl = [m.start() for m in re.finditer("\n", text)]
        lines = text.split("\n")
        line_at = lambda off: bisect.bisect_right(nl, off - 1) + 1  # noqa: E731
        allowed = {}

        def marked(ln):
            if ln not in allowed:
                allowed[ln] = None
                for at in (ln, ln - 1):
                    if 1 <= at <= len(lines):
                        m = ALLOW.search(lines[at - 1])
                        if m:
                            reason = re.sub(r"\s*(\*/|-->)\s*$", "", m.group(1)).strip()
                            if len(reason.split()) < 3:
                                self.marks.append((path, at, reason))
                            allowed[ln] = True
                            break
            return allowed[ln]

        names = []
        for m in IDENT.finditer(code):
            names.append((m.start(), m.group(0), False, m.group(0)))
        for off, name in quoted:
            read = name
            if re.search(r"\s", name):  # a test's sentence: the copy it quotes is copy
                for value in sorted((v for v in self.values if len(v) > 2 and v in name), key=len, reverse=True):
                    read = read.replace(value, " ")
            names.append((off, name, False, read))
        for off, end, s in strings:
            if lang.name == "json" and code[end:end + 40].lstrip().startswith(":"):
                if not re.search(r"\s", s):
                    names.append((off, s, False, s))  # a key is a name
                continue
            if s and not re.search(r"\s", s) and LETTERS.search(s) and s not in self.values:
                names.append((off, s, True, s))
        for off, name, string, read in names:
            reasons = self.why(read, string)
            if not reasons:
                continue
            ln = line_at(off)
            if marked(ln):
                continue
            self.add(path, name, ln, reasons, "string" if string else "name")


    def catalog_keys(self, path, text):
        """An Xcode string catalog's keys are names; a key that is its own copy (it has spaces, or is a value) isn't."""
        import json
        lines = text.split("\n")
        for key in (json.loads(text).get("strings") or {}):
            if re.search(r"\s", key) or key in self.values:
                continue
            reasons = self.why(key)
            if reasons:
                at = text.find(json.dumps(key, ensure_ascii=False))
                ln = text.count("\n", 0, at) + 1 if at >= 0 else 1
                if ALLOW.search(lines[ln - 1]):
                    continue
                self.add(path, key, ln, reasons, "key")


def fix(kind):
    return {
        "folder": "rename the folder in English (git mv)",
        "file": "rename the file in English (git mv), and what refers to it",
        "name": "rename it in English; the product's language belongs in the translation files",
        "key": "use an English key, in the catalog and in the code that names it",
        "string": "use an English key or name; copy goes in the translation files, and a string equal to one of their values is read as copy",
    }[kind]


def main(argv):
    opts = {"--words": "", "--catalogs": "", "--baseline": "", "--files": ""}
    flags = set()
    while argv:
        a = argv.pop(0)
        if a in opts:
            opts[a] = argv.pop(0) if argv else ""
        elif a in ("--whole", "--write-baseline"):
            flags.add(a)
        else:
            print(f"english-audit.py: unknown argument {a}", file=sys.stderr)
            return 2
    broken = []
    read_list = lambda p: [x for x in open(p, encoding="utf-8").read().split("\n") if x] if p else []  # noqa: E731
    files = read_list(opts["--files"])
    catalogs = read_list(opts["--catalogs"])
    listed = None
    if opts["--words"]:
        try:
            listed = load_words(opts["--words"])
        except (OSError, UnicodeDecodeError) as e:
            broken.append(f"{opts['--words']}: {e}")
    audit = Audit(listed, catalog_values(catalogs, broken))
    read = 0
    for path in files:
        audit.path(path)
        lang = lang_of(path)
        if not lang and not path.endswith(".xcstrings"):
            continue
        try:
            text = open(path, encoding="utf-8").read()
            if lang:
                audit.code(path, text, lang)
            else:
                audit.catalog_keys(path, text)
        except (OSError, UnicodeDecodeError, ValueError) as e:
            broken.append(f"{path}: {e}")
            continue
        read += 1

    baseline_path = opts["--baseline"]
    counts = {k: len(v) for k, v in audit.found.items()}
    if "--write-baseline" in flags:
        with open(baseline_path, "w", encoding="utf-8") as f:
            f.write("# Names not in English yet, per file (common/english-code.md): \"path count\".\n"
                    "# check-english fails when a count rises, and when it falls until it is lowered here.\n"
                    "# Written by check-english --write-baseline; at zero, delete the file.\n")
            for k in sorted(c for c in counts if counts[c]):
                f.write(f"{k} {counts[k]}\n")
        print(f"check-english: wrote {baseline_path}, {sum(counts.values())} names in {sum(1 for c in counts.values() if c)} paths.")
        return 0

    allowed = {}
    if baseline_path and os.path.isfile(baseline_path):
        for line in open(baseline_path, encoding="utf-8"):
            parts = line.split()
            if parts and not parts[0].startswith("#") and len(parts) >= 2 and parts[1].isdigit():
                allowed[parts[0]] = int(parts[1])
    findings, ratchet = [], []
    for key in sorted(audit.found):
        names = audit.found[key]
        have, may = len(names), allowed.get(key)
        if may is not None:
            if have > may:
                ratchet.append(f"{key}: {have} names not in English, more than the {may} {baseline_path} allows: rename the new ones (below).")
            elif have < may:
                ratchet.append(f"{key}: down to {have}: lower its number in {baseline_path} to {have}" +
                               (", or remove its line." if have == 0 else "."))
                continue
            else:
                continue
        for name, (ln, more, reasons, kind) in names.items():
            where = f"{key}:{ln}" if ln else key
            also = f" (and {more} more line{'s' if more > 1 else ''})" if more else ""
            what = {"folder": "the folder", "file": "the file", "name": "the name", "string": "the string", "key": "the key"}[kind]
            findings.append(f"{where} {what} \"{name}\"{also} has {' and '.join(reasons)}: {fix(kind)}.")
    if "--whole" in flags:
        for key in sorted(allowed):
            if key not in audit.found:
                ratchet.append(f"{baseline_path}: {key} isn't here any more: remove its line.")
    for path, ln, reason in audit.marks:
        findings.append(f"{path}:{ln} marks an exception without its reason (\"practices-allow english: {reason}\"): say why in three words or more.")

    if broken:
        print("check-english could not read these, so it can't say they are clean (leave a file out with ENGLISH_EXCLUDE):")
        for b in broken:
            print(f"  - {b}")
    total = len(findings) + len(ratchet)
    if total:
        print(f"\n[english] {total} finding{'s' if total > 1 else ''}. Rule: {RULE} ({DOC}).")
        print("  Fix: name it in English: identifiers, files and folders, events and their fields, screens, boards, stories, assets, icons, keys, tests.")
        print("  The product's language stays in the translation files and the copy people read.")
        print("  A deliberate exception: mark its line or the line above, practices-allow english: <the reason>;")
        print("  a path: leave it out with ENGLISH_EXCLUDE in .practices/config, with the reason in a comment.")
        for line in ratchet + findings:
            print(f"  - {line}")
    note = "" if audit.has_list else (" Only letters outside ASCII were checked: there is no word list"
                                      " (ENGLISH_WORDS; a starter: .practices/docs/templates/foreign-words.cs.example).")
    print(f"\ncheck-english: {len(files)} paths, {read} code files: {total or 'no'} finding{'s' if total != 1 else ''}.{note}")
    return 2 if broken else 1 if total else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
