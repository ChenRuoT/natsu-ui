# Natsu UI 0.2 本机验证

2026-12-27 · Windows x64 · GPUI 0.3.9 · DirectX · Rust 1.101.0

## 看效果

[浅色总览](light.png) · [深色总览](dark.png) · [三种材质对照](lab.png) · [小窗口英文](compact.png) · [隔离的 Natsu 首启页](host.png)

| 交互陈列 | 浅色 | 深色 |
| --- | --- | --- |
| 组件总览 | [查看](gallery-light-0.png) | [查看](gallery-dark-0.png) |
| 按钮与操作 | [查看](gallery-light-1.png) | [查看](gallery-dark-1.png) |
| 选择与调节 | [查看](gallery-light-2.png) | [查看](gallery-dark-2.png) |
| 布局与表单 | [查看](gallery-light-3.png) | [查看](gallery-dark-3.png) |
| 状态与反馈 | [查看](gallery-light-4.png) | [查看](gallery-dark-4.png) |
| 浮层与菜单 | [查看](gallery-light-5.png) | [查看](gallery-dark-5.png) |
| 图标库 | [查看](gallery-light-6.png) | [查看](gallery-dark-6.png) |
| 光影实验室 | [查看](gallery-light-7.png) | [查看](gallery-dark-7.png) |
| 确认对话框 | [查看](gallery-light-8.png) | [查看](gallery-dark-8.png) |
| 快速外观设置 | [查看](gallery-light-9.png) | [查看](gallery-dark-9.png) |
| 英文总览 | [查看](gallery-light-10.png) | [查看](gallery-dark-10.png) |
| 液态面板压住花团，磨砂 18% | [查看](gallery-light-11.png) | [查看](gallery-dark-11.png) |
| 展开的选择列表 | [查看](gallery-light-12.png) | [查看](gallery-dark-12.png) |
| 按住滑条，旋钮变成镜片 | [查看](gallery-light-13.png) | [查看](gallery-dark-13.png) |
| 同一位置，磨砂材质 | [查看](gallery-light-14.png) | [查看](gallery-dark-14.png) |
| 同一位置，实色材质 | [查看](gallery-light-15.png) | [查看](gallery-dark-15.png) |

标准画面为 1010 × 646 逻辑像素。另有 810 × 565 窗口、应用缩放 115% 的[总览](compact-0.png)、[选择](compact-2.png)、[浮层](compact-5.png)和[光影](compact-7.png)。紧凑布局隐藏导航分组标题，正文由双栏折成单栏，可滚动。拼版为单页截图缩小后排列。

## 证据和限制

- **测试**　12 个单元测试、1 个依赖检查、5 个集成测试和 6 个陈列交互测试。默认、glass、liquid 各通过 24 项，clippy 无警告。GPUI 测试窗口分发鼠标与键盘事件，覆盖拖出、取消、禁用、焦点恢复、菜单筛选、对话框循环、主题、语言和异步重置。0.2 新增列表挂在按钮下方、鼠标与方向键共用高亮、滑块位置和花园淡出边界的检查。具体见 [tests](../tests/)、[界面交互](../examples/gallery/tests.rs)、[主题](../src/theme.rs)、[光场](../src/garden/field.rs) 和 [滚动条](../src/scroll.rs)。
- **颜色**　覆盖 11 套预设和两种模式下的语义墨色、主按钮、危险按钮和三级中性底色，目标为 4.5∶1。测试范围为令牌配对，无法推断任意桌面背景的合成对比度。
- **光学**　[探针](../examples/optics.rs) 从 Windows 后端读回同一网格上的[实色](Solid.png)、[磨砂](Frosted.png)和[液态](Liquid.png)，把差异像素分为内部、边带、外部三类。画面为 684 × 387 像素。

  | 比较 | 内部 | 边带 | 外部 | 说明 |
  | --- | ---: | ---: | ---: | --- |
  | 有玻璃与无玻璃 | 74660 | 26162 | 0 | 玻璃只改动自己的圆角范围 |
  | 有折射边与平边 | 0 | 24018 | 0 | 折射不进入正文区 |
  | 磨砂，有投影与无投影 | 0 | 1806 | 67176 | 投影不会把玻璃内部染灰 |
  | 液态，有投影与无投影 | 0 | 1816 | 67176 | 同上 |

  边带包含圆角、折射和边光，计数不代表单独的折射强度。投影两行的边带差异来自轮廓上的抗锯齿。
- **截图**　[陈列入口](../examples/gallery/main.rs) 用隐藏窗口读取自身帧，开启减少动效以复现。打包的 exe 和解压到另一目录的便携版分别导出 36 张图，全部逐文件 SHA-256 相同。拼版由单页截图缩小后排列。
- **动效**　`motion` 分组连续截取分段滑动和菜单展开的过程，用来人工检查中间帧。结果受时间影响，未存入本目录。
- **负载**　发布版花园持续运动时，每版只测一次，约 10 秒，设备为 RTX 4060 Laptop。0.1 占单核 13.8%、GPU 3D 6.4%、内存 85 MB。0.2 占单核 8.7%、GPU 3D 4.0%、内存 86 MB。测量后着色器只改过一处边缘混合系数。这组数只说明新玻璃没有变重，不能当作帧率。
- **宿主**　[隔离宿主](../tools/host-probe.ps1) 从本机 Git 仓库按 c96ba351 导出副本，接入 0.2 的 glass 配置，替换首启页底部的继续按钮。编译和原生渲染通过，依赖树只有一份 gpui-pre。入口使用内存数据库和默认偏好，仅渲染外观步骤。未执行真实项目导入、账号扫描或后续步骤。Natsu 工作树未改动。
- **未做**　macOS / Linux 实机、屏幕阅读器、任意壁纸和长时间 GPU 负载。Windows 可执行程序为本地无签名构建。

## 复现

在仓库根目录运行以下命令。首次运行需下载依赖，Windows 构建使用 MSVC 和 Windows SDK。

```powershell
cargo fmt -p natsu-ui --check
cargo clippy --locked --all-targets --features liquid -- -D warnings
cargo test --locked --all-targets
cargo test --locked --all-targets --features glass
cargo test --locked --all-targets --features liquid
cargo run --locked --release --features liquid --example optics
cargo build --locked --release --features liquid --example gallery
sh tools/shots.sh target/release/examples/gallery.exe target/gallery-proof
.\tools\package.ps1
```

`shots.sh` 需要 Git Bash，会同时导出浅色、深色和紧凑三组。也可以直接运行 `gallery.exe --capture 目录 [light|dark|compact|motion] [帧号,帧号]`。探针把三张图写到当前目录下的 proof。独立宿主检查需要本机 Natsu 仓库和已缓存的原生依赖。脚本会在 target 下创建隔离副本，已有同名副本时停止以保留现场。复用现有副本可按脚本末尾的命令重建。取帧入口为 [host-probe.rs](../tools/host-probe.rs)。

```powershell
.\tools\host-probe.ps1 -Natsu ..\natsu
.\target\host-probe\crates\natsu-gpui\target\debug\natsu-gpui.exe
```
