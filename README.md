<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/tessera-logo-light.png">
    <img src="assets/brand/tessera-logo-dark.png" width="380" alt="Tessera">
  </picture>
</p>

**看清磁盘空间去了哪里（See where your disk space went.）**

简体中文 | [English](docs/README.en.md)

[![CI](https://github.com/sutchan/Tessera/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sutchan/Tessera/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/sutchan/Tessera?sort=semver)](https://github.com/sutchan/Tessera/releases)
[![License](https://img.shields.io/github/license/sutchan/Tessera)](https://github.com/sutchan/Tessera/blob/main/LICENSE)

用 Rust 编写的跨平台磁盘空间树图分析器，灵感来自 [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/index.html)。每个文件和文件夹对应树状图中的一个矩形，面积与真实字节成正比；支持颜色标签、最多四个联动视图、过滤、HTML/JSON/CSV 导出与 NTFS 备用数据流统计。全程本地运行，无索引服务，不上传数据。

![Tessera 正在扫描 Rust 源码目录](docs/preview.png)

## 获取

- **Windows x64 免安装包**：[Tessera 0.4.3](https://github.com/sutchan/Tessera/releases/tag/v0.4.3)，解压即用，含 GUI 与命令行两个程序。
- **其他平台或最新代码**：从源码构建。
- **项目展示页**：[tessera.appti.cn](https://tessera.appti.cn)，支持中英文切换与深浅色主题。

## 快速开始

需要 Rust 1.95 或更新版本。

```bash
git clone https://github.com/sutchan/Tessera.git
cd Tessera
cargo build --release
```

产物在 `target/release/`：

- `tessera` / `tessera.exe`：GUI 主程序，Windows 下不弹出控制台窗口。
- `tessera-cli` / `tessera-cli.exe`：控制台版，适合脚本与 SSH。

平台依赖：

- **Windows**：MSVC 工具链（Visual Studio Build Tools，含 `cvtres`）与 Windows 10/11 SDK 导入库。
- **macOS**：Xcode Command Line Tools。
- **Linux**：`libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev`。

只要核心与命令行、不要 GUI：

```bash
cargo build --release --no-default-features
```

## 主要能力

- **一次扫描，多处联动**：最多四个树图视图共用同一份扫描，各自独立缩放、过滤，详情栏与最大文件列表同步更新。
- **颜色标签**：按 `*.dll`、`type:video`、`name:cache`、`>500mb` 等规则给文件着色，目录底部显示色条。
- **可交付的 HTML 报告**：导出为单文件 HTML，内嵌 SVG 树图、图例与最大文件表，双击即可查看或转发。
- **扫描中实时预览**：选定路径后立即显示浅层目录，每 260ms 折叠刷新，不必等全盘扫完。
- **缓存与快照**：本次会话可快速切回已扫目录；上次扫描可存成快照，下次启动一键恢复，并提示可能过期。
- **GUI 与 CLI 分离**：桌面程序无控制台窗口；`tessera-cli` 保留完整输出，适合自动化与无界面环境。
- **按目录并行扫描**：Rayon 线程池批量写入共享 arena；不跟随符号链接，无权限目录记录错误但不中断。

## 使用

```bash
tessera                  # 打开 GUI，默认在用户主目录
tessera ~/Downloads
tessera --views 4 ~/Pictures   # 一次扫描开四个视图
```

无界面扫描：

```bash
tessera-cli scan /var/log --json report.json --csv files.csv
tessera-cli scan C:\ --html report.html --min-size 10mb --threads 8
```

常用选项：

| 选项 | 作用 |
|------|------|
| `--html <FILE>` | 导出单文件 HTML 树图报告 |
| `--json <FILE>` | 导出完整树为 JSON |
| `--csv <FILE>` | 导出文件清单（最大优先） |
| `--snapshot <FILE>` | 保存可直接载入的快照 |
| `--min-size <SIZE>` | 忽略小于阈值的条目，如 `500kb`、`10mb` |
| `--threads <N>` | 扫描线程数，默认逻辑 CPU 数 |
| `--streams` | 统计 NTFS 备用数据流（Windows） |

完整参数见 `tessera-cli scan --help`。

界面操作很直接：从左侧磁盘卷或工具栏选择路径即可开始扫描；左上角磁盘卷按钮单击可换卷，双击直接扫描下一个卷（双击 `Tessera` 名称同样有效）；扫描与停止合并为一个主按钮，JSON/CSV/HTML 收进 `导出 ▼` 菜单，`1`/`2`/`4` 切换视图；左侧磁盘卷以“盘符 + 卷标”紧凑展示并标出当前卷。过滤框支持大小、扩展名、类型与名称条件。右上角放大的设置按钮打开“通用 / 扫描 / 界面 / 关于”四个标签页，可切换语言与主题、调整线程、ADS、启动恢复、左右面板显示和默认缩放深度，并查看版本、仓库、发布页与本地配置路径。更细的交互说明见[功能规格](docs/functional-spec.md)。

## 已知限制

- 快照只代表上次扫描时的状态，载入后请按需重扫。
- 大小口径是逻辑文件长度：压缩、稀疏、去重文件可能被高估，硬链接会被重复计入。
- ADS 字节单独统计，不计入文件本体大小，也不参与树图面积。
- GUI 的 HTML 导出应用当前完整过滤，JSON 只继承大小下限，CSV 导出完整树。
- CLI 帮助与终端报告固定英文，HTML 报告固定中文；CJK 字体从系统加载，可用 `TESSERA_FONT` 指定。
- `tessera-cli` 未注册 Ctrl-C 优雅取消，长扫描中断按操作系统默认终止；stdout/stderr 的 BrokenPipe 已容忍，不会因管道提前关闭而 panic。

## 文档

- [文档索引](docs/README.md)
- [技术架构](docs/architecture.md)
- [功能规格](docs/functional-spec.md)
- [版本号管理](docs/versioning.md)
- [品牌资产](docs/brand.md)
- [任务清单](docs/tasks.md)
- [贡献指南](CONTRIBUTING.md)
- [安全政策](SECURITY.md)
- [CHANGELOG](CHANGELOG.md)

## 许可证

MIT，见 [LICENSE](LICENSE)。

Tessera 是独立项目；SpaceSniffer 是 Uderzo Software 的产品，本项目仅受其整体思路启发。
