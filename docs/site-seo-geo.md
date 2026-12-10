# 展示站 SEO / GEO 规范

> 站点：`https://tessera.appti.cn/`（Vercel，`outputDirectory: site`）
> 权威脚本：`scripts/site_seo_audit.py`；逐页基线：`docs/site-seo-baseline.json`；改造前快照：`docs/site-seo-before.json`
> 仓库级（GitHub）规范另见 [repository-seo.md](repository-seo.md)，两者不互相替代。

## 1. 目标与边界

站点是**纯静态、无构建**的四份 HTML：首页展示产品，`/guide/` 承接“怎么找大文件”的方法类检索，`/cli/` 承接“命令行怎么用”的工具类检索，404 只做兜底。SEO 负责让搜索引擎正确抓取与排序，GEO 负责让生成式引擎准确理解、愿意引用。

不追求关键词堆砌。所有页面的元数据、标题层级与结构化数据必须与**页面上真实可见的内容**一致；宁可少写一个 `FAQPage`，也不写页面上看不到的问答。

## 2. 页面清单与角色

| 页面 | URL | 角色 | 主要检索意图 |
| --- | --- | --- | --- |
| 首页 | `/` | 产品定位、能力、截图、下载 | 品牌词、品类词（磁盘空间分析器 / disk space analyzer） |
| 指南 | `/guide/` | 方法长文：定位、读图、过滤、导出、局限性 | 问题词（磁盘满了怎么办、怎么找大文件、C 盘清理） |
| CLI 参考 | `/cli/` | 参数、退出码、脚本示例 | 工具词（tessera-cli、命令行扫描磁盘、磁盘占用导出 JSON） |
| 404 | `/404.html` | 兜底与返回入口 | 无（`noindex`） |

## 3. URL 规则

- 目录式、全小写、以 `/` 结尾：`/guide/`、`/cli/`；文件名对应 `site/guide/index.html`、`site/cli/index.html`。
- 页面只有一个规范地址，**不带** `?lang=`；英文版本由同一文档渲染，通过 `hreflang` 声明替代关系。
- 锚点只用于页内跳转（`#features`、`#filter`），不做伪页面。
- 资源路径根相对（`/assets/…`），避免相对路径在子目录下失效。

## 4. 逐页元数据矩阵

| 字段 | 首页 | 指南 | CLI | 404 |
| --- | --- | --- | --- | --- |
| `<title>` 长度 | 26 字 | 29 字 | 37 字 | 20 字 |
| `description` 长度 | 97 字 | 79 字 | 130 字 | 78 字 |
| `robots` | `index,follow,max-image-preview:large,max-snippet:-1` | 同左 | 同左 | `noindex,follow` |
| `canonical` | `/` | `/guide/` | `/cli/` | 无 |
| `hreflang` | zh-CN / en(`?lang=en`) / x-default | 同左 | 同左 | 无 |
| OG 类型 | `website` | `article` | `article` | 无 |
| 结构化数据 | `SoftwareApplication` + `WebSite` | `BreadcrumbList` + `HowTo` + `FAQPage` | `BreadcrumbList` + `TechArticle` + `FAQPage` | 无 |
| 唯一 H1 | 有 | 有 | 有 | 有 |

社交预览统一使用 `https://tessera.appti.cn/assets/social-preview.png`（1280×640 PNG），四件套齐全：`og:image`、`og:image:type`、`og:image:width/height`、`og:image:alt`，以及 `twitter:card=summary_large_image`、`twitter:image`、`twitter:image:alt`。

元数据阈值（脚本强制）：title 12–70 字符且含品牌名，description 60–220 字符且不与 title 相同；同一站点内 title / description / H1 不得重复，任意两页 title 的字符 3-gram 重合度须低于 70%。

## 5. 标题层级

- 每页恰好一个 `h1`，且是文档中第一个标题。
- `h2` 为页面主分区（首页 7 个、指南 9 个、CLI 7 个）；其下用 `h3`，**不允许从 `h2` 直接跳到 `h4`**。
- 首页原先有三处 `h4` 直挂 `h2` 之下，已改为 `h3`，样式选择器同步（`.flow-node h3`、`.side-note h3`、`.b-card h3`）。
- 标题文字即导航标签：目录（TOC）与对应 `h2` 使用同一组中英文措辞，便于生成式引擎把目录条目与正文段落对齐。

## 6. 内部链接

- 首页导航与页脚都指向 `/guide/`、`/cli/`；指南与 CLI 互相链接，并各自回链首页与下载区。
- 每个可索引页面至少被两个其他页面链接（脚本检查 `link.inlinks ≥ 2`）。
- 页脚额外暴露 `/llms.txt`，给生成式引擎一条机器可读入口。
- 链接一律根相对；脚本校验每个根相对链接在 `site/` 下真实存在（`link.broken`）。

## 7. 结构化数据规范

- 只用 schema.org 官方类型，`@graph` 组织，块内为严格 JSON（脚本逐块 `json.loads`）。
- 首页 `SoftwareApplication` 保留 `offers`（价格 0）、`downloadUrl`、`codeRepository`、`license`、`screenshot`、`inLanguage`；`WebSite` 提供站点名与语言。
- 指南 `HowTo` 的五个 `step` 与页面“五分钟上手”三步 + “按面积定位”“过滤与核对”“导出报告”一一对应；`FAQPage` 的八条问答与页面 FAQ 文案同源。
- CLI `TechArticle` 声明 `dateModified`、`proficiencyLevel`、`about`；`FAQPage` 只收页面可见的五个问题。
- 404 不输出结构化数据，也不声明 canonical。

## 8. GEO：让内容可被引用

- **直接回答块**：指南开篇“先给结论”用三张卡片分别回答“C 盘满了 / 只想找大文件 / 要发给同事”，每张卡片自成一段完整答案。
- **可复制的事实表**：CLI 页用表格给出参数、默认值、退出码；指南用表格给出过滤语法与导出格式口径。表格的 `caption` 说明组合规则，避免被摘成断章。
- **边界声明**：指南单列“数字的边界”，明确逻辑长度、硬链接重复计入、ADS 单独统计、非 UTF-8 跳过。生成式引擎更愿意引用承认局限的来源。
- **术语一致**：树图面积、逻辑长度、备用数据流（ADS）、快照等术语在各页保持同一措辞，减少模型改写歧义。
- **`llms.txt`**：包含 canonical 源、逐页 page map（页面 / URL / 覆盖内容 / 语言版本）、产品事实表、直接回答与首选引用格式，并说明 `/404.html` 为 `noindex`。

## 9. 抓取与索引

- `robots.txt`：通配组 `Allow: /`；显式允许 GPTBot、OAI-SearchBot、ChatGPT-User、ClaudeBot、Claude-SearchBot、PerplexityBot、Google-Extended、Applebot-Extended、CCBot、Bingbot；声明 `Sitemap`。
- 不用 `Disallow` 屏蔽 404：`noindex` 需要被读到才生效，两者同时使用会互相抵消。
- `sitemap.xml`：只列三条规范地址，每条带完整 `xhtml:link` 三语言替代；不列 `?lang=en`、不列 404。
- **英文收录取舍**：英文与中文共用一份文档（`?lang=en`），`canonical` 指向中文规范地址，语言关系由 `hreflang` 表达。这样避免同一文档出现两份竞争规范；代价是英文不单独获得排名。若后续需要英文独立收录，迁移路径是生成 `/en/`、`/en/guide/`、`/en/cli/` 物理文件（内容同源，仅 `<html lang>`、`canonical`、`hreflang` 不同），届时同步改 sitemap 与脚本页面表。

## 10. 性能与移动端预算

| 项目 | 预算 | 当前 |
| --- | --- | --- |
| 首页 HTML | ≤ 170 KB | 见基线 JSON `pages[].bytes` |
| 指南 / CLI HTML | ≤ 100 KB | 同上 |
| 共享样式 `assets/pages.css` | ≤ 12 KB | 7.5 KB |
| 外部请求 | 0（无字体、无 CDN、无脚本依赖） | 0 |
| 图片 | 声明 `width`/`height`，避免布局位移 | 首页截图均已声明 |

断点：≤ 640 px 导航换行、目录单列；≤ 420 px 卡片单列、内边距收紧。表格改为 `display:block; overflow-x:auto`，窄屏内部滚动而不撑破页面；`pre` 独立横向滚动。`html { overflow-x: clip }` 防止装饰性渐变造成横向滚动条。

## 11. 可访问性预算

- 跳转链接（`跳到正文` / `Skip to content`）指向 `#main`，获得焦点时可见。
- 地标齐全：`header` / `nav` / `main` / `footer`；每页 `main` 唯一。
- 图片必须有 `alt`（装饰性图用空 alt），交互元素有可读标签，语言切换按钮的 `aria-label` 随语言切换更新。
- `:focus-visible` 统一描边；尊重 `prefers-reduced-motion` 与 `prefers-contrast: more`。
- 正文对比度：暗色下正文 `#e9f2ea` 对 `#080b0a`；浅色主题单独定义 `--muted`，不靠透明度。

## 12. 关键词地图与防冲突

| 主题簇 | 归属页面 | 代表词 | 禁止出现在 |
| --- | --- | --- | --- |
| 品类与品牌 | 首页 | 磁盘空间分析器、树图、treemap disk usage、disk space analyzer | 指南/CLI 的 title 与 H1 |
| 方法与排查 | 指南 | 磁盘满了、找大文件、C 盘空间、文件夹占用、disk cleanup guide | CLI 的 title 与 H1 |
| 工具与自动化 | CLI | tessera-cli、命令行、退出码、JSON 导出、headless scan | 首页 H1、指南 H1 |

规则：一个检索意图只由一个页面承担；跨页只做内链导流，不复制同义标题。脚本用 title 3-gram 重合度与 H1 唯一性兜底，人工新增页面前先查本表。

## 13. 校验机制

```bash
python scripts/site_seo_audit.py                        # 打印 JSON 报告
python scripts/site_seo_audit.py --json docs/site-seo-baseline.json --strict
python scripts/site_seo_audit.py --baseline docs/site-seo-before.json
python scripts/site_seo_audit.py --site <其他站点根目录>
```

检查项：每页字节预算、`html lang`、title/description 长度与唯一性、`robots`、`canonical`、`hreflang` 三值、OG/Twitter 图片四件套、唯一 H1 与标题不跳级、图片 alt 与尺寸、JSON-LD 可解析且含预期类型、地标与跳转链接、内部链接可达性与入链数、sitemap 与实际页面一致、robots 声明 sitemap 且放行 AI 爬虫、llms.txt 覆盖全部可索引页。

CI 由 `.github/workflows/ci.yml` 的 `site seo/geo` 作业执行 `--strict`（warning 也失败），并上传 `site-seo-report.json` 报告。

### 前后对比（可复现）

改造前快照由 `git archive HEAD site` 导出到临时目录后，用同一脚本以 `--site` 审计；两组数字来自同一套规则，可直接比较：

| 指标 | 改造前 | 改造后 |
| --- | --- | --- |
| HTML 文档 | 2（首页、404） | 4（新增 `/guide/`、`/cli/`） |
| sitemap URL | 2（含 `?lang=en`，与 canonical 冲突） | 3（规范地址 + hreflang 替代） |
| 错误 | 15 | 0 |
| 警告 | 14 | 0 |
| 首页元数据缺口 | 缺 `og:image:type`、`twitter:image:alt`；`h2→h4` 跳级；无跳转链接 | 已补齐 |
| 404 | 无描述、无 `noindex` | 独立描述 + `noindex,follow` |
| AI 爬虫声明 | 仅通配 | 10 个显式 `User-agent` 组 |
| 生成式引擎入口 | `llms.txt` 无 page map | 逐页 page map + 直接回答 + 引用规范 |

改造前明细见 `docs/site-seo-before.json`（15 error / 14 warning 逐条可查），改造后基线见 `docs/site-seo-baseline.json`（0 / 0）。

### 站外可验证项（手动，非脚本）

- Google Rich Results Test / Schema Markup Validator：分别校验 `/`、`/guide/`、`/cli/` 的结构化数据。
- Lighthouse（移动端）：Performance / Accessibility / Best Practices / SEO 四项，记录分数与 LCP。
- Search Console 与 Bing Webmaster：提交 sitemap，观察覆盖报告与查询词；GEO 侧观察 AI 引擎引用时是否采用规范 URL。
- `curl -I https://tessera.appti.cn/guide/` 确认 200、`content-type: text/html`；`curl https://tessera.appti.cn/robots.txt` 确认与仓库一致。

## 14. 新增或修改页面的流程

1. 在 `scripts/site_seo_checks.py` 的 `PAGES` 注册页面（路径、规范 URL、语言、期望 schema 类型、字节预算、H2 下限）。
2. 写页面：唯一 H1、`h2`/`h3` 不跳级、title/description 走本文件第 4 节阈值、canonical 与三条 hreflang。
3. 加结构化数据，且只描述页面可见内容。
4. 在首页或相邻页面加入内链，确保入链 ≥ 2；`/guide/`、`/cli/` 保持互链。
5. 更新 `site/sitemap.xml`（`lastmod` 改成改动日期）与 `site/llms.txt` page map。
6. 跑 `--strict`；红色项必须清零再提交。

## 15. 已知限制

- 英文没有独立 URL，靠 `hreflang` 与同文档渲染承接；见第 9 节迁移路径。
- 指南与 CLI 的英文版在 DOM 中与中文并存，H1 的纯文本同时包含两种语言；这是避免复制 93 KB i18n 字典的取舍，语义正确但不适合做逐字引用锚点。
- 脚本只做静态检查，不测真实 Core Web Vitals、不代替 Rich Results Test 与 Search Console 的人工确认。
- `sitemap.xml` 的 `lastmod` 由人工维护，脚本只校验存在性与 hreflang 完整性。
