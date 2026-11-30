//! Sign-in: a code of six digits, a box for each, where the gateway's own
//! words say so ("Enter your 6-digit OTP."); any other code has one field
//! (the user, 2026-11-30).

use gpui_kit::base::OtpInput;
use gpui_kit::{Focusable, KeyDownEvent};

use super::*;

/// How many digits such a code has.
pub(super) const DIGITS: usize = 6;

/// Whether the gateway asks for six digits and nothing else. One that also
/// takes words ("or type push"), or a PIN before them, needs the field.
pub(super) fn six_digits(prompt: &Prompt) -> bool {
    if !matches!(prompt.ask, Ask::Secret | Ask::Text) || crate::signin::asks_password(prompt) {
        return false;
    }
    let words = format!("{} {}", prompt.words.as_deref().unwrap_or(""), prompt.label);
    let words = words.to_lowercase().replace('-', " ");
    let said: Vec<&str> = words
        .split(|c: char| !c.is_alphanumeric() && c != '+')
        .filter(|w| !w.is_empty())
        .collect();
    let six = said
        .windows(2)
        .any(|w| matches!(w[0], "6" | "six") && matches!(w[1], "digit" | "digits"));
    let other = [
        "or", "pin", "password", "push", "phone", "sms", "then", "followed", "append", "+",
    ];
    six && !said.iter().any(|w| other.contains(w))
}

impl SignIn {
    /// The boxes, the next one to fill in the accent while typing.
    pub(super) fn code_boxes(
        &self,
        t: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let state = self.code.read(cx);
        let typed: Vec<char> = state.value().chars().collect();
        let next = state
            .focus_handle(cx)
            .is_focused(window)
            .then(|| typed.len().min(DIGITS - 1));
        let boxes = (0..DIGITS).map(|i| code_box(typed.get(i), next == Some(i), t));
        div()
            .id("code")
            .on_key_down(cx.listener(Self::code_key))
            .on_mouse_down(
                gpui_kit::MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    this.code.update(cx, |c, cx| c.focus(window, cx));
                }),
            )
            .child(OtpInput::new(&self.code).flex().gap(px(8.)).children(boxes))
            .test_support()
    }

    /// What the boxes' own keys don't do: Enter answers, and a code pasted
    /// keeps its digits.
    fn code_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        if key.key == "enter" {
            return self.answer(cx);
        }
        if key.key == "v" && key.modifiers.secondary(cx) {
            let pasted = cx.read_from_clipboard().and_then(|c| c.text());
            let code = digits(&pasted.unwrap_or_default());
            self.code.update(cx, |c, cx| c.set_value(code, window, cx));
        }
    }
}

/// The digits of what was pasted ("418 205"), as many as there are boxes.
fn digits(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_digit)
        .take(DIGITS)
        .collect()
}

fn code_box(digit: Option<&char>, next: bool, t: &Theme) -> Div {
    div()
        .w(px(38.))
        .h(px(46.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .when(next, |b| b.border_2().border_color(t.accent))
        .when(!next, |b| b.border_1().border_color(t.line_strong))
        .font_family(fonts::MONO)
        .text_size(px(20.))
        .children(digit.map(char::to_string))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn six(label: &str, words: &str) -> bool {
        six_digits(&Prompt {
            label: label.into(),
            words: Some(words.into()),
            ask: Ask::Secret,
            refused: false,
        })
    }

    #[test]
    fn boxes_only_where_the_gateway_says_six_digits() {
        assert!(six("Passcode", "Enter your 6-digit OTP."));
        assert!(six("Code", "Type the six digits from your app."));
        assert!(!six("Passcode", "Enter your OTP."));
        assert!(!six("Passcode", "Enter your 16-digit OTP."));
        assert!(!six("Passcode", "Enter your 8-digit OTP."));
    }

    #[test]
    fn a_code_that_may_be_something_else_has_the_field() {
        assert!(!six("Passcode", "Enter a 6-digit passcode or type push."));
        assert!(!six("Passcode", "Enter your PIN and the 6-digit token."));
        assert!(!six("Passcode", "Your password followed by the 6 digits."));
    }

    #[test]
    fn a_pasted_code_keeps_its_digits() {
        assert_eq!(digits(" 418 205\n"), "418205");
        assert_eq!(digits("4182059"), "418205");
        assert_eq!(digits("none"), "");
    }
}
