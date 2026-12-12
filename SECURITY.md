# Security

Crake's service runs with the rights to change a computer's network, so a hole in it matters. If you
found one, thank you for reporting it.

## Reporting a hole

Write to **ondrej@dorhawk.software**, with "Crake security" in the subject. Please don't open a public
issue, and leave out your company's gateways, names and addresses: made-up ones explain it as well.

What helps:

- Crake's version and the system.
- What someone could do with it, and what they need first: another account on the computer, a gateway
  they control, a file they get someone to import.
- The steps to see it happen.

Crake is made by one person, who will write back: whether it could be reproduced, and what happens
next. It's fixed in a new version, with a line in the [changelog](CHANGELOG.md) that says what it was
and names you, if you'd like that. Please wait with writing about it until the fix is released.

## Which versions

Fixes go into the newest release only. [The latest one](https://github.com/dorhawk-software/crake/releases/latest)
is the one to check against.

## What counts

In Crake's code: the service (`craked`), the app (`crake`), the helper it puts in a container or a
virtual machine (`crake-link`), the packages and the installers. For example:

- someone without the rights getting the service to change routes or DNS, or to run something;
- a gateway, a DNS answer or an imported profile making Crake do more than connect;
- a sign-in, a password or a certificate where others can read it;
- traffic leaving by another way than Crake says it does.

The connections themselves are made by openconnect, OpenVPN and strongSwan. A hole in one of those is
theirs to fix, but if Crake ships the program (on Windows and macOS) or uses it in an unsafe way,
write here too.
