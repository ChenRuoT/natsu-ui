//! Made-up sessions. Nothing here starts a real task.
use gpui::SharedString;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Waiting,
    Running,
    Done,
    Failed,
    Idle,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Agent {
    Claude,
    Codex,
    Gemini,
}
impl Agent {
    pub fn name(self) -> &'static str {
        match self {
            Self::Claude => "Claude",
            Self::Codex => "Codex",
            Self::Gemini => "Gemini",
        }
    }
}
pub const PROJECTS: [&str; 3] = ["natsu", "natsu-ui", "website"];

#[derive(Clone)]
pub struct Session {
    pub id: usize,
    pub title: SharedString,
    pub agent: Agent,
    pub project: usize,
    pub state: State,
    /// What it does right now, or how it ended.
    pub line: SharedString,
    pub when: &'static str,
    pub unread: bool,
    pub branch: &'static str,
    pub parent: Option<usize>,
    /// The command it wants to run.
    pub ask: Option<&'static str>,
    pub steps: Option<(u32, u32)>,
}

/// The made-up sessions, latest first.
pub const RECENT: [usize; 9] = [1, 5, 2, 7, 3, 6, 8, 4, 11];
/// Where a session stands among the latest. New ones come first.
pub fn age(id: usize) -> usize {
    RECENT.iter().position(|v| *v == id).map_or(0, |i| i + 1)
}

pub fn sessions() -> Vec<Session> {
    use Agent::*;
    use State::*;
    let s = |id, title: &'static str, agent, project, state, line: &'static str, when, branch| {
        Session {
            id,
            title: title.into(),
            agent,
            project,
            state,
            line: line.into(),
            when,
            unread: false,
            branch,
            parent: None,
            ask: None,
            steps: None,
        }
    };
    vec![
        Session {
            ask: Some("cargo nextest run -p natsu-core relay"),
            ..s(
                1,
                "接回断开的中继连接",
                Claude,
                0,
                Waiting,
                "想运行中继测试",
                "刚刚",
                "relay-backoff",
            )
        },
        Session {
            steps: Some((3, 5)),
            ..s(
                2,
                "登录页重构",
                Claude,
                0,
                Running,
                "正在运行 cargo test",
                "4 分钟",
                "feat/login",
            )
        },
        Session {
            unread: true,
            ..s(
                3,
                "Why is the CI archive step failing on Windows runners",
                Codex,
                0,
                Done,
                "找到原因：路径超过 260 个字符",
                "14:32",
                "ci-archive",
            )
        },
        s(
            4,
            "整理设置页文案",
            Gemini,
            0,
            Idle,
            "改了 18 处用词",
            "昨天",
            "copy-pass",
        ),
        Session {
            steps: Some((1, 4)),
            ..s(
                5,
                "日历的键盘导航",
                Codex,
                1,
                Running,
                "正在修改 src/date.rs",
                "1 分钟",
                "calendar-keys",
            )
        },
        Session {
            unread: true,
            ..s(
                6,
                "浮层阴影在浅色下发灰",
                Claude,
                1,
                Done,
                "已提交 3 处修改",
                "13:05",
                "soft-shadow",
            )
        },
        Session {
            ask: Some("cwebp -q 82 public/hero/*.png"),
            ..s(
                7,
                "Compress hero images",
                Codex,
                2,
                Waiting,
                "想覆盖 6 张原图",
                "2 分钟",
                "hero-webp",
            )
        },
        s(
            8,
            "部署检查偶尔失败",
            Claude,
            2,
            Failed,
            "第 4 步超时",
            "11:48",
            "flaky-deploy",
        ),
        s(
            11,
            "0.6 更新说明",
            Gemini,
            2,
            Idle,
            "草稿写好了",
            "周一",
            "notes-0.6",
        ),
        Session {
            parent: Some(2),
            ..s(
                9,
                "补充测试",
                Codex,
                0,
                Running,
                "正在写 login.test.ts",
                "2 分钟",
                "feat/login",
            )
        },
        Session {
            parent: Some(2),
            ..s(
                10,
                "核对无障碍名称",
                Gemini,
                0,
                Done,
                "没有发现问题",
                "刚刚",
                "feat/login",
            )
        },
    ]
}
