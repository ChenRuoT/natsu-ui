use crate::{action::Action, choice::Change, *};
use gpui::{
    Anchor, Animation, AnimationExt, App, Bounds, Div, ElementId, Entity, FocusHandle, FontWeight,
    Pixels, Point, Role, SharedString, Window, anchored, canvas, deferred, div, point, prelude::*,
    px,
};
use std::{cell::Cell, rc::Rc, time::Duration};

type Close = Rc<dyn Fn(&mut Window, &mut App)>;

/// Overlays drop the last few pixels into place. Position only: fading glass
/// would flash its backdrop. GPUI skips this when motion is reduced.
fn arrive(id: &'static str, rise: f32, body: Div) -> impl IntoElement {
    body.relative().with_animation(
        id,
        Animation::new(Duration::from_millis(190)).with_easing(|p| 1. - (1. - p).powi(4)),
        move |el, p| el.top(px(-rise * (1. - p))),
    )
}

/// Install once on the root (or on an overlay). Trap focus only inside a modal scope.
pub fn focus_scope(handle: &FocusHandle, trap: bool) -> Div {
    let scope = handle.clone();
    div()
        .track_focus(handle)
        .tab_group()
        .on_key_down(move |e, w, cx| {
            let k = &e.keystroke;
            if k.key != "tab" || k.modifiers.alt || k.modifiers.platform || k.modifiers.control {
                return;
            }
            let step = |w: &mut Window, cx: &mut App| {
                if k.modifiers.shift {
                    w.focus_prev(cx)
                } else {
                    w.focus_next(cx)
                }
            };
            step(w, cx);
            if trap && !scope.contains_focused(w, cx) {
                // Tab order is finite. Walk through outside stops without yielding
                // an event to the underlying content, then wrap into this scope.
                let first = w.focused(cx);
                loop {
                    step(w, cx);
                    if scope.contains_focused(w, cx) {
                        break;
                    }
                    if w.focused(cx) == first {
                        w.focus(&scope, cx);
                        break;
                    }
                }
            }
            cx.stop_propagation()
        })
}
struct Branch {
    items: Vec<SharedString>,
    select: Change<usize>,
}
struct ListState {
    trigger: FocusHandle,
    list: FocusHandle,
    cursor: usize,
    parent: Option<usize>,
    query: String,
    scroll: gpui::ScrollHandle,
    open: bool,
    /// The trigger as last laid out. The list hangs from it, not the pointer.
    bounds: Rc<Cell<Bounds<Pixels>>>,
    pointer: Cell<Point<Pixels>>,
}
fn enter_level(state: &Entity<ListState>, parent: Option<usize>, index: usize, cx: &mut App) {
    state.update(cx, |s, cx| {
        s.parent = parent;
        s.cursor = index;
        s.query.clear();
        s.scroll.scroll_to_item(index);
        cx.notify();
    })
}
fn close_list(s: &Entity<ListState>, w: &mut Window, cx: &mut App) {
    s.update(cx, |s, cx| {
        s.open = false;
        w.focus(&s.trigger, cx);
        cx.notify()
    })
}

/// A command list with a built-in trigger. Options use their position as the callback value.
#[derive(IntoElement)]
pub struct Menu {
    id: ElementId,
    label: SharedString,
    items: Vec<SharedString>,
    choice: Option<usize>,
    change: Option<Change<usize>>,
    branches: std::collections::BTreeMap<usize, Branch>,
    blocked: Option<SharedString>,
    filterable: bool,
}
impl Menu {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: items.into_iter().map(Into::into).collect(),
            choice: None,
            change: None,
            branches: Default::default(),
            blocked: None,
            filterable: false,
        }
    }
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.blocked = Some(reason.into());
        self
    }
    pub fn filterable(mut self) -> Self {
        self.filterable = true;
        self
    }
    /// Replace a command by a one-level drill-down. The callback receives the child index.
    pub fn submenu(
        mut self,
        index: usize,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
        f: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        let items: Vec<_> = items.into_iter().map(Into::into).collect();
        if index < self.items.len() && !items.is_empty() {
            self.branches.insert(
                index,
                Branch {
                    items,
                    select: Rc::new(f),
                },
            );
        }
        self
    }
    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
#[derive(IntoElement)]
pub struct Select(Menu);
impl Select {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
    ) -> Self {
        let mut menu = Menu::new(id, label, items);
        menu.choice = Some(selected);
        Self(menu)
    }
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.0 = self.0.disabled(reason);
        self
    }
    pub fn filterable(mut self) -> Self {
        self.0 = self.0.filterable();
        self
    }
    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.0 = self.0.on_select(f);
        self
    }
}
impl RenderOnce for Select {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}
impl RenderOnce for Menu {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let n = self.items.len();
        let selected = self.choice;
        let text = selected
            .and_then(|i| self.items.get(i))
            .unwrap_or(&self.label)
            .clone();
        let state = w.use_keyed_state((self.id.clone(), "menu"), cx, |_, cx| ListState {
            trigger: cx.focus_handle().tab_index(0),
            list: cx.focus_handle(),
            cursor: 0,
            open: false,
            bounds: Default::default(),
            pointer: Default::default(),
            query: String::new(),
            parent: None,
            scroll: gpui::ScrollHandle::new(),
        });
        let is_open = state.read(cx).open;
        let trigger_bounds = state.read(cx).bounds.clone();
        let measured = trigger_bounds.clone();
        let button = state.read(cx).trigger.clone();
        let open = state.clone();
        let mut action = Action::new(self.id, self.label);
        action.blocked = self
            .blocked
            .or_else(|| (n == 0).then(|| action.name.clone()));
        let disabled = action.blocked.is_some();
        let trigger = action
            .listen(move |_, w, cx| {
                if n == 0 {
                    return;
                }
                open.update(cx, |s, cx| {
                    s.open = true;
                    s.pointer.set(w.mouse_position());
                    s.cursor = selected.unwrap_or(0).min(n - 1);
                    s.parent = None;
                    s.query.clear();
                    s.scroll.scroll_to_item(s.cursor);
                    w.focus(&s.list, cx);
                    cx.notify()
                })
            })
            .base(Role::Button, t)
            .when(!disabled, |el| el.track_focus(&button))
            .when(disabled, |el| el.opacity(0.52))
            .aria_expanded(is_open)
            .aria_value(text.clone())
            .pl(px(10.))
            .pr(px(7.))
            .bg(if is_open { t.fill_pressed } else { t.fill })
            .gap(px(8.))
            .font_weight(FontWeight::MEDIUM)
            .when(!disabled, |el| {
                el.hover(move |s| s.bg(t.fill_hover))
                    .active(move |s| s.bg(t.fill_pressed))
            })
            .child(text)
            .child(Icon::new(IconName::Down).small().ink(t.secondary));
        let root = div().relative().child(trigger).child(
            canvas(move |b, _, _| measured.set(b), |_, _, _, _| {})
                .absolute()
                .inset_0()
                .size_full(),
        );
        if disabled || !is_open {
            return root;
        }
        let trigger = trigger_bounds.get();
        let width = trigger.size.width.max(px(196.));
        // Hang from whichever edge keeps the list inside the window.
        let (corner, at) = if trigger.origin.x + width > w.viewport_size().width - px(24.) {
            (Anchor::TopRight, trigger.bottom_right())
        } else {
            (Anchor::TopLeft, trigger.bottom_left())
        };
        let at = at + point(px(0.), px(6.));
        let s = state.read(cx);
        let parent = s.parent.filter(|i| self.branches.contains_key(i));
        let branch = parent.and_then(|i| self.branches.get(&i));
        let items = branch.map(|b| &b.items).unwrap_or(&self.items);
        let query = s.query.to_lowercase();
        let visible: Vec<usize> = items
            .iter()
            .enumerate()
            .filter(|(_, name)| query.is_empty() || name.to_lowercase().contains(&query))
            .map(|(i, _)| i)
            .collect();
        let cursor = s.cursor.min(visible.len().saturating_sub(1));
        let key = state.clone();
        let outside = state.clone();
        let choose = branch.map(|b| b.select.clone()).or(self.change);
        let groups: Vec<_> = self
            .branches
            .keys()
            .copied()
            .filter(|_| parent.is_none())
            .collect();
        let activate = {
            let state = state.clone();
            let groups = groups.clone();
            move |index: usize, w: &mut Window, cx: &mut App| {
                if groups.contains(&index) {
                    enter_level(&state, Some(index), 0, cx);
                    return;
                }
                close_list(&state, w, cx);
                if let Some(f) = &choose {
                    f(&index, w, cx)
                }
            }
        };
        let select = activate.clone();
        let has_back = parent.is_some();
        let scroll = s.scroll.clone();
        let mut list = div()
            .id("options")
            .role(Role::Menu)
            .track_focus(&s.list)
            .w(width)
            .flex()
            .flex_col()
            .gap(px(4.))
            .p(px(6.))
            .occlude()
            .on_mouse_down_out(move |_, w, cx| {
                close_list(&outside, w, cx);
                cx.stop_propagation()
            });
        if let Some(i) = parent {
            let back = state.clone();
            list = list
                .child(
                    div()
                        .id("back")
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .gap(px(6.))
                        .p(px(6.))
                        .rounded(RADIUS)
                        .text_size(CONTROL)
                        .text_color(t.secondary)
                        .hover(move |el| el.bg(t.fill))
                        .child(Icon::new(IconName::Back))
                        .child(self.items[i].clone())
                        .on_click(move |_, _, cx| enter_level(&back, None, i, cx)),
                )
                .child(Divider);
        }
        if !query.is_empty() {
            list = list
                .child(
                    div()
                        .flex()
                        .items_center()
                        .p(px(6.))
                        .gap(px(6.))
                        .text_color(t.secondary)
                        .text_size(CONTROL)
                        .child(Icon::new(IconName::Search).small())
                        .child(div().flex_1().truncate().child(s.query.clone()))
                        .child(visible.len().to_string()),
                )
                .child(Divider);
        }
        let mut rows = div()
            .id("rows")
            .track_scroll(&scroll)
            .max_h(px(248.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(1.));
        for (pos, &i) in visible.iter().enumerate() {
            let name = items[i].clone();
            let fire = activate.clone();
            let aim = state.clone();
            let row = div()
                .id(i)
                .role(Role::MenuItem)
                .aria_label(name.clone())
                .aria_selected(selected == Some(i))
                .debug_selector(|| name.to_string())
                .flex_none()
                .h(HEIGHT)
                .flex()
                .items_center()
                .gap(px(7.))
                .px(px(8.))
                .rounded(px(10.))
                .text_size(CONTROL)
                .text_color(t.text)
                .cursor_pointer()
                .when(pos == cursor, |el| {
                    el.bg(t.fill_hover).aria_active_descendant()
                })
                // The pointer moves the same highlight as the arrow keys. A
                // still pointer must not steal it back while keys scroll.
                .on_mouse_move(move |e, _, cx| {
                    aim.update(cx, |s, cx| {
                        if s.pointer.replace(e.position) != e.position && s.cursor != pos {
                            s.cursor = pos;
                            cx.notify();
                        }
                    })
                })
                .child(div().flex_1().truncate().child(name))
                .when(selected == Some(i), |el| {
                    el.child(Icon::new(IconName::Check).small().ink(t.focus))
                })
                .when(groups.contains(&i), |el| {
                    el.child(Icon::new(IconName::Down).small().turned().ink(t.secondary))
                })
                .on_click(move |_, w, cx| fire(i, w, cx));
            rows = rows.child(row);
        }
        let list = list.child(rows).on_key_down(move |e, w, cx| {
            let k = &e.keystroke;
            if k.modifiers.control || k.modifiers.platform || k.modifiers.alt {
                return;
            }
            let count = visible.len();
            let index = match k.key.as_str() {
                "left" | "escape" if has_back => {
                    enter_level(&key, None, parent.unwrap(), cx);
                    cx.stop_propagation();
                    return;
                }
                "escape" | "tab" => {
                    close_list(&key, w, cx);
                    cx.stop_propagation();
                    return;
                }
                "right" | "enter" | "space" => {
                    if let Some(i) = visible.get(cursor)
                        && (k.key != "right" || groups.contains(i))
                    {
                        select(*i, w, cx);
                    }
                    cx.stop_propagation();
                    return;
                }
                "down" if count > 0 => (cursor + 1) % count,
                "up" if count > 0 => (cursor + count - 1) % count,
                "home" => 0,
                "end" => count.saturating_sub(1),
                _ if self.filterable => {
                    let ch = k.key_char.as_deref().unwrap_or(&k.key);
                    if k.key != "backspace" && ch.chars().count() != 1 {
                        return;
                    }
                    key.update(cx, |s, cx| {
                        if k.key == "backspace" {
                            s.query.pop();
                        } else if s.query.len() < 100 {
                            s.query.push_str(ch);
                        }
                        s.cursor = 0;
                        s.scroll.scroll_to_item(0);
                        cx.notify();
                    });
                    cx.stop_propagation();
                    return;
                }
                _ => return,
            };
            key.update(cx, |s, cx| {
                s.cursor = index;
                s.scroll.scroll_to_item(index);
                cx.notify();
            });
            cx.stop_propagation()
        });
        root.child(
            deferred(
                anchored()
                    .anchor(corner)
                    .position(at)
                    .snap_to_window_with_margin(px(10.))
                    .child(arrive(
                        "menu-arrives",
                        5.,
                        div().child(
                            Panel::new(Material::Liquid)
                                .lifted()
                                .frost(0.86)
                                .child(list),
                        ),
                    )),
            )
            .with_priority(3),
        )
    }
}

#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    at: Point<Pixels>,
    title: SharedString,
    body: Div,
    close: Close,
    done: Option<SharedString>,
}
impl Popover {
    pub fn new(
        id: impl Into<ElementId>,
        at: Point<Pixels>,
        title: impl Into<SharedString>,
        close: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            at,
            title: title.into(),
            close: Rc::new(close),
            body: div().flex().flex_col().gap(px(12.)),
            done: None,
        }
    }
    pub fn done(mut self, label: impl Into<SharedString>) -> Self {
        self.done = Some(label.into());
        self
    }
}
impl ParentElement for Popover {
    fn extend(&mut self, c: impl IntoIterator<Item = gpui::AnyElement>) {
        self.body.extend(c)
    }
}
fn overlay_scope(
    id: ElementId,
    w: &mut Window,
    cx: &mut App,
) -> (FocusHandle, Option<FocusHandle>) {
    let state = w.use_keyed_state((id, "focus"), cx, |w, cx| {
        let prior = w.focused(cx);
        let handle = cx.focus_handle();
        w.focus(&handle, cx);
        (handle, prior)
    });
    state.read(cx).clone()
}
fn return_to(previous: Option<FocusHandle>, w: &mut Window, cx: &mut App) {
    if let Some(handle) = previous {
        w.focus(&handle, cx)
    } else {
        w.blur(cx)
    }
}
impl RenderOnce for Popover {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let (focus, previous) = overlay_scope(self.id.clone(), w, cx);
        let close = move |w: &mut Window, cx: &mut App| {
            return_to(previous.clone(), w, cx);
            (self.close)(w, cx);
        };
        let outside = close.clone();
        let finish = close.clone();
        let t = cx.theme();
        let body = focus_scope(&focus, true)
            .id(self.id)
            .role(Role::Dialog)
            .aria_label(self.title.clone())
            .w(px(278.))
            .flex()
            .flex_col()
            .p(px(16.))
            .gap(px(14.))
            .occlude()
            .on_mouse_down_out(move |_, w, cx| {
                outside(w, cx);
                cx.stop_propagation()
            })
            .on_key_down(move |k, w, cx| {
                if k.keystroke.key == "escape" {
                    close(w, cx);
                    cx.stop_propagation()
                }
            })
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text)
                    .text_size(BODY)
                    .child(self.title),
            )
            .child(self.body)
            .when_some(self.done, |el, label| {
                el.child(
                    Button::new("done", label)
                        .primary()
                        .on_click(move |_, w, cx| finish(w, cx)),
                )
            });
        deferred(
            anchored()
                .position(self.at)
                .snap_to_window_with_margin(px(10.))
                .child(arrive(
                    "popover-arrives",
                    6.,
                    div().child(
                        Panel::new(Material::Liquid)
                            .lifted()
                            .frost(0.86)
                            .child(body),
                    ),
                )),
        )
        .with_priority(2)
    }
}

#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    title: SharedString,
    detail: SharedString,
    accept: SharedString,
    cancel: SharedString,
    resolve: Change<bool>,
    destructive: bool,
}
impl Dialog {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        detail: impl Into<SharedString>,
        accept: impl Into<SharedString>,
        cancel: impl Into<SharedString>,
        resolve: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            detail: detail.into(),
            accept: accept.into(),
            cancel: cancel.into(),
            resolve: Rc::new(resolve),
            destructive: false,
        }
    }
    /// Colour the accepting button as a warning when it cannot be undone.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
}
impl RenderOnce for Dialog {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let (focus, previous) = overlay_scope(self.id.clone(), w, cx);
        let resolve = self.resolve;
        let finish = move |yes, w: &mut Window, cx: &mut App| {
            return_to(previous.clone(), w, cx);
            resolve(&yes, w, cx);
        };
        let cancel = finish.clone();
        let accept = finish.clone();
        let dialog = focus_scope(&focus, true)
            .id(self.id)
            .role(Role::Dialog)
            .aria_label(self.title.clone())
            .occlude()
            .w(px(380.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .p(px(20.))
            .on_key_down(move |k, w, cx| {
                if k.keystroke.key == "escape" {
                    finish(false, w, cx);
                    cx.stop_propagation()
                }
            })
            .child(
                div()
                    .text_size(px(15.))
                    .text_color(t.text)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.title),
            )
            .child(
                div()
                    .text_size(BODY)
                    .text_color(t.secondary)
                    .child(self.detail),
            )
            .child(
                div()
                    .mt(px(14.))
                    .flex()
                    .justify_end()
                    .gap(px(8.))
                    .child(
                        Button::new("cancel", self.cancel)
                            .on_click(move |_, w, cx| cancel(false, w, cx)),
                    )
                    .child(
                        Button::new("ok", self.accept)
                            .map(|b| {
                                if self.destructive {
                                    b.danger()
                                } else {
                                    b.primary()
                                }
                            })
                            .on_click(move |_, w, cx| accept(true, w, cx)),
                    ),
            );
        let view = w.viewport_size();
        deferred(
            anchored()
                .anchor(Anchor::TopLeft)
                .position(Point::default())
                .child(
                    div()
                        .w(view.width)
                        .h(view.height)
                        .flex()
                        .items_center()
                        .justify_center()
                        .occlude()
                        .bg(gpui::black().opacity(if t.mode == Mode::Dark { 0.46 } else { 0.20 }))
                        .child(arrive(
                            "dialog-arrives",
                            8.,
                            div().child(
                                Panel::new(Material::Liquid)
                                    .lifted()
                                    .frost(1.)
                                    .child(dialog),
                            ),
                        )),
                ),
        )
        .with_priority(5)
    }
}
