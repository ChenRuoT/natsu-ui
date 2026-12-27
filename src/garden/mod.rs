//! Soft ambient lighting on a fixed lattice, with no application dependencies.
mod field;
use crate::{ActiveTheme, Mode, display::unit};
use gpui::{
    App, Bounds, Edges, ElementId, Pixels, Point, Rgba, Window, canvas, fill, point, prelude::*,
    px, size,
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
    fn paint(&mut self, b: Bounds<Pixels>, w: &mut Window, look: Look) {
        let Look {
            playing,
            strength,
            night,
            feather,
        } = look;
        self.field.set_night(night);
        let scale = w.scale_factor();
        let cell = if b.size.width >= px(1500.) && b.size.height >= px(820.) {
            15.
        } else if b.size.width >= px(920.) && b.size.height >= px(600.) {
            12.
        } else {
            9.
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
            self.field.upright = dims.1 > dims.0 * 2;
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
        let cols = self.field.columns();
        let (wide, high) = (b.size.width.as_f32(), b.size.height.as_f32());
        for (i, c) in self.field.pixels().as_chunks::<4>().0.iter().enumerate() {
            let (x, y) = ((i % cols) as f32 * pitch, (i / cols) as f32 * pitch);
            let (cx, cy) = (x + pitch * 0.5, y + pitch * 0.5);
            let edge = ramp(cy, feather.top)
                * ramp(wide - cx, feather.right)
                * ramp(high - cy, feather.bottom)
                * ramp(cx, feather.left);
            let light = c[3] as f32 / 255. * edge;
            let alpha = light * strength;
            if alpha < 0.02 {
                continue;
            }
            // Brightness sets the size of a cell too: a petal fills its square,
            // the open lattice shrinks to dots and the page shows between them.
            let grown = light * light * (3. - 2. * light);
            let side = ((pitch * (0.20 + 0.68 * grown)) * scale).round().max(1.) / scale;
            let inset = ((pitch - side) * 0.5 * scale).round() / scale;
            let origin = b.origin + point(px(x + inset), px(y + inset));
            let color = Rgba {
                r: c[0] as f32 / 255.,
                g: c[1] as f32 / 255.,
                b: c[2] as f32 / 255.,
                a: alpha,
            };
            w.paint_quad(
                fill(Bounds::new(origin, size(px(side), px(side))), color)
                    .corner_radii(px(side * 0.2)),
            );
        }
    }
}

#[derive(Clone, Copy)]
struct Look {
    playing: bool,
    strength: f32,
    night: bool,
    feather: Edges<Pixels>,
}

/// Eased 0 to 1 over the first `reach` of `distance`. No reach is a hard edge.
fn ramp(distance: f32, reach: Pixels) -> f32 {
    let reach = reach.as_f32();
    if reach <= 0. {
        return 1.;
    }
    let t = (distance / reach).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Use one garden per window. Density and activity are normalized host signals.
#[derive(IntoElement)]
pub struct HydrangeaGarden {
    id: ElementId,
    playing: bool,
    strength: f32,
    density: f32,
    busy: f32,
    feather: Edges<Pixels>,
}
impl HydrangeaGarden {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            playing: true,
            strength: 0.78,
            density: 0.,
            busy: 0.,
            feather: Edges::default(),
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
    /// Dissolve the light into the page over this distance from each edge.
    pub fn feather(mut self, edges: Edges<Pixels>) -> Self {
        self.feather = edges;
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
        let look = Look {
            playing,
            strength: power,
            night: cx.theme().mode == Mode::Dark,
            feather: self.feather,
        };
        canvas(
            |_, _, _| {},
            move |b, _, w, _| data.borrow_mut().paint(b, w, look),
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
    #[test]
    fn feather_dissolves_only_the_requested_edge() {
        assert_eq!(ramp(0., px(0.)), 1.);
        assert_eq!(ramp(0., px(40.)), 0.);
        assert_eq!(ramp(40., px(40.)), 1.);
        assert!(ramp(10., px(40.)) < ramp(20., px(40.)));
    }
}
