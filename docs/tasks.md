# SpaceHound 任务清单

> 唯一任务来源（SSOT）。新任务只写在这里；完成后移入 [tasks-done.md](tasks-done.md)。

## 进行中

- [ ] **CI 首轮未启动**：远端已推送，但 GitHub 返回 “The job was not started because recent account payments have failed or your spending limit needs to be increased”。需在 GitHub `Billing & plans` 处理付款/额度后重跑；代码本身未在 CI 上失败。

## 待办

- [ ] CI 通过后补状态徽章（仓库仍保持 Private）。
- [ ] `docs/preview.png` 随 UI 调整更新（`spacehound --shot docs/preview.png <path>`，需 `--features screenshot`）。

## 后续功能（Phase 2）

- [ ] 颜色标签与多视图（一次扫描多视图并排）。
- [ ] NTFS 备用数据流（ADS）统计。
- [ ] 扫描结果缓存与增量重扫。
- [ ] 右键调用系统文件管理器菜单。
- [ ] 导出 HTML 可视化报告。

## 已知限制

- 符号链接永不跟随，只计数（避免环与重复统计）。
- `one-file-system` 仅 Unix 生效；Windows 上按盘符自然分段。
- 权限不足的目录计入 `permission_errors`，不会中断扫描。
- 本机 Windows 构建依赖 NuGet 补的 Windows SDK 导入库（见 tasks-done）。
