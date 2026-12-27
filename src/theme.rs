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
}
impl Accent {
    pub const ALL: [Self; 11] = [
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
    ];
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub mode: Mode,
    pub accent: Accent,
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
            accent,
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
        for mode in [Mode::Light, Mode::Dark] {
            for accent in Accent::ALL {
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
}
