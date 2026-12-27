//! Pages with something to fill in: text, choices, dates and forms.
use super::*;
use crate::pages::*;
use natsu_ui::IconName as I;

/// Everything the newer examples hold. The components keep none of it.
pub struct Demo {
    pub name: SharedString,
    pub query: SharedString,
    pub secret: SharedString,
    pub notes: SharedString,
    pub model: SharedString,
    pub tags: Vec<SharedString>,
    pub shortcut: Option<SharedString>,
    pub width: f64,
    pub density: usize,
    pub plan: usize,
    pub filters: Vec<usize>,
    pub ranged: bool,
    pub from: Option<Date>,
    pub until: Option<Date>,
    pub due: Option<Date>,
    pub time: [usize; 2],
    pub fold: Option<usize>,
    pub pane: Pixels,
    pub section: usize,
    pub docs: Vec<usize>,
    pub doc: usize,
    pub step: usize,
    pub leaf: usize,
    pub bar: usize,
    pub row: Option<usize>,
    pub sort: Option<(usize, SortOrder)>,
    pub person: Option<usize>,
    pub open: Vec<SharedString>,
    pub node: Option<SharedString>,
    pub sync: Phase,
    pub erase: Phase,
    pub palette: bool,
    pub drawer: bool,
}
impl Default for Demo {
    fn default() -> Self {
        Self {
            name: "Natsu".into(),
            query: "".into(),
            secret: "sk-natsu-2026".into(),
            notes: "".into(),
            model: "".into(),
            tags: vec!["gpui".into(), "glass".into()],
            shortcut: Some("ctrl-shift-p".into()),
            width: 72.,
            density: 1,
            plan: 0,
            filters: vec![0, 2],
            ranged: false,
            from: Date::new(2026, 7, 15),
            until: None,
            due: None,
            time: [9, 30],
            fold: Some(0),
            pane: px(190.),
            section: 0,
            docs: vec![0, 1, 2],
            doc: 1,
            step: 1,
            leaf: 4,
            bar: 0,
            row: Some(1),
            sort: Some((2, SortOrder::Descending)),
            person: Some(0),
            open: vec!["src".into()],
            node: Some("src/theme.rs".into()),
            sync: Phase::Idle,
            erase: Phase::Idle,
            palette: false,
            drawer: false,
        }
    }
}

fn day_cn(d: Date) -> SharedString {
    format!("{} 年 {} 月 {} 日", d.year(), d.month(), d.day()).into()
}
fn month_cn(d: Date) -> SharedString {
    format!("{} 年 {} 月", d.year(), d.month()).into()
}
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
fn day_en(d: Date) -> SharedString {
    let month = &MONTHS[d.month() as usize - 1][..3];
    format!("{month} {}, {}", d.day(), d.year()).into()
}
fn month_en(d: Date) -> SharedString {
    format!("{} {}", MONTHS[d.month() as usize - 1], d.year()).into()
}

impl Gallery {
    /// One handler per value keeps the examples short.
    pub fn set<T: 'static>(
        &self,
        cx: &mut Context<Self>,
        f: impl Fn(&mut Demo, &T) + 'static,
    ) -> impl Fn(&T, &mut Window, &mut App) + 'static {
        cx.listener(move |s, v: &T, _, cx| {
            f(&mut s.demo, v);
            cx.notify()
        })
    }
    pub fn dates(&self) -> DateWords {
        let days = if self.en {
            ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]
        } else {
            ["一", "二", "三", "四", "五", "六", "日"]
        };
        DateWords {
            weekdays: days.map(Into::into),
            previous: self.s("上个月", "Previous month").into(),
            next: self.s("下个月", "Next month").into(),
            month: if self.en { month_en } else { month_cn },
            day: if self.en { day_en } else { day_cn },
        }
    }
    pub fn text(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let d = &self.demo;
        let named = !d.name.trim().is_empty();
        stack()
            .child(pair(
                Group::new()
                    .child(title(self.s("单行文本", "Single line")))
                    .child(
                        Field::new(self.s("显示名称", "Display name"))
                            .bare()
                            .map(|f| {
                                if named {
                                    f.hint(self.s("最多 24 个字符", "Up to 24 characters"))
                                } else {
                                    f.error(self.s("名称不能为空", "A name is required"))
                                }
                            })
                            .child(
                                TextInput::new(
                                    "name",
                                    self.s("显示名称", "Display name"),
                                    d.name.clone(),
                                )
                                .placeholder(self.s("输入名称", "Enter a name"))
                                .limit(24)
                                .invalid(!named)
                                .clearable(self.s("清除名称", "Clear name"))
                                .on_change(self.set(cx, |d, v: &SharedString| d.name = v.clone())),
                            ),
                    )
                    .child(
                        TextInput::search(
                            "query",
                            self.s("搜索文件", "Search files"),
                            d.query.clone(),
                        )
                        .placeholder(self.s("搜索文件", "Search files"))
                        .clearable(self.s("清除搜索", "Clear search"))
                        .on_change(self.set(cx, |d, v: &SharedString| d.query = v.clone())),
                    )
                    .child(
                        TextInput::new(
                            "secret",
                            self.s("访问令牌", "Access token"),
                            d.secret.clone(),
                        )
                        .icon(I::Lock)
                        .secret()
                        .on_change(self.set(cx, |d, v: &SharedString| d.secret = v.clone())),
                    )
                    .child(
                        TextInput::new(
                            "locked-text",
                            self.s("只读地址", "Read-only path"),
                            "E:\\natsu-ui",
                        )
                        .icon(I::Folder)
                        .disabled(self.s("由项目决定", "Set by the project")),
                    ),
                Group::new()
                    .child(title(self.s("多行文本", "Several lines")))
                    .child(
                        TextInput::new(
                            "notes",
                            self.s("提交说明", "Commit message"),
                            d.notes.clone(),
                        )
                        .placeholder(self.s(
                            "写下这次改动。Enter 换行，内容变多时自动增高。",
                            "Describe the change. Enter adds a line, and the field grows.",
                        ))
                        .rows(5, 9)
                        .on_change(self.set(cx, |d, v: &SharedString| d.notes = v.clone())),
                    )
                    .child(note(
                        self.s(
                            "Ctrl Z 撤销，双击选词，三击选行",
                            "Ctrl Z undoes. Double-click selects a word, triple a line.",
                        ),
                        t,
                    )),
            ))
            .child(pair(
                Group::new()
                    .child(title(self.s("可输入的选择", "Type or choose")))
                    .child(
                        Combobox::new(
                            "model",
                            self.s("模型名称", "Model"),
                            d.model.clone(),
                            ["natsu-large", "natsu-small", "natsu-vision", "local-7b"],
                        )
                        .placeholder(self.s("选择或直接输入", "Choose or type any name"))
                        .on_change(self.set(cx, |d, v: &SharedString| d.model = v.clone())),
                    )
                    .child(
                        TagInput::new(
                            "tags",
                            self.s("标签", "Tags"),
                            d.tags.clone(),
                            self.s("移除", "Remove"),
                        )
                        .placeholder(self.s("输入后按 Enter", "Press Enter to add"))
                        .on_change(self.set(cx, |d, v: &Vec<SharedString>| d.tags = v.clone())),
                    )
                    .child(note(
                        self.s("标签重复时只保留一个", "A tag is only kept once"),
                        t,
                    )),
                Group::new()
                    .child(title(self.s("数字与快捷键", "Numbers & shortcuts")))
                    .child(
                        Row::new(self.s("行宽", "Line width"))
                            .detail(
                                self.s("40 到 120，也可用方向键", "40 to 120, or use the arrows"),
                            )
                            .child(
                                NumberInput::new(
                                    "width",
                                    self.s("行宽", "Line width"),
                                    d.width,
                                    40. ..=120.,
                                    self.s("行宽减少", "Narrower"),
                                    self.s("行宽增加", "Wider"),
                                )
                                .step(4.)
                                .on_change(self.set(cx, |d, v: &f64| d.width = *v)),
                            ),
                    )
                    .child(Divider)
                    .child(
                        Row::new(self.s("打开命令面板", "Command palette"))
                            .detail(self.s("点击后按下新的组合", "Click, then press the new keys"))
                            .child(
                                ShortcutInput::new(
                                    "record",
                                    self.s("录制快捷键", "Record shortcut"),
                                    d.shortcut.clone(),
                                    self.s("未设置", "Not set"),
                                    self.s("请按键…", "Press keys…"),
                                    self.s("清除快捷键", "Clear shortcut"),
                                )
                                .on_change(
                                    self.set(cx, |d, v: &Option<SharedString>| {
                                        d.shortcut = v.clone()
                                    }),
                                ),
                            ),
                    ),
            ))
    }
    pub fn selection(&self, cx: &mut Context<Self>) -> Div {
        let d = &self.demo;
        let toggles = Group::new()
            .child(title(self.s("开关与复选", "Toggles")))
            .child(Row::new(self.s("完成后通知", "Notify when done")).child(self.notify_switch(cx)))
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
            );
        let ranges = Group::new()
            .child(title(self.s("范围与数值", "Ranges")))
            .child(Row::new(self.s("运行方式", "Mode")).child(self.segment(cx)))
            .child(Row::new(self.s("数量", "Quantity")).child(self.count(cx)))
            .child(
                across()
                    .child(SectionLabel::new(self.s("可拖动滑条", "Slider")))
                    .child(format!("{}%", (self.range * 100.).round() as i32)),
            )
            .child(
                Slider::new("range", self.s("进度值", "Progress value"), self.range).on_change(
                    cx.listener(|s, v: &f32, _, cx| {
                        s.range = *v;
                        cx.notify()
                    }),
                ),
            )
            .child(Progress::new(
                "readonly-progress",
                self.s("只读进度", "Progress"),
                self.range,
            ));
        stack()
            .child(pair(toggles, ranges))
            .child(
                Group::new()
                    .child(title(self.s("多选一", "One of several")))
                    .child(
                        RadioGroup::new(
                            "plan",
                            self.s("审批方式", "Approval"),
                            [
                                Choice::new(self.s("每次询问", "Ask every time"))
                                    .icon(I::Bell)
                                    .detail(
                                        self.s("执行命令前先确认", "Confirm before each command"),
                                    ),
                                Choice::new(self.s("信任工作区", "Trust the workspace"))
                                    .icon(I::FolderOpen)
                                    .detail(
                                        self.s("只在项目以外询问", "Only ask outside the project"),
                                    ),
                                Choice::new(self.s("全部允许", "Allow everything"))
                                    .icon(I::Check)
                                    .detail(self.s("适合隔离的环境", "For isolated environments")),
                            ],
                            d.plan,
                        )
                        .cards()
                        .on_change(self.set(cx, |d, v: &usize| d.plan = *v)),
                    ),
            )
            .child(pair(
                Group::new()
                    .child(title(self.s("单选列表", "Radio list")))
                    .child(
                        RadioGroup::new(
                            "density",
                            self.s("界面密度", "Density"),
                            [
                                Choice::new(self.s("紧凑", "Compact")),
                                Choice::new(self.s("标准", "Regular")),
                                Choice::new(self.s("宽松", "Relaxed"))
                                    .disabled(self.s("窗口太窄", "The window is too narrow")),
                            ],
                            d.density,
                        )
                        .on_change(self.set(cx, |d, v: &usize| d.density = *v)),
                    ),
                Group::new()
                    .child(title(self.s("筛选标签", "Filters")))
                    .child(
                        Chips::new(
                            "filters",
                            self.s("文件类型", "File types"),
                            [
                                Choice::new("Rust"),
                                Choice::new("HLSL"),
                                Choice::new(self.s("图片", "Images")),
                                Choice::new(self.s("文档", "Documents")),
                                Choice::new(self.s("压缩包", "Archives")),
                            ],
                            d.filters.clone(),
                        )
                        .on_toggle(self.set(cx, |d, v: &usize| {
                            match d.filters.iter().position(|i| i == v) {
                                Some(at) => drop(d.filters.remove(at)),
                                None => d.filters.push(*v),
                            }
                        })),
                    ),
            ))
            .child(self.palette_card(cx))
    }
    pub fn time(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let d = &self.demo;
        let words = self.dates();
        let chosen = match (d.from, d.until) {
            (Some(a), Some(b)) if d.ranged => {
                let days = b.to_days() - a.to_days() + 1;
                format!(
                    "{} — {}  ·  {}",
                    (words.day)(a),
                    (words.day)(b),
                    if self.en {
                        format!("{days} days")
                    } else {
                        format!("共 {days} 天")
                    }
                )
            }
            (Some(a), _) => (words.day)(a).to_string(),
            _ => String::new(),
        };
        let hours = (0..24).map(|h| format!("{h:02}"));
        let minutes = (0..60).map(|m| format!("{m:02}"));
        stack().child(pair(
            Group::new()
                .child(
                    across().child(title(self.s("日历", "Calendar"))).child(
                        Segmented::new(
                            "span",
                            self.s("选择方式", "Selection"),
                            [self.s("单日", "Day"), self.s("区间", "Range")],
                            usize::from(d.ranged),
                        )
                        .on_change(self.set(cx, |d, v: &usize| {
                            d.ranged = *v == 1;
                            d.until = None;
                        })),
                    ),
                )
                .child(
                    div().flex().justify_center().child(
                        Calendar::new(
                            "calendar",
                            self.s("选择日期", "Choose a date"),
                            d.from,
                            self.today,
                            words.clone(),
                        )
                        .through(d.until)
                        .on_change(self.set(cx, |d, day: &Date| match d.from {
                            Some(from) if d.ranged && d.until.is_none() && *day > from => {
                                d.until = Some(*day)
                            }
                            _ => (d.from, d.until) = (Some(*day), None),
                        })),
                    ),
                )
                .child(note(chosen, t)),
            Group::new()
                .child(title(self.s("时间滚轮", "Wheels")))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(8.))
                        .child(
                            Reel::new("hour", self.s("小时", "Hour"), hours, d.time[0])
                                .on_change(self.set(cx, |d, v: &usize| d.time[0] = *v)),
                        )
                        .child(div().text_size(px(16.)).text_color(t.secondary).child(":"))
                        .child(
                            Reel::new("minute", self.s("分钟", "Minute"), minutes, d.time[1])
                                .on_change(self.set(cx, |d, v: &usize| d.time[1] = *v)),
                        ),
                )
                .child(note(
                    self.s(
                        "拖动、甩动或滚动滚轮，方向键逐格调整",
                        "Drag, throw or scroll. The arrow keys move one step.",
                    ),
                    t,
                ))
                .child(Divider)
                .child(
                    Row::new(self.s("截止日期", "Due date"))
                        .detail(self.s("只能选今天及以后", "From today onwards"))
                        .child(
                            DatePicker::new(
                                "due",
                                self.s("截止日期", "Due date"),
                                d.due,
                                self.today,
                                words,
                            )
                            .placeholder(self.s("选择日期", "Pick a date"))
                            .between(Some(self.today), None)
                            .on_change(self.set(cx, |d, v: &Date| d.due = Some(*v))),
                        ),
                ),
        ))
    }
    pub fn layout(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.theme();
        let d = &self.demo;
        let form = Group::new()
            .child(title(self.s("表单分组", "Form group")))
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
            .child(line().child(self.check(cx)))
            .child(
                Field::new(self.s("保存摘要", "Summary"))
                    .map(|b| {
                        if self.checked {
                            b.hint(self.s(
                                "内容由宿主提供，此处为只读预览",
                                "Read-only content supplied by the host.",
                            ))
                        } else {
                            b.error(self.s("请先启用历史记录", "Enable history first."))
                        }
                    })
                    .child(format!(
                        "{}    /    {}",
                        ["src/main.rs", "Natsu UI", "**/*"][self.choice],
                        self.counter
                    )),
            );
        let parts = [
            (
                I::Lock,
                self.s("数据保存在哪里？", "Where is the data kept?"),
                self.s(
                    "全部留在这台电脑。组件库不读写文件，也不联网。",
                    "All of it stays on this computer. The library neither touches files nor the network.",
                ),
            ),
            (
                I::Palette,
                self.s("可以换强调色吗？", "Can the accent change?"),
                self.s(
                    "可以。十一种强调色都在浅色与深色下检查过对比度。",
                    "Yes. All eleven accents are checked for contrast in light and dark.",
                ),
            ),
            (
                I::Command,
                self.s("只用键盘可以操作吗？", "Does it work with keys alone?"),
                self.s(
                    "可以。Tab 在控件之间移动，方向键在控件内部移动。",
                    "Yes. Tab moves between controls, the arrows move inside one.",
                ),
            ),
        ];
        let mut folds = Group::new().child(title(self.s("折叠内容", "Disclosure")));
        for (i, (icon, name, text)) in parts.into_iter().enumerate() {
            folds = folds.when(i > 0, |v| v.child(Divider)).child(
                Disclosure::new(("fold", i), name, d.fold == Some(i))
                    .icon(icon)
                    .on_change(self.set(cx, move |d, open: &bool| d.fold = open.then_some(i)))
                    .child(note(text, t)),
            );
        }
        let first = div()
            .size_full()
            .p(px(14.))
            .child(SectionLabel::new(self.s("左侧", "First")))
            .child(note(
                self.s("宽度由分隔条决定", "Its width follows the border"),
                t,
            ));
        let second = div()
            .size_full()
            .p(px(14.))
            .child(SectionLabel::new(self.s("右侧", "Second")))
            .child(note(
                self.s(
                    "拖动分隔条，双击恢复。也可以聚焦后用方向键调整。",
                    "Drag the border, double-click to restore it, or focus it and use the arrows.",
                ),
                t,
            ));
        stack().child(form).child(pair(
            folds,
            Group::new()
                .child(
                    across()
                        .child(title(self.s("分栏", "Split")))
                        .child(note(format!("{} px", d.pane.as_f32().round()), t)),
                )
                .child(
                    div()
                        .h(px(150.))
                        .w_full()
                        .rounded(px(10.))
                        .bg(t.fill)
                        .overflow_hidden()
                        .child(
                            Split::new(
                                "split",
                                self.s("分隔条", "Border"),
                                d.pane,
                                90. ..=230.,
                                first,
                                second,
                            )
                            .usual(px(190.))
                            .on_change(self.set(cx, |d, v: &Pixels| d.pane = *v)),
                        ),
                ),
        ))
    }
}
