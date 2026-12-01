# SpaceHound

**嗅出被遗忘的磁盘空间（Sniff out lost disk space.）**

简体中文 | [English](docs/README.en.md)

用 Rust 编写的跨平台磁盘空间探测器，灵感来自 [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/index.html)。每个文件和文件夹对应树状图中的一个矩形，面积与占用字节成正比，一眼就能看出空间去哪了。支持颜色标签、一次扫描最多四个独立视图、过滤器、HTML/JSON/CSV 导出、NTFS 备用数据流统计，全程本地运行，没有索引服务，也不上传任何数据。

![SpaceHound 正在扫描 C:\Windows\System32](docs/preview.png)

同一份扫描开四个视图，并用颜色标签把 DLL 标成蓝色：

![四视图与颜色标签](docs/preview-views.png)

导出的 HTML 报告：单文件、内嵌 SVG 树图与最大文件表，可直接发给别人：

![HTML 报告](docs/report.png)

## 特性

- **一次扫描，多处联动**：最多四个树图视图共用同一份扫描，各自有独立的缩放位置、过滤器与深度；详情栏、最大文件列表同样读这份内存快照。
- **颜色标签**：给过滤规则配一个颜色（`*.dll`、`type:video`、`name:cache`、`>500mb`），命中的文件直接着色，目录里有命中内容时底部出现色条。
- **可交付的 HTML 报告**：把当前树（含过滤结果）导出成单文件 HTML，内嵌 SVG 树图、图例与最大文件表，双击即可在浏览器里查看或发给别人。
- **NTFS 备用数据流**：开启后统计 `file.txt:Zone.Identifier` 这类隐藏流，摘要、详情与 JSON/CSV 都会列出额外占用（不计入文件本体大小）。
- **扫描结果缓存**：本次会话里扫过的目录可一键切回，不重复读盘；上次扫描还会存成快照，下次启动可“Restore last scan”秒开（会标注可能过期，随时可重扫）。
- **过滤后面积仍然诚实**：目录面积按过滤后仍命中的文件字节重新聚合，不会“虚胖”。
- **真盘上够快**：目录枚举在 rayon 线程池里递归二分，百万级条目也不靠逐文件抢锁；树图布局与绘制分离，鼠标悬停不再重排上千个矩形。
- **扫描中就能看**：选定磁盘后立刻出现浅层目录方块；扫描线程每 260ms 折叠刷新一次，目录面积随字节增长，不必等全盘扫完。
- **设置与中英文界面**：设置窗口可切换简体中文 / English、深色 / 浅色主题，调整 ADS、跳过以点开头的项目、扫描线程与启动恢复；配置保存到平台配置目录的 `settings.txt`。
- **GUI 与 CLI 分离**：release 的 `spacehound.exe` 是 Windows GUI 程序，双击不会弹出命令行窗口；`spacehound-cli` 保留完整控制台输出，适合 SSH 与脚本。
- **SSH 环境可用**：`spacehound-cli scan` 无窗口运行，直接输出报告与 HTML/JSON/CSV/快照。
- **对符号链接安全**：永不跟随符号链接（只计数），无权限目录记录为错误而不中断扫描。
- **可调试的稳定 ID**：工具栏、过滤器、导出/标签对话框、分屏与 HTML 报告的关键区域都有语义化 ID，便于 UI 自动化与问题定位。

## 获取

- **Windows x64 免安装包**：[SpaceHound 0.4.1](https://github.com/sutchan/spacehound/releases/tag/v0.4.1)（解压即用，含 README、LICENSE 与 CHANGELOG）。该发布包早于实时预览、设置与 GUI/CLI 拆分，最新功能请从源码构建。
- **从源码构建**：见下节；Linux / macOS 目前以源码构建为主。
- **项目展示页**：静态单页位于 `site/`，Vercel 直接以该目录为输出，构建说明见 [`site/README.md`](site/README.md)。

## 构建

需要 Rust 1.95 或更新版本。

```bash
git clone https://github.com/sutchan/spacehound.git
cd spacehound
cargo build --release
```

产物在 `target/release/`：

- `spacehound` / `spacehound.exe`：GUI 主程序；Windows release 使用 GUI 子系统，不附带控制台窗口。
- `spacehound-cli` / `spacehound-cli.exe`：控制台版，保留完整标准输入输出，适合脚本与 SSH。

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

无界面扫描（使用控制台二进制）：

```bash
spacehound-cli scan /var/log --json report.json --csv files.csv --top 30
spacehound-cli scan C:\ --min-size 10mb --depth 4 --threads 8
```

`spacehound` 仍接受 `scan` 子命令，但作为 GUI 子系统程序不会向终端输出；自动化请使用 `spacehound-cli`。

| 选项 | 作用 |
|------|------|
| `--json <FILE>` | 导出完整树为 JSON |
| `--csv <FILE>` | 导出文件清单（最大优先） |
| `--html <FILE>` | 导出单文件 HTML 树图报告 |
| `--snapshot <FILE>` | 保存可直接载入的快照（二进制） |
| `--top <N>` | 终端报告展示条数（默认 20） |
| `--min-size <SIZE>` | 忽略小于阈值的条目，如 `500kb`、`10mb` |
| `--depth <N>` | 限制 JSON 树深度 |
| `--csv-limit <N>` | 只导出最大的 N 个文件 |
| `--threads <N>` | 扫描线程数（默认逻辑 CPU 数） |
| `--one-file-system` | 不跨文件系统（Unix） |
| `--skip-hidden` | 跳过点开头的隐藏条目 |
| `--streams` | 统计 NTFS 备用数据流（Windows，逐文件多一次系统调用） |

### 界面操作

- 实时预览：从左侧磁盘卷或工具栏选定路径后立即开始扫描，树图先显示浅层目录，随后按 260ms 折叠刷新；扫描完成后切换为完整树，过滤与当前缩放位置尽量保留。
- 设置：状态栏 `设置` 打开设置窗口，可切换语言、主题，调整 ADS、跳过以点开头的项目、扫描线程（0 为自动）与启动恢复上次扫描；也可点状态栏语言按钮快速切换。
- 树图：单击选中，双击目录下钻，`Backspace`/`Esc` 返回上级，`F5` 重扫，`Ctrl+O` 选择目录。
- 多视图：工具栏 `1`/`2`/`4`（或 `Ctrl+1`/`Ctrl+2`/`Ctrl+4`）切换分屏；点击某个面板使其成为当前视图，再独立缩放、过滤。
- 颜色标签：左侧栏 `+ Add tag`，填名称、过滤规则、选颜色。文件按标签着色，目录底部出现色条，详情栏列出标签。保存在平台配置目录的 `tags.txt`，最多 8 个。
- 面包屑：点击任意层级跳转，旁边有 `Back`/`Up`/`Rescan`，跟随当前视图。
- 过滤框：语法见下表；`Depth` 控制树图绘制层数。两者都作用于当前视图。
- 左侧栏：卷使用率、扫描摘要、文件类型图例、颜色标签。
- 右侧栏：当前目录详情、标签、ADS 统计、`Reveal`（在资源管理器中选中）/`Open folder`（打开所在目录）、内容列表、全盘最大文件。
- 拖拽：把文件夹拖进窗口即可扫描。
- 导出：工具栏 JSON/CSV/HTML，可编辑输出路径，错误就地显示。
- 缓存：左侧栏 `Cached scans` 列出本次会话扫过的目录，`Open` 不读盘直接切回；`Restore last scan` 载入上次扫描的磁盘快照（可能过期，随时 `Rescan`）。
- ADS：Windows 下工具栏 `ADS` 勾选后，下一次扫描额外统计备用数据流，左侧摘要与详情会显示流数量与额外字节。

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
- `ads.rs`：Windows `FindFirstStreamW`/`FindNextStreamW` 枚举 NTFS 备用数据流；其他平台空实现。
- `cache.rs`：二进制快照读写（百万节点也不用文本膨胀），保留子树顺序与 ADS 字段。
- `scanner/preview.rs`：扫描中的浅层预览树，深层文件字节折叠到最近可见目录，单次最多 12k 节点。
- `i18n.rs`：中英文文案选择；`app/settings.rs` 读写 `settings.txt`，`ui/dialogs/settings.rs` 是设置窗口。
- `shell.rs`：按平台调起资源管理器 / Finder / xdg-open。
- `export.rs`：流式 JSON / CSV / HTML / 终端报告，手写转义。
- `app.rs` + `ui/`：egui 界面、主题、树图布局缓存与绘制、多视图面板、对话框、CJK 字体回退。

设计要点：核心库不依赖 GUI（`gui` 为默认 feature）；正式树在扫描结束后一次性聚合，扫描中的预览树只在共享 arena 上保留浅层节点并定时折叠统计；导出不复制整棵树，内存占用平稳；树图只在焦点/过滤/深度/尺寸变化时重排（5 万节点合成树约 13 ms，debug 构建），悬停与选中只做绘制。

## 路线图

- 安装包：MSI / DMG / DEB（需要各平台签名证书与打包链）。
- 逐目录增量重扫：目录 mtime 不能反映文件内容修改，直接复用子树会让尺寸失真；在找到可靠的校验方式前不做“假增量”，当前用快照 + 显式重扫替代。

## 已知限制

- 快照只代表上次扫描时的状态，载入后请按需重扫。
- 扫描中的预览树最多展开到 3 层目录 / 4 层文件，侧栏文件类型分布只统计可见节点，扫描完成后才精确。
- ADS 字节单独统计，不计入文件本体尺寸，也不参与树图面积。
- ADS 枚举遵循尽力而为：无法读取命名流的文件按 0 条流处理，不中断扫描；非 NTFS 文件系统通常没有命名流。
- 私有仓库的 GitHub Actions 受账户计费限制，当前仅手动触发。

## 许可证

MIT，见 [LICENSE](LICENSE)。

SpaceHound 是独立项目；SpaceSniffer 是 Uderzo Software 的产品，本项目仅受其整体思路启发。
