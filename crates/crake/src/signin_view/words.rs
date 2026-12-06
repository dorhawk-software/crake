//! A client Crake doesn't know, in its own words (design/proposals/
//! client-words.html, B, chosen 2026-12-06): what it said since the last
//! answer in ink, the question last in bold; what came before folded
//! behind "Show the 14 lines before your last answer", muted above a
//! hairline when shown. The words scroll in a box of at most 12 lines,
//! kept at its end, so the question is always in sight. Until then the
//! window showed every line the client kept (openconnect's ~30 wrapped,
//! the window past the user's screen), and the question was hard to find.

use super::*;

/// The most lines the box shows before it scrolls.
const LINES_SHOWN: f32 = 12.;
/// A line of the client's words.
const LINE: f32 = 19.;
/// A gradient's angle: from the top down.
const DOWN: f32 = 180.;

impl SignIn {
    /// The client's words, B's box; none when it said nothing but a
    /// question Crake asks in its own words (client-asks.html, A).
    pub(super) fn client_words(
        &self,
        words: &crate::link::relay::Words,
        t: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let before = words.before.as_str();
        let Asking { said, question } = words.asking();
        let question = self.question_in_the_box().then_some(question);
        if said.is_none() && question.is_none() && before.is_empty() {
            return None;
        }
        let mut lines = div()
            .id("client-words")
            .max_h(px(LINE * LINES_SHOWN))
            .overflow_y_scroll()
            .track_scroll(&self.words_scroll)
            .font_family(fonts::MONO)
            .text_size(px(13.))
            .line_height(px(LINE))
            .whitespace_normal();
        // Shown only by the fold, which is there only with lines before.
        if self.earlier {
            lines = lines
                .children(before.split('\n').map(|l| line(l, t.muted)))
                .child(hairline(t.line_strong));
        }
        if let Some(said) = said {
            lines = lines.children(said.split('\n').map(|l| line(l, t.ink)));
        }
        if let Some(question) = question {
            lines = lines.child(line(question, t.ink).font_weight(FontWeight::BOLD));
        }
        let shown = div()
            .mt(px(14.))
            .py(px(10.))
            .px(px(14.))
            .rounded(px(8.))
            .bg(t.surface)
            .flex()
            .flex_col()
            .when(!before.is_empty(), |b| {
                b.child(self.fold(words.fold_label(self.earlier), t.ink, cx))
            })
            .child(
                div()
                    .relative()
                    .child(crate::controls::over(
                        "client-words",
                        lines,
                        &self.words_scroll,
                        window,
                        cx,
                    ))
                    .child(self.fade(t.surface)),
            );
        Some(shown)
    }

    /// The fold's action: its label, and Show or Hide on a press.
    fn fold(&self, label: String, ink: gpui_kit::Rgba, cx: &mut Context<Self>) -> impl IntoElement {
        // Quieter than a small action: the box's own words come first.
        div()
            .id("earlier")
            .mb(px(8.))
            .font_family(fonts::UI)
            .text_size(px(13.))
            .line_height(px(LINE))
            .text_color(ink)
            .underline()
            .cursor_pointer()
            .child(label)
            // A press on it is its own: the card's window drag doesn't take it.
            .on_mouse_down(gpui_kit::MouseButton::Left, super::widgets::keep_press)
            .on_click(cx.listener(|this, _, _, cx| {
                this.earlier = !this.earlier;
                this.to_the_end(cx);
            }))
            .test_support()
    }
}

/// What a client said since the last answer: the question is its last
/// line; a client that said only it has nothing above it.
struct Asking<'a> {
    // practices-allow types: the client's own words, as its terminal shows them
    said: Option<&'a str>,
    // practices-allow types: the client's own words, as its terminal shows them
    question: &'a str,
}

impl crate::link::relay::Words {
    /// What it said since the last answer, apart from the question.
    fn asking(&self) -> Asking<'_> {
        match self.since.rsplit_once('\n') {
            Some((said, question)) => Asking {
                said: Some(said),
                question,
            },
            None => Asking {
                said: None,
                question: &self.since,
            },
        }
    }

    /// "Show the 14 lines before your last answer" (`shown`: Hide).
    pub(super) fn fold_label(&self, shown: bool) -> String {
        let verb = if shown { "Hide" } else { "Show" };
        match self.before.split('\n').count() {
            1 => format!("{verb} the line before your last answer"),
            n => format!("{verb} the {n} lines before your last answer"),
        }
    }
}

impl SignIn {
    /// The top of the box, where lines scrolled away above fade into it.
    /// Decided as it's painted, once the box was laid out at its end:
    /// decided while drawing, by where the box was a frame before, the
    /// password's three lines kept the certificate's fade (2026-12-06,
    /// beside the proposal).
    fn fade(&self, surface: gpui_kit::Rgba) -> impl IntoElement {
        let scroll = self.words_scroll.clone();
        let faded = self.faded.clone();
        let paint = move |bounds: gpui_kit::Bounds<gpui_kit::Pixels>,
                          (),
                          window: &mut Window,
                          _: &mut gpui_kit::App| {
            // As a float: Pixels order totally, so a box at its end
            // (-0) read as scrolled away.
            let away = f32::from(scroll.offset().y) < 0.;
            faded.set(away);
            if away {
                window.paint_quad(gpui_kit::fill(
                    bounds,
                    gpui_kit::linear_gradient(
                        DOWN,
                        gpui_kit::linear_color_stop(surface, 0.),
                        gpui_kit::linear_color_stop(gpui_kit::Rgba { a: 0., ..surface }, 1.),
                    ),
                ));
            }
        };
        gpui_kit::canvas(|_, _, _| (), paint)
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(px(LINE))
    }

    /// The box to its end, as it's next laid out.
    pub(super) fn to_the_end(&self, cx: &mut Context<Self>) {
        self.words_scroll.scroll_to_bottom();
        cx.notify();
    }
}

/// One of the client's lines, a blank one kept as a line.
fn line(text: &str, color: gpui_kit::Rgba) -> Div {
    div()
        .min_h(px(LINE))
        .text_color(color)
        .child(breakable(text))
}

/// A word longer than this breaks between any two letters, as the
/// proposal's box breaks a pin or a cipher suite (`word-break:
/// break-all`); a shorter one moves to the next line whole.
const LONG_WORD: usize = 30;
/// Where a line may break without a mark (U+200B, zero width).
const MAY_BREAK: char = '\u{200b}';

/// The line, with each long word breakable between its letters: GPUI
/// breaks where Unicode allows, so `pin-sha256:…` went to its own line
/// after "pin-" (seen 2026-12-06 beside the proposal).
fn breakable(text: &str) -> String {
    text.split(' ')
        .map(|word| {
            if word.chars().count() <= LONG_WORD {
                return word.to_owned();
            }
            let mut out = String::with_capacity(word.len() * 2);
            for (i, c) in word.chars().enumerate() {
                if i > 0 {
                    out.push(MAY_BREAK);
                }
                out.push(c);
            }
            out
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Between what came before the last answer and what was said since: a
/// line's height, its hairline across the middle.
fn hairline(color: gpui_kit::Rgba) -> Div {
    div()
        .h(px(LINE))
        .flex()
        .items_center()
        .child(div().w_full().h(px(1.)).bg(color))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_longer_than_a_line_breaks_between_its_letters() {
        let pin = "pin-sha256:XuG6bOKM6Zyg2nvPM2zR5c1VXAgHgppG/fLtUet03iE=";
        let shown = breakable(&format!("    --servercert {pin}"));
        assert!(
            // practices-allow types: the client's line, as the box draws it
            shown.starts_with("    --servercert p\u{200b}i\u{200b}n\u{200b}-\u{200b}s"),
            "{shown}"
        );
        assert_eq!(
            shown.replace(MAY_BREAK, ""),
            format!("    --servercert {pin}")
        );
        // Words of a line's length stay whole.
        let plain = "To trust this server in future, perhaps add this";
        assert_eq!(breakable(plain), plain);
    }
}
