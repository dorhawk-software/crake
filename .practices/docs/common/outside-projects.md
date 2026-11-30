# Working in someone else's project

For a contribution to a project whose maintainer isn't the owner: an
open-source tool offered help, a repository of another team. The other
practices still hold. These say whose decisions are whose.

The incident behind all four rules: on 2026-11-29 the owner offered help
with the web UI of an open-source tool. The work reached its maintainer as
a pull request under another account, so no commit is linked here.

## The identity is the maintainer's

**What.** A contribution keeps the project's name, logo, colours, words,
page order and addresses. The identity pass
([ui/identity-pass.md](../ui/identity-pass.md)) is for the owner's own
products. It isn't run on someone else's unless they ask for it.

**Why.** The first proposal gave the tool a teal palette, a new typeface
and a new logo mark. The owner stopped it: "this is someones open source
project, someones baby who has been working on it for years probably, and
here I come and i am like 'bruv, change everything, colours, shit,
logo,...'". The whole round was drawn again.

**Apply.**
1. Before drawing, write down what the project's identity is made of, and
   agree with the owner what stays
   ([Keeping an identity is a list](../ui/identity-pass.md#keeping-an-identity-is-a-list)).
2. Draw with the project's own parts: load its stylesheet, its logo and
   its colours into the board.
3. Ask of each drawing: would a user of the tool know it as the same tool?

**Check.** A reviewer sees today's screen beside each proposal, and names
the tool from the proposal alone.

## The broken comes first, a redesign is their choice of two

**What.** The contribution leads with faults anyone can reproduce, each
with its place in the code. Taste comes after, as two drawn options: one
close to today, one that goes further. Each says what it costs. Nothing
is built before the maintainer picks.

**Why.** The first page had 24 findings and drawings over 21 screens, for
one person who maintains the tool in free time. A fresh reader, asked to
read as the maintainer, said where they would stop. Eight faults, short
fixes and two options were left.

**Apply.**
1. Run each fault in the real app, or say that it comes from reading.
2. Draw both options with the same data and the same states.
3. List each option's costs as plainly as its reasons: what moved, what
   is hidden, what is no longer the framework's own.
4. Make their answer easy: a few questions, each with its pictures.

**Check.** An independent reader in the maintainer's place reads it to
the end. A second one checks each claim against the code.

## Who it comes from is agreed before the first push

**What.** Four things are settled with the owner before anything is
public: the account that opens it, the commit email, the account or
organization that holds the fork, and how the owner introduces
themselves.

**Why.** The account and the email were agreed, and the fork's place was
not asked. It was made under the personal account, and the owner wanted
the organization's. The fork was transferred with the pull request open.
Every picture link in its text had to change, and its edit history shows
it. The introduction was rewritten too: "write more friendly".

**Apply.** Ask all four in one questionnaire
([Feedback is asked in a questionnaire](agent-working-rules.md#feedback-is-asked-in-a-questionnaire)).
Pictures a pull request shows load from the fork's branch: settle the
fork before writing their links.

**Check.** Before the push: the fork's owner, the author and email of
each commit, and the account `gh` acts as, each compared with the answer.

## Their rules win, and the kit stays out of their repository

**What.** The project's contributing guide, formatter and tests come
before these practices. The kit can be used on the work, and none of it
is committed there.

**Why.** The tool's guide asks for a discussion first, and for the AI
model to be named. The owner asked for the practices to be adopted "but
do not commit". The kit was kept out with the clone's own ignore file,
and the gates then saw no boards, as those were ignored too
([The gate visits every file](gates.md#the-gate-visits-every-file)).

**Apply.**
1. Read the contributing guide, the licence and the last few merged pull
   requests first.
2. Adopt the kit privately: list `.practices/`, `.claude/`, `CLAUDE.md`,
   the update workflow and the boards in `.git/info/exclude`.
3. Say what that leaves off
   ([Adoption says what is off](gates.md#adoption-says-what-is-off)).
   `.claude/settings.json` can be ignored and still run claude-hook.

**Check.** `git status` is clean, and the branch's diff against theirs
(`git diff --stat upstream/main...`) names only the contribution.
