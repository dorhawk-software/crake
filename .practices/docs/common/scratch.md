# What a check writes

Checks run dozens of times a day. What each run leaves adds up, on an SSD
that can't be replaced. These rules keep the writes small and off it.

`check-scratch` holds them in a project's own scripts, in lint, in
claude-hook after each edit and in pre-commit.

## What is big goes to the scratch place

**What.** Renders, screenshots, test result bundles and browser profiles
go to a folder from `.practices/bin/scratch NAME`. It is on the machine's
external disk when it has one, else in the temp folder.

**Why.** A Mac with builds, simulators and caches on an external disk
still wrote 180 GB a day to its internal SSD. One project's screen
comparison wrote 637 MB a run to the temp folder. Two checks had left
102 GB there (2026-11-30).

**Apply.**
1. The machine says where: one line in `~/.config/practices/scratch`, or
   `PRACTICES_SCRATCH`. A project never does: its other developers have
   other disks.
2. `out=$(.practices/bin/scratch board-match)`.
3. An unplugged disk is passed over, never created as a folder.
4. Small text files may stay in `mktemp`.
5. Don't move the whole `TMPDIR`: ejecting the disk breaks every open
   shell.

**Check.** `check-scratch`: a result bundle or a browser profile put in
the temp folder.

## A run removes what it wrote

**What.** A run that passed removes its folder. A failed one keeps it for
reading; only the 2 newest stay, for a day.

**Why.** 744 run folders, 110 GB, had piled up in a temp folder that the
system clears only after days. Nobody had opened one that passed.

**Apply.**
1. `.practices/bin/scratch --done "$out"` when the run passed.
2. `scratch` sweeps the ended runs of its name each time it makes one.
3. A plain `mktemp -d` has a `trap 'rm -rf …' EXIT` beside it.

**Check.** `check-scratch`: a script that makes a temp folder and removes
none.

## A headless Chrome downloads nothing

**What.** A headless Chrome starts with the flags in
`.practices/bin/chrome-quiet.mjs`.

**Why.** Each start with a fresh profile downloaded about 42 MB of models
and cloned the app: 132 MB written in five paired starts, 33 MB with the
flags. 1,571 download folders and 3,337 clones had been left. Six boards
rendered the same, pixel for pixel (2026-11-30).

**Apply.** Import `QUIET`, or copy its flags into a script that can't.

**Check.** `check-scratch`: Chrome started headless in a file without
`--disable-component-update`.
