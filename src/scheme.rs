//! Choosing how everything looks: the colours of the garden and the typeface.
//! `Swatches` in the choices picks the accent.
use crate::{
    action::Action,
    choice::{Change, roving, turn_to},
    *,
};
use gpui::{
    AnyElement, App, Bounds, ElementId, Hsla, Pixels, Role, SharedString, Toggled, Window, canvas,
    div, fill, point, prelude::*, px, size,
};
use std::rc::Rc;

/// One of several pictures, in rows that wrap. The host draws what is in each
/// tile. Arrow keys move the choice.
#[derive(IntoElement)]
pub struct Tiles {
    id: ElementId,
    label: SharedString,
    items: Vec<(SharedString, AnyElement)>,
    selected: Option<usize>,
    width: Pixels,
    blocked: Option<SharedString>,
    change: Option<Change<usize>>,
}
impl Tiles {
    /// Every item has the name that is read out, and its picture. `selected`
    /// is None while something outside of this list is chosen.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = (impl Into<SharedString>, AnyElement)>,
        selected: Option<usize>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: items.into_iter().map(|(s, el)| (s.into(), el)).collect(),
            selected,
            width: px(142.),
            blocked: None,
            change: None,
        }
    }
    /// Of one tile, with its padding.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }
    disable_group!();
    change!(usize);
}
impl RenderOnce for Tiles {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let len = self.items.len();
        // Without a choice the first tile is where the Tab key arrives.
        let from = self.selected.unwrap_or(0);
        let handles = roving(&self.id, len, from, w, cx);
        let locked = self.blocked.is_some();
        let (focus, pick) = (handles.clone(), self.change.clone());
        let mut row = div()
            .id(self.id)
            .role(Role::RadioGroup)
            .aria_label(self.label)
            .w_full()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .on_key_down(move |e, w, cx| {
                let Some(next) = turn_to(&e.keystroke.key, from, len, |_| locked) else {
                    return;
                };
                w.focus(&focus[next], cx);
                if let Some(f) = &pick {
                    f(&next, w, cx)
                }
                cx.stop_propagation()
            });
        for (i, ((name, body), focus)) in self.items.into_iter().zip(handles).enumerate() {
            let on = self.selected == Some(i);
            let mut action = Action::new(i, name);
            action.blocked = self.blocked.clone();
            let pick = self.change.clone();
            row = row.child(
                action
                    .listen(move |_, w, cx| {
                        if let Some(f) = &pick {
                            f(&i, w, cx)
                        }
                    })
                    .base(Role::RadioButton, t)
                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                    .when(!locked, |v| v.track_focus(&focus).tab_stop(i == from))
                    .when(locked, |v| v.opacity(0.5))
                    .h_auto()
                    .w(self.width)
                    .overflow_hidden()
                    .flex_col()
                    .p(px(6.))
                    .gap(px(5.))
                    .rounded(px(10.))
                    .bg(if on { t.focus.opacity(0.10) } else { t.fill })
                    .when(on, |v| v.border_color(t.focus))
                    .when(!on && !locked, |v| v.hover(move |s| s.bg(t.fill_hover)))
                    .child(body),
            );
        }
        row
    }
}

/// Brightness of a cell in the preview, with three heads in a row.
fn glow(x: usize, y: usize) -> f32 {
    let head = |cx: f32, cy: f32, r: f32| {
        let d = (x as f32 - cx).hypot((y as f32 - cy) * 1.05) / r;
        (1. - d * d).max(0.)
    };
    head(3.2, 2.9, 4.4)
        .max(head(11.2, 0.9, 3.8) * 0.9)
        .max(head(17.4, 2.7, 4.2))
}
const COLUMNS: usize = 21;
const ROWS: usize = 5;
const PITCH: f32 = 5.6;

/// A small bed in these colours, on the lattice of the garden.
fn bed(colors: [Hsla; 5], rest: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, _, w, _| {
            let scale = w.scale_factor();
            let snap = |v: f32| (v * scale).round() / scale;
            let pitch = snap(PITCH);
            w.paint_layer(b, |w| {
                for (x, y) in (0..COLUMNS).flat_map(|x| (0..ROWS).map(move |y| (x, y))) {
                    let light = glow(x, y);
                    let along = x as f32 / (COLUMNS - 1) as f32 * 4.;
                    let i = (along as usize).min(3);
                    let color = colors[i].blend(colors[i + 1].opacity(along - i as f32));
                    let side = snap(PITCH * (0.24 + 0.62 * light.sqrt()));
                    let inset = snap((pitch - side) * 0.5);
                    let at = point(px(x as f32 * pitch + inset), px(y as f32 * pitch + inset));
                    w.paint_quad(
                        fill(
                            Bounds::new(b.origin + at, size(px(side), px(side))),
                            if light > 0.02 {
                                color.opacity(0.35 + 0.65 * light.sqrt())
                            } else {
                                rest
                            },
                        )
                        .corner_radii(px(side * 0.2)),
                    );
                }
            });
        },
    )
    .w(px(COLUMNS as f32 * PITCH))
    .h(px(ROWS as f32 * PITCH))
}

/// Picks the colours of the garden. Each tile shows a small bed of its own.
#[derive(IntoElement)]
pub struct Blooms {
    id: ElementId,
    label: SharedString,
    items: Vec<(Bloom, SharedString)>,
    current: Bloom,
    blocked: Option<SharedString>,
    change: Option<Change<Bloom>>,
}
impl Blooms {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = (Bloom, impl Into<SharedString>)>,
        current: Bloom,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: items.into_iter().map(|(b, s)| (b, s.into())).collect(),
            current,
            blocked: None,
            change: None,
        }
    }
    disable_group!();
    change!(Bloom);
}
impl RenderOnce for Blooms {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let tiles = self
            .items
            .iter()
            .map(|(bloom, name)| {
                let body = div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(5.))
                    .child(bed(bloom.colors(t.mode), t.text.opacity(0.12)))
                    .child(div().text_size(CAPTION).child(name.clone()));
                (name.clone(), body.into_any_element())
            })
            .collect::<Vec<_>>();
        let selected = self.items.iter().position(|(b, _)| *b == self.current);
        let mut pick = Tiles::new(self.id, self.label, tiles, selected);
        pick.blocked = self.blocked;
        pick.change = self
            .change
            .map(|f| -> Change<usize> { Rc::new(move |i, w, cx| f(&self.items[*i].0, w, cx)) });
        pick
    }
}

/// Picks the typeface. Each tile is set in its own.
#[derive(IntoElement)]
pub struct Faces {
    id: ElementId,
    label: SharedString,
    items: Vec<(Face, SharedString)>,
    sample: SharedString,
    current: Face,
    blocked: Option<SharedString>,
    change: Option<Change<Face>>,
}
impl Faces {
    /// `sample` is a short word that shows what sets the faces apart.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = (Face, impl Into<SharedString>)>,
        sample: impl Into<SharedString>,
        current: Face,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: items.into_iter().map(|(f, s)| (f, s.into())).collect(),
            sample: sample.into(),
            current,
            blocked: None,
            change: None,
        }
    }
    disable_group!();
    change!(Face);
}
impl RenderOnce for Faces {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let tiles = self
            .items
            .iter()
            .map(|(face, name)| {
                let body = div()
                    .font(face.font())
                    .w_full()
                    .px(px(4.))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(20.))
                            .line_height(px(28.))
                            .truncate()
                            .child(self.sample.clone()),
                    )
                    .child(
                        div()
                            .text_size(CAPTION)
                            .line_height(px(17.))
                            .text_color(t.secondary)
                            .truncate()
                            .child(name.clone()),
                    );
                (name.clone(), body.into_any_element())
            })
            .collect::<Vec<_>>();
        let selected = self.items.iter().position(|(f, _)| *f == self.current);
        let mut pick = Tiles::new(self.id, self.label, tiles, selected);
        pick.blocked = self.blocked;
        pick.change = self
            .change
            .map(|f| -> Change<usize> { Rc::new(move |i, w, cx| f(&self.items[*i].0, w, cx)) });
        pick
    }
}
