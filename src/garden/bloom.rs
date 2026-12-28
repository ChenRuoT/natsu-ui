//! The colours of the garden. A cell runs from shadow over full colour to
//! highlight, and the heads of a garden spread over five neighbouring hues.
use crate::{Mode, tone::Tone};
use gpui::{Hsla, Rgba};

/// Shadow, full colour and highlight of five hues, each as 0 to 255.
pub(super) type Pigments = [[f32; 9]; 5];

const HYDRANGEA_NIGHT: Pigments = [
    [58., 82., 132., 128., 195., 248., 222., 246., 255.],
    [66., 70., 127., 150., 172., 239., 224., 235., 255.],
    [83., 67., 131., 180., 174., 247., 239., 230., 255.],
    [109., 71., 126., 216., 160., 222., 252., 222., 244.],
    [126., 73., 111., 242., 160., 191., 255., 231., 228.],
];
// On a pale page light reads as colour, not brightness. A cell starts as a
// tint of the page and deepens, where at night it starts dark and brightens.
const HYDRANGEA_DAY: Pigments = [
    [186., 222., 250., 104., 184., 246., 44., 142., 230.],
    [196., 212., 250., 130., 160., 242., 86., 114., 228.],
    [212., 206., 252., 160., 146., 242., 122., 102., 226.],
    [238., 204., 238., 214., 146., 218., 188., 102., 196.],
    [250., 208., 220., 244., 154., 184., 230., 108., 150.],
];

/// A colour scheme for the light field, independent of the accent.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bloom {
    /// Blue over violet to pink.
    #[default]
    Hydrangea,
    /// Ice blues only.
    Glacier,
    /// Green over cyan to violet.
    Aurora,
    /// Indigo to orchid.
    Wisteria,
    /// Pinks into apricot.
    Sakura,
    /// Violet over rose to gold.
    Dawn,
    /// Rose over orange to gold.
    Maple,
    /// Jade to young yellow.
    Bamboo,
    /// Sky blue, orchid and orange.
    Soda,
    /// Barely coloured greys.
    Moon,
    /// Five colours of the host, as `0xRRGGBB`. Only hue and strength are taken
    /// from them. The lightness of each step stays that of the presets, so text
    /// on a sheet over the garden remains legible whatever they are.
    Own([u32; 5]),
}
impl Bloom {
    pub const ALL: [Self; 10] = [
        Self::Hydrangea,
        Self::Glacier,
        Self::Aurora,
        Self::Wisteria,
        Self::Sakura,
        Self::Dawn,
        Self::Maple,
        Self::Bamboo,
        Self::Soda,
        Self::Moon,
    ];
    /// Five neighbours around one colour, `0xRRGGBB`.
    pub fn around(color: u32) -> Self {
        let centre = Tone::of(color);
        Self::Own([-44., -22., 0., 22., 44.].map(|turn| {
            let c = Tone {
                l: 0.76,
                h: centre.h + turn,
                ..centre
            }
            .show();
            [c.r, c.g, c.b]
                .into_iter()
                .fold(0, |hex, v| hex << 8 | (v * 255.).round() as u32)
        }))
    }
    /// The five full colours, for a preview or a mark that goes with them.
    pub fn colors(self, mode: Mode) -> [Hsla; 5] {
        self.pigments(mode == Mode::Dark)
            .map(|row| shade([row[3], row[4], row[5]]).into())
    }
    pub(super) fn pigments(self, night: bool) -> Pigments {
        let anchors = match self {
            Self::Hydrangea if night => return HYDRANGEA_NIGHT,
            Self::Hydrangea => return HYDRANGEA_DAY,
            Self::Glacier => [0x3fc6da, 0x4dbdf0, 0x5fadf6, 0x769ef5, 0x9198f1],
            Self::Aurora => [0x3fd39a, 0x35cfc4, 0x45b9ef, 0x6f9bf5, 0x9a83f0],
            Self::Wisteria => [0x6f7df0, 0x8f78ee, 0xab7be8, 0xc583e0, 0xdc92d6],
            Self::Sakura => [0xd98ade, 0xf088c0, 0xf78fa4, 0xf9a48f, 0xf8bf8a],
            Self::Dawn => [0x9a7ff0, 0xda7fd6, 0xf57f9c, 0xf99468, 0xf7b955],
            Self::Maple => [0xe8738f, 0xf58070, 0xf79a5c, 0xf5b554, 0xe3c765],
            Self::Bamboo => [0x3bbfa6, 0x57c78f, 0x8ccc72, 0xb9d06a, 0xe0cf6c],
            Self::Soda => [0x46b6f5, 0x8b98f8, 0xdc86e2, 0xf88fa0, 0xf9c063],
            Self::Moon => [0x93a7c4, 0x9ba6c9, 0xa6a6cc, 0xb0a7c8, 0xbba9bf],
            Self::Own(anchors) => anchors,
        };
        anchors.map(|anchor| steps(Tone::of(anchor), night))
    }
}
pub(super) fn shade(c: [f32; 3]) -> Rgba {
    Rgba {
        r: c[0] / 255.,
        g: c[1] / 255.,
        b: c[2] / 255.,
        a: 1.,
    }
}
/// Shadow, full colour and highlight of one hue. Lightness and chroma are the
/// averages of the hydrangea, which was mixed by hand.
fn steps(anchor: Tone, night: bool) -> [f32; 9] {
    let strength = (anchor.c / 0.13).min(1.3);
    // Yellow is only yellow when it is light.
    let lift = (anchor.l - 0.75).clamp(-0.04, 0.10);
    // Its darker steps turn towards orange, or they would look like mud.
    let gold = (1. - anchor.apart(92.) / 45.).max(0.);
    let warm = (1. - anchor.apart(80.) / 85.).max(0.).sqrt();
    // Lightness, chroma, turn of a yellow, and how much of the lift applies.
    let steps = if night {
        [
            (0.45, 0.094, -18., 0.3),
            (0.78, 0.104, 0., 0.8),
            (0.942, 0.033, 6., 0.25),
        ]
    } else {
        [
            (0.881, 0.056, 4., 0.45),
            (0.744, 0.126, 0., 1.),
            (0.63 + 0.055 * warm, 0.167 - 0.022 * warm, -20., 1.),
        ]
    };
    let mut row = [0.; 9];
    for (to, (l, c, turn, share)) in row.as_chunks_mut::<3>().0.iter_mut().zip(steps) {
        let c = Tone {
            l: l + lift * share,
            c: c * strength,
            h: anchor.h + turn * gold,
        }
        .show();
        *to = [c.r * 255., c.g * 255., c.b * 255.];
    }
    row
}
/// Every colour a cell can reach, for checking what lies on top.
#[cfg(test)]
pub(crate) fn reachable(bloom: Bloom, night: bool) -> Vec<Hsla> {
    let rows = bloom.pigments(night);
    rows.iter()
        .flat_map(|row| row.as_chunks::<3>().0)
        .map(|c| shade(*c).into())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neighbours_surround_a_colour() {
        let Bloom::Own(five) = Bloom::around(0x2f97e6) else {
            panic!()
        };
        let centre = Tone::of(0x2f97e6);
        assert!(Tone::of(five[2]).apart(centre.h) < 2.);
        assert!((Tone::of(five[0]).apart(centre.h) - 44.).abs() < 6.);
        // A grey stays grey instead of picking a hue out of nowhere.
        for c in Bloom::around(0x808080).colors(Mode::Light) {
            assert!(c.s < 0.05, "{c:?}");
        }
    }
    #[test]
    fn a_preset_keeps_to_its_colours() {
        for bloom in Bloom::ALL {
            for mode in [Mode::Light, Mode::Dark] {
                let five = bloom.colors(mode);
                assert!(five.windows(2).all(|c| c[0] != c[1]), "{bloom:?} {mode:?}");
            }
        }
    }
}
