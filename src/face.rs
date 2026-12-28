//! Faces for the interface, with and without serifs.
use gpui::{App, Font, FontFallbacks, font};

/// Sans-serif faces with Chinese of their own, best first. Each line is one face
/// under the names it goes by. Those with real medium weights come first.
const HAN: [&[&str]; 9] = [
    &[
        "Noto Sans SC",
        "Source Han Sans SC",
        "Source Han Sans CN",
        "Noto Sans CJK SC",
        "思源黑体",
        "思源黑体 CN",
    ],
    &["MiSans", "MiSans VF"],
    &["HarmonyOS Sans SC"],
    &["PingFang SC"],
    &["Alibaba PuHuiTi 3.0", "Alibaba PuHuiTi"],
    &["OPPO Sans 4.0", "OPPO Sans", "OPPOSans"],
    &["Microsoft YaHei UI", "Microsoft YaHei", "微软雅黑"],
    &["DengXian", "等线"],
    &["WenQuanYi Micro Hei"],
];
/// Faces that need another one for Chinese.
const LATIN: [&[&str]; 7] = [
    &["Inter", "Inter Variable"],
    &["Geist"],
    &["Segoe UI Variable Text", "Segoe UI Variable", "Segoe UI"],
    &["SF Pro Text", "SF Pro"],
    &["Helvetica Neue"],
    &["Roboto"],
    &["Bahnschrift"],
];
/// The same two lists for faces with serifs.
const SERIF_HAN: [&[&str]; 5] = [
    &[
        "Noto Serif SC",
        "Source Han Serif SC",
        "Source Han Serif CN",
        "Noto Serif CJK SC",
        "思源宋体",
        "思源宋体 CN",
    ],
    &["Songti SC"],
    &["STZhongsong", "华文中宋"],
    &["STSong", "华文宋体"],
    &["SimSun", "宋体"],
];
const SERIF_LATIN: [&[&str]; 6] = [
    &["Source Serif 4", "Source Serif Pro"],
    &["New York"],
    &["Charter"],
    &["Cambria"],
    &["Sitka Text"],
    &["Georgia"],
];

/// A family for the whole interface, with a second one for Chinese if the first
/// has none. Put it in the [`Theme`](crate::Theme) and set `face.font()` once on
/// the root view. Whatever GPUI draws outside of that view reads the theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Face {
    family: &'static str,
    han: Option<&'static str>,
}
impl Default for Face {
    fn default() -> Self {
        Self::SYSTEM
    }
}
impl Face {
    /// Whatever the system draws its own interface with.
    pub const SYSTEM: Self = Self::new(".SystemUIFont");

    pub const fn new(family: &'static str) -> Self {
        Self { family, han: None }
    }
    /// Characters missing from the family come from this one.
    pub const fn with_han(self, family: &'static str) -> Self {
        Self {
            han: Some(family),
            ..self
        }
    }
    /// The name to show and to store. It finds the face again in `installed`.
    pub const fn family(self) -> &'static str {
        self.family
    }
    pub const fn han(self) -> Option<&'static str> {
        self.han
    }
    /// The known face a host has stored by its `family`, installed or not.
    pub fn named(family: &str) -> Option<Self> {
        let known = [&HAN[..], &LATIN, &SERIF_HAN, &SERIF_LATIN];
        let mut names = known.into_iter().flatten().copied().flatten();
        names.find(|name| **name == family).map(|n| Self::new(n))
    }
    /// Whether this is one of the known faces with serifs.
    pub fn serif(self) -> bool {
        let mut known = SERIF_HAN.iter().chain(&SERIF_LATIN);
        known.any(|names| names.contains(&self.family))
    }
    /// The known faces this computer has. Those without serifs come first, then
    /// those with, each best first. The first one suits any interface, and there
    /// always is one. It asks the system for all its fonts. Keep the answer.
    pub fn installed(cx: &App) -> Vec<Self> {
        Self::among(&cx.text_system().all_font_names())
    }
    fn among(names: &[String]) -> Vec<Self> {
        let first = |known: &&[&'static str]| {
            let mut known = known.iter().copied();
            known.find(|name| names.iter().any(|n| n == name))
        };
        let some = |known: &[&[&'static str]]| known.iter().filter_map(first).collect::<Vec<_>>();
        let (sans, serif) = (some(&HAN), some(&SERIF_HAN));
        // Chinese of the same kind if there is any, or else of the other.
        let lend = |own: &[&'static str], other: &[&'static str]| {
            let han = own.first().or(other.first()).copied();
            move |family| Self { family, han }
        };
        let (plain, footed) = (lend(&sans, &serif), lend(&serif, &sans));
        let mut faces: Vec<_> = sans.into_iter().map(Self::new).collect();
        faces.extend(some(&LATIN).into_iter().map(plain));
        if faces.is_empty() {
            faces.push(Self::SYSTEM);
        }
        faces.extend(serif.into_iter().map(Self::new));
        faces.extend(some(&SERIF_LATIN).into_iter().map(footed));
        faces
    }
    pub fn font(self) -> Font {
        Font {
            fallbacks: self
                .han
                .map(|han| FontFallbacks::from_fonts(vec![han.into()])),
            ..font(self.family)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_what_is_installed_is_offered() {
        let names = |list: &[&str]| list.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        let faces = Face::among(&names(&[
            "Arial",
            "Bahnschrift",
            "MiSans",
            "Source Han Sans CN",
            "Georgia",
            "SimSun",
        ]));
        assert_eq!(
            faces,
            [
                Face::new("Source Han Sans CN"),
                Face::new("MiSans"),
                // It borrows its Chinese from the best of the others.
                Face::new("Bahnschrift").with_han("Source Han Sans CN"),
                Face::new("SimSun"),
                Face::new("Georgia").with_han("SimSun"),
            ]
        );
        assert_eq!(faces.iter().filter(|f| f.serif()).count(), 2);
        assert_eq!(Face::named("SimSun"), Some(Face::new("SimSun")));
        assert_eq!(Face::named("Comic Sans MS"), None);
        assert_eq!(faces[2].font().family, "Bahnschrift");
        assert!(faces[2].font().fallbacks.is_some() && faces[0].font().fallbacks.is_none());
        // The first one never has serifs, and Chinese may come from the other kind.
        assert_eq!(
            Face::among(&names(&["SimSun"])),
            [Face::SYSTEM, Face::new("SimSun")]
        );
        assert_eq!(
            Face::among(&names(&["MiSans", "Georgia"]))[1],
            Face::new("Georgia").with_han("MiSans")
        );
    }
}
