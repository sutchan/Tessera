# SpaceHound 任务清单

> 唯一任务来源（SSOT）。新任务只写这里；完成后移入 [tasks-done.md](tasks-done.md)。
> 最后更新：2026-11-29 21:25（Asia/Shanghai）

## 进行中

（暂无）

## 待办（按优先级）

### P0 — 本阶段交付

- [ ] **HTML 可视化报告导出**：把当前树（含过滤结果）导出为单文件 HTML，内嵌 SVG 树图、图例与悬停明细；CLI `--html`、GUI 导出对话框同步支持。
- [ ] **文件管理器联动**：在详情栏提供“在文件管理器中显示当前条目”“打开所在目录”，按平台调用 `explorer /select`、`open -R`、`xdg-open`。
- [ ] **大目录性能调优**：针对 >5 万目录的场景优化树图重绘与过滤聚合（布局结果缓存、避免每帧重复分配），并记录基准数据。

### P1 — 数据完整性

- [ ] **NTFS 备用数据流（ADS）**：Windows 下枚举文件附加流并统计大小，扫描摘要、详情与 JSON/CSV 导出可见；非 Windows 平台保持无流状态。
- [ ] **扫描缓存与增量重扫**：内存内缓存多路径扫描结果（切换卷不重扫）；持久化快照 + 目录 mtime 校验的增量重扫。

### P2 — 发布

- [ ] **发布 0.2.0 Release**：整理 Windows 二进制 zip，打 tag，走 GitHub Release；补 tag 触发的产物上传 workflow。
- [ ] **安装包（MSI / DMG / DEB）**：依赖签名证书与各平台打包链，暂缓，待发布流程稳定后再排期。

## 已知限制

- 私有仓库 Actions 受账户计费限制，当前 CI 仅手动触发；计费恢复后还原 `push` / `pull_request`。
- 符号链接永不跟随，只计数（避免环与重复统计）。
- `one-file-system` 仅 Unix 生效；Windows 上按盘符自然分段。
- 权限不足的目录计入 `permission_errors`，不会中断扫描。
- 本机 Windows 构建依赖 NuGet 补的 Windows SDK 导入库（见 tasks-done）。
