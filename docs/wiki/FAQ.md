# Tessera 常见问题

## Tessera 是什么？

Tessera 是一个开源、跨平台的磁盘空间分析器和树图可视化工具。它扫描本地目录，把文件和文件夹画成按真实字节计算面积的矩形，并提供 GUI、CLI、颜色标签、过滤、快照以及 HTML/JSON/CSV 导出。

## 支持哪些平台？

Windows 10/11 x64、macOS Apple Silicon（arm64）和 Linux x64 有预编译包；其他架构可从源码构建。核心库与 CLI 不依赖 GUI，适合无界面环境。

## 会上传我的磁盘数据吗？

不会。Tessera 不包含遥测、云同步或索引服务，扫描在本机完成。导出的报告也由你自行保存和分享。

## 和 SpaceSniffer、WizTree 有什么区别？

SpaceSniffer 是 Tessera 整体交互思路的来源，Tessera 是独立的跨平台实现，提供 Rust + egui 的 GUI 与 CLI、最多四视图、颜色标签、HTML/JSON/CSV 导出和 NTFS ADS 统计。WizTree 是 Windows 上基于 MFT 的高速工具；Tessera 按目录遍历，不依赖 NTFS MFT，因此能在 Windows、macOS 和 Linux 上保持一致行为。

Tessera 不宣称比 WizTree 更快；两者使用不同的数据来源，适用场景不同。

## 为什么显示的大小和资源管理器不同？

Tessera 默认统计逻辑文件长度，不统计磁盘分配大小。压缩、稀疏、去重文件可能被高估，硬链接会被重复计入。需要精确占用时，请结合系统工具核对。

## 支持 NTFS 备用数据流（ADS）吗？

支持，但仅限 Windows，且为尽力而为：无法读取的命名流按 0 条处理，不会中断扫描。ADS 字节单独报告，不参与树图面积。

## 如何只扫描某个目录或导出报告？

```bash
tessera-cli scan /path/to/folder --html report.html --json report.json --csv files.csv
```

更多参数见 `tessera-cli scan --help`。

## 构建失败怎么办？

先确认 Rust 版本不低于 1.95，并安装对应平台的系统依赖。Linux 缺少窗口库、Windows 缺少 MSVC/SDK 是常见原因；CI 的三平台构建可作为参考。详见 [Installation](Installation)。

## Tessera 会替代系统清理工具吗？

不会。Tessera 负责“看清空间去了哪里”和“导出证据”，不自动删除文件。删除操作仍由你或系统清理工具完成；执行前请先确认文件用途。

## 可以用于商业环境吗？

可以。Tessera 使用 MIT 许可证，允许商业使用、修改和再分发；保留版权与许可声明即可。
