//! Finding the way: tabs, a floating bar, a path, steps and pages.
use crate::{action::Action, choice::Change, material::Glass, *};
use gpui::{
    AnyElement, App, Bounds, ElementId, FontWeight, MouseButton, MouseMoveEvent, MouseUpEvent,
    Pixels, Role, SharedString, Window, canvas, div, fill, point, prelude::*, px, size,
};
use std::{cell::Cell, rc::Rc};

/// One tab, or one section of a [`TabBar`]. Plain text converts into it.
#[derive(Clone, Default)]
pub struct Tab {
    label: SharedString,
    icon: Option<IconName>,
    count: Option<usize>,
}
impl Tab {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            ..Default::default()
        }
    }
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    /// How much is waiting there.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }
}
impl From<&'static str> for Tab {
    fn from(label: &'static str) -> Self {
        Self::new(label)
    }
}
impl From<SharedString> for Tab {
    fn from(label: SharedString) -> Self {
        Self::new(label)
    }
}

/// Views that take turns in one place. A line under the current one slides
/// along. Documents get a ground of their own and can be closed.
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    label: SharedString,
    items: Vec<Tab>,
    selected: usize,
    documents: bool,
    change: Option<Change<usize>>,
    close: Option<(SharedString, Change<usize>)>,
}
impl Tabs {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<Tab>>,
        selected: usize,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: items.into_iter().map(Into::into).collect(),
            selected,
            documents: false,
            change: None,
            close: None,
        }
    }
    /// Open documents rather than fixed sections.
    pub fn documents(mut self) -> Self {
        self.documents = true;
        self
    }
    /// Offer to close each tab. The middle button and Delete do the same.
    pub fn on_close(
        mut self,
        name: impl Into<SharedString>,
        f: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.close = Some((name.into(), Rc::new(f)));
        self
    }
    change!(usize);
}
impl RenderOnce for Tabs {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let len = self.items.len();
        let sel = self.selected.min(len.saturating_sub(1));
        let handles = roving(&self.id, len, sel, w, cx);
        let slide = slides(&self.id, len, w, cx);
        let still = cx.reduce_motion();
        let documents = self.documents;
        let (focus, change) = (handles.clone(), self.change.clone());
        let close = self.close.clone().map(|(_, f)| f);
        let track = slide.clone();
        let mut row = div()
            .id(self.id)
            .role(Role::TabList)
            .aria_label(self.label)
            .relative()
            .when(!documents, |v| v.ml(px(-10.)))
            .flex()
            .flex_none()
            .overflow_x_scroll()
            .when(!documents, |v| {
                v.gap(px(4.))
                    .child(
                        div()
                            .absolute()
                            .left(px(10.))
                            .right_0()
                            .bottom_0()
                            .h(px(1.))
                            .bg(t.stroke),
                    )
                    .child(
                        canvas(
                            |_, _, _| {},
                            move |host, _, w, _| {
                                if len == 0 {
                                    return;
                                }
                                let (at, moving) = track.borrow_mut().step(host, sel, still);
                                let line = Bounds::new(
                                    point(at.left() + px(8.), host.bottom() - px(2.)),
                                    size((at.size.width - px(16.)).max(px(0.)), px(2.)),
                                );
                                w.paint_quad(fill(line, t.active).corner_radii(px(1.)));
                                if moving {
                                    w.request_animation_frame();
                                }
                            },
                        )
                        .absolute()
                        .inset_0()
                        .size_full(),
                    )
            })
            .when(documents, |v| v.gap(px(2.)))
            .on_key_down(move |e, w, cx| {
                if e.keystroke.key == "delete"
                    && len > 0
                    && let Some(f) = &close
                {
                    f(&sel, w, cx);
                    cx.stop_propagation();
                    return;
                }
                let Some(next) = turn_to(&e.keystroke.key, sel, len, |_| false) else {
                    return;
                };
                w.focus(&focus[next], cx);
                if let Some(f) = &change {
                    f(&next, w, cx)
                }
                cx.stop_propagation()
            });
        for (i, (tab, focus)) in self.items.into_iter().zip(handles).enumerate() {
            let on = i == sel;
            let f = self.change.clone();
            let (middle, name) = (self.close.clone(), tab.label.clone());
            let ink = if on { t.text } else { t.secondary };
            row = row.child(
                Action::new(i, tab.label.clone())
                    .listen(move |_, w, cx| {
                        if let Some(f) = &f {
                            f(&i, w, cx)
                        }
                    })
                    .base(Role::Tab, t)
                    .track_focus(&focus)
                    .tab_stop(on)
                    .aria_selected(on)
                    .group("tab")
                    .relative()
                    .gap(px(6.))
                    .text_color(ink)
                    .font_weight(FontWeight::MEDIUM)
                    .hover(move |s| {
                        let s = if on { s } else { s.text_color(t.text) };
                        if documents && !on { s.bg(t.fill) } else { s }
                    })
                    .map(|v| {
                        if documents {
                            v.h(px(30.))
                                .pl(px(10.))
                                .pr(px(if self.close.is_some() { 4. } else { 10. }))
                                .rounded(px(8.))
                                .max_w(px(190.))
                                .when(on, |v| v.bg(t.fill_hover))
                        } else {
                            v.h(px(34.)).px(px(8.))
                        }
                    })
                    .child(cell(&slide, i, 0.))
                    .when_some(tab.icon, |v, icon| {
                        v.child(
                            Icon::new(icon)
                                .small()
                                .ink(if on { t.focus } else { t.secondary }),
                        )
                    })
                    .child(div().truncate().child(tab.label))
                    .when_some(tab.count, |v, count| {
                        v.child(
                            div()
                                .min_w(px(18.))
                                .h(px(18.))
                                .px(px(5.))
                                .rounded(px(9.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(10.5))
                                .bg(if on {
                                    t.focus.opacity(0.14)
                                } else {
                                    t.fill_hover
                                })
                                .text_color(if on { t.focus } else { t.secondary })
                                .child(count.to_string()),
                        )
                    })
                    .when_some(middle, |v, (label, f)| {
                        let g = f.clone();
                        v.on_mouse_down(MouseButton::Middle, move |_, w, cx| {
                            g(&i, w, cx);
                            cx.stop_propagation()
                        })
                        .child(
                            div()
                                .id("close")
                                .role(Role::Button)
                                .aria_label(format!("{label} {name}"))
                                .debug_selector(|| format!("{label} {name}"))
                                .size(px(18.))
                                .rounded(px(5.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .when(!on, |v| v.opacity(0.).group_hover("tab", |s| s.opacity(1.)))
                                .hover(move |s| s.bg(t.fill_pressed))
                                .on_click(move |_, w, cx| {
                                    f(&i, w, cx);
                                    cx.stop_propagation()
                                })
                                .child(Icon::new(IconName::Close).small().ink(t.secondary)),
                        )
                    }),
            );
        }
        // Words, not their focus rings, meet the column edge.
        div().w_full().flex_none().child(row)
    }
}

/// The main sections of a window, on glass that floats over the content.
/// Drag along it, or press a section.
#[derive(IntoElement)]
pub struct TabBar {
    id: ElementId,
    label: SharedString,
    items: Vec<Tab>,
    selected: usize,
    change: Option<Change<usize>>,
}
impl TabBar {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<Tab>>,
        selected: usize,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: items.into_iter().map(Into::into).collect(),
            selected,
            change: None,
        }
    }
    change!(usize);
}
impl RenderOnce for TabBar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        const WIDE: f32 = 74.;
        const TALL: f32 = 46.;
        let t = cx.theme();
        let len = self.items.len();
        let sel = self.selected.min(len.saturating_sub(1));
        let handles = roving(&self.id, len, sel, w, cx);
        let slide = slides(&self.id, len, w, cx);
        let drag = w
            .use_keyed_state((self.id.clone(), "drag"), cx, |_, _| {
                Rc::<Cell<Option<Pixels>>>::default()
            })
            .read(cx)
            .clone();
        let held = drag.get();
        // While the lens is held, the section under it looks chosen.
        let over = match held {
            Some(x) => {
                let s = slide.borrow();
                let near = |i: &usize| (s.cells[*i].center().x - x).abs();
                (0..len)
                    .min_by(|a, b| f32::from(near(a)).total_cmp(&f32::from(near(b))))
                    .unwrap_or(sel)
            }
            None => sel,
        };
        let still = cx.reduce_motion();
        let kind = Material::Liquid.effective(cx);
        let (focus, change, pick) = (handles.clone(), self.change.clone(), self.change.clone());
        let (track, press) = (slide.clone(), drag.clone());
        let mut row = div()
            .id(self.id)
            .role(Role::TabList)
            .aria_label(self.label)
            .relative()
            .flex()
            .p(px(4.))
            .child(
                canvas(
                    |_, _, _| {},
                    move |host, _, w, _| {
                        if len == 0 {
                            return;
                        }
                        let (piece, moving) = match held {
                            Some(x) => {
                                let (piece, moving) = track.borrow_mut().follow(host, x, still);
                                (piece.dilate(px(2.)), moving)
                            }
                            None => track.borrow_mut().step(host, over, still),
                        };
                        let radius = piece.size.height / 2.;
                        if held.is_some() || moving {
                            Glass::lens(t.raised, 0.36, radius, t).paint(kind, piece, w);
                        } else {
                            let ground = if t.mode == Mode::Dark {
                                t.raised
                            } else {
                                t.fill_hover
                            };
                            w.paint_quad(fill(piece, ground).corner_radii(radius));
                        }
                        if moving {
                            w.request_animation_frame();
                        }
                        if held.is_none() {
                            return;
                        }
                        let pull = drag.clone();
                        w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, _| {
                            if phase.capture() && pull.get().is_some() {
                                pull.set(
                                    (e.pressed_button == Some(MouseButton::Left))
                                        .then_some(e.position.x),
                                );
                                w.refresh();
                            }
                        });
                        w.on_mouse_event(move |_: &MouseUpEvent, phase, w, cx| {
                            if phase.capture() && drag.take().is_some() {
                                if over != sel
                                    && let Some(f) = &pick
                                {
                                    f(&over, w, cx)
                                }
                                w.refresh();
                            }
                        });
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                press.set(Some(e.position.x));
                w.refresh();
                cx.stop_propagation()
            })
            .on_key_down(move |e, w, cx| {
                let Some(next) = turn_to(&e.keystroke.key, sel, len, |_| false) else {
                    return;
                };
                w.focus(&focus[next], cx);
                if let Some(f) = &change {
                    f(&next, w, cx)
                }
                cx.stop_propagation()
            });
        for (i, (tab, focus)) in self.items.into_iter().zip(handles).enumerate() {
            let on = i == over;
            let ink = if on { t.focus } else { t.secondary };
            row = row.child(
                Action::new(i, tab.label.clone())
                    .base(Role::Tab, t)
                    .track_focus(&focus)
                    .tab_stop(i == sel)
                    .aria_selected(i == sel)
                    .relative()
                    .flex_col()
                    .w(px(WIDE))
                    .h(px(TALL))
                    .rounded(px(TALL / 2.))
                    .gap(px(3.))
                    .text_size(px(11.))
                    .line_height(px(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(ink)
                    .child(cell(&slide, i, 0.))
                    .when_some(tab.icon, |v, icon| v.child(Icon::new(icon).ink(ink)))
                    .child(tab.label),
            );
        }
        Panel::new(Material::Liquid)
            .lifted()
            .frost(0.5)
            .round(px(TALL / 2. + 4.))
            .child(row)
    }
}

/// The path to where one is. Earlier parts lead back.
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: ElementId,
    label: SharedString,
    items: Vec<Tab>,
    more: Option<SharedString>,
    change: Option<Change<usize>>,
}
impl Breadcrumb {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<Tab>>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: items.into_iter().map(Into::into).collect(),
            more: None,
            change: None,
        }
    }
    /// Fold the middle of a long path into a list with this name.
    pub fn fold(mut self, name: impl Into<SharedString>) -> Self {
        self.more = Some(name.into());
        self
    }
    /// Called with the position of the part that was pressed.
    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Breadcrumb {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let len = self.items.len();
        let folded = if self.more.is_some() && len > 4 {
            1..len - 2
        } else {
            0..0
        };
        let mut row = div()
            .id(self.id)
            .role(Role::Navigation)
            .aria_label(self.label)
            .flex()
            .items_center()
            .min_w_0()
            .ml(px(-7.));
        let arrow = || {
            Icon::new(IconName::Down)
                .small()
                .turn(-1.)
                .ink(t.secondary.opacity(0.7))
        };
        for (i, item) in self.items.iter().enumerate() {
            if folded.contains(&i) {
                if i == folded.start
                    && let Some(name) = self.more.clone()
                {
                    let f = self.change.clone();
                    let first = folded.start;
                    let hidden = self.items[folded.clone()].iter().map(|v| {
                        let item = MenuItem::new(v.label.clone());
                        match v.icon {
                            Some(icon) => item.icon(icon),
                            None => item,
                        }
                    });
                    row = row.child(arrow()).child(
                        Menu::new("folded", name, hidden)
                            .icon(IconName::More)
                            .on_select(move |n, w, cx| {
                                if let Some(f) = &f {
                                    f(&(n + first), w, cx)
                                }
                            }),
                    );
                }
                continue;
            }
            let last = i + 1 == len;
            let f = self.change.clone();
            let ink = if last { t.text } else { t.secondary };
            let part = Action::new(i, item.label.clone());
            let part = if last {
                part.base(Role::Label, t).cursor_default().tab_stop(false)
            } else {
                part.listen(move |_, w, cx| {
                    if let Some(f) = &f {
                        f(&i, w, cx)
                    }
                })
                .base(Role::Link, t)
                .hover(move |s| s.bg(t.fill).text_color(t.text))
            };
            row = row.when(i > 0, |v| v.child(arrow())).child(
                part.h(px(26.))
                    .px(px(5.))
                    .gap(px(5.))
                    .min_w_0()
                    .text_color(ink)
                    .when(last, |v| v.font_weight(FontWeight::MEDIUM).flex_shrink_1())
                    .when_some(item.icon, |v, icon| {
                        v.child(Icon::new(icon).small().ink(ink))
                    })
                    .child(div().truncate().child(item.label.clone())),
            );
        }
        row
    }
}

/// Progress through a fixed sequence.
#[derive(IntoElement)]
pub struct Steps {
    label: SharedString,
    items: Vec<Choice>,
    current: usize,
    vertical: bool,
}
impl Steps {
    /// Steps before `current` are done. One past the end means all of them are.
    pub fn new(
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<Choice>>,
        current: usize,
    ) -> Self {
        Self {
            label: label.into(),
            items: items.into_iter().map(Into::into).collect(),
            current,
            vertical: false,
        }
    }
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }
}
impl RenderOnce for Steps {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let len = self.items.len();
        let vertical = self.vertical;
        let mut all = div()
            .id("steps")
            .role(Role::List)
            .aria_label(self.label)
            .w_full()
            .flex()
            .when(vertical, |v| v.flex_col());
        for (i, step) in self.items.into_iter().enumerate() {
            let (done, now) = (i < self.current, i == self.current);
            let last = i + 1 == len;
            let mark = div()
                .flex_none()
                .size(px(22.))
                .rounded(px(11.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(CAPTION)
                .font_weight(FontWeight::MEDIUM)
                .map(|v| {
                    if done {
                        v.bg(t.focus.opacity(0.14))
                            .child(Icon::new(IconName::Check).small().ink(t.focus))
                    } else if now {
                        v.bg(t.primary)
                            .text_color(t.on_primary)
                            .child((i + 1).to_string())
                    } else {
                        v.bg(t.fill_hover)
                            .text_color(t.secondary)
                            .child((i + 1).to_string())
                    }
                });
            let line = |v: gpui::Div| {
                v.rounded(px(1.)).bg(if done {
                    t.focus.opacity(0.45)
                } else {
                    t.fill_pressed
                })
            };
            let words = div()
                .flex()
                .flex_col()
                .gap(px(1.))
                .child(
                    div()
                        .text_size(CONTROL)
                        .line_height(px(22.))
                        .text_color(if done || now { t.text } else { t.secondary })
                        .when(now, |v| v.font_weight(FontWeight::MEDIUM))
                        .child(step.label.clone()),
                )
                .when_some(step.detail, |v, text| {
                    v.child(div().text_size(CAPTION).text_color(t.secondary).child(text))
                });
            let item = div()
                .id(i)
                .role(Role::ListItem)
                .aria_label(step.label)
                .aria_selected(now)
                .aria_position_in_set(i + 1)
                .aria_size_of_set(len)
                .flex()
                .gap(px(8.));
            all = all.child(if vertical {
                item.child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .child(mark)
                        .when(!last, |v| {
                            v.child(line(div().flex_1().min_h(px(14.)).w(px(2.)).my(px(4.))))
                        }),
                )
                .child(words.when(!last, |v| v.pb(px(14.))))
            } else {
                item.when(!last, |v| v.flex_1())
                    .child(mark)
                    .child(words.flex_none())
                    .when(!last, |v| {
                        v.child(line(
                            div()
                                .flex_1()
                                .min_w(px(12.))
                                .h(px(2.))
                                .mt(px(10.))
                                .mr(px(8.)),
                        ))
                    })
            });
        }
        all
    }
}

/// Numbered pages of something too long to show at once.
#[derive(IntoElement)]
pub struct Pagination {
    id: ElementId,
    label: SharedString,
    page: usize,
    count: usize,
    names: (SharedString, SharedString),
    change: Option<Change<usize>>,
}
impl Pagination {
    /// `page` counts from zero, and so does the callback.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        page: usize,
        count: usize,
        previous: impl Into<SharedString>,
        next: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            page: page.min(count.saturating_sub(1)),
            count,
            names: (previous.into(), next.into()),
            change: None,
        }
    }
    change!(usize);
}
/// The pages to print. `None` is a gap. The row keeps its length while the
/// current page moves, so the buttons stay under the pointer.
fn pages(page: usize, count: usize) -> Vec<Option<usize>> {
    if count <= 7 {
        return (0..count).map(Some).collect();
    }
    let last = count - 1;
    if page < 4 {
        (0..5).map(Some).chain([None, Some(last)]).collect()
    } else if page > last - 4 {
        [Some(0), None]
            .into_iter()
            .chain((count - 5..count).map(Some))
            .collect()
    } else {
        vec![
            Some(0),
            None,
            Some(page - 1),
            Some(page),
            Some(page + 1),
            None,
            Some(last),
        ]
    }
}
impl RenderOnce for Pagination {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let (page, count) = (self.page, self.count);
        let go = |to: usize| {
            let f = self.change.clone();
            move |_: &gpui::ClickEvent, w: &mut Window, cx: &mut App| {
                if let Some(f) = &f {
                    f(&to, w, cx)
                }
            }
        };
        let arrow =
            |id: &'static str, name: SharedString, turn: f32, to: Option<usize>| -> AnyElement {
                let mut action = Action::new(id, name.clone());
                match to {
                    Some(to) => action = action.listen(go(to)),
                    None => action.blocked = Some(name),
                }
                action
                    .base(Role::Button, t)
                    .w(HEIGHT)
                    .when(to.is_none(), |v| v.opacity(0.4))
                    .when(to.is_some(), |v| v.hover(move |s| s.bg(t.fill)))
                    .child(
                        Icon::new(IconName::Down)
                            .small()
                            .turn(turn)
                            .ink(t.secondary),
                    )
                    .into_any_element()
            };
        let mut row = div()
            .id(self.id)
            .role(Role::Navigation)
            .aria_label(self.label)
            .flex()
            .items_center()
            .gap(px(2.))
            .child(arrow("previous", self.names.0, 1., page.checked_sub(1)));
        for (i, to) in pages(page, count).into_iter().enumerate() {
            row = row.child(match to {
                None => div()
                    .w(HEIGHT)
                    .text_center()
                    .text_color(t.secondary)
                    .child("…")
                    .into_any_element(),
                Some(to) => Action::new(i, (to + 1).to_string())
                    .listen(go(to))
                    .base(Role::Button, t)
                    .aria_selected(to == page)
                    .min_w(HEIGHT)
                    .px(px(6.))
                    .font_weight(FontWeight::MEDIUM)
                    .map(|v| {
                        if to == page {
                            v.bg(t.focus.opacity(0.13)).text_color(t.focus).hover(|s| s)
                        } else {
                            v.text_color(t.secondary)
                                .hover(move |s| s.bg(t.fill).text_color(t.text))
                        }
                    })
                    .child((to + 1).to_string())
                    .into_any_element(),
            });
        }
        row.child(arrow(
            "next",
            self.names.1,
            -1.,
            (page + 1 < count).then_some(page + 1),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_page_row_keeps_its_length() {
        for count in 8..30 {
            for page in 0..count {
                let row = pages(page, count);
                assert_eq!(row.len(), 7, "{page} of {count}");
                assert!(row.contains(&Some(page)));
                assert_eq!((row[0], row[6]), (Some(0), Some(count - 1)));
            }
        }
        assert_eq!(pages(0, 0), []);
        assert_eq!(pages(1, 3), [Some(0), Some(1), Some(2)]);
    }
}
