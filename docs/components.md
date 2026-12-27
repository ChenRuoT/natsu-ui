# Natsu UI 0.2 组件索引

[交互陈列源码](../examples/gallery/pages.rs) · [运行和测试](../proof/README.md) · [原生设计与历史样稿](design.zh-CN.md) · [研究资料](references/README.md) · [第五轮架构草案](study-5.md)

## 怎么选

29 个可组合的界面组件。每一项的主要变体、交互与组合方式都可以在源码中找到。图标资源、主题、材质策略和焦点函数另计。

| 需要 | 组件与最短调用 | 行为和边界 |
| --- | --- | --- |
| 执行一次操作 | [Button](../src/action.rs) · `Button::new("run", label).primary()` | 默认次按钮，另有 ghost、danger、icon、loading、disabled。加载时保留宽度并阻止重复执行。 |
| 只显示图形的操作 | `IconButton::new("pin", label, IconName::Pin)` | 名称必填，自动悬停提示。支持 selected、compact 和 shortcut。快捷键提示只显示文本，绑定由宿主负责。 |
| 当前页、已完成步骤 | `NavItem::new(id, label, icon).selected(active)` | completed 增加勾号，disabled 接收原因。 |
| 就地生效的开关 | [Switch](../src/choice.rs) · `Switch::new(id, label, on)` | on_change 传回布尔值。滑块运动中短暂透光。 |
| 表单选择 | `Checkbox::new(id, label, on).mixed()` | 去掉 mixed 即为普通两态。部分选择后激活会请求全选。 |
| 少量互斥选项 | `Segmented::new(id, label, items, index)` | 选中项进入 Tab 顺序，方向键环选，Home / End 跳转。切换时选中片滑到新位置。 |
| 整数 | `Stepper::new(id, value, 1..=8, less, more)` | 两端自动禁用。传入范围内的值。 |
| 配色 | `Swatches::new(id, items, accent)` | items 为配色与本地化名称的二元组，选中项外圈有色环，与色块之间留白。 |
| 连续值 | [Slider](../src/slider.rs) · `Slider::new(id, label, fraction)` | 0 到 1。按住时旋钮变成镜片，可拖动，方向键每步 5%，Home / End 取端点。只读用 Progress。 |
| 组织一组设置 | [Group](../src/display.rs) · `Group::new().child(row)` | 默认留白或 compact。 |
| 标签与控件配对 | `Row::new(label).detail(help).child(control)` | 宽度不足时换行。 |
| 输入外壳 | `Field::new(label).hint(help).child(editor)` | error 显示错误。编辑、选区、输入法、剪贴板由宿主编辑器负责。 |
| 滚动的有限内容 | [ScrollArea](../src/scroll.rs) · `ScrollArea::new(id, label).child(body)` | 父容器需有限高。支持滚轮、可拖动的纵向滑块、PageUp / PageDown 和 Home / End。长数据集另用虚拟列表。 |
| 就地提示 | `Notice::new(message, Tone::Warning).child(action)` | 可附操作。Tone 还支持 Neutral、Info、Success、Danger。 |
| 状态短标签 | `Badge::new(label).tone(tone)` | 状态同时用文字和图形表达。 |
| 快捷键标识 | `Keycap::new(key)` | 用于说明和提示。 |
| 小标题 | `SectionLabel::new(label)` | 次级导航、分组标签。 |
| 内容分界 | `Divider` | 横向细线。 |
| 无内容时的入口 | `EmptyState::new(icon, title, help).child(action)` | 给出后续可执行的操作。 |
| 已知进度 | `Progress::new(id, label, fraction)` | 归一化，只读，无拇指。 |
| 等待 | `Spinner::new()` | 减少动效或窗口失活时静止，搭配状态文字。 |
| 图形 | [Icon](../src/assets.rs) · `Icon::new(IconName::Play)` | small、默认、large。内置 35 枚，宿主资源用 custom。 |
| 解释操作 | `Tooltip::new(label).shortcut(key)` | 在 GPUI 的 tooltip 回调内用 cx.new 构建视图。 |
| 玻璃容器 | [Panel](../src/material.rs) · `Panel::new(Material::Liquid).frost(amount).child(body)` | 默认随内容，expanded 填满父盒。lifted 带投影，留给浮层和可移动的面板。flush 去掉折射边，适合贴边的整片。透明度与模糊量随 frost 变化。 |
| 设置浮层 | [Popover](../src/overlay.rs) · `Popover::new(id, at, title, dismiss).child(body).done(label)` | at 为窗口坐标。点击外部、Esc 或完成返回焦点，宿主移除浮层。 |
| 执行命令 | `natsu_ui::Menu::new(id, label, items)` | 列表挂在按钮下方。鼠标与方向键共用高亮。on_select 返回原始索引。submenu(index, items, callback) 打开一级子菜单。右方向键进入，左方向键返回。 |
| 选一个值 | `Select::new(id, label, items, index)` | on_change 返回原始索引。与 Menu 均支持 filterable，接受单字符按键和退格。适合键入英文筛选，未提供完整输入法编辑。 |
| 模态确认 | `Dialog::new(id, title, detail, accept, cancel, resolve)` | resolve 接收布尔值。Tab 循环，Esc 取消。不可撤销的操作加 destructive，确认按钮变红。 |
| 装饰底景 | [HydrangeaGarden](../src/garden/mod.rs) · `HydrangeaGarden::new(id).paused(paused)` | 固定格子，亮度决定颜色和大小，深浅模式各有一套颜料。feather 让光从各边淡出，正文下方应淡到零。strength、density、activity 均为归一化输入。密度和忙碌度由宿主提供。 |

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

## 材质和兼容性

- 玻璃只用于侧栏、工具栏和浮层，正文分组用 Group。不要在玻璃上再叠玻璃。
- 控件靠 `fill`、`fill_hover`、`fill_pressed` 区分状态。自定义控件请沿用这三档，不另加描边。
- 默认功能集只绘制实色。开启 `glass` 需要 Natsu 的 `backdrop_blur_marker`。Windows 支持磨砂，macOS 保留磨砂调用路径，Linux 在这版使用实色。
- `liquid` 包含 `glass`。Windows 宿主的 `[patch.crates-io]` 还要指向[本库的 Windows 后端](../vendor/gpui-pre-windows/)。宿主仍用原版 Natsu 后端时只能获得磨砂。建议只开 `glass` 以准确反映可用能力。resolve 根据编译配置判断，无法检查宿主是否替换了着色器。
- `Material::Solid.install(cx)` 将所有面板、浮层及交互中的镜片一起限制为实色，磨砂和液态可用同一入口恢复。具体组件可以要求更低等级。
- 预设测试验证实体底色上的对比度。遇到复杂壁纸或高对比偏好，宿主应选稳定底色。名称、角色与状态使用 GPUI 已暴露的无障碍属性，禁用原因走 aria_description，仍需单独做实际读屏验证。

完整可编译用例在 [main.rs](../examples/gallery/main.rs)、[app.rs](../examples/gallery/app.rs) 和 [pages.rs](../examples/gallery/pages.rs)。

