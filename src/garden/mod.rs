//! Soft ambient lighting on a fixed lattice, with no application dependencies.
mod bloom;
mod field;
use crate::{ActiveTheme, Mode, beat, display::unit};
pub use bloom::Bloom;
#[cfg(test)]
pub(crate) use bloom::reachable;
use gpui::{
    App, Bounds, Context, Edges, ElementId, Pixels, Point, Rgba, Window, canvas, fill, point,
    prelude::*, px, size,
};
use std::{cell::RefCell, rc::Rc, time::Instant};

struct Frame {
    field: field::Garden,
    dims: (usize, usize),
    last: Option<Instant>,
    at: Point<Pixels>,
    moved: Instant,
    /// How much of the light each column keeps at the sides.
    fade: Vec<f32>,
}
impl Frame {
    fn create() -> Self {
        Self {
            field: field::Garden::new(field::SEED),
            dims: (0, 0),
            last: None,
            at: point(px(-1.), px(-1.)),
            moved: Instant::now(),
            fade: Vec::new(),
        }
    }
    fn paint(&mut self, b: Bounds<Pixels>, w: &mut Window, look: Look) {
        let Look {
            playing,
            strength,
            night,
            bloom,
            feather,
        } = look;
        self.field.dye(bloom, night);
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
        let middle = |i: usize| (i as f32 + 0.5) * pitch;
        self.fade.clear();
        self.fade.extend(
            (0..cols)
                .map(|i| ramp(wide - middle(i), feather.right) * ramp(middle(i), feather.left)),
        );
        // Cells never overlap. One layer spares GPUI from sorting thousands of
        // them into place, which cost more than everything else here.
        w.paint_layer(b, |w| {
            for (y, row) in self.field.pixels().chunks_exact(cols * 4).enumerate() {
                let fade = ramp(middle(y), feather.top) * ramp(high - middle(y), feather.bottom);
                for (x, c) in row.as_chunks::<4>().0.iter().enumerate() {
                    let light = c[3] as f32 / 255. * (fade * self.fade[x]);
                    let alpha = light * strength;
                    if alpha < 0.02 {
                        continue;
                    }
                    // Brightness sets the size of a cell too: a petal fills its
                    // square, the open lattice shrinks to dots and the page
                    // shows between them.
                    let grown = light * light * (3. - 2. * light);
                    let side = ((pitch * (0.20 + 0.68 * grown)) * scale).round().max(1.) / scale;
                    let inset = ((pitch - side) * 0.5 * scale).round() / scale;
                    let at = point(px(x as f32 * pitch + inset), px(y as f32 * pitch + inset));
                    let color = Rgba {
                        r: c[0] as f32 / 255.,
                        g: c[1] as f32 / 255.,
                        b: c[2] as f32 / 255.,
                        a: alpha,
                    };
                    w.paint_quad(
                        fill(Bounds::new(b.origin + at, size(px(side), px(side))), color)
                            .corner_radii(px(side * 0.2)),
                    );
                }
            }
        });
    }
}

#[derive(Clone, Copy)]
struct Look {
    playing: bool,
    strength: f32,
    night: bool,
    bloom: Bloom,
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
/// It redraws by itself. Put what lies on top in a [`retained`](crate::retained)
/// view to leave that alone meanwhile.
#[derive(IntoElement)]
pub struct HydrangeaGarden {
    id: ElementId,
    setup: Setup,
}
#[derive(Clone, Copy)]
struct Setup {
    playing: bool,
    strength: f32,
    density: f32,
    busy: f32,
    bloom: Option<Bloom>,
    feather: Edges<Pixels>,
}
impl HydrangeaGarden {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            setup: Setup {
                playing: true,
                strength: 0.78,
                density: 0.,
                busy: 0.,
                bloom: None,
                feather: Edges::default(),
            },
        }
    }
    pub fn paused(mut self, value: bool) -> Self {
        self.setup.playing = !value;
        self
    }
    pub fn strength(mut self, x: f32) -> Self {
        self.setup.strength = unit(x);
        self
    }
    pub fn density(mut self, x: f32) -> Self {
        self.setup.density = unit(x);
        self
    }
    pub fn activity(mut self, x: f32) -> Self {
        self.setup.busy = unit(x);
        self
    }
    /// Colours other than those of the theme.
    pub fn bloom(mut self, bloom: Bloom) -> Self {
        self.setup.bloom = Some(bloom);
        self
    }
    /// Dissolve the light into the page over this distance from each edge.
    pub fn feather(mut self, edges: Edges<Pixels>) -> Self {
        self.setup.feather = edges;
        self
    }
}
impl Setup {
    fn effective(&self) -> f32 {
        self.strength * (1. - 0.68 * self.density) * (1. - 0.71 * self.busy)
    }
}
impl RenderOnce for HydrangeaGarden {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        // Keyed state redraws the view around it when it changes. The garden is
        // one step further in, so its beats stay its own.
        let live = w
            .use_keyed_state(self.id, cx, |_, cx| {
                cx.new(|_| Live {
                    setup: self.setup,
                    frame: Rc::new(RefCell::new(Frame::create())),
                })
            })
            .read(cx)
            .clone();
        live.update(cx, |live, _| live.setup = self.setup);
        live
    }
}
struct Live {
    setup: Setup,
    frame: Rc<RefCell<Frame>>,
}
impl Render for Live {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let power = self.setup.effective();
        let playing =
            self.setup.playing && !cx.reduce_motion() && w.is_window_active() && power > 0.;
        if playing {
            beat::again(beat::DRIFT, w, cx);
        }
        let t = cx.theme();
        let look = Look {
            playing,
            strength: power,
            night: t.mode == Mode::Dark,
            bloom: self.setup.bloom.unwrap_or(t.bloom),
            feather: self.setup.feather,
        };
        let frame = self.frame.clone();
        canvas(
            |_, _, _| {},
            move |b, _, w, _| frame.borrow_mut().paint(b, w, look),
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
        assert!(
            scene().activity(1.).density(1.).setup.effective()
                < scene().density(1.).setup.effective()
        );
        assert!(scene().density(1.).setup.effective() < scene().setup.effective());
    }
    #[test]
    fn feather_dissolves_only_the_requested_edge() {
        assert_eq!(ramp(0., px(0.)), 1.);
        assert_eq!(ramp(0., px(40.)), 0.);
        assert_eq!(ramp(40., px(40.)), 1.);
        assert!(ramp(10., px(40.)) < ramp(20., px(40.)));
    }
}
