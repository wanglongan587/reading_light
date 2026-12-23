# R21 · 阅读器引擎：epub.js / foliate-js / Readium 的 2026 状态与升级决策（第四轮增量）

> 轮次：Round 4（增量）｜专题：阅读器引擎｜检索时间：**2026-12-23**（npm registry 搜索响应 `time: 2026-12-23T00:39:29Z`；Edge Stable Windows x64 = 159.0.4402.78 @ 2026-12-21）
> 口径：只写 `04-reader-engineering.md`（R1）、`round2/R06-reader-engineering.md`（R2）、`round3/R03`（R3）**没覆盖或已过期**的事实；旧结论不重述。
> **检索限制（如实记录）**：① `web_search` 的 Exa provider 全程 HTTP 429（免费配额耗尽），`tavily` 无 key（`Tavily API key not found`），因此**本轮零「搜索发现型」证据**；② `source_check` 未使用；③ 全部结论靠**直接抓取已知权威 URL** 取得：GitHub REST API（commits / issues / pulls / releases / repo 元数据）、npm registry（packument + search API）、`edgeupdates.microsoft.com/api/products`、`sqlite.org/fts5.html`、`raw.githubusercontent.com`；④ 社区反馈类证据本轮为零（无 Reddit / HN / V2EX 回源）；⑤ `mupdf.com/licensing` 返回 404，MuPDF 许可**本轮未核**。
> 证据分级：**官方文档** ＞ **一手源码** ＞ **评测** ＞ **社区反馈** ＞ **推断**。凡「本项目建议值」显式标注。

---

## 摘要（5 条可执行）

1. **「epub.js 已死」这个说法要改口径：上游 2026 年仍有维护者亲自合入的提交，但 npm 已经 3 年 10 个月没有发版。** `epubjs` 最新版仍是 **0.3.93（2022-02-16 发布）**，packument 的 `time.modified` 停在 **2023-09-26**（0.5.0-alpha.3）；而 master 在 **2026-02-10 / 2026-03-24** 由 Fred Chasen 合入了两个社区 PR（连续滚动抖动、DefaultViewManager 内存泄漏）。**结论：锁 0.3.93 的项目永远拿不到 2026 年的修复，必须自己在 `web/src/epubjs-patches/` 里补；也别指望上游发版。**
2. **DOCTYPE 破坏性变更的修复 PR 至今仍 open，且已从 Edge 扩散到 Chrome 157。** `#1420`（2026-11-10）零评论、仍 open；PR `#1421`（+42/−0、2 文件、`mergeable_state: clean`、1 条评论、最后更新 2026-11-10 16:52）**未被合入**。issue 正文实测矩阵显示 **Chrome 157 也复现**（不只 Edge），Firefox / Safari / 旧 Chromium(libxml2) 正常。→ 微光必须自己加 prolog 规整，且要在 Chromium 159（WebView2 Evergreen 当前基线）上回归。
3. **「要不要换引擎」的答案在 2026-12 没有变化，但理由变了：不是「上游死了」，而是「上游不发版 + 分页这条路在 2026 仍是活跃缺陷面」。** 证据：Vivliostyle **v2.47.1（2026-12-04）一个版本修了约 40 个分页缺陷**（跨栏表格丢末行、多栏重复表头丢失、单元格被拆两栏、页浮与 `target-counter()` 重排、列在页断处提前结束、脚注调用与行分离……）。**推断**：既然连自研页级排版引擎都在 2026 年末密集修分页，微光应把**滚动作为稳健默认、分页作为尽力而为**，并把分页下的表格/脚注降级路径写进规格。
4. **Readium 生态非常活跃，但迭代重心不在排版。** ts-toolkit 在 2026-12-10/11 连发 5 个包（navigator **2.19.1**、navigator 2.19.0、shared 2.11.0、navigator-html-injectables 2.11.3、guided-navigation 1.7.0 **breaking**），内容集中在 **read-aloud（`@readium/speech` 0.27 的表格表头/表尾朗读、跨列跨行匹配列头）、AudioNavigator 状态机、表格语义**。→ 对微光「听书 + 表格可读」有参考价值，对「换掉分页器」没有直接收益。
5. **2026 年出现了「把排版从 CSS 拿走、交给 Rust/WASM」的新路线，但都还不能用。** npm 上出现 `@foliosmith/epub` 0.1.0-alpha.0（2026-06-25，自述「pagelet Rust/WASM engine」，月下载 **36**）与 `postext` 1.149.1（2026-12-19，MIT，月下载 **86,336**，自述 rustybuzz + Knuth-Plass + TeX 连字符 + BiDi + CJK 的 WASM 排版引擎）。**证据强度低**（仅 npm 元数据 + 包自述，未读源码/未验证），但方向与微光同栈，值得每年回看一次。

---

## 关键发现

### A. epub.js 上游（2026-12 核对）

1. **npm 上 3 年 10 个月零发布。** `epubjs` dist-tags：`latest 0.3.93`、`beta 0.3.58`、`alpha 0.5.0-alpha.3`；`time["0.3.93"] = 2022-02-16T19:42:05.748Z`，`time["0.5.0-alpha.3"] = 2023-09-26T22:21:57.244Z`，`time.modified = 2023-09-26T22:21:57.433Z`。月下载 **667,406**、直接依赖 **73** 个。**来源**：<https://registry.npmjs.org/epubjs>、<https://registry.npmjs.org/-/v1/search?text=epub-js&size=20>｜**一手（registry）**｜**高**。
2. **master 仍有维护者活动，但只合 PR、不发版。** 最近 6 次提交：2026-03-24 `Merge pull request #1414 from funway/master — fix: memory leaks in DefaultViewManager`（Fred Chasen 本人 merge，PGP verified）；2026-03-24 `Merge pull request #1417 from lulu2jinchi/fix/mobile-continuous-scroll-jitter — Fix jitter and flicker in continuous scrolled mode`；2026-02-10 `Fix jitter and flicker in continuous scrolled mode`（lulu2jinchi）；2025-10-07 `fix: memory leaks in ContinuousViewManager` / `fix: memory leaks in DefaultViewManager`（funway）；2023-05-16 之后长期静止。**来源**：<https://api.github.com/repos/futurepress/epub.js/commits?per_page=15>｜**一手源码**｜**高**。
3. **仓库体量与积压**：6964 stars / 1184 forks / **520 open issues**，`pushed_at 2026-03-24T04:19:58Z`，`updated_at 2026-12-22T09:20:22Z`。**来源**：PR #1421 的 `base.repo` 元数据｜**一手**｜**高**。
4. **DOCTYPE 缺陷与修复均未落地。** `#1420`「Sections with `<!DOCTYPE html[]>` fail to parse in Chromium (Rust XML parser): "Unexpected token: ["」：`state: open`、`comments: 0`、创建 2026-11-10T16:21:40Z、此后无更新。PR `#1421`「Parse documents whose DOCTYPE has no space before the internal subset」：`state: open`、`merged: false`、`additions: 42 / deletions: 0`、`changed_files: 2`、`mergeable_state: clean`、`comments: 1`、`updated_at 2026-11-10T16:52:26Z`。**来源**：<https://api.github.com/repos/futurepress/epub.js/issues/1420>、<https://api.github.com/repos/futurepress/epub.js/pulls/1421>｜**一手**｜**高**。
5. **复现面比 R2 报告更宽**：issue 正文写「We first saw it in Microsoft Edge. It now reproduces in **Chrome 157** too. Firefox, Safari, and older Chromium builds (libxml2) render the chapter fine.」并给出 5 行矩阵：`<!DOCTYPE html[]>` → parsererror；`<!DOCTYPE html[<!ENTITY x "y">]>` → parsererror；`<!DOCTYPE html []>` / `<!DOCTYPE html>` / 带 PUBLIC id 的形式 → ok。**结论**：只有「根名紧贴 `[`」这一种形式会挂。**来源**：同 #1420 正文｜**一手（issue 作者实测）**｜**中高**（未在本机 WebView2 159 复现）。
6. **修正 R2 的一处包名错误**：`intity` 的 npm 包名是 **`@intity/epub-js`**（不是 `@likecoin/epub-js`），最新 **0.3.103（2026-09-26）**，BSD-2-Clause，月下载仅 **2,126**、**0 个 dependents**；仓库最后提交 2026-10-25「updating deps」。它延续 epubjs 的版本号（0.3.103），README 自述大幅重构且**破坏 API 向后兼容**。**来源**：<https://registry.npmjs.org/-/v1/search?text=epub-js&size=20>、<https://api.github.com/repos/intity/epub-js/commits?per_page=3>｜**一手**｜**高**（包名与下载量）／**中**（「破坏兼容」为作者自述）。

### B. likecoin/epub.ts（0.3.93 的 TypeScript 重写分支）

7. **最新版 0.7.4，比 R2 报告的 0.7.3 新。** GitHub Release `v0.7.4` 发布于 **2026-11-13T18:12:34Z**（CHANGELOG 标题写 2026-11-14）。两条修复：① `new Book()` 现在能打开 `Uint8Array` / Node `Buffer`（构造器把非 string/Blob/ArrayBuffer 一律当 options，字节被丢弃、`book.opened` 永不 settle；改用 `ArrayBuffer.isView` 且跨 realm 成立）；② open 失败不再泄漏 unhandled rejection（`opened` / `ready` / 每个 `loaded.*` 同时 reject，消费方只 await 一两个，其余变成 unhandled；现在构造时即标记 handled）。**来源**：<https://api.github.com/repos/likecoin/epub.ts/releases?per_page=4>、<https://raw.githubusercontent.com/likecoin/epub.ts/master/CHANGELOG.md>｜**一手**｜**高**。
8. **运行时依赖只剩 jszip。** 0.4.0 起 `dependencies` 只有 `jszip ^3.10.1`（早期版本带 `localforage` 与 `@xmldom/xmldom`）；0.4.6 起额外提供 `./node` 子路径（`linkedom` 为可选 peer）。提供 UMD（`dist/epub.umd.js`，全局 `ePub`，需先加载 JSZip）。声明的浏览器下限是 **Chrome 80+ / Edge 80+ / Firefox 74+ / Safari 13.4+（ES2020）**。**来源**：npm packument（0.3.93…0.4.7 各版本 `dependencies` 字段）+ README「Supported environments」表｜**一手**｜**高**。
9. **0.7.2 的 SECURITY.md 结论对微光是直接约束（三条）**：① `allowScriptedContent: true` 会在 sandbox 已有的 `allow-same-origin` 旁再加 `allow-scripts`，HTML 规范把这一组合记为「移除 sandbox 保护」；② `allow-same-origin` **不能**去掉，因为 CFI 生成、分页与 mapping 都需要同源 DOM 访问——这是**固有取舍而非可修复缺陷**；③ `InlineView` 直接把章节 markup 赋给宿主文档的 `innerHTML`、完全没有 iframe，事件属性不受沙箱约束，**不该接触不可信书**；④ **库本身不施加 CSP**，所以「即使关掉脚本，书也能用普通标记回传（beacon home）」。**来源**：0.7.2 release body｜**一手（维护者文档）**｜**高**。
10. **竖排书的一个具体缺陷已在 epub.ts 修掉、0.3.93 未修**（0.6.10，2026-08-01）：`Contents.writingMode()` 读被样式化的元素而不是 `documentElement`；把 `writing-mode: vertical-rl` 写在 `<body>` 上的书（**calibre 的默认输出**）会被误判为横排，导致 iframe 高度被锁死、**每章剩余内容被整段跳过**。**来源**：CHANGELOG 0.6.10｜**一手**｜**中高**（描述精确到方法名与后果；未在 0.3.93 上复现）。
11. **另一条与「整章空白」直接对应的修复**（0.7.0，2026-08-05）：声明为 `application/xhtml+xml` 但扩展名是 `.htm` / `.html` 的章节改为严格解析 + 严格失败时的宽松回退，**自闭合 `<title/>` 不再让整章渲染为空白**；nav 文档按扩展名推断解析类型，格式不良的 `nav.xhtml` 不再静默产出空目录。**来源**：CHANGELOG 0.7.0｜**一手**｜**中高**。

### C. foliate-js（John Factotum）

12. **2026 年仍在低频维护，不是死项目。** MIT；1185 stars / 326 forks / **91 open issues**；默认分支是 **`main`**（不是 `master`）；`pushed_at 2026-05-01T19:24:25Z`（距本轮约 7.6 个月无新提交），`updated_at 2026-12-22T14:54:24Z`。**来源**：<https://api.github.com/repos/johnfactotum/foliate-js>｜**一手**｜**高**。
13. **2026 年提交清单（倒序）**：2026-05-01 `Use original hrefs for external links and add isExternal in fb2.js (#129)`；2026-04-10 `OPDS: support non-standard and legacy link relations (#126)`；2026-04-08 `TTS: fix error & nodes getting skipped`（作者本人，Fixes #115）；2026-04-08 `Add draw options for search matches (#122)`；2026-04-03 `Fix MOBI anchors being calculated too late (#118)`；2026-03-05 `Update PDF.js to 5.5.207`（Fixes #85）+ `Run eslint --fix`。**来源**：<https://api.github.com/repos/johnfactotum/foliate-js/commits?per_page=25>｜**一手**｜**高**。
14. **上游自陈的稳定性与接入方式（必须照抄进决策）**：「This library itself is, however, *not* stable. Expect it to break and the API to change at any time. Use it at your own risk.」以及「since there's no release yet, it is recommended that you include the library as a git submodule」。**来源**：<https://github.com/johnfactotum/foliate-js> README「Current Status」｜**官方文档**｜**高**。
15. **npm 上的 `foliate-js` 不是作者发的包。** npm `foliate-js@1.0.1`，`date: 2025-04-21T16:20:23.766Z`，publisher `shmandadi`（邮箱域名 skillsoft.com），`repository` 字段指回上游；月下载 **109,197**、8 个 dependents。上游 README 明说「no release yet」。**结论**：走 npm 会拿到 2025-04 的旧快照且供应链归属不明，**必须 submodule / vendoring**。**来源**：npm search API + 上游 README｜**一手**｜**高**（元数据）／**中**（「非官方」为推断，但 publisher 与上游作者不是同一人是直证）。
16. **paginator 与 epub.js 同策略，差异点清单（作者原话）**：同样用 CSS 多列，因此「it's slow, some CSS styles do not work as expected, and other bugs」；差异是——① 完全独立模块，可分页任意内容；② 更简单，但**目前不支持连续滚动**；③ **没有 CFI 概念**，直接操作 `Range`；④ 用**二分法**找当前可见 range，比 epub.js 更准；⑤ 内部 `#anchor` 可以是 `Range` / `Element` / `fraction`，**无论怎么 resize 视图都锚在它上面**；⑥ 支持 **>2 栏**；⑦ **支持分页/滚动切换而不重载**（作者原话：「I can't figure out how to do this in Epub.js」）。内置 `heads` / `feet`（仅分页模式，每栏一个元素，`::part(head)` / `::part(foot)`）。**来源**：README「The Paginator」｜**官方文档**｜**高**。
17. **能力面比 R1 报告宽得多（当前仓库文件清单）**：除 `epub.js` / `epubcfi.js` / `paginator.js` / `overlayer.js` / `search.js` / `progress.js` / `text-walker.js` 外，还有 `footnotes.js`、`tts.js`（返回 SSML，支持 `ssml:ph` / `ssml:alphabet`，**不支持 PLS 与 CSS Speech**）、`dict.js`（dictd + StarDict）、`quote-image.js`（生成可分享书摘图）、`opds.js`（OPDS 1.x → 2.0 转换 + OpenSearch / templated search）、`fixed-layout.js`、`mobi.js`（MOBI + KF8/AZW3）、`fb2.js`、`comic-book.js`（CBZ）、`pdf.js`（PDF.js 适配，实验）、`ui/tree.js` + `ui/menu.js`、`vendor/pdfjs`（含完整 CJK cmaps）。**来源**：仓库文件树 + README 各节｜**一手**｜**高**（文件存在）／**中**（能力成熟度未逐个验证）。
18. **搜索模块自陈极慢**：「It's based on `Intl.Collator` and `Intl.Segmenter`, to support ignoring diacritics and matching whole words only. It's extrenely slow, and you'd probably want to load results incrementally.」**来源**：README「Searching」｜**官方文档**｜**高**。
19. **安全前提比 epub.js 更硬**：README 写明脚本内容**不支持**，理由是「同源 blob: URL 下无法安全执行」+ WebKit Bug 218086 要求 iframe 带 `allow-scripts` 从而使 sandbox 失效；因此「**imperative that you use CSP to block all scripts except `'self'`**」，并加粗警告「Do NOT use this library (or any other e-book library) without CSP unless you completely trust the content」。**来源**：README「Security」｜**官方文档**｜**高**。

### D. Readium 生态

20. **ts-toolkit 在 2026-12-10/11 连发 5 个包**：`navigator/2.19.1`（2026-12-11T15:39:04Z，修 `WebAudioEngine` / `AudioNavigator` 的 `isPlaying` 卡在 `true` 导致后续 `play()` 无效、以及 pitch preservation 路径下 pause/stop 后仍开播）；`shared/2.11.0`（`GuidedNavigationObject.otherProperties` 保留未映射属性并回写序列化；新增 `getColspan` / `getRowspan`）；`navigator/2.19.0`（read-aloud 升到 `@readium/speech` 0.27：**表头行读作 "Header:"、表尾行读作 "Footer:"、跨列/跨行单元格匹配到正确列头、跨多行的行头在每行都读、表尾单元格不读列头**；`AudioNavigator` 一批状态机修复）；`navigator-html-injectables/2.11.3`；`guided-navigation/1.7.0`（**breaking**：带 `<thead>` / `<tfoot>` 的表格行改放进 `tableHead` / `tableBody` / `tableFooter` 对象）。**来源**：<https://api.github.com/repos/readium/ts-toolkit/releases?per_page=5>｜**一手**｜**高**。
21. **readium/css 是双线维护，且 v1.2.0 给了可直接抄的多栏断点数值。** `v1.2.0`（2026-11-16）：`--responsive-columns` 从 `device-width` 改为 `screen and (min-width: 50em) and (min-height: 30em) and (orientation: landscape)`（覆盖横屏平板与展开的折叠屏，不覆盖手机）；新增 `--foldable-columns`（`horizontal-viewport-segments: 2`，book posture）；**移除** `--min-device-columns` / `--max-device-columns`；`--USER__colCount` 改为在所有视口尺寸生效。另有 `v2.0.5`（2026-05-13，仅「Rename default properties」）、`v2.0.4`（2026-05-05，settings JSON 增加 `a11yNormalize`）。**来源**：<https://api.github.com/repos/readium/css/releases?per_page=3>｜**一手**｜**高**。
22. **本轮未核**：Readium 移动端工具链（kotlin-toolkit / swift-toolkit）2026 版本、`@readium/navigator` 当前对「单 iframe 桌面 WebView2」场景的实现细节。R2 报告引用的「R2 Navigator Design Dilemmas / Architecture」为历史设计讨论，**本轮未复查其时效**。

### E. Vivliostyle（分页路线的难度标尺）

23. **v2.47.1（2026-12-04）一个版本约 40 条分页缺陷修复**，全部集中在碎片化边界：跨栏拆分的表格行丢末行、表格有表头时跨栏行丢最后几行、多栏元素里重复表头不在视口内、多栏元素里表头/表尾按 row group 显示、嵌套表格的行在多栏里被拆、表格在页断后单元格剩余部分丢失、表格被整体移到下一栏时找断点（Firefox）、页浮与脚注在 `target-counter()` 重排后丢失或重复、列在页断处提前结束、**脚注调用与其所在行在分页中被分开**、页浮把锚点推过整页后丢失、多栏元素里页浮占满导致布局永不结束……另有 v2.47.0（2026-11-24）新增 `page-orientation` 描述符、混合页尺寸打印、`quotes` 在 page / page-margin 上下文、**把 publication manifest 里列出的样式表应用到 publication 文档**、CSS 书签进目录；v2.47.2（2026-12-05）修页计数器重置跨文档。**来源**：<https://api.github.com/repos/vivliostyle/vivliostyle.js/releases?per_page=3>｜**一手**｜**高**。
24. **推断（研究者判断，非来源直述）**：Vivliostyle 自己实现页级排版（不依赖 CSS 多栏），仍在 2026 年末以「一版 40 条」的速率修表格/脚注/页浮的分页问题，说明**「分页 + 复杂盒模型」在浏览器里是结构性难题**；微光用 CSS 多栏做分页，缺陷面只会更大。因此把「分页下遇到表格/脚注/大图时降级为滚动或独立视图」写成规格，比继续叠补丁更划算。

### F. 全文搜索与索引（SQLite FTS5）

25. **FTS5 官方文档仍只有 4 个内置分词器，且全文零 CJK 条目。** `unicode61`（默认，基于 Unicode 6.1；`remove_diacritics` 0/1/2、`categories`、`tokenchars`、`separators`）、`ascii`、`porter`（包装器，仅面向英文）、`trigram`（把每 3 个连续字符当一个 token，支持任意子串匹配；选项 `case_sensitive`、`remove_diacritics`）。我按 `CJK`、`Chinese` 在整页 164,613 字符里检索**零命中**。**来源**：<https://www.sqlite.org/fts5.html>（§4.3 Tokenizers、§4.3.1–4.3.4）｜**官方文档**｜**高**。
26. **推论**：中文书在 FTS5 上只有两条路——① `trigram`（**查询串 < 3 字符不会命中**，两字词如「微光」「治愈」直接漏）；② 自己写自定义分词器（`fts5.h` 暴露了 tokenizer API，可与 rusqlite 的 `bundled` 一起编译）。**本项目现状**：`crates/core/Cargo.toml` 用 `rusqlite = { version = "0.43", features = ["bundled"] }`，FTS5 随 amalgamation 默认启用；**bundled 的具体 SQLite 版本本轮未核（待核实）**。
27. **与现有实现的差距（精确）**：`web/src/reader.ts` 的 `searchBook()`（约 **3017 行**）在 **WebView 内**做全书搜索——`query.trim().slice(0,100)` → 遍历 `book.spine.spineItems` → 每章 `section.load()`（10 s 超时，失败 `continue`）→ `textNodes()` 用 `TreeWalker` 拼出全文 → `toLocaleLowerCase()` 后 `indexOf` 线性扫描 → `rangeAtOffsets()` 造 Range → `section.cfiFromRange()` 得到 CFI → **硬上限 `results.length >= 80` 就 break**（约 **3050 行**）→ 非当前章 `section.unload()`。**结论：全书搜索 100% 在 WebView 里、线性、封顶 80 条、无索引**（一手源码，置信度高）。

### G. WebView2 / Edge 版本基线（2026-12-23）

28. **Edge Stable（Windows x64）= 159.0.4402.78，发布 2026-12-21T17:48:00**（含 `CVE-2027-1080`、`CVE-2027-1082`，Severity Important）；Windows arm64/x86 同版本同时间。Linux x64 与 macOS universal = 159.0.4402.72（2026-12-18）。Beta Windows = 160.0.4443.35（2026-12-22），Dev Windows = 161.0.4465.0（2026-12-16），Canary Windows = 162.0.4481.0（2026-12-22）。**来源**：<https://edgeupdates.microsoft.com/api/products>｜**官方 API**｜**高**。**推断**：WebView2 Evergreen ≈ Chromium 159；R3 记录的 `159.0.4402.55（2026-12-15）` 已过期。
29. **项目侧实测（比 R2 的推断更强）**：`web/src/reader.ts` 注释（约 **122–136 行**）写明「**Chromium 159 does not animate `::highlight()`（no animation object is created for it）**，and animating an inherited custom property on `<html>` recalculated the whole chapter document on every frame（**210 style recalcs per pulse, measured**）」，因此定位脉冲改成 4 个离散 alpha 台阶（`PULSE_STEP_ALPHAS=[0.8,0.6,0.4,0.2]`，`PULSE_FADE_MS=1500`，前 87% 保持满墨）。**来源**：本仓库只读核对｜**一手源码 + 项目实测**｜**高**（对本机 Chromium 159 成立；未在其他版本复核）。

### H. 2026 新 entrant（证据强度低，仅 npm 元数据 + 包自述）

30. **`@foliosmith/epub` 0.1.0-alpha.0（2026-06-25）**：自述「foliosmith's EPUB JS library: in-browser EPUB parsing, rendering & pagination, powered by the **pagelet Rust/WASM engine**」，月下载 **36**、0 dependents，仓库/许可字段在搜索结果中缺失。**来源**：npm search API｜**一手元数据 + 包自述**｜**低**（未读源码、未验证可用性；alpha）。
31. **`postext` 1.149.1（2026-12-19，MIT，月下载 86,336）** 与 **`postext-epub` 1.149.1（月下载 36,837）**：自述「A programmable typesetter for the web and print. Zero-dependency layout engine powered by a unified **Rust/WebAssembly** engine（**rustybuzz + ttf-parser** OpenType shaping、**Knuth-Plass** line breaking、TeX hyphenation、**BiDi**、**CJK**）」；`postext-epub` 自述「Browser-native EPUB 3 writer… fixed-layout books that reproduce every printed page with real text」。**来源**：npm search API｜**一手元数据 + 包自述**｜**低**（主打排版/生成，不是 EPUB 阅读器渲染器；适配成本极高）。
32. **`@file-viewer/renderer-epub` 3.4.2（2026-12-16，Apache-2.0）**：自述「Standalone EPUB, FictionBook 2 and UMD reader renderer plugin for File Viewer」，依赖只有 `pako ^2.2.0` + `@file-viewer/core 3.4.2`，`unpackedSize 611,964`，带 SLSA provenance 证明。**来源**：<https://registry.npmjs.org/@file-viewer/renderer-epub/latest>｜**一手元数据**｜**中**（元数据）／**低**（作为可复用引擎的价值：它是别人插件生态的一部分）。

### I. 许可与供应链（本轮可核部分）

33. **许可一览（可核）**：`epubjs` = BSD-2-Clause；`@likecoin/epub-ts` = BSD-2-Clause（README 明写「same as epubjs」）；`@intity/epub-js` = BSD-2-Clause；`foliate-js` = MIT（vendored：zip.js BSD-3-Clause、fflate MIT、PDF.js Apache-2.0）；`readium/css` 与 ts-toolkit 各包 = Readium 系（**本轮未逐包核 LICENSE 文件**）；`@file-viewer/renderer-epub` = Apache-2.0；`postext` = MIT。
34. **MuPDF 许可本轮未核**：`https://mupdf.com/licensing/index.html` 返回 404。**不做断言**，PDF 渲染路线（MuPDF / PDF.js / pdfium）在许可层面**待核实**。可核的 PDF.js 侧数字只有一个：foliate-js 在 2026-03-05 把 vendored PDF.js 升到 **5.5.207**（修 #85）。

---

## 可直接落地的规格

### S1【引擎决策表】（2026-12-23 快照）

| 维度 | epub.js 0.3.93（现状） | likecoin/epub.ts 0.7.4 | intity 0.3.103 | foliate-js（main @ 2026-05-01） | Readium ts-toolkit 2.19.1 | Vivliostyle 2.47.2 | WASM 新路线（foliosmith / postext） |
|---|---|---|---|---|---|---|---|
| 维护状态 | npm 停在 2022-02；master 2026-03 仍合 PR；520 open issues | 2026-11-13 发 0.7.4，节奏稳定（4–11 月共 10+ 版） | 2026-10 最后提交；月下载 2,126、0 dependents | 2026-05-01 最后提交；91 open issues；作者自陈 API 随时会变 | 2026-12-11 发 navigator 2.19.1，**最活跃** | 2026-12-05 发 2.47.2，**极活跃** | alpha / 早期，生态近零 |
| 许可 | BSD-2-Clause | BSD-2-Clause | BSD-2-Clause | MIT | Readium 系（未逐包核） | AGPL-3.0（**本轮未核，待核实**） | MIT / 未标注 |
| 分页策略 | CSS 多栏（default / continuous manager） | 同左（同一套 manager） | 重构版（未核） | CSS 多栏，独立 paginator，**支持 >2 栏、分页/滚动切换不重载**；**不支持连续滚动** | CSS 多栏（历史设计文档；现实现未核） | **自研页级排版引擎**（不依赖 CSS 多栏） | WASM 排版（Knuth-Plass 等） |
| 位置标识 | CFI（`EpubCFI`）+ `Locations` | 同左 | 同左 | **无 CFI 概念**：`{index, anchor: Range/Element/fraction}`，resize 后锚住 | Locator（href + progression + 结构锚 + quote） | EPUB CFI / 内部页引用 | 未核 |
| 批注层 | marks-pane（SVG overlay）；项目已改用 CSS Custom Highlight | 同左 | 未核 | `overlayer.js`（SVG，可返回任意 SVG 元素：波浪线、手绘）；`hitTest` 用 Range 的 client rects | 自有 | 自有 | 未核 |
| 竖排 / RTL | 已知多 issue（#888 ruby 裁切、#1093 竖排 `display(cfi)`、#1257 竖排+RTL）；**0.3.93 未修 body 上的 `writing-mode`** | 0.6.10 已修 `writingMode()` 读被样式化元素 | 未核 | 面向 WebKitGTK/Firefox/Chromium 最新版；竖排未单独核 | readium-css 有竖排/RTL 变量 | 支持（面向印刷级 CSS） | postext 自述含 BiDi / CJK / vertical-text |
| 脚注 / 表格 | 无专门模块 | 无专门模块 | 未核 | **有 `footnotes.js`**；表格靠 paginator 通用处理 | guided-navigation 1.7.0 有表格扩展（colspan/rowspan、thead/tfoot） | 2026-12 仍在密集修表格/脚注分页 | 未核 |
| 全文搜索 | 无（项目自建线性扫描） | 无 | 无 | `search.js`（Intl.Collator/Segmenter，**自陈极慢**） | 无（靠宿主） | 无 | 无 |
| TTS | 无 | 无 | 无 | **`tts.js` 返回 SSML**（支持 `ssml:ph` / `ssml:alphabet`） | **`@readium/speech` 0.27**，表格语义朗读最成熟 | 无 | 无 |
| 大书性能 | `locations.generate()` 需遍历全 spine；`pause` 默认 100 ms/章 | 自测 `generate(1000)`：War and Peace 42,903 ms → 158.9 ms（作者自测，M4 Pro/headless Chrome 146） | 未核 | 不要求整书入内存；图片按需；MOBI 按 `<mbp:pagebreak>` 拆节 | 未核 | 未核 | 未核 |
| 安全前提 | 沙箱 iframe；`allowScriptedContent:true` 会去沙箱；**库不施加 CSP** | 同左，SECURITY.md 写明三条尖锐边界 | 未核 | **必须用 CSP 只放行 `'self'` 脚本**（同源 blob + WebKit 218086） | 未核 | 未核 | 未核 |
| 迁移到本项目的成本 | —（现状） | **小**（同名 API、UMD、单一依赖 jszip）；但要过 2 周并行验证 | 中（破坏 API，生态小） | **大**（无 CFI、无连续滚动、需重写 reader.ts 的 3,900+ 行里与 Rendition/Manager 耦合的部分） | 大（面向移动端 webview 架构） | 极大（印刷级引擎 + AGPL 待核） | 极大（alpha） |
| **本轮结论** | **保留**，按条打补丁 | **作为补丁来源**（不整体替换） | **不采用** | **唯一值得做 spike 的替代渲染层** | 只借 `readium-css` 的断点数值与 `@readium/speech` 的表格朗读规则 | 只作为「分页难度」的标尺 | 每年回看一次 |

### S2【不改引擎能做的 10 项改进】（全部落在现有文件，不动 `bridge.rs`）

| # | 改进 | 落在哪 | 关键数字 / 做法 | 依据 |
|---|---|---|---|---|
| 1 | **移植上游 master 的两个未发版修复** | 新建 `web/src/epubjs-patches/` | ① `DefaultViewManager` 内存泄漏（PR #1414，2026-03-24 合入）：unload 监听改具名函数、`removeEventListeners()` 清 unload、`Stage.destroy()` 修 orientationchange 拼写；② 连续滚动抖动/闪烁（PR #1417，2026-02-10） | 发现 2；npm 永不发布 → 只能本地补 |
| 2 | **DOCTYPE prolog 规整** | 同上（`parse()` 前）或 Rust 导入阶段 | `markup.replace(/(<!DOCTYPE\s+[^\s\[>]+)\[/, '$1 [')`，**只动 prolog 里第一个 DOCTYPE**，CDATA / 注释内同名文本不动 | 发现 4、5；PR #1421 仍 open |
| 3 | **中文段内定位** | 同上（`Mapping.splitTextNodeIntoRanges`） | 无空格脚本按**字符**切分（UTF-16 code unit，astral 进 2），切分点对齐到前导空白之后，修「多词节点丢第二个词」 | epub.ts 0.6.5；现状会让页首 CFI 落段首、听书锚点错 |
| 4 | **主题重注册守卫** | 同上（`Themes` / `Contents`） | `_injected` 是 `string[]` 却被当 map 读，守卫塌成 `name === "default"`；`addStylesheetRules()` 同 key 应覆盖而非追加；url 主题重注册应替换 `<link>` 而非叠加 | epub.ts 0.7.1，官方明写「epubjs v0.3.93 carries the same defect」 |
| 5 | **空 / 纯图片章节至少 1 个 location** | 同上（`Locations.parse`） | 先建起始 range 再跳过空文本节点 | epub.ts 0.6.6 / futurepress #1407；否则 `Locations.total` 与其后所有百分比偏移 |
| 6 | **`writingMode()` 读被样式化的元素** | 同上（`Contents.writingMode`） | 不要只读 `documentElement`；calibre 默认把 `vertical-rl` 写在 `<body>` | epub.ts 0.6.10（发现 10） |
| 7 | **`.htm` / `.html` 扩展名但声明 `application/xhtml+xml` 的章节** | 同上（`Section.load`） | 严格解析 + 严格失败时的宽松回退；nav 文档按扩展名推断解析类型 | epub.ts 0.7.0（发现 11） |
| 8 | **全书搜索改成「Rust 粗定位 + WebView 精定位」** | `crates/core`（FTS5）+ `web/src/reader.ts:3017` | 现状：WebView 线性遍历全 spine、**硬上限 80 条**（`reader.ts:3050`）、每章 10 s 超时、逐章 load/unload。改法：Rust 侧 `CREATE VIRTUAL TABLE … USING fts5(…, tokenize='trigram')` 建章节文本索引（**注意 <3 字符查询不命中**，两字词需另建二元索引或自定义分词器），返回 `spine_index + char_range`；WebView 只对命中的章 `section.load()` 并用现有 `rangeAtOffsets()` → `cfiFromRange()` 出 CFI；取消 80 条硬上限，改为分页返回 + 「还有 N 处未显示」 | 发现 25–27 |
| 9 | **`locations.generate()` 从「一口气全量」改成「首屏够用 + 空闲补齐」** | `web/src/reader.ts:2958`（`generateLocations`） | 现状：`book.locations.pause = 8`（把 epub.js 默认 100 ms 压到 8 ms）+ `generate(1600)` + 60 s 超时。改法：先只对当前章 ±1 生成，全书在 `requestIdleCallback` 空闲期补；或参考 epub.ts 0.6.3 的 `requestIdleCallback(timeout: pause + 50)` | 发现 8（epub.ts 0.6.3）；`reader.ts:2963–2964` |
| 10 | **CSP 覆盖到章节 iframe 的显式验证** | `web/src/index.html:4` + 新增 Playwright 用例 | 现状宿主 CSP：`default-src 'none'; script-src 'self'; style-src 'self' blob: 'unsafe-inline'; img-src 'self' blob: data:; font-src 'self' blob: data:; connect-src 'self'; frame-src blob: 'self'; object-src 'none'; base-uri blob: 'self'; form-action 'none'`。**待核实**：epub.js 用 blob: URL 装章节，该文档是否继承宿主 CSP。验证用例：造一本含 `<img src="https://example.invalid/x.png">`、`<link rel=stylesheet href="https://…">`、`<form action="https://…">` 的章节，断言 Network 面板零外联请求 | 发现 9（epub.ts SECURITY.md：库不施加 CSP，书能用普通标记回传） |

### S3【若迁移的最小可行路径】（目标：foliate-js，保留 Rust 侧一切）

> 前提（硬约束，不违反）：正文仍只用一个 EPUB WebView；桥接 v1 冻结，只允许新增可选字段 / 可选变体；原生面不碰。

1. **阶段 0 · 只读 spike（1 周，零风险）**：在 `web/prototype/` 里用 **git submodule**（不是 npm，见发现 15）引入 foliate-js `main`，用 `view.js` 打开 4 本夹具：① 中文长篇（>20 章）；② calibre 输出的竖排书；③ 含跨 XHTML 脚注 + 宽表格的书；④ 含 MathML / SVG / 内嵌字体的书。量 4 项基线（冷开首屏 ms、翻页 p95、resize 后保位误差、分页⇄滚动切换是否真的不重载），与现有 epub.js 路径同机对比。**判据**：竖排书能正确分页且不裁字 → 继续；否则**终止迁移，回到 S2 补丁路线**。
2. **阶段 1 · 双引擎并行（2–4 周）**：加 `GLOW_READER_ENGINE=epubjs|foliate` 开关；**保留** `reader.ts` 的桥接、主题、九套空间、浮层、无障碍、Custom Highlight 脉冲，只替换「打开 / 渲染 / 翻页 / 定位」四件事。foliate 侧必须自带 CSP（发现 19）：`script-src 'self'`。
3. **阶段 2 · 位置标识换轨（不改桥接）**：foliate 无 CFI（发现 16）。做法：Rust 侧存 `spine_index + fraction + quote(exact/prefix/suffix)`；桥接继续发既有 `location(cfi, chapter, progress?)`，把 `cfi` 字段填成合成的稳定串（如 `foliate:12:0.3741`），并在 `§7.1` 允许的范围内**新增一个可选字段 `locator`**（缺省不传、旧宿主可忽略），按 AGENTS.md §0.2 的三个条件执行（重新生成 `web/src/bridge.generated.ts`、过 `task check:contracts`、在 DESIGN §7.1 登记）。
4. **阶段 3 · 搜索与进度彻底搬到 Rust**（与 S2 #8 同一件事，迁移后收益更大：foliate 的 `search.js` 自陈极慢，发现 18）。
5. **阶段 4 · 借 Readium 的读音规则，不换引擎**：把 `@readium/speech` 0.27 的表格朗读规则（表头行 "Header:"、表尾行 "Footer:"、跨列/跨行匹配列头、跨多行的行头每行都读、表尾单元格不读列头）抄成微光听书的表格朗读规范——**只抄规则，不引依赖**。
6. **回退条件（任一命中即回退）**：① 竖排 / RTL 夹具裁字；② 分页⇄滚动切换实测需要重载（与 README 承诺不符）；③ 4 项基线任一比 epub.js 差 >20%；④ 91 个 open issues 中出现与本项目夹具相关的未修 blocker。

---

## 落地候选 Top 5

| # | 名称 | 一句话 | 落在哪个文件 / 页面 | 成本 | 风险 | 是否需要修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | **「上游不发版」补丁包** | 把 master 的两个 2026 修复 + PR #1421 的 DOCTYPE 规整收进 `web/src/epubjs-patches/`，每个补丁配一条私有字段契约测试 | 新建 `web/src/epubjs-patches/`（+ `web/tests/reader.lane.spec.ts`） | 小 | 低（补丁都有上游 diff 可对照；DOCTYPE 规整必须只动 prolog） | 否 | **强**（GitHub API 直证：提交、PR 状态、issue 实测矩阵） |
| 2 | **Rust 侧全文索引** | 用 FTS5（trigram 或自建二元）建章节文本索引，WebView 只对命中章出 CFI，取消 80 条硬上限 | `crates/core`（新表 + 导入期建索引）、`web/src/reader.ts:3017–3060` | 中 | 中（trigram 对两字词失效；索引与书版本要绑 `content_hash`） | 否（搜索入口与 UI 不变） | **强**（sqlite.org 官方文档 + 现有源码行号） |
| 3 | **CJK 定位三件套** | 按字符切分 range、每章至少 1 个 location、`writingMode()` 读被样式化元素 | `web/src/epubjs-patches/` | 小 | 低—中（需中文 + calibre 竖排夹具回归） | 否 | **中强**（epub.ts CHANGELOG 逐条描述；未在本项目 0.3.93 复现） |
| 4 | **分页降级规格** | 分页下遇到宽表格 / 跨 XHTML 脚注 / 超高图时，降级为「独立滚动视图」或「切到滚动模式」，并把这条写进规格 | `DESIGN.md §3.2`（书页）+ `web/src/reader.ts` 的分页分支 | 中 | 中（降级会打断翻页节奏；必须零新增常驻控件） | **需要**：在 §3.2 增补「分页降级路径」小节（现状 DESIGN 只写滚动/分页两态，没有降级语义） | **中**（Vivliostyle v2.47.1 的 40 条修复是间接证据；「微光应降级」是研究者推断） |
| 5 | **CSP 覆盖验证用例** | 用一本「恶意标记」夹具证明章节 iframe 无法外联，把 CSP 从「宿主有」升级为「章节也有」的可验收事实 | `web/src/index.html:4` + 新增 Playwright 用例 | 小 | 低（若 blob: 文档不继承宿主 CSP，则需在章节文档内注入 `<meta http-equiv>`，成本升为中） | 否 | **中**（epub.ts SECURITY.md 为直证；blob: 继承 CSP 为规范推断，**待实测**） |

---

## 与现有实现的差距

> 「现状」列均为本轮**只读核对**所得（`web/package.json`、`web/src/index.html` 前 60 行、`web/src/reader.ts` 的 120–280 / 700–850 / 2945–3220 三段）；未读到的部分标「待核」。

| # | 现状（文件 / 行） | 本轮证据指向 | 差距与动作 |
|---|---|---|---|
| 1 | `web/package.json`：`"epubjs": "0.3.93"`（精确锁定） | npm 3 年 10 个月零发布；master 2026-02/03 有两个修复未发版 | 锁版本是对的，但**必须自带补丁目录**，否则永远停在 2022-02 的代码 → S2 #1 |
| 2 | 未见 `web/src/epubjs-patches/`（本轮未在仓库中读到该路径） | 上游 PR #1421 仍 open、Chromium 157/159 都会整章报错 | **待核**（请确认该目录是否已存在）；若不存在，DOCTYPE 规整是本轮最高优先级 → S2 #2 |
| 3 | `web/src/reader.ts:2958` `generateLocations()`：`book.locations.pause = 8`（2963）、`generate(1600)` + 60 s 超时（2964） | epub.ts 0.6.3 用 `requestIdleCallback(timeout: pause + 50)` 交错后台遍历 | 现状是「压缩 sleep 换首屏」，代价是 27 章书仍要遍历全 spine；改为「首屏够用 + 空闲补齐」→ S2 #9 |
| 4 | `web/src/reader.ts:3017` `searchBook()`：WebView 线性遍历、**80 条硬上限**（3050）、每章 10 s 超时、逐章 `load`/`unload` | FTS5 无 CJK 分词器（发现 25）；foliate 自陈搜索极慢（发现 18） | 全书搜索**完全在 WebView、线性、无索引、封顶 80** → S2 #8（Rust 粗定位 + WebView 精定位） |
| 5 | `web/src/reader.ts:122–136`：脉冲用 CSS Custom Highlight，注释记录「Chromium 159 不给 `::highlight()` 建动画对象」「动继承型自定义属性 → 一次脉冲 210 次 style recalc（实测）」 | R2 只把这层当「可迁移项」，未给出动效限制的实测 | 现状**已领先**；但要在 DESIGN §4.1 写死「`::highlight()` 不可做连续动效，只能离散台阶」，避免后续 agent 再试动画 |
| 6 | `web/src/index.html:4`：宿主 CSP 完整（`default-src 'none'` / `connect-src 'self'` / `frame-src blob: 'self'`） | epub.ts SECURITY.md：库不施加 CSP，书能用普通标记回传；foliate README：必须用 CSP 只放行 `'self'` | 宿主已达标；**待核**：blob: 章节文档是否继承该 CSP → S2 #10 |
| 7 | `web/src/reader.ts` `applyInPlaceViewLayout()`（约 3060 行）：分页/滚动切换靠原地改 manager 的 `flow` / `axis` / `stage` / `viewSettings`，并只保留 activeView、移除其余 view | foliate README 声称「支持分页/滚动切换不重载，epub.js 做不到」 | 微光用**自建原地重排**绕开了 epub.js 的限制（与 R1/R2 的「原地重排 + 底部 spacer」一致）→ 这条**削弱了迁移 foliate 的核心收益之一**（发现 16 的第 ⑦ 点） |
| 8 | `web/src/reader.ts` 用 `rendition.settings.manager = 'default' | 'continuous'` + `patchViewManager(manager)`（约 3195 行） | 上游 `DefaultViewManager` / `ContinuousViewManager` 的 2026 内存泄漏修复未发版 | 现状依赖对私有字段的补丁 → 更需要 S2 #1 的契约测试兜底 |
| 9 | 未见竖排 / RTL 专门路径（本轮读到的三段代码里没有 `writing-mode` 处理） | epub.ts 0.6.10：calibre 默认 `vertical-rl` 写在 `<body>`，旧逻辑会锁死 iframe 高度并跳过每章剩余内容 | **待核**（请在 `reader.ts` 搜 `writingMode`）；若未处理，calibre 竖排书会整章丢内容 → S2 #6 |
| 10 | 未见 EPUB `noteref` / 跨 XHTML 脚注路径；`#footnote-card` 走的是 112 条离线词典（`OFFLINE_DICT`） | foliate 有 `footnotes.js`；Thorium 支持跨 XHTML 弹层（R1 已记） | 「纸边注脚」是词典而非 EPUB 脚注；分页下跨章脚注无降级路径 → Top 5 #4 |
| 11 | `crates/core/Cargo.toml`：`rusqlite = { version = "0.43", features = ["bundled"] }` | FTS5 随 amalgamation 默认启用；无 CJK 分词器 | 索引层可用；**待核**：bundled 的 SQLite 具体版本、`tokenize='trigram'` 是否可用 |
| 12 | 未见 MuPDF / PDF.js 依赖（`crates/core` 依赖表里只有 `zip` / `flate2` / `roxmltree` / `html5ever` / `ttf-parser` 等） | PDF 走 Rust 文本抽取（R1 已记 Type0 / ToUnicode CMap） | PDF **只做文本抽取、不渲染版式**；若要版式，需引入 PDF.js（foliate 已 vendored 5.5.207）或 MuPDF（许可**待核**） |

---

## 矛盾与缺口

**矛盾 / 分歧**

1. **「epub.js 是否已死」**：R2 报告据 issue 列表与 Jellyfin 讨论判「事实停更、无维护者回应」；本轮据 commits API 发现 **2026-02-10 与 2026-03-24 有两次维护者亲自 merge**。两者并不真矛盾——**issue 侧零回应、commit 侧低频合入、npm 侧完全停发**。本轮口径：**上游可用但不可依赖**。
2. **intity 的定位**：R2 记 npm 包名为 `@likecoin/epub-js`；本轮 npm registry 直证包名是 **`@intity/epub-js` 0.3.103**。R2 的包名有误（本轮更正）。Jellyfin 社区称其「almost a drop-in」，而作者自述「大幅重构并破坏 API 向后兼容」——本轮仍采信作者自述 + 2,126 月下载的冷清生态，**不推荐**。
3. **Custom Highlight 的动效能力**：R2 把 Custom Highlight 列为「重排后无需重算几何」的推荐层；本轮项目实测发现 **Chromium 159 不为 `::highlight()` 创建动画对象**、动继承型自定义属性会触发整章 style recalc（210 次/脉冲）。结论不冲突但要补一条硬约束：**Custom Highlight 只能做静态/离散台阶，不能做连续动效**。
4. **分页 vs 滚动谁该是默认**：foliate 作者说 paginator 与 epub.js 同为 CSS 多列、同样慢且有 bug，但仍在 README 里把分页当主路径；Vivliostyle 用自研引擎仍在 2026-12 修 40 条分页缺陷。本报告的取舍（**滚动为稳健默认、分页为尽力而为 + 降级**）是**研究者推断**，不是任何来源的直述。

**缺口（本轮未取到证据）**

- **待核（本仓库）**：是否存在 `web/src/epubjs-patches/`；`reader.ts` 是否处理 `writing-mode` / `vertical-rl`；blob: 章节文档是否继承宿主 CSP；`rusqlite 0.43 bundled` 的 SQLite 具体版本与 `trigram` 可用性；`reader.ts` 未读到的约 3,000 行里是否已有 Custom Highlight 批注层（本轮只确认脉冲用 `::highlight()`）。
- **未核（外部）**：MuPDF 许可（`mupdf.com/licensing` 404）；Vivliostyle 许可（AGPL 说法本轮未核）；Readium 各包 LICENSE；Calibre 2026 viewer 状态（本轮未检索）；foliate-js 91 个 open issues 的内容；Readium 移动端工具链（kotlin / swift toolkit）2026 版本；`@readium/navigator` 对桌面单 iframe 场景的实现细节。
- **未复现**：本轮未在本机 WebView2 159 上复现 DOCTYPE 缺陷、未跑任何性能基线、未做真机走查；所有「epub.ts 补丁有效」的说法均来自其 CHANGELOG 描述，**未在 0.3.93 上逐条验证**。
- **零社区证据**：Exa 429 + Tavily 无 key，本轮**没有任何社区反馈类来源**（Reddit / HN / V2EX / App Store 评论均未回源）。
- **`source_check` 未使用**：所有决策关键结论（版本号、日期、许可、PR 状态、下载量）均已直接抓取原始页面 / API 逐条核对。

---

## 来源清单

**保留（官方文档 / 一手源码 / 官方 API）**

- [npm registry · epubjs packument](https://registry.npmjs.org/epubjs) — `latest 0.3.93`、`time["0.3.93"]=2022-02-16`、`time.modified=2023-09-26`、BSD-2-Clause。
- [npm registry · search `epub-js`（2026-12-23）](https://registry.npmjs.org/-/v1/search?text=epub-js&size=20) — 各包版本 / 发布日期 / 月下载 / dependents / 许可；`@intity/epub-js 0.3.103`、`foliate-js 1.0.1`（publisher `shmandadi`）、`@foliosmith/epub`、`postext`、`@file-viewer/renderer-epub`、`@daisy/epub-utils`。
- [npm registry · @file-viewer/renderer-epub/latest](https://registry.npmjs.org/@file-viewer/renderer-epub/latest) — 3.4.2、Apache-2.0、依赖与体积、SLSA provenance。
- [GitHub REST · futurepress/epub.js commits](https://api.github.com/repos/futurepress/epub.js/commits?per_page=15) — 2026-02-10 / 2026-03-24 两次 merge（PR #1417 / #1414）与作者署名。
- [GitHub REST · epub.js issue #1420](https://api.github.com/repos/futurepress/epub.js/issues/1420) — 仍 open、0 评论、Chrome 157 复现、5 行 DOCTYPE 矩阵、建议的一行修复。
- [GitHub REST · epub.js PR #1421](https://api.github.com/repos/futurepress/epub.js/pulls/1421) — 仍 open、+42/−0、2 文件、`mergeable_state: clean`、1 评论；附 base repo 的 stars / forks / open issues / pushed_at。
- [GitHub REST · likecoin/epub.ts releases](https://api.github.com/repos/likecoin/epub.ts/releases?per_page=4) — v0.7.4（2026-11-13）、v0.7.3、v0.7.2（SECURITY.md 三条边界）、v0.7.1。
- [likecoin/epub.ts CHANGELOG（raw）](https://raw.githubusercontent.com/likecoin/epub.ts/master/CHANGELOG.md) — 0.7.4 → 0.6.1 全部条目（0.6.5 CJK 切分、0.6.6 空章节、0.6.10 writingMode、0.7.0 严格/宽松解析、0.6.3 requestIdleCallback）。
- [GitHub REST · intity/epub-js commits](https://api.github.com/repos/intity/epub-js/commits?per_page=3) — 0.3.103（2026-09-26）、最后提交 2026-10-25。
- [GitHub REST · johnfactotum/foliate-js 仓库元数据](https://api.github.com/repos/johnfactotum/foliate-js) — MIT、1185 stars、91 open issues、默认分支 `main`、`pushed_at 2026-05-01`。
- [GitHub REST · foliate-js commits](https://api.github.com/repos/johnfactotum/foliate-js/commits?per_page=25) — 2026 年 6 次提交清单（含 PDF.js 5.5.207）。
- [foliate-js README](https://github.com/johnfactotum/foliate-js) — 「Current Status」（not stable / git submodule）、「Security」（必须 CSP）、文件树（含 `footnotes.js` / `tts.js` / `dict.js` / `quote-image.js`）、「The Paginator」七条差异、「Searching」（extremely slow）、「Text-to-Speech」（SSML）。
- [GitHub REST · readium/ts-toolkit releases](https://api.github.com/repos/readium/ts-toolkit/releases?per_page=5) — navigator 2.19.1 / 2.19.0、shared 2.11.0、navigator-html-injectables 2.11.3、guided-navigation 1.7.0（breaking）。
- [GitHub REST · readium/css releases](https://api.github.com/repos/readium/css/releases?per_page=3) — v1.2.0（2026-11-16，响应式多栏断点与 foldable）、v2.0.5、v2.0.4。
- [GitHub REST · vivliostyle/vivliostyle.js releases](https://api.github.com/repos/vivliostyle/vivliostyle.js/releases?per_page=3) — v2.47.2 / v2.47.1（约 40 条分页修复）/ v2.47.0。
- [SQLite · FTS5 Extension](https://www.sqlite.org/fts5.html) — §4.3 四个内置分词器、trigram / unicode61 选项；全文无 CJK 条目。
- [Microsoft Edge Updates API · products](https://edgeupdates.microsoft.com/api/products) — Stable Windows x64 `159.0.4402.78`（2026-12-21T17:48）、Beta 160.0.4443.35、Dev 161.0.4465.0、Canary 162.0.4481.0。

**保留（本仓库只读核对）**

- `web/package.json` — `epubjs 0.3.93`、`jszip 3.10.1`、`overrides @xmldom/xmldom 0.9.12`。
- `web/src/index.html:1–60` — 宿主 CSP 全文、工具条 / 浮层 DOM、`#tts-bar`（仅听书时出现）。
- `web/src/reader.ts:120–280` — 脉冲常量与「Chromium 159 不动画 `::highlight()` / 210 次 style recalc」注释、锚点快照类型、状态变量。
- `web/src/reader.ts:700–850` — 选区几何与微墨条 6 个定位常量（`PILL_GAP_PX=10` / `PILL_SAFE_PX=8` / `PILL_HANDLE_PX=24` / `PILL_MAX_WIDTH_PX=520` / `PILL_MAX_WIDTH_VW=0.92`）。
- `web/src/reader.ts:2945–3220` — `captureLocation()`（2945）、`generateLocations()`（2958，`pause=8` / `generate(1600)` / 60 s）、`textNodes()` / `rangeAtOffsets()`（2978 / 2990）、`cancelPendingSearch()`（3002）、`searchBook()`（3017，80 条上限在 3050）、`applyInPlaceViewLayout()`（约 3060）、`reflow()`（约 3120）。
- `crates/core/Cargo.toml` — `rusqlite 0.43 bundled`；无 MuPDF / PDF.js / pdfium 依赖。

**拒绝 / 降级**

- `https://mupdf.com/licensing/index.html` — 本环境 404，MuPDF 许可**未核**，不作断言。
- `https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/` — 抓取结果只有页面骨架（JS 渲染），无版本条目；改用 `edgeupdates.microsoft.com` 官方 API。
- `https://raw.githubusercontent.com/MicrosoftDocs/edge-developer/main/microsoft-edge/webview2/release-notes.md` — 404（路径不存在）。
- `https://github.com/johnfactotum/foliate-js/commits/master` — 分支名错误（默认分支是 `main`），改用 REST API。
- npm `foliate-js@1.0.1` — **不是上游作者发布的包**（publisher `shmandadi`），2025-04 快照；仅作为「不要走 npm」的证据保留。
- `@foliosmith/epub` / `postext` / `@file-viewer/renderer-epub` — 仅 npm 元数据 + 包自述，未读源码；证据强度低，只作为「2026 新动向」记录，不进决策表结论。
- 任何二手汇总文章 — 本轮无搜索可用，未采用任何二手来源。
