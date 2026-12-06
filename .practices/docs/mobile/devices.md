# Mobile: devices, test accounts and walks

What may run on which phone or emulator, how a feature is proven on a real
device, and how what happens on people's phones comes back as tests.

The rules that hold beyond phones live with every platform's:
[the service's test environment](../common/testing.md#the-services-test-environment-never-production)
and [a feature is done once it is walked in the real app](../common/testing.md#a-feature-is-done-once-it-is-walked-in-the-real-app)
in common/testing.md;
[a crash report from the field becomes a test](../common/crash-reports.md#a-crash-report-from-the-field-becomes-a-test)
and [expected refusals aren't reported](../common/crash-reports.md#expected-refusals-arent-reported)
(a locked phone's Keychain, a permission not yet answered) in
common/crash-reports.md;
[a live switch draws what a fresh start draws](../ui/behaviour.md#a-live-switch-draws-what-a-fresh-start-draws)
in ui/behaviour.md, with the `adb` and `simctl` commands.

Links point at commits in [Obálka](https://github.com/dorhawk-software/obalka).

## Never test on a device that holds real data

**What.** Development and tests use a dedicated demo device or emulator.
A device signed in to real accounts is never wiped, reset or used for a
test run.

**Why.** An Obálka emulator holding the owner's real accounts was wiped by
mistake on 2026-09-26, for a request to start Android clean. A demo
emulator (with a demo PIN) has been used for every test since.

**Apply.**
1. Name the demo device so it reads as one (`<App>_Demo`).
2. Write the real device's name in the project's local notes as hands-off.
3. "Start clean" means wiping the demo device, or making a new one.

**Check.** Every device command in the docs names the demo device.

## What the system draws is tried where the system draws it

**What.** The Dynamic Island, the lock screen and a widget are drawn by
the system, at its size and in its shape. Each state is opened there by a
UI test, on a simulator that has the surface. Everything in it must lie
inside the shape iOS clips it to. A change to it isn't done until that
test passed on it.

**Why.** On 1 Dec 2026 a beta's held-open island cut its buttons in half,
in all eight states. The owner saw it by looking at their phone: "Buttons
don't fit the island". Four things let it through:
- its board drew 160 pt of content and left out the camera's row, which
  iOS counts in those 160;
- the app's view was compared with the board, and the system's own
  drawing never was;
- the UI tests ran on an iPhone SE, which has no island;
- a debug assertion crashed the widget in three states, so a simulator
  would have shown nothing there.

On 4 Dec 2026 the fixed island was cut again, at its corners: a lock icon
lost its shackle, "4/4" its last digit and a caption its first letter.
Every element ended above 163 pt, so the test's `maxY` check passed.
Measured from the pixels on one device (an iPhone 18 Pro, iOS 27.2): the
island's frame was 374 × 124 pt at (14, 14), its corners 48 pt. iOS clips
its content to a shape 12 pt inside it, with concentric corners of 36 pt.
The default content margin of 18 pt puts a region's top corner, and the
bottom region's first characters, in that clipped corner. A horizontal
margin of 30 pt fixed it: `.contentMargins(.horizontal, 30, for: .expanded)`.

**Apply.**
1. Draw the board in the system's numbers, marked
   `data-island="expanded"`: 160 pt at most, the camera's row of 37 pt
   included, and nothing in the 12 pt band inside its edge or in its
   rounded corners.
2. Give the expanded regions a horizontal margin of 30 pt:
   `.contentMargins(.horizontal, 30, for: .expanded)`.
3. Write one UI test a state:
   - Terminate any running instance of the app, launch it, and wait for
     its first screen (a tab bar, say) before pressing home: the app may
     ask for the activity from that screen.
   - Find the island: the springboard's `otherElements` whose identifier
     contains `WidgetRenderer-Activities`.
   - Wait until its compact text (a countdown) exists. The island stands
     empty until the widget extension draws it, more than 4 s after a
     boot, and a press before that opens an empty island.
   - Open it (`press(forDuration: 1.5)`), and wait for at least four
     static texts.
   - Assert that the four corners of every static text's and image's frame
     lie inside `island.frame.insetBy(dx: 12, dy: 12)` with corners of
     36 pt, with 0.5 pt of slack. `check-ui-tests` looks for that
     `insetBy(dx:` and the radius.
4. Run them on an iPhone with an island, at extra-extra-large text. The
   full run ends with them.
5. Put the old layout back once: every test must fail.
6. Name the files and the command in `.practices/config`:
   `SURFACE_FILES` and `SURFACE_TESTS`. Then `check-surface --run`.

The numbers (12 pt, 36 pt) were measured on one device and OS. Measure
them again on a new iPhone or a new iOS before trusting them.

**Check.**
- `check-ui` (island) measures the marked board: its height, words or
  controls under the camera, and every line of words, picture and control
  against the clip shape, 12 pt inside the island with corners of its
  radius less 12.
- `check-ui-tests` fails an app with a `DynamicIslandExpandedRegion` that
  has no UI test holding it open and measuring it against the clip shape
  (a file with the springboard, `press(forDuration:`, `insetBy(dx:` and a
  corner radius), no run on an iPhone with an island, or no marked board.
  A `maxY` alone no longer passes.
- `check-surface` fails while `SURFACE_TESTS` haven't passed on these
  very sources, before the agent's turn ends and in pre-commit. It reads
  a stamp and never runs a simulator from a hook. The stamp hashes files
  only, tracked or new; a build folder (`.build`, `DerivedData`) and a
  link to a folder are left out.
- A state added without its test, a home screen widget and Android's
  notification: review.

## A UI test run starts from a removed app

**What.** Before an iOS UI test run, boot the simulator and remove the
app from it. The test's launch is then the app's only start.

**Why.** On 4 Dec 2026 an app's UI test got the onboarding, though its
launch arguments skip it. An earlier run had left a Live Activity
behind. The simulator's log showed iOS starting the app itself, about
12 s after the boot, and again after xcodebuild reinstalled it. The
test's first launch landed on that instance, which had none of the
test's arguments. A background refresh can do the same.

**Apply.**
1. Boot the simulator: `xcrun simctl boot <udid>`.
2. Remove the app: `xcrun simctl uninstall <udid> <bundle id>`.
3. Then run `xcodebuild test`, which installs it again.

Remove it before the run, never after it. `xcodebuild test` shuts the
simulator down when it ends, and an uninstall then fails with "Unable to
lookup in current state: Shutdown".

**Check.** Review: the script that runs the UI tests boots, uninstalls,
then tests. No kit script drives a simulator yet; a check in
`check-ui-tests` is planned ([ROADMAP.md](../ROADMAP.md)).

## Config that native tools rewrite is held by tests

**What.** Settings in native files that tools rewrite silently are
asserted by tests: Info.plist keys, Android backup rules, the iOS device
family, entitlements.

**Why.** A regenerated Info.plist drops the encryption-export key, and then
every TestFlight build stops at Apple's export question again (Obálka
owner decision, 2026-11-10). On Android 12 and later, `allowBackup="false"`
alone still allows device-to-device migration.

**Apply.** Parse the file in a test and assert the key's value. Say in the
test's header that it checks the setting, and that a device walk checked
the behaviour.

**Check.** Change the key by hand: the test fails.
