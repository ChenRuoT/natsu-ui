use crate::ActiveTheme;
use gpui::{App, AssetSource, Hsla, SharedString, Window, prelude::*, px, svg};
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconName {
    Add,
    Minus,
    Alert,
    Window,
    Archive,
    Back,
    Close,
    Success,
    Check,
    Down,
    Up,
    Dot,
    Clock,
    Activity,
    Dashboard,
    Trash,
    Eye,
    File,
    Folder,
    Inbox,
    Keyboard,
    More,
    Package,
    Palette,
    Sidebar,
    Edit,
    Pin,
    Play,
    Reset,
    Search,
    Sliders,
    Lock,
    Square,
    StarFilled,
    Star,
}
impl IconName {
    pub const ALL: [Self; 35] = [
        Self::Add,
        Self::Minus,
        Self::Alert,
        Self::Window,
        Self::Archive,
        Self::Back,
        Self::Close,
        Self::Success,
        Self::Check,
        Self::Down,
        Self::Up,
        Self::Dot,
        Self::Clock,
        Self::Activity,
        Self::Dashboard,
        Self::Trash,
        Self::Eye,
        Self::File,
        Self::Folder,
        Self::Inbox,
        Self::Keyboard,
        Self::More,
        Self::Package,
        Self::Palette,
        Self::Sidebar,
        Self::Edit,
        Self::Pin,
        Self::Play,
        Self::Reset,
        Self::Search,
        Self::Sliders,
        Self::Lock,
        Self::Square,
        Self::StarFilled,
        Self::Star,
    ];
    pub fn path(self) -> &'static str {
        match self {
            Self::Add => "natsu-ui/add-01.svg",
            Self::Minus => "natsu-ui/minus-sign.svg",
            Self::Alert => "natsu-ui/alert-circle.svg",
            Self::Window => "natsu-ui/app-window.svg",
            Self::Archive => "natsu-ui/archive.svg",
            Self::Back => "natsu-ui/arrow-left.svg",
            Self::Close => "natsu-ui/cancel-01.svg",
            Self::Success => "natsu-ui/check-circle-2.svg",
            Self::Check => "natsu-ui/check.svg",
            Self::Down => "natsu-ui/chevron-down-2.svg",
            Self::Up => "natsu-ui/chevron-up.svg",
            Self::Dot => "natsu-ui/circle-dot.svg",
            Self::Clock => "natsu-ui/clock.svg",
            Self::Activity => "natsu-ui/command-visualize.svg",
            Self::Dashboard => "natsu-ui/dashboard.svg",
            Self::Trash => "natsu-ui/delete-02.svg",
            Self::Eye => "natsu-ui/eye.svg",
            Self::File => "natsu-ui/file.svg",
            Self::Folder => "natsu-ui/folder-01.svg",
            Self::Inbox => "natsu-ui/inbox-hi.svg",
            Self::Keyboard => "natsu-ui/keyboard.svg",
            Self::More => "natsu-ui/more-horizontal.svg",
            Self::Package => "natsu-ui/package.svg",
            Self::Palette => "natsu-ui/palette.svg",
            Self::Sidebar => "natsu-ui/panel-left.svg",
            Self::Edit => "natsu-ui/pencil-edit.svg",
            Self::Pin => "natsu-ui/pin.svg",
            Self::Play => "natsu-ui/play.svg",
            Self::Reset => "natsu-ui/refresh-cw.svg",
            Self::Search => "natsu-ui/search-01.svg",
            Self::Sliders => "natsu-ui/sliders.svg",
            Self::Lock => "natsu-ui/square-lock.svg",
            Self::Square => "natsu-ui/square.svg",
            Self::StarFilled => "natsu-ui/star-filled.svg",
            Self::Star => "natsu-ui/star.svg",
        }
    }
}

pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        let bytes: &'static [u8] = match path {
            "natsu-ui/add-01.svg" => include_bytes!("../assets/icons/add-01.svg"),
            "natsu-ui/minus-sign.svg" => include_bytes!("../assets/icons/minus-sign.svg"),
            "natsu-ui/alert-circle.svg" => include_bytes!("../assets/icons/alert-circle.svg"),
            "natsu-ui/app-window.svg" => include_bytes!("../assets/icons/app-window.svg"),
            "natsu-ui/archive.svg" => include_bytes!("../assets/icons/archive.svg"),
            "natsu-ui/arrow-left.svg" => include_bytes!("../assets/icons/arrow-left.svg"),
            "natsu-ui/cancel-01.svg" => include_bytes!("../assets/icons/cancel-01.svg"),
            "natsu-ui/check-circle-2.svg" => include_bytes!("../assets/icons/check-circle-2.svg"),
            "natsu-ui/check.svg" => include_bytes!("../assets/icons/check.svg"),
            "natsu-ui/chevron-down-2.svg" => include_bytes!("../assets/icons/chevron-down-2.svg"),
            "natsu-ui/chevron-up.svg" => include_bytes!("../assets/icons/chevron-up.svg"),
            "natsu-ui/circle-dot.svg" => include_bytes!("../assets/icons/circle-dot.svg"),
            "natsu-ui/clock.svg" => include_bytes!("../assets/icons/clock.svg"),
            "natsu-ui/command-visualize.svg" => {
                include_bytes!("../assets/icons/command-visualize.svg")
            }
            "natsu-ui/dashboard.svg" => include_bytes!("../assets/icons/dashboard.svg"),
            "natsu-ui/delete-02.svg" => include_bytes!("../assets/icons/delete-02.svg"),
            "natsu-ui/eye.svg" => include_bytes!("../assets/icons/eye.svg"),
            "natsu-ui/file.svg" => include_bytes!("../assets/icons/file.svg"),
            "natsu-ui/folder-01.svg" => include_bytes!("../assets/icons/folder-01.svg"),
            "natsu-ui/inbox-hi.svg" => include_bytes!("../assets/icons/inbox-hi.svg"),
            "natsu-ui/keyboard.svg" => include_bytes!("../assets/icons/keyboard.svg"),
            "natsu-ui/more-horizontal.svg" => include_bytes!("../assets/icons/more-horizontal.svg"),
            "natsu-ui/package.svg" => include_bytes!("../assets/icons/package.svg"),
            "natsu-ui/palette.svg" => include_bytes!("../assets/icons/palette.svg"),
            "natsu-ui/panel-left.svg" => include_bytes!("../assets/icons/panel-left.svg"),
            "natsu-ui/pencil-edit.svg" => include_bytes!("../assets/icons/pencil-edit.svg"),
            "natsu-ui/pin.svg" => include_bytes!("../assets/icons/pin.svg"),
            "natsu-ui/play.svg" => include_bytes!("../assets/icons/play.svg"),
            "natsu-ui/refresh-cw.svg" => include_bytes!("../assets/icons/refresh-cw.svg"),
            "natsu-ui/search-01.svg" => include_bytes!("../assets/icons/search-01.svg"),
            "natsu-ui/sliders.svg" => include_bytes!("../assets/icons/sliders.svg"),
            "natsu-ui/square-lock.svg" => include_bytes!("../assets/icons/square-lock.svg"),
            "natsu-ui/square.svg" => include_bytes!("../assets/icons/square.svg"),
            "natsu-ui/star-filled.svg" => include_bytes!("../assets/icons/star-filled.svg"),
            "natsu-ui/star.svg" => include_bytes!("../assets/icons/star.svg"),
            _ => return Ok(None),
        };
        Ok(Some(Cow::Borrowed(bytes)))
    }
    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(IconName::ALL
            .into_iter()
            .map(IconName::path)
            .filter(|p| p.starts_with(path))
            .map(Into::into)
            .collect())
    }
}

#[derive(IntoElement)]
pub struct Icon {
    path: SharedString,
    tint: Option<Hsla>,
    size: f32,
    turned: bool,
}
impl Icon {
    pub fn new(name: IconName) -> Self {
        Self::custom(name.path())
    }
    pub fn custom(path: impl Into<SharedString>) -> Self {
        Self {
            path: path.into(),
            tint: None,
            size: 16.,
            turned: false,
        }
    }
    pub fn small(mut self) -> Self {
        self.size = 13.;
        self
    }
    pub fn large(mut self) -> Self {
        self.size = 21.;
        self
    }
    /// A quarter turn back, e.g. a down chevron that points into a submenu.
    pub(crate) fn turned(mut self) -> Self {
        self.turned = true;
        self
    }
    pub(crate) fn ink(mut self, ink: Hsla) -> Self {
        self.tint = Some(ink);
        self
    }
}
impl RenderOnce for Icon {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        svg()
            .path(self.path)
            .flex_none()
            .size(px(self.size))
            .when(self.turned, |icon| {
                icon.with_transformation(gpui::Transformation::rotate(gpui::radians(
                    -std::f32::consts::FRAC_PI_2,
                )))
            })
            .text_color(self.tint.unwrap_or(cx.theme().text))
    }
}
