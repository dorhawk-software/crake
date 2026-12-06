# Mobile: lifecycle and screens

A phone app goes to the background, gets tapped twice, asks for
permissions and is shown in the app switcher. These rules keep each of
those from leaking data or doing something twice. The drawing rules are
in [ui/visual-craft.md](../ui/visual-craft.md).

How a screen behaves on any platform is in
[ui/behaviour.md](../ui/behaviour.md), with React Native's and iOS's how
beside each rule: no layout jumps, text takes its container's width, a
control fades as one piece, the largest text size and reduced motion, a
tap outside a field ends typing, a cold-start tap is queued, and the
first screen never waits on the network. Explaining before a permission
prompt is in [ui/consent.md](../ui/consent.md#explain-before-the-permission-prompt-and-ask-once).

Links point at commits in [Obálka](https://github.com/dorhawk-software/obalka).

## Modals close when the app goes to the background

**What.** Sheets, dialogs and menus close when the app leaves the
foreground.

**Why.** In Obálka, a modal drew above the lock screen's privacy cover, so
the app switcher could show a message while the lock was on.

**Apply.** A shared hook (`useCloseOnBackground`) on every modal,
listening to `AppState`.

**Check.** Open a sheet, go home, look at the app switcher: the cover
shows, not the sheet.

## The privacy cover lives where the OS calls it

**What.** The cover that hides the screen in the app switcher is shown and
hidden in the callbacks the OS actually calls. On iOS with scenes, those
are the scene delegate's.

**Why.** Under the iOS 27 SDK an app must adopt scenes. The app delegate's
hooks then stop being called, and the cover silently stopped appearing
([3cbb48f](https://github.com/dorhawk-software/obalka/commit/3cbb48f)).

**Apply.** Put the cover in `sceneWillResignActive` and
`sceneDidBecomeActive`. A test asserts the scene delegate has both.

**Check.** Walk it on a device after every Xcode upgrade.

## An action with no idempotency key runs once

**What.** A button whose action the server can't de-duplicate (sending a
message, paying) is guarded by a single-flight flag held in a plain
variable, not in component state.

**Why.** Obálka's server has no idempotency key: a second send is a second
official message. State updates are asynchronous, so two taps in one frame
both saw "not sending". The test helper presses the same handler twice in
one tick; two `fireEvent.press` calls only test a slow double tap.

**Apply.** `useSingleFlight` with a `useRef` flag; disable the button too.

**Check.** A test calls the handler twice synchronously; the server fake
sees one call.

## Every string names its face, checked on Android

**What.** Every piece of text the app draws names the app's typeface,
at the face for its weight. That includes the words inside a UI kit's
buttons and fields. A test of the props is not proof; the device is.

**Why.** Obálka draws in Public Sans, but Tamagui's `Button` and
`Input` set no face. Their words fell back to the system's, Roboto on
Android, on nine buttons and every field. Handing the face to the
button's `fontFamily` prop did not hold either. The test saw
`PublicSans-Bold`, while Android resolved the face again from the kit's
own tokens by weight. The owner's walk still showed Roboto
([4098c28](https://github.com/dorhawk-software/obalka/commit/4098c28)).

**Apply.**
1. On Android each weight of a custom font is its own named face
   (`PublicSans-Bold`), with no synthetic bold. Pick the face from the
   weight in one place.
2. Wrap the kit's text-bearing parts once, in the theme module. The
   wrapper sets the face, so the next button is right untold.
3. When the kit re-resolves the face, draw the label yourself in the
   platform's `Text`, with the face and a line height in its style.
4. A hidden input laid over drawn boxes (a code field) keeps a tiny
   opacity and a 1 px font. At full size its text shows faintly
   through; at opacity 0 iOS offers no code to it
   ([a35f9dd](https://github.com/dorhawk-software/obalka/commit/a35f9dd)).

**Check.** A test asserts the face on the rendered text, and fails
without the wrapper. Then crop each kind of label on an Android
emulator at full size, and compare the letter shapes: Roboto's flat
"S" and "a" give it away.
