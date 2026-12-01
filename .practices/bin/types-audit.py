"""check-types' reading half (common/typed-code.md): strings, numbers, maps, lists and pairs standing where a type of
the program's own belongs. Python 3, standard library only; comments and strings are blanked by code_scan.py, offsets kept.

  types-audit.py --files LIST [--all LIST] --baseline FILE --boundary FILE [--whole] [--write-baseline] [--counts]
  from the environment: TYPES_CLOSED (more names that carry a closed set), TYPES_WORDING (more that are wording)
"""
import collections
import os
import re
import subprocess
import sys

sys.dont_write_bytecode = True   # nothing left beside the kit's scripts in a project
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import code_scan  # noqa: E402

RULE = "A type says what it holds: no bare strings, numbers, maps, lists or pairs where a type of your own belongs"
DOC = "common/typed-code.md"
SHOWN = int(os.environ.get('TYPES_SHOWN') or 30)   # findings printed; a hook's message isn't a list of 1,400 lines
FIXED_SHOWN = 3   # of the fixed lines: their one answer is --prune
HEAD = ("# Code whose types don't say what they hold yet (common/typed-code.md): path, kind and line, tab separated.\n"
        "# check-types fails on a line this doesn't hold, and on a held line that is gone (check-types --prune removes those).\n"
        "# It only falls; at zero, delete the file.\n")
MARK = re.compile(r'practices-allow types:\s*(.*?)\s*(\*/|-->|$)')
COMMENT = re.compile(r'\s*(?://|/\*|\*|#)')
COMMENTED = re.compile(r'(?://|/\*|\*|#)\s*practices-allow types:')
LANGS = ('kotlin', 'java', 'swift', 'js', 'ts', 'rust')
FIX = {
    'map': "a map says nothing of what is in it, or of what its key is. A fixed set of fields is a class; a lookup is keyed by an enum or an ID type; "
           "only the one file that reads the outside format may hold it as a map.",
    'any': "says nothing and the compiler checks nothing: name the type, or a closed hierarchy (sealed, enum, union) of the cases.",
    'pair': "its parts have no names: give it a small type whose fields say what each part is.",
    'key': "a field read by its name in a string: misspelt, it compiles. Parse it once into a type, and read the type's field.",
    'table': "a table keyed by strings: the key's meaning is lost, and a misspelt one compiles. Key it by an enum whose cases "
             "carry their values.",
    'literal': "a string compared to a literal is one of a closed set: make it an enum (a union in TypeScript), and let the "
               "compiler say which case is missing.",
    'closed': "the name is a closed set, the type is any text at all: make it an enum (a union in TypeScript).",
    'date': "the name is a date or a time, the type is any text at all: use the date type (LocalDate, Instant, Date, TimeZone).",
    'id': "any other ID, and any text, fits it: give each kind of ID its own type.",
    'unit': "the unit is only in the name, and any number fits it: use a duration, a clock-time or a moment type.",
    'alias': "a second name for a primitive is not a type: the compiler takes one for the other. Wrap it.",
    'order': "the meaning hangs on the order of a map's entries: key by an enum and say the order there.",
    'index': "a list read by position is a record whose fields have no names: give it a type.",
    'parse': "a structure packed into a string: keep it as a type, and write and read the string in the one file that stores it.",
    'number': "any number fits it and nothing says which it is: give it a type (a duration, a clock time, an amount), or a name "
              "that says what it counts.",
    'text': "any text fits it and nothing says which it is: give it a type (an enum, an ID, a key), or a name that says it is wording.",
    'list': "a list of bare values: nothing says what one of them is, or how many there are. A list of a type, or a class with a field each.",
    'const': "string constants in a row are an enum written by hand: make it one.",
    'unchecked': "nothing checks its types: set checkJs in tsconfig.json or jsconfig.json, or write it in TypeScript.",
    'swap': "can be passed in the wrong order and compile: give each its own type, or pass the one value they describe.",
}
TEXT = {'kotlin': r'String', 'java': r'String|CharSequence', 'swift': r'String|Substring', 'ts': r'string', 'js': r'string',
        'rust': r"&\s*(?:'\w+\s+)?str|String"}
NUM = {'kotlin': r'Int|Long|Short|Double|Float|UInt|ULong',
       'java': r'int|long|short|double|float|Integer|Long|Short|Double|Float|BigDecimal|BigInteger',
       'swift': r'Int|Int8|Int16|Int32|Int64|UInt|UInt32|UInt64|Double|Float', 'ts': r'number|bigint', 'js': r'number',
       'rust': r'[iu](?:8|16|32|64|128|size)|f32|f64'}
FLAG = {'kotlin': 'Boolean', 'java': 'boolean|Boolean', 'swift': 'Bool', 'ts': 'boolean', 'js': 'boolean', 'rust': 'bool'}
MAP = {
    'kotlin': re.compile(r'\b(?:Mutable|Hash|Linked|LinkedHash|Tree|Concurrent|ConcurrentHash)?Map\s*<\s*String\s*\??\s*,|\b(?:mutable|linked|hash|empty)?[mM]apOf\s*<\s*String\s*,'),
    'java': re.compile(r'\b(?:\w*Map|Dictionary|Properties)\s*<\s*String\s*,|\bProperties\s+\w+\s*[;=,)]'),
    'swift': re.compile(r'\[\s*(?:String|AnyHashable)\s*:\s*[\[(\w]|\bDictionary\s*<\s*String\s*,'),
    'ts': re.compile(r'\bRecord\s*<\s*string\s*,|\b(?:Readonly)?Map\s*<\s*string\s*,|\[\s*\w+\s*:\s*string\s*\]\s*:'),
    'js': re.compile(r'(?!)'),
    'rust': re.compile(r'''\b(?:Hash|BTree|Index)Map\s*<\s*(?:String|&\s*(?:'\w+\s+)?str)\s*,'''),
}
CLASS_ONLY = re.compile(r'\bprotocol\s+\w+\s*\Z')
ANY = {
    'kotlin': re.compile(r'[:<,]\s*Any\b\??|\bdynamic\b|\bMap<\*'),
    'java': re.compile(r'[<,(]\s*Object\s*[>,\s]|\b(?:public|private|protected|final)\s+Object\s+\w+'),
    'swift': re.compile(r'(?:[:<,\[]|->|\bas[?!]?)\s*(?:\[?\s*)(?:Any|AnyObject|AnyHashable)\b(?!\w)'),
    'ts': re.compile(r'(?:[:<,|]|\bas)\s*(?:any|object|Object|Function)\b(?!\s*[(:])'),
    'js': re.compile(r'(?!)'),
    'rust': re.compile(r'\bserde_json::Value\b|\bdyn\s+(?:std::any::)?Any\b|:\s*&?\s*Value\b|->\s*Value\b'),
}
# The same, keyed by a bare number, and a list of key-shaped literals: ["name", "born", "naps"].
NUMBERED = {
    'kotlin': re.compile(r'\b(?:\w*Map|\w*mapOf|\w*MapOf)\s*<\s*(?:Int|Long)\s*,'),
    'java': re.compile(r'\b\w*Map\s*<\s*(?:Integer|Long)\s*,'),
    'swift': re.compile(r'\[\s*(?:Int|Int32|Int64)\s*:\s*[\[(A-Z]'), 'js': re.compile(r'(?!)'),
    'ts': re.compile(r'\bRecord\s*<\s*number\s*,|\b(?:Readonly)?Map\s*<\s*number\s*,|\[\s*\w+\s*:\s*number\s*\]\s*:'),
    'rust': re.compile(r'\b(?:Hash|BTree|Index)Map\s*<\s*[iu](?:8|16|32|64|128|size)\s*,'),
}
NAMES = re.compile(r'''(?:\[|\b[a-z]\w*\()\s*(["'])[a-z][a-z0-9_]*\1\s*(?:,\s*(["'])[a-z][a-z0-9_]*\2\s*){2,},?\s*[\])]''')
CONST_NAME = {
    'kotlin': re.compile(r'\bconst\s+val\s+(\w+)\s*(?::\s*String\s*)?=\s*"'), 'java': re.compile(r'\bstatic\s+final\s+String\s+(\w+)\s*='),
    'swift': re.compile(r'\bstatic\s+let\s+(\w+)\s*(?::\s*String\s*)?=\s*"'), 'js': re.compile(r'\bconst\s+([A-Z][A-Z0-9_]+)\s*=\s*["\']'),
    'ts': re.compile(r'\bconst\s+([A-Z][A-Z0-9_]+)\s*=\s*["\']'), 'rust': re.compile(r"\bconst\s+(\w+)\s*:\s*&(?:\s*'static)?\s*str\s*="),
}
OWNER = re.compile(r'\b(?:object|class|enum|struct|interface|mod|extension)\s+(\w+)')
PAIR = {
    'kotlin': re.compile(r'\b(?:Pair|Triple)\s*<'),
    'java': re.compile(r'\b(?:Pair|Triple|Tuple\d?|Map\.Entry|AbstractMap\.SimpleEntry)\s*<'),
    'swift': None, 'ts': re.compile(r':\s*(?:readonly\s+)?\[\s*[\w<>.|]+\s*,[^\]=]*\]'), 'js': re.compile(r'(?!)'), 'rust': None,
}
KEY = {
    'kotlin': re.compile(r'[\w)\]]\s*\[\s*"|\.(?:get|getValue|getOrDefault|getOrElse|containsKey)\s*\(\s*"'),
    'java': re.compile(r'\.(?:get|getOrDefault|containsKey|getString|getInt|getLong|getBoolean|put)\s*\(\s*"'),
    'swift': re.compile(r'[\w)\]?!]\[\s*"'),
    'ts': re.compile(r'\.(?:get|has)\s*\(\s*[\'"]|[\w)\]]\[\s*[\'"]'), 'js': re.compile(r'\.(?:get|has)\s*\(\s*[\'"]|[\w)\]]\[\s*[\'"]'),
    'rust': re.compile(r'\.(?:get|get_mut|contains_key)\s*\(\s*"|[\w)\]]\[\s*"'),
}
# An element query by its label (XCUITest) isn't a field read: buttons["Zpět"].
QUERY = re.compile(r'\b(?:buttons|staticTexts|textFields|secureTextFields|searchFields|textViews|images|cells|tables|switches|sliders|sheets|alerts|pickers|pickerWheels|datePickers|navigationBars|tabBars|toolbars|otherElements|scrollViews|collectionViews|links|webViews|windows|menuItems|menus|keys|icons|progressIndicators|activityIndicators|segmentedControls|steppers|toggles|matching\([^()]*\)|descendants\([^()]*\))\s*$')
TABLE = {
    'kotlin': re.compile(r'"[^"\n]*"\s+to\s'), 'java': re.compile(r'\bMap\.(?:of|ofEntries|entry)\s*\(\s*"'),
    'swift': re.compile(r'(?<![\w)\]])\[\s*"[^"\n]*"\s*:|,\s*"[^"\n]*"\s*:(?!:)'), 'ts': None, 'js': None,
    'rust': re.compile(r'\(\s*"[^"\n]*"\s*,[^()]*\)\s*,?\s*(?=\(\s*"|\])'),
}
LITERAL = {
    'kotlin': re.compile(r'[!=]==?\s*"[^"\n]|"[^"\n]+"\s*[!=]==?|(?:^|[{;])[ \t]*(?:"[^"\n]+"\s*,\s*)*"[^"\n]+"\s*->', re.M),
    'java': re.compile(r'\.equals(?:IgnoreCase)?\s*\(\s*"[^"\n]|"[^"\n]+"\s*\.equals|\bcase\s+"'),
    'swift': re.compile(r'[!=]=\s*"[^"\n]|"[^"\n]+"\s*[!=]=|\bcase\s+"'),
    'ts': None, 'js': None,
    'rust': re.compile(r'[!=]=\s*"[^"\n]|(?:^|[{,])[ \t]*(?:"[^"\n]+"\s*\|\s*)*"[^"\n]+"\s*=>|\bSome\(\s*"[^"\n]+"\s*\)\s*=>', re.M),
}
# A name tested by how it starts: `field.startsWith("nap_len")`.
PREFIX = re.compile(r'\.(?:startsWith|hasPrefix|starts_with)\s*\(\s*["\'][^"\'\n]*[A-Za-z0-9_][^"\'\n]*["\']')
CONST = {
    'kotlin': re.compile(r'^[ \t]*(?:(?:private|internal|public)\s+)?const\s+val\s+\w+\s*=\s*"', re.M),
    'java': re.compile(r'\bstatic\s+final\s+String\s+\w+\s*=\s*"'),
    'swift': re.compile(r'\bstatic\s+let\s+\w+\s*=\s*"'),
    'ts': re.compile(r'^(?:export\s+)?const\s+[A-Z][A-Z0-9_]*\s*=\s*["\']', re.M), 'js': re.compile(r'^(?:export\s+)?const\s+[A-Z][A-Z0-9_]*\s*=\s*["\']', re.M),
    'rust': re.compile(r'\bconst\s+\w+\s*:\s*&(?:\s*\'static)?\s*str\s*='),
}
LIST = {
    'kotlin': r'\b(?:Mutable)?(?:List|Set|Collection|Iterable)\s*<\s*(?:{P})\??\s*>|\b(?:Int|Long|Double|Float|Boolean)Array\b',
    'java': r'\b(?:List|Set|Collection|Iterable|ArrayList|HashSet)\s*<\s*(?:{P})\s*>|\b(?:int|long|double|String)\s*\[\s*\]',
    'swift': r'(?:[:(,]|->)\s*\[\s*(?:{P})\??\s*\](?!\s*\()|\bSet\s*<\s*(?:{P})\s*>',
    'ts': r'(?:[:|<]\s*)(?:readonly\s+)?(?:{P})\s*\[\s*\]|\b(?:Readonly)?(?:Array|Set)\s*<\s*(?:{P})\s*>', 'js': r'(?!)',
    'rust': r'\bVec\s*<\s*(?:{P})\s*>|&\s*\[\s*(?:{P})\s*\]',
}
ALIAS = {
    'kotlin': re.compile(r'\btypealias\s+\w+\s*=\s*({T}|{N}|{B})\s*$', ), 'java': None, 'js': None,
    'swift': re.compile(r'\btypealias\s+\w+\s*=\s*({T}|{N}|{B})\s*$'), 'ts': re.compile(r'\btype\s+\w+\s*=\s*({T}|{N}|{B})\s*;?\s*$'),
    'rust': re.compile(r'\btype\s+\w+\s*=\s*({T}|{N}|{B})\s*;'),
}
ORDER = re.compile(r'\b(?:[a-z]\w*|[A-Z][A-Z_0-9]+|\))\.(?:keys|entries|keySet\(\)|entrySet\(\)|keys\(\))\s*\.\s*(?:toList|indexOf|first|last|elementAt|firstOrNull|lastOrNull|nth|sorted\(\)\s*\[)\b')
INDEX = re.compile(r'(?<![\w$@.])([a-z]\w*(?:\.[a-z]\w*)*)(?:\(\))?[?!]{0,2}\[\s*([1-9])\s*\]|\.(?:get|elementAt)\(\s*[1-9]\s*\)')
SPREAD = re.compile(r'\b(?:val|var|let|const)\s*(?:\(|\[)[^()\[\]=]*,[^()\[\]=]*(?:\)|\])\s*=\s*[^=\n]*\bsplit\s*\(')
PARSE = re.compile(r'\bsplit\s*\(\s*(?:separator:\s*)?["\'][,;:|/\-]["\']\s*[,)]|\bcomponents\s*\(\s*separatedBy:\s*"[,;:|/\-]"')
CLOSED = set('gender kind status state mode role currency country language locale category severity phase outcome band '
             'direction priority variant theme'.split()) | {'type', 'method', 'board', 'reason', 'action', 'level'}
DATE = set('iso date day evening birthday born deadline timestamp datetime timezone'.split())
UNIT = set('millis ms milliseconds seconds secs minutes mins hours days timeout duration delay'.split())
# A number whose name says it counts, places or measures something drawn; a plural is a count.
COUNTS = set('count counter index idx number no n i j k x y z width height size radius step row col column offset lines columns '
             'position spacing padding top bottom left right leading trailing opacity alpha weight scale ratio fraction percent '
             'progress version v page seed hash capacity depth port order rank score sum dx dy w h r g b red green blue sign '
             'total max min length factor'.split())
# Text whose name says it is wording, or the outside world's own (a path, a pattern, a source read).
WORDING = set('text label title name message description word words line lines path prompt body note caption format prefix suffix '
              'separator pattern regex query content html json raw source src s str string input output asset font copy header '
              'footer heading lead hint placeholder comment log error summary subject char what written shown spoken sentence'.split())
# What a table of cases may hold in a test: its own examples, side by side.
TEST_KINDS = {'any', 'table', 'index', 'parse', 'swap', 'literal', 'key', 'list', 'number', 'text', 'const'}
TEST = re.compile(r'(^|/)(tests?|[A-Za-z]*Tests?|[a-z]+Test|__tests__|spec)/|(Test|Tests|_test|\.test|\.spec)\.\w+$')


def words(name):
    """nightDateIso → night date iso; child_id → child id."""
    return [w.lower() for w in re.findall(r'[A-Z]+(?![a-z])|[A-Z]?[a-z]+|\d+', name)]


def declarations(s, lang):
    """(offset, name, type) of each parameter, property and field declared, as the type is written."""
    if lang == 'java':
        for m in re.finditer(r'(?<![\w.<])([A-Za-z][\w.]*(?:<[^;(){}]*>)?)\s+([a-z]\w*)\s*(?=[,)=;])', s):
            if m.group(1) not in code_scan.KEYWORDS and m.group(1) not in ('package', 'import', 'extends', 'implements', 'instanceof'):
                yield m.start(), m.group(2), m.group(1)
        return
    for m in re.finditer(r'(?<![\w.:?])([a-z_]\w*)\s*\??\s*:(?!:)\s*', s):
        rest = re.match(r"(?:&\s*)?(?:'\w+\s+)?(?:mut\s+)?(?:Option\s*<\s*)?(?:&\s*(?:'\w+\s+)?)?[A-Za-z]\w*\??!?", s[m.end():m.end() + 80])
        if rest and not re.match(r'\s*(?:\(|\.|::)', s[m.end() + rest.end():]):
            yield m.start(), m.group(1), rest.group(0)


def bare(typ):
    """The type without its optional: String?, Option<String>, &'a str → String, str kept as &str."""
    t = re.sub(r"^Option\s*<\s*", '', typ.strip()).rstrip('?!>').strip()
    return re.sub(r"^&\s*(?:'\w+\s+)?(?:mut\s+)?(?=String)", '', t)


def constants(text, lang):
    """The string constants a file declares, as they are written elsewhere: Arg.KIND (and KIND, inside the file)."""
    s = code_scan.strip(text, lang)
    owners = [(m.start(), m.group(1)) for m in OWNER.finditer(s)]
    for m in CONST_NAME[lang].finditer(s):
        owner = [o for at, o in owners if at < m.start()]
        yield (owner[-1] + '.' if owner and lang not in ('ts', 'js', 'rust') else '') + m.group(1)


def by_constant(s, consts):
    """(offset, kind, words): a string constant used as a field's key, as a table's key, or compared to."""
    for m in re.finditer(r'(?<![\w.])(?:(?:[A-Za-z]\w*(?:\.|::))+)?[A-Za-z]\w*', s):
        name = m.group(0).replace('::', '.')
        if '.'.join(name.split('.')[-2:]) not in consts and name.split('.')[-1] not in consts:
            continue
        before, after = s[max(0, m.start() - 24):m.start()], s[m.end():m.end() + 12]
        if re.search(r'[\w)\]?!]\[\s*$|\.(?:get|getValue|containsKey|has|contains_key|get_mut)\s*\(\s*&?$', before):
            yield m.start(), 'key', 'a field read by a string constant (%s)' % name
        elif re.search(r'[!=]==?\s*$', before) or re.match(r'\s*[!=]==?', after) or re.search(r'\bcase\s+(?:[\w.]+\s*,\s*)*$', before) \
                or re.match(r'\s*(?:->|=>)', after) and not re.search(r':\s*$', before):
            yield m.start(), 'literal', 'a string compared to a constant (%s)' % name
        elif re.match(r'\s+to\s', after) or re.search(r'[\[,]\s*$', before) and re.match(r'\s*:(?!:)', after):
            yield m.start(), 'table', 'an entry keyed by a string constant (%s)' % name


def named(name, typ, lang, closed):
    """The kind of finding a declared name makes of its primitive type, or None."""
    w = words(name)
    if not w:
        return None
    t = bare(typ)
    if re.fullmatch(TEXT[lang], t):
        if w[-1] in ('id', 'ids'):
            return 'id'
        if w[-1] in DATE or w[-2:] == ['time', 'zone'] or w[-3:] == ['time', 'zone', 'id']:
            return 'date'
        if w[-1] in closed:
            return 'closed'
        return None if w[-1] in WORDING or len(name) == 1 or set(w) & {'text', 'label', 'title', 'name'} else 'text'
    if re.fullmatch(NUM[lang], t):
        if w[-1] in UNIT:
            return 'unit'
        return None if w[-1] in COUNTS or w[-1].endswith('s') or len(name) == 1 else 'number'
    return None


# A type of one field is the wrapper the rule asks for: class EventId(val value: String), struct ChildID { let raw: String }.
WRAPPER = {
    'kotlin': re.compile(r'\bclass\s+\w+\s*\(\s*(?:(?:private|internal)\s+)?val\s+\w+\s*:\s*[\w<>?]+\s*\)'),
    'java': re.compile(r'\brecord\s+\w+\s*\(\s*\w+\s+\w+\s*\)'),
    'swift': re.compile(r'\bstruct\s+\w+(?:\s*:[^{]*)?\{\s*(?:let|var)\s+\w+\s*:\s*[\w?]+\s*\}'),
    'rust': re.compile(r'\bstruct\s+\w+\s*\{\s*(?:pub\s+)?\w+\s*:\s*[\w&\']+\s*,?\s*\}'),
    'ts': re.compile(r'(?!)'), 'js': re.compile(r'(?!)'),
}


def returned(s, lang):
    """(offset, name, type) of each function that says what it returns."""
    heads = {'kotlin': (r'\bfun\s+(?:<[^>]*>\s*)?(?:[\w.<>?]+\.)?(\w+)\s*\(', r'\s*:\s*([A-Za-z]\w*\??)(?![\w<.])'),
             'swift': (r'\bfunc\s+(\w+)\s*(?:<[^>{]*>)?\s*\(', r'[^{}\n]*?->\s*([A-Za-z]\w*\??)(?![\w<.])'),
             'ts': (r'\bfunction\s+(\w+)\s*(?:<[^>]*>)?\s*\(', r'\s*:\s*([a-z]\w*)(?![\w<.\[])'),
             'rust': (r'\bfn\s+(\w+)\s*(?:<[^{(]*>)?\s*\(', r"\s*->\s*((?:Option\s*<\s*)?(?:&\s*(?:'\w+\s+)?)?\w+)")}
    if lang not in heads:
        return
    for m in re.finditer(heads[lang][0], s):
        close = code_scan.match_close(s, m.end() - 1, '(', ')')
        r = re.match(heads[lang][1], s[close + 1:close + 120])
        if r:
            yield m.start(), m.group(1), r.group(1)


def swaps(s, lang):
    """(offset, name, type, count): two or more parameters in a row of one primitive type. Swift names its arguments at
    the call, so only those it leaves out (`_`) can be swapped."""
    prim = re.compile('(?:%s)' % '|'.join((TEXT[lang], NUM[lang], FLAG[lang])))
    heads = {'kotlin': r'\bfun\s+(?:<[^>]*>\s*)?(?:[\w.<>?]+\.)?(\w+)\s*\(|\bclass\s+(\w+)\s*(?:private\s+constructor\s*)?\(',
             'java': r'\b(\w+)\s*\(', 'swift': r'\bfunc\s+(\w+)\s*(?:<[^>{]*>)?\s*\(', 'rust': r'\bfn\s+(\w+)\s*(?:<[^{(]*>)?\s*\(',
             'ts': r'\bfunction\s+(\w+)\s*(?:<[^>]*>)?\s*\(|\bconst\s+(\w+)\s*=\s*(?:async\s*)?\(|^[ \t]+(?:\w+\s+)*(\w+)\s*\('}
    if lang not in heads:
        return
    for m in re.finditer(heads[lang], s, re.M):
        close = code_scan.match_close(s, m.end() - 1, '(', ')')
        inner = s[m.end():close]
        run, prev = 0, None
        for part in code_scan.split_top(inner):
            part = re.sub(r'@\w+(?:\([^)]*\))?\s*', '', part).strip()
            if lang == 'java':
                d = re.match(r'(?:final\s+)?([\w.]+)\s+(\w+)$', part)
                typ = d.group(1) if d else ''
            else:
                d = re.match(r'(?:(?:private|public|internal|override|protected|readonly|val|var|mut|vararg)\s+)*(\w+)(?:\s+\w+)?\s*\??\s*:\s*([^=]+)', part)
                typ = d.group(2).strip() if d else ''
                if lang == 'swift' and d and d.group(1) != '_':
                    typ = ''
            t = bare(typ) if typ else ''
            ok = t and prim.fullmatch(t)
            run = run + 1 if ok and t == prev else (1 if ok else 0)
            prev = t if ok else None
            if run == 2:
                yield m.start(), next(g for g in m.groups() if g), t
                break


def tuples(s, lang):
    """Offsets of tuple types: a returned or declared `(A, B)` in Swift and Rust."""
    for m in re.finditer(r'(?:->|[a-z_]\w*\s*:|\[|<|=\s*\[)\s*\(', s):
        close = code_scan.match_close(s, m.end() - 1, '(', ')')
        after = s[close + 1:close + 12].lstrip()
        if after.startswith(('->', 'async', 'throws', 'async')) or re.match(r'\s*->', s[close + 1:close + 10]):
            continue
        parts = code_scan.split_top(s[m.end():close])
        typ = r"(?:\w+\s+)?(?:\w+\s*:\s*)?(?:&\s*(?:'\w+\s+)?)?[\[(]*(?:[A-Z][\w.]*|[iuf]\d+|usize|isize|bool|str)\b[\w<>\[\]?!., :()&']*"
        if len(parts) >= 2 and all(re.fullmatch(typ, p) for p in parts):
            yield m.start()


def finds(text, lang, closed, consts):
    """(offset, kind, words) of everything found in one file, in order."""
    s = code_scan.strip(text, lang, interp=True)
    # A string's own characters, where the structure (quotes, brackets) is the stripped text's: "" stays empty.
    shown = ''.join(('x' if a == ' ' and b not in ' \t\n' else a) for a, b in zip(s, text)) if len(s) == len(text) else s
    out = []
    add = lambda at, kind, what: out.append((at, kind, what))  # noqa: E731
    for m in MAP[lang].finditer(s):
        add(m.start(), 'map', 'a map keyed by strings')
    for m in NUMBERED[lang].finditer(s):
        add(m.start(), 'map', 'a map keyed by bare numbers')
    for m in NAMES.finditer(text):
        if '"pipe"' not in m.group(0) and s[m.start():m.start() + 1].strip():
            add(m.start(), 'const', 'a list of names as strings')
    for m in ANY[lang].finditer(s):
        # `protocol Center: AnyObject` says the type is a class.
        if lang == 'swift' and CLASS_ONLY.search(s[:m.start()]):
            continue
        add(m.start(), 'any', 'an untyped value (%s)' % re.sub(r'\W+', ' ', m.group(0)).strip())
    if PAIR[lang]:
        for m in PAIR[lang].finditer(s):
            add(m.start(), 'pair', 'a pair')
    elif lang in ('swift', 'rust'):
        for at in tuples(s, lang):
            add(at, 'pair', 'a tuple')
    for m in KEY[lang].finditer(shown):
        if lang == 'swift' and QUERY.search(s[max(0, m.start() - 60):m.start() + 1]):
            continue
        add(m.start(), 'key', 'a field read by a string')
    if TABLE[lang]:
        hits = list(TABLE[lang].finditer(shown))
        if len(hits) >= 2 or hits and lang == 'java':
            for m in hits:
                add(m.start(), 'table', 'an entry keyed by a string')
    if LITERAL[lang]:
        for m in LITERAL[lang].finditer(shown):
            if re.search(r'"[^"]*[A-Za-z0-9_][^"]*"', m.group(0) if m.group(0).count('"') > 1 else shown[m.start():shown.find('"', m.end()) + 1]):
                add(m.end() - 1, 'literal', 'a string compared to a literal')
    if lang in ('ts', 'js'):
        out += literal_in_ts(s, shown, lang, text)
        out += jsdoc(text, closed) if lang == 'js' else []
    if ALIAS[lang]:
        pat = ALIAS[lang].pattern.replace('{T}', TEXT[lang]).replace('{N}', NUM[lang]).replace('{B}', FLAG[lang])
        for m in re.finditer(pat, s, re.M):
            add(m.start(), 'alias', 'an alias of %s' % m.group(1))
    for m in ORDER.finditer(s):
        add(m.start(), 'order', "a map's order")
    for m in INDEX.finditer(s):
        # A match's groups are the language's own list; its stdio is Node's.
        if not re.search(r'(?:^|\.)(?:m|match|groups|stdio|argv)$', m.group(1) or ''):
            add(m.start(), 'index', 'a list read by position')
    for m in SPREAD.finditer(s):
        add(m.start(), 'index', 'a list taken apart by position')
    for m in PARSE.finditer(text):
        if s[m.start():m.start() + 4].strip():
            add(m.start(), 'parse', 'a string taken apart')
    out += by_constant(s, consts)
    for m in PREFIX.finditer(text):
        if s[m.start():m.start() + 1].strip():
            add(m.start(), 'literal', 'a string told apart by how it starts')
    consts = list(CONST[lang].finditer(shown))
    if len(consts) >= 3:
        for m in consts:
            add(m.end() - 1, 'const', 'a string constant, one of %d' % len(consts))
    prim = '|'.join((TEXT[lang], NUM[lang], FLAG[lang])) if lang != 'js' else ''
    for m in re.finditer(LIST[lang].replace('{P}', prim), s):
        add(m.start(), 'list', 'a list of bare values')
    for at, name, typ in returned(s, lang):
        kind = named(name, typ, lang, closed)
        if kind in ('closed', 'date', 'id', 'unit'):
            add(at, kind, '`%s(): %s`' % (name, typ))
    for at, name, typ in declarations(s, lang):
        kind = named(name, typ, lang, closed)
        if kind:
            add(at, kind, '`%s: %s`' % (name, typ.strip()))
    for at, name, typ in swaps(s, lang):
        add(at, 'swap', 'parameters of `%s`, %s after %s,' % (name, typ, typ))
    wrapped = [(m.start(), m.end()) for m in WRAPPER[lang].finditer(s)]
    inside = lambda at: any(a <= at < b for a, b in wrapped)  # noqa: E731
    return sorted({f for f in out if not (f[1] in ('id', 'text', 'number', 'unit', 'date', 'closed', 'list', 'map') and inside(f[0]))})


def literal_in_ts(s, shown, lang, text):
    """TypeScript's own unions make a comparison safe, so only a name declared `string` in the file counts. JavaScript
    has no types: a name compared with two texts or more, or switched over them, is a closed set."""
    out = []
    names = {n for _, n, t in declarations(s, 'ts') if bare(t) == 'string'}
    if lang == 'js':
        texts = collections.defaultdict(set)
        for m in re.finditer(r"""(?<![\w.])(\w+)\s*[!=]==?\s*["']([\w-]+)["']""", text):
            texts[m.group(1)].add(m.group(2))
        names = {n for n, t in texts.items() if len(t) >= 2} | set(re.findall(r"""\bswitch\s*\(\s*(\w+)\s*\)\s*\{\s*case\s*["']""", shown))
    for n in sorted(names):
        for m in re.finditer(r'(?<![\w.])' + re.escape(n) + r'''\s*[!=]==?\s*["'][^"'\n]|switch\s*\(\s*''' + re.escape(n) + r'\s*\)', shown):
            out.append((m.start(), 'literal', 'a string compared to a literal'))
    return out


def jsdoc(text, closed):
    """(offset, kind, words) of what a JavaScript file's JSDoc says of its parameters: `@param {string} gender`."""
    for m in re.finditer(r'@param\s*\{\s*([^}]+?)\s*\}\s*\[?(\w+)', text):
        kind = 'any' if m.group(1) in ('any', '*', 'object', 'Object') else named(m.group(2), m.group(1), 'js', closed)
        if kind:
            yield m.start(), kind, '`%s: %s`' % (m.group(2), m.group(1))


def unchecked(text, checked):
    """JavaScript nobody type-checks: no checkJs in the project's tsconfig.json or jsconfig.json, no `@ts-check` here."""
    return not checked and not re.search(r'//\s*@ts-check', text[:400])


def checks_js():
    for name in ('tsconfig.json', 'jsconfig.json'):
        if os.path.isfile(name) and re.search(r'"checkJs"\s*:\s*true', open(name, encoding='utf-8').read()):
            return True
    return False


def audit_file(path, text, closed, js_checked, consts):
    lang = code_scan.LANG.get(os.path.splitext(path)[1])
    raw = text.split('\n')
    found, used = [], set()
    if lang == 'js' and not re.search(r'\.config\.[cm]?js$', path) and unchecked(text, js_checked):
        found.append((path, 1, 'unchecked', 'a JavaScript file', ' '.join(raw[0].split())))
    for at, kind, what in finds(text, lang, closed, consts):
        if kind in TEST_KINDS and TEST.search(path):
            continue
        line = text.count('\n', 0, at + (1 if text[at:at + 1] == '\n' else 0)) + 1
        ln = marked(raw, line)
        if ln:
            used.add(ln)
            continue
        found.append((path, line, kind, what, ' '.join(raw[line - 1].split())))
    # One finding of a kind a line: the line is what gets rewritten.
    seen, one = set(), []
    for f in found:
        if (f[1], f[2]) not in seen:
            seen.add((f[1], f[2]))
            one.append(f)
    return one, complaints(path, raw, used), len(used)


def marked(raw, line):
    """The line whose marker covers `line`: its own, or the one above when that holds nothing but the comment."""
    if MARK.search(raw[line - 1]):
        return line
    if line > 1 and MARK.search(raw[line - 2]) and COMMENT.match(raw[line - 2]):
        return line - 1
    return 0


def complaints(path, raw, used):
    """The markers without a reason, and those nothing needs."""
    out = []
    for ln, text in enumerate(raw, 1):
        m = MARK.search(text)
        if m and len(m.group(1).split()) < 3:
            out.append(f'{path}:{ln} marks an exception without its reason ("practices-allow types: {m.group(1)}"): say why in three words or more.')
        elif m and ln not in used and COMMENTED.search(text):
            out.append(f'{path}:{ln} marks an exception nothing needs: remove the marker.')
    return out


def read_list(path):
    """The baseline: path, kind and line, tab separated."""
    out = collections.Counter()
    if path and os.path.isfile(path):
        for line in open(path, encoding='utf-8'):
            parts = line.rstrip('\n').split('\t')
            if len(parts) == 3 and not line.startswith('#'):
                out[tuple(parts)] += 1
    return out


# What an outside format is made of, and only that: one value as its raw text or number, and the text taken apart. A table,
# a map, a set of strings, a name compared as a string or a pair is the project's own structure, at a boundary as anywhere.
AT_BOUNDARY = {'id', 'date', 'unit', 'number', 'text', 'parse', 'index'}


def read_boundary(path):
    """(files that read an outside format, complaints): "path reason", the reason three words or more."""
    out, bad = set(), []
    if path and os.path.isfile(path):
        for n, line in enumerate(open(path, encoding='utf-8'), 1):
            if not line.strip() or line.startswith('#'):
                continue
            name, _, reason = line.strip().partition(' ')
            if len(reason.split()) < 3:
                bad.append(f"{path}:{n} names {name} without its reason: say which outside format it reads, in three words or more.")
            elif not os.path.isfile(name):
                bad.append(f"{path}:{n} names {name}, which is gone: remove the line.")
            out.add(name)
    return out, bad


def at_commit(ref, path):
    """The file as that commit holds it; None when it doesn't."""
    r = subprocess.run(['git', 'show', f'{ref}:./{path}'], capture_output=True, text=True, check=False)
    return r.stdout if r.returncode == 0 else None


def grown(path, held):
    """The baseline only falls: more lines than the last commit held (of a merge, than either side) is a complaint, but for
    the change that brings a newer kit. A moved file's lines move with it."""
    was = None
    for ref in ('HEAD', 'MERGE_HEAD'):
        version = at_commit(ref, '.practices/VERSION')
        if version is None:
            continue
        if not os.path.isfile('.practices/VERSION') or version != open('.practices/VERSION', encoding='utf-8').read():
            return []
        was = (was or collections.Counter()) | lines_of(at_commit(ref, path) or '')
    if was is None:
        return []
    more = collections.Counter((k, c) for (_, k, c), n in held.items() for _ in range(n)) - was
    return [f'{path} holds more than the last commit did ([{k}] {c[:100]}): the ratchet only falls, fix the line.' for k, c in sorted(more)]


def lines_of(text):
    rows = (x.split('\t') for x in text.split('\n') if x and not x.startswith('#'))
    return collections.Counter((r[1], r[2]) for r in rows if len(r) == 3)


def main(argv):
    opts = {'--files': '', '--all': '', '--baseline': '', '--boundary': ''}
    flags = set()
    while argv:
        a = argv.pop(0)
        if a in opts:
            opts[a] = argv.pop(0) if argv else ''
        elif a in ('--whole', '--write-baseline', '--prune', '--counts'):
            flags.add(a)
        else:
            print(f"types-audit.py: unknown argument {a}", file=sys.stderr)
            return 2
    files = [x for x in open(opts['--files'], encoding='utf-8').read().split('\n') if x]
    closed = CLOSED | set(os.environ.get('TYPES_CLOSED', '').split())
    WORDING.update(os.environ.get('TYPES_WORDING', '').split())
    boundary, marks = read_boundary(opts['--boundary'])
    found, broken, read, js_checked = [], [], 0, checks_js()
    left_raw = left_marked = 0
    consts = set()
    for path in (open(opts['--all'], encoding='utf-8').read().split('\n') if opts['--all'] else files):
        lang = code_scan.LANG.get(os.path.splitext(path)[1])
        if lang in LANGS and os.path.isfile(path):
            consts |= set(constants(open(path, encoding='utf-8', errors='replace').read(), lang))
    for path in files:
        if code_scan.LANG.get(os.path.splitext(path)[1]) not in LANGS:
            continue
        try:
            text = open(path, encoding='utf-8').read()
        except (OSError, UnicodeDecodeError) as e:
            broken.append(f"{path}: {e}")
            continue
        read += 1
        f, m, n = audit_file(path, text, closed, js_checked, consts)
        raw = [x for x in f if path in boundary and x[2] in AT_BOUNDARY]
        if path in boundary and not raw:
            marks.append(f"{opts['--boundary']}: {path} holds no raw value, so it needs no exemption: remove the line.")
        found += [x for x in f if x not in raw]
        marks, left_raw, left_marked = marks + m, left_raw + len(raw), left_marked + n
    key = lambda f: (f[0], f[2], f[4])  # noqa: E731
    if '--counts' in flags:
        for kind, n in collections.Counter(f[2] for f in found).most_common():
            print(f"{n:6} {kind}")
        print(f"{len(found):6} in {len({f[0] for f in found})} of {read} files")
        return 0
    if '--write-baseline' in flags:
        with open(opts['--baseline'], 'w', encoding='utf-8') as out:
            out.write(HEAD)
            for k in sorted(map(key, found)):
                out.write('\t'.join(k) + '\n')
        print(f"check-types: wrote {opts['--baseline']}, {len(found)} findings in {len({f[0] for f in found})} files.")
        return 0
    held = read_list(opts['--baseline'])
    left, new = held.copy(), []
    for f in found:
        if left[key(f)] > 0:
            left[key(f)] -= 1
        else:
            new.append(f)
    gone = [k for k, n in left.items() for _ in range(n) if k[0] in files or '--whole' in flags]
    if '--prune' in flags:
        out = held - collections.Counter(gone)
        with open(opts['--baseline'], 'w', encoding='utf-8') as f:
            f.write(HEAD)
            for k in sorted(out.elements()):
                f.write('\t'.join(k) + '\n')
        print(f"check-types: {len(gone)} lines removed from {opts['--baseline']}, {sum(out.values())} left; {len(new)} new findings.")
        return 1 if new else 0
    marks += grown(opts['--baseline'], held)
    total = len(new) + len(gone) + len(marks)
    if broken:
        print("check-types could not read these, so it can't say their types:")
        for b in broken:
            print(f"  - {b}")
    if total:
        print(f"\n[types] {total} finding{'s' if total > 1 else ''}. Rule: {RULE} ({DOC}).")
        print("  A file that reads an outside format may hold its values raw (.practices/types-boundary, with the reason), never a table or a map; a deliberate exception is "
              "marked on its line or the one above, practices-allow types: <the reason>.")
        for path, line, kind, what, code in new[:SHOWN]:
            print(f"  - {path}:{line} [{kind}] {what}: {FIX[kind]}\n      {code[:140]}")
        if len(new) > SHOWN:
            print(f"  … and {len(new) - SHOWN} more: TYPES_SHOWN=9999 check-types shows them all, check-types --counts how many of each kind. Code from before this check is "
                  "recorded once with check-types --write-baseline.")
        for path, kind, code in gone[:FIXED_SHOWN]:
            print(f"  - {path} [{kind}] is fixed: remove its line from {opts['--baseline']}:\n      {code[:140]}")
        if len(gone) > FIXED_SHOWN:
            print(f"  … and {len(gone) - FIXED_SHOWN} more lines to remove from {opts['--baseline']}: check-types --prune removes them.")
        for m in marks:
            print(f"  - {m}")
    print(f"\ncheck-types: {read} code files: {total or 'no'} finding{'s' if total != 1 else ''}. Left out: {left_raw} raw values in {len(boundary)} boundary files, "
          f"{left_marked} marked lines, {sum(v for k, v in held.items() if k[0] in files)} held by the baseline.")
    return 2 if broken else 1 if total else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
