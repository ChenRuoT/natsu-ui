use crate::ActiveTheme;
use gpui::{
    AnyElement, App, Bounds, Div, ElementId, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels,
    Role, ScrollHandle, SharedString, Window, canvas, div, fill, point, prelude::*, px, size,
};
use std::{cell::Cell, rc::Rc};

#[derive(Default)]
pub(crate) struct State {
    pub handle: ScrollHandle,
    grab: Cell<Option<f32>>,
}
impl State {
    pub fn on(handle: ScrollHandle) -> Rc<Self> {
        Rc::new(Self {
            handle,
            grab: Cell::default(),
        })
    }
}

#[derive(Clone, Copy)]
struct Thumb {
    range: f32,
    top: f32,
    height: f32,
    travel: f32,
}
impl Thumb {
    fn new(view: f32, range: f32, offset: f32) -> Option<Self> {
        if view <= 24. || range <= 0.5 {
            return None;
        }
        let height = (view * view / (view + range)).max(24.).min(view);
        let travel = view - height;
        Some(Self {
            height,
            travel,
            range,
            top: (-offset / range).clamp(0., 1.) * travel,
        })
    }
    fn offset(self, top: f32) -> Pixels {
        px(-(top / self.travel).clamp(0., 1.) * self.range)
    }
}

/// Vertical viewport for finite content. Place it in a sized parent.
/// Keyboard navigation is shared with descendants, which may handle keys first.
#[derive(IntoElement)]
pub struct ScrollArea {
    id: ElementId,
    label: SharedString,
    body: Div,
}

impl ScrollArea {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            body: div().w_full().flex().flex_col(),
        }
    }
}
impl ParentElement for ScrollArea {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(children)
    }
}

fn dimensions(track: Bounds<Pixels>, state: &State) -> Option<Thumb> {
    Thumb::new(
        track.size.height.as_f32(),
        state.handle.max_offset().y.as_f32(),
        state.handle.offset().y.as_f32(),
    )
}

/// The thumb for a scrolling element, along its right edge. It grows under the
/// pointer and can be dragged. Nothing is drawn while everything fits.
pub(crate) fn bar(label: &str, data: Rc<State>, t: crate::Theme) -> gpui::Stateful<Div> {
    let down = data.clone();
    div()
        .absolute()
        .right_0()
        .top_0()
        .bottom_0()
        .w(px(12.))
        .id("scroll-thumb")
        .debug_selector(|| format!("{}-scroll", label))
        .on_hover(|_, w, _| w.refresh())
        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
            let bounds = down.handle.bounds();
            if let Some(thumb) = dimensions(bounds, &down) {
                let y = (e.position.y - bounds.origin.y).as_f32();
                let grab = if (thumb.top..=thumb.top + thumb.height).contains(&y) {
                    y - thumb.top
                } else {
                    thumb.height * 0.5
                };
                down.grab.set(Some(grab));
                down.handle
                    .set_offset(point(px(0.), thumb.offset(y - grab)));
                w.refresh();
                cx.stop_propagation();
            }
        })
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, w, _| {
                    let Some(thumb) = dimensions(bounds, &data) else {
                        data.grab.set(None);
                        return;
                    };
                    let held = data.grab.get().is_some();
                    let hot = held || bounds.contains(&w.mouse_position());
                    let width = if hot { 6. } else { 3. };
                    let rect = Bounds::new(
                        bounds.origin + point(px(6. - width / 2.), px(thumb.top)),
                        size(px(width), px(thumb.height)),
                    );
                    w.paint_quad(
                        fill(rect, t.secondary.opacity(if hot { 0.55 } else { 0.34 }))
                            .corner_radii(px(width / 2.)),
                    );
                    let drag = data.clone();
                    w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, _| {
                        if !phase.capture() {
                            return;
                        }
                        let Some(grab) = drag.grab.get() else { return };
                        if e.pressed_button == Some(MouseButton::Left) {
                            drag.handle.set_offset(point(
                                px(0.),
                                thumb.offset((e.position.y - bounds.origin.y).as_f32() - grab),
                            ));
                        } else {
                            drag.grab.set(None);
                        }
                        w.refresh();
                    });
                    w.on_mouse_event(move |e: &MouseUpEvent, phase, w, _| {
                        if phase.capture()
                            && e.button == MouseButton::Left
                            && data.grab.take().is_some()
                        {
                            w.refresh()
                        }
                    });
                },
            )
            .size_full(),
        )
}

impl RenderOnce for ScrollArea {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let data = w
            .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| {
                Rc::<State>::default()
            })
            .read(cx)
            .clone();
        let keys = data.clone();
        let bar = bar(&self.label, data, t);
        let handle = keys.handle.clone();
        div()
            .id(self.id)
            .relative()
            .size_full()
            .role(Role::ScrollView)
            .aria_label(self.label)
            .tab_index(0)
            .focus_visible(move |s| s.bg(t.wash.opacity(0.25)))
            .on_key_down(move |e, w, cx| {
                let step = keys.handle.bounds().size.height * 0.85;
                let y = keys.handle.offset().y;
                let max = keys.handle.max_offset().y;
                let target = match e.keystroke.key.as_str() {
                    "pageup" => y + step,
                    "pagedown" => y - step,
                    "home" => px(0.),
                    "end" => -max,
                    _ => return,
                };
                keys.handle
                    .set_offset(point(px(0.), target.clamp(-max, px(0.))));
                w.refresh();
                cx.stop_propagation()
            })
            .child(
                div()
                    .id("viewport")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&handle)
                    .pr(px(14.))
                    .child(self.body),
            )
            .child(bar)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn endpoints_and_minimum_thumb() {
        assert!(Thumb::new(290., 0., 0.).is_none());
        let t = Thumb::new(120., 3000., -3000.).unwrap();
        assert_eq!(t.height, 24.);
        assert_eq!(t.offset(-1.), px(0.));
        assert_eq!(t.offset(t.top), px(-3000.));
    }
}
