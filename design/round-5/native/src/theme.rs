use gpui::{App, Global, Hsla, Pixels, px, rgba};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Light,
    Dark,
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub mode: Mode,
    pub text: Hsla,
    pub secondary: Hsla,
    pub canvas: Hsla,
    pub panel: Hsla,
    pub stroke: Hsla,
    pub primary: Hsla,
    pub hover: Hsla,
    pub pressed: Hsla,
    pub on_primary: Hsla,
    pub focus: Hsla,
    pub rail: Hsla,
    pub active: Hsla,
    pub thumb: Hsla,
    pub wash: Hsla,
}

impl Theme {
    pub const HEIGHT: Pixels = px(28.);
    pub const RADIUS: Pixels = px(6.);
    pub const CONTROL: Pixels = px(12.5);
    pub fn glacier(mode: Mode) -> Self {
        let pair = |day, night| rgba(if mode == Mode::Light { day } else { night }).into();
        Self {
            mode,
            text: pair(0x172537ff, 0xf4f7fcff),
            secondary: pair(0x354758ff, 0xd5dfe9ff),
            canvas: pair(0xe9f0f7ff, 0x141b24ff),
            panel: pair(0xfafdffff, 0x222a35ff),
            stroke: pair(0x4965844d, 0xd8eaff42),
            primary: pair(0x70c8ffff, 0x74ceffff),
            hover: pair(0x89d4ffff, 0x8bd6ffff),
            pressed: pair(0x57b6f4ff, 0x61bdf3ff),
            on_primary: pair(0x062f50ff, 0x042843ff),
            focus: pair(0x176da9ff, 0x85d3ffff),
            rail: pair(0xa7b5c3ff, 0x617080ff),
            active: pair(0x248fddff, 0x76c7feff),
            thumb: pair(0xffffffff, 0x123955ff),
            wash: pair(0xe2f3ffff, 0x254562ff),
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
