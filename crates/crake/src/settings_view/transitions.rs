//! Animate fresh content only. Model updates unrelated to the illustrated
//! decision keep the same clock, including while a fold is reversing.
use super::{
    preview::{Preview, Site},
    *,
};
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

const FADE: Duration = Duration::from_millis(200);
const MIN_INK: f32 = 0.4;
const TRAVEL: Duration = Duration::from_millis(270);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scene {
    Wait(Site, bool, Duration),
    Comparison(Preview),
    Private(bool, bool),
    Lookup(Site, bool),
    Sharing(bool),
    Forget(Option<u16>),
    Explanation,
}

#[derive(Clone, Copy)]
struct Page {
    section: Section,
    since: Instant,
}

#[derive(Default)]
pub(super) struct Transitions {
    page: Option<Page>,
    examples: HashMap<Titled, (Scene, Instant)>,
    now: Option<Instant>,
}

fn progress(elapsed: Duration, duration: Duration) -> f32 {
    if elapsed >= duration {
        return 1.;
    }
    crate::log_view::curve(elapsed.as_secs_f32() / duration.as_secs_f32())
}
fn opacity(elapsed: Duration) -> f32 {
    MIN_INK + (1. - MIN_INK) * progress(elapsed, FADE)
}

impl Transitions {
    fn elapsed(&self, start: Instant) -> Duration {
        self.now.map_or(TRAVEL, |now| now.duration_since(start))
    }
    pub fn page_opacity(&self) -> f32 {
        self.page
            .map_or(1., |page| opacity(self.elapsed(page.since)))
    }
    pub fn fade(&self, key: Titled) -> f32 {
        self.examples.get(&key).map_or(1., |(_, at)| {
            if self.page.is_some_and(|page| page.since == *at) {
                1.
            } else {
                opacity(self.elapsed(*at))
            }
        })
    }
    pub fn dot(&self, key: Titled) -> Pixels {
        let p = self
            .examples
            .get(&key)
            .map_or(1., |(_, at)| progress(self.elapsed(*at), TRAVEL));
        px(216.25) - px(100.) * (1. - p)
    }
    pub fn replay(&mut self, key: Titled) {
        self.examples.remove(&key);
    }
    fn observe(&mut self, key: Titled, scene: Scene, now: Instant) {
        let current = self.examples.entry(key).or_insert((scene, now));
        if current.0 != scene {
            *current = (scene, now);
        }
    }
}

impl Settings {
    fn scene(&self, key: Titled, cx: &Context<Self>) -> Scene {
        let shown = self.seen_with(cx);
        let preview = Preview::new(self.model.read(cx), shown.both);
        match key {
            Titled::DirectWait => Scene::Wait(preview.first, self.internal, shown.wait),
            Titled::TwoAnswer => Scene::Comparison(preview),
            Titled::KeepPrivate => Scene::Private(self.online, shown.private),
            Titled::FindUnknown => Scene::Lookup(preview.first, shown.unknown),
            Titled::HideNames => Scene::Sharing(shown.hide),
            Titled::ForgetUnused => {
                let days = self.model.read(cx).setting("forget_after_days");
                Scene::Forget(days.parse().ok())
            }
            _ => Scene::Explanation,
        }
    }
    pub(super) fn update_transitions(&mut self, window: &mut Window, cx: &Context<Self>) {
        let now = Instant::now();
        if self
            .transitions
            .page
            .is_none_or(|page| page.section != self.section)
        {
            self.transitions.page = Some(Page {
                section: self.section,
                since: now,
            });
            self.transitions.examples.clear();
        }
        let mut keys = self.hints.clone();
        if self.section == Section::Tunnels {
            keys.insert(Titled::TwoAnswer);
        }
        self.transitions
            .examples
            .retain(|key, _| keys.contains(key));
        for key in keys {
            let scene = self.scene(key, cx);
            self.transitions.observe(key, scene, now);
        }
        self.transitions.now = crate::motion::enabled(cx).then_some(now);
        if self.transitions.page_opacity() < 1.
            || self
                .transitions
                .examples
                .values()
                .any(|(_, at)| self.transitions.elapsed(*at) < TRAVEL)
        {
            window.request_animation_frame();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_lane_replays_on_change_and_ignores_unrelated_frames() {
        let mut motion = Transitions::default();
        let start = Instant::now();
        let key = Titled::DirectWait;
        motion.observe(
            key,
            Scene::Wait(Site::Acme, false, Duration::from_secs(3)),
            start,
        );
        let midway = start + FADE / 2;
        motion.now = Some(midway);
        motion.observe(
            key,
            Scene::Wait(Site::Acme, false, Duration::from_secs(3)),
            midway,
        );
        assert!(motion.dot(key) > px(116.25) && motion.dot(key) < px(216.25));
        assert!(motion.fade(key) > MIN_INK && motion.fade(key) < 1.);
        motion.observe(
            key,
            Scene::Wait(Site::Acme, false, Duration::from_secs(5)),
            midway,
        );
        assert!((motion.dot(key) - px(116.25)).abs() < px(0.01));
        motion.now = None;
        assert_eq!(motion.dot(key), px(216.25));
        assert_eq!(motion.fade(key), 1.);
    }
}
