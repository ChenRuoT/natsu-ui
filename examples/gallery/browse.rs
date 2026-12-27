//! Pages for getting around: navigation, lists and data.
use super::*;
use crate::pages::*;
use natsu_ui::IconName as I;

/// Name, kind, size in bytes and day of change.
type File = (&'static str, &'static str, u32, (i32, u8, u8));
const FILES: [File; 14] = [
    ("material.rs", "Rust", 11_840, (2026, 7, 14)),
    ("theme.rs", "Rust", 8_260, (2026, 7, 9)),
    ("overlay.rs", "Rust", 10_420, (2026, 7, 12)),
    ("glass.hlsl", "HLSL", 21_930, (2026, 7, 15)),
    ("garden.rs", "Rust", 30_610, (2026, 6, 28)),
    ("README.md", "Markdown", 6_120, (2026, 7, 15)),
    ("menu.rs", "Rust", 33_480, (2026, 7, 13)),
    ("slider.rs", "Rust", 7_050, (2026, 7, 2)),
    ("choice.rs", "Rust", 22_140, (2026, 7, 11)),
    ("editor.rs", "Rust", 23_770, (2026, 7, 13)),
    ("NOTICE", "Text", 2_310, (2026, 6, 20)),
    ("design.md", "Markdown", 14_880, (2026, 7, 10)),
    ("search.svg", "SVG", 640, (2026, 5, 31)),
    ("Cargo.toml", "TOML", 1_720, (2026, 7, 15)),
];
/// The host sorts. The table only shows what it is given.
fn sorted(by: Option<(usize, SortOrder)>) -> Vec<usize> {
    let mut rows: Vec<usize> = (0..FILES.len()).collect();
    if let Some((column, order)) = by {
        rows.sort_by(|a, b| {
            let (a, b) = (FILES[*a], FILES[*b]);
            let o = match column {
                0 => a.0.to_lowercase().cmp(&b.0.to_lowercase()),
                1 => a.1.cmp(b.1),
                2 => a.2.cmp(&b.2),
                _ => a.3.cmp(&b.3),
            };
            if order == SortOrder::Descending {
                o.reverse()
            } else {
                o
            }
        });
    }
    rows
}

impl Gallery {
    pub fn navigation(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let d = &self.demo;
        let docs = ["theme.rs", "material.rs", "README.md"];
        let texts = [
            self.s("基本信息与最近的改动", "Basics and recent changes"),
            self.s("谁可以查看与修改", "Who may read and change it"),
            self.s("还有 3 条讨论没有回复", "Three threads await a reply"),
        ];
        let tabs = Group::new()
            .child(title(self.s("标签页", "Tabs")))
            .child(
                Tabs::new(
                    "tabs",
                    self.s("项目分区", "Project sections"),
                    [
                        Tab::new(self.s("概况", "Summary")),
                        Tab::new(self.s("成员", "Members")),
                        Tab::new(self.s("讨论", "Threads")).count(3),
                    ],
                    d.section,
                )
                .on_change(self.set(cx, |d, v: &usize| d.section = *v)),
            )
            .child(note(texts[d.section], t))
            .child(div().h(px(2.)))
            .child(if d.docs.is_empty() {
                line()
                    .child(
                        Button::new("reopen", self.s("重新打开标签", "Reopen tabs")).on_click(
                            cx.listener(|s, _, _, cx| {
                                s.demo.docs = vec![0, 1, 2];
                                cx.notify()
                            }),
                        ),
                    )
                    .into_any_element()
            } else {
                Tabs::new(
                    "docs",
                    self.s("打开的文件", "Open files"),
                    d.docs.iter().map(|i| Tab::new(docs[*i]).icon(I::File)),
                    d.doc,
                )
                .documents()
                .on_change(self.set(cx, |d, v: &usize| d.doc = *v))
                .on_close(
                    self.s("关闭", "Close"),
                    self.set(cx, |d, v: &usize| {
                        d.docs.remove(*v);
                        if d.doc >= *v && d.doc > 0 {
                            d.doc -= 1
                        }
                    }),
                )
                .into_any_element()
            });
        let garden = HydrangeaGarden::new("bar-garden")
            .paused(self.pause)
            .feather(Edges {
                top: px(20.),
                right: px(60.),
                bottom: px(20.),
                left: px(60.),
            })
            .strength(1.);
        let floating = div()
            .w_full()
            .relative()
            .h(px(132.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .child(div().absolute().inset_0().child(garden))
            .child(
                TabBar::new(
                    "bar",
                    self.s("主分区", "Main sections"),
                    [
                        Tab::new(self.s("今天", "Today")).icon(I::Sun),
                        Tab::new(self.s("项目", "Projects")).icon(I::Folder),
                        Tab::new(self.s("动态", "Activity")).icon(I::Activity),
                        Tab::new(self.s("设置", "Settings")).icon(I::Settings),
                    ],
                    d.bar,
                )
                .on_change(self.set(cx, |d, v: &usize| d.bar = *v)),
            );
        let path = [
            self.s("工作区", "Workspace"),
            "natsu-ui",
            "src",
            "garden",
            "field.rs",
        ];
        stack()
            .child(floating)
            .child(tabs)
            .child(
                Group::new()
                    .child(
                        across().child(title(self.s("步骤", "Steps"))).child(
                            line()
                                .child(
                                    Button::new("back", self.s("上一步", "Back"))
                                        .ghost()
                                        .on_click(cx.listener(|s, _, _, cx| {
                                            s.demo.step -= 1;
                                            cx.notify()
                                        }))
                                        .when(d.step == 0, |v| {
                                            v.disabled(self.s("已是第一步", "First step"))
                                        }),
                                )
                                .child(
                                    Button::new("next", self.s("下一步", "Next"))
                                        .on_click(cx.listener(|s, _, _, cx| {
                                            s.demo.step += 1;
                                            cx.notify()
                                        }))
                                        .when(d.step == 4, |v| {
                                            v.disabled(self.s("全部完成", "All done"))
                                        }),
                                ),
                        ),
                    )
                    .child(Steps::new(
                        self.s("发布步骤", "Release steps"),
                        [
                            Choice::new(self.s("检查", "Check"))
                                .detail(self.s("测试与格式", "Tests, format")),
                            Choice::new(self.s("打包", "Package"))
                                .detail(self.s("生成程序", "Build it")),
                            Choice::new(self.s("校验", "Verify"))
                                .detail(self.s("比对截图", "Compare images")),
                            Choice::new(self.s("发布", "Publish")),
                        ],
                        d.step,
                    )),
            )
            .child(pair(
                Group::new()
                    .child(title(self.s("路径", "Breadcrumb")))
                    .child(
                        Breadcrumb::new(
                            "path",
                            self.s("当前位置", "Location"),
                            path.into_iter().enumerate().map(|(i, name)| {
                                let tab = Tab::new(name);
                                if i == 0 { tab.icon(I::Folder) } else { tab }
                            }),
                        )
                        .fold(self.s("中间的目录", "Folders between"))
                        .on_select(cx.listener(
                            move |s, i: &usize, w, cx| {
                                s.toast(Toast::new(path[*i], Tone::Neutral), w, cx)
                            },
                        )),
                    ),
                Group::new()
                    .child(title(self.s("分页", "Pagination")))
                    .child(
                        Pagination::new(
                            "pages",
                            self.s("结果分页", "Result pages"),
                            d.leaf,
                            24,
                            self.s("上一页", "Previous page"),
                            self.s("下一页", "Next page"),
                        )
                        .on_change(self.set(cx, |d, v: &usize| d.leaf = *v)),
                    ),
            ))
    }
    pub fn data(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let d = &self.demo;
        let words = self.dates();
        let rows = sorted(d.sort);
        let current = d.row.map(|r| rows[r]);
        let figures = Group::new().child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(20.))
                .child(
                    Stat::new(self.s("本周运行", "Runs this week"), "1,284")
                        .delta(
                            self.s("比上周多 12%", "12% more than last week"),
                            Tone::Success,
                        )
                        .trend([3., 4., 3.5, 5., 4.6, 6.2, 7.]),
                )
                .child(
                    Stat::new(self.s("平均耗时", "Average time"), "4.6 s")
                        .delta(self.s("慢了 0.4 秒", "0.4 s slower"), Tone::Warning)
                        .trend([4., 4.1, 4., 4.3, 4.2, 4.5, 4.6]),
                )
                .child(
                    Stat::new(self.s("失败", "Failures"), "3")
                        .delta(
                            self.s("比上周少 5 次", "5 fewer than last week"),
                            Tone::Success,
                        )
                        .trend([8., 7., 7., 5., 6., 4., 3.]),
                ),
        );
        let table = Group::new()
            .child(across().child(title(self.s("表格", "Table"))).child(note(
                current.map_or(self.s("未选择", "Nothing selected"), |i| FILES[i].0),
                t,
            )))
            .child(
                Table::new(
                    "files",
                    self.s("源文件", "Source files"),
                    [
                        Column::new(self.s("名称", "Name")).sortable(),
                        Column::new(self.s("类型", "Kind"))
                            .width(px(100.))
                            .sortable(),
                        Column::new(self.s("大小", "Size"))
                            .width(px(80.))
                            .right()
                            .sortable(),
                        Column::new(self.s("修改日期", "Changed"))
                            .width(px(130.))
                            .right()
                            .sortable(),
                    ],
                    rows.len(),
                    move |r, c, _, cx| {
                        let (name, kind, size, (y, m, day)) = FILES[rows[r]];
                        let quiet = cx.theme().secondary;
                        match c {
                            0 => div().truncate().child(name),
                            1 => div().text_color(quiet).child(kind),
                            2 => div().child(format!("{:.1} KB", size as f32 / 1024.)),
                            _ => div()
                                .text_color(quiet)
                                .child((words.day)(Date::new(y, m, day).unwrap())),
                        }
                    },
                )
                .rows(6)
                .selected(d.row)
                .sorted(d.sort)
                .on_sort(self.set(cx, |d, column: &usize| {
                    // The chosen file stays chosen, wherever it lands.
                    let file = d.row.map(|r| sorted(d.sort)[r]);
                    d.sort = Some(match d.sort {
                        Some((c, order)) if c == *column => (c, order.reversed()),
                        _ => (*column, SortOrder::Ascending),
                    });
                    d.row = file.and_then(|f| sorted(d.sort).iter().position(|i| *i == f));
                }))
                .on_change(self.set(cx, |d, v: &usize| d.row = Some(*v)))
                .on_open(cx.listener(|s, r: &usize, w, cx| {
                    let name = FILES[sorted(s.demo.sort)[*r]].0;
                    s.toast(
                        Toast::new(name, Tone::Info).detail(s.s("已打开 · 模拟", "Opened · Demo")),
                        w,
                        cx,
                    )
                })),
            );
        let file = |key: &'static str, name: &'static str| TreeItem::new(key, name).icon(I::File);
        let tree = Group::new().child(title(self.s("目录树", "Tree"))).child(
            Tree::new(
                "tree",
                self.s("项目文件", "Project files"),
                [
                    TreeItem::new("assets", "assets")
                        .icon(I::Folder)
                        .children([TreeItem::new("assets/icons", "icons")
                            .icon(I::Folder)
                            .note("57")
                            .children([
                                file("assets/icons/search", "search.svg"),
                                file("assets/icons/star", "star.svg"),
                            ])]),
                    TreeItem::new("src", "src").icon(I::Folder).children([
                        TreeItem::new("src/garden", "garden")
                            .icon(I::Folder)
                            .children([file("src/garden/field.rs", "field.rs")]),
                        file("src/material.rs", "material.rs"),
                        file("src/theme.rs", "theme.rs"),
                    ]),
                    file("Cargo.toml", "Cargo.toml"),
                ],
                &d.open,
                d.node.clone(),
            )
            .rows(8)
            .on_change(self.set(cx, |d, v: &SharedString| d.node = Some(v.clone())))
            .on_toggle(self.set(cx, |d, v: &SharedString| {
                match d.open.iter().position(|k| k == v) {
                    Some(at) => drop(d.open.remove(at)),
                    None => d.open.push(v.clone()),
                }
            })),
        );
        let people = [
            (
                self.s("林夏", "Lin Xia"),
                self.s("界面设计", "Design"),
                Tone::Success,
            ),
            (
                self.s("周遥", "Zhou Yao"),
                self.s("渲染后端", "Rendering"),
                Tone::Warning,
            ),
            ("Mina Ortiz", self.s("测试", "Testing"), Tone::Success),
            (
                self.s("陆川", "Lu Chuan"),
                self.s("文档", "Documentation"),
                Tone::Neutral,
            ),
        ];
        let list = Group::new()
            .child(
                across()
                    .child(title(self.s("列表与头像", "List & avatars")))
                    .child(
                        AvatarStack::new(
                            self.s("参与者", "Participants"),
                            people
                                .iter()
                                .map(|p| Avatar::new(p.0))
                                .chain([Avatar::new("Ada K"), Avatar::new("Noor")]),
                        )
                        .most(3),
                    ),
            )
            .child(
                ListBox::new(
                    "people",
                    self.s("成员", "Members"),
                    people.map(|(name, role, tone)| {
                        ListItem::new(name)
                            .detail(role)
                            .avatar(Avatar::new(name).presence(tone))
                            .note(match tone {
                                Tone::Success => self.s("在线", "Online"),
                                Tone::Warning => self.s("忙碌", "Busy"),
                                _ => self.s("离线", "Away"),
                            })
                    }),
                    d.person,
                )
                .rows(4)
                .on_change(self.set(cx, |d, v: &usize| d.person = Some(*v))),
            );
        let story = Group::new()
            .child(title(self.s("时间线", "Timeline")))
            .child(Timeline::new(
                self.s("运行记录", "Run history"),
                [
                    TimelineItem::new(self.s("开始检查", "Check started"))
                        .time("09:30")
                        .tone(Tone::Info),
                    TimelineItem::new(self.s("测试通过", "Tests passed"))
                        .detail(self.s("三种材质配置，全部通过", "All three material builds"))
                        .time("09:34")
                        .tone(Tone::Success),
                    TimelineItem::new(self.s("一张截图不同", "One image differs"))
                        .detail(self.s("深色对话框的边缘", "The edge of the dark dialog"))
                        .time("09:35")
                        .tone(Tone::Warning),
                    TimelineItem::new(self.s("等待确认", "Waiting for review")).pending(),
                ],
            ));
        let facts = Group::new()
            .child(title(self.s("属性与代码", "Facts & code")))
            .child(
                Facts::new()
                    .names(px(72.))
                    .row(self.s("版本", "Version"), env!("CARGO_PKG_VERSION"))
                    .row(
                        self.s("状态", "Status"),
                        Badge::new(self.s("可用", "Available")).tone(Tone::Success),
                    )
                    .row(
                        self.s("提交", "Commit"),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .child("e29e8e2")
                            .child(CopyButton::new(
                                "copy-commit",
                                self.s("复制提交号", "Copy commit"),
                                self.s("已复制", "Copied"),
                                "e29e8e2",
                            )),
                    ),
            )
            .child(
                CodeBlock::new(
                    "code",
                    "Rust",
                    "Button::new(\"save\", \"Save\")\n    .primary()\n    .on_click(|_, _, _| {})",
                )
                .copy(self.s("复制代码", "Copy code"), self.s("已复制", "Copied"))
                .numbered(),
            );
        stack()
            .child(figures)
            .child(table)
            .child(pair(tree, list))
            .child(pair(story, facts))
    }
}
