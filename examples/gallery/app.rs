use super::*;
use natsu_ui::IconName as I;

pub const PAGES: [(&str, &str, I); 8] = [
    ("组件总览", "Overview", I::Dashboard),
    ("按钮与操作", "Actions", I::Play),
    ("选择与调节", "Selection", I::Sliders),
    ("布局与表单", "Layout & fields", I::Window),
    ("状态与反馈", "Feedback", I::Activity),
    ("浮层与菜单", "Overlays", I::Package),
    ("图标库", "Icon library", I::Star),
    ("光影实验室", "Glass lab", I::Palette),
];
pub const COLORS: [(&str, &str); 11] = [
    ("冰川蓝", "Glacier"),
    ("深海蓝", "Ocean"),
    ("青瓷", "Celadon"),
    ("朱墨", "Cinnabar"),
    ("鸢尾", "Iris"),
    ("青柠", "Lime"),
    ("蔷薇", "Rose"),
    ("琥珀", "Amber"),
    ("石墨", "Slate"),
    ("薄荷", "Mint"),
    ("薄雾", "Mist"),
];

pub struct Gallery {
    pub focus: FocusHandle,
    pub page: usize,
    pub en: bool,
    pub material: Material,
    pub frost: f32,
    pub notify: bool,
    pub pause: bool,
    pub checked: bool,
    pub partial: bool,
    pub counter: i32,
    pub selected: usize,
    pub choice: usize,
    pub range: f32,
    pub favorite: bool,
    pub status: usize,
    pub dialog: bool,
    pub pop: Option<Point<Pixels>>,
    pub loading: bool,
    pub runs: u32,
    pub fraction: f32,
    pub message: Option<SharedString>,
    pub picked: I,
    pub zoom: f32,
    pub epoch: u64,
    pub offset: Point<Pixels>,
    pub grab: Option<Point<Pixels>>,
    family: SharedString,
}
impl Gallery {
    pub fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        w.focus(&focus, cx);
        Self {
            focus,
            page: 0,
            en: false,
            material: Material::Liquid.resolve(),
            frost: 0.55,
            notify: true,
            pause: false,
            checked: true,
            partial: true,
            counter: 3,
            selected: 1,
            choice: 0,
            range: 0.64,
            favorite: false,
            status: 1,
            dialog: false,
            pop: None,
            loading: false,
            runs: 0,
            fraction: 0.,
            message: None,
            picked: I::Palette,
            zoom: 1.,
            epoch: 0,
            offset: Point::default(),
            grab: None,
            family: family(cx),
        }
    }
    pub fn s(&self, cn: &'static str, en: &'static str) -> &'static str {
        if self.en { en } else { cn }
    }
    pub fn color(&self, a: Accent) -> &'static str {
        let (cn, en) = COLORS[a as usize];
        self.s(cn, en)
    }
    pub fn activate(&mut self, i: usize, cx: &mut Context<Self>) {
        self.page = i;
        self.offset = Point::default();
        self.grab = None;
        self.pop = None;
        self.dialog = false;
        self.message = None;
        cx.notify()
    }
    pub fn reset(&mut self, cx: &mut Context<Self>) {
        self.epoch += 1;
        self.offset = Point::default();
        self.grab = None;
        self.runs = 0;
        self.fraction = 0.;
        self.notify = true;
        self.checked = true;
        self.partial = true;
        self.counter = 3;
        self.selected = 1;
        self.choice = 0;
        self.range = 0.64;
        self.status = 1;
        self.loading = false;
        self.favorite = false;
        self.material = Material::Liquid.resolve();
        self.frost = 0.55;
        self.pause = false;
        self.picked = I::Palette;
        self.pop = None;
        self.dialog = false;
        self.message = None;
        self.material.install(cx);
        Theme::glacier(cx.theme().mode).install(cx);
        cx.notify()
    }
    pub fn run(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }
        self.loading = true;
        self.epoch += 1;
        self.fraction = 0.;
        self.message = None;
        let epoch = self.epoch;
        let start = cx.background_executor().now();
        cx.notify();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(75))
                    .await;
                let elapsed = cx
                    .background_executor()
                    .now()
                    .duration_since(start)
                    .as_secs_f32();
                let keep = this
                    .update(cx, |s, cx| {
                        if s.epoch != epoch {
                            return false;
                        }
                        s.fraction = (elapsed / 1.35).min(1.);
                        if s.fraction >= 1. {
                            s.loading = false;
                            s.runs += 1;
                            if s.notify {
                                s.message = Some(
                                    format!("{}  ·  {}", s.s("模拟完成", "Completed"), s.runs)
                                        .into(),
                                )
                            }
                        }
                        cx.notify();
                        s.loading
                    })
                    .unwrap_or(false);
                if !keep {
                    break;
                }
            }
        })
        .detach();
    }

    fn sidebar(&self, compact: bool, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let mut nav = div()
            .w_full()
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .px(px(8.))
            .pt(px(14.))
            .pb(px(12.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(8.))
                    .h(px(30.))
                    .child(logo())
                    .child(
                        div()
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Natsu UI"),
                    ),
            )
            .child(div().h(px(if compact { 8. } else { 16. })));
        for (i, (cn, en, icon)) in PAGES.iter().copied().enumerate() {
            if !compact && (i == 1 || i == 7) {
                let text = if i == 1 {
                    self.s("控件", "Components")
                } else {
                    self.s("材质", "Material")
                };
                nav = nav.child(
                    div()
                        .pl(px(10.))
                        .mt(px(16.))
                        .mb(px(6.))
                        .child(SectionLabel::new(text)),
                );
            }
            nav = nav.child(
                div().mb(px(if compact { 0. } else { 2. })).child(
                    NavItem::new(("nav", i), self.s(cn, en), icon)
                        .selected(self.page == i)
                        .on_click(cx.listener(move |s, _, _, cx| s.activate(i, cx))),
                ),
            );
        }
        let lang = self.s("English", "简体中文");
        nav.child(div().flex_1()).child(
            div()
                .px(px(10.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(CONTROL)
                                .child(self.s("减少动效", "Still mode")),
                        )
                        .child(
                            Switch::new(
                                "motion",
                                self.s("减少动效", "Reduce motion"),
                                cx.reduce_motion(),
                            )
                            .on_change(cx.listener(
                                |_, v: &bool, _, cx| {
                                    cx.set_reduce_motion(*v);
                                    cx.notify()
                                },
                            )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            // Its label, not its hover shape, meets the column edge.
                            div()
                                .ml(px(-14.))
                                .child(Button::new("lang", lang).ghost().on_click(cx.listener(
                                    |s, _, _, cx| {
                                        s.en = !s.en;
                                        cx.notify()
                                    },
                                ))),
                        )
                        .child(
                            div()
                                .text_size(CAPTION)
                                .text_color(t.secondary)
                                .child(concat!("v", env!("CARGO_PKG_VERSION"))),
                        ),
                ),
        )
    }
    fn header(&self, w: &Window, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let (cn, en, _) = PAGES[self.page];
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .h(px(60.))
            .pr(px(if cfg!(windows) { 132. } else { 14. }))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(
                div()
                    .text_size(px(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.s(cn, en)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .occlude()
                    .child(
                        IconButton::new("reset", self.s("重置示例", "Reset examples"), I::Reset)
                            .on_click(cx.listener(|s, _, _, cx| s.reset(cx))),
                    )
                    .child(
                        Segmented::new(
                            "mode",
                            self.s("外观", "Appearance"),
                            [self.s("浅色", "Light"), self.s("深色", "Dark")],
                            usize::from(t.mode == Mode::Dark),
                        )
                        .on_change(move |i, _, cx| {
                            Theme::new(if *i == 0 { Mode::Light } else { Mode::Dark }, t.accent)
                                .install(cx)
                        }),
                    ),
            )
            .when(cfg!(windows), |v| v.child(self.caption(w, t)))
    }
    /// Windows hit-tests these as the system buttons, Snap Layouts included.
    fn caption(&self, w: &Window, t: Theme) -> Div {
        let line = |width: f32, height: f32| div().w(px(width)).h(px(height));
        let button = |id, name: &'static str, area, glyph: AnyElement| {
            let close = matches!(area, WindowControlArea::Close);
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
                .hover(move |s| {
                    s.bg(if close {
                        t.danger.opacity(0.22)
                    } else {
                        t.fill_hover
                    })
                })
                .window_control_area(area)
                .child(glyph)
        };
        let full = w.is_maximized();
        div()
            .absolute()
            .top(px(15.))
            .right(px(0.))
            .flex()
            .occlude()
            .child(button(
                "minimize",
                self.s("最小化", "Minimize"),
                WindowControlArea::Min,
                line(10., 1.).bg(t.secondary).into_any_element(),
            ))
            .child(button(
                "maximize",
                if full {
                    self.s("还原", "Restore")
                } else {
                    self.s("最大化", "Maximize")
                },
                WindowControlArea::Max,
                line(if full { 8. } else { 10. }, if full { 8. } else { 10. })
                    .border_1()
                    .rounded(px(2.))
                    .border_color(t.secondary)
                    .into_any_element(),
            ))
            .child(button(
                "close-window",
                self.s("关闭", "Close"),
                WindowControlArea::Close,
                Icon::new(I::Close).small().into_any_element(),
            ))
    }
}

/// The first installed face with real weights. Microsoft YaHei only has a bold.
fn family(cx: &App) -> SharedString {
    let names = cx.text_system().all_font_names();
    ["Noto Sans SC", "MiSans", "HarmonyOS Sans SC", "PingFang SC"]
        .into_iter()
        .find(|want| names.iter().any(|name| name == want))
        .unwrap_or(if cfg!(windows) {
            "Microsoft YaHei UI"
        } else {
            "system-ui"
        })
        .into()
}

impl Render for Gallery {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let compact = w.viewport_size().height < px(580.);
        if matches!(self.page, 0 | 7) {
            self.move_panel(self.offset, w);
        }
        let body = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .pl(px(20.))
            .pr(px(8.))
            .child(self.header(w, cx))
            .child(
                div().min_h_0().flex_1().child(
                    ScrollArea::new(("page", self.page), self.s("陈列内容", "Gallery content"))
                        .child(self.content(cx).pb(px(20.))),
                ),
            );
        let side = div()
            .w(px(188.))
            .h_full()
            .flex_none()
            .p(px(8.))
            .pr_0()
            .child(
                Panel::new(self.material)
                    .expanded()
                    .frost(0.40 + 0.5 * self.frost)
                    .child(
                        div()
                            .id("side-scroll")
                            .size_full()
                            .overflow_y_scroll()
                            .child(
                                div()
                                    .w_full()
                                    .h_full()
                                    .min_h(px(424.))
                                    .child(self.sidebar(compact, cx)),
                            ),
                    ),
            );
        let mut view = focus_scope(&self.focus, false)
            .size_full()
            .relative()
            .overflow_hidden()
            .font_family(self.family.clone())
            .text_size(BODY)
            .text_color(t.text)
            .bg(t.canvas)
            .child(
                // The window's light sits behind the navigation and fades out
                // before the first line of text.
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .bottom_0()
                    .w(px(212.))
                    .child(
                        HydrangeaGarden::new("garden")
                            .paused(self.pause)
                            .feather(Edges {
                                right: px(44.),
                                ..Default::default()
                            })
                            .activity(if self.loading || self.dialog || self.pop.is_some() {
                                0.6
                            } else {
                                0.
                            })
                            .strength(0.9),
                    ),
            )
            .child(div().relative().size_full().flex().child(side).child(body));
        if self.dialog {
            view = view.child(
                Dialog::new(
                    "dialog",
                    self.s("清空模拟记录？", "Clear the demo history?"),
                    self.s(
                        "只重置本次陈列的运行次数，其他控件会保留当前值。",
                        "Only the run counter changes. The controls keep their values.",
                    ),
                    self.s("清空记录", "Clear history"),
                    self.s("取消", "Cancel"),
                    cx.listener(|s, ok: &bool, _, cx| {
                        s.dialog = false;
                        if *ok {
                            s.runs = 0;
                            s.fraction = 0.;
                            s.epoch += 1;
                            s.loading = false;
                        }
                        s.message = Some(
                            if *ok {
                                s.s("记录已清空", "History cleared")
                            } else {
                                s.s("已取消", "Cancelled")
                            }
                            .into(),
                        );
                        cx.notify();
                    }),
                )
                .destructive(),
            );
        }
        if let Some(at) = self.pop {
            let title = self.s("快速外观设置", "Quick appearance");
            view = view.child(
                Popover::new("preferences", at, title, {
                    let dismiss = cx.listener(|s, _: &(), _, cx| {
                        s.pop = None;
                        cx.notify()
                    });
                    move |w, cx| dismiss(&(), w, cx)
                })
                .child(self.swatches(cx, false))
                .child(self.frost_control(cx))
                .done(self.s("完成", "Done")),
            );
        }
        view
    }
}
fn logo() -> impl IntoElement {
    canvas(
        |_, _, _| {},
        |b, _, w, _| {
            let colors = [0x2f97e6, 0x6b8cf0, 0x8a78ee, 0xd77fcb, 0x5cc4ee];
            for (y, row) in [
                "..110..", ".40112.", "0402022", "4122213", "0223133", ".12233.", "..132..",
            ]
            .iter()
            .enumerate()
            {
                for (x, v) in row.bytes().enumerate() {
                    if v == b'.' {
                        continue;
                    }
                    let pos = b.origin + point(px(x as f32 * 3.6), px(y as f32 * 3.6));
                    w.paint_quad(
                        fill(
                            Bounds::new(pos, size(px(3.), px(3.))),
                            rgb(colors[(v - b'0') as usize]),
                        )
                        .corner_radii(px(0.7)),
                    );
                }
            }
        },
    )
    .size(px(25.))
}
