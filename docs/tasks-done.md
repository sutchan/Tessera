# 已完成任务归档

## 2026-11-29

- [x] 参考 SpaceSniffer 完成产品定义与命名：SpaceHound，crate/bin `spacehound`，标语 “Sniff out lost disk space.”
- [x] 建立 `lib + bin` 架构：核心逻辑无 GUI 依赖，`gui` feature 默认开启，`screenshot` feature 可选。
- [x] 实现扫描核心：rayon 递归二分并行、扁平 arena 树、符号链接防护、权限错误计数、取消与实时进度。
- [x] 实现 squarified treemap 布局（Bruls/Huizing/van Wijk），纯几何输出便于单测。
- [x] 实现过滤器语法（`>10mb`、`ext:`、`type:`、`name:`、`dir`/`file`、引号短语）与过滤后面积聚合，修正严格大小比较（`>` 不含等值）。
- [x] 实现流式 JSON / CSV / 终端报告导出，手写转义，不复制百万节点树。
- [x] 实现 egui 界面：工具栏、面包屑、缩放式下钻、左右信息栏、深浅主题、CJK 字体回退、拖拽打开、扫描浮层。
- [x] 迁移 GUI 到 egui/eframe 0.37 新 API：`Panel` 统一四边面板、`App::ui` 取代 `App::update`、`egui_wants_keyboard_input`、`Id::unique`。
- [x] CLI：`spacehound [PATH]`、`spacehound scan <PATH>` 全套选项与单行进度；修复 `--shot` 参数解析。
- [x] 核心库 31 个单测 + CLI/文本 11 个单测全部通过；`cargo clippy --all-targets -- -D warnings` 与 `cargo fmt --check` 通过。
- [x] 真实目录验收：扫描 `C:\Windows\System32`（8.8 GB / 19 492 文件）4.9 s 完成，JSON/CSV 导出正常。
- [x] 应用内自截真实界面图 `docs/preview.png`（1280×820）。
- [x] 工程目录归总至 `E:\Github\spacehound`；补齐 `.gitignore`、`LICENSE`（MIT）、`README.md`、`docs/README.zh-CN.md`、`CHANGELOG.md`、`docs/tasks.md`、`docs/tasks-done.md`。
- [x] 修复本机 MSVC 链接环境：Windows SDK 10 缺失 `kernel32.lib`，改用 NuGet 包 `Microsoft.Windows.SDK.CPP.x64`（10.0.28000.2957）补齐 `LIB`，导入库位于 `C:\Users\Admin\toolchains\winsdk-x64`。
- [x] 新增 GitHub Actions 三平台 CI（fmt、clippy、core 测试、全量测试、release 构建）。
- [x] 初始化 git 仓库（`main` 分支），首次提交 `77c13c1` 入库。
- [x] 创建 GitHub 私有仓库 `sutchan/spacehound` 并推送 `main`（29 个文件）。
- [x] 复跑全量测试（31 + 11 项）与 `cargo fmt --check`，均通过。
- [x] GitHub Actions 三平台 CI 全绿：run [46257017909](https://github.com/sutchan/spacehound/actions/runs/46257017909)，ubuntu / macos / windows 均 success（私有仓库受账户计费限制，临时公开触发后已立即转回 Private）。
- [x] 0.2.0 颜色标签：`src/tags.rs` 规则解析、子树位掩码、`tags.txt` 持久化（8 个上限、默认三条），树图文件着色与目录色条、详情标签、侧栏增删与取色器对话框。
- [x] 0.2.0 多视图：`ui/panes.rs` 1/2/4 分屏，每个面板独立焦点/过滤/深度/选中，点击激活；`--views N` 启动参数，`Ctrl+1/2/4` 切换。
- [x] 0.2.0 验证：核心 34 + CLI/UI 12 项测试全绿，clippy `-D warnings` 与 fmt 干净；`cargo build --release` 产出 0.2.0；两张真实截图（单视图与四视图）已更新。
- [x] 0.2.0 CI：run [46266524302](https://github.com/sutchan/spacehound/actions/runs/46266524302) 三平台 success，随后仓库恢复 Private。
- [x] `docs/preview.png` 与 `docs/preview-views.png` 随 0.2.0 UI 更新（应用内自截，1280×820）。
- [x] README 默认改为中文，英文版迁至 `docs/README.en.md`，两版顶部互相链接；`docs/README.zh-CN.md` 保留为指向根 README 的短页面。
- [x] CI 触发方式临时改为仅 `workflow_dispatch`（私有仓库受账户计费限制），避免产生误导性的启动失败；计费恢复后还原 `push` / `pull_request`。
