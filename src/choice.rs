use crate::{action::Action, *};
use gpui::{
    App, Bounds, ElementId, Pixels, Role, SharedString, Toggled, Window, canvas, div, fill,
    prelude::*, px,
};
use std::{cell::RefCell, rc::Rc, time::Instant};

pub(crate) type Change<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;
macro_rules! change {
    ($t:ty) => {
        pub fn on_change(
            mut self,
            callback: impl Fn(&$t, &mut Window, &mut App) + 'static,
        ) -> Self {
            self.change = Some(Rc::new(callback));
            self
        }
    };
}
macro_rules! lock {
    () => {
        pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
            self.action.blocked = Some(reason.into());
            self
        }
    };
}
macro_rules! disable_group {
    () => {
        pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
            self.blocked = Some(reason.into());
            self
        }
    };
}
/// Leaves at once and settles gently, without overshoot.
pub(crate) fn ease(at: Instant, seconds: f32) -> f32 {
    let p = (at.elapsed().as_secs_f32() / seconds).min(1.);
    1. - (1. - p).powi(3)
}
pub(crate) struct Travel {
    start: f32,
    pub target: f32,
    at: Instant,
}
impl Travel {
    /// Resting at a position.
    pub fn at(target: f32) -> Self {
        Self {
            start: target,
            target,
            at: Instant::now(),
        }
    }
    pub fn position(&mut self, target: f32, still: bool) -> f32 {
        let x = self.start + (self.target - self.start) * ease(self.at, 0.22);
        if target != self.target || still {
            self.start = if still { target } else { x };
            self.target = target;
            self.at = Instant::now();
        }
        if still { target } else { x }
    }
}

/// A value on its way to `target`. It starts in place on the first render, and
/// asks for frames only while it moves.
pub(crate) fn glide(id: impl Into<ElementId>, target: f32, w: &mut Window, cx: &mut App) -> f32 {
    let still = cx.reduce_motion();
    let travel = w.use_keyed_state(id, cx, |_, _| Travel {
        start: target,
        target,
        at: Instant::now(),
    });
    let at = travel.update(cx, |s, _| s.position(target, still));
    if (at - target).abs() > 0.001 {
        w.request_animation_frame();
        at
    } else {
        target
    }
}
/// From 0 to 1 after `value` changes. What is there at first has arrived.
pub(crate) fn arrival(
    id: impl Into<ElementId>,
    value: usize,
    seconds: f32,
    w: &mut Window,
    cx: &mut App,
) -> f32 {
    let still = cx.reduce_motion();
    let state = w.use_keyed_state(id, cx, |_, _| (value, None::<Instant>));
    let p = state.update(cx, |s, _| {
        if s.0 != value {
            *s = (value, (!still).then(Instant::now));
        }
        s.1.map_or(1., |at| ease(at, seconds))
    });
    if p < 1. {
        w.request_animation_frame();
    }
    p
}
/// One focus handle per option. Only the selected one is a tab stop.
pub(crate) fn roving(
    id: &ElementId,
    len: usize,
    selected: usize,
    w: &mut Window,
    cx: &mut App,
) -> Vec<gpui::FocusHandle> {
    (0..len)
        .map(|i| {
            let id = (id.clone(), format!("segment-{i}"));
            w.use_keyed_state(id, cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone()
                .tab_index(0)
                .tab_stop(i == selected)
        })
        .collect()
}
/// Where a key leads in a ring of options, skipping what is locked.
pub(crate) fn turn_to(
    key: &str,
    from: usize,
    len: usize,
    locked: impl Fn(usize) -> bool,
) -> Option<usize> {
    let ahead = |by: usize| (1..=len).map(move |n| (from + by * n) % len);
    match key {
        _ if len == 0 => None,
        "left" | "up" => ahead(len - 1).find(|i| !locked(*i)),
        "right" | "down" => ahead(1).find(|i| !locked(*i)),
        "home" => (0..len).find(|i| !locked(*i)),
        "end" => (0..len).rfind(|i| !locked(*i)),
        _ => None,
    }
}

#[derive(IntoElement)]
pub struct Switch {
    action: Action,
    on: bool,
    change: Option<Change<bool>>,
}
impl Switch {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Self {
        Self {
            action: Action::new(id, label),
            on,
            change: None,
        }
    }
    lock!();
    change!(bool);
}
impl RenderOnce for Switch {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let yes = self.on;
        let target = if yes { 1. } else { 0. };
        let locked = self.action.blocked.is_some();
        let still = cx.reduce_motion() || locked;
        let travel = w.use_keyed_state((self.action.id.clone(), "knob"), cx, |_, _| Travel {
            start: target,
            target,
            at: Instant::now(),
        });
        let p = travel.update(cx, |s, _| s.position(target, still));
        if (p - target).abs() > 0.001 {
            w.request_animation_frame();
        }
        let width = 16. + 20. * p * (1. - p);
        let mut track = t.rail.blend(t.active.opacity(p));
        track.a = t.rail.a + (1. - t.rail.a) * p;
        let moving = p > 0.001 && p < 0.999;
        let glass = material::Glass::lens(t.thumb, 0.62, px(8.), t);
        let kind = if moving {
            Material::Liquid.effective(cx)
        } else {
            Material::Solid
        };
        let thumb: gpui::Hsla = gpui::rgb(0xffffff).into();
        let knob = div()
            .absolute()
            .top(px(2.))
            .left(px(10. + 14. * p - width / 2.))
            .w(px(width))
            .h(px(16.))
            .child(
                canvas(
                    |_, _, _| {},
                    move |b, _, w, _| {
                        material::Glass {
                            tint: thumb.blend(t.thumb.opacity(p)),
                            ..glass
                        }
                        .paint(kind, b, w)
                    },
                )
                .size_full(),
            );
        let control = self
            .action
            .listen(move |_, w, cx| {
                if let Some(f) = &self.change {
                    f(&!yes, w, cx)
                }
            })
            .base(Role::Switch, t)
            .aria_toggled(if yes { Toggled::True } else { Toggled::False })
            // The focus ring needs room. It hangs outside the column edge.
            .absolute()
            .left(px(-4.))
            .top_0()
            .w(px(42.))
            .rounded(px(12.))
            .when(locked, |v| v.opacity(0.45))
            .child(
                div()
                    .relative()
                    .rounded(px(10.))
                    .bg(track)
                    .w(px(34.))
                    .h(px(20.))
                    .child(knob),
            );
        div()
            .relative()
            .flex_none()
            .w(px(34.))
            .h(HEIGHT)
            .child(control)
    }
}

#[derive(IntoElement)]
pub struct Checkbox {
    action: Action,
    state: Toggled,
    change: Option<Change<bool>>,
}
impl Checkbox {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, checked: bool) -> Self {
        Self {
            action: Action::new(id, label),
            state: if checked {
                Toggled::True
            } else {
                Toggled::False
            },
            change: None,
        }
    }
    pub fn mixed(mut self) -> Self {
        self.state = Toggled::Mixed;
        self
    }
    lock!();
    change!(bool);
}
impl RenderOnce for Checkbox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let state = self.state;
        let name = self.action.name.clone();
        let disabled = self.action.blocked.is_some();
        self.action
            .listen(move |_, w, cx| {
                if let Some(f) = &self.change {
                    f(&(state != Toggled::True), w, cx)
                }
            })
            .base(Role::CheckBox, t)
            .aria_toggled(state)
            .self_start()
            .justify_start()
            .gap(px(8.))
            .px(px(4.))
            .mx(px(-6.))
            .text_size(BODY)
            .when(disabled, |el| el.opacity(0.52))
            .when(!disabled, |el| el.hover(move |s| s.bg(t.fill)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(16.))
                    .rounded(px(5.))
                    .border_1()
                    .border_color(t.secondary.opacity(0.75))
                    .when(state != Toggled::False, |b| {
                        b.bg(t.focus).border_color(t.focus).child(
                            Icon::new(if state == Toggled::Mixed {
                                IconName::Minus
                            } else {
                                IconName::Check
                            })
                            .small()
                            .ink(readable(t.focus)),
                        )
                    }),
            )
            .child(name)
    }
}

/// Where the raised piece of a segmented control is, relative to the control.
#[derive(Default)]
pub(crate) struct Slide {
    pub cells: Vec<Bounds<Pixels>>,
    selected: Option<usize>,
    from: Bounds<Pixels>,
    shown: Bounds<Pixels>,
    since: Option<Instant>,
    /// The last frame in which it followed a pointer.
    tick: Option<Instant>,
}
impl Slide {
    /// The piece to draw now, and whether it is still on its way.
    pub fn step(&mut self, host: Bounds<Pixels>, to: usize, still: bool) -> (Bounds<Pixels>, bool) {
        self.tick = None;
        let mut target = self.cells.get(to).copied().unwrap_or_default();
        target.origin -= host.origin;
        if self.selected != Some(to) {
            self.since = (self.selected.is_some() && !still).then(Instant::now);
            self.from = self.shown;
            self.selected = Some(to);
        }
        let p = self.since.map_or(1., |at| ease(at, 0.26));
        if p >= 1. {
            self.since = None;
        }
        let mix = |a: Pixels, b: Pixels| a + (b - a) * p;
        self.shown = Bounds {
            origin: gpui::point(
                mix(self.from.origin.x, target.origin.x),
                mix(self.from.origin.y, target.origin.y),
            ),
            size: gpui::size(
                mix(self.from.size.width, target.size.width),
                mix(self.from.size.height, target.size.height),
            ),
        };
        let mut piece = self.shown;
        piece.origin += host.origin;
        (piece, p < 1.)
    }
    /// The piece while it is held: it closes in on the pointer at `x`. The next
    /// [`Self::step`] leaves from wherever it got to.
    pub fn follow(
        &mut self,
        host: Bounds<Pixels>,
        x: Pixels,
        still: bool,
    ) -> (Bounds<Pixels>, bool) {
        let half = self.shown.size.width / 2.;
        let edge = self
            .cells
            .first()
            .map_or(px(0.), |c| c.left() - host.left());
        let goal = (x - host.left()).clamp(edge + half, host.size.width - edge - half) - half;
        let past = self
            .tick
            .replace(Instant::now())
            .map_or(0.008, |at| at.elapsed().as_secs_f32());
        let left = goal - self.shown.origin.x;
        let near = still || left.abs() < px(0.3);
        self.shown.origin.x += if near {
            left
        } else {
            left * (1. - (-past / 0.045).exp())
        };
        // No option is chosen for now, so settling into any of them glides.
        (self.selected, self.since) = (Some(usize::MAX), None);
        let mut piece = self.shown;
        piece.origin += host.origin;
        (piece, !near)
    }
}

pub(crate) type Slides = Rc<RefCell<Slide>>;
pub(crate) fn slides(id: &ElementId, len: usize, w: &mut Window, cx: &mut App) -> Slides {
    let slide = w
        .use_keyed_state((id.clone(), "slide"), cx, |_, _| Slides::default())
        .read(cx)
        .clone();
    slide.borrow_mut().cells.resize(len, Default::default());
    slide
}
/// Reports where option `i` was laid out. Place it inside a relative parent.
pub(crate) fn cell(slide: &Slides, i: usize, grow: f32) -> impl IntoElement {
    let slide = slide.clone();
    canvas(
        move |b, _, _| {
            if let Some(cell) = slide.borrow_mut().cells.get_mut(i) {
                *cell = b.dilate(px(grow));
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
    .size_full()
}

#[derive(IntoElement)]
pub struct Segmented {
    id: ElementId,
    label: SharedString,
    options: Vec<SharedString>,
    selected: usize,
    change: Option<Change<usize>>,
    blocked: Option<SharedString>,
}
impl Segmented {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        options: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            options: options.into_iter().map(Into::into).collect(),
            selected,
            blocked: None,
            change: None,
        }
    }
    disable_group!();
    change!(usize);
}
impl RenderOnce for Segmented {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let locked = self.blocked.is_some();
        let t = cx.theme();
        let len = self.options.len();
        let sel = self.selected.min(len.saturating_sub(1));
        let handles = roving(&self.id, len, sel, w, cx);
        let focus = handles.clone();
        let change = self.change.clone();
        let slide = slides(&self.id, len, w, cx);
        let still = cx.reduce_motion() || locked;
        let kind = Material::Liquid.effective(cx);
        let track = slide.clone();
        let mut wrap = div()
            .id(self.id)
            .when(locked, |el| el.opacity(0.5))
            .role(Role::RadioGroup)
            .aria_label(self.label)
            .flex()
            .flex_none()
            .items_center()
            .relative()
            .bg(t.fill)
            .rounded(RADIUS)
            .child(
                canvas(
                    |_, _, _| {},
                    move |host, _, w, _| {
                        if len == 0 {
                            return;
                        }
                        let (piece, moving) = track.borrow_mut().step(host, sel, still);
                        let piece = piece.dilate(px(-2.));
                        if moving {
                            material::Glass::lens(t.raised, 0.7, px(5.5), t).paint(kind, piece, w);
                            w.request_animation_frame();
                        } else {
                            w.paint_quad(fill(piece, t.raised).corner_radii(px(5.5)));
                        }
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .on_key_down(move |ev, w, cx| {
                let Some(next) = turn_to(&ev.keystroke.key, sel, len, |_| locked) else {
                    return;
                };
                w.focus(&focus[next], cx);
                if let Some(f) = &change {
                    f(&next, w, cx);
                }
                cx.stop_propagation();
            });
        for (i, (name, focus)) in self.options.into_iter().zip(handles).enumerate() {
            let f = self.change.clone();
            let mut action = Action::new(i, name.clone());
            action.blocked = self.blocked.clone();
            wrap = wrap.child(
                action
                    .listen(move |_, w, cx| {
                        if let Some(f) = &f {
                            f(&i, w, cx)
                        }
                    })
                    .base(Role::RadioButton, t)
                    .when(!locked, |el| el.track_focus(&focus).tab_stop(i == sel))
                    .aria_toggled(if i == sel {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                    .relative()
                    .px(px(11.))
                    // One weight for every state, so a choice never shifts its neighbours.
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .when(i != sel, |el| el.text_color(t.secondary))
                    .when(!locked, |el| el.hover(move |s| s.text_color(t.text)))
                    .child(cell(&slide, i, 2.))
                    .child(name),
            );
        }
        wrap
    }
}

#[derive(IntoElement)]
pub struct Stepper {
    id: ElementId,
    minus: SharedString,
    plus: SharedString,
    value: i32,
    range: std::ops::RangeInclusive<i32>,
    change: Option<Change<i32>>,
    blocked: Option<SharedString>,
}
impl Stepper {
    pub fn new(
        id: impl Into<ElementId>,
        value: i32,
        range: std::ops::RangeInclusive<i32>,
        minus: impl Into<SharedString>,
        plus: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            minus: minus.into(),
            plus: plus.into(),
            value,
            range,
            blocked: None,
            change: None,
        }
    }
    disable_group!();
    change!(i32);
}
impl RenderOnce for Stepper {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let value = self.value;
        let step = |add: bool| {
            let name = if add {
                self.plus.clone()
            } else {
                self.minus.clone()
            };
            let f = self.change.clone();
            let next = value.saturating_add(if add { 1 } else { -1 });
            let b = IconButton::new(
                if add { "plus" } else { "minus" },
                name.clone(),
                if add { IconName::Add } else { IconName::Minus },
            )
            .compact();
            if let Some(reason) = self.blocked.clone() {
                b.disabled(reason)
            } else if next == value || !self.range.contains(&next) {
                b.disabled(name)
            } else {
                b.on_click(move |_, w, cx| {
                    if let Some(f) = &f {
                        f(&next, w, cx)
                    }
                })
            }
        };
        div()
            .id(self.id)
            .flex()
            .items_center()
            .rounded(RADIUS)
            .h(HEIGHT)
            .px(px(2.))
            .bg(t.fill)
            .child(step(false))
            .child(
                div()
                    .w(px(30.))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_size(CONTROL)
                    .text_color(t.text)
                    .text_center()
                    .child(value.to_string()),
            )
            .child(step(true))
    }
}

#[derive(IntoElement)]
pub struct Swatches {
    id: ElementId,
    label: Option<SharedString>,
    items: Vec<(Accent, SharedString)>,
    current: Accent,
    change: Option<Change<Accent>>,
    blocked: Option<SharedString>,
}
impl Swatches {
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = (Accent, impl Into<SharedString>)>,
        current: Accent,
    ) -> Self {
        Self {
            id: id.into(),
            label: None,
            items: items.into_iter().map(|(a, s)| (a, s.into())).collect(),
            current,
            blocked: None,
            change: None,
        }
    }
    /// What the colours are for, read out with them.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    disable_group!();
    change!(Accent);
}
impl RenderOnce for Swatches {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let locked = self.blocked.is_some();
        let len = self.items.len();
        let from = self.items.iter().position(|(a, _)| *a == self.current);
        let from = from.unwrap_or(0);
        let handles = roving(&self.id, len, from, w, cx);
        let (focus, pick) = (handles.clone(), self.change.clone());
        let accents: Vec<_> = self.items.iter().map(|(a, _)| *a).collect();
        let mut row = div()
            .id(self.id)
            .role(Role::RadioGroup)
            .when_some(self.label, |el, label| el.aria_label(label))
            .when(locked, |el| el.opacity(0.5))
            .flex()
            .flex_wrap()
            .gap(px(4.))
            .mx(px(-5.))
            .on_key_down(move |e, w, cx| {
                let Some(next) = turn_to(&e.keystroke.key, from, len, |_| locked) else {
                    return;
                };
                w.focus(&focus[next], cx);
                if let Some(f) = &pick {
                    f(&accents[next], w, cx)
                }
                cx.stop_propagation()
            });
        for (i, ((a, label), focus)) in self.items.into_iter().zip(handles).enumerate() {
            let selected = self.current == a;
            let f = self.change.clone();
            let p = Theme::new(t.mode, a);
            let mut action = Action::new(i, label.clone());
            action.blocked = self.blocked.clone();
            row = row.child(
                action
                    .listen(move |_, w, cx| {
                        if let Some(f) = &f {
                            f(&a, w, cx)
                        }
                    })
                    .base(Role::RadioButton, t)
                    .aria_toggled(if selected {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                    .when(!locked, |v| v.track_focus(&focus).tab_stop(i == from))
                    .w(HEIGHT)
                    .rounded(px(14.))
                    .tooltip(move |_, cx| cx.new(|_| Tooltip::new(label.clone())).into())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(22.))
                            .rounded(px(11.))
                            .border_2()
                            .border_color(gpui::transparent_black())
                            .when(selected, |v| v.border_color(p.focus))
                            .when(!selected && !locked, |v| {
                                v.hover(move |s| s.border_color(t.fill_pressed))
                            })
                            .child(
                                div()
                                    .size(px(if selected { 14. } else { 18. }))
                                    .rounded(px(9.))
                                    .border_1()
                                    .border_color(t.stroke)
                                    .bg(match a {
                                        // The very colour that was picked.
                                        Accent::Own(c) => gpui::rgb(c).into(),
                                        _ => p.primary,
                                    }),
                            ),
                    ),
            );
        }
        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, size};
    use std::time::Duration;

    fn cell(x: f32, width: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(100. + x), px(40.)), size(px(width), px(28.)))
    }
    #[test]
    fn the_raised_piece_slides_only_on_a_new_choice() {
        let mut slide = Slide {
            cells: vec![cell(0., 50.), cell(50., 70.)],
            ..Default::default()
        };
        let host = cell(0., 120.);
        // It appears in place, and follows its cell without a transition.
        assert_eq!(slide.step(host, 0, false), (cell(0., 50.), false));
        let (at, moving) = slide.step(host, 1, false);
        assert!(moving && at.origin.x < px(160.));
        slide.since = Some(Instant::now() - Duration::from_secs(1));
        assert_eq!(slide.step(host, 1, false), (cell(50., 70.), false));
        assert_eq!(slide.step(host, 0, true), (cell(0., 50.), false));
    }
    #[test]
    fn a_reversed_switch_starts_from_where_it_is() {
        let mut knob = Travel {
            start: 0.,
            target: 1.,
            at: Instant::now() - Duration::from_millis(60),
        };
        let here = knob.position(1., false);
        assert!(here > 0. && here < 1.);
        knob.position(0., false);
        assert!((knob.start - here).abs() < 0.2 && knob.target == 0.);
        assert_eq!(knob.position(1., true), 1.);
    }
}
