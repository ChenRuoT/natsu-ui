//! Many things of one kind: lists, trees and tables.
use crate::{choice::Change, scroll, *};
use gpui::{
    AnyElement, App, ElementId, FocusHandle, FontWeight, ListSizingBehavior, Pixels, Role,
    ScrollStrategy, SharedString, UniformListScrollHandle, Window, div, prelude::*, px,
    uniform_list,
};
use std::{ops::Range, rc::Rc};

/// What a scrolling collection keeps between frames.
#[derive(Clone)]
struct View {
    focus: FocusHandle,
    list: UniformListScrollHandle,
    bar: Rc<scroll::State>,
}
fn view(id: &ElementId, w: &mut Window, cx: &mut App) -> View {
    w.use_keyed_state((id.clone(), "view"), cx, |_, cx| {
        let list = UniformListScrollHandle::new();
        let bar = scroll::State::on(list.0.borrow().base_handle.clone());
        View {
            focus: cx.focus_handle(),
            list,
            bar,
        }
    })
    .read(cx)
    .clone()
}
impl View {
    /// Rows of equal height, of which only those in sight are built. The list
    /// grows with its content up to `rows`, then scrolls.
    fn rows<R: IntoElement>(
        &self,
        label: SharedString,
        count: usize,
        height: Pixels,
        rows: usize,
        t: Theme,
        build: impl Fn(Range<usize>, &mut Window, &mut App) -> Vec<R> + 'static,
    ) -> impl IntoElement {
        div()
            .relative()
            .w_full()
            .child(
                uniform_list("rows", count, build)
                    .with_sizing_behavior(ListSizingBehavior::Infer)
                    .track_scroll(&self.list)
                    .w_full()
                    .h(height * count.min(rows)),
            )
            .when(count > rows, |v| {
                v.child(scroll::bar(&label, self.bar.clone(), t).right(px(-10.)))
            })
    }
    fn show(&self, row: usize) {
        self.list.scroll_to_item(row, ScrollStrategy::Nearest)
    }
}
/// Where a key leads in a column of rows.
fn along(key: &str, at: Option<usize>, len: usize, page: usize) -> Option<usize> {
    let last = len.checked_sub(1)?;
    Some(match (key, at) {
        ("up", Some(i)) => i.saturating_sub(1),
        ("down", Some(i)) => (i + 1).min(last),
        ("pageup", Some(i)) => i.saturating_sub(page),
        ("pagedown", Some(i)) => (i + page).min(last),
        ("up" | "end", _) => last,
        ("down" | "home", _) => 0,
        _ => return None,
    })
}
/// The ground of a selected row: the accent while the list has the focus,
/// neutral when it does not.
fn chosen(focused: bool, t: Theme) -> gpui::Hsla {
    if focused {
        t.focus.opacity(0.13)
    } else {
        t.fill_hover
    }
}

/// One entry of a [`ListBox`]. Plain text converts into it.
#[derive(Clone, Default)]
pub struct ListItem {
    title: SharedString,
    detail: Option<SharedString>,
    note: Option<SharedString>,
    icon: Option<IconName>,
    avatar: Option<Avatar>,
    badge: Option<(SharedString, Tone)>,
}
impl ListItem {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            ..Default::default()
        }
    }
    /// A second line.
    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
        self.detail = Some(text.into());
        self
    }
    /// A few words at the far end, e.g. a time.
    pub fn note(mut self, text: impl Into<SharedString>) -> Self {
        self.note = Some(text.into());
        self
    }
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn avatar(mut self, avatar: Avatar) -> Self {
        self.avatar = Some(avatar);
        self
    }
    pub fn badge(mut self, text: impl Into<SharedString>, tone: Tone) -> Self {
        self.badge = Some((text.into(), tone));
        self
    }
}
impl From<&'static str> for ListItem {
    fn from(title: &'static str) -> Self {
        Self::new(title)
    }
}
impl From<SharedString> for ListItem {
    fn from(title: SharedString) -> Self {
        Self::new(title)
    }
}

/// Entries to pick from, one under the other. Long lists stay quick.
#[derive(IntoElement)]
pub struct ListBox {
    id: ElementId,
    label: SharedString,
    items: Rc<Vec<ListItem>>,
    selected: Option<usize>,
    rows: usize,
    change: Option<Change<usize>>,
    open: Option<Change<usize>>,
}
impl ListBox {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<ListItem>>,
        selected: Option<usize>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: Rc::new(items.into_iter().map(Into::into).collect()),
            selected,
            rows: 8,
            change: None,
            open: None,
        }
    }
    /// How many rows to show before it scrolls.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }
    /// Enter or a double click on an entry.
    pub fn on_open(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.open = Some(Rc::new(f));
        self
    }
    change!(usize);
}
impl RenderOnce for ListBox {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let len = self.items.len();
        let sel = self.selected.filter(|i| *i < len);
        let view = view(&self.id, w, cx);
        let focused = view.focus.is_focused(w);
        let tall = self.items.iter().any(|i| i.detail.is_some());
        let height = px(if tall { 48. } else { 32. });
        let (keys, rows) = (view.clone(), self.rows);
        let (change, open) = (self.change.clone(), self.open.clone());
        let (items, pick, enter) = (self.items, self.change, self.open);
        let focus = view.focus.clone();
        let body = view.rows(
            self.label.clone(),
            len,
            height,
            rows,
            t,
            move |range, _, _| {
                range
                    .map(|i| {
                        let item = &items[i];
                        let on = sel == Some(i);
                        let (f, g, focus) = (pick.clone(), enter.clone(), focus.clone());
                        div()
                            .id(i)
                            .role(Role::ListBoxOption)
                            .aria_label(item.title.clone())
                            .when_some(item.detail.clone(), |v, d| v.aria_description(d))
                            .aria_selected(on)
                            .aria_position_in_set(i + 1)
                            .aria_size_of_set(len)
                            .debug_selector(|| item.title.to_string())
                            .w_full()
                            .h(height)
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .px(px(10.))
                            .rounded(px(8.))
                            .cursor_pointer()
                            .when(on, |v| v.bg(chosen(focused, t)).aria_active_descendant())
                            .when(!on, |v| v.hover(move |s| s.bg(t.fill)))
                            .on_click(move |e, w, cx| {
                                w.focus(&focus, cx);
                                if let Some(f) = &f {
                                    f(&i, w, cx)
                                }
                                if e.click_count() == 2
                                    && let Some(g) = &g
                                {
                                    g(&i, w, cx)
                                }
                            })
                            .when_some(item.avatar.clone(), |v, avatar| v.child(avatar))
                            .when_some(item.icon, |v, icon| {
                                v.child(Icon::new(icon).ink(if on { t.focus } else { t.secondary }))
                            })
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .truncate()
                                            .line_height(px(19.))
                                            .when(tall, |v| v.font_weight(FontWeight::MEDIUM))
                                            .child(item.title.clone()),
                                    )
                                    .when_some(item.detail.clone(), |v, text| {
                                        v.child(
                                            div()
                                                .truncate()
                                                .text_size(CAPTION)
                                                .line_height(px(17.))
                                                .text_color(t.secondary)
                                                .child(text),
                                        )
                                    }),
                            )
                            .when_some(item.badge.clone(), |v, (text, tone)| {
                                v.child(Badge::new(text).tone(tone))
                            })
                            .when_some(item.note.clone(), |v, text| {
                                v.child(
                                    div()
                                        .flex_none()
                                        .text_size(CAPTION)
                                        .text_color(t.secondary)
                                        .child(text),
                                )
                            })
                    })
                    .collect()
            },
        );
        div()
            .id(self.id)
            .role(Role::ListBox)
            .aria_label(self.label)
            .track_focus(&view.focus)
            .tab_index(0)
            .w_full()
            .flex_none()
            .rounded(px(10.))
            .border_2()
            .border_color(gpui::transparent_black())
            .focus_visible(move |s| s.border_color(t.focus))
            .text_size(BODY)
            .text_color(t.text)
            .on_key_down(move |e, w, cx| {
                let key = e.keystroke.key.as_str();
                if key == "enter"
                    && let (Some(i), Some(f)) = (sel, &open)
                {
                    f(&i, w, cx);
                    cx.stop_propagation();
                    return;
                }
                let Some(to) = along(key, sel, len, rows) else {
                    return;
                };
                keys.show(to);
                if let Some(f) = &change {
                    f(&to, w, cx)
                }
                cx.stop_propagation()
            })
            .child(body)
    }
}

/// A branch or a leaf. `key` has to be unique in the whole tree.
#[derive(Clone, Default)]
pub struct TreeItem {
    key: SharedString,
    label: SharedString,
    icon: Option<IconName>,
    note: Option<SharedString>,
    children: Vec<TreeItem>,
    branch: bool,
}
impl TreeItem {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            ..Default::default()
        }
    }
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn note(mut self, text: impl Into<SharedString>) -> Self {
        self.note = Some(text.into());
        self
    }
    /// Makes this a branch, even without anything in it yet.
    pub fn children(mut self, items: impl IntoIterator<Item = TreeItem>) -> Self {
        self.children = items.into_iter().collect();
        self.branch = true;
        self
    }
}
struct Twig {
    item: TreeItem,
    level: usize,
    parent: Option<usize>,
    open: bool,
}
/// The rows in sight, from top to bottom.
fn unfold(
    items: Vec<TreeItem>,
    level: usize,
    parent: Option<usize>,
    open: &[SharedString],
    into: &mut Vec<Twig>,
) {
    for mut item in items {
        let children = std::mem::take(&mut item.children);
        let shown = item.branch && open.contains(&item.key);
        let at = into.len();
        into.push(Twig {
            item,
            level,
            parent,
            open: shown,
        });
        if shown {
            unfold(children, level + 1, Some(at), open, into)
        }
    }
}

/// Things inside things. The host holds which branches are open.
#[derive(IntoElement)]
pub struct Tree {
    id: ElementId,
    label: SharedString,
    twigs: Vec<Twig>,
    selected: Option<SharedString>,
    rows: usize,
    toggle: Option<Change<SharedString>>,
    change: Option<Change<SharedString>>,
}
impl Tree {
    /// `open` holds the keys of open branches.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = TreeItem>,
        open: &[SharedString],
        selected: Option<SharedString>,
    ) -> Self {
        let mut twigs = vec![];
        unfold(items.into_iter().collect(), 0, None, open, &mut twigs);
        Self {
            id: id.into(),
            label: label.into(),
            twigs,
            selected,
            rows: 10,
            toggle: None,
            change: None,
        }
    }
    /// How many rows to show before it scrolls.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }
    /// Called with the key of a branch to open or close.
    pub fn on_toggle(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.toggle = Some(Rc::new(f));
        self
    }
    change!(SharedString);
}
impl RenderOnce for Tree {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        const ROW: Pixels = px(28.);
        let t = cx.theme();
        let twigs = Rc::new(self.twigs);
        let len = twigs.len();
        let sel = self
            .selected
            .and_then(|key| twigs.iter().position(|v| v.item.key == key));
        let view = view(&self.id, w, cx);
        let focused = view.focus.is_focused(w);
        let (keys, rows, all) = (view.clone(), self.rows, twigs.clone());
        let (change, toggle) = (self.change.clone(), self.toggle.clone());
        let (pick, fold, focus) = (self.change, self.toggle, view.focus.clone());
        let body = view.rows(self.label.clone(), len, ROW, rows, t, move |range, _, _| {
            range
                .map(|i| {
                    let twig = &twigs[i];
                    let (item, open) = (&twig.item, twig.open);
                    let on = sel == Some(i);
                    let (f, g, focus) = (pick.clone(), fold.clone(), focus.clone());
                    let key = item.key.clone();
                    let branch = item.branch;
                    div()
                        .id(item.key.clone())
                        .role(Role::TreeItem)
                        .aria_label(item.label.clone())
                        .aria_level(twig.level + 1)
                        .aria_selected(on)
                        .when(branch, |v| v.aria_expanded(open))
                        .debug_selector(|| item.label.to_string())
                        .w_full()
                        .h(ROW)
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .pl(px(6. + 16. * twig.level as f32))
                        .pr(px(10.))
                        .rounded(px(7.))
                        .cursor_pointer()
                        .when(on, |v| v.bg(chosen(focused, t)).aria_active_descendant())
                        .when(!on, |v| v.hover(move |s| s.bg(t.fill)))
                        .on_click(move |_, w, cx| {
                            w.focus(&focus, cx);
                            if let Some(f) = &f {
                                f(&key, w, cx)
                            }
                            if branch && let Some(g) = &g {
                                g(&key, w, cx)
                            }
                        })
                        .child(div().flex_none().size(px(14.)).when(branch, |v| {
                            v.child(
                                Icon::new(IconName::Down)
                                    .small()
                                    .turn(if open { 0. } else { -1. })
                                    .ink(t.secondary),
                            )
                        }))
                        .when_some(item.icon, |v, icon| {
                            v.child(Icon::new(icon).ink(if on { t.focus } else { t.secondary }))
                        })
                        .child(div().flex_1().truncate().child(item.label.clone()))
                        .when_some(item.note.clone(), |v, text| {
                            v.child(
                                div()
                                    .flex_none()
                                    .text_size(CAPTION)
                                    .text_color(t.secondary)
                                    .child(text),
                            )
                        })
                })
                .collect()
        });
        div()
            .id(self.id)
            .role(Role::Tree)
            .aria_label(self.label)
            .track_focus(&view.focus)
            .tab_index(0)
            .w_full()
            .flex_none()
            .rounded(px(9.))
            .border_2()
            .border_color(gpui::transparent_black())
            .focus_visible(move |s| s.border_color(t.focus))
            .text_size(BODY)
            .text_color(t.text)
            .on_key_down(move |e, w, cx| {
                let key = e.keystroke.key.as_str();
                let now = sel.map(|i| (i, &all[i]));
                let fold = |i: usize, w: &mut Window, cx: &mut App| {
                    if let Some(f) = &toggle {
                        f(&all[i].item.key, w, cx)
                    }
                };
                let to = match (key, now) {
                    ("right", Some((i, v))) if v.item.branch && !v.open => {
                        fold(i, w, cx);
                        None
                    }
                    ("right", Some((i, _))) => {
                        (i + 1 < len && all[i + 1].parent == Some(i)).then_some(i + 1)
                    }
                    ("left", Some((i, v))) if v.open => {
                        fold(i, w, cx);
                        None
                    }
                    ("left", Some((_, v))) => v.parent,
                    ("enter" | "space", Some((i, v))) if v.item.branch => {
                        fold(i, w, cx);
                        None
                    }
                    _ => match along(key, sel, len, rows) {
                        None => return,
                        to => to,
                    },
                };
                if let Some(to) = to {
                    keys.show(to);
                    if let Some(f) = &change {
                        f(&all[to].item.key, w, cx)
                    }
                }
                cx.stop_propagation()
            })
            .child(body)
    }
}

/// A column of a [`Table`]. Without a width it shares what is left.
#[derive(Clone, Default)]
pub struct Column {
    label: SharedString,
    width: Option<Pixels>,
    right: bool,
    sorts: bool,
}
impl Column {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            ..Default::default()
        }
    }
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }
    /// For numbers, so their digits line up.
    pub fn right(mut self) -> Self {
        self.right = true;
        self
    }
    pub fn sortable(mut self) -> Self {
        self.sorts = true;
        self
    }
}
impl From<&'static str> for Column {
    fn from(label: &'static str) -> Self {
        Self::new(label)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortOrder {
    Ascending,
    Descending,
}
impl SortOrder {
    pub fn reversed(self) -> Self {
        match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        }
    }
}

type CellOf = Rc<dyn Fn(usize, usize, &mut Window, &mut App) -> AnyElement>;
/// Rows and columns. Cells are asked for only when they come into sight, and
/// the host sorts its own data.
#[derive(IntoElement)]
pub struct Table {
    id: ElementId,
    label: SharedString,
    columns: Rc<Vec<Column>>,
    count: usize,
    cell: CellOf,
    selected: Option<usize>,
    sorted: Option<(usize, SortOrder)>,
    rows: usize,
    empty: SharedString,
    change: Option<Change<usize>>,
    sort: Option<Change<usize>>,
    open: Option<Change<usize>>,
}
impl Table {
    /// `cell` builds the content for a row and a column.
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        columns: impl IntoIterator<Item = impl Into<Column>>,
        count: usize,
        cell: impl Fn(usize, usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            columns: Rc::new(columns.into_iter().map(Into::into).collect()),
            count,
            cell: Rc::new(move |r, c, w, cx| cell(r, c, w, cx).into_any_element()),
            selected: None,
            sorted: None,
            rows: 10,
            empty: "".into(),
            change: None,
            sort: None,
            open: None,
        }
    }
    pub fn selected(mut self, row: Option<usize>) -> Self {
        self.selected = row;
        self
    }
    /// Mark the column the rows are sorted by.
    pub fn sorted(mut self, by: Option<(usize, SortOrder)>) -> Self {
        self.sorted = by;
        self
    }
    /// How many rows to show before it scrolls.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }
    /// What to say when there are no rows.
    pub fn empty(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = text.into();
        self
    }
    /// Called with the column whose heading was pressed.
    pub fn on_sort(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.sort = Some(Rc::new(f));
        self
    }
    /// Enter or a double click on a row.
    pub fn on_open(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.open = Some(Rc::new(f));
        self
    }
    change!(usize);
}
fn slot(column: &Column) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .map(|v| match column.width {
            Some(width) => v.w(width).flex_none(),
            None => v.flex_1(),
        })
        .when(column.right, |v| v.justify_end())
}
impl RenderOnce for Table {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        const ROW: Pixels = px(34.);
        let t = cx.theme();
        let len = self.count;
        let sel = self.selected.filter(|i| *i < len);
        let view = view(&self.id, w, cx);
        let focused = view.focus.is_focused(w);
        let mut head = div()
            .id("head")
            .role(Role::Row)
            .w_full()
            .h(px(30.))
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(10.))
            .border_b_1()
            .border_color(t.stroke)
            .text_size(CAPTION)
            .font_weight(FontWeight::MEDIUM)
            .text_color(t.secondary);
        for (i, column) in self.columns.iter().enumerate() {
            let by = self.sorted.filter(|(c, _)| *c == i).map(|(_, o)| o);
            let f = self.sort.clone();
            let name = column.label.clone();
            let mark = by.map(|order| {
                let up = order == SortOrder::Ascending;
                Icon::new(if up { IconName::Up } else { IconName::Down })
                    .small()
                    .ink(t.focus)
            });
            head = head.child(if column.sorts {
                slot(column)
                    .child(
                        action::Action::new(i, name.clone())
                            .listen(move |_, w, cx| {
                                if let Some(f) = &f {
                                    f(&i, w, cx)
                                }
                            })
                            .base(Role::ColumnHeader, t)
                            .h(px(24.))
                            .mx(px(-6.))
                            .px(px(4.))
                            .gap(px(3.))
                            .text_size(CAPTION)
                            .text_color(if by.is_some() { t.text } else { t.secondary })
                            .hover(move |s| s.bg(t.fill))
                            // Digits stay under the end of their heading.
                            .when(column.right, |v| v.flex_row_reverse())
                            .child(name)
                            .children(mark),
                    )
                    .into_any_element()
            } else {
                slot(column)
                    .id(i)
                    .role(Role::ColumnHeader)
                    .aria_label(name.clone())
                    .child(name)
                    .into_any_element()
            });
        }
        let (keys, rows) = (view.clone(), self.rows);
        let (change, open) = (self.change.clone(), self.open.clone());
        let (pick, enter, focus) = (self.change, self.open, view.focus.clone());
        let (columns, cell) = (self.columns.clone(), self.cell);
        let body = view.rows(
            self.label.clone(),
            len,
            ROW,
            rows,
            t,
            move |range, w, cx| {
                range
                    .map(|r| {
                        let on = sel == Some(r);
                        let (f, g, focus) = (pick.clone(), enter.clone(), focus.clone());
                        let picks = f.is_some() || g.is_some();
                        let mut row = div()
                            .id(r)
                            .role(Role::Row)
                            .aria_row_index(r + 1)
                            .aria_selected(on)
                            .debug_selector(|| format!("row-{r}"))
                            .w_full()
                            .h(ROW)
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .px(px(10.))
                            .rounded(px(7.))
                            .when(on, |v| v.bg(chosen(focused, t)).aria_active_descendant())
                            .when(picks, |v| {
                                v.cursor_pointer()
                                    .when(!on, |v| v.hover(move |s| s.bg(t.fill)))
                                    .on_click(move |e, w, cx| {
                                        w.focus(&focus, cx);
                                        if let Some(f) = &f {
                                            f(&r, w, cx)
                                        }
                                        if e.click_count() == 2
                                            && let Some(g) = &g
                                        {
                                            g(&r, w, cx)
                                        }
                                    })
                            });
                        for (c, column) in columns.iter().enumerate() {
                            row = row.child(
                                slot(column).id(c).role(Role::Cell).child(cell(r, c, w, cx)),
                            );
                        }
                        row
                    })
                    .collect()
            },
        );
        div()
            .id(self.id)
            .role(Role::Table)
            .aria_label(self.label)
            .aria_row_count(len)
            .aria_column_count(self.columns.len())
            .track_focus(&view.focus)
            .tab_index(0)
            .w_full()
            .flex_none()
            .flex()
            .flex_col()
            .rounded(px(9.))
            .border_2()
            .border_color(gpui::transparent_black())
            .focus_visible(move |s| s.border_color(t.focus))
            .text_size(CONTROL)
            .text_color(t.text)
            .on_key_down(move |e, w, cx| {
                let key = e.keystroke.key.as_str();
                if key == "enter"
                    && let (Some(i), Some(f)) = (sel, &open)
                {
                    f(&i, w, cx);
                    cx.stop_propagation();
                    return;
                }
                let Some(to) = along(key, sel, len, rows) else {
                    return;
                };
                keys.show(to);
                if let Some(f) = &change {
                    f(&to, w, cx)
                }
                cx.stop_propagation()
            })
            .child(head)
            .child(if len == 0 {
                div()
                    .py(px(26.))
                    .text_center()
                    .text_color(t.secondary)
                    .child(self.empty)
                    .into_any_element()
            } else {
                div().pt(px(4.)).child(body).into_any_element()
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_tree_shows_open_branches_only() {
        let items = || {
            vec![
                TreeItem::new("a", "A").children([
                    TreeItem::new("a/b", "B").children([TreeItem::new("a/b/c", "C")]),
                    TreeItem::new("a/d", "D"),
                ]),
                TreeItem::new("e", "E").children([]),
            ]
        };
        let rows = |open: &[&'static str]| {
            let open: Vec<SharedString> = open.iter().map(|v| (*v).into()).collect();
            let mut out = vec![];
            unfold(items(), 0, None, &open, &mut out);
            out.iter()
                .map(|v| (v.item.key.to_string(), v.level, v.parent))
                .collect::<Vec<_>>()
        };
        assert_eq!(rows(&["a/b"]).len(), 2);
        assert_eq!(
            rows(&["a", "a/b", "e"]),
            [
                ("a".into(), 0, None),
                ("a/b".into(), 1, Some(0)),
                ("a/b/c".into(), 2, Some(1)),
                ("a/d".into(), 1, Some(0)),
                ("e".into(), 0, None),
            ]
        );
    }
    #[test]
    fn keys_walk_a_column() {
        assert_eq!(along("down", None, 5, 3), Some(0));
        assert_eq!(along("down", Some(4), 5, 3), Some(4));
        assert_eq!(along("pageup", Some(4), 5, 3), Some(1));
        assert_eq!(along("end", Some(0), 5, 3), Some(4));
        assert_eq!(along("down", None, 0, 3), None);
        assert_eq!(along("x", Some(0), 5, 3), None);
    }
}
