//! Colours by lightness, chroma and hue (OKLCH), where equal lightness looks
//! equally light in every hue.
use gpui::{Hsla, Rgba, rgb};

#[derive(Clone, Copy)]
pub(crate) struct Tone {
    /// 0 to 1.
    pub l: f32,
    /// 0 is grey. Screens end somewhere below 0.33.
    pub c: f32,
    /// Degrees.
    pub h: f32,
}
impl Tone {
    pub fn of(hex: u32) -> Self {
        let c = rgb(hex);
        let f = |v: f32| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        let (r, g, b) = (f(c.r), f(c.g), f(c.b));
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        let x = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
        let y = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;
        Self {
            l: 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            c: x.hypot(y),
            h: y.atan2(x).to_degrees().rem_euclid(360.),
        }
    }
    fn linear(self) -> [f32; 3] {
        let (y, x) = self.h.to_radians().sin_cos();
        let (x, y) = (x * self.c, y * self.c);
        let l = (self.l + 0.396_337_78 * x + 0.215_803_76 * y).powi(3);
        let m = (self.l - 0.105_561_346 * x - 0.063_854_17 * y).powi(3);
        let s = (self.l - 0.089_484_18 * x - 1.291_485_5 * y).powi(3);
        [
            4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
            -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
            -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
        ]
    }
    /// The nearest colour a screen can show. Only chroma gives way.
    pub fn show(mut self) -> Rgba {
        self.l = self.l.clamp(0., 1.);
        while self.c > 0. && self.linear().iter().any(|v| !(-1e-4..=1.0001).contains(v)) {
            self.c = (self.c - 0.004).max(0.);
        }
        let [r, g, b] = self.linear().map(|v| {
            let v = v.clamp(0., 1.);
            if v <= 0.003_130_8 {
                v * 12.92
            } else {
                1.055 * v.powf(1. / 2.4) - 0.055
            }
        });
        Rgba { r, g, b, a: 1. }
    }
    pub fn ink(self) -> Hsla {
        self.show().into()
    }
    /// Degrees between two hues, the short way round.
    pub fn apart(self, hue: f32) -> f32 {
        let turn = (self.h - hue).rem_euclid(360.);
        turn.min(360. - turn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_colour_survives_the_round_trip() {
        for hex in [0x000000, 0xffffff, 0x70c8ff, 0xff0000, 0x00ff00, 0x1234ab] {
            let (a, b) = (rgb(hex), Tone::of(hex).show());
            for (a, b) in [(a.r, b.r), (a.g, b.g), (a.b, b.b)] {
                assert!((a - b).abs() < 0.006, "{hex:06x}: {a} {b}");
            }
        }
    }
    #[test]
    fn what_a_screen_cannot_show_keeps_its_lightness() {
        let wish = Tone {
            l: 0.9,
            c: 0.3,
            h: 264.,
        };
        let c = wish.show();
        assert!([c.r, c.g, c.b].iter().all(|v| (0. ..=1.).contains(v)));
        assert_eq!(wish.apart(350.), 86.);
    }
}
