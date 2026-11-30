"""check-cost's reading half (common/gates.md): a changed check has a current benchmark, within the ceilings, and a model is asked
only in a way that can be metered. Python 3, standard library only.

  cost-audit.py --costs FILE --scripts LIST --checks LIST --changed LIST [--rev :]   (--rev : reads the index, as a commit does)
"""
import re
import subprocess
import sys
import argparse

sys.dont_write_bytecode = True
import cost_scan as scan  # noqa: E402

RULE = 'A check is benchmarked before it ships'
DOC = 'common/gates.md'
TURN_TOKENS, CALL_TOKENS, CALLS = 40_000, 300_000, 20
SLOWER, SLACK_S = 1.5, 2.0
# What a metered call carries, and what it costs without it.
FLAGS = ((r'--model\b', "names no model, so each machine asks its CLI's default, the dearest one there may be: pass --model."),
         (r'--strict-mcp-config\b', "carries every MCP server's tools (644,632 tokens for one file, 130,016 without): pass --strict-mcp-config."),
         (r'--output-format[\'", =]+json\b', "can't be metered: pass --output-format json, whose usage bench reads."),
         (r'timeout', "has no time limit: one stuck call holds the gate."),)


def static(path, text):
    for call in scan.asks(text):
        if call.reason is not None:
            if len(call.reason.split()) < 3:
                yield call.line, 'marks an exception without its reason: say why in three words or more.'
            continue
        if not call.metered:
            yield call.line, 'asks a model through its API, which bench can\'t meter: ask through the claude CLI.'
            continue
        code = scan.near(text, call.line)
        for pattern, what in FLAGS:
            if not re.search(pattern, code):
                yield call.line, 'a model call ' + what


def ceilings(row, old):
    if row.calls_again:
        yield f'asked {row.calls_again} times again with nothing changed: keep each answer by its content.'
    if row.calls > CALLS:
        yield f'asked {row.calls} times (the ceiling is {CALLS}).'
    if row.turn_tokens > TURN_TOKENS:
        yield f'{row.turn_tokens:,} tokens of context a turn (the ceiling is {TURN_TOKENS:,}): something loads that the check never reads.'
    if row.tokens > CALL_TOKENS:
        yield f'{row.tokens:,} tokens in one call (the ceiling is {CALL_TOKENS:,}).'
    # A model's answer takes 10 s or 400, the same question; its calls and tokens are counted above.
    if old and not row.calls and row.why == '-' and row.files <= old.files * SLOWER:
        for name, a, b in (('first', old.first_s, row.first_s), ('second', old.again_s, row.again_s)):
            if b > a * SLOWER and b > a + SLACK_S:
                yield f'its {name} run takes {b:g} s, {a:g} before: make it faster, or say why with bench --why.'


def lines_of(path):
    return [x for x in open(path, encoding='utf-8').read().split('\n') if x]


def reader(rev):
    if not rev:
        return lambda p: open(p, encoding='utf-8', errors='replace').read()

    def read(p):
        got = subprocess.run(['git', 'show', rev + p], capture_output=True)
        return got.stdout.decode('utf-8', 'replace') if got.returncode == 0 else ''
    return read


def head_rows(costs):
    got = subprocess.run(['git', 'show', 'HEAD:' + costs], capture_output=True, text=True)
    return scan.rows(got.stdout)[0] if got.returncode == 0 else {}


def measured(opts, read):
    """(check, what): each changed check, and each recorded one, against its row."""
    checks, changed = lines_of(opts.checks), set(lines_of(opts.changed))
    try:
        rows, bad = scan.rows(read(opts.costs))
    except FileNotFoundError:
        rows, bad = {}, []
    for n in bad:
        yield opts.costs, f'line {n} is not a row as bench wrote it: run bench, which measures and writes it.'
    before = head_rows(opts.costs)
    files_of = {check: scan.covered(check, opts.beside, read) for check in checks}
    # A file another check runs is measured with it.
    inner = {f for check, files in files_of.items() for f in files if f != check}
    for check, files in files_of.items():
        row = rows.get(check)
        if row and row.hash != scan.digest(files, read):
            yield check, f'changed since its benchmark of {row.date}: run bench {check}.'
        elif row:
            yield from ((check, what) for what in ceilings(row, before.get(check)))
        elif check not in inner and changed & set(files):
            yield check, f'is new or changed, and was never benchmarked: run bench {check}.'
    for gone in sorted(set(rows) - set(checks)):
        yield gone, f'is in {opts.costs} and is no check any more: remove its line.'


def main():
    p = argparse.ArgumentParser()
    for name in ('--costs', '--scripts', '--checks', '--changed'):
        p.add_argument(name, required=True)
    p.add_argument('--rev', default='')
    opts = p.parse_args()
    read = reader(opts.rev)
    scripts = lines_of(opts.scripts)
    opts.beside = scripts
    found = [(f'{s}:{n}', what) for s in scripts for n, what in static(s, read(s))]
    found += list(measured(opts, read))
    if found:
        print(f"\n[cost] {len(found)} finding{'s' if len(found) > 1 else ''}. Rule: {RULE} ({DOC}).")
        for where, what in found:
            print(f'  - {where} {what}')
    print(f"\ncheck-cost: {len(scripts)} scripts, {len(lines_of(opts.checks))} checks: {len(found) or 'no'} finding{'s' if len(found) != 1 else ''}.")
    return 1 if found else 0


if __name__ == '__main__':
    sys.exit(main())
