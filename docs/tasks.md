# Tessera 任务清单

> 唯一任务来源（SSOT）。新任务只写这里；完成后移入 [tasks-done.md](tasks-done.md)。
> 最后更新：2026-12-01 22:23（Asia/Shanghai）

## 进行中

（暂无）

## 待办（按优先级）

### P2 — 发布后续

- [ ] **安装包（MSI / DMG / DEB）**：依赖 Windows 代码签名证书、macOS 公证与 Linux 打包链，**暂缓**；当前以 Windows x64 免安装 zip + 源码构建承接。

## 已完成（本轮归档摘要）

0.3.0 的交付、验证与发布已全部完成并迁入 [tasks-done.md](tasks-done.md)。

0.4.0 代码整治（2026-11-30）已完成：修复 JSON/过滤/树图/空目录/快照/扫描线程等缺陷，拆分全部超过 200 行的源文件，补充语义化 ID、回归测试、MSRV 与发布校验，文档与版本号同步；详细记录见归档。

0.4.1 修复与发布（2026-11-30）已完成：`type:` 未知项去重、进度条误导百分比、扫描器目录克隆冗余、overlay 稳定 ID，CI 三平台 + MSRV 全绿后打 tag 并发布 Release；详细记录见归档。

2026-12-01 项目审查已完成：构建门禁全绿（47 + 14 测试、fmt、clippy 严格模式），`unsafe` 仅限 Windows ADS FFI，全部 Rust 文件 ≤200 行，仓库卫生与版本一致性正常；收尾修复过滤器关键字大小写不一致，并将 ADS 枚举的尽力而为语义写入 README 中英文与 CHANGELOG；详细记录见归档。

2026-12-01 项目展示页与 Vercel 部署修复已完成：新增 `site/` 纯静态展示页（单文件 HTML、内联样式与脚本、响应式、截图灯箱），`vercel.json` 固定静态输出并覆盖原 `cargo build` 命令，`.vercelignore` 排除 Rust 源码与构建产物，避免在 rustc 1.92 环境触发 1.95 MSRV 失败；详细记录见归档。

2026-12-01 展示页深浅色切换已完成：默认跟随系统，顶栏按钮手动切换并记忆到 `localStorage`，ARIA 状态与 `theme-color` 同步；浅色主题补齐调色板与组件覆盖，截图、代码块、下载面板、页脚、灯箱等保持深色岛。桌面与 390/360/320 窄屏均无横向溢出；详细记录见归档。

2026-12-01 Windows 交付体验已完成：GUI 采用 Windows GUI 子系统、release 不再弹控制台，新增独立 `tessera-cli` 控制台入口；新增设置窗口与 `settings.txt` 持久化、中英文全界面切换，以及选定磁盘后立即显示、每 260ms 刷新的浅层实时目录预览。核心 49 项 + GUI 15 项 + CLI 8 项测试、严格 Clippy、release 双 bin 构建通过，PE 子系统分别为 GUI(2) / Console(3)；README、CHANGELOG、CI 打包与任务板同步；详细记录见归档。

2026-12-01 可行性分析与项目规范文档已完成：新增 `docs/feasibility.md`（技术/功能/性能/跨平台判断、408k 文件 / 146.29s / 162.1MB 基准、风险登记与投产门槛）、`docs/architecture.md`（模块边界、arena 数据模型、扫描/预览、GUI 状态、TSC1/设置/标签格式与不变量）、`docs/functional-spec.md`（FR-01..FR-16、CLI 契约、NFR 与验收）、`docs/project-standard.md`（文档 SSOT、任务流转、代码/测试/CI/发布/安全/跨平台规范）和 `docs/README.md` 索引；README 中英文改用当前模块路径、清理中文界面英文标签、补齐逻辑大小/硬链接/非 UTF-8/导出过滤口径/CLI Ctrl-C/CJK 字体等限制；CI Clippy 扩展到 `--all-features` 并新增 headless `cargo check --no-default-features --all-targets`。门禁：fmt、clippy、49+15+8 测试、headless check、release 双 bin 全通过；版本保持 0.4.1，未打 tag、未发 Release；详细记录见归档。

2026-12-01 项目定名 Tessera 已完成：`Cargo.toml` package/lib/bin 为 `tessera` / `tessera-cli`，CLI 入口为 `src/bin/tessera-cli.rs`；`APP_NAME=Tessera`，标语为 “See where your disk space went.”。配置目录、字体变量、TSC1 快照 magic、README 中英文、CHANGELOG、LICENSE、docs、site、Vercel 与 release workflow 已统一；GitHub 仓库、本机目录与构建产物均为 `tessera`。门禁：fmt、Clippy、49 + 15 + 8 测试、headless check、release 双 bin 通过，PE 2/3，GUI 标题与 CLI 扫描验证通过；版本仍 0.4.1，未提交、未发布。

2026-12-01 项目复审已完成：fmt、clippy 严格模式、无 GUI 核心测试 47 项、全量 47 + 14 项与 release 构建全通过；展示页锚点、资源、图片替代文本与按钮类型检查无异常，`vercel.json` 与锁文件入库正常。复查将主题开关改为 `role="switch"` + `aria-checked`，并修复 320px 首屏按钮换行；详细记录见归档。

- Release：[0.4.1](https://github.com/sutchan/tessera/releases/tag/v0.4.1)（tag `v0.4.1` → `d5232b2`）
- 三平台 CI + MSRV：run 46340800163 全绿
- 历史 Release：[0.3.0](https://github.com/sutchan/tessera/releases/tag/v0.3.0)

## 已知限制

- 私有仓库 Actions 受账户计费限制，当前 CI 仅手动触发；计费恢复后还原 `push` / `pull_request`。
- **不做逐目录增量重扫**：目录 mtime 不随已有文件内容修改而变化，复用子树会导致尺寸失真；使用快照或显式 Rescan 代替。
- 快照可能过期，恢复时状态栏会标注；快照只保存树数据，不保存标签与界面状态。
- 扫描预览最多显示 3 层目录 / 4 层文件，侧栏文件类型分布只统计可见节点，完整扫描结束后才精确。
- ADS 字节不计入文件本体大小，也不参与树图面积。
- ADS 枚举为尽力而为：无法读取命名流的文件按 0 条流处理，不中断扫描；非 NTFS 文件系统通常没有命名流。
- 符号链接永不跟随，只计数（避免环与重复统计）。
- `one-file-system` 仅 Unix 生效；Windows 上按盘符自然分段。
- 权限不足的目录计入 `permission_errors`，不会中断扫描。
- 文件大小是逻辑长度：压缩、稀疏、去重文件可能高估实际占用；硬链接会重复计入。
- 非 UTF-8 文件名会被跳过并计错；根路径/导出路径使用 `to_string_lossy()`。
- GUI 的 HTML 导出应用当前完整过滤，JSON 只继承过滤的大小下限，CSV 导出完整树；三份报告口径不同。
- CLI 帮助/终端报告固定英文，HTML 报告固定中文；CLI 没有 Ctrl-C 优雅取消处理器，且未处理 BrokenPipe（管道提前关闭可能 panic）。
- CJK 字体依赖系统字体，缺少时中文可能显示方框；GUI 无障碍与 UI 自动化验收尚未完成。
- 100 万节点、慢盘、四视图过滤尚未压测；当前性能基线为 40 万文件 / 146 秒 / 162 MB。
- 本机 Windows 构建依赖 NuGet 补的 Windows SDK 导入库（见 tasks-done）。
