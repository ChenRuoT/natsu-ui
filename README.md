# Natsu UI

原生 GPUI 桌面组件库。当前本地版本 0.2.0，提供 29 个组件和 35 个内置图标。库与交互陈列共用 Rust 实现。陈列用模拟数据，关闭后不保存状态。

[组件索引](docs/components.md) · [验证与截图](proof/README.md) · [设计规格](docs/design.zh-CN.md) · [参考资料库](docs/references/README.md) · [第五轮样稿](design/round-5/README.md)

![Windows 原生组件总览，浅色](proof/gallery-light-0.png)

![同一页面，深色](proof/gallery-dark-0.png)

## 直接体验

Windows x64 下双击 `dist\Natsu UI Gallery.exe`。也可以双击 [gallery.cmd](gallery.cmd)，它会优先打开本地打包版本，缺少成品时从源码启动。可移植压缩包是 `dist\Natsu-UI-Windows-x64.zip`，解压后打开同名程序。成品仅在本机生成。

建议第一站去 **光影实验室**。拖住玻璃面板顶部的横条在花团上移动，切换实色、磨砂、液态。将磨砂降到 18% 看边缘怎样弯折格子，再回到 55% 看文字。右上角可以换深浅，左下角控制语言与减少动效。

- **组件总览**　试运行、开关、分段选择和步进。右上角重置图标可清空示例并还原材料与强调色，保留语言、深浅、缩放和减少动效偏好。
- **选择与调节**　按住滑条旋钮，它会变成一枚镜片。切换分段时选中片滑到新位置。这里还能试 11 套强调色。**布局与表单**里取消「保留历史记录」可查看错误态。
- **浮层与菜单**　展开「更多操作 → 移动到」。在图标选择中输入 `star` 筛选。Tab、Shift+Tab、方向键、Enter、空格和 Esc 均可试用。
- **图标库**　选取图标后可查看 Rust 名称、资源路径和三个尺寸。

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
