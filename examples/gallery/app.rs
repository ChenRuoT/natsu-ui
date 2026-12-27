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
            .px(px(9.))
            .pt(px(13.))
            .pb(px(10.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .px(px(9.))
                    .h(px(33.))
                    .child(logo())
                    .child(
                        div()
                            .text_size(px(19.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Natsu UI"),
                    ),
            )
            .child(div().h(px(if compact { 8. } else { 15. })));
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
                        .mt(px(17.))
                        .mb(px(7.))
                        .child(SectionLabel::new(text)),
                );
            }
            nav = nav.child(
                div().mb(px(if compact { 1. } else { 3. })).child(
                    NavItem::new(("nav", i), self.s(cn, en), icon)
                        .selected(self.page == i)
                        .on_click(cx.listener(move |s, _, _, cx| s.activate(i, cx))),
                ),
            );
        }
        let lang = self.s("English", "简体中文");
        nav.child(div().flex_1()).child(
            div()
                .rounded(GROUP)
                .bg(t.panel.opacity(0.62))
                .border_1()
                .border_color(t.stroke)
                .p(px(9.))
                .flex()
                .flex_col()
                .gap(px(7.))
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
                .child(Divider)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(Button::new("lang", lang).ghost().on_click(cx.listener(
                            |s, _, _, cx| {
                                s.en = !s.en;
                                cx.notify()
                            },
                        )))
                        .child(
                            div()
                                .text_size(CAPTION)
                                .text_color(t.secondary)
                                .child("v0.1"),
                        ),
                ),
        )
    }
    fn header(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let (cn, en, _) = PAGES[self.page];
        let title = self.s(cn, en);
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .h(px(77.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(22.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(CAPTION)
                            .text_color(t.secondary)
                            .child(self.s(
                                "交互陈列   /   GPUI 原生组件",
                                "Interactive gallery   /   Native GPUI",
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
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
    }
}

impl Render for Gallery {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let compact = w.viewport_size().height < px(580.);
        if matches!(self.page, 0 | 7) {
            self.move_panel(self.offset, w);
        }
        let body = div()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .pl(px(21.))
            .pr(px(7.))
            .child(div().pr(px(14.)).flex_none().child(self.header(cx)))
            .child(
                div().min_h_0().flex_1().child(
                    ScrollArea::new(("page", self.page), self.s("陈列内容", "Gallery content"))
                        .child(self.content(cx).pb(px(20.))),
                ),
            );
        let side = div().w(px(184.)).h_full().flex_none().child(
            Panel::new(self.material)
                .expanded()
                .frost(0.48 + 0.48 * self.frost)
                .child(
                    div()
                        .id("side-scroll")
                        .size_full()
                        .overflow_y_scroll()
                        .child(
                            div()
                                .w_full()
                                .h_full()
                                .min_h(px(450.))
                                .child(self.sidebar(compact, cx)),
                        ),
                ),
        );
        let mut view = focus_scope(&self.focus, false)
            .size_full()
            .relative()
            .overflow_hidden()
            .font_family(if cfg!(windows) {
                "Microsoft YaHei UI"
            } else {
                "system-ui"
            })
            .text_size(BODY)
            .text_color(t.text)
            .bg(t.canvas)
            .child(
                div().absolute().inset_0().child(
                    HydrangeaGarden::new("garden")
                        .paused(self.pause)
                        .density(if self.page == 6 { 0.7 } else { 0. })
                        .activity(if self.loading || self.dialog || self.pop.is_some() {
                            0.72
                        } else {
                            0.
                        })
                        .strength(if self.page == 7 { 0.93 } else { 0.68 }),
                ),
            )
            .child(
                div()
                    .relative()
                    .size_full()
                    .flex()
                    .p(px(12.))
                    .gap(px(10.))
                    .child(side)
                    .child(
                        div().flex_1().h_full().min_w_0().child(
                            Panel::new(self.material)
                                .expanded()
                                .frost(0.62 + 0.35 * self.frost)
                                .child(body),
                        ),
                    ),
            );
        if self.dialog {
            view = view.child(Dialog::new(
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
            ));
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
            let colors = [0x398fcf, 0x7194e2, 0x877ddd, 0xc388c2, 0x63bcdf];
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
                    let pos = b.origin + point(px(x as f32 * 4.2), px(y as f32 * 4.2));
                    w.paint_quad(
                        fill(
                            Bounds::new(pos, size(px(3.72), px(3.72))),
                            rgb(colors[(v - b'0') as usize]),
                        )
                        .corner_radii(px(0.6)),
                    );
                }
            }
        },
    )
    .size(px(29.))
}
