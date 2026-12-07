# Tessera 技术架构

Tessera 是单机、只读的磁盘空间分析器。架构目标是扫描不阻塞界面、大目录保持线性、核心与前端解耦、依赖克制。

## 运行时组成

```text
tessera (GUI)
├─ src/app/       GUI 状态、扫描生命周期、设置、会话缓存
├─ src/ui/        egui 面板、树图绘制、品牌徽标、对话框
└─ tessera 核心库
   ├─ model/      arena 树、类别、聚合、路径查找、最大文件
   ├─ scanner/    并行遍历、取消、错误计数、实时预览
   ├─ treemap/    squarified 几何布局
   ├─ filter/     查询解析、匹配、过滤后权重
   ├─ tags/       颜色标签规则与色标位掩码
   ├─ cache/      TSC1 二进制快照
   ├─ export/     JSON / CSV / HTML / 终端报告
   └─ ads.rs      NTFS 备用数据流（Windows FFI）

tessera-cli
└─ 复用同一套 CLI 解析与扫描核心
```

`gui` 是默认 Cargo feature，启用 `eframe` 与 `sysinfo`；关闭后核心库与 CLI 仍可构建，只是 `tessera` 不带窗口。

## 数据模型

`Tree` 持有一个 `Vec<Node>`，`NodeId = u32` 是数组下标。每个节点记录父节点、子节点、名称、类型、类别、子树大小、自身字节、文件/目录/错误计数、ADS 字节和深度。

扫描结束后由 `Tree::finalize` 用显式栈自底向上聚合：目录大小等于自身字节加子节点大小，文件计数、错误和 ADS 同步上卷。该模型避免递归拥有的树和每文件一次全局聚合，适合几十万到百万节点；代价是节点字段较宽，聚合时会临时克隆子列表。

## 扫描流水线

1. 校验根路径，拒绝根符号链接；Unix 下读取根设备号。
2. 创建共享 arena、原子计数、取消标志和结果槽。
3. 启动命名工作线程，内部建立 rayon 线程池；扫描主体用 `catch_unwind` 包裹。
4. 一次 `read_dir` 批量追加节点，减少锁次数；符号链接只计数不跟随。
5. 兄弟目录数不少于 4 且深度不超过 8 时二分递归并行，更深的小目录顺序扫描。
6. 每个目录和遍历循环检查取消标志；权限错误累加并记录首批错误。
7. 结束后构造 `Tree`，执行 `finalize`；取消时返回部分树并标记 `cancelled`。

## 实时预览

扫描进行时从同一份共享 arena 构造浅层树：目录最多 3 层、文件最多 4 层、总节点最多 12,000。深层字节和计数折叠到最近可见祖先。预览重建节流为 260ms，扫描完成后安装完整树。

## 四视图

`App` 最多持有 4 份完整树缓存和 4 个视图。每个视图独立保存焦点、选中、历史、过滤文本、过滤权重、布局缓存和深度，但共享同一个 `Tree`。树图布局缓存以 `generation/focus/depth/area/filter` 为 key；悬停和选中只重绘，不重排。

## 导出

| 格式 | 行为 |
| --- | --- |
| JSON | 流式写整棵树，支持 `--depth` 与 `--min-size` |
| CSV | 一行一个文件，最大优先，支持 `--csv-limit`；对公式注入字符转义 |
| HTML | 单文件、内嵌 CSS 与 SVG，默认深度 3、最多 3,500 个矩形；无外链、无脚本 |
| 快照 | `TSC1` 二进制，跨进程恢复；读取时校验头部、根唯一性和节点上限 |

GUI 的 HTML 导出应用当前完整过滤，JSON 只继承大小下限，CSV 导出完整树；三份报告口径不同。

## 平台差异

- Windows：NTFS ADS 统计、资源管理器联动、`build.rs` 生成图标资源；
- macOS：`open` 打开文件管理器；
- Linux：`xdg-open`；`one-file-system` 仅 Unix 生效。

## 明确不做

删除/清理文件、数据恢复、磁盘健康检测、内容搜索、重复文件识别、云盘或网络扫描。

完整说明见仓库中的 [技术架构文档](https://github.com/sutchan/tessera-disk-analyzer/blob/main/docs/architecture.md)。
