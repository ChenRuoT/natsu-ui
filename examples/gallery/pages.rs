use super::*;
use crate::app::Page;
use natsu_ui::IconName as I;

pub fn stack() -> Div {
    div().flex().flex_col().gap(px(14.))
}
pub fn line() -> Div {
    div().flex().items_center().gap(px(8.)).flex_wrap()
}
pub fn across() -> Div {
    line().justify_between().w_full()
}
pub fn pair(left: impl IntoElement, right: impl IntoElement) -> Div {
    div()
        .flex()
        .w_full()
        .flex_wrap()
        .gap(px(14.))
        // Neighbours share a height, whichever has more to say.
        .child(div().flex().flex_1().min_w(px(288.)).child(left))
        .child(div().flex().flex_1().min_w(px(288.)).child(right))
}
pub fn note(text: impl Into<SharedString>, t: Theme) -> Div {
    div()
        .text_color(t.secondary)
        .text_size(CONTROL)
        .child(text.into())
}
pub fn title(name: &'static str) -> Div {
    div()
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(name)
}
/// `t` on surfaces an app may bring along: 0 keeps the library's own.
pub fn ground(t: Theme, choice: usize) -> Theme {
    let (canvas, panel, ink) = match (choice, t.mode) {
        (1, Mode::Light) => (0xf5efe3, 0xfffcf5, 0x352b20),
        (1, Mode::Dark) => (0x1a1612, 0x26211b, 0xf0e8dc),
        (2, Mode::Light) => (0xe9f0eb, 0xfafdfb, 0x1d2d25),
        (2, Mode::Dark) => (0x0f1613, 0x18221d, 0xe0ebe4),
        _ => return t,
    };
    let [canvas, panel, ink] = [canvas, panel, ink].map(|c| gpui::rgb(c).into());
    t.with_ground(Ground { canvas, panel, ink })
}

impl Gallery {
    pub fn primary(&self, cx: &mut Context<Self>) -> Button {
        Button::new("run", self.s("开始运行", "Run demo"))
            .primary()
            .icon(I::Play)
            .loading(self.loading)
            .on_click(cx.listener(|s, _, _, cx| s.run(cx)))
    }
    pub fn notify_switch(&self, cx: &mut Context<Self>) -> Switch {
        Switch::new(
            "notice",
            self.s("完成后通知", "Notify when done"),
            self.notify,
        )
        .on_change(cx.listener(|s, v: &bool, _, cx| {
            s.notify = *v;
            cx.notify()
        }))
    }
    pub fn favorite(&self, cx: &mut Context<Self>) -> IconButton {
        IconButton::new(
            "star",
            self.s("收藏", "Favorite"),
            if self.favorite {
                I::StarFilled
            } else {
                I::Star
            },
        )
        .selected(self.favorite)
        .on_click(cx.listener(|s, _, _, cx| {
            s.favorite = !s.favorite;
            cx.notify()
        }))
    }
    pub fn count(&self, cx: &mut Context<Self>) -> Stepper {
        Stepper::new(
            "count",
            self.counter,
            1..=8,
            self.s("减少", "Decrease"),
            self.s("增加", "Increase"),
        )
        .on_change(cx.listener(|s, v: &i32, _, cx| {
            s.counter = *v;
            cx.notify()
        }))
    }
    pub fn swatches(&self, cx: &mut Context<Self>, all: bool) -> Swatches {
        let t = cx.theme();
        Swatches::new(
            "swatches",
            Accent::ALL
                .into_iter()
                .take(if all { Accent::ALL.len() } else { 6 })
                .map(|a| (a, self.color(a))),
            t.accent,
        )
        .label(self.s("强调色", "Accent"))
        .on_change(cx.listener(|s, a: &Accent, _, cx| s.accent(*a, cx)))
    }
    pub fn frost_control(&self, cx: &mut Context<Self>) -> Div {
        let name = self.s("磨砂强度", "Frost");
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .text_size(CONTROL)
            .child(name)
            .child(
                div().flex_1().child(
                    Slider::new("frost", name, self.frost)
                        .when(self.material == Material::Solid, |el| {
                            el.disabled(
                                self.s("实色面板无需磨砂", "Solid surfaces do not use frost"),
                            )
                        })
                        .on_change(cx.listener(|s, v: &f32, _, cx| {
                            s.frost = *v;
                            cx.notify()
                        })),
                ),
            )
            .child(
                div()
                    .w(px(32.))
                    .flex()
                    .justify_end()
                    .child(format!("{}%", (self.frost * 100.).round() as i32)),
            )
    }
    fn material_mode(&self, cx: &mut Context<Self>) -> Segmented {
        let items = if Material::Liquid.resolve() == Material::Liquid {
            vec![
                self.s("实色", "Solid"),
                self.s("磨砂", "Frosted"),
                self.s("液态", "Liquid"),
            ]
        } else if Material::Frosted.resolve() == Material::Frosted {
            vec![self.s("实色", "Solid"), self.s("磨砂", "Frosted")]
        } else {
            vec![self.s("实色", "Solid")]
        };
        Segmented::new(
            "material",
            self.s("材质", "Material"),
            items,
            self.material as usize,
        )
        .on_change(cx.listener(|s, v: &usize, _, cx| {
            s.material = [Material::Solid, Material::Frosted, Material::Liquid][*v];
            s.material.install(cx);
            cx.notify()
        }))
    }
    pub fn segment(&self, cx: &mut Context<Self>) -> Segmented {
        Segmented::new(
            "policy",
            self.s("运行方式", "Run mode"),
            [
                self.s("手动", "Manual"),
                self.s("自动", "Auto"),
                self.s("询问", "Ask"),
            ],
            self.selected,
        )
        .on_change(cx.listener(|s, i: &usize, _, cx| {
            s.selected = *i;
            cx.notify()
        }))
    }
    pub fn select(&self, cx: &mut Context<Self>) -> Select {
        Select::new(
            "select",
            self.s("文件范围", "Scope"),
            [
                self.s("当前文件", "Current file"),
                self.s("工作区", "Workspace"),
                self.s("全部文件", "All files"),
            ],
            self.choice,
        )
        .on_change(cx.listener(|s, i: &usize, _, cx| {
            s.choice = *i;
            cx.notify()
        }))
    }
    pub fn check(&self, cx: &mut Context<Self>) -> Checkbox {
        Checkbox::new(
            "check",
            self.s("保留历史记录", "Keep history"),
            self.checked,
        )
        .on_change(cx.listener(|s, v: &bool, _, cx| {
            s.checked = *v;
            cx.notify()
        }))
    }
    pub fn favorite_row(&self, cx: &mut Context<Self>) -> Div {
        line()
            .child(self.primary(cx))
            .child(
                Button::new("details", self.s("查看详情", "Details"))
                    .on_click(cx.listener(|s, _, _, cx| s.activate(Page::Actions, cx))),
            )
            .child(self.favorite(cx))
    }
    pub fn move_panel(&mut self, pos: Point<Pixels>, w: &Window) {
        let large = self.page == Page::Lab;
        let width = if large { 380. } else { 340. };
        let dx = ((w.viewport_size().width.as_f32() - width - 252.) * 0.5).max(0.);
        let dy = if large { 62. } else { 40. };
        self.offset = point(
            px(pos.x.as_f32().clamp(-dx, dx)),
            px(pos.y.as_f32().clamp(-dy, dy)),
        );
    }
    fn sample(&self, cx: &mut Context<Self>, large: bool) -> Div {
        let t = cx.theme();
        let drag_name = self.s("移动玻璃面板", "Move glass panel");
        let grip = div()
            .id("grip")
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(px(20.))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(30.))
                    .h(px(4.))
                    .rounded(px(2.))
                    .bg(t.text.opacity(0.22)),
            )
            .tab_index(0)
            .role(Role::Button)
            .aria_label(drag_name)
            .debug_selector(|| drag_name.to_string())
            .rounded(PANEL)
            .border_2()
            .border_color(gpui::transparent_black())
            .focus_visible(move |s| s.border_color(t.focus))
            .cursor(if self.grab.is_some() {
                CursorStyle::ClosedHand
            } else {
                CursorStyle::OpenHand
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, _, cx| {
                    s.grab = Some(e.position - s.offset);
                    cx.notify();
                }),
            )
            .on_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                let delta = match e.keystroke.key.as_str() {
                    "left" => point(px(-12.), px(0.)),
                    "right" => point(px(12.), px(0.)),
                    "up" => point(px(0.), px(-12.)),
                    "down" => point(px(0.), px(12.)),
                    "enter" | "space" | "home" => Point::default() - s.offset,
                    _ => return,
                };
                s.move_panel(s.offset + delta, w);
                cx.stop_propagation();
                cx.notify();
            }));
        let inner = stack()
            .relative()
            .gap(px(12.))
            .p(px(18.))
            .pt(px(24.))
            .w(px(if large { 380. } else { 340. }))
            .child(grip)
            .child(
                across()
                    .child(title(self.s("表面材质", "Surface")))
                    .child(self.material_mode(cx)),
            )
            .child(self.frost_control(cx));
        let garden = HydrangeaGarden::new("sample")
            .paused(self.pause)
            .feather(Edges {
                top: px(26.),
                right: px(64.),
                bottom: px(44.),
                left: px(64.),
            })
            .strength(1.);
        div()
            .w_full()
            .relative()
            .h(px(if large { 260. } else { 214. }))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .child(div().absolute().inset_0().child(garden))
            .child(
                div()
                    .relative()
                    .left(self.offset.x)
                    .top(self.offset.y)
                    .child(
                        Panel::new(self.material)
                            .lifted()
                            .frost(self.frost)
                            .child(inner),
                    ),
            )
            .when_some(self.grab, |el, grab| {
                let drag = cx.listener(move |s, e: &MouseMoveEvent, w, cx| {
                    if s.grab.is_none() {
                        return;
                    }
                    if e.pressed_button == Some(MouseButton::Left) {
                        s.move_panel(e.position - grab, w)
                    } else {
                        s.grab = None;
                    }
                    cx.notify();
                });
                let up = cx.listener(|s, _: &MouseUpEvent, _, cx| {
                    s.grab = None;
                    cx.notify()
                });
                el.child(
                    canvas(
                        |_, _, _| {},
                        move |_, _, w, _| {
                            w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
                                if phase.capture() {
                                    drag(e, w, cx)
                                }
                            });
                            w.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| {
                                if phase.capture() && e.button == MouseButton::Left {
                                    up(e, w, cx)
                                }
                            });
                        },
                    )
                    .absolute()
                    .inset_0(),
                )
            })
    }
    fn overview(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let controls = Group::new()
            .child(title(self.s("交互控件", "Controls")))
            .child(Row::new(self.s("运行方式", "Run mode")).child(self.segment(cx)))
            .child(Row::new(self.s("完成后通知", "Notify when done")).child(self.notify_switch(cx)))
            .child(Row::new(self.s("并行数量", "Parallel tasks")).child(self.count(cx)))
            .child(Divider)
            .child(self.favorite_row(cx));
        let info = Group::new()
            .child(
                across()
                    .child(title(self.s("主题与状态", "Color & status")))
                    .child(Badge::new(self.color(t.accent)).tone(Tone::Info)),
            )
            .child(self.swatches(cx, false))
            .child(Row::new(self.s("文件范围", "File scope")).child(self.select(cx)))
            .child(Divider)
            .child(
                across()
                    .child(SectionLabel::new(self.s("任务进度", "Progress")))
                    .child(
                        Badge::new(if self.loading {
                            self.s("运行中", "Running")
                        } else if self.runs > 0 {
                            self.s("已完成", "Finished")
                        } else {
                            self.s("就绪", "Ready")
                        })
                        .tone(if self.loading {
                            Tone::Info
                        } else {
                            Tone::Success
                        }),
                    ),
            )
            .child(Progress::new(
                "progress",
                self.s("任务进度", "Progress"),
                self.fraction,
            ))
            .child(div().min_h(px(27.)).flex().items_center().child(note(
                if self.loading {
                    format!("{}%", (self.fraction * 100.).round() as i32)
                } else if self.runs > 0 {
                    format!(
                        "{}  ·  {}",
                        if self.notify {
                            self.s("模拟完成", "Completed")
                        } else {
                            self.s("运行次数", "Runs")
                        },
                        self.runs
                    )
                } else {
                    self.s(
                        "点击「开始运行」体验等待与完成状态",
                        "Run the demo to see loading and completion.",
                    )
                    .to_string()
                },
                t,
            )));
        stack()
            .child(self.sample(cx, false))
            .child(pair(controls, info))
    }
    pub fn content(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        match self.page {
            Page::Overview => self.overview(cx),
            Page::Text => self.text(cx),
            Page::Selection => self.selection(cx),
            Page::Time => self.time(cx),
            Page::Layout => self.layout(cx),
            Page::Navigation => self.navigation(cx),
            Page::Data => self.data(cx),
            Page::Feedback => self.feedback(cx),
            Page::Overlays => self.overlays(cx),
            Page::Icons => self.icons(cx),
            Page::Actions => stack()
                .child(
                    Group::new()
                        .child(title(self.s("按钮", "Button")))
                        .child(
                            line()
                                .child(self.primary(cx))
                                .child(Button::new("save", self.s("保存", "Save")).on_click(
                                    cx.listener(|s, _, _, cx| {
                                        s.message =
                                            Some(s.s("已保存 · 模拟", "Saved · Demo").into());
                                        cx.notify()
                                    }),
                                ))
                                .child(
                                    Button::new("skip", self.s("跳过", "Skip"))
                                        .ghost()
                                        .on_click(cx.listener(|s, _, _, cx| {
                                            s.message = Some(s.s("已跳过", "Skipped").into());
                                            cx.notify()
                                        })),
                                )
                                .child(
                                    Button::new("clear", self.s("清空记录", "Clear history"))
                                        .danger()
                                        .icon(I::Trash)
                                        .on_click(cx.listener(|s, _, _, cx| {
                                            s.dialog = true;
                                            cx.notify()
                                        })),
                                )
                                .child(
                                    Button::new(
                                        "remove",
                                        self.s("移除示例项目", "Remove the sample project"),
                                    )
                                    .text(self.s("移除", "Remove"))
                                    .quiet_danger()
                                    .on_click(cx.listener(
                                        |s, _, _, cx| {
                                            s.dialog = true;
                                            cx.notify()
                                        },
                                    )),
                                )
                                .child(
                                    Button::new("disabled", self.s("不可用", "Unavailable"))
                                        .disabled(self.s("只读示例", "Read only")),
                                ),
                        )
                        .child(Divider)
                        .child(
                            across()
                                .child(note(
                                    self.s(
                                        "模拟点击不会执行真实任务",
                                        "All actions run locally in this demo.",
                                    ),
                                    t,
                                ))
                                .child(
                                    Badge::new(format!(
                                        "{}  {}",
                                        self.s("运行次数", "Runs"),
                                        self.runs
                                    ))
                                    .tone(Tone::Info),
                                ),
                        ),
                )
                .child(self.richer_buttons(cx))
                .child(pair(
                    Group::new()
                        .child(title(self.s("图标与提示", "Icons & tooltips")))
                        .child(
                            line()
                                .child(self.favorite(cx))
                                .child(
                                    IconButton::new("less", self.s("减少", "Decrease"), I::Minus)
                                        .on_click(cx.listener(|s, _, _, cx| {
                                            s.counter = (s.counter - 1).max(1);
                                            cx.notify()
                                        })),
                                )
                                .child(Keycap::new(self.counter.to_string()))
                                .child(
                                    IconButton::new("more", self.s("增加", "Increase"), I::Add)
                                        .on_click(cx.listener(|s, _, _, cx| {
                                            s.counter = (s.counter + 1).min(8);
                                            cx.notify()
                                        })),
                                ),
                        )
                        .child(note(
                            self.s(
                                "悬停查看名称，星标可切换选中态",
                                "Hover for names. Toggle the star.",
                            ),
                            t,
                        )),
                    Group::new()
                        .child(title(self.s("键盘导航", "Keyboard")))
                        .child(
                            line()
                                .child(Keycap::new("Tab"))
                                .child(note(self.s("移到下一项", "Next control"), t)),
                        )
                        .child(
                            line()
                                .child(Keycap::new("Enter"))
                                .child(Keycap::new("Space"))
                                .child(note(self.s("激活", "Activate"), t)),
                        ),
                ))
                .child(
                    Group::new()
.child(title(self.s("导航项", "Navigation")))
                        .child(pair(
                            NavItem::new(
                                "complete",
                                self.s("外观已设置", "Appearance configured"),
                                I::Palette,
                            )
                            .completed(true)
                            .on_click(cx.listener(|s, _, _, cx| s.activate(Page::Lab, cx))),
                            NavItem::new("locked", self.s("尚未开放", "Unavailable"), I::Lock)
                                .disabled(self.s("演示项目", "Example only")),
                        )),
                )
                .child(self.report(t)),
            Page::Lab => stack()
                .child(self.sample(cx, true))
                .child(self.scheme_card(cx))
                .child(self.face_card(cx))
                .child(self.ground_card(cx))
                .child(
                    Group::new()
                        .child(
                            across()
                                .child(title(self.s("像素花园", "Pixel garden")))
                                .child(
                                    Button::new(
                                        "pause",
                                        if self.pause {
                                            self.s("继续播放", "Resume")
                                        } else {
                                            self.s("暂停花园", "Pause garden")
                                        },
                                    )
                                    .on_click(cx.listener(
                                        |s, _, _, cx| {
                                            s.pause = !s.pause;
                                            cx.notify()
                                        },
                                    )),
                                ),
                        )
                        .child(note(
                            self.s(
                                "拖住面板顶部的横条，或用方向键移动，观察边缘折射。按 Home 居中。",
                                "Drag the bar on top of the panel, or use the arrow keys. Home centers it.",
                            ),
                            t,
                        ))
                        .child(Divider)
                        .child(Row::new(self.s("界面缩放", "Zoom")).child(self.zoom_picker(cx))),
                ),
        }
    }
    fn richer_buttons(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let formats = ["PNG", "SVG", "PDF"];
        pair(
            Group::new()
                .child(title(self.s("更多按钮", "More buttons")))
                .child(
                    line()
                        .child(
                            SplitButton::new(
                                "export",
                                self.s("导出 PNG", "Export PNG"),
                                self.s("其他格式", "Other formats"),
                                formats,
                            )
                            .icon(I::Download)
                            .on_click(cx.listener(|s, _, w, cx| {
                                let toast =
                                    Toast::new(s.s("已导出 PNG", "PNG exported"), Tone::Success);
                                s.toast(toast, w, cx)
                            }))
                            .on_select(cx.listener(
                                move |s, i: &usize, w, cx| {
                                    let toast = Toast::new(
                                        format!("{} {}", s.s("已导出", "Exported"), formats[*i]),
                                        Tone::Success,
                                    );
                                    s.toast(toast, w, cx)
                                },
                            )),
                        )
                        .child(
                            ActionButton::new("sync", self.s("同步", "Sync"), self.demo.sync)
                                .says(
                                    self.s("正在同步", "Syncing"),
                                    self.s("已同步", "Synced"),
                                    self.s("同步失败", "Sync failed"),
                                )
                                .icon(I::Upload)
                                .on_click(
                                    cx.listener(|s, _, _, cx| s.pretend(cx, |d| &mut d.sync)),
                                ),
                        ),
                )
                .child(
                    line()
                        .child(CopyButton::new(
                            "copy",
                            self.s("复制安装命令", "Copy command"),
                            self.s("已复制", "Copied"),
                            "cargo add natsu-ui",
                        ))
                        .child(note("cargo add natsu-ui", t))
                        .child(div().w(px(8.)))
                        .child(
                            Link::new("go-lab", self.s("查看玻璃设置", "Glass settings"))
                                .on_click(cx.listener(|s, _, _, cx| s.activate(Page::Lab, cx))),
                        ),
                ),
            Group::new()
                .child(title(
                    self.s("工具栏与滑动确认", "Toolbar & slide to confirm"),
                ))
                .child(
                    line().child(
                        Toolbar::new("tools", self.s("编辑工具", "Editing"))
                            .child(IconButton::new("undo", self.s("撤销", "Undo"), I::Undo))
                            .child(IconButton::new("edit", self.s("编辑", "Edit"), I::Edit))
                            .child(IconButton::new(
                                "attach",
                                self.s("附件", "Attach"),
                                I::Attach,
                            ))
                            .divider()
                            .child(IconButton::new(
                                "link",
                                self.s("插入链接", "Insert link"),
                                I::Link,
                            ))
                            .child(
                                IconButton::new("sparkles", self.s("润色", "Improve"), I::Sparkles)
                                    .disabled(self.s("演示中不可用", "Not in this demo")),
                            ),
                    ),
                )
                .child(
                    SlideToConfirm::new(
                        "erase",
                        self.s("滑动以清除缓存", "Slide to clear the cache"),
                        self.demo.erase,
                    )
                    .says(
                        self.s("正在清除", "Clearing"),
                        self.s("缓存已清除", "Cache cleared"),
                        self.s("清除失败", "Could not clear it"),
                    )
                    .on_confirm({
                        let run = cx.listener(|s, _: &(), _, cx| s.pretend(cx, |d| &mut d.erase));
                        move |w, cx| run(&(), w, cx)
                    }),
                ),
        )
    }
    pub fn zoom_picker(&self, cx: &mut Context<Self>) -> Segmented {
        let options = [0.9, 1., 1.15];
        Segmented::new(
            "zoom",
            self.s("界面缩放", "Zoom"),
            ["90%", "100%", "115%"],
            options.iter().position(|v| *v == self.zoom).unwrap_or(1),
        )
        .on_change(cx.listener(move |s, i: &usize, w, cx| {
            s.zoom = options[*i];
            change_zoom(w, cx, s.zoom);
            cx.notify()
        }))
    }
    fn scheme_card(&self, cx: &mut Context<Self>) -> Group {
        let t = cx.theme();
        let hue = self.s("自选色相", "Your own hue");
        let garden = self.s("光场配色", "Garden colours");
        Group::new()
            .child(
                across()
                    .child(title(self.s("强调色", "Accent")))
                    .child(Badge::new(self.color(t.accent)).tone(Tone::Info)),
            )
            .child(self.swatches(cx, true))
            .child(
                Row::new(hue).child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(div().w(px(240.)).child(
                            Slider::new("hue", hue, self.hue).on_change(cx.listener(
                                |s, v: &f32, _, cx| {
                                    s.hue = *v;
                                    let c = Rgba::from(hsla(*v, 0.62, 0.55, 1.));
                                    s.accent(Accent::Own(u32::from(c) >> 8), cx);
                                    cx.notify()
                                },
                            )),
                        ))
                        .child(
                            div()
                                .w(px(36.))
                                .text_right()
                                .child(format!("{:.0}°", self.hue * 360.)),
                        ),
                ),
            )
            .child(Divider)
            .child(
                across()
                    .child(title(garden))
                    .child(Badge::new(self.bloom(t.bloom))),
            )
            .child(
                Blooms::new(
                    "blooms",
                    garden,
                    Bloom::ALL.map(|b| (b, self.bloom(b))),
                    t.bloom,
                )
                .on_change(cx.listener(|s, b: &Bloom, _, cx| {
                    s.follow = false;
                    cx.theme().with_bloom(*b).install(cx);
                    cx.notify()
                })),
            )
            .child(
                Row::new(self.s("跟随强调色", "Follow the accent"))
                    .detail(self.s(
                        "换强调色时，光场一起换成相配的一套。",
                        "The garden changes to the scheme that goes with it.",
                    ))
                    .child(
                        Switch::new(
                            "follow",
                            self.s("跟随强调色", "Follow the accent"),
                            self.follow,
                        )
                        .on_change(cx.listener(|s, on: &bool, _, cx| {
                            s.follow = *on;
                            s.accent(cx.theme().accent, cx);
                            cx.notify()
                        })),
                    ),
            )
            .child(Divider)
            .child(self.favorite_row(cx))
    }
    fn ground_card(&self, cx: &mut Context<Self>) -> Group {
        let t = cx.theme();
        let label = self.s("底色", "Surfaces");
        let names = [
            self.s("默认", "Default"),
            self.s("暖纸", "Paper"),
            self.s("松针", "Pine"),
        ];
        // Each picture stands on its own surfaces, not on the current ones.
        let picture = |i: usize| {
            let look = ground(t.with_mode(t.mode), i);
            let line = |width: f32, ink| div().h(px(4.)).w(relative(width)).rounded_full().bg(ink);
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .w_full()
                        .p(px(8.))
                        .rounded(px(6.))
                        .bg(look.canvas)
                        .child(
                            div()
                                .p(px(8.))
                                .flex()
                                .flex_col()
                                .gap(px(5.))
                                .rounded(px(4.))
                                .bg(look.panel)
                                .child(line(0.6, look.text))
                                .child(line(0.85, look.secondary))
                                .child(line(0.3, look.active)),
                        ),
                )
                .child(div().text_center().text_size(CAPTION).child(names[i]))
                .into_any_element()
        };
        Group::new()
            .child(
                across()
                    .child(title(label))
                    .child(Badge::new(names[self.ground])),
            )
            .child(
                Tiles::new(
                    "ground",
                    label,
                    (0..names.len()).map(|i| (names[i], picture(i))),
                    Some(self.ground),
                )
                .on_change(cx.listener(|s, i: &usize, _, cx| {
                    s.ground = *i;
                    let t = cx.theme();
                    ground(t.with_mode(t.mode), *i).install(cx);
                    cx.notify()
                })),
            )
            .child(note(
                self.s(
                    "应用已有自己的底色时交给主题，文字、填充和状态色会重新算到清晰为止。",
                    "An app with surfaces of its own hands them to the theme. Text, fills and status colours are worked out again until they are clear.",
                ),
                t,
            ))
            .child(Divider)
            .child(self.veil_row(cx))
            .child(self.cover_row(cx))
    }
    /// Overlays have theirs too.
    fn cover_row(&self, cx: &mut Context<Self>) -> Row {
        let name = self.s("浮层不透明度", "Overlay opacity");
        let solid = Material::Liquid.effective(cx) == Material::Solid;
        Row::new(name)
            .detail(self.s(
                "菜单、弹窗和抽屉盖住后方内容的程度。拖动前各用自己的默认值。",
                "How much menus, dialogs and drawers hide what is behind them. Until it is moved each uses its own default.",
            ))
            .child(
                div().w(px(180.)).child(
                    Slider::new("cover", name, self.cover)
                        .when(solid, |el| {
                            el.disabled(self.s("实色材质下不可调", "Solid surfaces stay solid"))
                        })
                        .on_change(cx.listener(|s, v: &f32, _, cx| {
                            s.cover = *v;
                            Cover::new(*v).install(cx);
                            cx.notify()
                        })),
                ),
            )
            .child(
                div()
                    .w(px(36.))
                    .text_right()
                    .child(format!("{:.0}%", self.cover * 100.)),
            )
    }
    /// What groups add to a window of glass is a choice of its own.
    fn veil_row(&self, cx: &mut Context<Self>) -> Row {
        let name = self.s("分组不透明度", "Group opacity");
        let whole = Reach::effective(cx) == Reach::Window;
        Row::new(name)
            .detail(self.s(
                "整窗玻璃下分组自己的一层底色，与窗口的分开调。",
                "The layer groups add to a window of glass, apart from the window's own.",
            ))
            .child(
                div().w(px(180.)).child(
                    Slider::new("veil", name, self.veil)
                        .when(!whole, |el| {
                            el.disabled(
                                self.s("先打开左下角的整窗玻璃", "Turn on Glass everywhere first"),
                            )
                        })
                        .on_change(cx.listener(|s, v: &f32, _, cx| {
                            s.veil = *v;
                            Veil::new(*v).install(cx);
                            cx.notify()
                        })),
                ),
            )
            .child(
                div()
                    .w(px(36.))
                    .text_right()
                    .child(format!("{:.0}%", self.veil * 100.)),
            )
    }
    fn face_card(&self, cx: &mut Context<Self>) -> Group {
        let t = cx.theme();
        let mut card = Group::new().child(
            across()
                .child(title(self.s("界面字体", "Typeface")))
                .child(Badge::new(self.face(t.face))),
        );
        for (id, serif, kind) in [
            ("sans", false, self.s("无衬线", "Sans-serif")),
            ("serif", true, self.s("衬线", "Serif")),
        ] {
            let faces: Vec<_> = self.faces.iter().filter(|f| f.serif() == serif).collect();
            if faces.is_empty() {
                continue;
            }
            card = card.child(note(kind, t)).child(
                Faces::new(
                    id,
                    kind,
                    faces.into_iter().map(|f| (*f, self.face(*f))),
                    self.s("夏日 Aa 123", "Aa 夏 123"),
                    t.face,
                )
                .on_change(cx.listener(|_, f: &Face, _, cx| {
                    cx.theme().with_face(*f).install(cx);
                    cx.notify()
                })),
            );
        }
        card.child(note(
            self.s(
                "只列出这台电脑装了的字体。西文字体缺的汉字由同一组的第一款中文字体补上。",
                "Only faces found on this computer. Latin ones borrow their Chinese from the first in their group.",
            ),
            t,
        ))
    }
    pub fn palette_card(&self, cx: &mut Context<Self>) -> Group {
        let t = cx.theme();
        Group::new()
            .child(
                across()
                    .child(title(self.s("强调色", "Accent")))
                    .child(Badge::new(self.color(t.accent)).tone(Tone::Info)),
            )
            .child(self.swatches(cx, true))
            .child(Divider)
            .child(self.favorite_row(cx))
    }
    fn icons(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let mut grid = line().gap(px(14.));
        for (i, icon) in I::ALL.into_iter().enumerate() {
            grid = grid.child(
                IconButton::new(("icon", i), format!("{icon:?}"), icon)
                    .selected(self.picked == icon)
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.picked = icon;
                        cx.notify()
                    })),
            );
        }
        stack()
            .child(
                Group::new()
                    .child(
                        across()
                            .child(title(self.s("内置图标", "Built-in icons")))
                            .child(Badge::new(format!("Hugeicons  ·  {}", I::ALL.len()))),
                    )
                    .child(grid),
            )
            .child(
                Group::new()
                    .child(title(self.s("尺寸预览", "Preview")))
                    .child(
                        line()
                            .gap(px(18.))
                            .child(Icon::new(self.picked).small())
                            .child(Icon::new(self.picked))
                            .child(Icon::new(self.picked).large())
                            .child(note("13   /   16   /   21 px", t)),
                    )
                    .child(Divider)
                    .child(
                        across()
                            .child(format!("IconName::{:?}", self.picked))
                            .child(note(self.picked.path(), t)),
                    ),
            )
    }
    pub fn report(&self, _t: Theme) -> impl IntoElement + 'static {
        if let Some(message) = &self.message {
            Notice::new(message.clone(), Tone::Success)
        } else {
            Notice::new(
                if self.loading {
                    self.s("正在运行示例…", "Running…")
                } else {
                    self.s("操作结果会显示在这里", "Action results appear here.")
                },
                Tone::Info,
            )
        }
    }
}
