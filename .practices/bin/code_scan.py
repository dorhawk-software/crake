"""Functions in source code, and what check-simple measures in each (common/simple-code.md).

Python 3, standard library only. Python files are read with `ast`. Java, Kotlin, Swift, JavaScript, TypeScript,
Rust and Go are read from their braces: comments and string contents are blanked first (newlines kept), so a
brace, a keyword or a name inside them is never read as code. Shared by simple-audit.py and contracts-audit.py.
"""
import ast
import re
from dataclasses import dataclass, field

LANG = {
    '.java': 'java', '.kt': 'kotlin', '.kts': 'kotlin', '.swift': 'swift', '.rs': 'rust', '.go': 'go',
    '.js': 'js', '.jsx': 'js', '.mjs': 'js', '.cjs': 'js', '.ts': 'ts', '.tsx': 'ts', '.mts': 'ts', '.cts': 'ts',
    '.py': 'python',
}
NESTED_COMMENTS = {'kotlin', 'swift', 'rust'}
KEYWORDS = set('if else for while do switch when match try catch finally guard repeat loop select return throw new '
               'case default break continue in is as fn fun func function let var val const sizeof typeof await '
               'yield super this self init synchronized defer go unsafe where'.split())
CONTROL = re.compile(r'\b(if|else|for|while|do|switch|when|match|try|catch|finally|repeat|loop|select)\b')
# Types whose members a function may read without taking the member instead: the language's own values.
BUILTIN = set('String string str Int Integer int Long long Short short Byte byte Double double Float float Boolean '
              'boolean bool Bool Char char Character Number number BigDecimal BigInteger Any any Object object unknown '
              'List list Set set Map map Dict dict Array array Collection Iterable Sequence Optional Option Result Vec '
              'HashMap HashSet ArrayList MutableList MutableMap MutableSet Date LocalDate LocalDateTime Instant '
              'Duration UUID URL URI Data CGFloat CGSize CGPoint CGRect tuple bytes Path PathBuf usize isize u8 u16 '
              'u32 u64 i8 i16 i32 i64 f32 f64 Record Partial Readonly Promise Uint8Array'.split())


@dataclass
class Param:
    name: str
    type: str


@dataclass
class Function:
    name: str
    line: int                  # the header's first line, from 1
    end: int                   # the closing brace's line
    params: list
    lines: int = 0             # lines of code: non-blank once comments are blanked
    ccn: int = 1
    nesting: int = 0
    override: bool = False
    one_field: list = field(default_factory=list)   # (param, member): the parameter read for one member only
    wrapped: str = ''          # '' or the early-return finding: 'wraps' or 'else-returns'
    body: str = ''             # the stripped body, for contracts-audit.py


INTERP = {'kotlin': '${', 'swift': '\\(', 'js': '${', 'ts': '${'}


def _string_end(src: str, i: int, lang: str, interp: bool):
    """A one-quote string opening at i: (its closing quote's index, the code ranges interpolated inside it). With
    `interp`, the code between `${`/`\\(` and its bracket is read past, quotes and all."""
    quote, j, n, code = src[i], i + 1, len(src), []
    mark = INTERP.get(lang, '') if interp and (quote == '`' or lang in ('kotlin', 'swift')) else ''
    while j < n and src[j] != quote:
        if mark and src.startswith(mark, j):
            k = _interp_end(src, j + len(mark), lang, mark[-1])
            code.append((j + len(mark), k)); j = k + 1
            continue
        if src[j] == '\\':
            j += 1
        elif src[j] == '\n' and quote != '`':
            break
        j += 1
    return j, code


def _interp_end(src: str, j: int, lang: str, open_c: str) -> int:
    """The index of the bracket closing an interpolation whose code starts at j."""
    close_c, depth = {'{': '}', '(': ')'}[open_c], 1
    while j < len(src):
        if src[j] == '"' or src[j] == '`' and lang in ('js', 'ts'):
            j = _string_end(src, j, lang, True)[0]
        elif src[j] == open_c:
            depth += 1
        elif src[j] == close_c:
            depth -= 1
            if not depth:
                return j
        elif src[j] == '\n':
            return j
        j += 1
    return j


def strip(src: str, lang: str, interp: bool = False) -> str:
    """Comments and string contents blanked to spaces, newlines kept; the quotes stay. With `interp`, code inside
    an interpolation (`${…}`, `\\(…)`) is kept as code."""
    out, i, n = [], 0, len(src)
    keep = lambda s: ''.join('\n' if c == '\n' else ' ' for c in s)
    while i < n:
        c = src[i]
        two = src[i:i + 2]
        if two == '//':
            j = src.find('\n', i)
            j = n if j < 0 else j
            out.append(keep(src[i:j])); i = j
        elif two == '/*':
            depth, j = 1, i + 2
            while j < n and depth:
                if src.startswith('/*', j) and lang in NESTED_COMMENTS:
                    depth += 1; j += 2
                elif src.startswith('*/', j):
                    depth -= 1; j += 2
                else:
                    j += 1
            out.append(keep(src[i:j])); i = j
        elif src.startswith('"""', i) and lang in ('kotlin', 'swift', 'java'):
            j = src.find('"""', i + 3)
            j = n if j < 0 else j + 3
            out.append('"' + keep(src[i + 1:j - 1]) + '"'); i = j
        elif c == 'r' and lang == 'rust' and re.match(r'r#*"', src[i:i + 8]) and (i == 0 or not src[i - 1].isalnum()):
            hashes = re.match(r'r(#*)"', src[i:]).group(1)
            j = src.find('"' + hashes, i + 2 + len(hashes))
            j = n if j < 0 else j + 1 + len(hashes)
            out.append(keep(src[i:j])); i = j
        elif c == '"' or c == '`' and lang in ('js', 'ts', 'go') or c == "'" and lang in ('js', 'ts', 'java', 'kotlin', 'go', 'python'):
            j, code = _string_end(src, i, lang, interp)
            inner, at = [], i + 1
            for a, b in code:
                inner += [keep(src[at:a]), strip(src[a:b], lang, True)]; at = b
            inner.append(keep(src[at:j]))
            out.append(c + ''.join(inner) + (src[j] if j < n and src[j] in (c, '\n') else '')); i = j + 1
        elif c == "'" and lang == 'rust':
            m = re.match(r"'(\\.[^']*|[^\\'])'", src[i:])
            if m:
                out.append("'" + keep(m.group(0)[1:-1]) + "'"); i += len(m.group(0))
            else:
                out.append(c); i += 1     # a lifetime
        else:
            out.append(c); i += 1
    return ''.join(out)


def match_close(s: str, i: int, open_c: str, close_c: str) -> int:
    """The index of the bracket closing the one at s[i]; len(s) when it never closes."""
    depth = 0
    for j in range(i, len(s)):
        if s[j] == open_c:
            depth += 1
        elif s[j] == close_c:
            depth -= 1
            if depth == 0:
                return j
    return len(s)


def split_top(s: str) -> list:
    """s split at commas outside brackets."""
    parts, depth, cur, i = [], 0, '', 0
    while i < len(s):
        c = s[i]
        if s.startswith('->', i) or s.startswith('=>', i):
            cur += s[i:i + 2]; i += 2; continue
        if c in '([{<':
            depth += 1
        elif c in ')]}>':
            depth -= 1
        if c == ',' and depth == 0:
            parts.append(cur); cur = ''
        else:
            cur += c
        i += 1
    if cur.strip():
        parts.append(cur)
    return [p.strip() for p in parts if p.strip()]


IDENT = r'[A-Za-z_$][\w$]*'
HEADERS = {
    'kotlin': re.compile(r'\bfun\s+(?:<[^>]*>\s*)?(?:[\w.<>?]+\.)?(`[^`]+`|' + IDENT + r')\s*\('),
    'swift': re.compile(r'\b(?:func\s+(' + IDENT + r'|[^\s(<]+)\s*(?:<[^>{]*>)?\s*\(|(init)[?!]?\s*(?:<[^>{]*>)?\s*\()'),
    'rust': re.compile(r'\bfn\s+(' + IDENT + r')\s*(?:<[^{]*?>)?\s*\('),
    'go': re.compile(r'\bfunc\s+(?:\([^)]*\)\s*)?(' + IDENT + r')\s*(?:\[[^\]]*\])?\s*\('),
}
JS_FUNCTION = re.compile(r'\bfunction\s*\*?\s*(' + IDENT + r')?\s*(?:<[^>]*>)?\s*\(')
JS_ARROW = re.compile(r'\b(?:const|let|var)\s+(' + IDENT + r')\s*(?::[^=]+)?=\s*(?:async\s*)?\(')
JS_METHOD = re.compile(r'(?m)^[ \t]*(?:(?:public|private|protected|static|async|readonly|override|get|set)\s+)*(' + IDENT + r')\s*(?:<[^>]*>)?\s*\(')
JAVA_METHOD = re.compile(r'(?<![\w$.@])(' + IDENT + r')\s*\(')
SWIFT_PROPERTY = re.compile(r'\bvar\s+(' + IDENT + r')\s*:\s*[^={\n]+\{')


def _body_open(s: str, close: int, lang: str):
    """After a parameter list's `)` at `close`: the index of the body's `{`, or None (a declaration, an
    expression body, a call)."""
    j = close + 1
    depth = 0
    while j < len(s):
        c = s[j]
        if c in '(<[':
            depth += 1
        elif c in ')>]':
            if s[j - 1:j + 1] in ('->', '=>'):
                pass
            else:
                depth -= 1
        elif depth <= 0:
            if c == '{':
                return j
            if c in ';=' and s[j:j + 2] not in ('=>', '==') or c == '}':
                if lang in ('js', 'ts') and s[j:j + 2] == '=>':
                    pass
                else:
                    return None
            if lang in ('js', 'ts') and s[j:j + 2] == '=>':
                k = j + 2
                while k < len(s) and s[k] in ' \t\n':
                    k += 1
                return k if k < len(s) and s[k] == '{' else None
            if lang == 'java' and not re.match(r'[\s\w.,<>\[\]?]', c):
                return None
            if lang == 'java' and re.match(r'\w', c):
                word = re.match(r'\w+', s[j:]).group(0)
                if word != 'throws' and not re.match(r'[\s\w.,<>\[\]?]*\{', s[j:j + 200]):
                    return None
        j += 1
    return None


def _java_like_decl(s: str, start: int) -> bool:
    """Java: the name at `start` is declared (a type, modifier or generic before it), not called."""
    before = s[max(0, start - 200):start].rstrip()
    if not before:
        return False
    prev = re.search(r'(' + IDENT + r'|[>\]])\s*$', before)
    if not prev:
        return False
    word = prev.group(1)
    return word not in ('new', 'return', 'throw', 'else', 'case', 'yield', 'await', 'in', 'is', 'as')


def _params(text: str, lang: str) -> list:
    out = []
    for part in split_top(text):
        part = re.sub(r'@\w+(\([^)]*\))?\s*', '', part).strip()
        part = re.sub(r'\b(final|vararg|noinline|crossinline|mut|inout|readonly|public|private|protected)\s+', '', part).strip()
        if lang == 'rust' and re.fullmatch(r'&?\s*(\'\w+\s*)?(mut\s+)?self(\s*:.*)?', part):
            continue
        if lang in ('java',):
            m = re.match(r'(.*?)\s*(?:\.\.\.)?\s*(' + IDENT + r')\s*(\[\s*\])*$', part)
            if m:
                out.append(Param(m.group(2), m.group(1).strip()))
        elif lang == 'go':
            m = re.match(r'(' + IDENT + r')\s*(.*)$', part)
            if m:
                out.append(Param(m.group(1), m.group(2).strip()))
        else:
            head, _, typ = part.partition(':')
            head = head.split('=')[0].strip().rstrip('?')
            names = re.findall(IDENT, head)
            if names and not head.startswith(('{', '[', '(')):
                out.append(Param(names[-1].lstrip('.'), typ.split('=')[0].strip()))
    return [p for p in out if p.name not in ('_', 'self', 'this')]


def _ccn(body: str, lang: str) -> int:
    n = 1 + len(re.findall(r'\b(if|for|while|case|catch|guard)\b', body))
    n += body.count('&&') + body.count('||')
    if lang in ('java', 'js', 'ts', 'swift', 'go'):
        n += len(re.findall(r'\s\?\s', body))
    if lang == 'kotlin':
        n += body.count('?:')
        for line in body.split('\n'):
            k = line.find('->')
            if k >= 0 and '{' not in line[:k] and not re.match(r'\s*else\s*$', line[:k]):
                n += 1
    if lang == 'rust':
        n += len([1 for m in re.finditer(r'=>', body) if not re.search(r'(^|[\s|,(])_\s*$', body[max(0, m.start() - 6):m.start()])])
    return n


def _nesting(body: str) -> int:
    """The deepest stack of control blocks (if, loops, switch/when/match, try, catch) inside the body. A lambda
    or a literal adds no level, but the blocks inside it still count. Swift's `guard … else` is the early
    return itself, so it adds none."""
    stack, deepest, last = [], 0, 0
    for i, c in enumerate(body):
        if c in ';{}':
            if c == '{':
                header = body[last:i]
                control = bool(CONTROL.search(header)) and not re.search(r'\bguard\b', header)
                stack.append(control)
                deepest = max(deepest, sum(stack))
            elif c == '}' and stack:
                stack.pop()
            last = i + 1
        elif c == '\n' and not body[last:i].strip():
            last = i + 1
    return deepest


def _one_field(body: str, params: list, lang: str) -> list:
    """Each parameter whose every use reads the same one member: `attempt.getTransactionId()`, `child.name`."""
    out = []
    for p in params:
        base = re.sub(r'[?!\s]|<.*', '', p.type.split('.')[-1]) if p.type else ''
        if not p.type or base in BUILTIN or p.type.strip().startswith(('[', '(', '{', '&[', '&str', 'fn', 'impl', 'dyn')):
            continue
        uses = list(re.finditer(r'(?<![\w$.])' + re.escape(p.name) + r'(?![\w$])', body))
        if not uses:
            continue
        members = set()
        for m in uses:
            rest = body[m.end():m.end() + 120]
            a = re.match(r'\s*(?:\?|!!|!)?\.\s*(' + IDENT + r')(\s*\(\s*\))?(\s*[({])?', rest)
            if not a:
                members = None
                break
            name, empty_call, call = a.group(1), a.group(2), a.group(3)
            if lang == 'java':
                if not (empty_call and re.match(r'(get|is|has)[A-Z]', name)):
                    members = None
                    break
            elif empty_call or call:
                members = None
                break
            members.add(name)
        if members and len(members) == 1:
            out.append((p.name, members.pop()))
    return out


def _top_ifs(body: str) -> list:
    """The body's top-level `if` statements: (start, condition's end, block's `{`, block's `}`, else's
    `{` and `}` or None)."""
    out, depth, i = [], 0, 0
    while i < len(body):
        c = body[i]
        if c in '{([':
            depth += 1
        elif c in '})]':
            depth -= 1
        elif depth == 0 and body.startswith('if', i) and (i == 0 or not re.match(r'[\w$.]', body[i - 1])) \
                and re.match(r'if\b', body[i:]) and not re.search(r'(else|=|return|\()\s*$', body[:i]):
            j = body.find('{', i)
            if j < 0:
                break
            if re.search(r'[;\n]\s*$', body[i:j]) and ';' in body[i:j]:
                i += 2; continue
            k = match_close(body, j, '{', '}')
            m = re.match(r'\s*else\s*\{', body[k + 1:])
            els = None
            if m:
                e = k + 1 + m.end() - 1
                els = (e, match_close(body, e, '{', '}'))
            out.append((i, j, k, els))
            i = (els[1] if els else k) + 1
            continue
        i += 1
    return out


def _wrapped(body: str) -> str:
    lines = lambda s: len([ln for ln in s.split('\n') if ln.strip()])
    total = lines(body)
    ifs = _top_ifs(body)
    if not ifs or total < 6:
        return ''
    start, j, k, els = ifs[-1]
    inner = lines(body[j + 1:k])
    after = body[(els[1] if els else k) + 1:]
    if els is None and not after.strip() and inner >= 5 and inner >= 0.7 * (total - 1):
        return 'wraps'
    if els is not None and not after.strip():
        e_body = body[els[0] + 1:els[1]]
        if lines(e_body) <= 2 and re.search(r'\b(return|throw)\b', e_body) and inner >= 5:
            return 'else-returns'
    return ''


def _line_of(s: str, i: int) -> int:
    return s.count('\n', 0, i) + 1


def functions(src: str, lang: str) -> list:
    if lang == 'python':
        return _python(src)
    s = strip(src, lang)
    found = []
    if lang == 'java':
        cands = [(m.group(1), m.start(1), m.end() - 1) for m in JAVA_METHOD.finditer(s)
                 if m.group(1) not in KEYWORDS and _java_like_decl(s, m.start(1))]
    elif lang in ('js', 'ts'):
        cands = [(m.group(1) or '(anonymous)', m.start(), m.end() - 1) for m in JS_FUNCTION.finditer(s)]
        cands += [(m.group(1), m.start(1), m.end() - 1) for m in JS_ARROW.finditer(s)]
        cands += [(m.group(1), m.start(1), m.end() - 1) for m in JS_METHOD.finditer(s) if m.group(1) not in KEYWORDS]
    else:
        cands = [(m.group(1) or m.group(2) if lang == 'swift' else m.group(1), m.start(), m.end() - 1)
                 for m in HEADERS[lang].finditer(s)]
    seen = set()
    for name, start, popen in sorted(cands, key=lambda c: c[2]):
        if popen in seen:
            continue
        seen.add(popen)
        pclose = match_close(s, popen, '(', ')')
        bopen = _body_open(s, pclose, lang)
        if bopen is None:
            continue
        bclose = match_close(s, bopen, '{', '}')
        found.append(_measure(s, src, name, start, popen, pclose, bopen, bclose, lang))
    if lang == 'swift':
        for m in SWIFT_PROPERTY.finditer(s):
            bopen = m.end() - 1
            bclose = match_close(s, bopen, '{', '}')
            found.append(_measure(s, src, m.group(1), m.start(), None, None, bopen, bclose, lang))
    return sorted(found, key=lambda f: f.line)


def _measure(s, src, name, start, popen, pclose, bopen, bclose, lang) -> Function:
    head_line = _line_of(s, start)
    params = _params(s[popen + 1:pclose], lang) if popen is not None else []
    # The parameters' types as written (string contents are blanked in `s`, never a type's).
    body = s[bopen + 1:bclose]
    text = s[s.rfind('\n', 0, start) + 1:bclose + 1]
    f = Function(name.strip('`'), head_line, _line_of(s, bclose), params)
    f.lines = len([ln for ln in text.split('\n') if ln.strip()])
    f.ccn = _ccn(body, lang)
    f.nesting = _nesting(body)
    before = s[max(0, start - 300):start]
    f.override = bool(re.search(r'@Override\s*(@\w+(\([^)]*\))?\s*)*(\b(public|protected|private|final|static|synchronized)\s+)*[\w<>\[\],.? ]*$', before)) \
        or bool(re.search(r'\boverride\b[^;{}]*$', before))
    if not f.override:
        f.one_field = _one_field(body, params, lang)
    f.wrapped = _wrapped(body)
    f.body = body
    return f


# ---- Python, through ast ----------------------------------------------------------------------------------

def _python(src: str) -> list:
    try:
        tree = ast.parse(src)
    except SyntaxError:
        return []
    lines = src.split('\n')
    out = []
    for node in ast.walk(tree):
        if not isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
            continue
        args = node.args.posonlyargs + node.args.args + node.args.kwonlyargs
        params = [Param(a.arg, ast.unparse(a.annotation) if a.annotation else '') for a in args if a.arg not in ('self', 'cls')]
        f = Function(node.name, node.lineno, node.end_lineno, params)
        code = [ln for ln in lines[node.lineno - 1:node.end_lineno] if ln.strip() and not ln.strip().startswith('#')]
        f.lines = len(code)
        f.ccn = 1 + sum(_py_decisions(n) for n in ast.walk(node) if n is not node)
        f.nesting = _py_nesting(node.body, 0)
        f.override = False
        f.one_field = _py_one_field(node, params)
        f.wrapped = _py_wrapped(node)
        out.append(f)
    return sorted(out, key=lambda f: f.line)


def _py_decisions(n) -> int:
    if isinstance(n, (ast.If, ast.For, ast.AsyncFor, ast.While, ast.IfExp, ast.ExceptHandler)):
        return 1
    if isinstance(n, ast.BoolOp):
        return len(n.values) - 1
    if isinstance(n, ast.comprehension):
        return len(n.ifs)
    if hasattr(ast, 'match_case') and isinstance(n, ast.match_case):
        return 1
    return 0


BLOCKS = (ast.If, ast.For, ast.AsyncFor, ast.While, ast.With, ast.AsyncWith, ast.Try) + ((ast.Match,) if hasattr(ast, 'Match') else ())


def _py_nesting(stmts, depth) -> int:
    deepest = depth
    for st in stmts:
        if isinstance(st, BLOCKS):
            for name in ('body', 'orelse', 'finalbody'):
                part = getattr(st, name, [])
                # An `elif` is an If alone in the orelse: the same level, not one deeper.
                elif_ = name == 'orelse' and isinstance(st, ast.If) and len(part) == 1 and isinstance(part[0], ast.If)
                deepest = max(deepest, _py_nesting(part, depth if elif_ else depth + 1))
            for h in getattr(st, 'handlers', []):
                deepest = max(deepest, _py_nesting(h.body, depth + 1))
            for c in getattr(st, 'cases', []):
                deepest = max(deepest, _py_nesting(c.body, depth + 1))
        elif isinstance(st, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            continue
    return deepest


def _py_one_field(node, params) -> list:
    parents = {}
    for p in ast.walk(node):
        for c in ast.iter_child_nodes(p):
            parents[c] = p
    out = []
    for prm in params:
        base = re.sub(r'\[.*', '', prm.type.split('.')[-1]).strip() if prm.type else ''
        if not prm.type or base in BUILTIN:
            continue
        members, used = set(), False
        for n in ast.walk(node):
            if isinstance(n, ast.Name) and n.id == prm.name:
                used = True
                par = parents.get(n)
                if not (isinstance(par, ast.Attribute) and par.value is n and isinstance(par.ctx, ast.Load)) \
                        or isinstance(parents.get(par), ast.Call) and parents[par].func is par:
                    members = None
                    break
                members.add(par.attr)
        if used and members and len(members) == 1:
            out.append((prm.name, members.pop()))
    return out


def _py_wrapped(node) -> str:
    body = [st for st in node.body if not (isinstance(st, ast.Expr) and isinstance(st.value, ast.Constant))]
    if not body:
        return ''
    last = body[-1]
    total = node.end_lineno - node.lineno
    if not isinstance(last, ast.If) or total < 6:
        return ''
    inner = last.body[-1].end_lineno - last.body[0].lineno + 1
    if not last.orelse and inner >= 5 and inner >= 0.7 * total:
        return 'wraps'
    if last.orelse and len(last.orelse) == 1 and isinstance(last.orelse[0], (ast.Return, ast.Raise)) and inner >= 5:
        return 'else-returns'
    return ''
