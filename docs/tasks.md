# SpaceHound 任务清单

> 唯一任务来源（SSOT）。新任务只写在这里；完成后移入 [tasks-done.md](tasks-done.md)。

## 进行中

（暂无）

## 待办

- [ ] 并发/大目录性能调优（>5 万目录时树图布局与筛选的响应）。
- [ ] 发布 Release 二进制与三平台安装包（需先定版本与产物签名策略）。
- [ ] `docs/preview.png` 随 UI 调整更新（`spacehound --shot docs/preview.png <path>`，需 `--features screenshot`）。

## 已完成（本轮）

- [x] 颜色标签：最多 8 条规则（沿用过滤语法），命中文件着色、目录底部色条、详情标签；`%APPDATA%\SpaceHound\tags.txt` 持久化，附默认标签。
- [x] 多视图：一次扫描支持 1/2/4 个树图面板，各自独立缩放、过滤、深度与选中；工具栏与 `Ctrl+1/2/4` 切换，点击面板激活。
- [x] `--views N` 命令行参数，便于分屏启动与截图。
- [x] 0.2.0 三平台 CI 全绿：run [46266524302](https://github.com/sutchan/spacehound/actions/runs/46266524302)（ubuntu / macos / windows 均 success，跑完已转回 Private）。
- [x] CI 三平台全绿（0.1.0）：run [46257017909](https://github.com/sutchan/spacehound/actions/runs/46257017909)。
- [x] CI 触发方式临时改为仅 `workflow_dispatch`，避免私有仓库计费限制产生误导性的“启动失败”记录；计费恢复后恢复 `push` / `pull_request` 触发。

## 后续功能（Phase 2）

- [ ] NTFS 备用数据流（ADS）统计。
- [ ] 扫描结果缓存与增量重扫。
- [ ] 右键调用系统文件管理器菜单。
- [ ] 导出 HTML 可视化报告。

## 已知限制

- 符号链接永不跟随，只计数（避免环与重复统计）。
- `one-file-system` 仅 Unix 生效；Windows 上按盘符自然分段。
- 权限不足的目录计入 `permission_errors`，不会中断扫描。
- 本机 Windows 构建依赖 NuGet 补的 Windows SDK 导入库（见 tasks-done）。
