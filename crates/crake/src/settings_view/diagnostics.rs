//! Diagnostics (design/proposals/report-in-settings.html, A): the report,
//! out of everyday view, where someone helping you would send you
//! ("Settings, Diagnostics, Save a report"). Saving keeps the button as it
//! is (nothing in the row moves); what's happening, then how it went, is
//! said in a box under the row while you stay in Diagnostics
//! (design/proposals/report-saved-line.html, A): another section or closing
//! Settings takes a result away, never a save still under way, and a save
//! that ends with Settings closed is said in a notification.

use super::*;

/// After this long, saving says how long it's been (as New tunnel's
/// "Asking the gateway… 6 s"): a slow save on a broken network doesn't
/// look stuck.
const SAY_SECONDS_AFTER: std::time::Duration = std::time::Duration::from_secs(2);

/// The report's state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum Report {
    #[default]
    None,
    /// craked is being asked, since then (a few seconds; longer when the
    /// internet is what's broken).
    Saving(std::time::Instant),
    /// Written: the file, and whether names and addresses were left out
    /// (today's file and one saved after switching hiding on share a name).
    Saved(std::path::PathBuf, bool),
    /// Not written: the system's reason.
    Failed(String),
}

impl Report {
    /// CRAKE_SHOW=settings:diagnostics:saved / :saving (development).
    pub(super) fn shown() -> Self {
        match std::env::var("CRAKE_SHOW").as_deref() {
            Ok("settings:diagnostics:saved") => Self::Saved(
                crate::report::default_folder()
                    .join(crate::report::file_name(&jiff::ZonedDateTime::now())),
                false,
            ),
            Ok("settings:diagnostics:saving") => Self::Saving(std::time::Instant::now()),
            _ => Self::None,
        }
    }

    /// Diagnostics left for another section: a result has been said and
    /// goes; a save still under way stays, to say how it went.
    pub(super) fn left(&mut self) {
        if matches!(self, Self::Saved(..) | Self::Failed(_)) {
            *self = Self::None;
        }
    }
}

/// "Saved crake-report-2026-10-19.txt in Documents, names and addresses
/// left out."
pub(super) fn saved_said(path: &std::path::Path, hidden: bool) -> String {
    let file = path.file_name().map(|f| f.to_string_lossy().into_owned());
    let folder = path
        .parent()
        .and_then(|p| p.file_name())
        .map(|f| f.to_string_lossy().into_owned());
    let left_out = if hidden {
        ", names and addresses left out"
    } else {
        ""
    };
    match (file, folder) {
        (Some(f), Some(d)) => format!("Saved {f} in {d}{left_out}."),
        (Some(f), None) => format!("Saved {f}{left_out}."),
        _ => format!("Saved{left_out}."),
    }
}

/// A report not saved, under the row or in a notification.
const FAILED: &str = "Couldn\u{2019}t save the report.";

/// How to make the same file from a terminal, on this system (neither
/// Windows nor macOS puts `crake` on the PATH).
fn in_a_terminal() -> &'static str {
    if cfg!(windows) {
        "\"C:\\Program Files\\Crake\\crake.exe\" report"
    } else if cfg!(target_os = "macos") {
        "/Applications/Crake.app/Contents/MacOS/crake report"
    } else {
        "crake report"
    }
}

impl Settings {
    pub(super) fn diagnostics(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let hide = cx.global::<Prefs>().hide_hosts;
        let hosts = if hide {
            "The hosts you reached are left out. Addresses of this computer, its router and its VPNs stay."
        } else {
            "The report names the hosts you reached. It also has the addresses of this computer, its router and its VPNs."
        };
        let saving = matches!(self.report, Report::Saving(_));
        let button = small_button(
            "report",
            "Save report\u{2026}",
            if saving { t.muted } else { t.ink },
            None,
            t,
        )
        .when(saving, |b| b.cursor_default())
        .keys()
        .on_click(cx.listener(|this, _, _, cx| this.save_report(cx)))
        .test_support();
        group()
            .child(
                div()
                    .py(px(16.))
                    .border_b_1()
                    .border_color(t.line)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(20.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(px(15.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("Save a report for someone helping you"),
                                    )
                                    .child(sub(
                                        "Network settings, connectivity checks and Crake’s logs. Never passwords, sign-ins or keys.",
                                        t,
                                    )),
                            )
                            .child(div().flex_none().child(button)),
                    )
                    .child(sub("The report stays on this computer. Read it before you send it.", t))
                    .children(self.report_status(t))
                    .child(self.preview_button(t, cx))
                    .child(self.sample(hide, t, cx))
                    .child(Self::names_row(hosts, t, cx)),
            )
            .child(Self::terminal(t.muted))
    }

    fn terminal(muted: gpui_kit::Rgba) -> Div {
        div()
            .mt(px(14.))
            .flex()
            .flex_wrap()
            .gap(px(6.))
            .text_size(px(13.))
            .text_color(muted)
            .child("Or in a terminal:")
            .child(div().font_family(fonts::MONO).child(in_a_terminal()))
    }

    fn names_row(text: &str, t: &Theme, cx: &Context<Self>) -> Div {
        div()
            .mt(px(16.))
            .border_t_1()
            .border_color(t.line)
            .py(px(16.))
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Names and addresses"),
                    )
                    .child(sub(text, t)),
            )
            .child(
                small_button("report-privacy", "Privacy & log", t.ink, None, t)
                    .keys()
                    .on_click(
                        cx.listener(|this, _, w, cx| this.visit(Section::Privacy, None, w, cx)),
                    )
                    .test_support(),
            )
    }

    fn preview_button(&self, t: &Theme, cx: &Context<Self>) -> Div {
        let label = if self.sample_report {
            "Close preview"
        } else {
            "Preview sample report"
        };
        div().mt(px(12.)).flex().child(
            small_button("sample-report", label, t.ink, None, t)
                .keys()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.sample_report = !this.sample_report;
                    cx.notify()
                }))
                .test_support(),
        )
    }

    fn sample(&self, hide: bool, t: &Theme, cx: &Context<Self>) -> impl IntoElement {
        let model = self.model.read(cx);
        let wait = model.setting("probe_wait_secs");
        let days = model.setting("log_days");
        let keep = if matches!(days, "never") {
            "current session only".to_owned()
        } else if matches!(days, "1") {
            "1 day".to_owned()
        } else {
            format!("{days} days")
        };
        let host = if hide { "[host]" } else { "git.acme.internal" };
        let text = format!(
            "Crake · Example report\nThis computer: 192.0.2.24\nRouter: 192.0.2.1\nACME: connected, address 198.51.100.7\nInternet: answered\nWait for a direct answer: {wait} s\nLog: {keep}\n13:21 · {host} through ACME · 38 ms"
        );
        super::reveal::Reveal {
            id: "report-example".into(),
            open: self.sample_report,
            body: div()
                .mt(px(12.))
                .child(examples::note(
                    "Sample data. Nothing is sent. You choose who gets the saved report.",
                    t.muted,
                ))
                .child(
                    div()
                        .mt(px(12.))
                        .p(px(16.))
                        .rounded(px(8.))
                        .bg(t.surface)
                        .font_family(fonts::MONO)
                        .text_size(px(13.))
                        .child(text),
                ),
        }
    }

    fn report_status(&self, t: &Theme) -> Option<impl IntoElement> {
        let (icon, said, more, path): (AnyElement, String, Option<String>, _) = match &self.report {
            Report::None => return None,
            Report::Saving(since) => (
                crate::head::under_way(t.ink, *since).into_any_element(),
                saving_said(since.elapsed()),
                Some("Crake is looking at this computer and trying the internet.".to_owned()),
                None,
            ),
            Report::Saved(path, hidden) => (
                icon("crake/file.svg", t.ink).into_any_element(),
                saved_said(path, *hidden),
                None,
                Some(path.clone()),
            ),
            Report::Failed(why) => (
                icon("crake/cross.svg", t.danger).into_any_element(),
                FAILED.to_owned(),
                Some(why.clone()),
                None,
            ),
        };
        let link = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .font_weight(FontWeight::SEMIBOLD)
                .underline()
                .cursor_pointer()
                .child(label)
        };
        Some(
            div()
                .id("report-status")
                .w_full()
                .mt(px(10.))
                .py(px(10.))
                .px(px(12.))
                .rounded(px(6.))
                .bg(t.surface)
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(10.))
                .gap_y(px(6.))
                .text_size(px(13.))
                .text_color(t.ink)
                .child(icon)
                .child(
                    div()
                        .id("report-said")
                        .flex_none()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(said)
                        .test_support(),
                )
                .when_some(more, |b, more| {
                    b.child(div().flex_1().min_w_0().text_color(t.muted).child(more))
                })
                .when_some(path, |b, path| {
                    let shown = path.clone();
                    b.child(
                        link("report-open", "Open")
                            .keys()
                            .on_click(move |_, _, cx| cx.open_with_system(&path))
                            .test_support(),
                    )
                    .child(
                        link("report-show", "Show in folder")
                            .keys()
                            .on_click(move |_, _, cx| cx.reveal_path(&shown))
                            .test_support(),
                    )
                })
                .test_support(),
        )
    }

    /// Save report…: where to, then craked asked (`report::gather`),
    /// then the file, saying how it went under the row.
    fn save_report(&mut self, cx: &mut Context<Self>) {
        if matches!(self.report, Report::Saving(_)) {
            return;
        }
        let now = jiff::ZonedDateTime::now();
        let chosen = cx.prompt_for_new_path(
            &crate::report::default_folder(),
            Some(&crate::report::file_name(&now)),
        );
        let hide = cx.global::<Prefs>().hide_hosts;
        let gatherer = cx.try_global::<crate::report::Gatherer>().cloned();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = chosen.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.report = Report::Saving(std::time::Instant::now());
                cx.notify();
            });
            let gathered = gatherer
                .map_or_else(crate::report::gather_apart, |g| (g.0)())
                .recv()
                .await;
            let saved = gathered
                .map_err(|_| "Crake couldn\u{2019}t ask its service.".to_owned())
                .and_then(|g| crate::report::save(&path, &crate::report::text(&g, hide, &now)));
            let done = match &saved {
                Ok(()) => Report::Saved(path.clone(), hide),
                Err(why) => Report::Failed(why.clone()),
            };
            let shown = this.update(cx, |this, cx| {
                this.report = done;
                cx.notify();
            });
            // Settings closed while it saved: nobody to say it under a row.
            // The Notifications setting as it is now, not as it was.
            let notify = cx.update(|cx| cx.global::<Prefs>().notify);
            if shown.is_err() && notify != crate::prefs::Notify::Nothing {
                match saved {
                    Ok(()) => crate::notify::said(&saved_said(&path, hide), ""),
                    Err(why) => crate::notify::said(FAILED, &why),
                }
            }
        })
        .detach();
    }
}

fn icon(path: &'static str, colour: gpui_kit::Rgba) -> impl IntoElement {
    svg()
        .path(path)
        .size(px(16.))
        .flex_none()
        .text_color(colour)
}

/// "Saving the report…", and after a moment how long it's been.
fn saving_said(for_: std::time::Duration) -> String {
    if for_ < SAY_SECONDS_AFTER {
        "Saving the report\u{2026}".into()
    } else {
        format!(
            "Saving the report\u{2026} {} s",
            crate::head::second_counted(for_)
        )
    }
}
