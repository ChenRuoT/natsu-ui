# Natsu UI 0.5.4 本机验证

2026-12-28 · Windows x64 · GPUI 0.3.9 · DirectX · Rust 1.101.0

## 看效果

[浅色全部页面](light.png) · [深色全部页面](dark.png) · [仅侧栏与整窗玻璃对照](reach.png) · [三种材质对照](lab.png) · [小窗口英文](compact.png) · [十套光场配色](blooms.png) · [十三款字体](faces.png) · [两套示例底色](grounds.png) · [隔离的 Natsu 首启页](host.png)

| 交互陈列 | 浅色 | 深色 |
| --- | --- | --- |
| 组件总览 | [查看](gallery-light-0.png) | [查看](gallery-dark-0.png) |
| 按钮与操作 | [查看](gallery-light-1.png) | [查看](gallery-dark-1.png) |
| 文本与输入 | [查看](gallery-light-2.png) | [查看](gallery-dark-2.png) |
| 选择与调节 | [查看](gallery-light-3.png) | [查看](gallery-dark-3.png) |
| 日期与时间 | [查看](gallery-light-4.png) | [查看](gallery-dark-4.png) |
| 布局与表单 | [查看](gallery-light-5.png) | [查看](gallery-dark-5.png) |
| 导航 | [查看](gallery-light-6.png) | [查看](gallery-dark-6.png) |
| 列表与数据 | [查看](gallery-light-7.png) | [查看](gallery-dark-7.png) |
| 状态与反馈 | [查看](gallery-light-8.png) | [查看](gallery-dark-8.png) |
| 浮层与菜单 | [查看](gallery-light-9.png) | [查看](gallery-dark-9.png) |
| 图标库 | [查看](gallery-light-10.png) | [查看](gallery-dark-10.png) |
| 外观实验室 | [查看](gallery-light-11.png) | [查看](gallery-dark-11.png) |
| 确认对话框 | [查看](gallery-light-12.png) | [查看](gallery-dark-12.png) |
| 快速外观设置 | [查看](gallery-light-13.png) | [查看](gallery-dark-13.png) |
| 英文总览 | [查看](gallery-light-14.png) | [查看](gallery-dark-14.png) |
| 液态面板压住花团，磨砂 18% | [查看](gallery-light-15.png) | [查看](gallery-dark-15.png) |
| 展开的选择列表 | [查看](gallery-light-16.png) | [查看](gallery-dark-16.png) |
| 按住滑条，旋钮变成镜片 | [查看](gallery-light-17.png) | [查看](gallery-dark-17.png) |
| 光影面板，磨砂材质 | [查看](gallery-light-18.png) | [查看](gallery-dark-18.png) |
| 光影面板，实色材质 | [查看](gallery-light-19.png) | [查看](gallery-dark-19.png) |
| 整窗玻璃，总览 | [查看](gallery-light-20.png) | [查看](gallery-dark-20.png) |
| 整窗玻璃，列表与数据 | [查看](gallery-light-21.png) | [查看](gallery-dark-21.png) |
| 命令面板 | [查看](gallery-light-22.png) | [查看](gallery-dark-22.png) |
| 抽屉 | [查看](gallery-light-23.png) | [查看](gallery-dark-23.png) |
| 三条消息 | [查看](gallery-light-24.png) | [查看](gallery-dark-24.png) |
| 表单里的日期浮层 | [查看](gallery-light-25.png) | [查看](gallery-dark-25.png) |

标准画面为 1010 × 646 逻辑像素。四个较长页面的下半部分另存为[布局](lower-5.png)、[数据](lower-7.png)、[浮层](lower-9.png)和[外观](lower-11.png)。小窗口为 810 × 565、应用缩放 115%，正文由双栏折成单栏，导航和正文都可滚动。拼版由单页截图缩小后排列。光场配色一图从左到右、从上到下为绣球、冰川、极光、紫藤、樱、朝霞、枫林、新竹、汽水、月白，每套先浅后深。字体一图依次为六款无衬线体（思源黑体、MiSans、微软雅黑、等线、Segoe UI Variable、Bahnschrift）和七款衬线体（思源宋体、华文中宋、华文宋体、宋体、Cambria、Sitka Text、Georgia）。西文体的汉字分别由思源黑体和思源宋体补上。底色一图上排为暖纸，下排为松针，左浅右深。

单页图里只有总览、外观实验室和三种材质换成了 0.5 的截图，拼版除光场配色和字体外全部更新。其余单页沿用旧图，侧栏里的版本号是旧的。0.5 与 0.4 逐帧比较过，除外观实验室多了底色卡片、同页滚动条随之变短以外，画面没有差别。

## 证据和限制

- **测试**　35 个单元测试、1 个依赖检查、29 个组件交互测试和 8 个陈列测试。默认、glass、liquid 各通过 73 项，clippy 无警告。GPUI 测试窗口分发鼠标、滚轮与键盘事件，覆盖文本编辑与输入法组字、拖动、禁用、焦点恢复、列表滚动、日期边界、消息排队和暂停、菜单筛选、主题与语言。具体见 [tests](../tests/)、[陈列交互](../examples/gallery/tests.rs) 和各源文件末尾。
- **真机试用**　在真实窗口里点过导航、整窗玻璃、文本框输入中文、日期浮层、命令面板和关闭按钮。文字由工具直接发送，没有经过输入法候选窗。另由人工用中文输入法试过文本与输入页，输入框和输入法正常。
- **颜色**　覆盖 18 套强调色、149 种自选色和两种模式下的语义墨色、按钮和三级中性底色，目标为 4.5∶1。整窗玻璃另查了 10 套光场配色和 12 组极端自定颜色，正文和分组小字均达标。以下实测只针对绣球配色。未选中的导航项直接写在玻璃上，从截图量得 4.5 到 8∶1，花瓣若完全没有模糊，最低会到 2.9∶1。
- **光学**　[探针](../examples/optics.rs) 从 Windows 后端读回同一网格上的[实色](Solid.png)、[磨砂](Frosted.png)和[液态](Liquid.png)，把差异像素分为内部、边带、外部三类。画面为 684 × 387 像素。0.4 改了模糊权重的算法，重测的数字与 0.2、0.3 相同。

  | 比较 | 内部 | 边带 | 外部 | 说明 |
  | --- | ---: | ---: | ---: | --- |
  | 有玻璃与无玻璃 | 74660 | 26162 | 0 | 玻璃只改动自己的圆角范围 |
  | 有折射边与平边 | 0 | 24018 | 0 | 折射不进入正文区 |
  | 磨砂，有投影与无投影 | 0 | 1806 | 67176 | 投影不会把玻璃内部染灰 |
  | 液态，有投影与无投影 | 0 | 1816 | 67176 | 同上 |

  边带包含圆角、折射和边光，计数不代表单独的折射强度。投影两行的边带差异来自轮廓上的抗锯齿。
- **截图**　[陈列入口](../examples/gallery/main.rs) 用隐藏窗口读取自身帧，开启减少动效以复现。打包的 exe 和解压到另一目录的便携版分别导出 88 张图，逐文件 SHA-256 相同。本目录只存其中一部分，并做过无损压缩。
  小窗口一组原先会随真实鼠标位置和首帧时机变化，已修正，连续五次导出逐字节相同。
- **动效**　`motion` 分组连续截取分段、抽屉、菜单、消息、折叠、标签条和滚轮的过程，用来人工检查中间帧。结果受时间影响，未存入本目录。
- **画面不变**　性能改动后、加入配色之前，88 张截图与 0.3 逐像素比较，每个颜色分量最多差 1 级。
- **重绘耗时**　`--measure` 在主线程上连续重绘 400 次取中位数，不含 GPU。两个版本交替各跑两轮，表中为两轮的范围，单位毫秒。240 Hz 屏每帧有 4.17 毫秒。

  | 场景 | 0.3 | 0.4 |
  | --- | ---: | ---: |
  | 总览，仅侧栏 | 3.4 到 3.6 | 1.8 |
  | 总览，整窗玻璃 | 8.9 到 9.7 | 2.0 |
  | 列表与数据，仅侧栏 | 3.2 | 2.6 |
  | 列表与数据，整窗玻璃 | 5.1 到 5.3 | 2.8 到 2.9 |
  | 文本与输入，仅侧栏 | 2.1 | 1.3 到 1.5 |

  测量时一直有程序在读无障碍树，所以表中没有 `retained` 的收益。关掉这棵树后，只有花园在动时每次为 0.4 到 0.8 毫秒，改动内容时与表中相近。剩下的时间约八成是 GPUI 的排版。
- **出图耗时**　整窗玻璃的总览从提交到读回一帧，0.3 为 3.7 到 4.3 毫秒，0.4 为 2.8 到 3.3 毫秒。其中包含上传和读回，不是纯 GPU 时间。
- **负载**　发布版、窗口在前台、花园运动，240 Hz 屏，RTX 4060 Laptop，每项测一次约 8 秒。CPU 按处理器周期换算。只用来比较，不能当作帧率。

  | 总览 | 单核 CPU | GPU 3D | 内存 |
  | --- | ---: | ---: | ---: |
  | 0.3，仅侧栏 | 9.2% | 1.9% | 69 MB |
  | 0.4，仅侧栏 | 6.9% | 2.6% | 69 MB |
  | 0.3，整窗玻璃 | 17.3% | 5.6% | 81 MB |
  | 0.4，整窗玻璃 | 8.0% | 6.4% | 80 MB |

  GPU 占用没有可见的下降，差别在波动范围内。窗口最小化时 CPU 仍有约 3%，来自 GPUI 按屏幕刷新率检查窗口，这版没有改。
- **宿主**　[隔离宿主](../tools/host-probe.ps1) 是本机 Natsu 仓库 c96ba351 的副本，接入 0.4 的 glass 配置重新编译，首启页与 0.3 逐像素相同。左上角的标志由宿主异步解码，个别运行截图时还没出来，重跑即可，依赖树只有一份 gpui-pre。只替换了底部的继续按钮，也未执行真实项目导入、账号扫描或后续步骤。Natsu 工作树未改动。
- **设置页**　Natsu 仓库 27c9c40b 的另一份隔离副本用 0.5 的组件重写了外观设置页，八种外观逐屏截图检查，Natsu 自带和新增的 1141 项测试通过。新页面尚未合入 Natsu。
- **未做**　macOS / Linux 实机、屏幕阅读器、任意壁纸和长时间 GPU 负载。用 Tab 移到滚动区外的控件时，滚动区不会自动跟过去，GPUI 目前没有提供焦点控件的位置。Windows 可执行程序为本地无签名构建。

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

`shots.sh` 需要 Git Bash，会同时导出浅色、深色、两组页尾和紧凑五组。也可以直接运行 `gallery.exe --capture 目录 [light|dark|lower|lower-dark|compact|motion|looks] [帧号,帧号]`。帧号 0 到 11 为页面，12 起按上表顺序。`looks` 导出每套光场配色、两套示例底色和本机每款字体。`gallery.exe --measure 文件` 写出重绘耗时。探针把三张图写到当前目录下的 proof。独立宿主检查需要本机 Natsu 仓库和已缓存的原生依赖。脚本会在 target 下创建隔离副本，已有同名副本时停止以保留现场。复用现有副本可按脚本末尾的命令重建。取帧入口为 [host-probe.rs](../tools/host-probe.rs)。

```powershell
.\tools\host-probe.ps1 -Natsu ..\natsu
.\target\host-probe\crates\natsu-gpui\target\debug\natsu-gpui.exe
```

[settings-probe.sh](../tools/settings-probe.sh) 把外观设置页的探针装进一份 Natsu 隔离副本。探针只画设置页，偏好留在内存里，不打开数据库。截全部设置页时，部分页面会读取主目录下的 Agent 配置，先把 HOME、USERPROFILE、APPDATA、LOCALAPPDATA 和 CODEX_HOME 指向空目录。副本需要先接上本库并换成新页面，截图还要开启 GPUI 的 `test-support`。

```sh
sh tools/settings-probe.sh 副本目录
natsu-gpui.exe --settings-shot 输出目录 背景图.png   # 八种外观，逐屏截图
natsu-gpui.exe --settings-pages 输出目录 [glass|light|english]   # 全部设置页，折叠处展开
natsu-gpui.exe --settings-overlays 输出目录   # 菜单、弹窗和弹窗里的列表，四档浮层不透明度
natsu-gpui.exe --settings-live                       # 打开窗口试用
```
