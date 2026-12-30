# Natsu UI 0.5.4 组件索引

[交互陈列源码](../examples/gallery/) · [运行和测试](../proof/README.md) · [原生设计与历史样稿](design.zh-CN.md) · [研究资料](references/README.md) · [第五轮架构草案](study-5.md)

70 个可组合的界面组件，按陈列的页面分组。表中只写最短调用，变体和组合方式见对应源码。图标资源、主题、材质策略和焦点函数另计。

共同约定：

- 值由宿主持有，组件通过 `on_change`、`on_toggle`、`on_select` 报告新值，不自行保存。
- 所有文案由宿主传入，包括按钮名称、空状态和禁用原因。`disabled(原因)` 同时停用键盘和指针，文本框禁用后仍可选中复制。
- 互斥选项、标签页和列表只占一个 Tab 停靠点，进入后用方向键移动，Home / End 到两端。
- 列表项、标签、选项都接受纯文字，需要图标或说明时换成对应的 `MenuItem`、`Tab`、`Choice`、`ListItem`。

## 按钮与操作

| 需要 | 组件与最短调用 | 行为和边界 |
| --- | --- | --- |
| 执行一次操作 | [Button](../src/action.rs) · `Button::new("run", label).primary()` | 默认次按钮，另有 ghost、danger、icon、loading、disabled。加载时保留宽度并阻止重复执行。列表行里的移除、删除用 quiet_danger，只有文字是红色。text 换成较短的可见文字，完整名称留给读屏。wide 撑满容器，track_focus 接宿主的焦点句柄。icon 也接受 `Icon::custom` 的宿主图标。 |
| 只显示图形的操作 | `IconButton::new("pin", label, IconName::Pin)` | 名称必填，自动悬停提示。图标同样接受 `Icon::custom`。支持 selected、compact 和 shortcut。快捷键提示只显示文本，绑定由宿主负责。 |
| 常用操作加几种变体 | [SplitButton](../src/menu.rs) · `SplitButton::new(id, label, more, items)` | 左侧执行，右侧展开列表。more 是右侧按钮的名称。 |
| 异步操作 | [ActionButton](../src/press.rs) · `ActionButton::new(id, label, phase).says(等待, 成功, 失败)` | phase 为 Idle、Pending、Done、Failed，由宿主推进。等待和完成时不再触发。 |
| 需要刻意确认 | `SlideToConfirm::new(id, label, phase).on_confirm(f)` | 拖过九成才算确认，中途松手退回。键盘用右方向键逐步推进，End 直接确认。 |
| 复制一段文字 | `CopyButton::new(id, label, copied, text)` | 写入剪贴板后短暂显示勾号。 |
| 跳转 | `Link::new(id, label).external()` | external 加外链图标。打开地址由宿主负责。 |
| 一排相关的图标按钮 | `Toolbar::new(id, label).child(button).divider()` | 共用一片底色，方向键在其中移动。 |
| 当前页、已完成步骤 | `NavItem::new(id, label, icon).selected(active)` | completed 增加勾号，disabled 接收原因。 |

## 文本与输入

| 需要 | 组件与最短调用 | 行为和边界 |
| --- | --- | --- |
| 单行或多行文本 | [TextInput](../src/text/mod.rs) · `TextInput::new(id, label, value).on_change(f)` | 支持输入法、选区、剪贴板、撤销重做、双击选词。rows(最少, 最多) 变为多行并自动增高。另有 limit、secret、clearable、invalid、icon、suffix、trailing、on_submit。放进自带底色的卡片时用 bare 去掉自身的底色和留白。 |
| 搜索 | `TextInput::search(id, label, value)` | 带放大镜，Esc 清空。 |
| 可输入的选择 | [Combobox](../src/menu.rs) · `Combobox::new(id, label, value, options)` | 建议随输入收窄，任何文字都是有效值。只允许选现有项时用 Select。 |
| 多个标签 | [TagInput](../src/entry.rs) · `TagInput::new(id, label, tags, remove)` | Enter、逗号或粘贴添加，重复的只留一个。空白时退格删除最后一个。 |
| 任意范围的数字 | `NumberInput::new(id, label, value, 0. ..=50., less, more)` | 可直接输入，Enter 或离开时生效并收进范围。step、decimals、suffix 可调。 |
| 录制快捷键 | `ShortcutInput::new(id, label, value, empty, prompt, clear)` | 点击后按下组合。只记录写法，冲突检查和绑定由宿主负责。 |
| 显示快捷键 | `Shortcut::new("ctrl-shift-p")` | 每个键一枚键帽，写法与 GPUI 一致。单独一枚用 [Keycap](../src/display.rs)。 |
| 标签、提示和错误 | [Field](../src/display.rs) · `Field::new(label).hint(help).child(control)` | error 显示错误。里面放 TextInput 时加 bare，避免两层底色。 |

## 选择与调节

| 需要 | 组件与最短调用 | 行为和边界 |
| --- | --- | --- |
| 就地生效的开关 | [Switch](../src/choice.rs) · `Switch::new(id, label, on)` | on_change 传回布尔值。滑块运动中短暂透光。 |
| 表单勾选 | `Checkbox::new(id, label, on).mixed()` | 去掉 mixed 即为普通两态。部分选择后激活会请求全选。 |
| 少量互斥选项 | `Segmented::new(id, label, items, index)` | 切换时选中片滑到新位置。 |
| 需要说明的互斥选项 | [RadioGroup](../src/pick.rs) · `RadioGroup::new(id, label, choices, index).cards()` | 默认逐行排列，cards 改为并排卡片。方向键跳过禁用项。 |
| 多个筛选条件 | `Chips::new(id, label, choices, selected).on_toggle(f)` | 回调给出被按下的那一项，是否选中由宿主更新。 |
| 整数 | `Stepper::new(id, value, 1..=8, less, more)` | 两端自动禁用。传入范围内的值。 |
| 连续值 | [Slider](../src/slider.rs) · `Slider::new(id, label, fraction)` | 0 到 1。按住时旋钮变成镜片，方向键每步 5%，用 `step(fraction)` 改成别的步长。只读用 Progress。 |

## 日期与时间

| 需要 | 组件与最短调用 | 行为和边界 |
| --- | --- | --- |
| 日历 | [Calendar](../src/date.rs) · `Calendar::new(id, label, value, today, words)` | 方向键按天和周移动，PageUp / PageDown 翻月，Home / End 到周首尾。through 标出区间，between 限制范围，starts_on_sunday 改周首。track_focus 接宿主的焦点句柄。 |
| 表单里的日期 | `DatePicker::new(id, label, value, today, words)` | 日历挂在按钮下方，选定或 Esc 后焦点归还。 |
| 滚轮选值 | `Reel::new(id, label, items, index)` | 可拖、可甩、可滚动，松手停在最近一项。时间用两只并排。 |

`Date` 是不带时区的公历日期，提供加减天数、加减月份和星期。组件不读系统时钟，今天由宿主传入。`DateWords` 提供星期名、翻月按钮名称和日期写法。

## 布局与表单

| 需要 | 组件与最短调用 | 行为和边界 |
| --- | --- | --- |
| 组织一组设置 | [Group](../src/display.rs) · `Group::new().child(row)` | 默认留白或 compact。整窗玻璃时底色自动变成半透明。 |
| 标签与控件配对 | `Row::new(label).detail(help).child(control)` | 宽度不足时换行。 |
| 折叠内容 | [Disclosure](../src/reveal.rs) · `Disclosure::new(id, title, open).child(body)` | 收起后内容不参与 Tab。只展开一个由宿主控制。 |
| 可调的两栏 | `Split::new(id, label, size, 120. ..=320., first, second)` | 拖动或方向键调整，usual 设定双击恢复的宽度，stacked 改为上下。父容器需有高度。 |
| 滚动的有限内容 | [ScrollArea](../src/scroll.rs) · `ScrollArea::new(id, label).child(body)` | 父容器需有限高。长数据集用 ListBox、Tree 或 Table。 |
| 小标题、分界 | `SectionLabel::new(label)` · `Divider` | 分组标签和横向细线。 |

## 导航

| 需要 | 组件与最短调用 | 行为和边界 |
| --- | --- | --- |
| 同一位置的几个视图 | [Tabs](../src/nav.rs) · `Tabs::new(id, label, tabs, index)` | 下划线滑到新位置。`Tab` 可带图标和数量。 |
| 打开的文档 | `Tabs::new(…).documents().on_close(name, f)` | 关闭按钮、鼠标中键和 Delete 都能关闭。 |
| 窗口主分区 | `TabBar::new(id, label, tabs, index)` | 浮在内容上的玻璃条，两到五项。可按住镜片拖动选择。 |
| 所在位置 | `Breadcrumb::new(id, label, parts).fold(name)` | 超过四级时，fold 把中间收进菜单。 |
| 固定流程 | `Steps::new(label, choices, current).vertical()` | 只读。current 之前的显示为完成。 |
| 分页 | `Pagination::new(id, label, page, count, previous, next)` | 从 0 计数。七页以上长度固定，按钮不会在指针下移位。 |

## 列表与数据

| 需要 | 组件与最短调用 | 行为和边界 |
| --- | --- | --- |
| 可选的列表 | [ListBox](../src/data.rs) · `ListBox::new(id, label, items, selected).rows(8)` | 只构建看得见的行。Enter 或双击触发 on_open。 |
| 目录 | `Tree::new(id, label, items, &open, selected)` | 右键展开或进入，左键收起或回到上级。key 在整棵树里唯一，展开状态由宿主保存。 |
| 表格 | `Table::new(id, label, columns, count, cell).sorted(by)` | cell(行, 列) 按需生成。排序由宿主完成，表格只标出方向。empty 提供空状态文字。 |
| 关键数字 | [Stat](../src/facts.rs) · `Stat::new(label, value).delta(text, tone).trend(values)` | 色调表示好坏，与升降无关。 |
| 名称和值 | `Facts::new().row(name, value)` | 值可以是任意元素。 |
| 经过 | `Timeline::new(label, items)` | `TimelineItem` 可带时间、说明、色调和进行中。 |
| 人或物 | `Avatar::new(name).presence(tone)` · `AvatarStack::new(label, avatars).most(3)` | 无图时取首字母，中文名取末字。状态点需另配文字。 |
| 代码片段 | `CodeBlock::new(id, title, text).copy(name, copied).numbered()` | 不做语法高亮。 |

## 状态与反馈

| 需要 | 组件与最短调用 | 行为和边界 |
| --- | --- | --- |
| 短消息 | [Toast](../src/feedback.rs) · `Toast::new(title, tone).action(label, f).show(w, cx)` | 根视图末尾放一个 `Toaster::new(label, dismiss)`。同时显示三条，其余排队。普通消息 4 秒，带说明或操作的 7 秒，错误不自动消失。指针停留时计时暂停，向右拖可收起。 |
| 进行中的消息 | `let id = Toast::pending(title).show(w, cx); id.update(toast, cx)` | 原地换成结果。 |
| 就地提示 | [Notice](../src/display.rs) · `Notice::new(message, Tone::Warning).child(action)` | 可附操作。 |
| 状态短标签 | `Badge::new(label).tone(tone)` | 状态同时用文字和图形表达。 |
| 已知进度 | `Progress::new(id, label, fraction)` · `ProgressRing::new(id, label, fraction)` | 归一化，只读。环形中间可以放数字。 |
| 等待 | `Spinner::new()` · `Skeleton::line(0.6)` | 与花园共用一个 33 毫秒的节拍，同屏多个只重画一次。减少动效或窗口失活时静止。Skeleton 另有 round 和 block。 |
| 无内容时的入口 | `EmptyState::new(icon, title, help).child(action)` | 给出后续可执行的操作。 |

## 浮层与菜单

| 需要 | 组件与最短调用 | 行为和边界 |
| --- | --- | --- |
| 执行命令 | [Menu](../src/menu.rs) · `natsu_ui::Menu::new(id, label, items)` | 挂在按钮下方，icon 改为图标按钮。`MenuItem` 可带图标、快捷键提示、danger、分隔和禁用原因。submenu 打开一级子菜单。 |
| 右键菜单 | `ContextMenu::new(id, label, items).child(content)` | 在指针处打开，Shift F10 和菜单键同样有效。 |
| 选一个值 | `Select::new(id, label, items, index)` | 与 Menu 均支持 filterable，筛选框支持输入法。 |
| 所有命令 | [CommandPalette](../src/palette.rs) · `CommandPalette::new(id, label, commands, empty, close)` | 按名称开头、单词开头、包含、别名依次排序。打开它的快捷键由宿主绑定。 |
| 模态确认 | [Dialog](../src/overlay.rs) · `Dialog::new(id, title, detail, accept, cancel, resolve)` | Tab 循环，Esc 取消。不可撤销的操作加 destructive。 |
| 设置浮层 | `Popover::new(id, at, title, dismiss).child(body).done(label)` | at 为窗口坐标。点击外部、Esc 或完成返回焦点，宿主移除浮层。 |
| 查看一项的详情 | [Drawer](../src/reveal.rs) · `Drawer::new(id, title, done, close).child(body)` | 从右侧滑入，内容自动滚动，焦点留在里面。 |
| 解释操作 | [Tooltip](../src/action.rs) · `Tooltip::new(label).shortcut(key)` | 在 GPUI 的 tooltip 回调内用 cx.new 构建视图。 |

## 外观选择

| 需要 | 组件与最短调用 | 行为和边界 |
| --- | --- | --- |
| 选强调色 | [Swatches](../src/choice.rs) · `Swatches::new(id, items, accent).label(name)` | items 为强调色与本地化名称的二元组。整排只占一个 Tab 停靠点，方向键移动。`Accent::Own` 按原色显示。 |
| 看图选一种 | [Tiles](../src/scheme.rs) · `Tiles::new(id, label, items, index)` | items 为名称与宿主画好的图。放不下时换行，方向键移动。当前值不在其中时传 None。width 改每格宽度。 |
| 选光场配色 | [Blooms](../src/scheme.rs) · `Blooms::new(id, label, items, bloom)` | 每格用自己的颜色画一小片花。当前值不在其中时不选中任何一格。 |
| 选字体 | `Faces::new(id, label, items, sample, face)` | 每格用自己的字体写样字。items 通常来自 `Face::installed(cx)`。 |

三者只报告新值，由宿主写回主题，写法见下面的[配色与字体](#配色与字体)。

## 图形与材质

| 需要 | 组件与最短调用 | 行为和边界 |
| --- | --- | --- |
| 图形 | [Icon](../src/assets.rs) · `Icon::new(IconName::Play)` | small、默认、large，turn 按四分之一圈旋转。内置 57 枚，宿主资源用 custom。 |
| 玻璃容器 | [Panel](../src/material.rs) · `Panel::new(Material::Liquid).frost(amount).child(body)` | 默认随内容，expanded 填满父盒。lifted 带投影，留给浮层和可移动的面板。round 改圆角，flush 去掉折射边，sheet 用作整窗的底。 |
| 装饰底景 | [HydrangeaGarden](../src/garden/mod.rs) · `HydrangeaGarden::new(id).paused(paused)` | feather 让光从各边淡出，正文下方应淡到零。strength、density、activity 均为归一化输入。颜色取自主题，单独指定用 bloom。 |
| 花园上方的内容 | [retained](../src/beat.rs) · `retained(&entity, w)` | 花园每次重画时，保留这个视图已画好的内容。视图显示的一切必须来自它自己或它观察的对象。 |

## 接入步骤

1. 在最终应用里固定 `gpui = { package = "gpui-pre", version = "=0.3.9", default-features = false }`。本仓库的工作区补丁只作用于这里的陈列与测试。宿主也要选用匹配版本的补丁。检查 `cargo tree -i gpui-pre` 只有一个来源。首次接入可参考 [隔离首启脚本](../tools/host-probe.ps1)。
2. 在 GPUI Application 上调用 `.with_assets(natsu_ui::Assets)`。已有资源管理器时，将 `natsu-ui/` 前缀转给该 AssetSource 的 load 和 list。图标编译进程序，无需运行时访问仓库。
3. 安装主题和材质上限。省略主题时默认浅色冰川蓝。使用 `cx.set_reduce_motion(true)` 单独减少动效。应用将系统偏好转换为这些设置。
4. 在根视图保存 FocusHandle，初次显示时 focus，在 `focus_scope(&self.focus, false)` 下挂组件。已有 Tab 导航的宿主只保留一个处理路径。ID 使用稳定的业务键，避免同层重名。
5. 通过 cx.listener 接回状态并调用 cx.notify()。业务值由宿主保管，组件只在窗口中保留短时状态。全局主题变化会刷新窗口。

```rust
use gpui::prelude::*;
use natsu_ui::{Accent, Button, Group, Material, Mode, Row, Switch, Theme};

// 应用初始化
Theme::new(Mode::Light, Accent::Glacier).install(cx);
Material::Liquid.install(cx);

// 视图 render 内，状态字段和动作由宿主定义
Group::new()
    .child(Row::new("完成后通知").child(
        Switch::new("notify", "完成后通知", self.notify)
            .on_change(cx.listener(|this, next: &bool, _, cx| {
                this.notify = *next;
                cx.notify();
            }))
    ))
    .child(Button::new("run", "开始运行")
        .primary()
        .loading(self.loading)
        .on_click(cx.listener(|this, _, _, cx| this.run(cx))))
```

## 配色与字体

主题里有三项可以分开换的外观，互不影响。`with_mode`、`with_accent`、`with_bloom`、`with_face` 只换一项，其余保留。

```rust
use natsu_ui::{Accent, ActiveTheme, Bloom, Face};

// 启动时问一次系统，保存结果。第一项最合适，列表不会为空
let faces = Face::installed(cx);
cx.theme().with_face(faces[0]).install(cx);

// 用户换了强调色，光场一起换成相配的一套
let accent = Accent::Violet;
cx.theme().with_accent(accent).with_bloom(accent.bloom()).install(cx);

// 根视图
div().font(cx.theme().face.font()).child(…)
```

| 项 | 预设 | 自定 |
| --- | --- | --- |
| `Accent` 强调色 | 18 套 | `Accent::Own(0x2F97E6)`。只调明暗，调到按钮文字和焦点色都够 4.5∶1 为止。 |
| `Bloom` 光场配色 | 10 套 | `Bloom::Own([五个颜色])`，或 `Bloom::around(一个颜色)` 取它两侧的邻近色。只用其中的色相和浓淡，明度由库决定。 |
| `Face` 字体 | 16 款无衬线体和 11 款衬线体，只返回装了的 | `Face::new("字体名").with_han("补汉字的字体名")` |

- 库不附带字体，也不下载字体。列表先排无衬线体，再排衬线体，用 `face.serif()` 分组。Inter、Georgia 这类没有汉字的字体会自动配上同一组里的第一款中文字体，同组没有就用另一组的。
- 第一项总是无衬线体或系统字体，适合当默认值。宋体和华文宋体笔画细，小字偏淡，长时间看建议用思源宋体。衬线体下密码框的圆点改用系统字体，因为思源宋体的圆点太小。
- 保存用户选择时存 `face.family()`，下次用 `Face::named(&saved)` 还原，不认识的名字返回 None。它不检查字体是否还在，需要时再到 `Face::installed` 的结果里核对。
- 微软雅黑只有常规和粗体，没有中间字重，中等字重会显示成常规。
- 悬停提示画在根视图之外，字体由它自己从主题读取。宿主自己的提示或拖动预览同样要写 `.font(cx.theme().face.font())`。
- `Accent` 增加了自选色，不能再用 `as usize` 转成序号，请在 `Accent::ALL` 里查找。

## 使用应用已有的底色

应用有自己的主题时，把两层底色和正文颜色交给库，其余颜色由库推算。

```rust
use natsu_ui::{ActiveTheme, Ground};

cx.theme().with_ground(Ground {
    canvas: page_color,  // 页面
    panel: card_color,   // 页面上的分组，比页面略近
    ink: text_color,
}).install(cx);
```

- 次要文字、填充、描边、开关轨道都重新计算。焦点色和成功、警告、错误色在新底色上不够清晰时会调亮或调暗。
- 玻璃窗口也要传实色，即透明度调到 100% 时的样子。分组会自己留出半透明的底。
- `with_accent`、`with_bloom`、`with_face` 保留底色。`with_mode` 会丢掉它，因为一套底色只属于浅色或深色，换过之后请重新传入。
- 应用支持按项目换主题时，在 render 开头算出主题，与当前全局值不同才安装，避免每帧刷新窗口。

## 材质和兼容性

- 默认只有侧栏、浮层和浮动的标签条是玻璃，正文分组用 Group。不要在玻璃上再叠玻璃。
- `Reach::Window.install(cx)` 把玻璃扩展到整个窗口，适合做成用户偏好。宿主负责换布局：窗口里只铺一片 `Panel::sheet()`，导航和正文都放在它上面。Group 会改用半透明的底，不再单独模糊，浓度由 `Veil` 决定。实色材质下 `Reach::effective` 总是返回 Sidebar。写法见 [app.rs](../examples/gallery/app.rs)。
- 窗口本身已经盖住一部分桌面，分组再盖一层，两层会叠加。应用让用户调窗口不透明度时，分组请单独给一项设置，用 `Veil::total(分组的最终不透明度, 窗口的不透明度).install(cx)` 安装，库会扣掉窗口已有的那一层。`Veil::new(浓度)` 直接指定分组这一层，默认 58%。分组不会比窗口更透，要求更透时只留一点点墨色勾出形状。调低时小字会变淡，请同时加深 `theme.secondary`。
- 浮层盖住后方内容的程度用 `Cover::new(浓度).install(cx)` 统一设置，适合做成单独的用户偏好。不安装时，各浮层沿用随磨砂程度变化的默认浓度。宿主自己的浮层面板用 `Panel::overlay()` 跟随它，`lifted()` 已经包含。实色材质不受影响。
- 半透明的面板别用 GPUI 的 `.shadow()`，它在面板底下也会画，透出来就是一块灰。用 `cast(圆角, 阴影)` 放在玻璃之前，或在绘制时调用 `paint_cast`，只画轮廓外面。它需要 Natsu 在 `59acfc15` 之后的 gpui-pre，更早的版本会漏掉两侧的投影。`lifted()` 已经这样处理。
- 浮层里再打开的浮层总在父层前面。宿主自己的弹窗、菜单也请用 `float(层级, 内容)` 代替 GPUI 的 `deferred`，否则本库的下拉列表无法得知外面还有一层，会画到弹窗后面。并排的浮层按层级数字排前后。自己处理“点到外面就关闭”的浮层，每次 render 建一个 `Layer`，用 `float(..).layer(&layer)` 交进去，关闭前先问 `layer.holds(位置)`，点在子浮层里就不要关。
- 控件靠 `fill`、`fill_hover`、`fill_pressed` 区分状态。自定义控件请沿用这三档，不另加描边。
- 默认功能集只绘制实色。开启 `glass` 需要 Natsu 的 `backdrop_blur_marker`。Windows 支持磨砂，macOS 保留磨砂调用路径，Linux 在这版使用实色。
- `liquid` 包含 `glass`。Windows 宿主的 `[patch.crates-io]` 还要指向[本库的 Windows 后端](../vendor/gpui-pre-windows/)。宿主仍用原版 Natsu 后端时只能获得磨砂。建议只开 `glass` 以准确反映可用能力。resolve 根据编译配置判断，无法检查宿主是否替换了着色器。
- `Material::Solid.install(cx)` 将所有面板、浮层及交互中的镜片一起限制为实色，磨砂和液态可用同一入口恢复。具体组件可以要求更低等级。
- 预设测试验证实体底色上的对比度。遇到复杂壁纸或高对比偏好，宿主应选稳定底色。名称、角色与状态使用 GPUI 已暴露的无障碍属性，禁用原因走 aria_description，仍需单独做实际读屏验证。

## 与宿主快捷键共处

- 文本框的键位上下文是 `TextInput`。宿主的单键快捷键请加上 `!TextInput` 条件，否则打字时会触发。
- 录制快捷键时，按键会在宿主的绑定之前被截获。
- 菜单、浮层、对话框、抽屉和命令面板打开时，Esc、Tab、回车、空格、方向键、Home、End 和翻页键归它们使用，宿主对这些键的绑定暂不触发。所以 Esc 先关下拉列表，再按一次才轮到宿主关页面。带 Ctrl、Alt 的组合不受影响。
- `gpui::*` 与 `natsu_ui::*` 同时整体导入时，`Menu` 和 `MenuItem` 会重名，请单独 `use natsu_ui::{Menu, MenuItem}`。

可编译的完整用例在[陈列目录](../examples/gallery/)：[外壳](../examples/gallery/app.rs)、[按钮与图标](../examples/gallery/pages.rs)、[输入与布局](../examples/gallery/forms.rs)、[导航与数据](../examples/gallery/browse.rs)、[反馈与浮层](../examples/gallery/floating.rs)。

