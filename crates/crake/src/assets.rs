//! Crake's own icons, bundled into the binary; everything else from gpui-kit.

/// Crake's own icons (bundled); everything else from gpui-kit.
pub(crate) struct Assets;

/// The bytes of the one of these that `path` names.
macro_rules! icons {
    ($path:expr; $($name:literal),* $(,)?) => {
        match $path {
            $(concat!("crake/", $name) => {
                Some(include_bytes!(concat!("../../../assets/icons/", $name)).as_slice())
            })*
            _ => None,
        }
    };
}

fn sign_in(path: &str) -> Option<&'static [u8]> {
    icons!(path;
        "signin-break-danger.svg",
        "signin-break-path.svg",
        "signin-browser-outline.svg",
        "signin-browser-paper.svg",
        "signin-browser-teal.svg",
        "signin-browser-tint.svg",
        "signin-certificate-outline.svg",
        "signin-certificate-paper.svg",
        "signin-seal-paper.svg",
        "signin-seal-outline.svg",
        "signin-check.svg",
        "signin-tick.svg",
        "log-cross.svg",
        "log-event.svg",
        "log-left.svg",
        "log-undo.svg",
        "log-sent.svg",
        "log-branch.svg",
        "log-ends.svg",
        "log-ground.svg",
        "log-route.svg",
        "log-wire.svg",
        "log-race.svg",
        "log-miss.svg",
        "log-break.svg",
        "log-dns.svg",
        "log-lookup.svg",
        "log-arrow.svg",
        "log-direct.svg",
        "log-tick.svg",
        "retry-loop.svg",
        "signin-code-outline.svg",
        "signin-code-paper.svg",
        "signin-code-teal.svg",
        "signin-code-tint.svg",
        "signin-cross.svg",
        "signin-done-teal.svg",
        "signin-eight-teal.svg",
        "signin-gate-outline.svg",
        "signin-gate-tint.svg",
        "signin-land-fine.svg",
        "signin-land-outline.svg",
        "signin-land-teal.svg",
        "signin-line-path.svg",
        "signin-lock-paper.svg",
        "signin-lock-teal.svg",
        "signin-password-outline.svg",
        "signin-password-paper.svg",
        "signin-password-teal.svg",
        "signin-retry-outline.svg",
        "signin-retry-paper.svg",
        "signin-retry-tint.svg",
        "signin-unknown-outline.svg",
    )
}

fn setup(path: &str) -> Option<&'static [u8]> {
    icons!(path;
        "setup-ends.svg",
        "detail-computer.svg",
        "detail-shield.svg",
        "detail-pulse.svg",
        "detail-gateway.svg",
        "detail-lock.svg",
        "detail-paper.svg",
        "detail-office.svg",
        "detail-trees.svg",
        "setup-screen.svg",
        "setup-ground.svg",
        "setup-path.svg",
        "setup-gateway.svg",
        "setup-profile.svg",
        "setup-profile-paper.svg",
        "setup-machine.svg",
        "setup-machine-paper.svg",
        "setup-proof.svg",
        "setup-proof-paper.svg",
    )
}

fn icon(path: &str) -> Option<&'static [u8]> {
    icons!(path;
        "bird.svg",
        "tray-lock.svg",
        "tray-shield.svg",
        "tray-person.svg",
        "tray-chevron.svg",
        "tray-settings.svg",
        "tray-routed.svg",
        "tray-left.svg",
        "tray-undone.svg",
        "bird-grass.svg",
        "bird-alone.svg",
        "call.svg",
        "head-warning.svg",
        "warning-triangle.svg",
        "warning-mark.svg",
        "bird-badge-warning.svg",
        "bird-badge-trouble.svg",
        "bird-badge-mark.svg",
        "bird-badge-warning-mark.svg",
        "notice-ring.svg",
        "notice-trouble.svg",
        "notice-mark.svg",
        "mark-routed.svg",
        "mark-left-alone.svg",
        "mark-undone.svg",
        "mark-pinned.svg",
        "person.svg",
        "shield.svg",
        "shield-small.svg",
        "block.svg",
        "lock.svg",
        "dots.svg",
        "check.svg",
        "cross.svg",
        "search.svg",
        "close.svg",
        "chevron-down.svg",
        "chevron-up.svg",
        "chevron-left.svg",
        "chevron-right.svg",
        "mark-gateway.svg",
        "grip.svg",
        "section-general.svg",
        "section-learning.svg",
        "section-names.svg",
        "section-privacy.svg",
        "section-managed.svg",
        "help.svg",
        "section-tunnels.svg",
        "section-diagnostics.svg",
        "file.svg",
    )
}

/// What's drawn on the line of "What Crake did" and the log, and the race.
fn on_the_line(path: &str) -> Option<&'static [u8]> {
    icons!(path;
        "line-routed.svg",
        "line-left-alone.svg",
        "line-undone.svg",
        "line-dot.svg",
        "lane-waiting.svg",
        "lane-refused.svg",
        "lane-answered.svg",
    )
}

impl gpui_kit::AssetSource for Assets {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        if let Some(bytes) = icon(path)
            .or_else(|| setup(path))
            .or_else(|| sign_in(path))
            .or_else(|| on_the_line(path))
        {
            return Ok(Some(std::borrow::Cow::Borrowed(bytes)));
        }
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> gpui_kit::Result<Vec<gpui_kit::SharedString>> {
        gpui_kit::assets::AllAssets.list(path)
    }
}
