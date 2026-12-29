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
    Copy,
    Calendar,
    Settings,
    Bell,
    Link,
    Command,
    Hidden,
    Download,
    Forward,
    Sort,
    Attach,
    Sun,
    User,
    Branch,
    Terminal,
    Globe,
    External,
    Undo,
    Sparkles,
    Upload,
    List,
    FolderOpen,
}
impl IconName {
    pub const ALL: [Self; 57] = [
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
        Self::Copy,
        Self::Calendar,
        Self::Settings,
        Self::Bell,
        Self::Link,
        Self::Command,
        Self::Hidden,
        Self::Download,
        Self::Forward,
        Self::Sort,
        Self::Attach,
        Self::Sun,
        Self::User,
        Self::Branch,
        Self::Terminal,
        Self::Globe,
        Self::External,
        Self::Undo,
        Self::Sparkles,
        Self::Upload,
        Self::List,
        Self::FolderOpen,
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
            Self::Copy => "natsu-ui/copy-01.svg",
            Self::Calendar => "natsu-ui/calendar-03.svg",
            Self::Settings => "natsu-ui/settings-01.svg",
            Self::Bell => "natsu-ui/notification-03.svg",
            Self::Link => "natsu-ui/link-01.svg",
            Self::Command => "natsu-ui/command.svg",
            Self::Hidden => "natsu-ui/view-off-slash.svg",
            Self::Download => "natsu-ui/download-04.svg",
            Self::Forward => "natsu-ui/arrow-right-02.svg",
            Self::Sort => "natsu-ui/sorting-05.svg",
            Self::Attach => "natsu-ui/attachment-01.svg",
            Self::Sun => "natsu-ui/sun-03.svg",
            Self::User => "natsu-ui/account-user.svg",
            Self::Branch => "natsu-ui/git-branch.svg",
            Self::Terminal => "natsu-ui/terminal.svg",
            Self::Globe => "natsu-ui/globe.svg",
            Self::External => "natsu-ui/external-link.svg",
            Self::Undo => "natsu-ui/undo.svg",
            Self::Sparkles => "natsu-ui/sparkles.svg",
            Self::Upload => "natsu-ui/cloud-upload.svg",
            Self::List => "natsu-ui/list-bullet.svg",
            Self::FolderOpen => "natsu-ui/folder-open.svg",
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
            "natsu-ui/copy-01.svg" => include_bytes!("../assets/icons/copy-01.svg"),
            "natsu-ui/calendar-03.svg" => include_bytes!("../assets/icons/calendar-03.svg"),
            "natsu-ui/settings-01.svg" => include_bytes!("../assets/icons/settings-01.svg"),
            "natsu-ui/notification-03.svg" => include_bytes!("../assets/icons/notification-03.svg"),
            "natsu-ui/link-01.svg" => include_bytes!("../assets/icons/link-01.svg"),
            "natsu-ui/command.svg" => include_bytes!("../assets/icons/command.svg"),
            "natsu-ui/view-off-slash.svg" => include_bytes!("../assets/icons/view-off-slash.svg"),
            "natsu-ui/download-04.svg" => include_bytes!("../assets/icons/download-04.svg"),
            "natsu-ui/arrow-right-02.svg" => include_bytes!("../assets/icons/arrow-right-02.svg"),
            "natsu-ui/sorting-05.svg" => include_bytes!("../assets/icons/sorting-05.svg"),
            "natsu-ui/attachment-01.svg" => include_bytes!("../assets/icons/attachment-01.svg"),
            "natsu-ui/sun-03.svg" => include_bytes!("../assets/icons/sun-03.svg"),
            "natsu-ui/account-user.svg" => include_bytes!("../assets/icons/account-user.svg"),
            "natsu-ui/git-branch.svg" => include_bytes!("../assets/icons/git-branch.svg"),
            "natsu-ui/terminal.svg" => include_bytes!("../assets/icons/terminal.svg"),
            "natsu-ui/globe.svg" => include_bytes!("../assets/icons/globe.svg"),
            "natsu-ui/external-link.svg" => include_bytes!("../assets/icons/external-link.svg"),
            "natsu-ui/undo.svg" => include_bytes!("../assets/icons/undo.svg"),
            "natsu-ui/sparkles.svg" => include_bytes!("../assets/icons/sparkles.svg"),
            "natsu-ui/cloud-upload.svg" => include_bytes!("../assets/icons/cloud-upload.svg"),
            "natsu-ui/list-bullet.svg" => include_bytes!("../assets/icons/list-bullet.svg"),
            "natsu-ui/folder-open.svg" => include_bytes!("../assets/icons/folder-open.svg"),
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
    turn: f32,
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
            turn: 0.,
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
    /// Rotate by quarter turns, clockwise. A down chevron points right at -1.
    pub fn turn(mut self, quarters: f32) -> Self {
        self.turn = quarters;
        self
    }
    pub fn ink(mut self, ink: Hsla) -> Self {
        self.tint = Some(ink);
        self
    }
}
impl From<IconName> for Icon {
    fn from(name: IconName) -> Self {
        Self::new(name)
    }
}
impl RenderOnce for Icon {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        svg()
            .path(self.path)
            .flex_none()
            .size(px(self.size))
            .when(self.turn != 0., |icon| {
                icon.with_transformation(gpui::Transformation::rotate(gpui::radians(
                    self.turn * std::f32::consts::FRAC_PI_2,
                )))
            })
            .text_color(self.tint.unwrap_or(cx.theme().text))
    }
}
