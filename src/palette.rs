use crate::{overlay::*, *};
use gpui::{
    Anchor, App, ElementId, FontWeight, Role, SharedString, Window, anchored, div, prelude::*, px,
};
use std::rc::Rc;

/// Something the palette can run.
#[derive(Clone, Default)]
pub struct Command {
    label: SharedString,
    group: SharedString,
    keywords: SharedString,
    icon: Option<IconName>,
    key: Option<SharedString>,
}
impl Command {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            ..Default::default()
        }
    }
    /// Commands of one group stand together under its name.
    pub fn group(mut self, name: impl Into<SharedString>) -> Self {
        self.group = name.into();
        self
    }
    /// More words that find it, e.g. the name in another language.
    pub fn keywords(mut self, words: impl Into<SharedString>) -> Self {
        self.keywords = words.into();
        self
    }
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    /// The combination that runs it directly, e.g. `ctrl-n`.
    pub fn shortcut(mut self, combination: impl Into<SharedString>) -> Self {
        self.key = Some(combination.into());
        self
    }
}
/// Lower is better: the start of the name, the start of a word, anywhere, then
/// the other words.
fn rank(command: &Command, query: &str) -> Option<usize> {
    let label = command.label.to_lowercase();
    if label.starts_with(query) {
        Some(0)
    } else if label.split_whitespace().any(|w| w.starts_with(query)) {
        Some(1)
    } else if label.contains(query) {
        Some(2)
    } else if command.keywords.to_lowercase().contains(query) {
        Some(3)
    } else {
        None
    }
}
/// The matches in the order to show them. Without a query, the host's order.
fn find(commands: &[Command], query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let mut found: Vec<_> = commands
        .iter()
        .enumerate()
        .filter_map(|(i, c)| rank(c, &query).map(|r| (r, i)))
        .collect();
    if !query.is_empty() {
        found.sort();
    }
    found.into_iter().map(|(_, i)| i).collect()
}

struct Search {
    text: SharedString,
    cursor: usize,
    scroll: gpui::ScrollHandle,
}
/// Every command of the application behind one text field.
#[derive(IntoElement)]
pub struct CommandPalette {
    id: ElementId,
    label: SharedString,
    commands: Vec<Command>,
    placeholder: SharedString,
    empty: SharedString,
    close: Close,
    run: Option<choice::Change<usize>>,
}
impl CommandPalette {
    /// `empty` stands in when nothing matches. `close` is called first, then
    /// the command.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        commands: impl IntoIterator<Item = Command>,
        empty: impl Into<SharedString>,
        close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            commands: commands.into_iter().collect(),
            placeholder: "".into(),
            empty: empty.into(),
            close: Rc::new(close),
            run: None,
        }
    }
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }
    /// Called with the position of the command that was chosen.
    pub fn on_run(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.run = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for CommandPalette {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let (focus, previous) = overlay_scope(self.id.clone(), w, cx);
        let state = w.use_keyed_state((self.id.clone(), "search"), cx, |_, _| Search {
            text: "".into(),
            cursor: 0,
            scroll: gpui::ScrollHandle::new(),
        });
        let (text, cursor, scroll) = {
            let s = state.read(cx);
            (s.text.clone(), s.cursor, s.scroll.clone())
        };
        let found = Rc::new(find(&self.commands, &text));
        let cursor = cursor.min(found.len().saturating_sub(1));
        let close = {
            let close = self.close;
            Rc::new(move |w: &mut Window, cx: &mut App| {
                return_to(previous.clone(), w, cx);
                close(w, cx)
            })
        };
        let run = {
            let (close, run, found) = (close.clone(), self.run, found.clone());
            Rc::new(move |at: usize, w: &mut Window, cx: &mut App| {
                let Some(&i) = found.get(at) else { return };
                close(w, cx);
                if let Some(f) = &run {
                    f(&i, w, cx)
                }
            })
        };
        let grouped = text.trim().is_empty();
        let mut rows = div()
            .id("commands")
            .role(Role::ListBox)
            .aria_label(self.label.clone())
            .track_scroll(&scroll)
            .max_h(px(328.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(1.))
            .p(px(6.));
        let mut group = None;
        for (at, &i) in found.iter().enumerate() {
            let command = &self.commands[i];
            let (fire, aim) = (run.clone(), state.clone());
            let row = div()
                .id(i)
                .role(Role::ListBoxOption)
                .aria_label(command.label.clone())
                .aria_selected(at == cursor)
                .debug_selector(|| command.label.to_string())
                .flex_none()
                .h(px(34.))
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(10.))
                .rounded(px(10.))
                .cursor_pointer()
                .when(at == cursor, |v| {
                    v.bg(t.fill_hover).aria_active_descendant()
                })
                .on_mouse_move(move |_, _, cx| {
                    aim.update(cx, |s, cx| {
                        if s.cursor != at {
                            s.cursor = at;
                            cx.notify()
                        }
                    })
                })
                .on_click(move |_, w, cx| fire(at, w, cx))
                .child(
                    Icon::new(command.icon.unwrap_or(IconName::Command)).ink(if at == cursor {
                        t.focus
                    } else {
                        t.secondary
                    }),
                )
                .child(div().flex_1().truncate().child(command.label.clone()))
                .when(!grouped && !command.group.is_empty(), |v| {
                    v.child(
                        div()
                            .text_size(CAPTION)
                            .text_color(t.secondary)
                            .child(command.group.clone()),
                    )
                })
                .when_some(command.key.clone(), |v, key| v.child(Shortcut::new(key)));
            // The heading shares a slot with its first row, so slots and
            // cursor positions stay the same for scrolling.
            let heads = grouped && !command.group.is_empty() && group != Some(&command.group);
            group = Some(&command.group);
            rows = rows.child(if heads {
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .child(
                        div()
                            .px(px(10.))
                            .pt(px(if at == 0 { 4. } else { 10. }))
                            .pb(px(4.))
                            .child(SectionLabel::new(command.group.clone())),
                    )
                    .child(row)
                    .into_any_element()
            } else {
                row.into_any_element()
            });
        }
        let layer = Layer::new();
        let own = layer.clone();
        let count = found.len();
        let (typed, keys, escape, outside) = (state.clone(), state.clone(), close.clone(), close);
        let body = div()
            .id(self.id)
            .key_context(overlay::owns_keys(cx))
            .role(Role::Dialog)
            .aria_label(self.label.clone())
            .w(px(520.))
            .max_w_full()
            .flex()
            .flex_col()
            .occlude()
            .text_size(BODY)
            .text_color(t.text)
            .on_mouse_down_out(move |e, w, cx| {
                // A list opened from here is not outside.
                if !own.holds(e.position) {
                    outside(w, cx);
                    cx.stop_propagation()
                }
            })
            .on_key_down(move |e, w, cx| {
                let next = match e.keystroke.key.as_str() {
                    "escape" => {
                        escape(w, cx);
                        cx.stop_propagation();
                        return;
                    }
                    "enter" => {
                        run(cursor, w, cx);
                        cx.stop_propagation();
                        return;
                    }
                    // The field keeps the focus. There is nothing else to reach.
                    "tab" => cursor,
                    "down" if count > 0 => (cursor + 1) % count,
                    "up" if count > 0 => (cursor + count - 1) % count,
                    "pagedown" if count > 0 => (cursor + 8).min(count - 1),
                    "pageup" => cursor.saturating_sub(8),
                    _ => return,
                };
                keys.update(cx, |s, cx| {
                    s.cursor = next;
                    s.scroll.scroll_to_item(next);
                    cx.notify()
                });
                cx.stop_propagation()
            })
            .child(
                div().px(px(16.)).py(px(9.)).child(
                    TextInput::new("query", self.label, text)
                        .bare()
                        .icon(IconName::Search)
                        .placeholder(self.placeholder)
                        .track_focus(&focus)
                        .on_change(move |text, _, cx| {
                            typed.update(cx, |s, cx| {
                                s.text = text.clone();
                                s.cursor = 0;
                                s.scroll.scroll_to_item(0);
                                cx.notify()
                            })
                        }),
                ),
            )
            .child(Divider)
            .child(if count == 0 {
                div()
                    .py(px(28.))
                    .text_center()
                    .text_size(CONTROL)
                    .font_weight(FontWeight::NORMAL)
                    .text_color(t.secondary)
                    .child(self.empty)
                    .into_any_element()
            } else {
                rows.into_any_element()
            });
        let view = w.viewport_size();
        float(
            4,
            anchored()
                .anchor(Anchor::TopLeft)
                .position(gpui::Point::default())
                .child(
                    div()
                        .w(view.width)
                        .h(view.height)
                        .flex()
                        .flex_col()
                        .items_center()
                        .pt((view.height * 0.14).max(px(40.)))
                        .relative()
                        .child(crate::layer::claimed())
                        .occlude()
                        .bg(gpui::black().opacity(if t.mode == Mode::Dark { 0.34 } else { 0.12 }))
                        .child(arrive(
                            "palette-arrives",
                            8.,
                            div().child(
                                Panel::new(Material::Liquid)
                                    .lifted()
                                    .frost(0.92)
                                    .child(body),
                            ),
                        )),
                ),
        )
        .layer(&layer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn better_matches_come_first() {
        let commands = [
            Command::new("Reopen closed tab").keywords("重新打开"),
            Command::new("Open file"),
            Command::new("Close tab"),
            Command::new("Paste as open text"),
        ];
        assert_eq!(find(&commands, ""), [0, 1, 2, 3]);
        assert_eq!(find(&commands, " Open "), [1, 3, 0]);
        assert_eq!(find(&commands, "重新"), [0]);
        assert!(find(&commands, "zz").is_empty());
    }
}
