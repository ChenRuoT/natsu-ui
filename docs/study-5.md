# GPUI 组件索引与架构草案

[视觉规格](design.zh-CN.md) · [参考资料与 Ely 源码路线](references/README.md) · [原生实验](../design/round-5/native/) · [运行与验收](../design/round-5/README.md)

本页区分当前可运行的 `natsu-material-study` 实验和正式库的建议边界。实验留在设计目录，使用同级 Natsu 检出的补丁。正式库尚未初始化，未向 Natsu 添加任何依赖。

## 先选组件

| 用户意图 | 组件和状态 | 当前验证范围 |
| --- | --- | --- |
| 立即执行一次操作 | Button，普通或 primary。禁用时说明原因。 | 原生点击、Enter / Space、禁用跳过、两种主题。等待、移出取消和折射见视觉样稿。 |
| 就地修改一个布尔值 | Switch，由调用者传当前值和变更回调。 | 原生受控值、位置、角色、名称与开关状态。移动中的透光只在视觉样稿。 |
| 放置一组需要稳定底色的内容 | Panel，Solid 或 Frosted。一个容器只申请一次磨砂。 | 原生 `panel(...)` 在 Windows DirectX 下实测，关闭 glass 自动回退。 |
| 调整一个范围值或显示进度 | Slider 接受连续输入。Progress 只读，不带滑块。 | 视觉样稿的磨砂、进度。正式 API 待定。 |
| 在少数互斥选项中切换 | Segmented。切换时字形不跟着镜片缩放。 | 视觉样稿提供合并方式选择。 |
| 临时编辑外观 | Popover 包含主题项和 Slider。菜单只承载命令时用 Menu。 | 视觉样稿有键盘循环与 Esc 返回。原生浮层栈待做。 |
| 调整数目或批量选择 | Stepper / Checkbox。不可把复选框与立即生效的开关混用。 | 视觉样稿可调整数目。复选框仅示意。 |

### 可编译的调用形态

下列片段对应[完整 Gallery](../design/round-5/native/examples/gallery.rs)。文字和业务动作由应用传入。列表内给每一行使用稳定的复合 ID，避免筛选与排序后错误复用焦点。

```rust
Button::new("run", "开始运行").primary().on_click(
    cx.listener(|this, _, _, cx| {
        this.runs += 1;
        cx.notify();
    })
)

Switch::new("notify", "完成后通知", self.notify)
    .on_change(cx.listener(|this, next: &bool, _, cx| {
        this.notify = *next;
        cx.notify();
    }))

panel(Material::Frosted, w, cx).child(content)
```

## 从 Ely 借鉴的边界

Ely 通过根导出组织组件域，由核心层提供主题、焦点、交互与动效，再由独立 Gallery 验证各章节。新库先用一个 crate 和一个独立示例，按依赖方向组织模块。只有出现真实的依赖、平台或编译成本问题时再拆分。来源见[固定版本入口](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/src/lib.rs)。

| 层 | 持有的状态及责任 | 禁止反向依赖 |
| --- | --- | --- |
| 宿主适配 | 项目主题、语言、输入源、系统动效偏好、窗口能力、命令和业务值。项目切换的颜色插值只有一个所有者。 | 组件库不读取会话、文件、项目配置或翻译表。 |
| theme | `Theme`、`ActiveTheme`、尺寸、语义色、墨色对比求解。主题缺省有安全值。 | 不保存控件或窗口句柄。 |
| interaction | 稳定 ID、名称、激活、禁用、焦点。组件通过同一个激活入口收鼠标和键盘。 | 不读业务类型，不自行注册全局快捷键。 |
| material / motion | 解析表面能力、降级、时钟和过渡。以窗口为边界管理采样、缓存和重绘。 | 不知道按钮业务含义，不采桌面和其他窗口。 |
| controls | 组合上述能力，常规控件实现 RenderOnce，调用方保留业务状态。 | 不持有应用级任务或自行保存偏好。 |
| overlays | 需要跨帧管理锚点、焦点、层级和关闭动画的对象使用 Entity。 | 不管理业务命令路由。 |
| garden | 纯光场计算和窗口绘制分离。花园是可选场景提供者。 | 控件只要求可采样的局部底色，不依赖花种或场景。 |
| gallery | 使用公开 API 构造样例，管理脚本、截图和行为检查。 | 库不依赖示例。 |

### 实验里已经落地的部分

- [theme.rs](../design/round-5/native/src/theme.rs) 将主题放入 GPUI Global，`cx.theme()` 缺省返回冰川蓝浅色。安装后刷新窗口，测试检查深色主按钮绘制色。多项目同时开窗、缓存视图和项目过渡仍需宿主联调。
- [controls.rs](../design/round-5/native/src/controls.rs) 的 Action 统一提供焦点、角色、名称和点击，Button 与 Switch 各自决定结构。GPUI 在 KeyUp 合成点击，遇到重复触发应先检查是否另绑了 KeyDown。见 [div.rs](https://github.com/ChenRuoT/natsu/blob/c96ba351498a8c0320fbda7601de02cf9b9611af/vendor/gpui-pre/src/elements/div.rs#L3039-L3103)。
- [material.rs](../design/round-5/native/src/material.rs) 为面板提供能力降级。控件不直接依赖平台补丁。示例拥有宿主绘制和 Tab 管理，测试见 [contract.rs](../design/round-5/native/tests/contract.rs) 与 [Gallery](../design/round-5/native/examples/gallery.rs)。
- [GPUI 版本](../design/round-5/native/Cargo.toml) 与 Natsu 的 `gpui-pre =0.3.9` 保持一致。Ely 使用不同的 GPUI 来源，直接依赖会引入不一致的类型风险。实验只参考组织方式。正式库由最终宿主在工作区根统一管理补丁，库默认不依赖补丁 API。

## 原生磨砂的实测结论

普通 `div().bg(tint).border_color(marker)` 在该版本上不能可靠表达背景磨砂。GPUI 绘制填充时会[重建背景矩形的边色](https://github.com/ChenRuoT/natsu/blob/c96ba351498a8c0320fbda7601de02cf9b9611af/vendor/gpui-pre/src/style.rs#L713-L754)。第一次 GPU 回读里，面板下的像素格仍有清晰边界。

通过 `canvas` 直接绘制带 tint 的 `fill`，在同一矩形上编码 `backdrop_blur_marker`，边宽为零。外层独立画细边。标准差用逻辑值 12 乘窗口缩放系数换成设备像素。在本机 150% 下，捕获程序检查到一个参数为 18 的标记，关闭 glass 构建后为零。最终画面见[磨砂](../design/round-5/native/native-glass-light.png)和[实色](../design/round-5/native/native-solid-light.png)。

这条路径能模糊当前绘制目标底下的内容。它没有提供任意坐标的折射取样、桌面壁纸读取或边缘位移贴图。GPU 读回只在示例的 `--capture` 下使用，禁止放入逐帧合成。

## 建议的正式实现顺序

1. **先固定原生契约**。用首启页的真实按钮验证一个 GPUI 依赖、补丁与无补丁构建、主题刷新、键盘和可访问名称。保留原始许可和来源。当前实验还没有完成宿主替换。
2. **把折射限定在能取样的边缘**。增加窗口级 material 接口。已知花园可按窗口坐标解析采样。一般背景需要独立的渲染能力，先回退到磨砂。先在侧栏和浮层各验证一条接缝。禁止每个小按钮新建独立模糊通道。
3. **统一交互**。正式库将焦点归还记录按窗口和稳定目标标识分组。弹出时记原目标，在最上层循环。Esc 每次只关一层。原目标消失时先找同组可用项，最后回窗口根。禁用和等待必须阻止事件并暴露语义。按下后移出、失焦、快速反向都要能取消。
4. **补齐组件与评审页**。首启所需的 Button / IconButton、Switch、Checkbox、Segmented、Stepper、Swatches、Group、Row、NavItem、Notice、Panel 和花园优先。随后做 Tooltip、Popover、Menu、Select、Dialog。Field 只提供标签、说明、错误和边框，编辑器、终端和业务选择器留在宿主。

### 合入前验收

- 一个公开组件对应一个可复用 Gallery 场景，示例既能交互也能脚本复现。至少覆盖浅深、长短文字、键盘、禁用、减少动效和实色降级。
- 截图检查与事件测试分别记录。读屏树检查角色、标签、值及不可用状态，真实系统读屏另验。实验已标名称、角色、布尔值与禁用原因，尚未验证完整的不可用语义和读屏反馈。
- 指纹相同的布局在主题切换后必须重绘。缓存样例需专门覆盖 `.cached(...)`。滚动时不要重采整窗，停止后统一失效邻域缓存。
- Windows、macOS、Linux 分别记录可用后端和回退。生产启用前补测实际耗时、无动画时唤醒次数、缩放和资源释放。
