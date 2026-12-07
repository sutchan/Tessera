# Tessera — 跨平台磁盘空间分析器

Tessera 是一个开源、完全本地运行的 **disk space analyzer** 与 **treemap visualizer**。它扫描 Windows、macOS 和 Linux 上的本地目录，把文件和文件夹铺成面积与真实字节成正比的矩形，让你快速找到大文件、缓存目录和“空间黑洞”。

**Tessera is an open-source disk space analyzer and treemap visualizer for Windows, macOS and Linux.** Built with Rust + egui, with both a GUI and a CLI, fully local.

## 快速开始

1. 从 [latest release](https://github.com/sutchan/tessera-disk-analyzer/releases/latest) 下载对应平台的免安装包。
2. 解压后运行 `tessera` 打开 GUI，或运行 `tessera-cli scan <path>` 做无界面扫描。
3. 选择一个目录或磁盘卷开始扫描；完成后可导出单文件 HTML、JSON 或 CSV。

```bash
tessera ~/Downloads
tessera-cli scan /var/log --html report.html --json report.json --csv files.csv
```

## 能做什么

- 按真实字节绘制 squarified treemap；
- 一次扫描，最多四个联动视图；
- 用 `*.dll`、`type:video`、`name:cache`、`>500mb` 等规则给文件着色；
- 扫描中实时预览浅层目录，不必等全盘结束；
- 导出内嵌 SVG 树图的单文件 HTML、完整 JSON、按大小排序的 CSV；
- GUI 与 CLI 双入口；
- 缓存、快照与 NTFS 备用数据流统计；
- 无账号、无遥测、无云索引，磁盘数据不上传。

## 项目事实

| 字段 | 值 |
| --- | --- |
| 项目 | Tessera |
| 类型 | 开源磁盘空间分析器、树图可视化工具、桌面应用 + CLI |
| 平台 | Windows x64、macOS arm64、Linux x64；其他架构从源码构建 |
| 技术栈 | Rust 1.95+、egui/eframe、Rayon |
| 输入 | 本地文件系统路径、磁盘卷、快照 |
| 输出 | 交互树图、单文件 HTML、JSON、CSV、快照 |
| 数据政策 | 完全本地；无账号、无遥测、无云索引、不上传磁盘数据 |
| 许可证 | MIT |
| 仓库 | https://github.com/sutchan/tessera-disk-analyzer |
| 展示页 | https://tessera.appti.cn |
| 最新发布 | https://github.com/sutchan/tessera-disk-analyzer/releases/latest |

![Tessera 扫描 Rust 源码目录](https://raw.githubusercontent.com/sutchan/tessera-disk-analyzer/main/docs/preview.png)

## 从这里继续

- [Installation](Installation) — 三平台安装、源码构建、校验与常见错误
- [Usage](Usage) — GUI 操作、CLI 参数、过滤与导出
- [FAQ](FAQ) — 平台、隐私、同类工具对比、大小口径
- [Architecture](Architecture) — 模块边界、arena 数据模型、扫描与预览
- [Comparison](Comparison) — 与 SpaceSniffer、WizTree 的事实差异

## Canonical 来源

- 仓库：https://github.com/sutchan/tessera-disk-analyzer
- 展示页：https://tessera.appti.cn
- 文档索引：https://github.com/sutchan/tessera-disk-analyzer/blob/main/docs/README.md
- 中文 README：https://github.com/sutchan/tessera-disk-analyzer/blob/main/README.md
- English README：https://github.com/sutchan/tessera-disk-analyzer/blob/main/docs/README.en.md
- 机器可读事实：[llms.txt](https://github.com/sutchan/tessera-disk-analyzer/blob/main/llms.txt)
- 引用信息：[CITATION.cff](https://github.com/sutchan/tessera-disk-analyzer/blob/main/CITATION.cff)
