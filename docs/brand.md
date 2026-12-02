# Tessera 品牌资产

> 现行品牌基线，更新于 2026-12-02。标志、色板与文件清单以本页为准；产品行为以[功能规格](functional-spec.md)为准。

## 标志概念

Tessera 的名字来自“镶嵌瓷砖”。主标把三块不等大的圆角瓷砖拼成一个 **T**：

- **两块横砖**：蓝色与青色，构成 T 的横臂，也对应树图里并列的目录块。
- **一块竖砖**：琥珀色，构成 T 的竖笔，同时标出“真正占空间的那一块”。
- **深色底板**：只用于应用图标与头像；透明版主标不带底板，可直接叠在浅色或深色背景上。

标志没有渐变、阴影或描边特效。所有圆角与间距来自 64×64 网格，缩放时保持同一比例。

## 色板

| 名称 | 色值 | 用途 |
|------|------|------|
| Ink | `#101318` | 应用图标底板、深色背景 |
| Blue | `#4F8CFF` | 主色、深色主题强调色 |
| Teal | `#2FB3A6` | 辅助色、第二块瓷砖 |
| Amber | `#FFC24B` | 强调色、第三块瓷砖与选中态 |
| Text | `#E7EBF2` | 深色背景上的文字 |
| Muted | `#94A1B4` | 次级文字与说明 |

标准组合使用 Ink + Blue + Teal + Amber 四色；文字使用 Text/Muted，不额外增加彩色。浅色背景上的单色标使用 Ink，深色背景上的反白标使用 Text。

## 字体

- 字标：**Space Grotesk Bold**，按 `Tessera` 原拼写排布，不改成全大写或缩写。
- 界面：沿用系统 UI 字体与 CJK 回退，不把品牌字体打进应用包。
- 字体授权：SIL Open Font License 1.1，原文见 `assets/brand/fonts/OFL.txt`。

## 文件清单

| 文件 | 用途 |
|------|------|
| `assets/brand/tessera-app-icon.svg` | 带 Ink 底板的矢量应用图标，64×64 网格 |
| `assets/brand/tessera-mark.svg` | 透明底彩色主标，适合深/浅背景 |
| `assets/brand/tessera-mark-white.svg` | 透明底单色反白主标 |
| `assets/brand/tessera-mark-black.svg` | 透明底单色 Ink 主标 |
| `assets/brand/tessera-icon-1024.png` | 1024×1024 透明 PNG 母版 |
| `assets/brand/tessera-icon-{512,256,128,64,32,16}.png` | 各尺寸 PNG |
| `assets/brand/tessera.ico` | Windows 多尺寸图标（16/24/32/48/64/128/256） |
| `assets/brand/tessera-icon-64.rgba` | 窗口图标运行时 RGBA 数据，由 64 px PNG 导出 |
| `assets/brand/tessera-logo-light.png` | 深色背景横向组合，1200×400，透明底 |
| `assets/brand/tessera-logo-dark.png` | 浅色背景横向组合，1200×400，透明底 |
| `assets/brand/tessera-brand-board.png` | 1600×1200 品牌规范页 |
| `assets/brand/fonts/SpaceGrotesk.ttf` | 字标字体源文件，仅用于品牌制作 |
| `assets/brand/fonts/OFL.txt` | 字体授权原文 |
| `site/favicon.svg`、`site/favicon-32.png` | 展示页图标 |
| `site/apple-touch-icon.png` | iOS 主屏图标，180×180，不透明底 |
| `docs/social-preview.png` | GitHub 社交预览，1280×640 |

## 使用规则

1. **留白**：主标四周至少保留标志边长 1/8 的空白；不要把瓷砖贴到容器边缘。
2. **最小尺寸**：应用图标不小于 16 px；横向组合在屏幕上不小于 320 px 宽，印刷不小于 30 mm 宽。
3. **背景**：深色背景用 `tessera-logo-light.png` 或 `tessera-mark.svg`；浅色背景用 `tessera-logo-dark.png` 或 `tessera-mark-black.svg`。不要把带 Ink 底板的图标直接放在同色深背景上而不加边界。
4. **不改动**：不要旋转、拉伸、改圆角、改瓷砖比例、改颜色顺序，也不要加投影、外发光、描边或第二套字体。
5. **不替代**：应用图标用于文件/任务栏/商店；横向组合用于 README、展示页与社交图。单独用三块瓷砖时可以省去名称，但正式对外主标必须带完整 `Tessera` 名称。
6. **小尺寸**：16–32 px 只使用应用图标，不塞入字标或副标。

## 技术接入

- GUI 窗口与任务栏图标：`src/app/mod.rs` 通过 `.with_icon(...)` 读取 `tessera-icon-64.rgba`。
- 工具栏徽标：`src/ui/brand.rs` 用同一套 64×64 几何绘制 20 px 图标，宽窗口才显示，双击可切换卷。
- Windows 文件图标：`build.rs` 用纯 Rust 解析 `tessera.ico`，生成 `RT_GROUP_ICON` + `RT_ICON` 的 `.res`，再调用随 MSVC 附带的 `cvtres` 转成 COFF `.obj` 交给链接器；不依赖 `rc.exe` 或 `winresource`。
- 站点头像：`site/index.html` 引用 `favicon.svg`、`favicon-32.png` 与 `apple-touch-icon.png`。
- 社交预览：源文件为 `docs/social-preview.png`（1280×640）；GitHub 仓库设置的 Social preview 需上传此文件。

## 范围说明

本次完成了标志、色板、图标、横向组合、规范页与站点头像；**未做商标检索**，不宣称可注册。安装包、DMG 背景图与商店截图不在本次品牌资产范围内。
