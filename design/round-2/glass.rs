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
        p.shade(((hash >> 24) as f32 / 255. - 0.5) * 6.);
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

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let study = Study {
        scale: args[0].parse().unwrap(),
        light: args[1] == "light",
        mode: args[2].parse().unwrap(),
    };
    let z = study.scale;
    let (width, height) = ((900. * z) as usize, (640. * z) as usize);
    let coord = |i: usize| {
        (
            (i % width) as f32 / z + 0.5 / z - 30.,
            (i / width) as f32 / z + 0.5 / z - 30.,
        )
    };
    let mut pixels: Vec<_> = (0..width * height)
        .map(|i| {
            let (x, y) = coord(i);
            study.background(x, y)
        })
        .collect();
    let mut lines = io::stdin().lock().lines();
    for line in lines.by_ref() {
        let line = line?;
        if line.is_empty() {
            break;
        }
        let mut parts = line.split_whitespace();
        let name = parts.next().unwrap();
        let mut f = || parts.next().unwrap().parse().unwrap();
        study.layer(
            &mut pixels,
            name,
            Rect {
                x: f(),
                y: f(),
                w: f(),
                h: f(),
                r: f(),
            },
        );
    }
    let rays: Vec<_> = pixels
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            let (x, y) = coord(i);
            Ray::new(p, x, y, z, i)
        })
        .collect();
    let mut garden = field::Garden::new(field::SEED);
    garden.resize(W, H, 4);
    garden.settle();
    let mut out = vec![0u8; width * height * 3];
    let mut stdout = io::stdout().lock();
    let mut lamp = 0.;
    let (mut px, mut py) = (0., 0.);
    let mut last = (-1., -1.);
    let mut idle = 0.;
    for line in lines {
        let line = line?;
        let mut f = line.split_whitespace().map(|s| s.parse::<f32>().unwrap());
        let (dt, x, y) = (f.next().unwrap(), f.next().unwrap(), f.next().unwrap());
        idle = if last == (x, y) { idle + dt } else { 0. };
        last = (x, y);
        if idle < 0.7 && (0.0..840.).contains(&x) && (0.0..580.).contains(&y) {
            garden.touch(x / PITCH, y / PITCH);
            let approach = if lamp < 0.06 {
                1.
            } else {
                1. - (-dt / 0.036).exp()
            };
            px += (x - px) * approach;
            py += (y - py) * approach;
            lamp += (1. - lamp) * (1. - (-dt / 0.1).exp());
        } else {
            garden.leave();
            lamp *= (-dt / 0.42).exp();
        }
        if dt > 0. {
            garden.advance(dt * 0.48);
        }
        let raw: Vec<Color> = garden
            .pixels()
            .chunks_exact(4)
            .map(|c| {
                let alpha = c[3] as f32 / 255.;
                std::array::from_fn(|k| {
                    let channel = c[k] as f32;
                    if study.light {
                        (channel - 249.) * alpha * 1.05
                    } else {
                        (channel - 49.) * alpha * 1.02
                    }
                })
            })
            .collect();
        let soft = blur(&raw, 0.74);
        let haze = blur(&raw, 2.45);
        for (index, (r, dst)) in rays.iter().zip(out.chunks_exact_mut(3)).enumerate() {
            let p = &r.glass;
            let (a, b, c) = (raw[r.cell], r.sample(&soft), r.sample(&haze));
            let (x, y) = coord(index);
            let distance = ((x - px).powi(2) + (y - py).powi(2)) / 2200.;
            let hover = if distance < 6. {
                lamp * p.glint * (-distance).exp()
            } else {
                0.
            };
            for k in 0..3 {
                let energy = p.transmit[0] * a[k] + p.transmit[1] * b[k] + p.transmit[2] * c[k];
                let highlight = if study.light {
                    [-0.56, -0.44, -0.13][k]
                } else {
                    [0.84, 0.93, 1.][k]
                };
                dst[k] = (p.base[k] + energy + hover * highlight + 0.5) as u8;
            }
        }
        stdout.write_all(&out)?;
        stdout.flush()?;
    }
    Ok(())
}

#[derive(Clone, Copy, Default)]
struct Pixel {
    base: Color,
    // Three samples of the SAME field: the grid itself, local frost and broad bloom.
    transmit: Color,
    offset: [f32; 2],
    glint: f32,
}
impl Pixel {
    fn tint(&mut self, target: Color, amount: f32) {
        self.base = mix(self.base, target, amount);
    }
    fn shade(&mut self, amount: f32) {
        for v in &mut self.base {
            *v += amount;
        }
    }
    fn over(&mut self, top: Pixel, a: f32) {
        self.tint(top.base, a);
        self.transmit = mix(self.transmit, top.transmit, a);
        self.glint += a * (top.glint - self.glint);
        self.offset = top.offset;
    }
}

struct Study {
    scale: f32,
    light: bool,
    mode: usize,
}
impl Study {
    fn tone(&self, dark: u32, light: u32) -> Color {
        rgb(if self.light { light } else { dark })
    }
    fn background(&self, x: f32, y: f32) -> Pixel {
        let t = self.mode;
        let (u, v) = (x / 840., y / 580.);
        let mut p = Pixel::default();
        let (d, nx, ny) = Rect {
            x: 0.,
            y: 0.,
            w: 840.,
            h: 580.,
            r: 20.,
        }
        .sdf(x, y);
        let desktop = mix(
            self.tone(0x8c9eaf, 0xa7c0d4),
            self.tone(0xd6dfe0, 0xe4e9eb),
            sat(0.35 + u * 0.52 - v * 0.63 + 0.4 * bell((v + u * 0.5 - 0.46) * 2.4)),
        );
        p.base = mix(
            desktop,
            self.tone(0x8581a0, 0xb0adcf),
            bell((u + v - 1.92) * 2.8) * 0.8,
        );
        let shadow = d - ny * 6.;
        p.tint(
            rgb(0x14172a),
            (0.34 * bell(shadow.max(0.) / 23.) + 0.24 * bell((d - ny * 2.).max(0.) / 5.))
                * if self.light { 0.66 } else { 1. },
        );
        if d * self.scale >= 0.5 {
            return p;
        }
        let mut q = Pixel::default();
        q.base = mix(
            self.tone(0x383a3f, 0xf2f4f6),
            self.tone(0x212328, 0xe2e5e9),
            v * 0.75 + u * 0.2,
        );
        let ink = if self.light { -1. } else { 1. };
        let clear = smooth((y - 404. + 12. * (x / 35.).cos()) / 83.) * smooth((257. - x) / 91.);
        let corner = smooth((x - 495.) / 270.) * smooth((178. - y) / 87.);
        let open = clear.max(corner * 0.72);
        let gap = smooth((x - 187.) / 28.) * smooth((y - 14.) / 55.);
        let reveal = open.max(gap * [0., 0.39, 0.69][t]);
        q.transmit = [
            (0.014 + 0.83 * reveal) * [0.62, 0.74, 0.97][t],
            (0.014 + 0.19 * reveal) * [0.35, 1., 1.1][t],
            (0.08 + 0.26 * reveal) * [0.38, 1., 1.24][t],
        ];
        let line = sat((d + 0.86) * self.scale + 0.5);
        q.shade((6. - ny * 11. - nx * 7.) * line + ink * 6. * bell(y / 35.));
        q.tint(self.tone(0x11141a, 0xffffff), line * 0.35);
        q.glint = 6. + line * 26.;
        p.over(q, sat(0.5 - d * self.scale));
        p
    }

    fn layer(&self, pix: &mut [Pixel], name: &str, rect: Rect) {
        let t = self.mode;
        let side = self.scale;
        let large = matches!(name, "pane" | "group" | "notice");
        let active = matches!(name, "nav" | "segment" | "on" | "primary");
        let inset = matches!(name, "track" | "input" | "off");
        let width = (900. * side) as usize;
        let pad = if large { 13. } else { 7. };
        let start = |z: f32| ((z + 30. - pad) * side).floor() as usize;
        let end = |z: f32| ((z + 30. + pad) * side).ceil() as usize;
        for row in start(rect.y)..end(rect.y + rect.h) {
            let y = (row as f32 + 0.5) / side - 30.;
            for col in start(rect.x)..end(rect.x + rect.w) {
                let x = (col as f32 + 0.5) / side - 30.;
                let p = &mut pix[row * width + col];
                let (d, nx, ny) = rect.sdf(x, y);
                let above = sat(0.5 - d * side);
                if !inset {
                    let shadow = if large {
                        0.20 * bell((d - ny * 2.).max(0.) / 5.)
                    } else {
                        0.26 * bell((d - ny * 1.2).max(0.) / 2.)
                    };
                    p.tint(rgb(0x060918), shadow * if self.light { 0.36 } else { 1. });
                }
                if above == 0. {
                    continue;
                }
                let u = sat((x - rect.x) / rect.w);
                let v = sat((y - rect.y) / rect.h);
                let mut q = Pixel::default();
                let transmission = [0.18, 1., 1.35][t];
                let gloss = [0.46, 0.72, 0.91][t];
                let thin = if t == 2 { 1. } else { 0. };
                let c = |dark, light| self.tone(dark, light);
                q.transmit = [thin * 0.03, 0.12, 0.19];
                match name {
                    "pane" => {
                        q.base = c(0x1c1e22, 0xf5f6f8);
                        q.shade(2. * (1. - v));
                        let gap = bell((y - 235.) / 10.)
                            .max(bell((y - 421.) / 10.))
                            .max(bell((y - 505.) / 10.));
                        let edge = bell(d / 15.);
                        q.transmit = [
                            0.003 + thin * 0.036 + gap * 0.072 + edge * 0.05,
                            0.044 + 0.35 * gap + 0.13 * edge,
                            0.133 + 0.22 * edge,
                        ];
                    }
                    "group" => {
                        q.base = mix(c(0x292b30, 0xffffff), c(0x25262b, 0xfbfdfd), v);
                        q.transmit = [0.002 + thin * 0.037, 0.039 + 0.02 * thin, 0.122];
                    }
                    "notice" => {
                        q.base = c(0x362f28, 0xfff3db);
                        q.transmit = [0., 0.017, 0.04];
                    }
                    "nav" | "segment" => {
                        q.base = mix(c(0x484b55, 0xffffff), c(0x393a46, 0xf5f8ff), v);
                        let field = mix(c(0x7bc5ff, 0x7cb9ff), c(0xdf9dd8, 0xd2a8f5), u);
                        q.tint(field, (0.07 + 0.36 * v.powi(4)) * [1.16, 0.81, 0.58][t]);
                        q.transmit = [0.005, 0.042, 0.071];
                        if name == "nav" && t == 0 {
                            let mask = Rect {
                                x: 0.8,
                                y: 0.8,
                                w: 5.4,
                                h: 5.4,
                                r: 1.2,
                            }
                            .sdf(x % 7., y % 7.)
                            .0;
                            let shape = 0.52 * bell((u - 0.89) / 0.21) * bell((v - 1.) / 0.69);
                            q.tint(field, shape * sat(0.5 - mask * side));
                        }
                    }
                    "track" | "input" => {
                        q.base = c(0x191b20, 0xe2e6ee);
                        if name == "input" {
                            q.base = c(0x202126, 0xffffff);
                        }
                        q.transmit = [0., 0.03, 0.11];
                    }
                    "on" => {
                        q.base = mix(c(0x588fea, 0x3269d0), c(0xaa9eec, 0x8478dc), u);
                        q.transmit = [0.02, 0.05, 0.10];
                    }
                    "off" => {
                        q.base = c(0x595b61, 0xbcbfc6);
                    }
                    "thumb" => {
                        q.base = mix(rgb(0xffffff), rgb(0xe8edf8), v.powi(3));
                        q.transmit = [0., 0., 0.];
                    }
                    "primary" => {
                        q.base = mix(c(0xdbeeff, 0x365faa), c(0xf2e1f6, 0x6352a0), u);
                        q.transmit = [0., 0.014, 0.032];
                    }
                    "button" | "tag" | "stepper" => {
                        q.base = mix(c(0x40434b, 0xffffff), c(0x31333a, 0xecf0f5), v);
                        q.transmit = [0.006, 0.049, 0.099];
                        if name == "tag" {
                            q.transmit = [0.008, 0.06, 0.105];
                        }
                    }
                    _ => panic!("unknown material {name}"),
                }
                for a in &mut q.transmit {
                    *a *= transmission;
                }

                // The bevel bends the grid towards the normal. A narrower frost
                // near the boundary picks up the colour of the neighbouring cell.
                let depth = if large { 5. } else { 2.9 };
                let bevel = bell(d / depth);
                let rim = sat((d + if large { 0.85 } else { 0.95 }) * side + 0.5);
                let reflect = (0.72 * nx + 0.69 * ny).abs().powi(5);
                let shine = 0.18
                    + reflect * 0.78
                    + 0.27 * (-ny).max(0.)
                    + 0.23 * bell((u - 0.16) * 4.2)
                    + 0.23 * bell((u - 0.96) * 6.);
                let bending = bevel * [1., 6.5, 12.5][t] * (1. - 0.35 * rim);
                q.offset = [bending * nx, bending * ny];
                let edge_light = gloss * if large { 0.65 } else { 1. };
                let reflection = if inset { 0.34 } else { 1. };
                q.shade(-ny * bevel * 6. * reflection + (0.5 - v) * if large { 0. } else { 5. });
                q.shade(-5. * bell((d + 1.5) / 0.7) * reflection);
                if self.light && name != "primary" {
                    q.tint(rgb(0x8289a0), rim * (0.09 + 0.14 * ny.max(0.)));
                }
                q.tint(
                    rgb(0xffffff),
                    sat(shine * edge_light * rim * reflection * (if active { 0.85 } else { 0.67 })),
                );
                let rim_glass = if matches!(name, "thumb" | "primary") {
                    0.1
                } else {
                    1.
                };
                let catch = (0.23 * bevel + 0.4 * rim) * transmission * rim_glass;
                q.transmit[0] += catch * [0.04, 0.16, 0.48][t];
                q.transmit[1] += catch * 0.62;
                q.glint = (if large { 1. } else { 3. })
                    + (rim * 72. + bevel * 14.) * rim_glass * reflection;
                p.over(q, above);
            }
        }
    }
}
