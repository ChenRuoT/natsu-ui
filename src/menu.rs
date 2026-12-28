//! Lists that open from something: a button, a value, a right click, or text.
use crate::{action::Action, choice::Change, overlay::*, *};
use gpui::{
    Anchor, AnyElement, App, Bounds, ClickEvent, Div, ElementId, Entity, FocusHandle, FontWeight,
    MouseButton, Pixels, Point, Role, SharedString, Stateful, Window, anchored, deferred, div,
    prelude::*, px,
};
use std::{cell::Cell, collections::BTreeMap, rc::Rc};

/// One entry. Plain text converts into it.
#[derive(Clone, Default)]
pub struct MenuItem {
    label: SharedString,
    icon: Option<IconName>,
    key: Option<SharedString>,
    danger: bool,
    parted: bool,
    blocked: Option<SharedString>,
}
impl MenuItem {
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
    /// Shown for reference. The host binds the key.
    pub fn shortcut(mut self, key: impl Into<SharedString>) -> Self {
        self.key = Some(key.into());
        self
    }
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
    /// Draw a line above, to start another group.
    pub fn parted(mut self) -> Self {
        self.parted = true;
        self
    }
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.blocked = Some(reason.into());
        self
    }
}
impl From<&'static str> for MenuItem {
    fn from(label: &'static str) -> Self {
        Self::new(label)
    }
}
impl From<String> for MenuItem {
    fn from(label: String) -> Self {
        Self::new(label)
    }
}
impl From<SharedString> for MenuItem {
    fn from(label: SharedString) -> Self {
        Self::new(label)
    }
}

/// The row every opened list shares.
pub(crate) fn option(
    index: usize,
    item: &MenuItem,
    aimed: bool,
    chosen: bool,
    t: Theme,
) -> Stateful<Div> {
    let locked = item.blocked.is_some();
    let ink = if item.danger { t.danger } else { t.text };
    div()
        .id(index)
        .role(Role::MenuItem)
        .aria_label(item.label.clone())
        .aria_selected(chosen)
        .debug_selector(|| item.label.to_string())
        .flex_none()
        .h(HEIGHT)
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(8.))
        .rounded(px(10.))
        .text_size(CONTROL)
        .text_color(ink)
        .when_some(item.blocked.clone(), |v, why| {
            v.aria_description(why).opacity(0.45)
        })
        .when(!locked, |v| v.cursor_pointer())
        .when(aimed && !locked, |v| {
            v.bg(if item.danger {
                t.danger.opacity(0.13)
            } else {
                t.fill_hover
            })
            .aria_active_descendant()
        })
        .when_some(item.icon, |v, icon| {
            v.child(
                Icon::new(icon)
                    .small()
                    .ink(if item.danger { t.danger } else { t.secondary }),
            )
        })
        .child(div().flex_1().truncate().child(item.label.clone()))
        .when_some(item.key.clone(), |v, key| {
            v.child(div().text_size(CAPTION).text_color(t.secondary).child(key))
        })
        .when(chosen, |v| {
            v.child(Icon::new(IconName::Check).small().ink(t.focus))
        })
}
/// Glass for a list, dropped into place.
pub(crate) fn sheet_of(corner: Anchor, at: Point<Pixels>, list: impl IntoElement) -> AnyElement {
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
    .with_priority(3)
    .into_any_element()
}

struct Branch {
    items: Vec<MenuItem>,
    select: Change<usize>,
}
pub(crate) struct ListState {
    pub trigger: FocusHandle,
    list: FocusHandle,
    cursor: usize,
    parent: Option<usize>,
    query: SharedString,
    scroll: gpui::ScrollHandle,
    pub open: bool,
    /// The trigger as last laid out. The list hangs from it, not the pointer.
    pub bounds: Rc<Cell<Bounds<Pixels>>>,
    /// Set when the list opened at a point instead.
    at: Option<Point<Pixels>>,
    back: Option<FocusHandle>,
    pointer: Cell<Point<Pixels>>,
}
pub(crate) fn list_state(id: &ElementId, w: &mut Window, cx: &mut App) -> Entity<ListState> {
    w.use_keyed_state((id.clone(), "menu"), cx, |_, cx| ListState {
        trigger: cx.focus_handle().tab_index(0),
        list: cx.focus_handle(),
        cursor: 0,
        open: false,
        bounds: Default::default(),
        at: None,
        back: None,
        pointer: Default::default(),
        query: "".into(),
        parent: None,
        scroll: gpui::ScrollHandle::new(),
    })
}
pub(crate) fn open_list(
    state: &Entity<ListState>,
    cursor: usize,
    at: Option<Point<Pixels>>,
    w: &mut Window,
    cx: &mut App,
) {
    let back = w.focused(cx);
    state.update(cx, |s, cx| {
        s.open = true;
        s.at = at;
        s.back = back;
        s.pointer.set(w.mouse_position());
        s.cursor = cursor;
        s.parent = None;
        s.query = "".into();
        s.scroll.scroll_to_item(s.cursor);
        w.focus(&s.list, cx);
        cx.notify()
    })
}
fn enter_level(state: &Entity<ListState>, parent: Option<usize>, index: usize, cx: &mut App) {
    state.update(cx, |s, cx| {
        s.parent = parent;
        s.cursor = index;
        s.query = "".into();
        s.scroll.scroll_to_item(index);
        cx.notify();
    })
}
fn close_list(state: &Entity<ListState>, w: &mut Window, cx: &mut App) {
    state.update(cx, |s, cx| {
        s.open = false;
        if s.at.is_some() {
            return_to(s.back.take(), w, cx)
        } else {
            w.focus(&s.trigger, cx)
        }
        cx.notify()
    })
}

/// What a list offers, whatever opened it.
#[derive(Default)]
pub(crate) struct Listing {
    pub items: Vec<MenuItem>,
    pub choice: Option<usize>,
    pub change: Option<Change<usize>>,
    branches: BTreeMap<usize, Branch>,
    filterable: bool,
    hint: SharedString,
    label: SharedString,
}
impl Listing {
    pub fn new(label: SharedString, items: impl IntoIterator<Item = impl Into<MenuItem>>) -> Self {
        Self {
            label,
            items: items.into_iter().map(Into::into).collect(),
            ..Default::default()
        }
    }
    pub fn first(&self) -> usize {
        self.choice
            .filter(|i| *i < self.items.len())
            .or_else(|| self.items.iter().position(|i| i.blocked.is_none()))
            .unwrap_or(0)
    }
    pub fn show(self, state: Entity<ListState>, w: &mut Window, cx: &mut App) -> AnyElement {
        let t = cx.theme();
        let keys = overlay::owns_keys(cx);
        let s = state.read(cx);
        let trigger = s.bounds.get();
        let width = trigger.size.width.max(px(196.)).min(px(360.));
        let (corner, at) = match s.at {
            Some(at) => (Anchor::TopLeft, at),
            None => hang(trigger, width, w),
        };
        let parent = s.parent.filter(|i| self.branches.contains_key(i));
        let branch = parent.and_then(|i| self.branches.get(&i));
        let items = branch.map(|b| &b.items).unwrap_or(&self.items);
        let chosen = self.choice.filter(|_| parent.is_none());
        let query = s.query.to_lowercase();
        let visible: Vec<usize> = items
            .iter()
            .enumerate()
            .filter(|(_, item)| query.is_empty() || item.label.to_lowercase().contains(&query))
            .map(|(i, _)| i)
            .collect();
        let locked: Rc<Vec<bool>> = visible
            .iter()
            .map(|i| items[*i].blocked.is_some())
            .collect::<Vec<_>>()
            .into();
        let cursor = s.cursor.min(visible.len().saturating_sub(1));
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
        let (key, outside) = (state.clone(), state.clone());
        let focus = s.list.clone();
        let filterable = self.filterable;
        let mut list = div()
            .id("options")
            .key_context(keys)
            .role(Role::Menu)
            .aria_label(self.label.clone())
            .when(!filterable, |v| v.track_focus(&focus))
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
                        .child(self.items[i].label.clone())
                        .on_click(move |_, _, cx| enter_level(&back, None, i, cx)),
                )
                .child(Divider);
        }
        if filterable {
            let edit = state.clone();
            list = list
                .child(
                    div().px(px(8.)).child(
                        TextInput::new("filter", self.label.clone(), s.query.clone())
                            .bare()
                            .icon(IconName::Search)
                            .placeholder(self.hint.clone())
                            .when(!query.is_empty(), |v| v.suffix(visible.len().to_string()))
                            .track_focus(&focus)
                            .on_change(move |text, _, cx| {
                                edit.update(cx, |s, cx| {
                                    s.query = text.clone();
                                    s.cursor = 0;
                                    s.scroll.scroll_to_item(0);
                                    cx.notify();
                                })
                            }),
                    ),
                )
                .child(Divider);
        }
        let mut rows = div()
            .id("rows")
            .track_scroll(&s.scroll)
            .max_h(px(248.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(1.));
        for (pos, &i) in visible.iter().enumerate() {
            let fire = activate.clone();
            let aim = state.clone();
            let item = &items[i];
            let row = option(i, item, pos == cursor, chosen == Some(i), t)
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
                .when(groups.contains(&i), |el| {
                    el.child(Icon::new(IconName::Down).small().turn(-1.).ink(t.secondary))
                })
                .when(item.blocked.is_none(), |el| {
                    el.on_click(move |_, w, cx| fire(i, w, cx))
                });
            // A line belongs to the item below it, so rows keep their index
            // for scrolling.
            rows = rows.child(if item.parted && pos > 0 && query.is_empty() {
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .child(div().px(px(8.)).py(px(4.)).child(Divider))
                    .child(row)
                    .into_any_element()
            } else {
                row.into_any_element()
            });
        }
        let list = list.child(rows).on_key_down(move |e, w, cx| {
            let k = &e.keystroke;
            if k.modifiers.control || k.modifiers.platform || k.modifiers.alt {
                return;
            }
            let count = visible.len();
            // Arrow keys step over what cannot be chosen.
            let step = |by: usize| {
                (1..=count)
                    .map(|n| (cursor + by * n) % count)
                    .find(|i| !locked[*i])
            };
            let index = match k.key.as_str() {
                "left" | "escape" if parent.is_some() => {
                    enter_level(&key, None, parent.unwrap(), cx);
                    cx.stop_propagation();
                    return;
                }
                "escape" | "tab" => {
                    close_list(&key, w, cx);
                    cx.stop_propagation();
                    return;
                }
                // A filter field needs the space bar for text.
                "space" if filterable => return,
                "right" | "enter" | "space" => {
                    if let Some(i) = visible.get(cursor)
                        && !locked[cursor]
                        && (k.key != "right" || groups.contains(i))
                    {
                        activate(*i, w, cx);
                    }
                    cx.stop_propagation();
                    return;
                }
                "down" => step(1),
                "up" => step(count.saturating_sub(1)),
                "home" => locked.iter().position(|v| !v),
                "end" => locked.iter().rposition(|v| !v),
                _ => return,
            };
            if let Some(index) = index {
                key.update(cx, |s, cx| {
                    s.cursor = index;
                    s.scroll.scroll_to_item(index);
                    cx.notify();
                });
            }
            cx.stop_propagation()
        });
        sheet_of(corner, at, list)
    }
}

/// A command list with a built-in trigger. Options use their position as the
/// callback value.
#[derive(IntoElement)]
pub struct Menu {
    id: ElementId,
    label: SharedString,
    list: Listing,
    icon: Option<IconName>,
    blocked: Option<SharedString>,
}
impl Menu {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<MenuItem>>,
    ) -> Self {
        let label = label.into();
        Self {
            id: id.into(),
            list: Listing::new(label.clone(), items),
            label,
            icon: None,
            blocked: None,
        }
    }
    /// Open from an icon alone. The label becomes its name.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.blocked = Some(reason.into());
        self
    }
    /// Put a text field on top of the list that narrows it down.
    pub fn filterable(mut self) -> Self {
        self.list.filterable = true;
        self
    }
    /// The filter field's placeholder.
    pub fn filter_hint(mut self, text: impl Into<SharedString>) -> Self {
        self.list.hint = text.into();
        self.filterable()
    }
    /// Replace a command by a one-level drill-down. The callback receives the
    /// child index.
    pub fn submenu(
        mut self,
        index: usize,
        items: impl IntoIterator<Item = impl Into<MenuItem>>,
        f: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        let items: Vec<_> = items.into_iter().map(Into::into).collect();
        if index < self.list.items.len() && !items.is_empty() {
            self.list.branches.insert(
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
        self.list.change = Some(Rc::new(f));
        self
    }
}
#[derive(IntoElement)]
pub struct Select(Menu);
impl Select {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<MenuItem>>,
        selected: usize,
    ) -> Self {
        let mut menu = Menu::new(id, label, items);
        menu.list.choice = Some(selected);
        Self(menu)
    }
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.0 = self.0.disabled(reason);
        self
    }
    /// Put a text field on top of the list that narrows it down.
    pub fn filterable(mut self) -> Self {
        self.0 = self.0.filterable();
        self
    }
    /// The filter field's placeholder.
    pub fn filter_hint(mut self, text: impl Into<SharedString>) -> Self {
        self.0 = self.0.filter_hint(text);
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
        let chosen = self.list.choice.and_then(|i| self.list.items.get(i));
        let text = chosen.map_or(&self.label, |i| &i.label).clone();
        let state = list_state(&self.id, w, cx);
        let (is_open, bounds, button) = {
            let s = state.read(cx);
            (s.open, s.bounds.clone(), s.trigger.clone())
        };
        let open = state.clone();
        let first = self.list.first();
        let mut action = Action::new(self.id, self.label);
        action.blocked = self
            .blocked
            .or_else(|| self.list.items.is_empty().then(|| action.name.clone()));
        let disabled = action.blocked.is_some();
        let tip = action.name.clone();
        let trigger = action
            .listen(move |_, w, cx| open_list(&open, first, None, w, cx))
            .base(Role::Button, t)
            .when(!disabled, |el| el.track_focus(&button))
            .when(disabled, |el| el.opacity(0.52))
            .aria_expanded(is_open)
            .aria_value(text.clone())
            .when(!disabled, |el| {
                el.hover(move |s| s.bg(t.fill_hover))
                    .active(move |s| s.bg(t.fill_pressed))
            })
            .map(|el| match self.icon {
                Some(icon) => el
                    .w(HEIGHT)
                    .when(is_open, |el| el.bg(t.fill_pressed))
                    .when(!is_open, |el| {
                        el.tooltip(move |_, cx| cx.new(|_| Tooltip::new(tip.clone())).into())
                    })
                    .child(Icon::new(icon).ink(t.secondary)),
                None => el
                    .pl(px(10.))
                    .pr(px(7.))
                    .bg(if is_open { t.fill_pressed } else { t.fill })
                    .gap(px(8.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(text)
                    .child(Icon::new(IconName::Down).small().ink(t.secondary)),
            });
        div()
            .relative()
            .child(trigger)
            .child(measure(bounds))
            .when(is_open && !disabled, |v| {
                v.child(self.list.show(state, w, cx))
            })
    }
}

/// Commands for whatever it wraps, opened by a right click at the pointer.
#[derive(IntoElement)]
pub struct ContextMenu {
    id: ElementId,
    list: Listing,
    body: Div,
}
impl ContextMenu {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<MenuItem>>,
    ) -> Self {
        Self {
            id: id.into(),
            list: Listing::new(label.into(), items),
            body: div(),
        }
    }
    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.list.change = Some(Rc::new(f));
        self
    }
}
impl ParentElement for ContextMenu {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(children)
    }
}
impl RenderOnce for ContextMenu {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = list_state(&self.id, w, cx);
        let is_open = state.read(cx).open;
        let (open, keys, bounds) = (state.clone(), state.clone(), state.read(cx).bounds.clone());
        let first = self.list.first();
        let empty = self.list.items.is_empty();
        self.body
            .id(self.id)
            .relative()
            .child(measure(bounds))
            .when(!empty, |v| {
                v.on_mouse_down(MouseButton::Right, move |e, w, cx| {
                    open_list(&open, first, Some(e.position), w, cx);
                    cx.stop_propagation()
                })
                // The same list without a pointer, under the focused content.
                .on_key_down(move |e, w, cx| {
                    let k = &e.keystroke;
                    if k.key == "menu" || k.key == "f10" && k.modifiers.shift {
                        let b = keys.read(cx).bounds.get();
                        let at = b.origin + gpui::point(px(12.), px(12.));
                        open_list(&keys, first, Some(at), w, cx);
                        cx.stop_propagation()
                    }
                })
            })
            .when(is_open, |v| v.child(self.list.show(state, w, cx)))
    }
}

/// The usual action, with its variations one step away.
#[derive(IntoElement)]
pub struct SplitButton {
    id: ElementId,
    label: SharedString,
    more: SharedString,
    icon: Option<IconName>,
    primary: bool,
    list: Listing,
    click: Option<action::Click>,
}
impl SplitButton {
    /// `more` names the part that opens the list.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        more: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<MenuItem>>,
    ) -> Self {
        let more = more.into();
        Self {
            id: id.into(),
            label: label.into(),
            list: Listing::new(more.clone(), items),
            more,
            icon: None,
            primary: false,
            click: None,
        }
    }
    pub fn primary(mut self) -> Self {
        self.primary = true;
        self
    }
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.click = Some(Rc::new(f));
        self
    }
    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.list.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for SplitButton {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let state = list_state(&self.id, w, cx);
        let (is_open, bounds, handle) = {
            let s = state.read(cx);
            (s.open, s.bounds.clone(), s.trigger.clone())
        };
        let (rest, ink, hover, pressed) = if self.primary {
            (t.primary, t.on_primary, t.hover, t.pressed)
        } else {
            (t.fill, t.text, t.fill_hover, t.fill_pressed)
        };
        let ring = if self.primary { ink } else { t.focus };
        let part = move |v: Stateful<Div>| {
            v.bg(rest)
                .text_color(ink)
                .font_weight(FontWeight::MEDIUM)
                .hover(move |s| s.bg(hover))
                .active(move |s| s.bg(pressed))
                .focus_visible(move |s| s.border_color(ring))
        };
        let open = state.clone();
        let first = self.list.first();
        let click = self.click;
        let main = Action::new("main", self.label.clone())
            .listen(move |e, w, cx| {
                if let Some(f) = &click {
                    f(e, w, cx)
                }
            })
            .base(Role::Button, t)
            .rounded_r(px(2.))
            .pl(px(12.))
            .pr(px(10.))
            .gap(px(6.))
            .when_some(self.icon, |v, i| v.child(Icon::new(i).small().ink(ink)))
            .child(self.label);
        let more = Action::new("more", self.more)
            .listen(move |_, w, cx| open_list(&open, first, None, w, cx))
            .base(Role::Button, t)
            .track_focus(&handle)
            .aria_expanded(is_open)
            .rounded_l(px(2.))
            .w(px(26.))
            .child(Icon::new(IconName::Down).small().ink(ink));
        div()
            .id(self.id)
            .relative()
            .flex_none()
            .flex()
            .gap(px(1.5))
            .child(part(main))
            .child(part(more).when(is_open, |v| v.bg(pressed)))
            .child(measure(bounds))
            .when(is_open, |v| v.child(self.list.show(state, w, cx)))
    }
}

struct Suggesting {
    focus: FocusHandle,
    open: bool,
    cursor: usize,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    scroll: gpui::ScrollHandle,
}
/// Free text with suggestions. Unlike a [`Select`], any text is a valid value.
#[derive(IntoElement)]
pub struct Combobox {
    id: ElementId,
    label: SharedString,
    value: SharedString,
    placeholder: SharedString,
    options: Vec<MenuItem>,
    change: Option<Change<SharedString>>,
    blocked: Option<SharedString>,
}
impl Combobox {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
        options: impl IntoIterator<Item = impl Into<MenuItem>>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: value.into(),
            placeholder: "".into(),
            options: options.into_iter().map(Into::into).collect(),
            change: None,
            blocked: None,
        }
    }
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.blocked = Some(reason.into());
        self
    }
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Combobox {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let state = w.use_keyed_state((self.id.clone(), "suggestions"), cx, |_, cx| Suggesting {
            focus: cx.focus_handle(),
            open: false,
            cursor: 0,
            bounds: Default::default(),
            scroll: gpui::ScrollHandle::new(),
        });
        let s = state.read(cx);
        let query = self.value.trim().to_lowercase();
        // An exact value has nothing left to suggest, so offer everything.
        let exact = self.options.iter().any(|o| o.label.to_lowercase() == query);
        let found: Vec<MenuItem> = self
            .options
            .into_iter()
            .filter(|o| exact || query.is_empty() || o.label.to_lowercase().contains(&query))
            .collect();
        let (focus, bounds, scroll) = (s.focus.clone(), s.bounds.clone(), s.scroll.clone());
        let cursor = s.cursor.min(found.len().saturating_sub(1));
        let shown = s.open && focus.is_focused(w) && !found.is_empty() && self.blocked.is_none();
        let count = found.len();
        let names: Rc<Vec<SharedString>> = Rc::new(found.iter().map(|o| o.label.clone()).collect());
        let change = self.change.clone();
        let pick = {
            let (state, names) = (state.clone(), names.clone());
            Rc::new(move |i: usize, w: &mut Window, cx: &mut App| {
                state.update(cx, |s, cx| {
                    s.open = false;
                    cx.notify()
                });
                if let (Some(f), Some(name)) = (&change, names.get(i)) {
                    f(name, w, cx)
                }
            })
        };
        let set = {
            let state = state.clone();
            move |open: bool, cursor: usize, cx: &mut App| {
                state.update(cx, |s, cx| {
                    s.open = open;
                    s.cursor = cursor;
                    s.scroll.scroll_to_item(cursor);
                    cx.notify()
                })
            }
        };
        let (typed, toggle, keys, enter) = (set.clone(), set.clone(), set.clone(), pick.clone());
        let change = self.change;
        let field = TextInput::new("field", self.label.clone(), self.value.clone())
            .placeholder(self.placeholder)
            .track_focus(&focus)
            .when_some(self.blocked.clone(), |v, why| v.disabled(why))
            .on_change(move |text, w, cx| {
                typed(true, 0, cx);
                if let Some(f) = &change {
                    f(text, w, cx)
                }
            })
            .when(self.blocked.is_none(), |v| {
                let handle = focus.clone();
                v.trailing(
                    div()
                        .id("toggle")
                        .size(px(24.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .child(
                            Icon::new(IconName::Down)
                                .small()
                                .turn(if shown { 2. } else { 0. })
                                .ink(t.secondary),
                        )
                        .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                            w.focus(&handle, cx);
                            toggle(!shown, 0, cx);
                            cx.stop_propagation()
                        }),
                )
            });
        let mut root = div()
            .id(self.id)
            .relative()
            .w_full()
            .min_w_0()
            .child(field)
            .child(measure(bounds.clone()))
            .when(shown, |v| v.key_context(overlay::owns_keys(cx)))
            .on_key_down(move |e, w, cx| {
                match (e.keystroke.key.as_str(), shown) {
                    ("down", false) => keys(true, 0, cx),
                    ("down", _) => keys(true, (cursor + 1) % count, cx),
                    ("up", true) => keys(true, (cursor + count - 1) % count, cx),
                    ("enter", true) => enter(cursor, w, cx),
                    ("escape", true) => keys(false, 0, cx),
                    _ => return,
                }
                cx.stop_propagation()
            });
        if shown {
            let trigger = bounds.get();
            let mut rows = div()
                .id("suggestions")
                .role(Role::ListBox)
                .aria_label(self.label)
                .track_scroll(&scroll)
                .w(trigger.size.width.max(px(160.)))
                .max_h(px(220.))
                .overflow_y_scroll()
                .occlude()
                .p(px(6.))
                .flex()
                .flex_col()
                .gap(px(1.))
                .on_mouse_down_out(move |e, _, cx| {
                    if !trigger.contains(&e.position) {
                        set(false, 0, cx)
                    }
                });
            for (i, item) in found.iter().enumerate() {
                let (pick, aim) = (pick.clone(), state.clone());
                let chosen = item.label == self.value;
                rows = rows.child(
                    option(i, item, i == cursor, chosen, t)
                        .on_mouse_move(move |_, _, cx| {
                            aim.update(cx, |s, cx| {
                                if s.cursor != i {
                                    s.cursor = i;
                                    cx.notify()
                                }
                            })
                        })
                        // Before the field can lose focus to the press.
                        .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                            pick(i, w, cx);
                            cx.stop_propagation()
                        }),
                );
            }
            let at = trigger.bottom_left() + gpui::point(px(0.), px(6.));
            root = root.child(sheet_of(Anchor::TopLeft, at, rows));
        }
        root
    }
}
