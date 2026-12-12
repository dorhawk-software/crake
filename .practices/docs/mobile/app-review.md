# Mobile: App Review

What Apple's App Review refused, and the checks that keep each refusal
from coming back. Each rule here was a rejection of an iPhone app
(Screen Time limits, SwiftUI, XcodeGen) in November 2026. A rejection
costs days: the fix, a new build, and the queue again.

The app is private, so its commits aren't linked; the dates are. The
release rules are in [releases.md](releases.md), the permission
explanation in [ui/consent.md](../ui/consent.md#explain-before-the-permission-prompt-and-ask-once).

Four rejections taught rules that hold on every platform, so they live
in [ui/behaviour.md](../ui/behaviour.md) with the iOS how beside them:
[every screen fits the smallest window at the largest text size](../ui/behaviour.md#every-screen-fits-the-smallest-window-at-the-largest-text-size),
[an accessibility audit runs on every screen](../ui/behaviour.md#an-accessibility-audit-runs-on-every-screen-the-first-run-ones-too),
[every screen state is audited before it's built](../ui/behaviour.md#every-screen-state-is-audited-before-its-built)
and [every shipped language is audited for cut-off text](../ui/behaviour.md#every-shipped-language-is-audited-for-cut-off-text).
[UI tests pin the app's language](../common/testing.md#ui-tests-pin-the-apps-language)
is in common/testing.md.

## Every rejection becomes a practice and a check before the resubmission

**What.** A rejection from App Review is fixed in the app, written here
as a rule, and given a check that would have caught it. All three land
before the build goes back to review.

**Why.** The same app was stopped three times in a week: for an
entitlement (13 Nov 2026, Guideline 2.5.1), a button's words (16 Nov,
5.1.1(iv)) and a crowded screen (18 Nov, 4). Apple found each one; no
check did. A fix with no check lets the next screen or target make the
same mistake. All three reviews ran on an iPad Air 11-inch (M3), though
the app was for iPhone only.

**Apply.**
1. Quote Apple's message and the guideline in the rule's Why.
2. Reproduce it first, where the reviewer saw it. The message's "Review
   Environment" names the device, its OS and the build reviewed; its
   "Rejection Attachments" hold the reviewer's screenshot. Then match
   the text size and light or dark.
3. Write the check, break it once to see it fail, and wire it into the
   gate ([common/gates.md](../common/gates.md)).
4. In App Store Connect, a rejected item blocks "Resubmit to App Review"
   until it is marked resolved. Through the API: `PATCH
   /v1/reviewSubmissionItems/{id}` with `resolved: true`.
5. Reply in Resolution Center with what changed, in two or three lines.

**Check.** Review: the resubmission's commit range adds a rule here and
a check in the kit or the project's `.practices/lint.d/`.

## Every binary carries the entitlements its frameworks need

**What.** Every executable in the archive that links a framework gated
by an entitlement carries that entitlement: the app, and each extension
and widget. FamilyControls, ManagedSettings and DeviceActivity need
`com.apple.developer.family-controls`; HealthKit needs
`com.apple.developer.healthkit`; HomeKit `com.apple.developer.homekit`.

**Why.** On 13 Nov 2026, App Review's automated check stopped the app
before review could start, under Guideline 2.5.1 (Software
Requirements): "An automated analysis indicates the app uses one or more
Screen Time APIs but the app has not been submitted with the Family
Controls entitlement". The app and four extensions had it. The
widget compiled the shared source folder, so its binary linked
ManagedSettings without it. Two days and a resubmission. Nothing in the
build failed: Xcode signs a binary with whatever entitlements it is given.

**Apply.**
1. Keep gated frameworks out of the shared code a widget compiles. Put
   the Screen Time calls in a folder only the targets that need them
   compile.
2. Or give each target that compiles them the entitlement, as the app
   did (an XcodeGen template per kind of target helps).
3. Before each upload, check the archive, not the project: a Swift
   package can link a gated framework too.

**Check.** `check-xcode` reads each target's sources and frameworks from
the `.xcodeproj` and finds a gated import without its entitlement. It
runs in lint, in claude-hook after an edit to the project, an
entitlements file or Swift, and in pre-commit. `check-ios-artefact`
reads the built `.xcarchive` or `.ipa` with `otool -L` and `codesign`.
claude-hook runs it after the agent's `xcodebuild archive` or
`-exportArchive`, and before any upload the agent starts (PreToolUse):
`-exportArchive` whose export options say `upload`, `altool
--upload-app` or `--upload-package`, `iTMSTransporter -m upload`. A
failing build, or one the command doesn't name, isn't sent. Until 1.13.0
the check came after `-exportArchive`, when an upload had already gone.
An upload by hand or by CI isn't checked yet (ROADMAP.md).
`ENTITLED_FRAMEWORKS` in `.practices/config` adds pairs.

## The app is built for the devices it declares

**What.** Every target that ships (the app, each extension) is built for
the same device families, the ones the project says it supports. An
iPhone-only app says `TARGETED_DEVICE_FAMILY = 1` on every target, and
`UIDeviceFamily` in each bundle is `[1]`.

**Why.** Build 11 of the app shipped as an iPad app too, and App Store
Connect then demanded 13-inch iPad screenshots. XcodeGen's iOS preset
sets `"1,2"` on each target, which beats the project-level `"1"`. The
fix was to repeat `"1"` on every target.

**Apply.**
1. Set the family at the project level, and repeat it on every target
   when a generator writes its own.
2. Set `DEVICE_FAMILY` in `.practices/config` when the project level
   doesn't say it.
3. Check the archive's `Info.plist` files, not only the project.

**Check.** `check-xcode` compares each shipped target's
`TARGETED_DEVICE_FAMILY`, in each build configuration, with the declared
family. `check-ios-artefact` compares each bundle's `UIDeviceFamily`. They
run where the entitlement check runs, above.

## A button that leads to a permission prompt says Continue

**What.** The button on the app's own screen before a system permission
prompt says "Continue" or "Next". Never "Allow", "Grant", "Enable",
"Turn on" or "Give access": only the system's prompt asks. Swiping the
screen away still dismisses it.

**Why.** On 16 Nov 2026 App Review refused the app under Guideline
5.1.1(iv): "A custom message appears before the permission request, and
to proceed users press an 'ALLOW SCREEN TIME ACCESS' button. Use words
like 'Continue' or 'Next' on the button instead." Four buttons changed:
onboarding for oneself and for a child, a status card's "Allow", and a
notification primer. The primer's "Allow notifications" and "Not now"
became one Continue.

**Apply.**
1. The screen says, in one line, why the app needs the permission
   ([ui/consent.md](../ui/consent.md#explain-before-the-permission-prompt-and-ask-once)).
2. Its one button says Continue, in each language: "Pokračovat",
   "Continuar", "Tiếp tục".
3. When the person says no and a feature can't work without the
   permission, the feature says so where it's used, with a button that
   opens Settings (`UIApplication.openSettingsURLString`). It never
   shows the explanation again to ask twice. This is Apple's own next
   step in the 16 Nov message.
4. Delete catalog entries no code uses any more. Xcode marks them
   `"extractionState": "stale"` only after a build, and they still ship.

**Check.** `check-permission-words` reads the copy files and the code.
A whole string that is a grant verb and a permission is a finding
anywhere: "Allow notifications", "Povolit Čas u obrazovky", "Permitir
acceso a tus fotos". A bare "Allow" is one in a file that asks
the OS for a permission. It knows English, Czech, Spanish and
Vietnamese; `PERMISSION_VERBS` and `PERMISSION_NOUNS` add words. A
catalog entry marked stale is skipped; every other entry counts. A step
in a guide that names a setting is marked `practices-allow permission:
<reason>`. It also fails a view that asks for a permission and doesn't
name it in every language the app ships (a finding per language that
lacks it), like the primer that never said
"notifications" ([ui/visual-craft.md](../ui/visual-craft.md#a-screen-says-what-it-is-about)).
It runs in lint, claude-hook (edits, Stop) and pre-commit.
Whether a button with other words leads to a prompt, and the Settings
link after a refusal, are review.

## An audit exception names its element

**What.** An exception in the audit's closure names the element it
excuses (an identifier, a label, a frame) and says why the finding is
false. It never turns a check off for the whole app.

**Why.** On 25 Nov 2026 a board row's category line wrapped on an
iPhone 15 Pro in Czech, and the line touched its row's edges. The
audit's closure returned true for every `.textClipped` issue, "checked
by eye at accessibility text sizes". Nobody looked, so the check was off.

**Apply.** `if issue.auditType == .textClipped, issue.element?.identifier
== "appName" { return true }`, with a comment saying why it's false.
For a finding you can't place yet, fix the screen instead.

One exception names no element. A run in another language than the
source may excuse every finding: `if language != "en" { return true }`.
That run is for the pictures, read for cut-off text. The source
language's run keeps every check
([Every shipped language is audited for cut-off text](../ui/behaviour.md#every-shipped-language-is-audited-for-cut-off-text)).

**Check.** `check-ui-tests` fails on a line in an audited file that
returns true on the audit type alone: `auditType == .x { return true }`
or `case .x: return true`. It runs in lint, claude-hook and pre-commit.
The language line names no audit type, so it passes. An exception that
names an element too broadly is review, and so is a language line that
excuses the source language too.
