# Tessera 展示页

纯静态项目页，目录即 Vercel 的 Output Directory。没有构建依赖，不读取 `Cargo.toml`，也不编译 Rust。

页面支持右上角深浅色切换：默认跟随 `prefers-color-scheme`，手动选择写入 `localStorage` 的 `tessera-theme`。应用截图、代码块与下载面板在浅色模式下仍保持深色。

右上角还有中英文切换：中文是默认页面文案，按钮在 `EN` / `中文` 之间切换。语言选择优先读取 URL 参数 `?lang=en` 或 `?lang=zh`，其次读取 `localStorage` 的 `tessera-lang`；两者都没有时按浏览器语言决定。切换会同步 `<html lang>`、页面标题、描述、Open Graph 文案、图片 `alt`、灯箱说明与无障碍标签，技术标识、命令和代码保持原文。窄屏下导航 CTA 收成下载图标，为语言与主题按钮留出空间。

## SEO / GEO

- `index.html` 包含 canonical、`hreflang`（zh-CN / en / x-default）、Open Graph、Twitter Card 与 `SoftwareApplication` + `WebSite` JSON-LD。
- 社交分享图使用 `assets/social-preview.png`（1280×640），同时作为 Open Graph 与 Twitter 大图。
- `robots.txt` 允许抓取并声明 `sitemap.xml`；`sitemap.xml` 列出中英文入口。
- `llms.txt` 提供机器可读的项目摘要、事实表与 canonical 链接，方便生成式引擎引用。
- 页面标题、描述与 JSON-LD 同时覆盖中英文检索意图：disk space analyzer、treemap visualizer、large file finder、cross-platform。

## 本地预览

直接双击 `index.html`，或在仓库根目录启动任意静态服务器：

```bash
python -m http.server 8080
# 打开 http://localhost:8080/site/
```

## 部署

仓库根目录的 `vercel.json` 已固定：

- `framework: null`
- `buildCommand` 仅输出一行提示，跳过 `cargo build`
- `outputDirectory: site`

`.vercelignore` 把 Rust 源码、`target/` 与文档排除在上传之外，避免 Vercel 再按 Rust 项目探测并调用当前环境不支持的 rustc 1.92。

## 资源

- `assets/preview.png`：Tessera 单视图扫描截图（0.4.1 实拍）
- `assets/preview-views.png`：四视图 + DLL 颜色标签截图（0.4.1 实拍）
- `assets/report.png`：单文件 HTML 报告截图（0.4.1 实拍）
- `assets/social-preview.png`：1280×640 社交分享图，GitHub 与站点的 Open Graph / Twitter 共用
- `sitemap.xml`、`robots.txt`、`llms.txt`：搜索引擎与生成式引擎入口

截图由 `tessera --shot` 与当前 HTML 报告实拍生成；UI 大版本变化后应重新生成并覆盖。当前发布版本为 `0.4.3`，下载面板与其 SHA256 已同步；`0.4.4` 为待发布修复版本。
