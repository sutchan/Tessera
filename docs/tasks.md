# SpaceHound 任务清单

> 唯一任务来源（SSOT）。新任务只写这里；完成后移入 [tasks-done.md](tasks-done.md)。
> 最后更新：2026-11-30 10:35（Asia/Shanghai）

## 进行中

（暂无）

## 待办（按优先级）

### P2 — 发布后续

- [ ] **安装包（MSI / DMG / DEB）**：依赖 Windows 代码签名证书、macOS 公证与 Linux 打包链，**暂缓**；当前以 Windows x64 免安装 zip + 源码构建承接。

## 已完成（本轮归档摘要）

0.3.0 的交付、验证与发布已全部完成并迁入 [tasks-done.md](tasks-done.md)。

0.4.0 代码整治（2026-11-30）已完成：修复 JSON/过滤/树图/空目录/快照/扫描线程等缺陷，拆分全部超过 200 行的源文件，补充语义化 ID、回归测试、MSRV 与发布校验，文档与版本号同步；详细记录见归档。

0.4.1 修复与发布（2026-11-30）已完成：`type:` 未知项去重、进度条误导百分比、扫描器目录克隆冗余、overlay 稳定 ID，CI 三平台 + MSRV 全绿后打 tag 并发布 Release；详细记录见归档。

- Release：[SpaceHound 0.4.1](https://github.com/sutchan/spacehound/releases/tag/v0.4.1)（tag `v0.4.1` → `d5232b2`）
- 三平台 CI + MSRV：run 46340800163 全绿
- 历史 Release：[SpaceHound 0.3.0](https://github.com/sutchan/spacehound/releases/tag/v0.3.0)

## 已知限制

- 私有仓库 Actions 受账户计费限制，当前 CI 仅手动触发；计费恢复后还原 `push` / `pull_request`。
- **不做逐目录增量重扫**：目录 mtime 不随已有文件内容修改而变化，复用子树会导致尺寸失真；使用快照或显式 Rescan 代替。
- 快照可能过期，恢复时状态栏会标注；快照只保存树数据，不保存标签与界面状态。
- ADS 字节不计入文件本体大小，也不参与树图面积。
- 符号链接永不跟随，只计数（避免环与重复统计）。
- `one-file-system` 仅 Unix 生效；Windows 上按盘符自然分段。
- 权限不足的目录计入 `permission_errors`，不会中断扫描。
- 本机 Windows 构建依赖 NuGet 补的 Windows SDK 导入库（见 tasks-done）。
