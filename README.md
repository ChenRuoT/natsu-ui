# Natsu UI

原生 GPUI 桌面组件库。当前版本 0.5.4，提供 71 个组件、57 个内置图标、18 套强调色和 10 套光场配色。库与交互陈列共用 Rust 实现。陈列用模拟数据，关闭后不保存状态。

[组件索引](docs/components.md) · [验证与截图](proof/README.md) · [设计规格](docs/design.zh-CN.md) · [参考资料库](docs/references/README.md) · [第五轮样稿](design/round-5/README.md) · [第六轮侧栏原型](design/round-6/README.md)

![Windows 原生组件总览，浅色](proof/gallery-light-0.png)

![同一页面，深色](proof/gallery-dark-0.png)

![十套光场配色](proof/blooms.png)

## 直接体验

Windows x64 下双击 `dist\Natsu UI Gallery.exe`。也可以双击 [gallery.cmd](gallery.cmd)，它会优先打开本地打包版本，缺少成品时从源码启动。可移植压缩包是 `dist\Natsu-UI-Windows-x64.zip`，解压后打开同名程序。成品仅在本机生成。

左下角的 **整窗玻璃** 把玻璃从侧栏扩展到整个窗口，可以在任意页面来回比较。旁边是减少动效和语言，右上角换深浅、重置示例。

- **按钮与操作**　异步按钮、滑动确认、分裂按钮和工具条。
- **文本与输入**　可以真正打字，支持输入法、选区、撤销和自动增高。
- **日期与时间**　日历单选和区间，时间滚轮可以拖、甩、滚。
- **导航**　按住底部标签条拖动，镜片会跟着走。
- **列表与数据**　表格排序、目录展开、时间线和代码片段，都能用方向键操作。
- **状态与反馈**　弹几条消息，把鼠标停在上面，或向右拖走。
- **浮层与菜单**　任意页面按 `Ctrl K` 打开命令面板。这一页还有抽屉、右键菜单和确认框。
- **外观实验室**　换强调色、光场配色、界面字体和底色。拖动玻璃面板，把磨砂降到 18% 看边缘怎样弯折格子。

## 从源码运行

使用 [rust-toolchain.toml](rust-toolchain.toml) 指定的工具链，Windows 构建需要 MSVC 和 Windows SDK。首次构建由 Cargo 拉取 [Natsu 固定版本](https://github.com/ChenRuoT/natsu/tree/c96ba351498a8c0320fbda7601de02cf9b9611af/vendor) 中的 GPUI 补丁。Windows 渲染器在本仓库中单独保留了玻璃通道的改动。

```powershell
cargo run --locked --release --example gallery --features liquid
cargo test --locked --all-targets --features liquid
cargo clippy --locked --all-targets --features liquid -- -D warnings
.\tools\package.ps1
```

默认构建使用实色。`glass` 接入 Natsu 的磨砂补丁，`liquid` 还要使用本仓库的 Windows 后端。当前实机证据覆盖 Windows DirectX。宿主接入、其他平台边界和功能限制见[组件索引](docs/components.md)。

代码采用 [MIT](LICENSE)，第三方来源与许可见 [NOTICE](NOTICE) 和 [licenses](licenses/)。
