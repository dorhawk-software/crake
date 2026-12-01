"""check-contracts' reading half (common/simple-code.md, "Trust the contract"). Python 3, standard library only.

Two layers. First, what the compilers and linters can prove: each language's rule against a condition its types
already settle is on, as an error. Then what only a reader sees: for each code file, the contracts of what it
calls are gathered (the OpenAPI specification's schemas and operations it names, the doc comments and bodies of
the functions it calls elsewhere in the repository), and the claude CLI is asked, with read-only tools to look
further, which guards those contracts already rule out. Every line that could hold a guard gets its own verdict,
CONTRACTS_PART lines a call; one the answer leaves out is asked again, and then fails the check. Asked about named
files, it judges the functions that differ from HEAD; asked about all, every function. The answers are cached by
the prompt's hash, so the same code gets the same verdict and costs nothing the second time.

  contracts-audit.py --files LIST --all LIST --specs LIST --baseline FILE --cache DIR
                     [--whole] [--write-baseline] [--settings-only]
"""
import collections
import concurrent.futures
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
from dataclasses import dataclass

sys.dont_write_bytecode = True   # nothing left beside the kit's scripts in a project
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import code_scan  # noqa: E402

RULE = "Trust the contract: never guard against what the called code already rules out"
DOC = "common/simple-code.md"
VERSION = "contracts 3"          # part of every cache key: a changed prompt asks again
CONTEXT_LIMIT = 60000
CALL = re.compile(r'(?<![\w$])([A-Za-z_$][\w$]*)\s*\(')
SPEC_LIMIT = 20000
# A line that may hold a guard: a condition, a fallback, an optional's handling, an assertion, a filter.
CANDIDATE = re.compile(
    r"\b(default|else|if|elif|guard|while|when|switch|catch|except|require|requireNotNull|check|checkNotNull|precondition"
    r"|assert|fatalError|error|unless|match)\b|\?\?|\?\.|\?:|!!|\|\||&&|\bor\b|\band\b|\s\?\s[^?.:]*:|\.get\(|\btry\?|unwrap_or"
    r"|isEmpty|isNotEmpty|isBlank|[oO]rNull|distinct|toSet|coerce|takeIf|mapNotNull|compactMap|\.filter|\b[mM]ax\(|\b[mM]in\(|\bin\b|!in\b")
SCHEMA = {
    "type": "object",
    "properties": {
        "findings": {"type": "array", "items": {
            "type": "object",
            "properties": {"line": {"type": "integer"}, "function": {"type": "string"}, "guard": {"type": "string"},
                           "contract": {"type": "string"}, "fix": {"type": "string"}},
            "required": ["line", "function", "guard", "contract", "fix"]}},
        "needed": {"type": "array", "items": {
            "type": "object",
            "properties": {"line": {"type": "integer"}, "why": {"type": "string"}},
            "required": ["line", "why"]}}},
    "required": ["findings", "needed"],
}
PROMPT = """You check one file for one rule: code never guards against what the code it calls already rules out.

A guard is any code written for a case: a null or empty check, a size check, a loop over pages, a retry, a
fallback, a deduplication, a second lookup, a type check, a cross-check of a field the callee already filtered on,
a "just in case" branch. The contract is what the callee promises: its types, its documentation, its
specification, its body. Below are the contracts this file's calls lead to: the OpenAPI specification's
descriptions of the schemas and operations it names, and the doc comments and bodies of the functions it calls
elsewhere in the repository. When they leave a case open, read further with Read, Grep and Glob: the
specification, the callee, the generated client.

Follow a contract to its consequences. When it bounds a result (a unique key: at most one row; a non-null
return; a sorted list; a closed set of values), every guard for what lies outside the bound is a finding: paging
and its page limit, cursor checks, a "more than a page" check, deduplication, a re-check of a field the request
already filtered on, a null check of what can't be null.

Report a guard only when you can quote the contract that rules its case out, and say where the quote is. A case
the contract leaves open is not a finding. Not style, not naming, not formatting. A test that asserts what the
contract promises is not a finding; a test that sets up or checks a case the contract rules out is.

For each finding: the line in this file, the function, the guard (what the code checks, in a few words), the
contract (the quote and its file), and the fix: the simpler code, in a sentence or two. No findings: an empty list.

=== The file: {path} ===
{numbered}

=== The contracts its calls lead to ===
{context}

=== The project's specification, where it names what this file names ===
{spec}
A specification is a contract: a field it lists for an event, a message or a record, not marked optional, is
always there and has the form it gives. Read more of it with Grep and Read.

=== What to judge ===
Judge only lines {first} to {last}, and there only the functions on these lines: {ranges}.
Each line below may hold a guard. Go through them one by one, in order, and give each a verdict; none may be
skipped. Ask of each: what case is it written for? Then find what decides it: who calls this function and with
what, every place this value is written, what the type allows. Values set together are null together. A value
every caller passes, a list every producer sorts or de-duplicates, a key written in one place only, a library's
documented return all rule a case out. Read the callers and the producers with Grep and Read before you answer;
don't guess from this file alone.
A line whose case is ruled out goes to "findings", as described above. Every other line goes to "needed", with the
place that can really produce the case, or "a real branch", in a few words. A guard on a line that isn't listed is
a finding too.
Lines: {lines}
"""


def read(path):
    try:
        return open(path, encoding='utf-8').read()
    except (OSError, UnicodeDecodeError):
        return ''


# ---- The first layer: the compilers' and linters' own rules -------------------------------------------------

def settings_findings(tracked):
    """Each language present in the repository has its redundant-condition rule on, as an error."""
    def has(*exts):
        return any(f.endswith(exts) for f in tracked)

    def grep(names, pattern):
        rx = re.compile(pattern)
        return any(rx.search(read(f)) for f in tracked if os.path.basename(f) in names or f.endswith(tuple(n for n in names if n.startswith('.'))))

    out = []
    if has('.ts', '.tsx') and 'package.json' in tracked:
        eslint = ('eslint.config.js', 'eslint.config.mjs', 'eslint.config.cjs', 'eslint.config.ts', '.eslintrc',
                  '.eslintrc.json', '.eslintrc.js', '.eslintrc.cjs', '.eslintrc.yml', '.eslintrc.yaml')
        if not grep(eslint, r'no-unnecessary-condition[\'"]?\s*:\s*\[?\s*[\'"]?(error|2)\b'):
            out.append("TypeScript: ESLint's @typescript-eslint/no-unnecessary-condition isn't on as an error. Fix: add "
                       "'@typescript-eslint/no-unnecessary-condition': 'error' to the ESLint config (it needs typed linting).")
    if has('.kt', '.kts') and any(f.endswith(('.gradle.kts', '.gradle')) for f in tracked):
        if not grep(('.gradle.kts', '.gradle', 'gradle.properties'), r'allWarningsAsErrors\s*(=|\.set\()\s*true'):
            out.append("Kotlin: warnings aren't errors, so a senseless null check or a useless elvis compiles. Fix: "
                       "kotlin { compilerOptions { allWarningsAsErrors.set(true) } } in the build.")
    if has('.swift') and any(f.endswith(('project.pbxproj', 'project.yml', 'Package.swift')) for f in tracked):
        if not grep(('project.pbxproj', 'project.yml', 'Package.swift'),
                    r'SWIFT_TREAT_WARNINGS_AS_ERRORS\s*[:=]\s*"?(YES|true)|-warnings-as-errors|treatAllWarnings\(as: \.error\)'):
            out.append("Swift: warnings aren't errors, so comparing a non-optional to nil compiles. Fix: "
                       "SWIFT_TREAT_WARNINGS_AS_ERRORS = YES in the project's build settings.")
    if has('.java') and any(os.path.basename(f) in ('pom.xml', 'build.gradle', 'build.gradle.kts') for f in tracked):
        builds = ('pom.xml', 'build.gradle', 'build.gradle.kts')
        missing = [name for name, rx in (('Error Prone', r'(?i)error_?prone'), ('NullAway', r'NullAway'),
                                         ('-Werror', r'-Werror|<failOnWarning>\s*true'))
                   if not grep(builds, rx)]
        if missing:
            out.append(f"Java: {', '.join(missing)} missing from the build, so nullness isn't part of the types and a "
                       "redundant check can't be seen. Fix: the Error Prone compiler plugin with NullAway "
                       "(-XepOpt:NullAway:AnnotatedPackages=<your package>) and -Werror.")
    return out


# ---- The second layer: the contracts a file's calls lead to ---------------------------------------------------

def openapi_index(tracked):
    """Named blocks of every OpenAPI or Swagger specification in the repository: schema name -> text, and
    operationId -> the operation's text."""
    schemas, operations = {}, {}
    for f in tracked:
        if not f.endswith(('.yaml', '.yml', '.json')):
            continue
        text = read(f)
        head = text[:3000]
        if not re.search(r'(?m)^\s*["\']?(openapi|swagger)["\']?\s*:', head):
            continue
        if f.endswith('.json'):
            try:
                doc = json.loads(text)
            except ValueError:
                continue
            for name, block in {**doc.get('definitions', {}), **doc.get('components', {}).get('schemas', {})}.items():
                schemas.setdefault(name, []).append(f"{f}, schema {name}:\n{json.dumps(block, indent=1)[:6000]}")
            for path, ops in doc.get('paths', {}).items():
                for method, op in (ops.items() if isinstance(ops, dict) else []):
                    if isinstance(op, dict) and op.get('operationId'):
                        operations.setdefault(op['operationId'], []).append(f"{f}, {method.upper()} {path}:\n{json.dumps(op, indent=1)[:6000]}")
            continue
        lines = text.split('\n')
        indent = lambda ln: len(ln) - len(ln.lstrip(' '))  # noqa: E731
        block = lambda i: '\n'.join([lines[i]] + [ln for ln in _children(lines, i, indent)])[:6000]  # noqa: E731
        for i, ln in enumerate(lines):
            m = re.match(r'^(\s*)(schemas|definitions):\s*$', ln)
            if m:
                child = None
                for j in range(i + 1, len(lines)):
                    if not lines[j].strip() or lines[j].lstrip().startswith('#'):
                        continue
                    if indent(lines[j]) <= len(m.group(1)):
                        break
                    child = child if child is not None else indent(lines[j])
                    k = re.match(r'^\s*["\']?([\w.-]+)["\']?:\s*$', lines[j])
                    if indent(lines[j]) == child and k:
                        schemas.setdefault(k.group(1), []).append(f"{f}, schema {k.group(1)}:\n{block(j)}")
            o = re.match(r'^(\s*)operationId:\s*["\']?([\w.-]+)', ln)
            if o:
                j = i - 1
                while j >= 0 and (not lines[j].strip() or indent(lines[j]) >= len(o.group(1))):
                    j -= 1
                if j >= 0:
                    operations.setdefault(o.group(2), []).append(f"{f}, operation {o.group(2)}:\n{block(j)}")
    return schemas, operations


def _children(lines, i, indent):
    base = indent(lines[i])
    for ln in lines[i + 1:]:
        if ln.strip() and indent(ln) <= base:
            return
        yield ln


def function_index(code_files):
    """Every function in the repository's code: name -> [(path, doc and source)]."""
    index = {}
    for path in code_files:
        lang = code_scan.LANG.get(os.path.splitext(path)[1])
        text = read(path) if lang else ''
        if not text:
            continue
        raw = text.split('\n')
        for f in code_scan.functions(text, lang):
            doc_from = f.line - 1
            while doc_from > 0 and re.match(r'\s*(//|/\*|\*|#|@)', raw[doc_from - 1]):
                doc_from -= 1
            src = '\n'.join(raw[doc_from:min(f.end, f.line + 60)])
            index.setdefault(f.name, []).append((path, f"{path}:{f.line}, {f.name}:\n{src}"))
    return index


def context_for(path, text, lang, schemas, operations, functions):
    stripped = code_scan.strip(text, lang)
    words = set(re.findall(r'[A-Za-z_$][\w$]*', stripped))
    parts = [b for name in sorted(words & set(schemas)) for b in schemas[name]]
    parts += [b for name in sorted(words & set(operations)) for b in operations[name]]
    own = {f.name for f in code_scan.functions(text, lang)}
    calls = {}
    for m in CALL.finditer(stripped):
        name = m.group(1)
        if name not in code_scan.KEYWORDS and name not in own:
            calls[name] = calls.get(name, 0) + 1
    for name in sorted(calls, key=lambda n: -calls[n]):
        defs = [src for where, src in functions.get(name, []) if where != path]
        if 0 < len(defs) <= 3:
            parts += defs
    out, size = [], 0
    for p in parts:
        if size + len(p) > CONTEXT_LIMIT:
            out.append(f"(more contracts left out: the context's limit is {CONTEXT_LIMIT} characters; read further with the tools)")
            break
        out.append(p)
        size += len(p)
    return '\n\n'.join(out) or '(none found in the repository: read further with the tools if a call needs it)'


def spec_context(text, specs):
    """The lines of the project's specifications that name what the file names: the snake_case keys it reads and
    writes, the types. The lines that name the most come first."""
    names = set(re.findall(r'["\']([a-z][a-z0-9]*(?:_[a-z0-9]+)+)["\']', text))
    names |= {w.lower() for w in re.findall(r'\b[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)+\b', text)}
    names |= set(re.findall(r'\b[A-Z][a-z]+(?:[A-Z][a-z0-9]+)+\b', text))
    hits = []
    for f in specs:
        for i, ln in enumerate(read(f).split('\n')):
            n = len(names & set(re.findall(r'\w+', ln)))
            if n:
                hits.append((n, f"{f}:{i + 1}: {ln[:1500]}"))
    out, size = [], 0
    for _, ln in sorted(hits, key=lambda h: -h[0]):
        if size + len(ln) > SPEC_LIMIT:
            break
        out.append(ln)
        size += len(ln)
    return '\n'.join(out) or '(none names it)'


def ask(prompt, model, timeout):
    """The model's answer, or an error string. The child's own hooks are told who it is, so the practices hook
    inside it doesn't call this check again."""
    cmd = ['claude', '-p', '--output-format', 'json', '--json-schema', json.dumps(SCHEMA),
           '--tools', 'Read,Grep,Glob', '--allowedTools', 'Read,Grep,Glob', '--no-session-persistence',
           # --tools limits the built-in tools only: without this, each call carries every MCP server's (201,344
           # tokens of context on one machine, 16,019 with it; 2026-11-30).
           '--strict-mcp-config']
    if model:
        cmd += ['--model', model]
    env = dict(os.environ, PRACTICES_CONTRACTS_CHILD='1')
    try:
        run = subprocess.run(cmd, input=prompt, capture_output=True, text=True, timeout=timeout, env=env)
    except subprocess.TimeoutExpired:
        return None, f"the model didn't answer within {timeout} s (CONTRACTS_TIMEOUT)"
    except OSError as e:
        return None, f"the claude CLI couldn't run: {e}"
    if run.returncode != 0:
        return None, f"the claude CLI failed ({run.returncode}): {(run.stderr or run.stdout).strip()[:300]}"
    try:
        out = json.loads(run.stdout)
        if out.get('is_error'):
            return None, f"the model answered with an error: {str(out.get('result'))[:300]}"
        data = out.get('structured_output')
        if data is None:
            data = json.loads(out.get('result') or '{}')
        return {'findings': [f for f in data.get('findings', []) if isinstance(f, dict)],
                'needed': [f for f in data.get('needed', []) if isinstance(f, dict)]}, None
    except (ValueError, AttributeError) as e:
        return None, f"the model's answer isn't the findings' JSON ({e}): {run.stdout[:200]}"


def kept(prompt, path, model, cache):
    """Where the answer to the prompt is kept."""
    return os.path.join(cache, hashlib.sha256('\0'.join((VERSION, model, path, prompt)).encode()).hexdigest() + '.json')


def asked_once(prompt, path, model, cache, timeout):
    """The cached answer to the prompt, or the model's, cached."""
    hit = kept(prompt, path, model, cache)
    if os.path.isfile(hit):
        try:
            return json.load(open(hit, encoding='utf-8')), None
        except ValueError:
            pass
    answer, err = ask(prompt, model, timeout)
    if not err:
        os.makedirs(cache, exist_ok=True)
        with open(hit, 'w', encoding='utf-8') as f:
            json.dump(answer, f)
    return answer, err


def units(text, lang):
    """The functions' line ranges, and the text of each."""
    lines = text.split('\n')
    squeeze = lambda a, b: '\n'.join(x.strip() for x in lines[a - 1:b] if x.strip())  # noqa: E731
    return [(f.line, f.end, squeeze(f.line, f.end)) for f in code_scan.functions(text, lang)]


def head_text(path):
    run = subprocess.run(['git', 'show', f'HEAD:{path}'], capture_output=True, text=True)
    return run.stdout if run.returncode == 0 else ''


def changed_lines(path, text, lang):
    """The lines to judge of a file that has a version in HEAD: its functions that aren't there, and the lines
    outside any function that aren't."""
    old = head_text(path)
    old_units, old_lines = {u[2] for u in units(old, lang)}, {x.strip() for x in old.split('\n')}
    inside, changed = set(), set()
    for a, b, body in units(text, lang):
        inside |= set(range(a, b + 1))
        if body not in old_units:
            changed |= set(range(a, b + 1))
    for i, ln in enumerate(text.split('\n')):
        if i + 1 not in inside and ln.strip() and ln.strip() not in old_lines:
            changed.add(i + 1)
    return changed


def ranges_of(lines):
    out = []
    for n in sorted(lines):
        if out and out[-1][1] == n - 1:
            out[-1][1] = n
        else:
            out.append([n, n])
    return ', '.join(f"{a}-{b}" if b > a else str(a) for a, b in out)


def parts_of(lines, text, lang, size):
    """The judged lines in parts: (candidates, first line, last line) of each, together every judged line."""
    code = code_scan.strip(text, lang).split('\n')
    cand = [n for n in sorted(lines) if n <= len(code) and CANDIDATE.search(code[n - 1])]
    if not cand:
        return [([], min(lines), max(lines))]
    chunks = [cand[i:i + size] for i in range(0, len(cand), size)]
    starts = [min(lines)] + [c[0] for c in chunks[1:]]
    ends = [c[0] - 1 for c in chunks[1:]] + [max(lines)]
    return list(zip(chunks, starts, ends))


@dataclass(frozen=True)
class Part:
    """Some of a file's judged lines, asked about in one call."""
    base: str
    cand: list
    mine: set
    first: int
    last: int

    def prompt(self, todo):
        return (self.base.replace('{first}', str(self.first)).replace('{last}', str(self.last)).replace('{ranges}', ranges_of(self.mine))
                .replace('{lines}', ', '.join(map(str, todo)) or '(none listed: look for a call made as a guard)'))


def file_parts(path, env):
    lang = code_scan.LANG.get(os.path.splitext(path)[1])
    text = read(path)
    if not lang or not text.strip():
        return []
    all_lines = set(range(1, text.count('\n') + 2))
    lines = all_lines if env['whole'] else changed_lines(path, text, lang)
    if not any(text.split('\n')[n - 1].strip() for n in lines):
        return []
    base = (PROMPT.replace('{path}', path)
            .replace('{numbered}', '\n'.join(f"{i + 1:5} {ln}" for i, ln in enumerate(text.split('\n'))))
            .replace('{context}', context_for(path, text, lang, env['schemas'], env['operations'], env['functions']))
            .replace('{spec}', spec_context(text, env['specs'])))
    return [Part(base, cand, {n for n in lines if first <= n <= last}, first, last)
            for cand, first, last in parts_of(lines, text, lang, env['part'])]


def audit(path, parts, env):
    """The file's findings on the lines asked about, or an error."""
    found = {}
    for part in parts:
        todo = part.cand
        for attempt in (1, 2):
            answer, err = asked_once(part.prompt(todo), path, env['model'], env['cache'], env['timeout'])
            if err:
                return path, None, err
            for f in answer['findings']:
                if f.get('line') in part.mine:
                    found.setdefault(f['line'], f)
            todo = sorted(set(todo) - {f.get('line') for f in answer['findings'] + answer['needed']})
            if not todo:
                break
        if todo:
            return path, None, f"the model gave no verdict on lines {', '.join(map(str, todo))}, asked twice"
    return path, [found[n] for n in sorted(found)], None


def read_baseline(baseline):
    """The known guards: (path, line's text) with how many, and the older form's counts per file."""
    known, counts = collections.Counter(), {}
    for line in read(baseline).split('\n') if baseline else []:
        if not line.strip() or line.startswith('#'):
            continue
        cells = line.split('\t')
        parts = line.split()
        if len(cells) >= 3:
            known[(cells[0], '\t'.join(cells[2:]).strip())] += 1
        elif len(parts) >= 2 and parts[-1].isdigit():
            counts[' '.join(parts[:-1])] = int(parts[-1])
    return known, counts


def function_at(text, lang, line):
    inside = [f for f in code_scan.functions(text, lang) if f.line <= line <= f.end]
    return max(inside, key=lambda f: f.line).name if inside else '(top level)'


def gone(known):
    """Known guards whose line is no longer in its file: their entries go, whatever the model says."""
    out = []
    for (path, line), n in sorted(known.items()):
        have = [x.strip() for x in read(path).split('\n')].count(line)
        if have < n:
            out.append(f"{path}: the guard `{line[:90]}` is gone: remove its line from the baseline.")
    return out


def write_baseline(baseline, found, known):
    """Every guard found, and every known one still in its file: a model's miss never drops one. A row for each,
    also for alike ones, as the check counts each."""
    places = collections.defaultdict(set)
    for path, items in found.items():
        lines = read(path).split('\n')
        for i in items:
            places[(path, lines[i['line'] - 1].strip())].add(i['line'])
    for (path, line), n in known.items():
        held = places[(path, line)]
        alike = [k for k, x in enumerate(read(path).split('\n'), 1) if x.strip() == line and k not in held]
        held.update(alike[:max(0, n - len(held))])
    rows = []
    for (path, line), held in places.items():
        text = read(path)
        lang = code_scan.LANG[os.path.splitext(path)[1]]
        rows += [(path, function_at(text, lang, n), line) for n in held]
    with open(baseline, 'w', encoding='utf-8') as out:
        out.write("# Guards the contracts already rule out (common/simple-code.md): \"path<tab>function<tab>the line\".\n"
                  "# check-contracts fails on a guard that isn't here, and on a line here that its file no longer has.\n"
                  "# Written by check-contracts --write-baseline; a line goes when its guard goes; empty, delete the file.\n")
        for row in sorted(rows):
            out.write('\t'.join(row) + '\n')
    return len(rows)


def new_guards(path, items, known):
    """The findings the baseline doesn't hold, by their line's text."""
    lines = read(path).split('\n')
    left = collections.Counter({k: n for k, n in known.items() if k[0] == path})
    out = []
    for i in items:
        key = (path, lines[i['line'] - 1].strip())
        if left[key] > 0:
            left[key] -= 1
        else:
            out.append(i)
    return out


# What a call took, measured over six files (2026-11-30).
TOKENS = 90_000
MARK = re.compile(r'practices-allow contracts:\s*(.*?)\s*(\*/|-->|$)')


def unmarked(path, items):
    """The findings outside a function marked `practices-allow contracts: <reason>` (on its line or the three
    above, the reason three words or more)."""
    text = read(path)
    raw = text.split('\n')
    marked = []
    for f in code_scan.functions(text, code_scan.LANG[os.path.splitext(path)[1]]):
        for ln in range(max(1, f.line - 3), f.line + 1):
            m = MARK.search(raw[ln - 1])
            if m and len(m.group(1).split()) >= 3:
                marked.append((f.line, f.end))
    return [i for i in items if not any(a <= int(i.get('line') or 0) <= b for a, b in marked)]


def say(path, i):
    return (f"{path}:{i.get('line')} {i.get('function')}: guards {i.get('guard')}, which the contract "
            f"rules out ({i.get('contract')}). Fix: {i.get('fix')}")


def gather(files, tracked, specs, cache, whole):
    """Every file's findings, and the files that couldn't be judged."""
    if not files:
        return {}, []
    if not shutil.which('claude'):
        return {}, ["the claude CLI isn't installed, so the contracts are unread: install Claude Code (the check fails closed)."]
    schemas, operations = openapi_index(tracked)
    code = [f for f in tracked if code_scan.LANG.get(os.path.splitext(f)[1])]
    env = {'schemas': schemas, 'operations': operations, 'functions': function_index(code), 'specs': specs, 'cache': cache, 'whole': whole,
           'model': os.environ.get('CONTRACTS_MODEL', ''), 'timeout': int(os.environ.get('CONTRACTS_TIMEOUT') or 300),
           'part': max(1, int(os.environ.get('CONTRACTS_PART') or 25))}
    parts = {p: file_parts(p, env) for p in files}
    calls = sum(not os.path.isfile(kept(part.prompt(part.cand), p, env['model'], cache)) for p in files for part in parts[p])
    most = int(os.environ.get('CONTRACTS_CALLS') or 20)
    if calls > most:
        return {}, [f"this would ask the model {calls} times, about {calls * TOKENS:,} tokens, and {most} is the most for one run (CONTRACTS_CALLS). "
                    f"Nothing was asked. Commit fewer files at once; or, when the person whose limit it is says yes, run it with CONTRACTS_CALLS={calls}."]
    found, errors = {}, []
    with concurrent.futures.ThreadPoolExecutor(max(1, int(os.environ.get('CONTRACTS_JOBS') or 4))) as pool:
        for path, items, err in pool.map(lambda p: audit(p, parts[p], env), files):
            if err:
                errors.append(f"{path}: {err}")
            elif items and unmarked(path, items):
                found[path] = unmarked(path, items)
    return found, errors


def judged(found, files, known, counts, baseline, whole):
    """The findings over the baseline, and what the baseline must drop."""
    findings, ratchet = [], gone(known)
    for path in sorted(set(found) | (set(counts) & set(files))):
        items = new_guards(path, found.get(path, []), known)
        have, may = len(items), counts.get(path)
        if may is None:
            findings += [say(path, i) for i in items]
        elif have > may:
            ratchet.append(f"{path}: {have} findings, more than the {may} {baseline} allows: fix the new ones (below).")
            findings += [say(path, i) for i in items]
        elif have < may and whole:
            ratchet.append(f"{path}: down to {have}: lower its number in {baseline} to {have}" + (", or remove its line." if have == 0 else "."))
    return findings, ratchet


def main(argv):
    opts = {'--files': '', '--all': '', '--specs': '', '--baseline': '', '--cache': ''}
    flags = set()
    while argv:
        a = argv.pop(0)
        if a in opts:
            opts[a] = argv.pop(0) if argv else ''
        elif a in ('--whole', '--write-baseline', '--settings-only'):
            flags.add(a)
        else:
            print(f"contracts-audit.py: unknown argument {a}", file=sys.stderr)
            return 2
    lst = lambda p: [x for x in read(p).split('\n') if x] if p else []  # noqa: E731
    files, tracked = lst(opts['--files']), lst(opts['--all'])
    asking = [] if '--settings-only' in flags else files
    whole = '--whole' in flags or '--write-baseline' in flags
    found, errors = gather(asking, tracked, lst(opts['--specs']), opts['--cache'], whole)
    baseline = opts['--baseline']
    known, counts = read_baseline(baseline)
    if '--write-baseline' in flags and errors:
        print("check-contracts: no baseline written, as some files couldn't be read:")
        for e in errors:
            print(f"  - {e}")
        return 2
    if '--write-baseline' in flags:
        n = write_baseline(baseline, found, known)
        print(f"check-contracts: wrote {baseline}, {n} known guards.")
        return 0
    findings, ratchet = judged(found, asking, known, counts, baseline, whole)
    findings = settings_findings(tracked) + findings
    if errors:
        print("check-contracts could not read the contracts of these, so it can't say they are clean (it fails closed):")
        for e in errors:
            print(f"  - {e}")
    total = len(findings) + len(ratchet)
    if total:
        print(f"\n[contracts] {total} finding{'s' if total > 1 else ''}. Rule: {RULE} ({DOC}).")
        print("  Fix: delete the guard and write the simple code the contract allows; a case the contract leaves open stays.")
        print("  A deliberate exception: mark the function's line or one of the three above, practices-allow contracts: <the reason>.")
        for line in ratchet + findings:
            print(f"  - {line}")
    asked = '' if '--settings-only' in flags else f"{len(files)} code files asked about, "
    print(f"\ncheck-contracts: {asked}{total or 'no'} finding{'s' if total != 1 else ''}.")
    return 2 if errors else 1 if total else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
