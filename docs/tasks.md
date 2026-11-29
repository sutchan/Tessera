# SpaceHound 任务清单

> 唯一任务来源（SSOT）。新任务只写在这里；完成后移入 [tasks-done.md](tasks-done.md)。

## 进行中

- [ ] **CI 首轮全绿**：推送仓库后确认 ubuntu / macos / windows 三个 job 通过，再考虑发版。

## 待办

- [ ] 远端仓库创建与推送（仓库保持 Private），配置 CI 徽章。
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
