//! Crake's own icons, bundled into the binary; everything else from gpui-kit.

/// Crake's own icons (bundled); everything else from gpui-kit.
pub(crate) struct Assets;

impl gpui_kit::AssetSource for Assets {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        macro_rules! icons {
            ($($name:literal),* $(,)?) => {
                match path {
                    $(concat!("crake/", $name) => {
                        return Ok(Some(std::borrow::Cow::Borrowed(include_bytes!(concat!("../../../assets/icons/", $name)))));
                    })*
                    _ => {}
                }
            };
        }
        icons!(
            "bird.svg",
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
            "mark-routed.svg",
            "mark-left-alone.svg",
            "mark-undone.svg",
            "mark-pinned.svg",
            "line-routed.svg",
            "line-left-alone.svg",
            "line-undone.svg",
            "line-dot.svg",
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
        );
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> gpui_kit::Result<Vec<gpui_kit::SharedString>> {
        gpui_kit::assets::AllAssets.list(path)
    }
}
