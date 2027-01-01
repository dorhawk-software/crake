//! Diagnostics: the sample report and where it stands.

use super::*;

#[gpui_kit::test]
fn preview_does_not_save_or_send(cx: &mut TestAppContext) {
    let w = open(cx, Section::Diagnostics);
    w.click("sample-report", cx);
    assert!(w.view.read_with(cx, |s, _| s.sample_report));
    w.click("report-privacy", cx);
    assert!(w.shown("sharing-example", cx));
    w.quiet();
}

/// The sample stood under "Names and addresses", as if it were one of
/// those (issue 40).
#[gpui_kit::test]
fn the_sample_report_stands_with_the_report(cx: &mut TestAppContext) {
    let w = open(cx, Section::Diagnostics);
    let [report, sample, names] = cx
        .update_window(w.window, |_, window, cx| {
            window.render_frame(cx);
            ["report", "sample-report", "report-privacy"]
                .map(|id| f32::from(window.find(id).bounds().top()))
        })
        .unwrap();
    assert!(
        report < sample && sample < names,
        "Save report at {report}, the sample at {sample}, names and addresses at {names}"
    );
}
