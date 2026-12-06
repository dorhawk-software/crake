"""The ratchet the Python audits share, as ratchet.mjs is check-ui's and check-copy's (common/gates.md, "A ratchet
for a rule you can't meet yet"): a baseline of "path<TAB>rule<TAB>count" lines. A file's findings for one rule are
held while their count is at most the baseline's; more, and all of them are shown; fewer, and the count is to be
lowered: a count may only fall. What is held is counted on every run and listed by --held, so the debt stays in
sight.

A baseline of the old "path count" lines (check-scale before 1.30.2) is refused, not read: it held a file's
findings of every rule under one count, so a new finding of one rule hid behind a fixed one of another."""
import os


class OldBaseline(Exception):
    """The baseline holds a count per file, not per file and rule."""


def plural(n, word):
    return f"{n} {word}{'' if n == 1 else 's'}"


def read_baseline(path):
    """The counts a baseline allows, by (path, rule); none when there is no file."""
    allowed = {}
    if not path or not os.path.isfile(path):
        return allowed
    for line in open(path, encoding='utf-8'):
        line = line.rstrip('\n')
        if not line.strip() or line.startswith('#'):
            continue
        parts = line.split('\t')
        if len(parts) != 3 or not parts[2].isdigit():
            raise OldBaseline(line)
        allowed[(parts[0], parts[1])] = int(parts[2])
    return allowed


def counts_of(findings):
    counts = {}
    for f in findings:
        counts[(f.file, f.rule)] = counts.get((f.file, f.rule), 0) + 1
    return counts


def write_baseline(path, findings, tool, what, noun):
    """Today's findings (each with .file and .rule), written as the baseline."""
    with open(path, 'w', encoding='utf-8') as out:
        out.write(f'# {what}, per {noun} and rule: "path<TAB>rule<TAB>count".\n'
                  f'# {tool} fails when a count rises, and when it falls until it is lowered here; {tool} --held lists them.\n'
                  f'# Written by {tool} --write-baseline; at zero, delete the file.\n')
        for (file, rule), n in sorted(counts_of(findings).items()):
            out.write(f"{file}\t{rule}\t{n}\n")
    print(f"{tool}: wrote {path}, {plural(len(findings), 'finding')} on {plural(len({f.file for f in findings}), noun)}.")


def ratchet(findings, allowed, checked, baseline):
    """(shown, held, notes): the findings shown, those the baseline holds, and a note for each count that rose or
    fell. checked: the files this run read (a count falls only on a file it read). A line for a file that isn't
    there any more (deleted, renamed) is a note on every run, whichever files the run read: until 1.30.2's review
    it was held silently forever, while check-english and the old check-scale asked for it to go."""
    counts, holds, notes = counts_of(findings), set(), []
    for key in sorted(set(counts) | set(allowed)):
        have, may = counts.get(key, 0), allowed.get(key)
        if may is None:
            continue
        file, rule = key
        if not os.path.isfile(file):
            notes.append(f"{file} [{rule}]: isn't here any more: remove its line from {baseline}.")
            continue
        if have > may:
            notes.append(f"{file} [{rule}]: {plural(have, 'finding')}, more than the {may} {baseline} allows: fix the new ones (below).")
            continue
        holds.add(key)
        if have < may and file in checked:
            notes.append(f"{file} [{rule}]: down to {have}: lower its number in {baseline} to {have}" + (", or remove its line." if have == 0 else "."))
    shown = [f for f in findings if (f.file, f.rule) not in holds]
    held = [f for f in findings if (f.file, f.rule) in holds]
    return shown, held, notes


def print_notes(notes):
    """The notes, as a group of findings of their own, each with its fix."""
    if not notes:
        return
    print(f"\n[ratchet] {plural(len(notes), 'finding')}. Rule: A ratchet for a rule you can't meet yet: a count may only fall (.practices/docs/common/gates.md).")
    for n in notes:
        print(f"  - {n}")


def held_line(held, tool, noun, baseline, listed):
    """The line every run that holds something prints, with its count per rule, so the held debt stays in sight."""
    if not held:
        if listed:
            print(f"{tool}: nothing held ({baseline}).")
        return
    rules = {}
    for f in held:
        rules[f.rule] = rules.get(f.rule, 0) + 1
    per_rule = ', '.join(f"{rule} {n}" for rule, n in sorted(rules.items()))
    print(f"{tool}: {plural(len(held), 'finding')} held on {plural(len({f.file for f in held}), noun)} ({per_rule}; {baseline}); "
          + ("listed above: fix them, then lower their counts there." if listed else f"list them with {tool} --held."))
