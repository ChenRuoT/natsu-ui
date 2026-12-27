# Natsu UI

制作或修改 GPUI 界面时先查 [组件索引](docs/components.md)。可运行的用例在 [examples/gallery](examples/gallery/)。五轮视觉探索保存在 design 下，原型不作为正式 API。

1. 库内保留通用语义、交互和视觉规则，所有文案、翻译、应用数据与副作用留给宿主。优先直接复用组件。需要新样式时用具名变体。
2. 使用 `cx.theme()` 和已有尺寸令牌。花园色只出现在光场，强调色用于选择、操作和焦点。控件保持清晰平整，阴影留给浮层。
3. 对外提供稳定的 ElementId、可访问名称、状态和键盘路径。点击只经一个回调分发。让宿主持有选中值，短暂的动画和焦点交给窗口。尊重减少动效与实色上限。
4. 修改组件时一起更新陈列、索引、测试。用三种材质配置验证。运行 `cargo fmt -p natsu-ui --check` 和 `cargo clippy --locked --all-targets --features liquid -- -D warnings`。实机截图入口见 [proof](proof/README.md)。
5. GPUI 与 Natsu 同步锁定，补丁由最终工作区选择。禁止引入 zed-scap。更换 Windows 后端必须重做光学探针，保留上游许可和改动说明。
6. 不将用户参考原图、分享令牌、应用数据或打包成品提交到仓库。跨项目测试使用隔离副本。
