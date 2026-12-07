# Wiki 源文件

本目录是 Tessera GitHub Wiki 的版本化源文件。GitHub Wiki 本身是独立 git 仓库，只有先在 Web UI 创建首个 `Home` 页面后，`tessera-disk-analyzer.wiki.git` 才会存在。

## 页面

| 文件 | Wiki 页面 | 作用 |
| --- | --- | --- |
| `Home.md` | Home | 产品定位、快速开始、项目事实、canonical 链接 |
| `Installation.md` | Installation | 三平台安装、源码构建、校验、常见错误 |
| `Usage.md` | Usage | GUI、CLI、过滤、导出、快照 |
| `FAQ.md` | FAQ | 平台、隐私、同类对比、大小口径 |
| `Architecture.md` | Architecture | 运行时组成、数据模型、扫描、预览、导出 |
| `Comparison.md` | Comparison | 与 SpaceSniffer、WizTree 的事实差异 |
| `_Sidebar.md` | 导航 | 页面与官方链接 |
| `_Footer.md` | 页脚 | 许可与独立性声明 |

## 首次发布

1. 打开 `https://github.com/sutchan/tessera-disk-analyzer/wiki`；
2. 点击 “Create the first page”，标题填 `Home`，内容可先粘贴 `Home.md`；
3. 保存后克隆 Wiki 仓库：

```bash
git clone https://github.com/sutchan/tessera-disk-analyzer.wiki.git
```

4. 将本目录的 Markdown 文件复制到 Wiki 仓库根目录；
5. 提交并推送。

Wiki 页面命名使用文件名去掉 `.md`；`Home` 是首页，`_Sidebar` 与 `_Footer` 是 GitHub Wiki 的特殊页面。

## 维护

- 修改 README 的产品事实后，同步修改 `Home.md` 的项目事实表；
- 修改安装方式后，同步修改 `Installation.md`；
- 新增或删除功能后，同步修改 `Usage.md` 与 `FAQ.md`；
- 每季度检查版本链接、Release 链接和图片是否仍有效。

规范见 [仓库 SEO / GEO](../repository-seo.md)。
