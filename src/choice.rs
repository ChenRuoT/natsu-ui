use crate::{action::Action, *};
use gpui::{App, ElementId, Role, SharedString, Toggled, Window, div, prelude::*, px};
use std::{rc::Rc, time::Instant};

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
struct Travel {
    start: f32,
    target: f32,
    at: Instant,
}
impl Travel {
    fn position(&mut self, target: f32, still: bool) -> f32 {
        let p = (self.at.elapsed().as_secs_f32() / 0.16).min(1.);
        let x = self.start + (self.target - self.start) * (p * p * (3. - 2. * p));
        if target != self.target || still {
            self.start = if still { target } else { x };
            self.target = target;
            self.at = Instant::now();
        }
        if still { target } else { x }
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
        let width = 12. + 8. * p * (1. - p);
        let handle = t.panel.blend(t.thumb.opacity(p));
        let knob = material::coat(
            div()
                .absolute()
                .top(px(2.25))
                .left(px(8.5 + 13. * p - width / 2.))
                .w(px(width))
                .h(px(11.5))
                .rounded(px(4.)),
            if p > 0.001 && p < 0.999 {
                Material::Liquid.effective(cx)
            } else {
                Material::Solid
            },
            handle,
            0.,
            px(4.),
            0.57,
        );
        self.action
            .listen(move |_, w, cx| {
                if let Some(f) = &self.change {
                    f(&!yes, w, cx)
                }
            })
            .base(Role::Switch, t)
            .aria_toggled(if yes { Toggled::True } else { Toggled::False })
            .w(px(40.))
            .when(locked, |v| v.opacity(0.48))
            .when(!locked, |v| v.hover(move |s| s.bg(t.wash)))
            .child(
                div()
                    .relative()
                    .rounded(px(6.5))
                    .bg(t.rail.blend(t.active.opacity(p)))
                    .w(px(30.))
                    .h(px(16.))
                    .child(knob),
            )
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
            .gap(px(7.))
            .px(px(3.))
            .when(disabled, |el| el.opacity(0.52))
            .when(!disabled, |el| el.hover(move |s| s.bg(t.wash)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(15.))
                    .rounded(px(4.))
                    .border_1()
                    .border_color(t.rail)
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
        let handles: Vec<_> = (0..len)
            .map(|i| {
                let id = (self.id.clone(), format!("segment-{i}"));
                w.use_keyed_state(id, cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
                    .tab_index(0)
                    .tab_stop(i == sel)
            })
            .collect();
        let focus = handles.clone();
        let change = self.change.clone();
        let mut wrap = div()
            .id(self.id)
            .when(locked, |el| el.opacity(0.5))
            .role(Role::RadioGroup)
            .aria_label(self.label)
            .flex()
            .flex_none()
            .items_center()
            .bg(t.canvas)
            .p(px(2.))
            .rounded(RADIUS)
            .on_key_down(move |ev, w, cx| {
                if locked || len == 0 {
                    return;
                }
                let next = match ev.keystroke.key.as_str() {
                    "left" | "up" => (sel + len - 1) % len,
                    "right" | "down" => (sel + 1) % len,
                    "home" => 0,
                    "end" => len - 1,
                    _ => return,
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
                    .rounded(px(5.))
                    .h(px(25.))
                    .px(px(11.))
                    .when(i == sel, |el| {
                        el.bg(t.panel)
                            .border_color(t.stroke)
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                    })
                    .when(i != sel && !locked, |el| {
                        el.text_color(t.secondary).hover(move |s| s.bg(t.wash))
                    })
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
            .border_1()
            .border_color(t.stroke)
            .bg(t.panel)
            .child(step(false))
            .child(
                div()
                    .w(px(34.))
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
            items: items.into_iter().map(|(a, s)| (a, s.into())).collect(),
            current,
            blocked: None,
            change: None,
        }
    }
    disable_group!();
    change!(Accent);
}
impl RenderOnce for Swatches {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let locked = self.blocked.is_some();
        let mut row = div()
            .id(self.id)
            .when(locked, |el| el.opacity(0.5))
            .flex()
            .flex_wrap()
            .gap(px(3.));
        for (i, (a, label)) in self.items.into_iter().enumerate() {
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
                    .base(Role::Button, t)
                    .aria_selected(selected)
                    .w(HEIGHT)
                    .when(selected, |v| v.border_color(t.focus.opacity(0.7)))
                    .when(!locked, |v| v.hover(move |s| s.bg(t.wash)))
                    .tooltip(move |_, cx| cx.new(|_| Tooltip::new(label.clone())).into())
                    .child(
                        div()
                            .size(px(20.))
                            .rounded(px(5.))
                            .bg(p.primary)
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(selected, |s| {
                                s.child(Icon::new(IconName::Check).ink(p.on_primary))
                            }),
                    ),
            );
        }
        row
    }
}
