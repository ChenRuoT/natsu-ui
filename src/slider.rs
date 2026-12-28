use crate::{choice::Change, display::unit, *};
use gpui::{
    App, ElementId, MouseButton, MouseMoveEvent, MouseUpEvent, Role, SharedString, Window, canvas,
    div, prelude::*, px, relative,
};
use std::{cell::Cell, rc::Rc};

/// Resting knob, including the ring that parts it from the rail.
const KNOB: f32 = 20.;

#[derive(Default)]
struct Drag {
    active: Cell<bool>,
    origin: Cell<f32>,
    span: Cell<f32>,
}
impl Drag {
    fn value(&self, x: f32) -> f32 {
        unit((x - self.origin.get()) / self.span.get().max(1.))
    }
}

#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    name: SharedString,
    value: f32,
    step: f32,
    change: Option<Change<f32>>,
    blocked: Option<SharedString>,
}
impl Slider {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>, value: f32) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            value: unit(value),
            step: 0.05,
            blocked: None,
            change: None,
        }
    }
    /// How far an arrow key goes, as a fraction of the whole.
    pub fn step(mut self, fraction: f32) -> Self {
        self.step = unit(fraction);
        self
    }
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.blocked = Some(reason.into());
        self
    }
    pub fn on_change(mut self, callback: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(callback));
        self
    }
}
impl RenderOnce for Slider {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let (val, step) = (self.value, self.step);
        let state = w
            .use_keyed_state((self.id.clone(), "drag"), cx, |_, _| {
                Rc::new(Drag::default())
            })
            .read(cx)
            .clone();
        if self.blocked.is_some() {
            state.active.set(false);
        }
        let active = state.active.get();
        // Mixed, not faded: a see-through knob would show its own rail.
        let ink = if self.blocked.is_some() {
            t.panel.blend(t.active.opacity(0.42))
        } else {
            t.active
        };
        let (down, keys) = (self.change.clone(), self.change.clone());
        let drag = state.clone();
        // The knob travels inside the rail, so both ends line up with the text.
        let rail = div()
            .relative()
            // Less the border that is reserved for the focus ring.
            .mx(px(KNOB / 2. - 2.))
            .h(px(4.))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(-KNOB / 2.))
                    .right(px(-KNOB / 2.))
                    .rounded(px(2.))
                    .bg(t.fill_pressed),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(-KNOB / 2.))
                    .right(relative(1. - val))
                    .rounded(px(2.))
                    .bg(ink),
            )
            .child(
                canvas(
                    |_, _, _| {},
                    move |b, _, w, _| {
                        state.origin.set(b.origin.x.as_f32());
                        state.span.set(b.size.width.as_f32());
                        let m = state.clone();
                        let change = self.change;
                        w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
                            if !phase.capture() || !m.active.get() {
                                return;
                            }
                            if e.pressed_button != Some(MouseButton::Left) {
                                m.active.set(false);
                                w.refresh();
                                return;
                            }
                            if let Some(f) = &change {
                                f(&m.value(e.position.x.as_f32()), w, cx);
                            }
                        });
                        w.on_mouse_event(move |e: &MouseUpEvent, phase, w, _| {
                            if phase.capture()
                                && e.button == MouseButton::Left
                                && state.active.replace(false)
                            {
                                w.refresh();
                            }
                        });
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            );
        let knob = if active {
            // Held, the knob turns into a lens over its own rail.
            let glass = material::Glass::lens(t.panel, 0.16, px(10.), t);
            let kind = Material::Liquid.effective(cx);
            div()
                .absolute()
                .w(px(30.))
                .h(px(20.))
                .left(relative(val))
                .ml(px(-15.))
                .top(px(-8.))
                .rounded(px(10.))
                .when(kind != Material::Liquid, |k| {
                    k.border_2().border_color(t.active)
                })
                .child(canvas(|_, _, _| {}, move |b, _, w, _| glass.paint(kind, b, w)).size_full())
        } else {
            div()
                .absolute()
                .size(px(KNOB))
                .left(relative(val))
                .ml(px(-KNOB / 2.))
                .top(px(2. - KNOB / 2.))
                .rounded(px(KNOB / 2.))
                .bg(ink)
                .border_3()
                .border_color(t.panel)
        };
        let slider = div()
            .id(self.id)
            .role(Role::Slider)
            .aria_label(self.name.clone())
            .debug_selector(|| self.name.to_string())
            .aria_numeric_value(val as f64)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(1.)
            .aria_numeric_value_step(0.05)
            .h(HEIGHT)
            .w_full()
            .justify_center()
            .flex()
            .flex_col()
            .rounded(RADIUS)
            .border_2()
            .border_color(gpui::transparent_black())
            .child(rail.child(knob));
        if let Some(reason) = self.blocked {
            return slider.aria_description(reason).cursor_not_allowed();
        }
        slider
            .tab_index(0)
            .focus_visible(move |s| s.border_color(t.focus))
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                drag.active.set(true);
                w.refresh();
                if let Some(f) = &down {
                    f(&drag.value(e.position.x.as_f32()), w, cx);
                }
            })
            .on_key_down(move |e, w, cx| {
                let v = match e.keystroke.key.as_str() {
                    "left" | "down" => val - step,
                    "up" | "right" => val + step,
                    "home" => 0.,
                    "end" => 1.,
                    _ => return,
                };
                if let Some(f) = &keys {
                    f(&unit(v), w, cx);
                }
                cx.stop_propagation();
            })
    }
}
