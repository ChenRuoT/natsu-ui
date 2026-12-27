# Natsu UI 参考资料索引

核对日期 2026-12-27　·　[设计规格](../design.zh-CN.md)　·　[GPUI 组件与分层](../components.md)　·　[第五轮预览](../../design/round-5/README.md)

在仓库根目录运行 `rg -in '折射|按钮|FocusScope|掌管焦点|Switch|磨砂' docs` 可同时检索设计依据、实现位置与验收方法。英文标识与中文词条并列。源码链接按研究时的提交固定，在线文档会更新。

## 先按问题找

| 问题 | 阅读顺序 | 本地验证点 |
| --- | --- | --- |
| 冰川蓝如何保留通透感，又没有斜条纹 | [Liquid Glass 布局](https://liquidglass.onemorethink.dev/docs/layout) → [Button](https://liquidglass.onemorethink.dev/docs/button) | [状态图](../../design/round-5/states.png) · [ButtonLens](../../design/round-5/ice.py) |
| 背景怎样穿过浮层，为什么面板用磨砂 | [视频](https://www.xiaohongshu.com/explore/6b2dd602000000000d0307ca) → [Card](https://liquidglass.onemorethink.dev/docs/card) → [Popover](https://liquidglass.onemorethink.dev/docs/popover) | [浮层](../../design/round-5/menu-light.png) · [GPU 读回](../../design/round-5/native/native-glass-light.png) |
| 开关、滑条拉动时如何变形 | [Switch](https://liquidglass.onemorethink.dev/docs/switch) · [Slider](https://liquidglass.onemorethink.dev/docs/slider) | [18 秒演示](../../design/round-5/ice.mp4) 约 3–10 秒 |
| 谁管理主题和焦点 | [Ely 主题](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/theme/mod.rs#L80-L113) · [焦点](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/primitives/focus.rs#L121-L157) | [主题原型](../../design/round-5/native/src/theme.rs) · [事件测试](../../design/round-5/native/tests/contract.rs) |
| 为什么有透明度却没有真模糊 | [GPUI 背景绘制](https://github.com/ChenRuoT/natsu/blob/c96ba351498a8c0320fbda7601de02cf9b9611af/vendor/gpui-pre/src/style.rs#L713-L754) → [标记](https://github.com/ChenRuoT/natsu/blob/c96ba351498a8c0320fbda7601de02cf9b9611af/vendor/gpui-pre/src/scene.rs#L552-L583) → [DirectX](https://github.com/ChenRuoT/natsu/blob/c96ba351498a8c0320fbda7601de02cf9b9611af/vendor/gpui-pre-windows/src/directx_renderer.rs#L810-L846) | [原生面板](../../design/round-5/native/src/material.rs) |
| 花园为什么不能一直满亮 | [品牌](https://github.com/ChenRuoT/natsu/blob/c96ba351498a8c0320fbda7601de02cf9b9611af/docs/brand.md) · [原生光场](https://github.com/ChenRuoT/natsu/blob/c96ba351498a8c0320fbda7601de02cf9b9611af/crates/natsu-gpui/src/onboarding/field.rs) | [第三轮密度实验](../../design/round-3/README.md) · [第五轮检查](../../design/round-5/check.py) |

## 0.3 补齐基础组件时用到的依据

Liquid Glass 各页只读交互说明，未取用代码。Ely 按固定提交读源码，未复制文件，也未作为依赖。

| 组件 | 看了什么 | 采用 | 没有采用 |
| --- | --- | --- | --- |
| TabBar、Toolbar | [Tab Bar](https://liquidglass.onemorethink.dev/docs/tab-bar) · [Button Group](https://liquidglass.onemorethink.dev/docs/button-group) | 一枚镜片在各项之间移动，可以按住拖动选择 | 弹簧回弹、文字放大 |
| ActionButton、SlideToConfirm | [Action Button](https://liquidglass.onemorethink.dev/docs/action-button) · [Slide to Confirm](https://liquidglass.onemorethink.dev/docs/slide-to-confirm) | 等待、成功、失败在原按钮里切换。滑到底才确认，状态由宿主推进 | 水滴形变 |
| Reel | [Date Reel](https://liquidglass.onemorethink.dev/docs/date-reel) | 滚筒式缩短行距和淡出，可甩动 | 整块玻璃外壳 |
| Toast | [Toast](https://liquidglass.onemorethink.dev/docs/toast) · [Ely toast.rs](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/feedback/toast.rs) | 排队、悬停暂停、进行中的消息原地更新 | 自动消失的错误 |
| Disclosure、搜索框 | [Accordion](https://liquidglass.onemorethink.dev/docs/accordion) · [Search](https://liquidglass.onemorethink.dev/docs/search) | 展开状态由宿主持有，搜索框 Esc 清空 | 玻璃底的折叠条 |
| TextInput | [Ely forms/text](https://github.com/ELY-Open-Source/Ely-GPUI-Components/tree/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/forms/text) | 编辑、绘制、输入法分成三层，编辑逻辑可脱离窗口测试 | |
| Calendar | [Ely calendar.rs](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/forms/date/calendar.rs) | 方向键、PageUp / PageDown 的走法 | 组件内读系统时间 |
| Tabs、Tree、Table、Split | [tabs.rs](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/navigation/tabs.rs) · [tree](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/lists/tree/mod.rs) · [table.rs](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/tables/table.rs) · [split.rs](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/layout/split.rs) | 只构建看得见的行，一个 Tab 停靠点加方向键，双击恢复分栏 | 组件内部保存选中和排序 |

新增的 22 枚图标取自 [Hugeicons](https://github.com/hugeicons/hugeicons) 4.3.0 免费子集，许可见 [Hugeicons-MIT.txt](../../licenses/Hugeicons-MIT.txt)。

## 0.2 去塑料感时用到的依据

- [Liquid Glass 布局页](https://liquidglass.onemorethink.dev/docs/layout)　按钮、工具栏、标签、滑条、菜单用玻璃，侧栏等大面积用普通面板。透明玻璃压在空白底色上会变成灰色药丸。采用「少用玻璃」这一条。侧栏仍用玻璃，因为花园就在它背后。
- [Liquid Glass 开关页](https://liquidglass.onemorethink.dev/docs/switch)　运动时镜片大于静止的旋钮。滑条按住时采用了这一点，回弹没有采用。
- [Kube 的光学分析](https://kube.io/blog/liquid-glass-css-svg)　凸面圆角的高度函数 y = ⁴√(1 − (1 − x)⁴) 和折射率 1.5。0.2 的折射边直接按这两项推导，着色器为自行编写。
- [Apple 材质说明](https://developer.apple.com/design/human-interface-guidelines/materials.md)　液态玻璃用于导航与控件层，内容层用标准材质。本轮只读到检索摘要，未通读原页。

## 原生实现检索

- [Kube 的液态玻璃光学分析](https://kube.io/blog/liquid-glass-css-svg) 讨论曲面法线与采样位移。这里采用圆角矩形的距离梯度来限定采样方向，与原文的网页实现分开。实际使用的简化曲线、位移和边缘反光见 [HLSL](../../vendor/gpui-pre-windows/src/shaders.hlsl)，可用[三种材质探针](../../examples/optics.rs)复核。
- [材质上限](../../src/material.rs) · [视图和焦点](../../src/overlay.rs) · [调色和对比度](../../src/theme.rs) · [花园](../../src/garden/mod.rs) · [陈列交互测试](../../examples/gallery/tests.rs) · [隔离宿主](../../proof/host.png)。Ely 与 Liquid Glass UI 仅用于研究，未作为运行依赖。

## 视觉来源

**Tempo / Pulse · Dashboard · 用户提供的长截图**　[本机原图](local/tempo-dashboard.png)。深色窗体上，工具栏、窄侧栏和内层工作区的透明度不同。像素元素集中在少数位置，较密集的文字有稳定的底。取材于材质层次和克制的强调色。这里保留 Natsu 自己的工作流，不引入数据图表或番茄钟。原图校验值以 `65161E24514F` 开头。

**小红书 · 客户端 UI 设计**　[视频原帖](https://www.xiaohongshu.com/explore/6b2dd602000000000d0307ca)。上一轮观察记录可在[第四轮说明](../../design/round-4/README.md)复查。约 2 秒时留意项目浮层与侧栏共享背景，4–5 秒留意清透度切换时正文的稳定性。正文使用单独的遮罩，浮层采样遮罩前的背景。作品链接可能需要登录。索引省略分享令牌，不含视频副本。

**Liquid Glass UI · v4.0 Beta**　[入口](https://liquidglass.onemorethink.dev/docs) · [布局与材质选择](https://liquidglass.onemorethink.dev/docs/layout)。参考的是渲染和交互策略。原项目使用 React、WebGL2 及 UI SDK。其通用表面共享绘制，开关、滑条、复选框有单独的控制渲染路径。GPUI 中保留相同的职责划分即可。未引入浏览器运行时或移植对方着色器。

- [Button 染色与透明](https://liquidglass.onemorethink.dev/docs/button)　纯净底色上的主操作需要明确染色。取边缘采样，舍去按住可拉伸和中央装饰条。
- [Card 大面板](https://liquidglass.onemorethink.dev/docs/card) / [Popover 浮层](https://liquidglass.onemorethink.dev/docs/popover)　大面积文字保持稳定。浮层需要锚点、焦点、外部点击及 Esc 规则。浮层与触发器融合的动画保留为候选。
- [Switch](https://liquidglass.onemorethink.dev/docs/switch) / [Slider](https://liquidglass.onemorethink.dev/docs/slider)　让镜片随控件状态变化。第五轮只在开关移动和滑条拖动时增强透光，避免常态放大和回弹。
- [Tabs 分段选择](https://liquidglass.onemorethink.dev/docs/tabs)　观察选中片经过标签时的放大效果。代码密集页面建议保留标签的原始字形和位置，此轮未加入放大。

## Ely 源码阅读路线

[Ely 文档](https://elygpui.com/docs/) · [安装说明](https://elygpui.com/docs/installation/) · [固定源码树](https://github.com/ELY-Open-Source/Ely-GPUI-Components/tree/44f2b25196021a67222bb800418afcba5337a341)。本轮对照实际 Rust 文件，未在本机运行 Ely。文档所示补丁版本与源码可能不同，依赖判断以固定的 [Cargo.toml](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/Cargo.toml#L159-L164) 为准。

| 检索词 | 源码 | 在 Natsu 中的选择 |
| --- | --- | --- |
| 门面、依赖方向、初始化 | [根导出](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/src/lib.rs) · [ely-core::init](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/lib.rs#L50-L82) | 正式库先保持一个 crate。宿主安装字体、资源和键位，组件只读主题。 |
| ActiveTheme、对比度、主题切换 | [Theme](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/theme/mod.rs) · [contrast](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/theme/contrast.rs) | 主题按用途提供墨色与底色。无全局主题时提供默认值，避免初始化顺序导致崩溃。 |
| RenderOnce、按钮、加载宽度 | [Button](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/buttons/button.rs#L265-L365) | 固定主按钮尺寸，等待时保留原始内容占位。第五轮软件预览只换图标，原生等待态待做。 |
| 受控开关、局部过渡 | [Switch](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/forms/switch.rs#L72-L170) · [Transition](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/motion/transition.rs) | 调用方持有业务值，局部状态按控件 ID 存，取消和反向从当前进度续接。 |
| 焦点环、Tab、焦点归还 | [FocusScope](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/primitives/focus.rs) · [Pressable](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-core/src/primitives/pressable.rs) | 宿主管理窗口级 Tab。浮层归还焦点时验证原目标仍存在。单击不增加长按计时。 |
| Gallery、截图、读屏名称 | [capture](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-gallery/src/capture.rs) · [audit](https://github.com/ELY-Open-Source/Ely-GPUI-Components/blob/44f2b25196021a67222bb800418afcba5337a341/crates/ely-gallery/src/audit.rs) | 一个样例同时用于交互和 GPU 取帧。辅助功能树与读屏器单列验收。 |

## Natsu 原始约束和评审记录

- [组件库交接原稿](local/ui-library-handoff.zh-CN.md)来自相邻的 `natsu/docs/native/ui-library-handoff.zh-CN.md`，校验值以 `A19B757939CF` 开头。区分原稿里的建议和本轮选定的方向。相关任务为 [#360](https://github.com/ChenRuoT/natsu/issues/360)。
- 源码基线为 [Natsu c96ba351](https://github.com/ChenRuoT/natsu/blob/c96ba351498a8c0320fbda7601de02cf9b9611af/crates/natsu-gpui/Cargo.toml)。[首启](https://github.com/ChenRuoT/natsu/blob/c96ba351498a8c0320fbda7601de02cf9b9611af/crates/natsu-gpui/src/onboarding.rs) · [花园](https://github.com/ChenRuoT/natsu/blob/c96ba351498a8c0320fbda7601de02cf9b9611af/crates/natsu-gpui/src/onboarding/garden.rs) · [时钟](https://github.com/ChenRuoT/natsu/blob/c96ba351498a8c0320fbda7601de02cf9b9611af/crates/natsu-gpui/src/pulse.rs) · [旧主题](https://github.com/ChenRuoT/natsu/blob/c96ba351498a8c0320fbda7601de02cf9b9611af/crates/natsu-gpui/src/theme.rs) · [弹层](https://github.com/ChenRuoT/natsu/blob/c96ba351498a8c0320fbda7601de02cf9b9611af/crates/natsu-gpui/src/popover.rs)。
- 第一轮选 [A](../../design/round-1/A.png) 的文字、[F](../../design/round-1/F.png) 的选中底光和 [I](../../design/round-1/I.png) 的花园。第二轮 [N / O](../../design/round-2/README.md) 确定可调磨砂。第三轮 [P–S](../../design/round-3/README.md) 收紧几何并加入密度避让。第四轮 [T / U](../../design/round-4/README.md) 引入冰川蓝和深海蓝。第五轮 [T](../../design/round-5/README.md) 移除斜纹，增加 GPUI 原生实验。

`local/` 中的用户原图和交接原稿仅保存在本机，受本目录的 .gitignore 保护。其他机器通过本页摘要、原始出处和仓库内样稿检索。后续新增资料请记录可公开的链接、版本或日期、采用与舍弃的细节，以及能验证这一判断的本地样例。

