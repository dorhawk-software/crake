//! Preview exactly what will leave the window. Build the private copy
//! from known check labels; engine messages may contain arbitrary names.
use super::checks::Port;
use super::*;
use crate::motion::HoverExt as _;

#[derive(Default)]
pub(super) struct Review {
    open: bool,
    hidden: bool,
}

impl SignIn {
    pub(super) fn report_text(&self) -> String {
        let hidden = self.report.hidden;
        let subject = if hidden {
            "Tunnel 1".into()
        } else {
            format!("{} · {}", self.spec.display, self.spec.gateway)
        };
        if let Some(checks) = &self.checks {
            return self.check_report(subject, checks);
        }
        self.failure_report(subject)
    }

    fn check_report(&self, subject: String, checks: &checks::Checks) -> String {
        let mut lines = vec![subject];
        for row in checks.rows(&self.spec.gateway) {
            let mut line = row.words;
            if self.report.hidden {
                line = line.trim_end_matches(':').to_owned();
            } else if let Some(fact) = row.fact {
                line.push(' ');
                line.push_str(&fact);
            }
            lines.push(format!("{line}."));
        }
        if checks.port == Some(Port::Silent) && checks.waited > 0 {
            let last = lines.last_mut().expect("a report starts with its subject");
            last.pop();
            last.push_str(&format!(" for {} seconds.", checks.waited));
        }
        lines.join("\n")
    }

    fn failure_report(&self, subject: String) -> String {
        let Stage::Failed { reason, at } = &self.stage else {
            unreachable!("only failures have a report")
        };
        if self.report.hidden {
            let step = match at {
                0 => "reaching the gateway",
                1 => "signing in",
                _ => "starting the tunnel",
            };
            format!("{subject}\nFailed while {step}.")
        } else {
            format!(
                "Couldn’t sign in to {subject} ({}).\n{reason}",
                self.spec.protocol
            )
        }
    }

    pub(super) fn helpdesk_row(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let label = if self.report.open {
            "Hide report"
        } else {
            "Review helpdesk report"
        };
        let link = div()
            .id("review-report")
            .feedback()
            .timed(widgets::HOVER_TIME)
            .keys()
            .cursor_pointer()
            .ink(t.ink, t.accent)
            .underline()
            .font_weight(FontWeight::SEMIBOLD)
            .on_mouse_down(gpui_kit::MouseButton::Left, keep_press)
            .on_click(cx.listener(|this, _, _, cx| {
                this.report.open = !this.report.open;
                this.copied = None;
                cx.notify();
            }))
            .child(label)
            .test_support();
        let block = div()
            .mt(px(14.))
            .text_size(px(13.))
            .child(div().flex().pt(px(1.)).child(link));
        if !self.report.open {
            return block;
        }
        block.child(crate::motion::arrives(
            "report-preview",
            self.report_controls(t, cx),
        ))
    }

    fn report_controls(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        div()
            .child(
                checkbox(
                    "hide-names",
                    self.report.hidden,
                    "Hide names and addresses",
                    t,
                )
                .mt(px(12.))
                .keys()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.report.hidden = !this.report.hidden;
                    this.copied = None;
                    cx.notify();
                }))
                .test_support(),
            )
            .child(
                div()
                    .mt(px(16.))
                    .rounded(px(8.))
                    .p(px(12.))
                    .bg(t.surface)
                    .font_family(fonts::MONO)
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .child(crate::theme::breakable(&self.report_text())),
            )
            .child(
                buttons()
                    .mt(px(12.))
                    .child(
                        button("helpdesk", "Copy for helpdesk", Look::Quiet, t)
                            .keys()
                            .on_click(cx.listener(|this, _, _, cx| this.copy_for_helpdesk(cx)))
                            .test_support(),
                    )
                    .when(self.copied.is_some_and(|c| c.elapsed() < COPIED_FOR), |d| {
                        d.child(crate::controls::copied(t))
                    }),
            )
    }
}
