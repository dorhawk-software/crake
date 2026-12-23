//! A sixteen-pixel target follows each line, including where two meet.
use super::*;
use gpui_kit::{MouseButton, Pixels, Point};
use std::{cell::Cell, rc::Rc};

const REACH: f32 = 8.;

#[derive(Default)]
pub(super) struct Wires {
    pub origin: Rc<Cell<Point<Pixels>>>,
    branches: Vec<Branch>,
    hovered_index: Option<usize>,
}

struct Branch {
    tunnel_name: Option<String>,
    curve: graph::Curve,
}

impl Wires {
    pub fn update(
        &mut self,
        ways: &[graph::Way],
        painted: &mut [graph::Painted],
        filter: Option<&Option<String>>,
    ) {
        self.branches.clear();
        let routes = ways
            .iter()
            .flat_map(|way| std::iter::repeat_n(&way.tunnel, way.hosts.len() + 1));
        for (i, (line, route)) in painted.iter_mut().zip(routes).enumerate() {
            line.highlighted = Some(route) == filter || self.hovered_index == Some(i);
            self.branches.push(Branch {
                tunnel_name: route.clone(),
                curve: line.path.curve,
            });
        }
    }

    fn hit(&self, p: Point<Pixels>) -> Option<usize> {
        let local = p - self.origin.get();
        self.branches
            .iter()
            .enumerate()
            .map(|(i, b)| (i, b.curve.distance(local)))
            .filter(|(_, d)| *d <= REACH)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    pub fn area(&self, cx: &mut Context<Traffic>) -> Stateful<Div> {
        div()
            .id("graph")
            .when(self.hovered_index.is_some(), |d| d.cursor_pointer())
            .on_mouse_move(cx.listener(|this, e: &gpui_kit::MouseMoveEvent, _, cx| {
                let hit = this.wires.hit(e.position);
                if hit != this.wires.hovered_index {
                    this.wires.hovered_index = hit;
                    cx.notify();
                }
            }))
            .on_hover(cx.listener(|this, over: &bool, _, cx| {
                if !over {
                    this.wires.hovered_index = None;
                    cx.notify();
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &gpui_kit::MouseDownEvent, _, cx| {
                    if let Some(i) = this.wires.hit(e.position) {
                        this.filter(this.wires.branches[i].tunnel_name.clone(), cx);
                    }
                }),
            )
    }
}
