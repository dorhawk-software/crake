//! Keep the control's hit area and focus binding while its colours ease.
use super::*;
use gpui_kit::{AnyElement, Element, Interactivity, Stateful, StyleRefinement, TestSupportExt};

type Button = Stateful<Div>;

#[derive(IntoElement)]
pub struct Hover<E: Element + Styled + StatefulInteractiveElement + ParentElement = Button> {
    control: E,
    fill: Option<Inks>,
    edge: Option<Inks>,
    ink: Option<Inks>,
}

pub trait HoverExt {
    fn feedback(self) -> Hover;
}

impl HoverExt for Button {
    fn feedback(self) -> Hover {
        Hover {
            control: self,
            fill: None,
            edge: None,
            ink: None,
        }
    }
}

impl Hover {
    pub fn fill(mut self, off: Rgba, on: Rgba) -> Self {
        self.fill = Some(Inks { off, on });
        self
    }

    pub fn edge(mut self, off: Rgba, on: Rgba) -> Self {
        self.edge = Some(Inks { off, on });
        self
    }

    pub fn ink(mut self, off: Rgba, on: Rgba) -> Self {
        self.ink = Some(Inks { off, on });
        self
    }

    pub fn test_support(self) -> impl IntoElement {
        Hover {
            control: self.control.test_support(),
            fill: self.fill,
            edge: self.edge,
            ink: self.ink,
        }
    }
}

impl Styled for Hover {
    fn style(&mut self) -> &mut StyleRefinement {
        self.control.style()
    }
}
impl InteractiveElement for Hover {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.control.interactivity()
    }
}
impl StatefulInteractiveElement for Hover {}
impl ParentElement for Hover {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.control.extend(children);
    }
}

impl<E: Element + Styled + StatefulInteractiveElement + ParentElement> RenderOnce for Hover<E> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = Element::id(&self.control).expect("a stateful control has an id");
        let over = window.use_keyed_state(id.clone(), cx, |_, _| false);
        let target = *over.read(cx);
        self.control
            .on_hover(move |inside, _, cx| {
                over.update(cx, |value, cx| {
                    *value = *inside;
                    cx.notify();
                });
            })
            .with_spring(id, toward(target), move |control, phase| {
                let tone = |inks: Inks| phase.interpolate(inks.off, inks.on);
                control
                    .when_some(self.fill, |c, pair| c.bg(tone(pair)))
                    .when_some(self.edge, |c, pair| c.border_color(tone(pair)))
                    .when_some(self.ink, |c, pair| c.text_color(tone(pair)))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{Context, TestAppContext, px, rgb};
    use std::{cell::Cell, rc::Rc};

    #[derive(IntoElement)]
    struct Sample(Rc<Cell<f32>>);

    impl RenderOnce for Sample {
        fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
            self.0.set(Rgba::from(window.text_style().color).r);
            div()
        }
    }

    struct Buttons(Rc<Cell<f32>>);

    impl Render for Buttons {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .child(
                    div()
                        .id("one")
                        .size(px(32.))
                        .feedback()
                        .ink(rgb(0), rgb(0xffffff))
                        .child(Sample(self.0.clone()))
                        .test_support(),
                )
                .child(div().id("two").size(px(32.)).test_support())
        }
    }

    #[gpui_kit::test]
    fn ink_follows_the_pointer_and_reverses_without_a_jump(cx: &mut TestAppContext) {
        let red = Rc::<Cell<f32>>::default();
        let window = cx.add_window(|_, _| Buttons(red.clone()));
        let point = |id: ElementId, cx: &mut TestAppContext| {
            cx.update_window(window.into(), |_, w, cx| {
                w.render_frame(cx);
                w.hover(id, cx);
            })
            .unwrap();
            cx.run_until_parked();
        };
        let frame = |millis, cx: &mut TestAppContext| {
            cx.executor().advance_clock(Duration::from_millis(millis));
            cx.update_window(window.into(), |_, w, cx| w.render_frame(cx))
                .unwrap();
            red.get()
        };
        point("two".into(), cx);
        frame(500, cx);
        point("one".into(), cx);
        frame(0, cx);
        let mid = frame(40, cx);
        assert!(
            mid > 0. && mid < 1.,
            "expected an intermediate ink, got {mid}"
        );
        point("two".into(), cx);
        assert_eq!(frame(0, cx), mid);
        assert_eq!(frame(500, cx), 0.);
        cx.update(|cx| cx.set_reduce_motion(true));
        point("one".into(), cx);
        assert_eq!(frame(0, cx), 1.);
    }
}
