//! Offline material study. Read-only dependency on the neighbouring Natsu checkout.
//! Geometry is fixed. A frame only changes the light sampled through that geometry.
#[allow(dead_code)]
#[path = "../../../natsu/crates/natsu-gpui/src/onboarding/field.rs"]
mod field;

use std::io::{self, BufRead, Write};

type Color = [f32; 3];
const PITCH: f32 = 10.;
const W: usize = 84;
const H: usize = 58;

fn sat(x: f32) -> f32 {
    x.clamp(0., 1.)
}
fn smooth(x: f32) -> f32 {
    let a = sat(x);
    a * a * (3. - 2. * a)
}
fn bell(x: f32) -> f32 {
    (-x * x).exp()
}
fn mix(a: Color, b: Color, t: f32) -> Color {
    std::array::from_fn(|k| a[k] + t * (b[k] - a[k]))
}
fn rgb(hex: u32) -> Color {
    [
        ((hex >> 16) & 255) as f32,
        ((hex >> 8) & 255) as f32,
        (hex & 255) as f32,
    ]
}

// Rounded rectangle signed distance and outward normal, in logical pixels.
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
}
impl Rect {
    fn sdf(&self, x: f32, y: f32) -> (f32, f32, f32) {
        let (u, v) = (x - self.x - self.w * 0.5, y - self.y - self.h * 0.5);
        let (a, b) = (
            u.abs() - self.w * 0.5 + self.r,
            v.abs() - self.h * 0.5 + self.r,
        );
        if a > 0. && b > 0. {
            let l = (a * a + b * b).sqrt();
            (l - self.r, u.signum() * a / l, v.signum() * b / l)
        } else if a > b {
            (a - self.r, u.signum(), 0.)
        } else {
            (b - self.r, 0., v.signum())
        }
    }
}

fn blur(src: &[Color], sigma: f32) -> Vec<Color> {
    let mut a = src.to_vec();
    let mut b = a.clone();
    let radius = (sigma * 2.8).ceil() as isize;
    let mut weights: Vec<_> = (-radius..=radius)
        .map(|k| bell(k as f32 / sigma / 1.414214))
        .collect();
    let sum: f32 = weights.iter().sum();
    for w in &mut weights {
        *w /= sum;
    }
    for (stride, len) in [(1, W), (W, H)] {
        for (i, dest) in b.iter_mut().enumerate() {
            *dest = [0.; 3];
            let here = i / stride % len;
            for (off, weight) in (-radius..=radius).zip(&weights) {
                let col = here.saturating_add_signed(off).min(len - 1);
                let val = a[i - here * stride + col * stride];
                for ch in 0..3 {
                    dest[ch] += weight * val[ch];
                }
            }
        }
        std::mem::swap(&mut a, &mut b);
    }
    a
}

struct Ray {
    glass: Pixel,
    cell: usize,
    origin: usize,
    fx: f32,
    fy: f32,
}
impl Ray {
    fn new(mut p: Pixel, x: f32, y: f32, scale: f32, index: usize) -> Self {
        let x = (x + p.offset[0]).clamp(0., 839.99);
        let y = (y + p.offset[1]).clamp(0., 579.99);
        let cell = ((y / PITCH) as usize) * W + (x / PITCH) as usize;
        let edge = Rect {
            x: 1.,
            y: 1.,
            w: 8.,
            h: 8.,
            r: 1.3,
        }
        .sdf(x % PITCH, y % PITCH)
        .0;
        p.transmit[0] *= sat(0.5 - edge * scale);
        // Fixed, fine-grained texture. Never re-randomise it on a clock tick.
        let seed = (index as u32).wrapping_mul(0x9e3779b9);
        let hash = (seed ^ (seed >> 15)).wrapping_mul(0x85ebca6b);
        p.shade(((hash >> 24) as f32 / 255. - 0.5) * 3.4);
        let gx = (x / PITCH - 0.5).clamp(0., W as f32 - 1.001);
        let gy = (y / PITCH - 0.5).clamp(0., H as f32 - 1.001);
        Self {
            glass: p,
            cell,
            origin: gy as usize * W + gx as usize,
            fx: gx.fract(),
            fy: gy.fract(),
        }
    }
    fn sample(&self, field: &[Color]) -> Color {
        let i = self.origin;
        mix(
            mix(field[i], field[i + 1], self.fx),
            mix(field[i + W], field[i + W + 1], self.fx),
            self.fy,
        )
    }
}

// Static geometry. Frost and activity are evaluated per frame, never baked into
// control colours. Only the window itself casts a shadow onto the desktop.
#[derive(Clone, Copy, Default)]
struct Pixel {
    base: Color,
    transmit: Color,
    offset: [f32; 2],
    glint: f32,
}
impl Pixel {
    fn shade(&mut self, amount: f32) {
        for v in &mut self.base {
            *v += amount;
        }
    }
    fn over(&mut self, q: Pixel, alpha: f32) {
        self.base = mix(self.base, q.base, alpha);
        self.transmit = mix(self.transmit, q.transmit, alpha);
        self.glint += (q.glint - self.glint) * alpha;
        self.offset = q.offset;
    }
}

struct Sheet {
    z: f32,
    light: bool,
    width: usize,
    height: usize,
}
impl Sheet {
    fn point(&self, i: usize) -> (f32, f32) {
        let logical = |n: usize| (n as f32 + 0.5) / self.z - 30.;
        (logical(i % self.width), logical(i / self.width))
    }
    fn tone(&self, dark: u32, light: u32) -> Color {
        rgb(if self.light { light } else { dark })
    }
    fn underlay(&self, i: usize) -> Pixel {
        let (x, y) = self.point(i);
        let (d, nx, ny) = Rect {
            x: 0.,
            y: 0.,
            w: 840.,
            h: 580.,
            r: 15.,
        }
        .sdf(x, y);
        let gradient = sat(
            0.33 + 0.4 * x / 840. - 0.32 * y / 580. + 0.43 * bell((x * 0.33 + y - 270.) / 370.)
        );
        let mut base = mix(
            self.tone(0x8499b2, 0xb8c9d6),
            self.tone(0xd1d7df, 0xe3eaee),
            gradient,
        );
        base = mix(
            base,
            rgb(0x151932),
            0.21 * bell((d - ny * 4.).max(0.) / 18.) + 0.12 * bell(d.max(0.) / 3.),
        );
        let mut p = Pixel {
            base,
            ..Default::default()
        };
        if d * self.z >= 0.5 {
            return p;
        }
        let mut win = Pixel::default();
        win.base = mix(
            self.tone(0x303239, 0xf6f8f9),
            self.tone(0x22242a, 0xe7ecef),
            sat(0.76 * y / 580. + 0.22 * x / 840.),
        );
        let bed = smooth((y - 384. + 12. * (x / 37.).cos()) / 110.) * smooth((255. - x) / 82.);
        let corner = smooth((x - 523.) / 245.) * smooth((200. - y) / 94.);
        let reveal = bed
            .max(0.61 * corner)
            .max(0.48 * smooth((x - 185.) / 36.) * smooth((y - 9.) / 62.));
        win.transmit = [
            0.017 + 0.84 * reveal,
            0.035 + 0.20 * reveal,
            0.073 + 0.17 * reveal,
        ];
        let edge = sat(0.5 + (d + 0.82) * self.z);
        win.shade((-ny * 13. - nx * 9.) * edge);
        win.glint = 4. + 16. * edge;
        p.over(win, sat(0.5 - d * self.z));
        p
    }

    fn place(&self, dst: &mut [Pixel], kind: &str, paint: Color, rect: Rect) {
        let large = matches!(kind, "pane" | "group" | "paper" | "notice");
        let quiet = kind == "text";
        let z = self.z;
        let pad = if quiet { 26. } else { 1. };
        let start = |v: f32| ((v + 30. - pad) * z).floor() as usize;
        let end = |v: f32| ((v + 30. + pad) * z).ceil() as usize;
        for row in start(rect.y)..end(rect.y + rect.h).min(self.height) {
            for col in start(rect.x)..end(rect.x + rect.w).min(self.width) {
                let i = row * self.width + col;
                let p = &mut dst[i];
                let (x, y) = self.point(i);
                let (d, nx, ny) = rect.sdf(x, y);
                if quiet {
                    // The layout sends only ink bounds. Keep moving pixels out of
                    // the glyphs, without a visible rectangular patch around text.
                    let guard = 1. - smooth(d / 25.);
                    for (f, removal) in p.transmit.iter_mut().zip([0.984, 0.71, 0.33]) {
                        *f *= 1. - guard * removal;
                    }
                    p.glint *= 1. - guard * 0.91;
                    continue;
                }
                let a = sat(0.5 - d * z);
                if a <= 0. {
                    continue;
                }
                let mut q = Pixel {
                    base: paint,
                    ..Default::default()
                };
                let u = (x - rect.x) / rect.w;
                let v = (y - rect.y) / rect.h;
                let edge = bell(d / 14.);
                q.transmit = match kind {
                    "pane" => {
                        let gap = bell((y - 232.) / 9.)
                            .max(bell((y - 423.) / 10.))
                            .max(bell((y - 506.) / 10.));
                        [
                            0.068 + 0.105 * gap + 0.079 * edge,
                            0.055 + 0.25 * gap + 0.16 * edge,
                            0.106 + 0.18 * edge,
                        ]
                    }
                    "paper" => [0.013, 0.026, 0.074],
                    "group" => [0.054, 0.052, 0.129],
                    "nav" | "segment" => [0.016, 0.052, 0.09],
                    "track" | "notice" => [0., 0.014, 0.038],
                    "tag" => [0.025, 0.086, 0.136],
                    "primary" => [0., 0., 0.013],
                    _ => [0.008, 0.035, 0.08],
                };
                // A single, fine directional reflection instead of a bevel on all sides.
                let rim = sat(0.5 + (d + if large { 0.75 } else { 0.7 }) * z);
                let shoulder = bell(d / if large { 3.1 } else { 1.5 });
                let axis = (0.74 * nx + 0.67 * ny).abs().powi(6);
                let glint =
                    (0.33 * axis + 0.18 * bell((u - 0.90) * 6.) + 0.15 * bell(v * 6.)) * rim;
                let coating = match kind {
                    "primary" => 0.06,
                    "track" | "input" | "notice" => 0.11,
                    "pane" => 1.,
                    "group" | "paper" => 0.74,
                    _ => 0.45,
                };
                let stroke = match kind {
                    "nav" | "track" | "input" | "primary" => 0.,
                    "button" | "stepper" | "tag" => 0.22,
                    "segment" => 0.14,
                    _ => 0.092,
                };
                q.base = mix(q.base, self.tone(0xe0e6f4, 0x3b4458), stroke * rim);
                q.base = mix(q.base, rgb(0xffffff), glint * coating);
                let shift = shoulder * coating * 9.6 * (1. - 0.3 * rim);
                q.offset = [nx * shift, ny * shift];
                let light = coating * (0.30 * shoulder + 0.34 * rim);
                q.transmit[0] += light * 0.37;
                q.transmit[1] += light * 0.65;
                q.glint = coating * (rim * 63. + shoulder * 14. + 2.);
                p.over(q, a);
            }
        }
    }
}

#[derive(Default)]
struct Motion {
    density: f32,
    target: f32,
    busy: f32,
    previous: (f32, f32),
    idle: f32,
    lamp: f32,
    at: (f32, f32),
}
impl Motion {
    fn advance(&mut self, garden: &mut field::Garden, dt: f32, pointer: (f32, f32), editing: bool) {
        if dt == 0. {
            self.density = self.target;
            return;
        }
        let ease = |from: f32, to: f32, tau: f32| from + (to - from) * (1. - (-dt / tau).exp());
        self.density = ease(
            self.density,
            self.target,
            if self.density < self.target {
                0.15
            } else {
                0.72
            },
        );
        self.busy = ease(
            self.busy,
            if editing { 1. } else { 0. },
            if editing { 0.10 } else { 0.85 },
        );
        self.idle = if pointer == self.previous {
            self.idle + dt
        } else {
            0.
        };
        self.previous = pointer;
        let (x, y) = pointer;
        if self.idle < 0.7 && !editing && (0.0..840.).contains(&x) && (0.0..580.).contains(&y) {
            garden.touch(x / PITCH, y / PITCH);
            self.at = if self.lamp < 0.06 {
                pointer
            } else {
                (ease(self.at.0, x, 0.035), ease(self.at.1, y, 0.035))
            };
            self.lamp = ease(self.lamp, 1., 0.105);
        } else {
            garden.leave();
            self.lamp = ease(self.lamp, 0., 0.37);
        }
        garden.advance(dt * 0.44 * (1. - 0.60 * self.density) * (1. - 0.86 * self.busy));
    }
}

fn main() -> io::Result<()> {
    let z: f32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut scene = Sheet {
        z,
        light: true,
        width: (900. * z) as usize,
        height: (640. * z) as usize,
    };
    let n = scene.width * scene.height;
    let mut rays: Vec<Ray> = Vec::new();
    let mut garden = field::Garden::new(field::SEED);
    garden.resize(W, H, 4);
    garden.settle();
    let mut motion = Motion::default();
    let mut out = vec![0u8; n * 3];
    let mut stdout = io::stdout().lock();
    let mut lines = io::stdin().lock().lines();
    while let Some(cmd) = lines.next() {
        let cmd = cmd?;
        if let Some(theme) = cmd.strip_prefix("layout ") {
            scene.light = theme == "light";
            let mut pixels: Vec<_> = (0..n).map(|i| scene.underlay(i)).collect();
            let mut area = 0.;
            for line in lines.by_ref() {
                let line = line?;
                if line.is_empty() {
                    break;
                }
                let mut parts = line.split_whitespace();
                let kind = parts.next().unwrap();
                let ink = rgb(u32::from_str_radix(parts.next().unwrap(), 16).unwrap());
                let mut f = || parts.next().unwrap().parse().unwrap();
                let rect = Rect {
                    x: f(),
                    y: f(),
                    w: f(),
                    h: f(),
                    r: f(),
                };
                if kind == "text" {
                    area += rect.w * rect.h;
                }
                scene.place(&mut pixels, kind, ink, rect);
            }
            motion.target = smooth((area / (840. * 580.) - 0.060) / 0.056);
            if rays.is_empty() {
                motion.density = motion.target;
            }
            rays = pixels
                .into_iter()
                .enumerate()
                .map(|(i, p)| {
                    let (x, y) = scene.point(i);
                    Ray::new(p, x, y, z, i)
                })
                .collect();
            continue;
        }
        let mut f = cmd.split_whitespace().map(|s| s.parse::<f32>().unwrap());
        let (dt, x, y, frost, editing) = (
            f.next().unwrap(),
            f.next().unwrap(),
            f.next().unwrap(),
            sat(f.next().unwrap()),
            f.next().unwrap() > 0.,
        );
        motion.advance(&mut garden, dt, (x, y), editing);
        let raw: Vec<Color> = garden
            .pixels()
            .chunks_exact(4)
            .map(|s| {
                std::array::from_fn(|k| {
                    let channel = s[k] as f32;
                    (if scene.light {
                        channel - 249.
                    } else {
                        channel - 47.
                    }) * s[3] as f32
                        / 255.
                })
            })
            .collect();
        let soft = blur(&raw, 0.64 + 0.46 * frost);
        let haze = blur(&raw, 2.1 + 1.4 * frost);
        let attenuation = (1. - 0.68 * motion.density) * (1. - 0.71 * motion.busy);
        let highlight = if scene.light {
            [-0.59, -0.45, -0.16]
        } else {
            [0.82, 0.89, 1.]
        };
        for (i, (ray, dst)) in rays.iter().zip(out.chunks_exact_mut(3)).enumerate() {
            let (x, y) = scene.point(i);
            let p = &ray.glass;
            let (a, b, c) = (raw[ray.cell], ray.sample(&soft), ray.sample(&haze));
            let dist = ((x - motion.at.0).powi(2) + (y - motion.at.1).powi(2)) / 2025.;
            let hover = if dist < 6. {
                motion.lamp * p.glint * (-dist).exp()
            } else {
                0.
            };
            let grid = 1. - frost * (0.93 - 0.67 * smooth((p.transmit[0] - 0.31) / 0.35));
            for k in 0..3 {
                let energy = p.transmit[0] * (grid * a[k] + (1. - grid) * 0.50 * c[k])
                    + p.transmit[1] * (1. - 0.39 * frost) * b[k]
                    + p.transmit[2] * c[k];
                dst[k] = (p.base[k] + attenuation * (energy + hover * highlight[k]) + 0.5) as u8;
            }
        }
        stdout.write_all(&out)?;
        stdout.flush()?;
    }
    Ok(())
}
