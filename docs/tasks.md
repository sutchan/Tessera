# Tessera 任务清单

> 唯一任务来源（SSOT）。新任务只写这里；完成后移入 [tasks-done.md](tasks-done.md)，不在两处重复保留。
> 最后更新：2026-12-02 21:49（Asia/Shanghai）

## 进行中

- [ ] **展示页中英文切换**：在 `site/index.html` 增加头部语言按钮与属性驱动 i18n，覆盖页面文案、标题、描述、Open Graph、图片 `alt`、灯箱说明与 `aria-label`；支持 `?lang=en|zh`、`localStorage` 的 `tessera-lang` 和浏览器语言回退；补齐 390–1440 px 响应式布局，并同步站点/根 README 与 CHANGELOG。
  - 验收（2026-12-02 21:49）：内联脚本 `node --check` 通过；CDP 实测中文 → 英文 → 中文时标题、按钮、URL 与 `tessera-lang` 同步，英文正文仅保留语言按钮“中文”一个汉字；1440 / 1024 / 390 px 目视复核首屏、features、views、filter、report、engineering、download 与 boundary，未出现横向溢出。
  - 剩余：提交并推送 `main`，确认 CI 与 Vercel 线上部署。

## 待办（按优先级）

### P2 — 发布后续（阻塞 / 暂缓）

- [ ] **安装包（MSI / DMG / DEB）**：依赖 Windows 代码签名证书、macOS 公证与 Linux 打包链，**暂缓**；当前以 Windows x64 免安装 zip + 源码构建承接。
  - 优先级复核（2026-12-01 22:48）：维持 P2。不影响源码与静态展示页交付，仅为发布形态补齐；无外部凭据与工具链时无法推进。
  - 状态复核（2026-12-01 22:48）：本环境无 `cargo` / `rustc` 可执行文件、`signtool` / `osslsigncode`、`hdiutil` / `create-dmg`、`dpkg-deb`、WiX、Docker；且未提供任何代码签名证书或 Apple Developer 公证凭据。缺少这些外部资源与工具链，无法在本地构建、签名与公证三平台安装包，也无法验证产物；因此维持原暂缓决策，不作完成标记。
  - 解除阻塞条件：① 提供可用的 Rust 1.95 工具链与三平台打包链（WiX / `hdiutil` / `dpkg-deb`）；② 提供代码签名证书与 Apple 公证账号；③ 在 CI 或具备相应工具链的机器上完成构建、签名、公证与验收。满足后再推进并更新本条状态。
  - 退出条件：产出经签名 / 公证的 MSI、DMG、DEB，上传 Release 并完成安装冒烟后，方可标记完成并迁入 [tasks-done.md](tasks-done.md)。

## 已完成

全部已完成条目与发布记录已按 SSOT 规则完整迁入 [tasks-done.md](tasks-done.md)（含 2026-12-02 品牌资产与应用图标、构建瘦身、界面简化与工具栏收敛、GUI 卷切换与设置改进、仓库公开与 GitHub 设置优化、`0.4.3` 全量代码审查归档摘要），本清单不再重复保留。

## 已知限制

- 仓库已转为 Public，CI 使用 GitHub 托管 Runner（ubuntu / macOS / Windows），`push` 到 `main` 与 Pull Request 自动触发；不再依赖自托管 Runner 或账户 Actions 预算。
- CodeQL 默认设置仅支持 Actions 工作流扫描；Rust 源码不在 CodeQL 支持语言内，依赖漏洞由 Dependabot alerts 与 security updates 覆盖。
- 发布不可变已启用，`v*` 标签受规则集保护；发布前仍需三平台 CI 全绿。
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
- CLI 帮助/终端报告固定英文，HTML 报告固定中文；CLI 没有 Ctrl-C 优雅取消处理器，BrokenPipe 已容忍、不再 panic。
- CJK 字体依赖系统字体，缺少时中文可能显示方框；GUI 无障碍与 UI 自动化验收尚未完成。
- 100 万节点、慢盘、四视图过滤尚未压测；当前性能基线为 40 万文件 / 146 秒 / 162 MB。
- 本机 Windows 构建依赖 NuGet 补的 Windows SDK 导入库（见 tasks-done）。
