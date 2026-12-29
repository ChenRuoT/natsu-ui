use super::*;
use natsu_ui::IconName as I;

/// The order of the navigation, and of the captured frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Overview,
    Actions,
    Text,
    Selection,
    Time,
    Layout,
    Navigation,
    Data,
    Feedback,
    Overlays,
    Icons,
    Lab,
}
pub const PAGES: [(Page, &str, &str, I); 12] = [
    (Page::Overview, "组件总览", "Overview", I::Dashboard),
    (Page::Actions, "按钮与操作", "Actions", I::Play),
    (Page::Text, "文本与输入", "Text & input", I::Edit),
    (Page::Selection, "选择与调节", "Selection", I::Sliders),
    (Page::Time, "日期与时间", "Date & time", I::Calendar),
    (Page::Layout, "布局与表单", "Layout & fields", I::Window),
    (Page::Navigation, "导航", "Navigation", I::Branch),
    (Page::Data, "列表与数据", "Lists & data", I::List),
    (Page::Feedback, "状态与反馈", "Feedback", I::Activity),
    (Page::Overlays, "浮层与菜单", "Overlays", I::Package),
    (Page::Icons, "图标库", "Icon library", I::Star),
    (Page::Lab, "外观实验室", "Appearance lab", I::Palette),
];
pub const COLORS: [(&str, &str); 18] = [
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
    ("钴蓝", "Cobalt"),
    ("堇紫", "Violet"),
    ("梅染", "Plum"),
    ("珊瑚", "Coral"),
    ("苔绿", "Moss"),
    ("砂岩", "Sand"),
    ("玄墨", "Graphite"),
];
pub const BLOOMS: [(&str, &str); 10] = [
    ("绣球", "Hydrangea"),
    ("冰川", "Glacier"),
    ("极光", "Aurora"),
    ("紫藤", "Wisteria"),
    ("樱", "Sakura"),
    ("朝霞", "Dawn"),
    ("枫林", "Maple"),
    ("新竹", "Bamboo"),
    ("汽水", "Soda"),
    ("月白", "Moon"),
];

pub struct Gallery {
    pub focus: FocusHandle,
    pub page: Page,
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
    pub today: Date,
    pub demo: Demo,
    pub toasts: Vec<ToastId>,
    /// What this computer has, asked once.
    pub faces: Vec<Face>,
    /// The garden changes along with the accent.
    pub follow: bool,
    /// Which surfaces the page stands on, of [`crate::pages::ground`].
    pub ground: usize,
    /// How opaque groups are while the whole window is glass.
    pub veil: f32,
    pub cover: f32,
    pub hue: f32,
    side: ScrollHandle,
    seek: bool,
    body: Entity<Body>,
}
/// Navigation and page, kept while only the garden behind them moves.
struct Body(WeakEntity<Gallery>);
impl Render for Body {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = self.0.update(cx, |s, cx| s.frame(w, cx).into_any_element());
        frame.unwrap_or_else(|_| div().into_any_element())
    }
}
impl Gallery {
    pub fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        w.focus(&focus, cx);
        let gallery = cx.entity();
        let body = cx.new(|cx| {
            cx.observe(&gallery, |_, _, cx| cx.notify()).detach();
            Body(gallery.downgrade())
        });
        Self {
            focus,
            page: Page::Overview,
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
            today: today(),
            demo: Demo::default(),
            toasts: vec![],
            faces: Face::installed(cx),
            follow: false,
            ground: 0,
            veil: Veil::default().alpha(),
            cover: 0.45,
            hue: 0.56,
            side: ScrollHandle::new(),
            seek: false,
            body,
        }
    }
    pub fn s(&self, cn: &'static str, en: &'static str) -> &'static str {
        if self.en { en } else { cn }
    }
    pub fn color(&self, a: Accent) -> &'static str {
        let i = Accent::ALL.iter().position(|known| *known == a);
        let (cn, en) = i.map_or(("自选", "Custom"), |i| COLORS[i]);
        self.s(cn, en)
    }
    pub fn bloom(&self, b: Bloom) -> &'static str {
        let i = Bloom::ALL.iter().position(|known| *known == b);
        let (cn, en) = i.map_or(("自选", "Custom"), |i| BLOOMS[i]);
        self.s(cn, en)
    }
    /// Most faces have a Chinese name that is better known here.
    pub fn face(&self, f: Face) -> &'static str {
        let family = f.family();
        let known = [
            ("Noto Sans", "思源黑体"),
            ("Source Han Sans", "思源黑体"),
            ("Noto Serif", "思源宋体"),
            ("Source Han Serif", "思源宋体"),
            ("Songti", "宋体-简"),
            ("STZhongsong", "华文中宋"),
            ("STSong", "华文宋体"),
            ("SimSun", "宋体"),
            ("HarmonyOS", "鸿蒙黑体"),
            ("PingFang", "苹方"),
            ("Alibaba", "阿里巴巴普惠体"),
            ("Microsoft YaHei", "微软雅黑"),
            ("DengXian", "等线"),
            ("WenQuanYi", "文泉驿微米黑"),
            (".System", "系统字体"),
        ];
        match known.iter().find(|(name, _)| family.starts_with(name)) {
            Some((_, cn)) if !self.en => cn,
            _ if f == Face::SYSTEM => "System",
            _ => family,
        }
    }
    pub fn accent(&self, accent: Accent, cx: &mut App) {
        let t = cx.theme().with_accent(accent);
        if self.follow {
            t.with_bloom(accent.bloom())
        } else {
            t
        }
        .install(cx)
    }
    pub fn activate(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.seek = true;
        self.offset = Point::default();
        self.grab = None;
        self.pop = None;
        self.dialog = false;
        self.demo.palette = false;
        self.demo.drawer = false;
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
        self.demo = Demo::default();
        self.pop = None;
        self.dialog = false;
        self.message = None;
        self.material.install(cx);
        self.follow = false;
        Theme::glacier(cx.theme().mode)
            .with_face(self.faces[0])
            .install(cx);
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

    fn preference(
        &self,
        id: &'static str,
        label: &'static str,
        switch: impl FnOnce(Switch) -> Switch,
        on: bool,
    ) -> Div {
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(div().text_size(CONTROL).child(label))
            .child(switch(Switch::new(id, label, on)))
    }
    fn sidebar(&mut self, compact: bool, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let mut nav = div()
            .id("side-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.side)
            .flex()
            .flex_col()
            .px(px(8.));
        let mut rows = 0;
        let head = div()
            .flex_none()
            .px(px(8.))
            .pt(px(14.))
            .pb(px(if compact { 8. } else { 14. }))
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
            );
        for (i, (page, cn, en, icon)) in PAGES.into_iter().enumerate() {
            if !compact && matches!(page, Page::Actions | Page::Lab) {
                let text = if page == Page::Actions {
                    self.s("控件", "Components")
                } else {
                    self.s("材质", "Material")
                };
                nav = nav.child(
                    div()
                        .pl(px(10.))
                        .mt(px(14.))
                        .mb(px(5.))
                        .child(SectionLabel::new(text)),
                );
                rows += 1;
            }
            // A small window does not hold every entry.
            if self.page == page && std::mem::take(&mut self.seek) {
                self.side.scroll_to_item(rows);
            }
            rows += 1;
            nav = nav.child(
                div().child(
                    NavItem::new(("nav", i), self.s(cn, en), icon)
                        .selected(self.page == page)
                        .on_click(cx.listener(move |s, _, _, cx| s.activate(page, cx))),
                ),
            );
        }
        let lang = self.s("English", "简体中文");
        let solid = self.material == Material::Solid;
        let foot = div()
            .flex_none()
            .px(px(18.))
            .pt(px(10.))
            .pb(px(12.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(self.preference(
                "reach",
                self.s("整窗玻璃", "Glass everywhere"),
                |v| {
                    v.on_change(|on: &bool, _, cx| {
                        if *on { Reach::Window } else { Reach::Sidebar }.install(cx)
                    })
                    .when(solid, |v| {
                        v.disabled(self.s("实色材质没有玻璃", "Solid surfaces have no glass"))
                    })
                },
                Reach::effective(cx) == Reach::Window,
            ))
            .child(self.preference(
                "motion",
                self.s("减少动效", "Reduce motion"),
                |v| v.on_change(|on: &bool, _, cx| cx.set_reduce_motion(*on)),
                cx.reduce_motion(),
            ))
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
            );
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(head)
            .child(nav)
            .child(foot)
    }
    fn header(&self, w: &Window, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let ground = self.ground;
        let (_, cn, en, _) = PAGES[self.page as usize];
        let whole = Reach::effective(cx) == Reach::Window;
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            // A sheet starts 8 px lower. The title stays where it is.
            .h(px(if whole { 44. } else { 60. }))
            .mb(px(if whole { 8. } else { 0. }))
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
                            let mode = if *i == 0 { Mode::Light } else { Mode::Dark };
                            crate::pages::ground(t.with_mode(mode), ground).install(cx)
                        }),
                    ),
            )
            .when(cfg!(windows), |v| {
                v.child(self.caption(w, t).top(px(if whole { 7. } else { 15. })))
            })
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

/// The host's calendar. The library never asks what day it is.
fn today() -> Date {
    use chrono::Datelike;
    let now = chrono::Local::now();
    Date::new(now.year(), now.month() as u8, now.day() as u8).unwrap()
}

impl Gallery {
    fn frame(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let compact = w.viewport_size().height < px(580.);
        if matches!(self.page, Page::Overview | Page::Lab) {
            self.move_panel(self.offset, w);
        }
        let whole = Reach::effective(cx) == Reach::Window;
        let body = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .pl(px(20.))
            .pr(px(if whole { 0. } else { 8. }))
            .child(self.header(w, cx))
            .child(
                div().min_h_0().flex_1().child(
                    ScrollArea::new(
                        ("page", self.page as usize),
                        self.s("陈列内容", "Gallery content"),
                    )
                    .child(self.content(cx).pb(px(20.))),
                ),
            );
        let side = self.sidebar(compact, cx);
        // Either the navigation floats as its own piece of glass, or one sheet
        // carries navigation and content together.
        if whole {
            div().relative().size_full().p(px(8.)).child(
                Panel::new(self.material)
                    .sheet()
                    .frost(0.40 + 0.5 * self.frost)
                    .child(
                        div()
                            .size_full()
                            .flex()
                            .child(div().w(px(180.)).flex_none().h_full().child(side))
                            .child(div().w(px(1.)).my(px(16.)).flex_none().bg(t.stroke))
                            .child(body),
                    ),
            )
        } else {
            div()
                .relative()
                .size_full()
                .flex()
                .child(
                    div()
                        .w(px(188.))
                        .h_full()
                        .flex_none()
                        .p(px(8.))
                        .pr_0()
                        .child(
                            Panel::new(self.material)
                                .expanded()
                                .frost(0.40 + 0.5 * self.frost)
                                .child(side),
                        ),
                )
                .child(body)
        }
    }
}
impl Render for Gallery {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let whole = Reach::effective(cx) == Reach::Window;
        let garden = HydrangeaGarden::new("garden")
            .paused(self.pause)
            .activity(if self.loading || self.dialog || self.pop.is_some() {
                0.6
            } else {
                0.
            })
            .strength(0.9);
        let mut view = focus_scope(&self.focus, false)
            .on_key_down(cx.listener(|s, e: &KeyDownEvent, _, cx| {
                if e.keystroke.modifiers.control && e.keystroke.key == "k" {
                    s.demo.palette = !s.demo.palette;
                    cx.stop_propagation();
                    cx.notify()
                }
            }))
            .size_full()
            .relative()
            .overflow_hidden()
            .font(t.face.font())
            .text_size(BODY)
            .text_color(t.text)
            .bg(t.canvas)
            .child(
                // Behind the navigation alone, the light fades out before the
                // first line of text. Under a sheet it fills the window.
                div().absolute().top_0().left_0().bottom_0().map(|v| {
                    if whole {
                        v.right_0().child(garden)
                    } else {
                        v.w(px(212.)).child(garden.feather(Edges {
                            right: px(44.),
                            ..Default::default()
                        }))
                    }
                }),
            )
            .child(div().relative().size_full().child(retained(&self.body, w)));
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
        view.when(self.demo.palette, |v| v.child(self.palette(cx)))
            .when(self.demo.drawer, |v| v.child(self.drawer(cx)))
            .child(Toaster::new(
                self.s("消息", "Messages"),
                self.s("收起消息", "Dismiss"),
            ))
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
