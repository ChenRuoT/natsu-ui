use crate::{choice::Change, display::unit, *};
use gpui::{
    App, ElementId, MouseButton, MouseMoveEvent, MouseUpEvent, Role, SharedString, Window, canvas,
    div, prelude::*, px, relative,
};
use std::{cell::Cell, rc::Rc};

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
    change: Option<Change<f32>>,
    blocked: Option<SharedString>,
}
impl Slider {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>, value: f32) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            value: unit(value),
            blocked: None,
            change: None,
        }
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
        let val = self.value;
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
        let (down, keys) = (self.change.clone(), self.change.clone());
        let drag = state.clone();
        let rail = div()
            .relative()
            .h(px(3.))
            .rounded(px(1.5))
            .bg(t.stroke)
            .child(
                div()
                    .h_full()
                    .w(relative(val))
                    .rounded(px(1.5))
                    .bg(t.active),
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
            material::coat(
                div()
                    .absolute()
                    .w(px(20.))
                    .h(px(16.))
                    .rounded(px(8.))
                    .left(relative(val))
                    .ml(px(-10.))
                    .top(px(-6.5))
                    .border_1()
                    .border_color(t.focus),
                Material::Liquid.effective(cx),
                t.primary,
                0.,
                px(8.),
                0.35,
            )
        } else {
            div()
                .absolute()
                .w(px(7.))
                .h(px(15.))
                .left(relative(val))
                .ml(px(-3.5))
                .top(px(-6.))
                .rounded(px(2.5))
                .bg(t.focus)
                .border_1()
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
            .px(px(10.))
            .rounded(RADIUS)
            .border_1()
            .border_color(gpui::transparent_black())
            .child(rail.child(knob));
        if let Some(reason) = self.blocked {
            return slider
                .aria_description(reason)
                .cursor_not_allowed()
                .opacity(0.5);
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
                    "left" | "down" => val - 0.05,
                    "up" | "right" => val + 0.05,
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
