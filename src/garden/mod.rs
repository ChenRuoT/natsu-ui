//! Soft ambient lighting on a fixed lattice, with no application dependencies.
mod field;
use crate::display::unit;
use gpui::{
    App, Bounds, ElementId, Pixels, Point, Rgba, Window, canvas, fill, point, prelude::*, px, size,
};
use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

struct Frame {
    field: field::Garden,
    dims: (usize, usize),
    last: Option<Instant>,
    at: Point<Pixels>,
    moved: Instant,
    pending: bool,
}
impl Frame {
    fn create() -> Self {
        Self {
            field: field::Garden::new(field::SEED),
            dims: (0, 0),
            last: None,
            at: point(px(-1.), px(-1.)),
            moved: Instant::now(),
            pending: false,
        }
    }
    fn paint(&mut self, b: Bounds<Pixels>, w: &mut Window, playing: bool, strength: f32) {
        let scale = w.scale_factor();
        let cell = if b.size.width >= px(1500.) && b.size.height >= px(820.) {
            18.
        } else if b.size.width >= px(920.) && b.size.height >= px(600.) {
            14.
        } else {
            10.
        };
        let pitch = (cell * scale).round().max(4.) / scale;
        let dims = (
            (b.size.width.as_f32() / pitch).ceil() as usize,
            (b.size.height.as_f32() / pitch).ceil() as usize,
        );
        if dims.0 < 2 || dims.1 < 2 {
            return;
        }
        if self.dims != dims {
            self.field.inset = dims.0 > dims.1 * 2;
            self.field.resize(dims.0, dims.1, 0);
            if self.dims == (0, 0) {
                self.field.settle();
            }
            self.dims = dims;
        }
        if playing {
            let now = Instant::now();
            let dt = self
                .last
                .replace(now)
                .map_or(0., |last| now.duration_since(last).as_secs_f32().min(0.1));
            let pos = w.mouse_position();
            if self.at != pos {
                self.moved = now;
                self.at = pos;
            }
            if b.contains(&pos) && self.moved.elapsed().as_millis() < 700 {
                self.field.touch(
                    (pos.x - b.origin.x).as_f32() / pitch,
                    (pos.y - b.origin.y).as_f32() / pitch,
                );
            } else {
                self.field.leave();
            }
            self.field.advance(dt * (0.34 + 0.5 * strength));
        } else {
            self.last = None;
            self.field.leave();
        }
        let side = px(pitch - (1.45 * scale).round() / scale);
        let cols = self.field.columns();
        for (i, c) in self.field.pixels().as_chunks::<4>().0.iter().enumerate() {
            let alpha = c[3] as f32 / 255. * strength;
            if alpha < 0.018 {
                continue;
            }
            let origin =
                b.origin + point(px((i % cols) as f32 * pitch), px((i / cols) as f32 * pitch));
            let color = Rgba {
                r: c[0] as f32 / 255.,
                g: c[1] as f32 / 255.,
                b: c[2] as f32 / 255.,
                a: alpha,
            };
            w.paint_quad(fill(Bounds::new(origin, size(side, side)), color).corner_radii(px(1.35)));
        }
    }
}

/// Use one garden per window. Density and activity are normalized host signals.
#[derive(IntoElement)]
pub struct HydrangeaGarden {
    id: ElementId,
    playing: bool,
    strength: f32,
    density: f32,
    busy: f32,
}
impl HydrangeaGarden {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            playing: true,
            strength: 0.78,
            density: 0.,
            busy: 0.,
        }
    }
    pub fn paused(mut self, value: bool) -> Self {
        self.playing = !value;
        self
    }
    pub fn strength(mut self, x: f32) -> Self {
        self.strength = unit(x);
        self
    }
    pub fn density(mut self, x: f32) -> Self {
        self.density = unit(x);
        self
    }
    pub fn activity(mut self, x: f32) -> Self {
        self.busy = unit(x);
        self
    }
    fn effective(&self) -> f32 {
        self.strength * (1. - 0.68 * self.density) * (1. - 0.71 * self.busy)
    }
}
impl RenderOnce for HydrangeaGarden {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let power = self.effective();
        let playing = self.playing && !cx.reduce_motion() && w.is_window_active() && power > 0.;
        let state = w.use_keyed_state(self.id, cx, |_, _| Rc::new(RefCell::new(Frame::create())));
        let data = state.read(cx).clone();
        if playing && !data.borrow().pending {
            data.borrow_mut().pending = true;
            let weak = state.downgrade();
            cx.spawn(async move |cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(42))
                    .await;
                let _ = weak.update(cx, |data, cx| {
                    data.borrow_mut().pending = false;
                    cx.notify()
                });
            })
            .detach();
        }
        canvas(
            |_, _, _| {},
            move |b, _, w, _| data.borrow_mut().paint(b, w, playing, power),
        )
        .size_full()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attenuation() {
        let scene = || HydrangeaGarden::new("scene");
        assert!(scene().activity(1.).density(1.).effective() < scene().density(1.).effective());
        assert!(scene().density(1.).effective() < scene().effective());
    }
}
