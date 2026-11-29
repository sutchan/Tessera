# SpaceHound

**嗅出被遗忘的磁盘空间（Sniff out lost disk space.）**

简体中文 | [English](docs/README.en.md)

用 Rust 编写的跨平台磁盘空间探测器，灵感来自 [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/index.html)。每个文件和文件夹对应树状图中的一个矩形，面积与占用字节成正比，一眼就能看出空间去哪了。支持颜色标签、一次扫描最多四个独立视图、过滤器、JSON/CSV 导出，全程本地运行，没有索引服务，也不上传任何数据。

![SpaceHound 正在扫描 C:\Windows\System32](docs/preview.png)

同一份扫描开四个视图，并用颜色标签把 DLL 标成蓝色：

![四视图与颜色标签](docs/preview-views.png)

## 特性

- **一次扫描，多处联动**：最多四个树图视图共用同一份扫描，各自有独立的缩放位置、过滤器与深度；详情栏、最大文件列表同样读这份内存快照。
- **颜色标签**：给过滤规则配一个颜色（`*.dll`、`type:video`、`name:cache`、`>500mb`），命中的文件直接着色，目录里有命中内容时底部出现色条。
- **过滤后面积仍然诚实**：目录面积按过滤后仍命中的文件字节重新聚合，不会“虚胖”。
- **真盘上够快**：目录枚举在 rayon 线程池里递归二分，百万级条目也不靠逐文件抢锁。
- **SSH 环境可用**：`spacehound scan` 无窗口运行，直接输出报告与 JSON/CSV。
- **对符号链接安全**：永不跟随符号链接（只计数），无权限目录记录为错误而不中断扫描。

## 构建

需要 Rust 1.80 或更新版本。

```bash
git clone https://github.com/<you>/spacehound.git
cd spacehound
cargo build --release
```

产物在 `target/release/spacehound`（Windows 为 `spacehound.exe`）。

平台依赖：

| 平台 | 需要 |
|------|------|
| Windows | MSVC 工具链（Visual Studio Build Tools）以及 Windows 10/11 SDK 的导入库 |
| macOS | Xcode Command Line Tools |
| Linux | `libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev` |

只要核心与命令行、不要 GUI 依赖：

```bash
cargo build --release --no-default-features
```

## 使用

```bash
spacehound            # 打开 GUI，默认在用户主目录
spacehound ~/Downloads
spacehound D:\
spacehound --views 4 ~/Pictures   # 一次扫描开四个视图
```

GUI 选项：

| 选项 | 作用 |
|------|------|
| `--shot <FILE>` | 渲染一帧存成 PNG 后退出 |
| `--views <N>` | 以 N 个视图打开（1、2、4，默认 1） |

无界面扫描：

```bash
spacehound scan /var/log --json report.json --csv files.csv --top 30
spacehound scan C:\ --min-size 10mb --depth 4 --threads 8
```

| 选项 | 作用 |
|------|------|
| `--json <FILE>` | 导出完整树为 JSON |
| `--csv <FILE>` | 导出文件清单（最大优先） |
| `--top <N>` | 终端报告展示条数（默认 20） |
| `--min-size <SIZE>` | 忽略小于阈值的条目，如 `500kb`、`10mb` |
| `--depth <N>` | 限制 JSON 树深度 |
| `--csv-limit <N>` | 只导出最大的 N 个文件 |
| `--threads <N>` | 扫描线程数（默认逻辑 CPU 数） |
| `--one-file-system` | 不跨文件系统（Unix） |
| `--skip-hidden` | 跳过点开头的隐藏条目 |

### 界面操作

- 树图：单击选中，双击目录下钻，`Backspace`/`Esc` 返回上级，`F5` 重扫，`Ctrl+O` 选择目录。
- 多视图：工具栏 `1`/`2`/`4`（或 `Ctrl+1`/`Ctrl+2`/`Ctrl+4`）切换分屏；点击某个面板使其成为当前视图，再独立缩放、过滤。
- 颜色标签：左侧栏 `+ Add tag`，填名称、过滤规则、选颜色。文件按标签着色，目录底部出现色条，详情栏列出标签。保存在平台配置目录的 `tags.txt`，最多 8 个。
- 面包屑：点击任意层级跳转，旁边有 `Back`/`Up`/`Rescan`，跟随当前视图。
- 过滤框：语法见下表；`Depth` 控制树图绘制层数。两者都作用于当前视图。
- 左侧栏：卷使用率、扫描摘要、文件类型图例、颜色标签。
- 右侧栏：当前目录详情、标签、内容列表、全盘最大文件。
- 拖拽：把文件夹拖进窗口即可扫描。
- 导出：工具栏 JSON/CSV，可编辑输出路径，错误就地显示。

### 过滤语法

| 记法 | 含义 |
|------|------|
| `>10mb` `<1kb` `>=2mb` | 大小界限（严格/含等号） |
| `*.mp4` `ext:png,jpg` | 扩展名 |
| `type:video,audio` | 类别（`image`、`video`、`audio`、`archive`、`code`、`document`、`data`、`exe`、`other`） |
| `name:cache` | 名称子串，忽略大小写 |
| `dir` `file` | 只看目录 / 只看文件 |
| `"my documents"` | 引号短语，保留空格 |
| 其他词 | 等价于 `name:词` |

多个条件按“与”组合；目录通过其内部文件命中，目录面积等于命中字节之和。

## 架构

- `lib.rs` / `main.rs`：库入口与程序入口。
- `model.rs`：扁平 arena 树（`Vec<Node>` + `u32` id）、类别映射、自底向上聚合、最大文件 Top-N。
- `scanner.rs`：并行扫描、实时进度、取消、权限错误计数。
- `treemap.rs`：squarified 布局（Bruls/Huizing/van Wijk），纯几何、可单测。
- `filter.rs`：查询解析与过滤后字节聚合。
- `tags.rs`：颜色标签规则、子树位掩码、文本文件持久化。
- `export.rs`：流式 JSON / CSV / 终端报告，手写转义。
- `app.rs` + `ui/`：egui 界面、主题、树图绘制、多视图面板、对话框、CJK 字体回退。

设计要点：核心库不依赖 GUI（`gui` 为默认 feature）；扫描结束后一次性聚合尺寸，避免每文件全局锁；导出不复制整棵树，内存占用平稳。

## 路线图

- NTFS 备用数据流（ADS）。
- 扫描缓存与增量重扫。
- 系统右键菜单集成。
- HTML 报告导出。

## 许可证

MIT，见 [LICENSE](LICENSE)。

SpaceHound 是独立项目；SpaceSniffer 是 Uderzo Software 的产品，本项目仅受其整体思路启发。
