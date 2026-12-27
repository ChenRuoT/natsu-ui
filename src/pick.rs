//! Choosing among a few things that need more words than a segment.
use crate::{action::Action, *};
use gpui::{App, ElementId, FontWeight, Role, SharedString, Toggled, Window, div, prelude::*, px};
use std::rc::Rc;

/// One option with room for an explanation. Plain text converts into it.
#[derive(Clone, Default)]
pub struct Choice {
    pub(crate) label: SharedString,
    pub(crate) detail: Option<SharedString>,
    pub(crate) icon: Option<IconName>,
    pub(crate) blocked: Option<SharedString>,
}
impl Choice {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            ..Default::default()
        }
    }
    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
        self.detail = Some(text.into());
        self
    }
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.blocked = Some(reason.into());
        self
    }
}
impl From<&'static str> for Choice {
    fn from(label: &'static str) -> Self {
        Self::new(label)
    }
}
impl From<SharedString> for Choice {
    fn from(label: SharedString) -> Self {
        Self::new(label)
    }
}

/// Exactly one of several options, each on its own line or card.
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    label: SharedString,
    options: Vec<Choice>,
    selected: usize,
    cards: bool,
    change: Option<Change<usize>>,
}
impl RadioGroup {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        options: impl IntoIterator<Item = impl Into<Choice>>,
        selected: usize,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            options: options.into_iter().map(Into::into).collect(),
            selected,
            cards: false,
            change: None,
        }
    }
    /// Side by side, for a decision worth a moment.
    pub fn cards(mut self) -> Self {
        self.cards = true;
        self
    }
    change!(usize);
}
impl RenderOnce for RadioGroup {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let len = self.options.len();
        let sel = self.selected.min(len.saturating_sub(1));
        let handles = roving(&self.id, len, sel, w, cx);
        let locked: Rc<Vec<bool>> =
            Rc::new(self.options.iter().map(|o| o.blocked.is_some()).collect());
        let (focus, change) = (handles.clone(), self.change.clone());
        let cards = self.cards;
        let mut group = div()
            .id(self.id.clone())
            .role(Role::RadioGroup)
            .aria_label(self.label)
            .w_full()
            .flex()
            .map(|v| {
                if cards {
                    v.flex_wrap().gap(px(10.))
                } else {
                    v.flex_col().gap(px(2.))
                }
            })
            .on_key_down(move |e, w, cx| {
                let Some(next) = turn_to(&e.keystroke.key, sel, len, |i| locked[i]) else {
                    return;
                };
                w.focus(&focus[next], cx);
                if let Some(f) = &change {
                    f(&next, w, cx)
                }
                cx.stop_propagation()
            });
        for (i, (option, focus)) in self.options.into_iter().zip(handles).enumerate() {
            let on = i == sel;
            let p = glide(
                (self.id.clone(), format!("dot-{i}")),
                if on { 1. } else { 0. },
                w,
                cx,
            );
            let blocked = option.blocked.is_some();
            let f = self.change.clone();
            let mut action = Action::new(i, option.label.clone());
            action.blocked = option.blocked;
            // A filled ring thins into the accent with a clear centre.
            let mark = div()
                .flex_none()
                .size(px(16.))
                .rounded(px(8.))
                .flex()
                .items_center()
                .justify_center()
                .border_1()
                .border_color(t.secondary.opacity(0.75))
                .when(on, |v| v.border_color(t.focus).bg(t.focus))
                .child(div().size(px(6. * p)).rounded(px(3.)).bg(readable(t.focus)));
            let words = div()
                .flex_1()
                .min_w_0()
                .whitespace_normal()
                .flex()
                .flex_col()
                .gap(px(2.))
                .text_size(BODY)
                .child(
                    div()
                        .when(cards, |v| v.font_weight(FontWeight::MEDIUM))
                        .child(option.label),
                )
                .when_some(option.detail, |v, text| {
                    v.child(
                        div()
                            .text_size(CAPTION)
                            .line_height(px(17.))
                            .text_color(t.secondary)
                            .child(text),
                    )
                });
            group = group.child(
                action
                    .listen(move |_, w, cx| {
                        if let Some(f) = &f {
                            f(&i, w, cx)
                        }
                    })
                    .base(Role::RadioButton, t)
                    .when(!blocked, |v| v.track_focus(&focus).tab_stop(on))
                    .when(blocked, |v| v.opacity(0.5))
                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                    .h_auto()
                    .items_start()
                    .justify_start()
                    .gap(px(9.))
                    .map(|v| {
                        if cards {
                            v.flex_1()
                                .min_w(px(150.))
                                .p(px(12.))
                                .rounded(px(10.))
                                .bg(if on { t.focus.opacity(0.10) } else { t.fill })
                                .when(on, |v| v.border_color(t.focus))
                                .when(!on && !blocked, |v| v.hover(move |s| s.bg(t.fill_hover)))
                        } else {
                            v.px(px(4.))
                                .py(px(5.))
                                .mx(px(-6.))
                                .when(!blocked, |v| v.hover(move |s| s.bg(t.fill)))
                        }
                    })
                    .map(|v| match option.icon {
                        Some(icon) if cards => v
                            .child(Icon::new(icon).ink(if on { t.focus } else { t.secondary }))
                            .child(words),
                        _ => v.child(div().pt(px(2.5)).child(mark)).child(words),
                    }),
            );
        }
        group
    }
}

/// Any number of short filters. Each press reports the one to toggle.
#[derive(IntoElement)]
pub struct Chips {
    id: ElementId,
    label: SharedString,
    items: Vec<Choice>,
    selected: Vec<usize>,
    change: Option<Change<usize>>,
}
impl Chips {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<Choice>>,
        selected: impl IntoIterator<Item = usize>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: items.into_iter().map(Into::into).collect(),
            selected: selected.into_iter().collect(),
            change: None,
        }
    }
    /// Called with the option that was pressed, whether it was on or off.
    pub fn on_toggle(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Chips {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let mut row = div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.label)
            .flex()
            .flex_wrap()
            .gap(px(6.));
        for (i, item) in self.items.into_iter().enumerate() {
            let on = self.selected.contains(&i);
            let f = self.change.clone();
            let locked = item.blocked.is_some();
            let mut action = Action::new(i, item.label.clone());
            action.blocked = item.blocked;
            let ink = if on { t.focus } else { t.text };
            row = row.child(
                action
                    .listen(move |_, w, cx| {
                        if let Some(f) = &f {
                            f(&i, w, cx)
                        }
                    })
                    .base(Role::Button, t)
                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                    .rounded(px(14.))
                    .px(px(11.))
                    .gap(px(5.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(ink)
                    .bg(if on { t.focus.opacity(0.13) } else { t.fill })
                    .when(locked, |v| v.opacity(0.5))
                    .when(!locked, |v| {
                        v.hover(move |s| {
                            s.bg(if on {
                                t.focus.opacity(0.20)
                            } else {
                                t.fill_hover
                            })
                        })
                    })
                    .when_some(item.icon, |v, icon| {
                        v.child(Icon::new(icon).small().ink(ink))
                    })
                    .child(item.label),
            );
        }
        row
    }
}
