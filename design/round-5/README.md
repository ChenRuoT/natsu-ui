# 第五轮 · 冰川蓝的控件与表面

[18 秒动态演示](ice.mp4) · [交互预览](preview.cmd) · [原生 GPUI 样例](native/preview.cmd) · [图片和视频包](../round-5.zip)

[设计规格](../../docs/design.zh-CN.md) · [组件索引与架构](../../docs/components.md) · [参考资料](../../docs/references/README.md)

![控件状态](states.png)

## 先看控件，再看工作页

**视觉样稿**　[浅色任务](T-light.png) · [深色任务](T-dark.png) · [浅色浮层](menu-light.png) · [深色浮层](menu-dark.png) · [六主题浅色](controls-light.png) · [六主题深色](controls-dark.png)

这版将主按钮中间的斜向高光完全移除。图标附近也保持原色，只有周边的反射随指针改变。开关滑动过程中透出轨道，到终点后静止。拖动磨砂滑条，观察镜片下的轨道。视频第 1–3 秒演示按下和等待，第 3–5 秒演示开关，第 6–10 秒拖动磨砂，第 10–13 秒切深色，第 13–18 秒滚动差异页后返回。

在 Windows 双击 [preview.cmd](preview.cmd)。默认浅色 T，磨砂为 55%，浮层静帧为 26% 拖动态。

- **1 / 2 / 3** 进入主题对照、任务和差异。**T / U / P / Q / R / S** 选色，**L** 切换浅深。**O** 打开外观，也可点左下角的主题。
- **Tab / Shift+Tab** 移动焦点。**Enter / 空格** 激活选项。左右键切换分段选项，或在外观滑条聚焦时以 5% 步进。Esc 关闭浮层，再按一次退出。
- **M** 切换减少动效。底栏可暂停花园，未聚焦时空格也可暂停。差异页支持滚轮和上下键。
- 预览的数据与动作都是本地模拟，运行按钮只演示短暂等待。输入框、终端入口和复选框是静态示例。关闭窗口后不保存选择。

**原生 GPUI 实验**　[磨砂浅色](native/native-glass-light.png) · [磨砂深色](native/native-glass-dark.png) · [实色浅色](native/native-solid-light.png) · [实色深色](native/native-solid-dark.png)

双击 [native/preview.cmd](native/preview.cmd) 可实际点击按钮、开关，切换主题及磨砂，测试 Tab 和 Shift+Tab。点击「开始运行」只增加模拟次数，随后可重置。窗口按 660 × 430 逻辑像素设计，PNG 是 Windows DirectX 在本机 150% 缩放下的 GPUI 场景读回。背景使用固定测试网格。原生样例展示真实模糊与实色回退。动态花园、镜片折射、滑条和弹层目前只在视觉样稿中。

## 复现

两个样例都依赖相邻的 `natsu` 检出目录，基线 `c96ba351`。视觉样稿复用第二至四轮的控件和第三轮 Rust 光场渲染器，需保留相邻目录。环境为 Windows、Python 3.11、Pillow、NumPy、OpenCV、Tk、Noto Sans SC VF、Cascadia Mono、rustc 与 FFmpeg。图片与视频压缩包仅含评审媒体。

```powershell
python -B preview.py
python -B check.py
python -B export.py
```

原生样例为单独的研究 crate，需 Rust 1.101.0、Windows 构建工具和 Natsu 的五个本地 vendor 补丁。导图通过 GPUI 获取当前场景，不截取桌面。先在 native 目录生成原生图，再运行上面的 export.py 将现有原生图一起打包。

```powershell
Set-Location native
cargo test --locked --all-targets
cargo test --locked --all-targets --features glass
cargo run --locked --example gallery -- --capture
cargo run --locked --example gallery --features glass -- --capture
cargo run --locked --example gallery --features glass
```

## 本轮检查范围

- 视觉检查对随机底色上的按钮中心做逐像素断言，覆盖 1、1.5 和 2 倍。对深浅模式下任务、差异、浮层和主题样张检查指定墨色与合成底色的对比度。另测按下取消、开关反向、拖动、键盘、减少动效和滚动退淡。文字抽样未覆盖每一帧、抗锯齿像素或任意真实桌面背景。
- GPUI 默认和 glass 两种构建各通过 3 项测试。事件测试包含 KeyDown 与 KeyUp，避免只发按下造成的误判。捕获时断言磨砂标记数量和参数、有效渲染尺寸。使用的是打过补丁的 GPUI，两种构建均未验证上游无补丁版。
- 只在 Windows 检查。未接入 Natsu 主应用，未验证 macOS、Linux、屏幕阅读器或实际应用功耗。
