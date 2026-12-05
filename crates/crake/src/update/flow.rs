//! What happens after "Download and install" (C, G): the download in the
//! panel's notice, its check, the installer waiting for Install now.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gpui_kit::{App, AsyncApp, Global};

use super::download;
use super::step::{Bytes, Got, Step};
use super::{Version, waits};
use crate::Shell;

/// How often a download's progress is looked at.
const TICK: Duration = Duration::from_millis(250);

/// Where the new version is, the switch that stops its download, and
/// when it began (the bird's dashes go round from then).
pub struct Now {
    pub step: Option<Step>,
    stop: Arc<AtomicBool>,
    pub since: std::time::Instant,
}

impl Default for Now {
    fn default() -> Self {
        Self {
            step: None,
            stop: Arc::default(),
            since: std::time::Instant::now(),
        }
    }
}

impl Global for Now {}

/// What the person pressed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// "Download and install", or Try again; from a notification it opens
    /// the panel at the notice (C).
    Download(Version),
    StopDownloading,
    InstallNow,
    /// Not now: nothing more of this version, what came deleted.
    NotNow(Version),
}

pub fn act(act: Act, cx: &mut App) {
    match act {
        Act::Download(v) => download(v, cx),
        Act::StopDownloading => {
            cx.default_global::<Now>()
                .stop
                .store(true, Ordering::SeqCst);
        }
        Act::InstallNow => install(cx),
        Act::NotNow(v) => not_now(&v, cx),
    }
}

impl Now {
    /// The step now, if any.
    pub const fn step(&self) -> Option<&Step> {
        self.step.as_ref()
    }
}

fn set(step: Option<Step>, cx: &mut App) {
    cx.default_global::<Now>().step = step;
    let model = cx.global::<Shell>().model.clone();
    model.update(cx, |_, cx| cx.notify());
}

fn download(v: Version, cx: &mut App) {
    if cx.global::<Shell>().panel.is_none() {
        crate::windows::toggle_panel(None, cx);
    }
    if matches!(
        cx.try_global::<Now>().and_then(Now::step),
        Some(Step::Downloading(..))
    ) {
        return;
    }
    let (Some(name), Some(dir)) = (crate::versions::installer(&v.0), download::dir()) else {
        return;
    };
    let stop = Arc::new(AtomicBool::new(false));
    let now = cx.default_global::<Now>();
    now.stop = stop.clone();
    now.since = std::time::Instant::now();
    let none = Got {
        came: Bytes(0),
        of: None,
    };
    set(Some(Step::Downloading(v.clone(), none)), cx);
    let one = One {
        v,
        file: dir.join(&name),
        dir,
        name,
        stop,
        of: None,
    };
    cx.spawn(async move |cx| one.fetch(cx).await).detach();
}

/// One download: the version, where it goes, its stop, its size.
struct One {
    v: Version,
    dir: PathBuf,
    /// The installer's name in the release (`versions::installer`).
    name: String,
    file: PathBuf,
    stop: Arc<AtomicBool>,
    of: Option<Bytes>,
}

impl One {
    fn got(&self) -> Got {
        let came = std::fs::metadata(&self.file).map_or(0, |m| m.len());
        Got {
            came: Bytes(came),
            of: self.of,
        }
    }

    /// Fetches, then checks: Ready, or what went wrong.
    async fn fetch(mut self, cx: &mut AsyncApp) {
        let url = crate::versions::download(&self.v.0);
        let background = cx.background_executor().clone();
        download::clear();
        let asked = url.clone();
        self.of = background
            .spawn(async move { download::size_of(&asked) })
            .await;
        let ok = match download::start(&url, &self.dir, &self.name) {
            Ok(child) => {
                let Some(ok) = self.follow(child, cx).await else {
                    return;
                };
                ok
            }
            Err(_) => false,
        };
        let got = self.got();
        let (checked, version, name) = (self.file.clone(), self.v.clone(), self.name.clone());
        let whole = match ok {
            true => {
                background
                    .spawn(async move { whole(&version, &name, &checked) })
                    .await
            }
            false => None,
        };
        let v = self.v;
        let step = match whole {
            Some(true) => Step::Ready(v.clone(), self.file),
            Some(false) => Step::NotWhole(v.clone()),
            None => Step::DidntDownload(v.clone(), got),
        };
        settled(step, &v, cx);
    }

    /// The download's progress in the notice until curl ends: whether it
    /// fetched the whole file; None when Stop downloading stopped it.
    async fn follow(&self, mut child: std::process::Child, cx: &mut AsyncApp) -> Option<bool> {
        loop {
            cx.background_executor().timer(TICK).await;
            if self.stop.load(Ordering::SeqCst) {
                let _ = child.kill();
                let _ = child.wait();
                download::clear();
                cx.update(|cx| set(None, cx));
                return None;
            }
            let got = self.got();
            match child.try_wait() {
                Ok(None) => cx.update(|cx| set(Some(Step::Downloading(self.v.clone(), got)), cx)),
                Ok(Some(status)) => return Some(status.success()),
                Err(_) => return Some(false),
            }
        }
    }
}

/// The download's outcome shown; ready, it's said by a notification too.
fn settled(step: Step, v: &Version, cx: &mut AsyncApp) {
    let ready = matches!(step, Step::Ready(..));
    if !ready {
        download::clear();
    }
    cx.update(|cx| {
        set(Some(step), cx);
        if ready {
            tell_ready(v, cx);
        }
    });
}

/// Whether the file is the one SHA256SUMS lists; None when the list
/// didn't come.
fn whole(v: &Version, name: &str, file: &std::path::Path) -> Option<bool> {
    let list = download::list(&crate::versions::sums(&v.0))?;
    Some(download::matches(&list, name, file))
}

/// G's notification, under the same switch as the others (E), and not
/// while a tunnel connects or signs in: the panel's notice says it then.
fn tell_ready(v: &Version, cx: &mut App) {
    let model = cx.global::<Shell>().model.clone();
    if !cx.global::<crate::prefs::Prefs>().check_versions || waits(model.read(cx)).is_some() {
        return;
    }
    let requests = cx.global::<Shell>().requests.clone();
    crate::notify::ready_to_install(v, requests);
}

/// Install now: the installer opens; closed without installing, the
/// notice says "ready to install" again. Never while a tunnel connects or
/// signs in (the button isn't there then).
fn install(cx: &mut App) {
    let Some(Step::Ready(v, file)) = cx.try_global::<Now>().and_then(Now::step).cloned() else {
        return;
    };
    let model = cx.global::<Shell>().model.clone();
    if waits(model.read(cx)).is_some() {
        return;
    }
    set(Some(Step::Open(v.clone(), file.clone())), cx);
    cx.spawn(async move |cx| {
        let opened = file.clone();
        let background = cx.background_executor().clone();
        let _ = background
            .spawn(async move { super::install::open(&opened) })
            .await;
        cx.update(|cx| {
            if matches!(
                cx.try_global::<Now>().and_then(Now::step),
                Some(Step::Open(..))
            ) {
                set(Some(Step::Ready(v, file)), cx);
            }
        });
    })
    .detach();
}

fn not_now(v: &Version, cx: &mut App) {
    cx.default_global::<Now>()
        .stop
        .store(true, Ordering::SeqCst);
    download::clear();
    let prefs = cx.global_mut::<crate::prefs::Prefs>();
    prefs.dismissed.insert(crate::versions::dismiss_key(&v.0));
    prefs.save();
    set(None, cx);
}
