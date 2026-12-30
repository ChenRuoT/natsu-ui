//! Five sidebars and composers for the same sessions. A design study: the
//! library is real, the tasks are not.
#![cfg_attr(windows, windows_subsystem = "windows")]
use gpui::{prelude::*, *};
use natsu_ui::{IconName as I, *};
use std::{collections::HashSet, time::Duration};
mod model;
mod parts;
#[cfg(test)]
mod tests;
mod v;
mod w;
mod x;
mod y;
mod z;
use model::*;

type Draw = fn(&mut Study, &mut Window, &mut Context<Study>) -> Div;
pub struct Version {
    letter: &'static str,
    name: &'static str,
    width: f32,
    side: Draw,
    compose: Draw,
    order: fn(&Study) -> Vec<usize>,
}
macro_rules! version {
    ($m:ident, $letter:literal, $name:literal) => {
        Version {
            letter: $letter,
            name: $name,
            width: $m::WIDTH,
            side: $m::side,
            compose: $m::compose,
            order: $m::order,
        }
    };
}
pub const VERSIONS: [Version; 5] = [
    version!(v, "V", "留白"),
    version!(w, "W", "待办"),
    version!(x, "X", "双行"),
    version!(y, "Y", "相连"),
    version!(z, "Z", "树"),
];

pub struct Study {
    focus: FocusHandle,
    pub list: FocusHandle,
    pub draft_focus: FocusHandle,
    pub version: usize,
    pub sessions: Vec<Session>,
    pub active: usize,
    pub draft: SharedString,
    /// Counts messages, so that the field starts over after each.
    pub sent: usize,
    pub said: Vec<(usize, SharedString)>,
    pub project: Option<usize>,
    pub folded: HashSet<usize>,
    pub hovered: Option<usize>,
    pub model: usize,
    pub material: Material,
    /// The switcher is not part of any version.
    pub bar: bool,
}
impl Study {
    pub fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        w.focus(&focus, cx);
        let material = Material::Liquid.resolve();
        material.install(cx);
        Self {
            focus,
            list: cx.focus_handle(),
            draft_focus: cx.focus_handle(),
            version: 0,
            sessions: sessions(),
            active: 1,
            draft: "".into(),
            sent: 0,
            said: vec![],
            project: None,
            folded: HashSet::new(),
            hovered: None,
            model: 0,
            material,
            bar: true,
        }
    }
    pub fn find(&self, id: usize) -> Option<&Session> {
        self.sessions.iter().find(|v| v.id == id)
    }
    pub fn current(&self) -> &Session {
        self.find(self.active).unwrap_or(&self.sessions[0])
    }
    pub fn roots(&self) -> impl DoubleEndedIterator<Item = &Session> {
        self.sessions.iter().filter(|v| v.parent.is_none())
    }
    pub fn keys(&self, w: &Window) -> bool {
        self.list.is_focused(w) && w.last_input_was_keyboard()
    }
    fn edit(&mut self, id: usize, f: impl FnOnce(&mut Session)) {
        if let Some(v) = self.sessions.iter_mut().find(|v| v.id == id) {
            f(v)
        }
    }
    pub fn select(&mut self, id: usize, cx: &mut Context<Self>) {
        self.active = id;
        self.edit(id, |v| v.unread = false);
        cx.notify()
    }
    pub fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let order = (VERSIONS[self.version].order)(self);
        let at = order.iter().position(|id| *id == self.active);
        let next = match at {
            Some(at) => at
                .saturating_add_signed(by)
                .min(order.len().saturating_sub(1)),
            None => 0,
        };
        if let Some(id) = order.get(next) {
            self.select(*id, cx)
        }
    }
    pub fn show(&mut self, version: usize, cx: &mut Context<Self>) {
        self.version = version;
        cx.notify()
    }
    pub fn create(&mut self, cx: &mut Context<Self>) {
        let id = self.sessions.iter().map(|v| v.id).max().unwrap_or(0) + 1;
        let project = self.current().project;
        self.sessions.insert(
            0,
            Session {
                id,
                title: "新会话".into(),
                agent: Agent::Claude,
                project,
                state: State::Idle,
                line: "还没有消息".into(),
                when: "刚刚",
                unread: false,
                branch: "main",
                parent: None,
                ask: None,
                steps: None,
            },
        );
        self.project = None;
        self.folded.remove(&project);
        self.select(id, cx)
    }
    pub fn answer(&mut self, id: usize, ok: bool, cx: &mut Context<Self>) {
        self.edit(id, |v| v.ask = None);
        if ok {
            self.run(id, "正在运行命令", cx)
        } else {
            self.edit(id, |v| {
                v.state = State::Idle;
                v.line = "已拒绝，等你说明".into();
            });
            cx.notify()
        }
    }
    pub fn send(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let id = self.active;
        if self.current().state == State::Running {
            self.edit(id, |v| {
                v.state = State::Idle;
                v.line = "已停止".into();
            });
            return cx.notify();
        }
        let text: SharedString = self.draft.trim().to_owned().into();
        if text.is_empty() {
            return;
        }
        self.said.push((id, text.clone()));
        self.draft = "".into();
        self.sent += 1;
        self.edit(id, |v| {
            v.ask = None;
            if v.title == "新会话" {
                v.title = text;
            }
        });
        self.run(id, "正在思考", cx)
    }
    /// Pretends to work for a while, then reports.
    fn run(&mut self, id: usize, line: &'static str, cx: &mut Context<Self>) {
        self.edit(id, |v| {
            v.state = State::Running;
            v.line = line.into();
            v.steps = None;
            v.when = "刚刚";
        });
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(3200))
                .await;
            this.update(cx, |s, cx| {
                let away = s.active != id;
                s.edit(id, |v| {
                    if v.state == State::Running && v.line == line {
                        v.state = State::Done;
                        v.line = "完成，没有出错".into();
                        v.unread = away;
                    }
                });
                cx.notify()
            })
            .ok();
        })
        .detach();
    }

    fn talk(&self, t: Theme) -> Div {
        let v = self.current();
        let bubble = |text: SharedString| {
            div().flex().justify_end().child(
                div()
                    .max_w(px(460.))
                    .px(px(13.))
                    .py(px(8.))
                    .rounded(px(14.))
                    .bg(t.fill)
                    .child(text),
            )
        };
        let step = |icon, text: &'static str| parts::fact(icon, text, t);
        let page = div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .px(px(26.))
            .pt(px(6.))
            .line_height(px(21.));
        let page = if v.title == "新会话" {
            page
        } else {
            page.child(bubble(
                "笔记本休眠之后，中继断开就再也连不上了。加上重连，并补一个测试。".into(),
            ))
            .child(step(I::Search, "读了 1 个文件，搜索了 1 次"))
            .child(div().child(
                "找到原因了：连接关闭时只清空了状态，之后没有任何代码去重新建立连接。打算这样改：",
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .pl(px(4.))
                    .children(
                        [
                            "断开后按 1 秒、2 秒、4 秒重试，最长间隔 30 秒，并加一点随机偏移",
                            "连接成功后把间隔重置",
                            "应用主动关闭时不再重试",
                        ]
                        .map(|text| {
                            div()
                                .flex()
                                .gap(px(9.))
                                .child(parts::dot(4., t.secondary).mt(px(9.)))
                                .child(text)
                        }),
                    ),
            )
            .child(step(I::Edit, "改了 2 个文件，+48 −6"))
            .child(div().child(
                "重连写好了。新测试会连续断开三次来模拟休眠。接下来运行中继的测试，确认没有影响别的地方。",
            ))
        };
        page.children(
            self.said
                .iter()
                .filter(|(id, _)| *id == v.id)
                .map(|(_, text)| bubble(text.clone())),
        )
        .when(v.state == State::Running, |d| {
            d.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .text_color(t.secondary)
                    .child(Spinner::new())
                    .child(v.line.clone()),
            )
        })
    }
    fn header(&self, w: &Window, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let v = self.current();
        let bar = self.bar.then(|| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(6.))
                .occlude()
                .child(parts::caption(VERSIONS[self.version].name, t))
                .child(
                    Segmented::new(
                        "version",
                        "原型",
                        VERSIONS.iter().map(|v| v.letter).collect::<Vec<_>>(),
                        self.version,
                    )
                    .on_change(cx.listener(|s, i: &usize, _, cx| s.show(*i, cx))),
                )
                .child(
                    parts::icon_button("mode", "切换浅色和深色", I::Sun)
                        .on_click(|_, _, cx| flip(cx)),
                )
                .child(
                    parts::icon_button("start-over", "恢复示例", I::Reset).on_click(cx.listener(
                        |s, _, w, cx| {
                            let version = s.version;
                            *s = Self::new(w, cx);
                            s.show(version, cx)
                        },
                    )),
                )
        });
        div()
            .relative()
            .flex_none()
            .h(px(52.))
            .pl(px(26.))
            .pr(px(if cfg!(windows) { 126. } else { 14. }))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(parts::caption(PROJECTS[v.project], t).flex_none())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(v.title.clone()),
            )
            .children(bar)
            .when(cfg!(windows), |d| d.child(caption_buttons(w, t)))
    }
}
fn flip(cx: &mut App) {
    let t = cx.theme();
    let dark = t.mode == Mode::Dark;
    t.with_mode(if dark { Mode::Light } else { Mode::Dark })
        .install(cx)
}
/// Windows hit-tests these as the system buttons.
fn caption_buttons(w: &Window, t: Theme) -> Div {
    let line = |width: f32, height: f32| div().w(px(width)).h(px(height));
    let button = |id, name: &'static str, area, glyph: AnyElement| {
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(name)
            .w(px(38.))
            .h(px(30.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.))
            .hover(move |s| s.bg(t.fill_hover))
            .window_control_area(area)
            .child(glyph)
    };
    let side = if w.is_maximized() { 8. } else { 10. };
    div()
        .absolute()
        .right(px(6.))
        .top(px(8.))
        .flex()
        .occlude()
        .child(button(
            "minimize",
            "最小化",
            WindowControlArea::Min,
            line(10., 1.).bg(t.secondary).into_any_element(),
        ))
        .child(button(
            "maximize",
            "最大化",
            WindowControlArea::Max,
            line(side, side)
                .border_1()
                .rounded(px(2.))
                .border_color(t.secondary)
                .into_any_element(),
        ))
        .child(button(
            "close-window",
            "关闭",
            WindowControlArea::Close,
            Icon::new(I::Close).small().into_any_element(),
        ))
}
impl Render for Study {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let version = &VERSIONS[self.version];
        let joined = version.letter == "Y";
        let over = version.letter == "Z";
        let side = (version.side)(self, w, cx);
        let compose = (version.compose)(self, w, cx);
        let page = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(self.header(w, cx))
            .child(
                div().flex_1().min_h_0().child(
                    ScrollArea::new(("talk", self.active), "对话")
                        .child(self.talk(t).pb(px(if over { 190. } else { 20. }))),
                ),
            )
            .child(compose);
        // The row runs into the page, so the glass has to reach it.
        let frame = if joined {
            div()
                .relative()
                .size_full()
                .flex()
                .child(
                    div().absolute().inset_0().child(
                        Panel::new(self.material)
                            .sheet()
                            .flush()
                            .round(px(0.))
                            .frost(0.6),
                    ),
                )
                .child(
                    div()
                        .relative()
                        .w(px(version.width))
                        .flex_none()
                        .h_full()
                        .child(side),
                )
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .py(px(8.))
                        .pr(px(8.))
                        .child(page.rounded(px(14.)).overflow_hidden().bg(t.panel)),
                )
        } else {
            div()
                .relative()
                .size_full()
                .flex()
                .child(
                    div()
                        .w(px(version.width + 8.))
                        .flex_none()
                        .h_full()
                        .p(px(8.))
                        .pr_0()
                        .child(Panel::new(self.material).expanded().frost(0.66).child(side)),
                )
                .child(page)
        };
        let garden = HydrangeaGarden::new("garden").strength(0.9);
        focus_scope(&self.focus, false)
            .on_key_down(cx.listener(|s, e: &KeyDownEvent, _, cx| {
                let m = e.keystroke.modifiers;
                if !m.control {
                    return;
                }
                match e.keystroke.key.as_str() {
                    "l" => flip(cx),
                    k => match k.parse::<usize>() {
                        Ok(i @ 1..=5) => s.show(i - 1, cx),
                        _ => return,
                    },
                }
                cx.stop_propagation()
            }))
            .size_full()
            .relative()
            .overflow_hidden()
            .font(t.face.font())
            .text_size(BODY)
            .text_color(t.text)
            .bg(t.canvas)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .bottom_0()
                    .w(px(version.width + 34.))
                    .child(garden.feather(Edges {
                        right: px(44.),
                        ..Default::default()
                    })),
            )
            .child(frame)
    }
}

/// `--capture DIR [LETTER]` writes every version, light and dark.
fn main() {
    let mut args = std::env::args().skip(1);
    let dir = (args.next().as_deref() == Some("--capture"))
        .then(|| std::path::PathBuf::from(args.next().unwrap_or_else(|| ".".into())));
    let only = args.next();
    Application::with_platform(gpui_platform::current_platform(false))
        .with_assets(natsu_ui::Assets)
        .run(move |cx| {
            Theme::glacier(Mode::Light)
                .with_face(Face::installed(cx)[0])
                .install(cx);
            let dims = size(px(1080.), px(700.));
            let handle = cx
                .open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                            None, dims, cx,
                        ))),
                        show: dir.is_none(),
                        focus: dir.is_none(),
                        titlebar: Some(TitlebarOptions {
                            title: Some("Natsu   ·   侧栏原型".into()),
                            appears_transparent: true,
                            ..Default::default()
                        }),
                        window_min_size: Some(size(px(860.), px(560.))),
                        ..Default::default()
                    },
                    |w, cx| cx.new(|cx| Study::new(w, cx)),
                )
                .unwrap();
            let Some(dir) = dir else {
                cx.on_window_closed(|cx, _| {
                    if cx.windows().is_empty() {
                        cx.quit()
                    }
                })
                .detach();
                return cx.activate(true);
            };
            cx.set_reduce_motion(true);
            let raw: AnyWindowHandle = handle.into();
            cx.spawn(async move |cx| {
                raw.update(cx, |_, w, _| w.resize(dims)).unwrap();
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                for (mode, label) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
                    cx.update(|cx| cx.theme().with_mode(mode).install(cx));
                    for (i, v) in VERSIONS.iter().enumerate() {
                        if only.as_deref().is_some_and(|l| l != v.letter) {
                            continue;
                        }
                        // A question, a running task, and what only the pointer shows.
                        let scenes: &[(&str, usize)] = if v.letter != "V" {
                            &[("", 1), ("-running", 2)]
                        } else {
                            &[("", 1), ("-hover", 1)]
                        };
                        for (scene, active) in scenes {
                            handle
                                .update(cx, |s, w, cx| {
                                    *s = Study::new(w, cx);
                                    s.bar = false;
                                    s.version = i;
                                    s.active = *active;
                                    cx.notify()
                                })
                                .unwrap();
                            let image = raw
                                .update(cx, |_, w, cx| {
                                    w.draw(cx).clear(cx);
                                    // Away from the picture, or on the second row.
                                    let at = if *scene == "-hover" {
                                        (120., 128.)
                                    } else {
                                        (-90., -90.)
                                    };
                                    let moved = MouseMoveEvent {
                                        position: point(px(at.0), px(at.1)),
                                        ..Default::default()
                                    };
                                    w.dispatch_event(PlatformInput::MouseMove(moved), cx);
                                    w.draw(cx).clear(cx);
                                    w.render_to_image().unwrap()
                                })
                                .unwrap();
                            image
                                .save(dir.join(format!("{}-{label}{scene}.png", v.letter)))
                                .unwrap();
                        }
                    }
                }
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
}
