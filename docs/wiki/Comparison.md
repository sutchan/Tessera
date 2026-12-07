# Tessera 与同类工具的事实差异

本页只做可核对的产品差异，不做没有来源的性能排名。不同工具的数据来源、平台和交互目标不同，适合的场景也不同。

| 维度 | Tessera | SpaceSniffer | WizTree |
| --- | --- | --- | --- |
| 平台 | Windows、macOS、Linux | Windows | Windows |
| 技术栈 | Rust + egui | 独立桌面应用 | 独立桌面应用 |
| 数据来源 | 目录遍历，跨平台一致 | 目录遍历 | NTFS MFT（主文件表） |
| 界面 | GUI + CLI | GUI | GUI |
| 多视图 | 最多 4 个联动视图 | 单视图为主 | 单视图为主 |
| 树图 | squarified treemap | treemap | treemap |
| 颜色标签规则 | 支持，最多 8 个 | 支持 | 支持 |
| HTML 报告 | 单文件、内嵌 SVG | 未作为核心导出 | 未作为核心导出 |
| JSON / CSV | 支持 | 不作为核心导出 | 不作为核心导出 |
| NTFS ADS | 支持，Windows 尽力而为 | 未在本页核实 | 未在本页核实 |
| 完全本地 | 是，无遥测/云索引 | 是 | 是 |
| 许可 | MIT | 专有 | 专有 |

## 怎么选

- 需要 Windows、macOS、Linux 用同一套交互和 CLI：选 Tessera。
- 需要把扫描结果发给同事、存档或接入脚本：选 Tessera 的 HTML/JSON/CSV。
- 只在 Windows 上追求 MFT 级枚举速度：WizTree 更合适；Tessera 不宣称比它更快。
- 习惯 SpaceSniffer 的交互、只需要 Windows：SpaceSniffer 仍然合适；Tessera 是独立实现，不是它的分支。

## 不做的比较

- 不比较没有统一基准的“扫描速度”；
- 不比较 UI 美观、学习成本等主观指标；
- 不把不同大小口径（逻辑长度 vs 磁盘分配）混在一起比较；
- 不贬低竞品，也不把竞品的功能说成 Tessera 的独有能力。

Tessera 受 SpaceSniffer 的整体交互思路启发，是独立项目；SpaceSniffer 是 Uderzo Software 的产品。
