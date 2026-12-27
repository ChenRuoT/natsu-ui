use super::*;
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
        .items_start()
        .flex_wrap()
        .gap(px(14.))
        .child(div().flex_1().min_w(px(288.)).child(left))
        .child(div().flex_1().min_w(px(288.)).child(right))
}
pub fn note(text: impl Into<SharedString>, t: Theme) -> Div {
    div()
        .text_color(t.secondary)
        .text_size(CONTROL)
        .child(text.into())
}
pub fn title(icon: IconName, name: &'static str) -> Div {
    line().child(Icon::new(icon)).child(
        div()
            .text_size(px(15.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(name),
    )
}
impl Gallery {
    fn primary(&self, cx: &mut Context<Self>) -> Button {
        Button::new("run", self.s("开始运行", "Run demo"))
            .primary()
            .icon(I::Play)
            .loading(self.loading)
            .on_click(cx.listener(|s, _, _, cx| s.run(cx)))
    }
    fn notify_switch(&self, cx: &mut Context<Self>) -> Switch {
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
    fn favorite(&self, cx: &mut Context<Self>) -> IconButton {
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
    fn count(&self, cx: &mut Context<Self>) -> Stepper {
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
                .take(if all { 11 } else { 6 })
                .map(|a| (a, self.color(a))),
            t.accent,
        )
        .on_change(move |a, _, cx| Theme::new(t.mode, *a).install(cx))
    }
    pub fn frost_control(&self, cx: &mut Context<Self>) -> Div {
        let name = self.s("磨砂强度", "Frost");
        div()
            .flex()
            .items_center()
            .gap(px(7.))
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
                    .w(px(37.))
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
    fn segment(&self, cx: &mut Context<Self>) -> Segmented {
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
    fn select(&self, cx: &mut Context<Self>) -> Select {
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
    fn check(&self, cx: &mut Context<Self>) -> Checkbox {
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
    fn favorite_row(&self, cx: &mut Context<Self>) -> Div {
        line()
            .child(self.primary(cx))
            .child(
                Button::new("details", self.s("查看详情", "Details"))
                    .on_click(cx.listener(|s, _, _, cx| s.activate(1, cx))),
            )
            .child(self.favorite(cx))
    }
    pub fn move_panel(&mut self, pos: Point<Pixels>, w: &Window) {
        let large = self.page == 7;
        let width = if large { 369. } else { 320. };
        let dx = ((w.viewport_size().width.as_f32() - width - 286.) * 0.5).max(0.);
        let dy = if large { 48. } else { 31. };
        self.offset = point(
            px(pos.x.as_f32().clamp(-dx, dx)),
            px(pos.y.as_f32().clamp(-dy, dy)),
        );
    }
    fn sample(&self, cx: &mut Context<Self>, large: bool) -> Div {
        let t = cx.theme();
        let drag_name = self.s("移动玻璃面板", "Move glass panel");
        let grip = title(I::Palette, self.s("表面材质", "Surface"))
            .id("grip")
            .tab_index(0)
            .role(Role::Button)
            .aria_label(drag_name)
            .debug_selector(|| drag_name.to_string())
            .rounded(RADIUS)
            .border_1()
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
            .gap(px(10.))
            .p(px(17.))
            .w(px(if large { 369. } else { 320. }))
            .child(across().child(grip).child(self.material_mode(cx)))
            .child(self.frost_control(cx));
        let garden = HydrangeaGarden::new("sample")
            .paused(self.pause)
            .strength(1.);
        div()
            .w_full()
            .relative()
            .h(px(if large { 217. } else { 183. }))
            .flex_none()
            .rounded(PANEL)
            .bg(t.canvas)
            .border_1()
            .border_color(t.stroke)
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .child(div().absolute().inset_0().child(garden))
            .child(
                div()
                    .relative()
                    .left(self.offset.x)
                    .top(self.offset.y)
                    .child(Panel::new(self.material).frost(self.frost).child(inner)),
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
            .child(title(I::Sliders, self.s("交互控件", "Controls")))
            .child(Row::new(self.s("运行方式", "Run mode")).child(self.segment(cx)))
            .child(Row::new(self.s("完成后通知", "Notify when done")).child(self.notify_switch(cx)))
            .child(Row::new(self.s("并行数量", "Parallel tasks")).child(self.count(cx)))
            .child(Divider)
            .child(self.favorite_row(cx));
        let info = Group::new()
            .child(
                across()
                    .child(title(I::Palette, self.s("主题与状态", "Color & status")))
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
            .child(pair(controls, info))
            .child(
                across()
                    .child(title(I::Eye, self.s("玻璃预览", "Glass preview")))
                    .child(
                        Button::new("lab", self.s("进入光影实验室", "Open glass lab"))
                            .ghost()
                            .on_click(cx.listener(|s, _, _, cx| s.activate(7, cx))),
                    ),
            )
            .child(self.sample(cx, false))
    }
    pub fn content(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        match self.page {
            0 => self.overview(cx),
            1 => stack()
                .child(
                    Group::new()
                        .child(title(I::Play, self.s("按钮", "Button")))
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
                .child(pair(
                    Group::new()
                        .child(title(I::Star, self.s("图标与提示", "Icons & tooltips")))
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
                        .child(title(I::Keyboard, self.s("键盘导航", "Keyboard")))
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
                        .compact()
                        .child(title(I::Sidebar, self.s("导航项", "Navigation")))
                        .child(pair(
                            NavItem::new(
                                "complete",
                                self.s("外观已设置", "Appearance configured"),
                                I::Palette,
                            )
                            .completed(true)
                            .on_click(cx.listener(|s, _, _, cx| s.activate(7, cx))),
                            NavItem::new("locked", self.s("尚未开放", "Unavailable"), I::Lock)
                                .disabled(self.s("演示项目", "Example only")),
                        )),
                )
                .child(self.report(t)),
            2 => stack()
                .child(pair(
                    Group::new()
                        .child(title(I::Sliders, self.s("开关与复选", "Toggles")))
                        .child(
                            Row::new(self.s("完成后通知", "Notify when done"))
                                .child(self.notify_switch(cx)),
                        )
                        .child(
                            Row::new(self.s("禁用示例", "Read only")).child(
                                Switch::new("readonly", self.s("只读开关", "Locked switch"), true)
                                    .disabled(self.s("只读", "Locked")),
                            ),
                        )
                        .child(self.check(cx))
                        .child(
                            Checkbox::new("all", self.s("选择全部", "Select all"), self.checked)
                                .when(self.partial, |v| v.mixed())
                                .on_change(cx.listener(|s, v: &bool, _, cx| {
                                    s.partial = false;
                                    s.checked = *v;
                                    cx.notify()
                                })),
                        ),
                    Group::new()
                        .child(title(I::Dot, self.s("范围与数值", "Ranges")))
                        .child(Row::new(self.s("运行方式", "Mode")).child(self.segment(cx)))
                        .child(Row::new(self.s("数量", "Quantity")).child(self.count(cx)))
                        .child(
                            across()
                                .child(SectionLabel::new(self.s("可拖动滑条", "Slider")))
                                .child(format!("{}%", (self.range * 100.).round() as i32)),
                        )
                        .child(
                            Slider::new("range", self.s("进度值", "Progress value"), self.range)
                                .on_change(cx.listener(|s, v: &f32, _, cx| {
                                    s.range = *v;
                                    cx.notify()
                                })),
                        )
                        .child(Progress::new(
                            "readonly-progress",
                            self.s("只读进度", "Progress"),
                            self.range,
                        )),
                ))
                .child(self.palette_card(cx)),
            3 => stack()
                .child(
                    Group::new()
                        .child(title(I::Window, self.s("表单分组", "Form group")))
                        .child(
                            Row::new(self.s("保存范围", "Scope"))
                                .detail(self.s(
                                    "切换项目后，下方预览同步变化",
                                    "The selected scope updates the preview.",
                                ))
                                .child(self.select(cx)),
                        )
                        .child(Divider)
                        .child(
                            Row::new(self.s("备份数量", "Copies"))
                                .detail(self.s("允许 1 到 8 份", "Choose 1 to 8"))
                                .child(self.count(cx)),
                        )
                        .child(Divider)
                        .child(line().child(self.check(cx))),
                )
                .child(
                    Group::new()
                        .child(title(I::File, self.s("字段外壳", "Field shell")))
                        .child(
                            Field::new(self.s("保存摘要", "Summary"))
                                .when(!self.checked, |b| {
                                    b.error(self.s("请先启用历史记录", "Enable history first."))
                                })
                                .when(self.checked, |b| {
                                    b.hint(self.s(
                                        "内容由宿主提供，此处为只读预览",
                                        "Read-only content supplied by the host.",
                                    ))
                                })
                                .child(format!(
                                    "{}    /    {}",
                                    ["src/main.rs", "Natsu UI", "**/*"][self.choice],
                                    self.counter
                                )),
                        ),
                ),
            4 => self.feedback(cx),
            5 => self.overlays(cx),
            6 => self.icons(cx),
            _ => stack()
                .child(self.sample(cx, true))
                .child(
                    Group::new()
                        .child(
                            across()
                                .child(title(I::Palette, self.s("像素花园", "Pixel garden")))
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
                                "拖动「表面材质」或用方向键移动面板，观察边缘折射。按 Home 居中。",
                                "Drag Surface or use the arrow keys to inspect the rim. Home centers the panel.",
                            ),
                            t,
                        ))
                        .child(Divider)
                        .child(Row::new(self.s("界面缩放", "Zoom")).child(self.zoom_picker(cx))),
                )
                .child(self.palette_card(cx)),
        }
    }
    fn zoom_picker(&self, cx: &mut Context<Self>) -> Segmented {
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
    fn palette_card(&self, cx: &mut Context<Self>) -> Group {
        let t = cx.theme();
        Group::new()
            .child(
                across()
                    .child(title(I::Palette, self.s("强调色", "Accent")))
                    .child(Badge::new(self.color(t.accent)).tone(Tone::Info)),
            )
            .child(self.swatches(cx, true))
            .child(Divider)
            .child(self.favorite_row(cx))
    }
    fn feedback(&self, cx: &mut Context<Self>) -> Div {
        let labels = [
            self.s("信息", "Info"),
            self.s("成功", "Success"),
            self.s("警告", "Warning"),
            self.s("错误", "Error"),
        ];
        let tones = [Tone::Info, Tone::Success, Tone::Warning, Tone::Danger];
        let messages = [
            self.s("正在检查项目", "Checking the project."),
            self.s("所有项目已检查完毕", "All checks passed."),
            self.s("还有两个文件待确认", "Two files need your attention."),
            self.s("无法读取示例文件", "Cannot read the sample file."),
        ];
        let mut badges = line().child(Badge::new(self.s("默认", "Neutral")));
        for (label, tone) in labels.into_iter().zip(tones) {
            badges = badges.child(Badge::new(label).tone(tone));
        }
        stack()
            .child(
                Group::new()
                    .child(
                        across()
                            .child(title(I::Alert, self.s("通知栏", "Notice")))
                            .child(
                                Segmented::new(
                                    "severity",
                                    self.s("提示类型", "Severity"),
                                    labels,
                                    self.status,
                                )
                                .on_change(cx.listener(
                                    |s, i: &usize, _, cx| {
                                        s.status = *i;
                                        cx.notify()
                                    },
                                )),
                            ),
                    )
                    .child(Notice::new(messages[self.status], tones[self.status]))
                    .child(badges),
            )
            .child(pair(
                Group::new()
                    .child(title(
                        I::Activity,
                        self.s("进度与等待", "Progress & loading"),
                    ))
                    .child(
                        across()
                            .child(Spinner::new())
                            .child(format!("{}%", (self.range * 100.).round() as i32)),
                    )
                    .child(Progress::new(
                        "completion",
                        self.s("进度", "Progress"),
                        self.range,
                    ))
                    .child(
                        Slider::new("adjust", self.s("调节进度", "Adjust value"), self.range)
                            .on_change(cx.listener(|s, v: &f32, _, cx| {
                                s.range = *v;
                                cx.notify()
                            })),
                    )
                    .child(self.primary(cx)),
                Group::new().child(
                    EmptyState::new(
                        I::Inbox,
                        self.s("暂无收藏", "No favorites"),
                        self.s("在操作页添加第一项", "Add your first item in Actions."),
                    )
                    .child(
                        Button::new("see", self.s("前往操作页", "Open actions"))
                            .on_click(cx.listener(|s, _, _, cx| s.activate(1, cx))),
                    ),
                ),
            ))
            .child(self.report(cx.theme()))
    }
    fn overlays(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let commands = [
            self.s("复制名称", "Copy name"),
            self.s("移动到", "Move to"),
            self.s("归档", "Archive"),
        ];
        let groups = [
            self.s("收件箱", "Inbox"),
            self.s("收藏夹", "Favorites"),
            self.s("稍后查看", "Later"),
        ];
        let icons = I::ALL.map(|i| format!("{i:?}"));
        stack()
            .child(
                Group::new()
                    .child(title(I::More, self.s("菜单与选择器", "Menu & select")))
                    .child(
                        Row::new(self.s("命令菜单", "Commands"))
                            .detail(self.s(
                                "演示命令只更新下方提示",
                                "Demo commands update the notice below.",
                            ))
                            .child(
                                natsu_ui::Menu::new(
                                    "commands",
                                    self.s("更多操作", "More actions"),
                                    commands,
                                )
                                .submenu(
                                    1,
                                    groups,
                                    cx.listener(move |s, i: &usize, _, cx| {
                                        s.message = Some(
                                            format!("{} · {}", commands[1], groups[*i]).into(),
                                        );
                                        cx.notify()
                                    }),
                                )
                                .on_select(cx.listener(
                                    move |s, i: &usize, _, cx| {
                                        s.message = Some(
                                            format!("{} · {}", commands[*i], s.s("模拟", "Demo"))
                                                .into(),
                                        );
                                        cx.notify()
                                    },
                                )),
                            ),
                    )
                    .child(Divider)
                    .child(Row::new(self.s("文件范围", "File scope")).child(self.select(cx)))
                    .child(Divider)
                    .child(
                        Row::new(self.s("图标选择", "Icon picker"))
                            .detail(self.s(
                                "展开后输入字母筛选，例如 star。退格键删除，方向键选择。",
                                "Type star to filter. Backspace erases. Arrow keys move.",
                            ))
                            .child(Icon::new(self.picked))
                            .child(
                                Select::new(
                                    "long",
                                    self.s("选择图标", "Choose icon"),
                                    icons,
                                    I::ALL.iter().position(|v| *v == self.picked).unwrap(),
                                )
                                .filterable()
                                .on_change(cx.listener(
                                    |s, i: &usize, _, cx| {
                                        s.picked = I::ALL[*i];
                                        cx.notify()
                                    },
                                )),
                            ),
                    ),
            )
            .child(pair(
                Group::new()
                    .child(title(I::Palette, self.s("弹出面板", "Popover")))
                    .child(note(
                        self.s(
                            "调整主题和磨砂，点击外部收起",
                            "Change the tint or frost. Click outside to close.",
                        ),
                        t,
                    ))
                    .child(
                        line().child(
                            Button::new("prefs", self.s("快速设置", "Quick settings"))
                                .icon(I::Palette)
                                .on_click(cx.listener(|s, e: &ClickEvent, _, cx| {
                                    s.pop = Some(e.position());
                                    cx.notify()
                                })),
                        ),
                    ),
                Group::new()
                    .child(title(I::Window, self.s("确认对话框", "Dialog")))
                    .child(note(
                        self.s(
                            "按 Esc 取消，Tab 在弹窗内移动",
                            "Esc cancels. Tab stays inside the dialog.",
                        ),
                        t,
                    ))
                    .child(
                        line().child(
                            Button::new("confirm", self.s("清空记录", "Clear history"))
                                .danger()
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.dialog = true;
                                    cx.notify()
                                })),
                        ),
                    ),
            ))
            .child(self.report(t))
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
                            .child(title(I::Star, self.s("内置图标", "Built-in icons")))
                            .child(Badge::new(format!("Hugeicons  ·  {}", I::ALL.len()))),
                    )
                    .child(grid),
            )
            .child(
                Group::new()
                    .child(title(I::Eye, self.s("尺寸预览", "Preview")))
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
    fn report(&self, _t: Theme) -> impl IntoElement + 'static {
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
