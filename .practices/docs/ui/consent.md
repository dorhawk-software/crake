# Consent without pressure

How an app asks for permission to collect or share something, and how
it asks the system for a permission. What may then leave the device, and
when, is in [crash-reports.md](../common/crash-reports.md).

## Two equal answers, no guilt

**What.**
- Consent is never pre-selected.
- A gentle visual preference is allowed. Both answers are the same size,
  equally readable, and free of guilt.
- Sensitive data goes past a lawyer before the screen ships.

**Why.** Scops is a baby-sleep app for tired parents, an audience that is
easy to pressure. On its anonymous-data screen (2026-11-14), the owner
wanted "yes" gently preferred. The line between a preference and a push
had to be written down, or the next round would cross it.

**Apply.**
1. Draw two equal buttons. The preferred one may carry the primary
   colour.
2. "No" carries no guilt and no cost: "No, thanks", never "I don't want
   to help".
3. Next to the buttons, say what is sent and what is never sent.
4. Changing your mind is one tap, in settings. The screen says where.
5. Nothing is collected before the answer. "No" means the collector
   never starts ([crash-reports.md](../common/crash-reports.md#consent-first-nothing-starts-before-the-user-agrees)).

**Check.** Both buttons have the same size and contrast. Neither is
selected when the screen opens. The screen says what is sent and where
to change the choice later.

## Explain before the permission prompt, and ask once

**What.** Before the system asks for a permission (notifications, the
camera, location), the app says in one line why it needs it. It asks only
when the person starts the feature, and only once.

**Why.** A phone's prompt can be shown only once; a refusal then sends
the person to Settings. A browser that is refused blocks the site the
same way. Obálka also stopped reporting the "not authorized yet" state as
an error
([87a249f](https://github.com/dorhawk-software/obalka/commit/87a249f)).

**Apply.**
1. A small screen or sheet with the reason and one button, "Continue",
   then the system's prompt. Its title or body names the permission
   ("Notifications, only when it counts"). Not "Turn on reminders" or "Allow": App
   Review refuses a button that asks for the permission itself
   ([mobile/app-review.md](../mobile/app-review.md#a-button-that-leads-to-a-permission-prompt-says-continue)).
   Until 2026-11-18 this rule asked for exactly such a button.
2. After a refusal, the feature says so where it is used, with a way to
   the system's settings. It never asks twice.
3. Web: call the browser's permission request from the person's own
   press on that button, never on page load.

**Check.** `check-permission-words` fails a button before the prompt
that says "Allow", "Turn on" and the like, in lint, claude-hook and
pre-commit. Its primer finding fails a view that asks for a permission
and doesn't name it in every language the app ships, a finding per
language that lacks it. Whether the reason is clear is `check-cold-read`'s
once `COLD_READ_SHOTS` is set, a fresh reader's record per screenshot
with its verdict clear ([visual-craft.md](visual-craft.md#a-screen-says-what-it-is-about));
until then it is review.
Until 8 Dec 2026 that was left to review, and a primer titled "Only when
it counts" never said "notifications". Fresh install: no prompt appears
until the feature is used; that is review.
