# Tessera

**看清磁盘空间去了哪里（See where your disk space went.）**

简体中文 | [English](docs/README.en.md)

用 Rust 编写的跨平台磁盘空间探测器，灵感来自 [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/index.html)。每个文件和文件夹对应树状图中的一个矩形，面积与占用字节成正比，一眼就能看出空间去哪了。支持颜色标签、一次扫描最多四个独立视图、过滤器、HTML/JSON/CSV 导出、NTFS 备用数据流统计，全程本地运行，没有索引服务，也不上传任何数据。

![Tessera 正在扫描 C:\Windows\System32](docs/preview.png)

同一份扫描开四个视图，并用颜色标签把 DLL 标成蓝色：

![四视图与颜色标签](docs/preview-views.png)

导出的 HTML 报告：单文件、内嵌 SVG 树图与最大文件表，可直接发给别人：

![HTML 报告](docs/report.png)

## 特性

- **一次扫描，多处联动**：最多四个树图视图共用同一份扫描，各自有独立的缩放位置、过滤器与深度；详情栏、最大文件列表同样读这份内存快照。
- **颜色标签**：给过滤规则配一个颜色（`*.dll`、`type:video`、`name:cache`、`>500mb`），命中的文件直接着色，目录里有命中内容时底部出现色条。
- **可交付的 HTML 报告**：把当前树（含过滤结果）导出成单文件 HTML，内嵌 SVG 树图、图例与最大文件表，双击即可在浏览器里查看或发给别人。
- **NTFS 备用数据流**：开启后统计 `file.txt:Zone.Identifier` 这类隐藏流，摘要、详情与 JSON/CSV 都会列出额外占用（不计入文件本体大小）。
- **扫描结果缓存**：本次会话里扫过的目录可一键切回，不重复读盘；上次扫描还会存成快照，下次启动可“恢复上次扫描”秒开（会标注可能过期，随时可重扫）。
- **过滤后面积仍然诚实**：目录面积按过滤后仍命中的文件字节重新聚合，不会“虚胖”。
- **按目录并行**：目录枚举在 rayon 线程池里递归二分，按目录批量写入共享 arena，避免逐文件抢锁；40 万文件的 `C:\Windows` 实测约 146 秒、峰值 162 MB，百万级尚待压测。
- **扫描中就能看**：选定磁盘后立刻出现浅层目录方块；目录最多 3 层、文件最多 4 层、最多 12k 节点，扫描线程每 260ms 折叠刷新一次，不必等全盘扫完。
- **设置与中英文界面**：设置窗口可切换简体中文 / English、深色 / 浅色主题，调整 ADS、跳过以点开头的项目、扫描线程与启动恢复；配置保存到平台配置目录 `Tessera` 下的 `settings.txt`。
- **GUI 与 CLI 分离**：release 的 `tessera.exe` 是 Windows GUI 程序，双击不会弹出命令行窗口；`tessera-cli` 保留完整控制台输出，适合 SSH 与脚本。
- **SSH 环境可用**：`tessera-cli scan` 无窗口运行，直接输出报告与 HTML/JSON/CSV/快照。
- **对符号链接安全**：永不跟随符号链接（只计数），无权限目录记录为错误而不中断扫描。
- **可调试的稳定 ID**：工具栏、过滤器、导出/标签对话框、分屏与 HTML 报告的关键区域都有语义化 ID，便于 UI 自动化与问题定位。

## 获取

- **Windows x64 免安装包**：[Tessera 0.4.1](https://github.com/sutchan/tessera/releases/tag/v0.4.1)（解压即用，含 README、LICENSE 与 CHANGELOG）。该发布包早于实时预览、设置与 GUI/CLI 拆分，最新功能请从源码构建。
- **从源码构建**：见下节；Linux / macOS 目前以源码构建为主。
- **项目展示页**：静态单页位于 `site/`，Vercel 直接以该目录为输出，构建说明见 [`site/README.md`](site/README.md)。

## 构建

需要 Rust 1.95 或更新版本。

```bash
git clone https://github.com/sutchan/tessera.git
cd tessera
cargo build --release
```

仓库、目录与构建产物统一使用 `tessera`。

产物在 `target/release/`：

- `tessera` / `tessera.exe`：GUI 主程序；Windows release 使用 GUI 子系统，不附带控制台窗口。
- `tessera-cli` / `tessera-cli.exe`：控制台版，保留完整标准输入输出，适合脚本与 SSH。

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
tessera            # 打开 GUI，默认在用户主目录
tessera ~/Downloads
tessera D:\
tessera --views 4 ~/Pictures   # 一次扫描开四个视图
```

GUI 选项：

| 选项 | 作用 |
|------|------|
| `--shot <FILE>` | 渲染一帧存成 PNG 后退出 |
| `--views <N>` | 以 N 个视图打开（1、2、4，默认 1） |

无界面扫描（使用控制台二进制）：

```bash
tessera-cli scan /var/log --json report.json --csv files.csv --top 30
tessera-cli scan C:\ --min-size 10mb --depth 4 --threads 8
```

`tessera` 仍接受 `scan` 子命令，但作为 GUI 子系统程序不会向终端输出；自动化请使用 `tessera-cli`。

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
| `--skip-hidden` | 跳过名称以点开头的条目 |
| `--streams` | 统计 NTFS 备用数据流（Windows，逐文件多一次系统调用） |

### 界面操作

- 实时预览：从左侧磁盘卷或工具栏选定路径后立即开始扫描，树图先显示浅层目录，随后按 260ms 折叠刷新；扫描完成后切换为完整树，过滤与当前缩放位置尽量保留。
- 设置：状态栏 `设置` 打开设置窗口，可切换语言、主题，调整 ADS、跳过以点开头的项目、扫描线程（0 为自动）与启动恢复上次扫描；也可点状态栏语言按钮快速切换。
- 树图：单击选中，双击目录下钻，`Backspace`/`Esc` 返回上级，`F5` 重扫，`Ctrl+O` 选择目录。
- 多视图：工具栏 `1`/`2`/`4`（或 `Ctrl+1`/`Ctrl+2`/`Ctrl+4`）切换分屏；点击某个面板使其成为当前视图，再独立缩放、过滤。
- 颜色标签：左侧栏 `+ 添加标签`，填名称、过滤规则、选颜色。文件按标签着色，目录底部出现色条，详情栏列出标签。保存在平台配置目录的 `tags.txt`，最多 8 个。
- 面包屑：点击任意层级跳转，旁边有 `后退`/`上级`/`重新扫描`，跟随当前视图。
- 过滤框：语法见下表；`深度` 控制树图绘制层数。两者都作用于当前视图。
- 左侧栏：卷使用率、扫描摘要、文件类型图例、颜色标签。
- 右侧栏：当前目录详情、标签、ADS 统计、`定位`（在资源管理器中选中）/`打开文件夹`（打开所在目录）、内容列表、全盘最大文件。
- 拖拽：把文件夹拖进窗口即可扫描。
- 导出：工具栏 JSON/CSV/HTML，可编辑输出路径，错误就地显示。
- 缓存：左侧栏 `已缓存扫描` 列出本次会话扫过的目录，`打开` 不读盘直接切回；`恢复上次扫描` 载入上次扫描的磁盘快照（可能过期，随时 `重新扫描`）。
- ADS：Windows 下工具栏 `数据流` 勾选后，下一次扫描额外统计备用数据流，左侧摘要与详情会显示流数量与额外字节。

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

- `src/lib.rs`：核心库入口，暴露 model/scanner/treemap/filter/tags/ads/cache/shell/export/i18n/format。
- `src/model/`：扁平 arena 树（`Vec<Node>` + `u32` id）、类别映射、自底向上聚合、最大文件 Top-N、路径查找。
- `src/scanner/`：并行扫描、进度、取消、权限错误计数；`preview.rs` 负责扫描中的浅层预览。
- `src/treemap/`：squarified 布局（Bruls/Huizing/van Wijk），纯几何、可单测。
- `src/filter/`：查询解析与过滤后字节聚合。
- `src/tags/`：颜色标签规则、子树位掩码、文本文件持久化、平台配置目录。
- `src/ads.rs`：Windows `FindFirstStreamW`/`FindNextStreamW` 枚举 NTFS 备用数据流；其他平台空实现。
- `src/cache/`：`TSC1` 二进制快照读写，保留节点顺序与 ADS 字段。
- `src/export/`：流式 JSON / CSV / HTML / 终端报告，手写转义。
- `src/i18n.rs`、`src/format.rs`：中英文文案选择与大小/数量/时间格式化。
- `src/shell.rs`：按平台调起资源管理器 / Finder / xdg-open。
- `src/app/` + `src/ui/`：egui 界面、扫描生命周期、设置、多视图、树图布局缓存与绘制、对话框、CJK 字体回退。
- `src/cli/`：参数解析与无界面 `scan`；`src/bin/tessera-cli.rs` 以 Console 子系统复用同一套 CLI。

设计要点：核心库不依赖 GUI（`gui` 为默认 feature）；正式树在扫描结束后一次性聚合，扫描中的预览树只在共享 arena 上保留浅层节点并定时折叠统计；导出不复制整棵树，内存占用平稳；树图只在焦点/过滤/深度/尺寸变化时重排。

完整的模块边界、数据流、数据格式与不变量见 [docs/architecture.md](docs/architecture.md)。

## 路线图

- 安装包：MSI / DMG / DEB（需要各平台签名证书与打包链）。
- 逐目录增量重扫：目录 mtime 不能反映文件内容修改，直接复用子树会让尺寸失真；在找到可靠的校验方式前不做“假增量”，当前用快照 + 显式重扫替代。
- 导出过滤口径统一：GUI 的 JSON/CSV/HTML 目前对当前过滤器的继承程度不同，后续统一或在界面逐项标注。
- 百万节点性能门槛：补充 100 万节点、慢盘和四视图过滤的基准，避免把“设计上线性”误当成“已验证”。

## 已知限制

- 快照只代表上次扫描时的状态，载入后请按需重扫。
- 扫描中的预览树最多展开到 3 层目录 / 4 层文件，侧栏文件类型分布只统计可见节点，扫描完成后才精确。
- ADS 字节单独统计，不计入文件本体尺寸，也不参与树图面积。
- ADS 枚举遵循尽力而为：无法读取命名流的文件按 0 条流处理，不中断扫描；非 NTFS 文件系统通常没有命名流。
- **大小口径是逻辑文件长度**：压缩、稀疏、去重文件可能被高估，不等于“删除后实际释放的空间”；硬链接会被重复计入。
- 非 UTF-8 文件名在扫描时会被跳过并计入错误；根路径和导出路径使用 `to_string_lossy()`，极端路径可能显示替换字符。
- GUI 的 HTML 导出应用当前完整过滤，JSON 只继承过滤的大小下限，CSV 导出完整树；三份报告口径不完全相同。
- CLI 帮助/终端报告固定英文，HTML 报告固定中文，不随 GUI 语言切换。
- CLI 没有 Ctrl-C 优雅取消处理器，长扫描被终端中断时不会输出部分结果；把输出接到提前关闭的管道（如 `head`）也可能触发 BrokenPipe panic。GUI 的“停止”不受影响。
- CJK 字体从系统加载，不随程序打包；缺少字体时中文可能显示方框，可用 `TESSERA_FONT` 指定字体。
- 私有仓库的 GitHub Actions 受账户计费限制，当前仅手动触发；发布前必须手动跑三平台 + MSRV。
- 尚未完成屏幕阅读器/键盘全流程验收，也没有自动化 UI 交互测试；Windows 之外没有本机 GUI 冒烟。

## 文档

- [文档索引](docs/README.md)
- [可行性分析](docs/feasibility.md)
- [技术架构](docs/architecture.md)
- [功能规格](docs/functional-spec.md)
- [项目规范](docs/project-standard.md)
- [任务清单](docs/tasks.md) / [已完成任务](docs/tasks-done.md)
- [CHANGELOG](CHANGELOG.md)

## 许可证

MIT，见 [LICENSE](LICENSE)。

Tessera 是独立项目；SpaceSniffer 是 Uderzo Software 的产品，本项目仅受其整体思路启发。
