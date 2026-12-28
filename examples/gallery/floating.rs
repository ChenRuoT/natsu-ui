//! What appears on top or answers back: feedback, menus and overlays.
use super::*;
use crate::{app::PAGES, pages::*};
use natsu_ui::{IconName as I, MenuItem};
use std::time::Duration;

impl Gallery {
    pub fn toast(&mut self, toast: Toast, w: &mut Window, cx: &mut Context<Self>) {
        self.toasts.push(toast.show(w, cx));
    }
    /// One message of each kind.
    pub fn say(&mut self, kind: usize, w: &mut Window, cx: &mut Context<Self>) {
        let toast = match kind {
            0 => Toast::new(self.s("已保存", "Saved"), Tone::Success),
            1 => Toast::new(self.s("已移到归档", "Moved to the archive"), Tone::Neutral)
                .detail(self.s("3 个文件", "3 files"))
                .action(self.s("撤销", "Undo"), |w, cx| {
                    Toast::new("↩", Tone::Neutral).show(w, cx);
                }),
            2 => {
                let id = Toast::pending(self.s("正在上传…", "Uploading…")).show(w, cx);
                self.toasts.push(id);
                let done = self.s("上传完成", "Uploaded");
                cx.spawn(async move |_, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(1800))
                        .await;
                    cx.update(|cx| id.update(Toast::new(done, Tone::Success), cx))
                })
                .detach();
                return;
            }
            _ => Toast::new(self.s("无法连接", "Cannot connect"), Tone::Danger).detail(self.s(
                "错误会一直留在这里，直到收起",
                "Problems stay until they are put away",
            )),
        };
        self.toast(toast, w, cx)
    }
    /// Pretend to work, then succeed. Shared by the two buttons that show it.
    pub fn pretend(
        &mut self,
        cx: &mut Context<Self>,
        phase: impl Fn(&mut Demo) -> &mut Phase + 'static,
    ) {
        *phase(&mut self.demo) = Phase::Pending;
        cx.notify();
        cx.spawn(async move |this, cx| {
            for (wait, next) in [(1300, Phase::Done), (1700, Phase::Idle)] {
                cx.background_executor()
                    .timer(Duration::from_millis(wait))
                    .await;
                let kept = this.update(cx, |s, cx| {
                    let now = phase(&mut s.demo);
                    // A reset in between wins.
                    let keep = *now != Phase::Idle;
                    if keep {
                        *now = next;
                    }
                    cx.notify();
                    keep
                });
                if !kept.unwrap_or(false) {
                    return;
                }
            }
        })
        .detach();
    }
    pub fn palette(&self, cx: &mut Context<Self>) -> CommandPalette {
        let go = self.s("前往", "Go to");
        let looks = self.s("外观", "Appearance");
        let mut commands: Vec<Command> = PAGES
            .iter()
            .map(|(_, cn, en, icon)| {
                Command::new(self.s(cn, en))
                    .keywords(format!("{cn} {en}"))
                    .group(go)
                    .icon(*icon)
            })
            .collect();
        commands.push(
            Command::new(self.s("切换深色与浅色", "Toggle dark mode"))
                .keywords("dark light theme")
                .group(looks)
                .icon(I::Sun),
        );
        commands.push(
            Command::new(self.s("切换整窗玻璃", "Toggle glass everywhere"))
                .keywords("glass reach")
                .group(looks)
                .icon(I::Window),
        );
        commands.push(
            Command::new(self.s("换一套光场配色", "Next garden colours"))
                .keywords("palette gradient bloom color")
                .group(looks)
                .icon(I::Palette),
        );
        commands.push(
            Command::new(self.s("换一款界面字体", "Next typeface"))
                .keywords("font sans serif face")
                .group(looks)
                .icon(I::Edit),
        );
        commands.push(
            Command::new(self.s("重置所有示例", "Reset all examples"))
                .keywords("reset")
                .group(looks)
                .icon(I::Reset),
        );
        let close = cx.listener(|s, _: &(), _, cx| {
            s.demo.palette = false;
            cx.notify()
        });
        CommandPalette::new(
            "palette",
            self.s("命令面板", "Command palette"),
            commands,
            self.s("没有匹配的命令", "No matching command"),
            move |w, cx| close(&(), w, cx),
        )
        .placeholder(self.s("搜索页面与命令", "Search pages and commands"))
        .on_run(cx.listener(|s, i: &usize, _, cx| {
            let t = cx.theme();
            match i.checked_sub(PAGES.len()) {
                None => s.activate(PAGES[*i].0, cx),
                Some(0) => t
                    .with_mode(if t.mode == Mode::Dark {
                        Mode::Light
                    } else {
                        Mode::Dark
                    })
                    .install(cx),
                Some(1) => if Reach::effective(cx) == Reach::Window {
                    Reach::Sidebar
                } else {
                    Reach::Window
                }
                .install(cx),
                Some(2) => {
                    s.follow = false;
                    t.with_bloom(after(&Bloom::ALL, t.bloom)).install(cx)
                }
                Some(3) => t.with_face(after(&s.faces, t.face)).install(cx),
                _ => s.reset(cx),
            }
        }))
    }
    pub fn drawer(&self, cx: &mut Context<Self>) -> Drawer {
        let t = cx.theme();
        let close = cx.listener(|s, _: &(), _, cx| {
            s.demo.drawer = false;
            cx.notify()
        });
        Drawer::new(
            "drawer",
            self.s("文件信息", "File details"),
            self.s("关闭抽屉", "Close drawer"),
            move |w, cx| close(&(), w, cx),
        )
        .child(
            Facts::new()
                .names(px(84.))
                .row(self.s("名称", "Name"), "glass.hlsl")
                .row(self.s("类型", "Kind"), "HLSL")
                .row(self.s("大小", "Size"), "21.4 KB")
                .row(
                    self.s("状态", "Status"),
                    Badge::new(self.s("已修改", "Modified")).tone(Tone::Warning),
                ),
        )
        .child(Divider)
        .child(SectionLabel::new(self.s("备注", "Note")))
        .child(
            TextInput::new(
                "drawer-note",
                self.s("备注", "Note"),
                self.demo.notes.clone(),
            )
            .placeholder(self.s("和「文本与输入」页共用", "Shared with the text page"))
            .rows(4, 8)
            .on_change(self.set(cx, |d, v: &SharedString| d.notes = v.clone())),
        )
        .child(self.notice_row(cx))
        .child(Divider)
        .child(note(
            self.s(
                "按 Esc 或点击外部收起，焦点会回到原来的按钮",
                "Esc or a click outside closes it, and the focus returns.",
            ),
            t,
        ))
    }
    fn notice_row(&self, cx: &mut Context<Self>) -> Row {
        Row::new(self.s("完成后通知", "Notify when done")).child(self.notify_switch(cx))
    }
    pub fn feedback(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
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
                        across().child(title(self.s("通知栏", "Notice"))).child(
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
                    .child(title(self.s("进度与等待", "Progress & loading")))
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
                    .child(line().child(self.primary(cx))),
                Group::new().child(
                    EmptyState::new(
                        I::Inbox,
                        self.s("暂无收藏", "No favorites"),
                        self.s("在操作页添加第一项", "Add your first item in Actions."),
                    )
                    .child(
                        Button::new("see", self.s("前往操作页", "Open actions"))
                            .on_click(cx.listener(|s, _, _, cx| s.activate(Page::Actions, cx))),
                    ),
                ),
            ))
            .child(self.toast_card(cx))
            .child(pair(
                Group::new()
                    .child(title(self.s("加载占位", "Skeleton")))
                    .child(
                        div()
                            .flex()
                            .gap(px(12.))
                            .child(Skeleton::round(px(36.)))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .justify_center()
                                    .gap(px(9.))
                                    .child(Skeleton::line(0.5))
                                    .child(Skeleton::line(0.85)),
                            ),
                    )
                    .child(Skeleton::block(px(56.))),
                Group::new()
                    .child(title(self.s("环形进度", "Progress ring")))
                    .child(
                        line()
                            .gap(px(20.))
                            .child(
                                ProgressRing::new(
                                    "ring",
                                    self.s("整体进度", "Overall progress"),
                                    self.range,
                                )
                                .size(px(76.))
                                .child(
                                    div()
                                        .text_size(px(16.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(format!("{}%", (self.range * 100.).round() as i32)),
                                ),
                            )
                            .child(
                                ProgressRing::new("ring-2", self.s("已通过", "Passed"), 0.92)
                                    .tone(Tone::Success),
                            )
                            .child(
                                ProgressRing::new("ring-3", self.s("空间", "Space"), 0.78)
                                    .size(px(28.))
                                    .tone(Tone::Warning),
                            ),
                    )
                    .child(note(
                        self.s("跟随上方滑条变化", "Follows the slider above"),
                        t,
                    )),
            ))
            .child(self.report(t))
    }
    fn toast_card(&self, cx: &mut Context<Self>) -> Group {
        let t = cx.theme();
        let names = [
            self.s("成功消息", "Success"),
            self.s("可撤销", "With undo"),
            self.s("进行中", "In progress"),
            self.s("出错了", "A problem"),
        ];
        let mut row = line();
        for (i, name) in names.into_iter().enumerate() {
            row = row.child(
                Button::new(("say", i), name)
                    .on_click(cx.listener(move |s, _, w, cx| s.say(i, w, cx))),
            );
        }
        Group::new()
            .child(title(self.s("消息提示", "Toasts")))
            .child(row)
            .child(note(
                self.s(
                    "最多同时出现三条。指针停留时不会消失，向右拖可以收起。",
                    "Three at a time. They wait under the pointer, and a drag to the right puts them away.",
                ),
                t,
            ))
    }
    pub fn overlays(&self, cx: &mut Context<Self>) -> Div {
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
                    .child(title(self.s("菜单与选择器", "Menu & select")))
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
                    .child(title(self.s("弹出面板", "Popover")))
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
                    .child(title(self.s("确认对话框", "Dialog")))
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
            .child(pair(
                Group::new()
                    .child(title(self.s("命令面板与抽屉", "Palette & drawer")))
                    .child(
                        line()
                            .child(
                                Button::new("open-palette", self.s("打开命令面板", "Open palette"))
                                    .icon(I::Command)
                                    .on_click(cx.listener(|s, _, _, cx| {
                                        s.demo.palette = true;
                                        cx.notify()
                                    })),
                            )
                            .child(
                                Button::new("open-drawer", self.s("打开抽屉", "Open drawer"))
                                    .icon(I::Sidebar)
                                    .on_click(cx.listener(|s, _, _, cx| {
                                        s.demo.drawer = true;
                                        cx.notify()
                                    })),
                            ),
                    )
                    .child(line().child(Shortcut::new("ctrl-k")).child(note(
                        self.s("在任何一页打开面板", "Opens it on any page"),
                        t,
                    ))),
                Group::new()
                    .child(title(self.s("右键菜单", "Context menu")))
                    .child(
                        ContextMenu::new(
                            "context",
                            self.s("文件操作", "File actions"),
                            [
                                MenuItem::new(self.s("打开", "Open"))
                                    .icon(I::FolderOpen)
                                    .shortcut("enter"),
                                MenuItem::new(self.s("复制路径", "Copy path"))
                                    .icon(I::Copy)
                                    .shortcut("ctrl-shift-c"),
                                MenuItem::new(self.s("重命名", "Rename"))
                                    .icon(I::Edit)
                                    .shortcut("f2"),
                                MenuItem::new(self.s("删除文件", "Delete file"))
                                    .icon(I::Trash)
                                    .danger()
                                    .parted(),
                            ],
                        )
                        .on_select(cx.listener(|s, i: &usize, w, cx| {
                            let names = [
                                s.s("已打开", "Opened"),
                                s.s("已复制路径", "Path copied"),
                                s.s("重命名", "Rename"),
                                s.s("已删除", "Deleted"),
                            ];
                            let toast = Toast::new(names[*i], Tone::Neutral)
                                .detail(s.s("模拟操作", "Demo only"));
                            s.toast(toast, w, cx)
                        }))
                        .child(
                            div()
                                .h(px(72.))
                                .rounded(px(10.))
                                .bg(t.fill)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(note(self.s("在这里点右键", "Right-click here"), t)),
                        ),
                    ),
            ))
            .child(self.report(t))
    }
}

/// The next one round, or the first if the current one is not among them.
fn after<T: Copy + PartialEq>(all: &[T], now: T) -> T {
    let at = all.iter().position(|v| *v == now).map_or(0, |i| i + 1);
    all[at % all.len()]
}
