# Tessera 任务清单

> 唯一任务来源（SSOT）。新任务只写这里；完成后移入 [tasks-done.md](tasks-done.md)，不在两处重复保留。
> 最后更新：2026-12-10 10:40（Asia/Shanghai）

## 进行中

- [ ] **展示站 SEO / GEO 全页方案**：为 `https://tessera.appti.cn/` 四份 HTML 制定并落地逐页元数据、URL 与标题层级、内链、sitemap/robots/结构化数据、GEO 内容结构、性能与可访问性预算、关键词地图与防冲突规则。
  - 已落地（2026-12-10）：新增 `/guide/`（磁盘空间排查指南）与 `/cli/`（CLI 参考）两页双语长文与 `site/assets/pages.css`；首页补 `og:image:type`、`twitter:image:alt`、`llms.txt` 声明、跳转链接，三处 `h2→h4` 跳级改为 `h3`，导航与页脚加内链；404 改为 `noindex,follow` 并补描述与返回入口；`robots.txt` 显式放行 10 个 AI 爬虫；`sitemap.xml` 收敛为三条规范地址 + hreflang；`llms.txt` 增 page map、直接回答与引用说明。
  - 已落地（2026-12-10）：`scripts/site_seo_audit.py` + `scripts/site_seo_checks.py` 逐页审计（元数据长度与唯一性、canonical/hreflang、OG/Twitter 图、标题层级、alt 与尺寸、JSON-LD 类型、内链可达与入链数、sitemap/robots/llms 一致性），支持 `--baseline` 对比与 `--strict`；CI 新增 `site seo/geo` 作业；新增 `docs/site-seo-geo.md` 与前后对比报告 `docs/site-seo-before.json`（15 error / 14 warning）、`docs/site-seo-baseline.json`（0 / 0）。
  - 待收口（2026-12-10）：提交推送并确认线上 `/guide/`、`/cli/` 可访问、`site seo/geo` 作业全绿。

- [ ] **GitHub 仓库 SEO / GEO**：优化仓库 slug、Description、Topics、README 中英文结构、Wiki、Release 说明、社交预览、About 区域与站点元信息；新增 `CITATION.cff`、`llms.txt`、`docs/repository-seo.md`、Wiki 版本化源文件与可复现审计脚本；记录优化前后指标与评估方法。
  - 已完成（2026-12-08）：仓库改名为 `sutchan/tessera-disk-analyzer`，Description 155 字符、Topics 20 个、Wiki 开关开启；中英文 README 重写；`CITATION.cff`、根目录与站点 `llms.txt`、站点 canonical/hreflang/JSON-LD/sitemap、Release 说明模板与 SEO 审计脚本已落地；v0.4.3 Release 正文已替换；审计通过 25/27 项，品牌查询 `tessera disk space` 进入 GitHub top 6。
  - 待收口（2026-12-08）：GitHub Wiki 尚未创建首帖，`docs/wiki/` 源文件未推送；GitHub 社交预览仍为旧图。以上分别依赖 Wiki 首帖与 Settings 上传，不以改 README 代替。

## 待办（按优先级）

### P2 — 发布后续（阻塞 / 暂缓）

- [ ] **安装包（MSI / DMG / DEB）**：依赖 Windows 代码签名证书、macOS 公证与 Linux 打包链，**暂缓**；当前以 Windows x64 免安装 zip + 源码构建承接。
  - 优先级复核（2026-12-01 22:48）：维持 P2。不影响源码与静态展示页交付，仅为发布形态补齐；无外部凭据与工具链时无法推进。
  - 状态复核（2026-12-01 22:48）：本环境无 `cargo` / `rustc` 可执行文件、`signtool` / `osslsigncode`、`hdiutil` / `create-dmg`、`dpkg-deb`、WiX、Docker；且未提供任何代码签名证书或 Apple Developer 公证凭据。缺少这些外部资源与工具链，无法在本地构建、签名与公证三平台安装包，也无法验证产物；因此维持原暂缓决策，不作完成标记。
  - 解除阻塞条件：① 提供可用的 Rust 1.95 工具链与三平台打包链（WiX / `hdiutil` / `dpkg-deb`）；② 提供代码签名证书与 Apple 公证账号；③ 在 CI 或具备相应工具链的机器上完成构建、签名、公证与验收。满足后再推进并更新本条状态。
  - 退出条件：产出经签名 / 公证的 MSI、DMG、DEB，上传 Release 并完成安装冒烟后，方可标记完成并迁入 [tasks-done.md](tasks-done.md)。

## 已完成

全部已完成条目与发布记录已按 SSOT 规则完整迁入 [tasks-done.md](tasks-done.md)（含 2026-12-08 代码审查与 0.4.4 发布、2026-12-06 统一版本号管理、2026-12-02 品牌资产与应用图标、构建瘦身、界面简化与工具栏收敛、GUI 卷切换与设置改进、仓库公开与 GitHub 设置优化、`0.4.3` 全量代码审查归档摘要），本清单不再重复保留。

## 已知限制

- 仓库已转为 Public，CI 使用 GitHub 托管 Runner（ubuntu / macOS / Windows），`push` 到 `main` 与 Pull Request 自动触发；不再依赖自托管 Runner 或账户 Actions 预算。
- CodeQL 默认设置仅支持 Actions 工作流扫描；Rust 源码不在 CodeQL 支持语言内，依赖漏洞由 Dependabot alerts 与 security updates 覆盖。
- 发布不可变已启用，`v*` 标签受规则集保护；发布前仍需三平台 CI 全绿。
- 版本一致性由 CI 的 `version consistency` 作业与 Release guard 保障；本地只运行轻量校验，不替代三平台构建。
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
