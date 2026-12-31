//! New tunnel, step 3, "Only what I list": what goes through the tunnel,
//! and what of that never does (design/proposals/what-may-go-through.html,
//! 2, B; issue #36).

use super::*;
use crate::focus::Keys as _;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum List {
    Through,
    /// "Never send through Nordbank".
    Never,
}

/// What a list says of itself.
struct Said {
    title: String,
    help_text: String,
}

impl List {
    /// For the tunnel called `name`.
    fn said(self, name: impl std::fmt::Display) -> Said {
        match self {
            Self::Through => Said {
                title: "Send these through".into(),
                help_text: format!(
                    "Names (**.example.internal) and networks (10.40.0.0/16). You can also add single hosts in {name}\u{2019}s window."
                ),
            },
            Self::Never => Said {
                title: format!("Never send through {name}"),
                help_text: "These go direct, unless another tunnel takes them.".into(),
            },
        }
    }
}

/// Names and networks as they were typed; craked reads them.
#[derive(Default)]
pub(super) struct Lists {
    // practices-allow types: craked reads and checks what was typed
    pub(super) through: Vec<String>,
    // practices-allow types: craked reads and checks what was typed
    pub(super) never: Vec<String>,
    /// The one with the field open.
    adding: Option<List>,
}

impl Lists {
    // practices-allow types: the lists' text as craked's API carries it
    pub(super) fn of(through: &str, never: &str) -> Self {
        let entries = |text: &str| text.lines().map(str::to_owned).collect();
        Self {
            through: entries(through),
            never: entries(never),
            adding: None,
        }
    }

    // practices-allow types: the tunnel's fields as craked's API carries them
    pub(super) fn fields(&self, fields: &mut HashMap<String, String>) {
        fields.insert("list".into(), self.through.join("\n"));
        fields.insert("except".into(), self.never.join("\n"));
    }

    // practices-allow types: craked reads and checks what was typed
    fn entries(&mut self, list: List) -> &mut Vec<String> {
        match list {
            List::Through => &mut self.through,
            List::Never => &mut self.never,
        }
    }

    /// What was typed joins the list whose field is open. `!name` among
    /// what goes through is one that never does.
    // practices-allow types: craked reads and checks what was typed
    fn add(&mut self, wording: &str) {
        let Some(list) = self.adding.take() else {
            return;
        };
        let (list, entry) = match wording.trim().strip_prefix('!') {
            Some(left_out) => (List::Never, left_out.trim_start()),
            None => (list, wording.trim()),
        };
        let entries = self.entries(list);
        if !entry.is_empty() && !entries.iter().any(|e| e == entry) {
            entries.push(entry.to_owned());
        }
    }
}

impl NewTunnel {
    /// Enter in the open list's field.
    pub(super) fn list_entered(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let InputEvent::PressEnter { .. } = event else {
            return;
        };
        self.lists.add(&input.read(cx).value());
        input.update(cx, |f, cx| f.set_value("", window, cx));
        cx.notify();
    }

    pub(super) fn what_i_list(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        div()
            .child(self.listed(List::Through, t, cx))
            .child(self.listed(List::Never, t, cx))
    }

    /// One list: its title, its entries with "Add", and what it means.
    fn listed(&self, list: List, t: &Theme, cx: &mut Context<Self>) -> Div {
        let Said { title, help_text } = list.said(self.display_name(cx));
        let entries = match list {
            List::Through => &self.lists.through,
            List::Never => &self.lists.never,
        };
        let chips = entries
            .iter()
            .enumerate()
            .map(|(i, entry)| chip(entry, t.surface).child(take_out(list, i, t.muted, cx)))
            .collect::<Vec<_>>();
        let field = self.lists.adding == Some(list);
        let last = if field {
            self.list_field(t).into_any_element()
        } else {
            add(list, t, cx).into_any_element()
        };
        let row = div().flex().flex_wrap().gap(px(8.));
        div()
            .mt(px(16.))
            .child(label(title))
            .child(row.children(chips).child(last))
            .child(
                div()
                    .mt(px(6.))
                    .text_size(px(13.))
                    .line_height(px(19.))
                    .text_color(t.muted)
                    .child(help_text),
            )
    }

    fn list_field(&self, t: &Theme) -> Div {
        div()
            .w(px(260.))
            .h(px(30.))
            .px(px(8.))
            .flex()
            .items_center()
            .border_1()
            .border_color(t.accent)
            .rounded(px(6.))
            .bg(t.panel)
            .font_family(fonts::MONO)
            .text_size(px(13.))
            .child(Input::new(&self.list_input).appearance(false))
    }
}

/// The entry's "×".
fn take_out(
    list: List,
    index: usize,
    ink: gpui_kit::Rgba,
    cx: &mut Context<NewTunnel>,
) -> impl IntoElement {
    let id = match list {
        List::Through => "unlist",
        List::Never => "unlist-never",
    };
    div()
        .id((id, index))
        .size(px(20.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(svg().path("crake/close.svg").size(px(16.)).text_color(ink))
        .keys()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.lists.entries(list).remove(index);
            cx.notify();
        }))
        .test_support()
}

/// "Add": the list's field takes its place.
fn add(list: List, t: &Theme, cx: &mut Context<NewTunnel>) -> impl IntoElement {
    let id = match list {
        List::Through => "add-listed",
        List::Never => "add-never",
    };
    quiet(id, "Add", px(30.), t)
        .on_click(cx.listener(move |this, _, window, cx| {
            this.lists.adding = Some(list);
            this.list_input.update(cx, |f, cx| f.focus(window, cx));
            cx.notify();
        }))
        .test_support()
}

/// An entry, with room for its button.
// practices-allow types: an entry as it was typed, shown
fn chip(entry: &str, surface: gpui_kit::Rgba) -> Div {
    div()
        .h(px(30.))
        .pl(px(10.))
        .pr(px(6.))
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(6.))
        .bg(surface)
        .font_family(fonts::MONO)
        .text_size(px(13.))
        .child(entry.to_owned())
}
