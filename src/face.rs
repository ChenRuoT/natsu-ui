//! Sans-serif faces for the interface.
use gpui::{App, Font, FontFallbacks, font};

/// Faces with Chinese of their own, best first. Each line is one face under the
/// names it goes by. Those with real medium weights come before the rest.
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
    /// The known faces this computer has, best first, and never none at all.
    /// It asks the system for all its fonts. Keep the answer.
    pub fn installed(cx: &App) -> Vec<Self> {
        Self::among(&cx.text_system().all_font_names())
    }
    fn among(names: &[String]) -> Vec<Self> {
        let first = |known: &&[&'static str]| {
            let mut known = known.iter().copied();
            known.find(|name| names.iter().any(|n| n == name))
        };
        let mut faces: Vec<_> = HAN.iter().filter_map(first).map(Self::new).collect();
        let han = faces.first().map(|face| face.family);
        faces.extend(
            LATIN
                .iter()
                .filter_map(first)
                .map(|family| Self { family, han }),
        );
        if faces.is_empty() {
            faces.push(Self::SYSTEM);
        }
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
            "SimSun",
        ]));
        assert_eq!(
            faces,
            [
                Face::new("Source Han Sans CN"),
                Face::new("MiSans"),
                // It borrows its Chinese from the best of the others.
                Face::new("Bahnschrift").with_han("Source Han Sans CN"),
            ]
        );
        assert_eq!(faces[2].font().family, "Bahnschrift");
        assert!(faces[2].font().fallbacks.is_some() && faces[0].font().fallbacks.is_none());
        assert_eq!(Face::among(&names(&["SimSun"])), [Face::SYSTEM]);
    }
}
