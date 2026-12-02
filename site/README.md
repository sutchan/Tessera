# Tessera 展示页

纯静态项目页，目录即 Vercel 的 Output Directory。没有构建依赖，不读取 `Cargo.toml`，也不编译 Rust。

页面支持右上角深浅色切换：默认跟随 `prefers-color-scheme`，手动选择写入 `localStorage` 的 `tessera-theme`。应用截图、代码块与下载面板在浅色模式下仍保持深色。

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

截图由 `tessera --shot` 与当前 HTML 报告实拍生成；UI 大版本变化后应重新生成并覆盖。当前源码为 `0.4.3`，展示页下载面板仍指向最近已发布的 `0.4.1`。
