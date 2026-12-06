"""What check-cost and bench share (common/gates.md, "A check is benchmarked before it ships"): which files a check runs, their
hash, and which of their lines ask a model. Python 3, standard library only."""
import hashlib
import os
import re
from dataclasses import dataclass

# Orchestrators run other checks; each of those has its own row.
ORCHESTRATORS = {'lint', 'claude-hook'}
# A model's CLI in print mode, as a shell line, a Python list or a JavaScript spawn.
CLI = re.compile(r"""(?:^|[\s'"(\[`$/])(?:claude|codex|gemini|ollama|llm)['"]?\s*[,\[(\s]+\s*['"]?(?:-p\b|--print\b|exec\b|run\b|prompt\b)""")
# practices-allow cost: the pattern that finds one, not a call
API = re.compile(r'api\.anthropic\.com|api\.openai\.com|generativelanguage\.googleapis|\b(?:import|from)\s+(?:anthropic|openai)\b|@anthropic-ai/|from ["\']openai')
SHARED = 'lib.sh'
SCRIPTS = {'.sh', '.bash', '.zsh', '.mjs', '.cjs', '.js', '.ts', '.mts', '.py'}
MARK = re.compile(r'practices-allow cost:\s*(.*?)\s*(\*/|-->|$)')
NEAR = 14


@dataclass(frozen=True)
class Asked:
    line: int
    metered: bool      # through a CLI bench can meter
    reason: str        # why it is an exception; None when it isn't marked


def code_lines(text):
    for n, line in enumerate(text.split('\n'), 1):
        if not re.match(r'\s*(?:#|//|\*|/\*)', line):
            yield n, line


def asks(text):
    """The lines that ask a model."""
    raw = text.split('\n')
    return [Asked(n, not API.search(line), reason(raw, n)) for n, line in code_lines(text) if CLI.search(line) or API.search(line)]


def reason(raw, line):
    """Why a line is marked an exception, on it or the one above; None when it isn't marked."""
    marks = [MARK.search(raw[n - 1]) for n in (line, line - 1) if n > 0]
    return next((m.group(1) for m in marks if m), None)


def asks_model(text):
    return any(a.reason is None for a in asks(text))


def near(text, line):
    """The code around a line: a call's own flags, its comments left out."""
    return '\n'.join(s for n, s in code_lines(text) if abs(n - line) <= NEAR)


def runs(path, code):
    """Whether the code runs or imports the file: its name with the ending, a module's import, or a path to a command."""
    base = os.path.basename(path)
    stem, ending = os.path.splitext(base)
    name = re.escape(base)
    if not ending:
        return bool(re.search(r'(?:/|["\'])%s(?=["\'\s)]|$)' % name, code, re.M))
    module = ending == '.py' and re.search(r'^\s*(?:import|from)\s+%s\b' % re.escape(stem), code, re.M)
    return bool(module or re.search(r'(?<![\w.-])%s\b' % name, code))


def code(text):
    """The text without its comments and Python's docstrings."""
    return '\n'.join(re.sub(r'\s+(?:#|//)\s.*$', '', s) for _, s in code_lines(re.sub(r'"""(?:.|\n)*?"""', '', text)))


def is_script(path):
    """A shell, JavaScript or Python file, as lib.sh's scratch_files lists them: by its ending, or its first line."""
    ending = os.path.splitext(path)[1]
    if ending:
        return ending in SCRIPTS
    with open(path, 'rb') as f:
        return f.read(2) == b'#!'


def covered(check, files, read):
    """The check, and every file of its folder it runs, at any depth. Another check it calls has its own row."""
    out, todo = [], [check]
    beside = [f for f in files if os.path.dirname(f).startswith(os.path.dirname(check)) and f != check]
    while todo:
        path = todo.pop()
        if path in out:
            continue
        out.append(path)
        text = code(read(path))
        todo += [f for f in beside if runs(f, text) and os.path.basename(f) not in ORCHESTRATORS
                 and not os.path.basename(f).startswith('check-') and os.path.basename(f) != SHARED]
    # Every check reads the shared settings; only a model's are part of what a check costs.
    if any(asks_model(read(p)) for p in out):
        out += [f for f in files if os.path.basename(f) == SHARED and os.path.dirname(f) == os.path.dirname(check)]
    return sorted(out)


def digest(paths, read):
    h = hashlib.sha256()
    for p in paths:
        h.update(p.encode() + b'\0' + read(p).encode() + b'\0')
    return h.hexdigest()[:16]


# One row of the costs file (COSTS), tab separated in this order.
FIELDS = ('check', 'hash', 'date', 'files', 'first_s', 'again_s', 'calls', 'calls_again', 'turns', 'turn_tokens', 'tokens', 'why', 'seal')


@dataclass(frozen=True)
class Row:
    check: str
    hash: str
    date: str
    files: int           # in the project it was measured on
    first_s: float       # in a fresh clone, nothing kept
    again_s: float       # at once after, nothing changed
    calls: int
    calls_again: int
    turns: int
    turn_tokens: int     # the context of one turn, of the call with the most
    tokens: int          # in, cached and out, of the dearest call
    why: str

    def line(self):
        cells = [str(getattr(self, f)) for f in FIELDS[:-1]]
        return '\t'.join([*cells, seal(cells)])


def seal(cells):
    """What bench puts after a row, so a number typed by hand shows."""
    return hashlib.sha256('\t'.join(cells).encode()).hexdigest()[:8]


def rows(text):
    """The costs file's rows, by check, and the lines that aren't one."""
    out, bad = {}, []
    for n, line in enumerate(text.split('\n'), 1):
        if not line.strip() or line.startswith('#'):
            continue
        cell = line.split('\t')
        try:
            row = Row(cell[0], cell[1], cell[2], int(cell[3]), float(cell[4]), float(cell[5]), *map(int, cell[6:11]), cell[11])
        except (IndexError, ValueError):
            bad.append(n)
            continue
        if cell[12:] != [seal(cell[:12])]:
            bad.append(n)
            continue
        out[row.check] = row
    return out, bad
