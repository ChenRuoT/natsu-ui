use crate::{Bloom, Face, tone::Tone};
use gpui::{App, Global, Hsla, Pixels, Rgba, px, rgb};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Light,
    Dark,
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accent {
    #[default]
    Glacier,
    Ocean,
    Celadon,
    Cinnabar,
    Iris,
    Lime,
    Rose,
    Amber,
    Slate,
    Mint,
    Mist,
    Cobalt,
    Violet,
    Plum,
    Coral,
    Moss,
    Sand,
    Graphite,
    /// A colour of the host, as `0xRRGGBB`. It is only made lighter or darker,
    /// and only as far as its text has to stay legible.
    Own(u32),
}
impl Accent {
    pub const ALL: [Self; 18] = [
        Self::Glacier,
        Self::Ocean,
        Self::Celadon,
        Self::Cinnabar,
        Self::Iris,
        Self::Lime,
        Self::Rose,
        Self::Amber,
        Self::Slate,
        Self::Mint,
        Self::Mist,
        Self::Cobalt,
        Self::Violet,
        Self::Plum,
        Self::Coral,
        Self::Moss,
        Self::Sand,
        Self::Graphite,
    ];
    /// The garden that goes with it, for hosts that let the two change together.
    pub fn bloom(self) -> Bloom {
        match self {
            Self::Glacier => Bloom::Hydrangea,
            Self::Ocean | Self::Mist => Bloom::Glacier,
            Self::Celadon | Self::Mint => Bloom::Aurora,
            Self::Cinnabar | Self::Sand => Bloom::Maple,
            Self::Iris | Self::Violet => Bloom::Wisteria,
            Self::Lime | Self::Moss => Bloom::Bamboo,
            Self::Rose | Self::Plum => Bloom::Sakura,
            Self::Amber | Self::Coral => Bloom::Dawn,
            Self::Slate | Self::Graphite => Bloom::Moon,
            Self::Cobalt => Bloom::Soda,
            Self::Own(color) => Bloom::around(color),
        }
    }
    fn colors(self, dark: bool) -> (Hsla, Hsla, Hsla) {
        let [a, b, c, d] = match self {
            Self::Glacier => [0x70c8ff, 0x74ceff, 0x176da9, 0x85d3ff],
            Self::Ocean => [0x0556ad, 0x2566b9, 0x155ea8, 0x78b9ff],
            Self::Celadon => [0x005c58, 0x86e6cf, 0x00736c, 0x5cd5be],
            Self::Cinnabar => [0x302b2b, 0xf9eee7, 0xba4228, 0xff8b67],
            Self::Iris => [0xd6d1ff, 0x544994, 0x5247c1, 0xb1a6ff],
            Self::Lime => [0xdbf785, 0xdbf785, 0x49620c, 0xdbf783],
            Self::Rose => [0xffbbca, 0xf59fb5, 0xaa345e, 0xffaec9],
            Self::Amber => [0xffca71, 0xffcd7c, 0x92500c, 0xffc57c],
            Self::Slate => [0x28384b, 0xc0cddb, 0x354c62, 0xc7d6ea],
            Self::Mint => [0x92e6dd, 0x75e5db, 0x08675d, 0x76dfd2],
            Self::Mist => [0xbad5fb, 0xb8c9ff, 0x405e9e, 0xacc1ff],
            Self::Cobalt => [0x2f5bea, 0x86a5ff, 0x2a50cf, 0x9db6ff],
            Self::Violet => [0x7546e8, 0xb79bff, 0x6a3fd6, 0xc4adff],
            Self::Plum => [0x8e2f6b, 0xe79bc8, 0x8e2f6b, 0xf0a9d2],
            Self::Coral => [0xff9a84, 0xff9c86, 0xb0402a, 0xffab97],
            Self::Moss => [0x4f6b2c, 0xb4cf86, 0x4b6628, 0xbcd690],
            Self::Sand => [0xe6d3b3, 0xe3cfae, 0x7a5c2e, 0xe3cfae],
            Self::Graphite => [0x23272d, 0xeceff3, 0x3a424d, 0xe2e6ec],
            Self::Own(color) => return own(Tone::of(color), dark),
        };
        let fill = Hsla::from(rgb(if dark { b } else { a }));
        let on = if self == Self::Glacier {
            rgb(if dark { 0x042843 } else { 0x062f50 }).into()
        } else {
            readable(fill)
        };
        (fill, on, rgb(if dark { d } else { c }).into())
    }
}

/// Fill, its ink, and the focus colour from a single colour.
fn own(color: Tone, dark: bool) -> (Hsla, Hsla, Hsla) {
    let at = |l: f32| Tone { l, ..color }.ink();
    // It has to stand out from the page before anything else.
    let mut l = if dark {
        color.l.max(0.66)
    } else {
        color.l.min(0.90)
    };
    let ink = readable(at(l));
    let away = if ink.l > 0.5 { -0.01 } else { 0.01 };
    let weak = |fill: Hsla| contrast(fill.blend(ink.opacity(0.09)), ink) < 4.6;
    while weak(at(l)) && (0. ..=1.).contains(&l) {
        l += away;
    }
    let page: Hsla = rgb(if dark { 0x181b20 } else { 0xffffff }).into();
    let (mut mark, away) = if dark {
        (color.l.max(0.80), 0.01)
    } else {
        (color.l.min(0.53), -0.01)
    };
    while contrast(page, at(mark)) < 5. && (0. ..=1.).contains(&mark) {
        mark += away;
    }
    (at(l), ink, at(mark))
}

pub const HEIGHT: Pixels = px(28.);
pub const RADIUS: Pixels = px(7.);
pub const CONTROL: Pixels = px(12.5);
pub const BODY: Pixels = px(13.);
pub const CAPTION: Pixels = px(11.5);
pub const GROUP: Pixels = px(12.);
pub const PANEL: Pixels = px(16.);

pub fn contrast(a: Hsla, b: Hsla) -> f32 {
    fn l(c: Rgba) -> f32 {
        let f = |v: f32| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.05 + 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
    }
    let (a, b) = (l(a.into()), l(b.into()));
    a.max(b) / a.min(b)
}
pub fn readable(surface: Hsla) -> Hsla {
    let (light, dark) = (rgb(0xffffff).into(), rgb(0x000000).into());
    if contrast(surface, dark) >= contrast(surface, light) {
        dark
    } else {
        light
    }
}
pub fn secondary_ink(bg: Hsla, ink: Hsla) -> Hsla {
    let fg = if contrast(bg, ink) >= 4.5 {
        ink
    } else {
        readable(bg)
    };
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..12 {
        let mid = (lo + hi) * 0.5;
        if contrast(bg, bg.blend(fg.opacity(mid))) >= 4.5 {
            hi = mid
        } else {
            lo = mid
        }
    }
    bg.blend(fg.opacity((hi + 0.09).min(1.)))
}

/// The colours of a host that has its own. All of them are opaque.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    /// Under everything.
    pub canvas: Hsla,
    /// Under grouped content.
    pub panel: Hsla,
    /// Text at full strength.
    pub ink: Hsla,
}
/// The same hue, moved away from the ground until small text in it is legible.
fn legible(color: Hsla, ground: Hsla) -> Hsla {
    if contrast(ground, color) >= 4.5 {
        return color;
    }
    let mut tone = Tone::of(u32::from(Rgba::from(color)) >> 8);
    let away = if readable(ground).l > 0.5 {
        0.01
    } else {
        -0.01
    };
    while contrast(ground, tone.ink()) < 4.6 && (0. ..=1.).contains(&tone.l) {
        tone.l += away;
    }
    tone.ink()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub mode: Mode,
    /// Set with [`Theme::with_ground`]. None for the library's own surfaces.
    pub ground: Option<Ground>,
    pub accent: Accent,
    /// Colours of the garden. They never reach a control.
    pub bloom: Bloom,
    /// The root view sets this. Tooltips are drawn outside of it and read it here.
    pub face: Face,
    pub text: Hsla,
    pub secondary: Hsla,
    pub canvas: Hsla,
    pub panel: Hsla,
    /// Hairlines between rows. Controls are told apart by fill, not outline.
    pub stroke: Hsla,
    /// Translucent neutral steps for controls at rest, hovered and pressed.
    pub fill: Hsla,
    pub fill_hover: Hsla,
    pub fill_pressed: Hsla,
    /// The raised piece in a fill, e.g. the selected segment.
    pub raised: Hsla,
    pub primary: Hsla,
    pub on_primary: Hsla,
    pub focus: Hsla,
    pub rail: Hsla,
    pub active: Hsla,
    pub thumb: Hsla,
    pub wash: Hsla,
    pub hover: Hsla,
    pub pressed: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
    /// Behind white text on a button that destroys something.
    pub danger_fill: Hsla,
}
impl Theme {
    pub fn glacier(mode: Mode) -> Self {
        Self::new(mode, Accent::Glacier)
    }
    pub fn new(mode: Mode, accent: Accent) -> Self {
        let dark = mode == Mode::Dark;
        let pair = |day, night| Hsla::from(rgb(if dark { night } else { day }));
        let (primary, on_primary, focus) = accent.colors(dark);
        let panel = pair(0xffffff, 0x181b20);
        let text = pair(0x14181f, 0xeef1f5);
        let active = if accent == Accent::Glacier {
            pair(0x1f88d9, 0x3a9ce8)
        } else {
            focus
        };
        // Neutral ink keeps the accent the only colour on a page.
        let ink = pair(0x1a2433, 0xe4ecf8);
        let step = |day: f32, night: f32| ink.opacity(if dark { night } else { day });
        Self {
            mode,
            ground: None,
            accent,
            bloom: Bloom::default(),
            face: Face::default(),
            primary,
            on_primary,
            focus,
            active,
            panel,
            text,
            secondary: pair(0x5b636f, 0xa3abb7),
            canvas: pair(0xf4f5f8, 0x0e1014),
            stroke: step(0.09, 0.10),
            fill: step(0.06, 0.08),
            fill_hover: step(0.10, 0.13),
            fill_pressed: step(0.15, 0.18),
            raised: if dark { ink.opacity(0.17) } else { panel },
            rail: pair(0xb9c0cb, 0x4d5562),
            thumb: if contrast(rgb(0xffffff).into(), active) >= 2.4 {
                rgb(0xffffff).into()
            } else {
                rgb(0x15181e).into()
            },
            wash: panel.blend(focus.opacity(if dark { 0.19 } else { 0.10 })),
            hover: primary.blend(readable(on_primary).opacity(0.16)),
            pressed: primary.blend(on_primary.opacity(0.09)),
            success: pair(0x0b7458, 0x66d6b3),
            warning: pair(0x96501a, 0xf7be7d),
            danger: pair(0xc2323f, 0xff8f97),
            danger_fill: pair(0xc93340, 0xc73a46),
        }
    }
    /// On the surfaces of the host. Inks and fills are worked out again from
    /// them, and each is made lighter or darker until it can be read.
    pub fn with_ground(self, ground: Ground) -> Self {
        let Ground { canvas, panel, ink } = ground;
        let dark = self.mode == Mode::Dark;
        let step = |day: f32, night: f32| ink.opacity(if dark { night } else { day });
        let fill = step(0.06, 0.08);
        // Where text has the hardest time: a control on the nearer surface.
        let near = readable(panel);
        let worst = [canvas, panel]
            .map(|base| base.blend(fill))
            .into_iter()
            .min_by(|a, b| contrast(*a, near).total_cmp(&contrast(*b, near)))
            .unwrap_or(panel);
        let text = legible(ink, worst);
        let focus = legible(self.focus, worst);
        Self {
            ground: Some(ground),
            canvas,
            panel,
            text,
            secondary: secondary_ink(worst, text),
            stroke: step(0.09, 0.10),
            fill,
            fill_hover: step(0.10, 0.13),
            fill_pressed: step(0.15, 0.18),
            raised: match (dark, canvas.l > panel.l) {
                (true, _) => step(0., 0.17),
                (_, true) => canvas,
                _ => panel,
            },
            // Not mixed with the panel: under glass that is only a veil.
            rail: step(0.26, 0.30),
            focus,
            active: if self.active == self.focus {
                focus
            } else {
                self.active
            },
            wash: panel.blend(focus.opacity(if dark { 0.19 } else { 0.10 })),
            success: legible(self.success, worst),
            warning: legible(self.warning, worst),
            danger: legible(self.danger, worst),
            ..self
        }
    }
    /// The same choices on a light or a dark page. A host's own ground belongs
    /// to one of the two, so give it again.
    pub fn with_mode(self, mode: Mode) -> Self {
        Self::new(mode, self.accent)
            .with_bloom(self.bloom)
            .with_face(self.face)
    }
    pub fn with_accent(self, accent: Accent) -> Self {
        let next = Self::new(self.mode, accent)
            .with_bloom(self.bloom)
            .with_face(self.face);
        match self.ground {
            Some(ground) => next.with_ground(ground),
            None => next,
        }
    }
    pub fn with_bloom(self, bloom: Bloom) -> Self {
        Self { bloom, ..self }
    }
    pub fn with_face(self, face: Face) -> Self {
        Self { face, ..self }
    }
    pub fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.refresh_windows();
    }
}
impl Global for Theme {}
pub trait ActiveTheme {
    fn theme(&self) -> Theme;
}
impl ActiveTheme for App {
    fn theme(&self) -> Theme {
        self.try_global::<Theme>()
            .copied()
            .unwrap_or_else(|| Theme::glacier(Mode::Light))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_ink_is_legible() {
        // Presets, then a host's own: the whole circle, greys and both ends.
        let circle = (0..36).flat_map(|i| {
            [(0.25, 0.1), (0.55, 0.2), (0.7, 0.15), (0.93, 0.08)].map(|(l, c)| {
                let c = Tone {
                    l,
                    c,
                    h: i as f32 * 10.,
                }
                .show();
                u32::from(c) >> 8
            })
        });
        let greys = [0x000000, 0x3a3a3a, 0x757575, 0x808080, 0xffffff];
        let accents: Vec<_> = Accent::ALL
            .into_iter()
            .chain(circle.chain(greys).map(Accent::Own))
            .collect();
        for mode in [Mode::Light, Mode::Dark] {
            for accent in accents.iter().copied() {
                let t = Theme::new(mode, accent);
                for fill in [t.primary, t.hover, t.pressed] {
                    assert!(
                        contrast(t.on_primary, fill) >= 4.5,
                        "{mode:?} {accent:?}: {}",
                        contrast(t.on_primary, fill)
                    );
                }
                for c in [t.text, t.secondary, t.focus, t.success, t.danger, t.warning] {
                    assert!(contrast(t.panel, c) >= 4.5, "{mode:?} {accent:?} {c:?}");
                }
                // Labels sit on filled controls, and those on a panel or the page.
                for base in [t.panel, t.canvas] {
                    for c in [t.text, t.secondary] {
                        let fill = base.blend(t.fill);
                        assert!(contrast(fill, c) >= 4.5, "{mode:?} {accent:?} {c:?}");
                    }
                    assert!(contrast(base.blend(t.fill_pressed), t.text) >= 4.5);
                }
                assert!(contrast(t.danger_fill, rgb(0xffffff).into()) >= 4.5);
                assert!(contrast(t.thumb, t.active) >= 2.4, "{mode:?} {accent:?}");
            }
        }
    }
    #[test]
    fn a_host_ground_keeps_all_ink_legible() {
        // From true black to a mid grey, and from white to a tinted paper.
        let night = [0x000000, 0x0e1114, 0x1b1b1b, 0x332a40, 0x4d4d4d];
        let day = [0xffffff, 0xf5f5f5, 0xf6f1e7, 0xe8eef7];
        for (mode, pages, inks) in [
            (Mode::Dark, &night[..], [0xebebeb, 0xdbe4f0]),
            (Mode::Light, &day[..], [0x2e2e2e, 0x1b2533]),
        ] {
            for (page, ink) in pages.iter().flat_map(|p| inks.map(|i| (*p, i))) {
                let (canvas, ink): (Hsla, Hsla) = (rgb(page).into(), rgb(ink).into());
                for panel in [canvas, canvas.blend(ink.opacity(0.05))] {
                    let ground = Ground { canvas, panel, ink };
                    for accent in Accent::ALL {
                        let t = Theme::new(mode, accent).with_ground(ground);
                        for base in [canvas, panel] {
                            let fill = base.blend(t.fill);
                            for c in [t.text, t.secondary, t.focus, t.success, t.warning, t.danger]
                            {
                                let got = contrast(fill, c);
                                assert!(got >= 4.5, "{page:06x} {accent:?} {c:?} {got}");
                            }
                        }
                        // The ground outlives a new accent, but not the other mode.
                        assert_eq!(t.with_accent(accent), t);
                        assert_eq!(t.with_mode(mode).ground, None);
                    }
                }
            }
        }
    }
}
