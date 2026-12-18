# Research: 高质量电子书阅读器前端/桌面工程实践

## Summary
核心不是换一个“更强的 EPUB 引擎”，而是分离四件事：一次性规范化的书、与版式无关的位置、独立于正文 DOM 的批注层、可后台索引和合并的本地数据。epub.js/foliate-js 都建立在 CSS 多栏上，WebView/WebKit 的裁字、空白与缩放问题有长期记录；Readium、KOReader、Calibre 的共同经验是不把页码当身份。Glow 应保留 Rust 权威存储和现有锚点补救，补上双锚点与 quote 回退，并把全书位置/搜索移出 WebView。

## Findings

1. **位置恢复：CFI 只能作快路径，不能作唯一键。** Readium Locator 必带 href/type，可带 progression、position、CSS selector/domRange/partialCfi 及 before/highlight/after 文本；其批注最佳实践要求文本、progression 加至少一种结构定位 [1][2][3]。KOReader 维护者指出 EPUB 页码随字号和选项改变，因此 CRE 只用 XPointer，页码缓存按当前设置更新 [4]。Calibre 也承认电子书没有固定页，改用百分比和“章节+段号”的 Reference mode [5]。**证据：直证（高）；综合为推断。**

2. **分页与滚动应共享逻辑位置。** foliate 作者说其 paginator 与 epub.js 同为 CSS 多栏，因此同样慢、有些 CSS 会失真；但它用 Range/Element/fraction 作锚点，resize 后保持锚点，并有无重载切换分页/滚动的能力（作者称 epub.js 做不到）[6]。Calibre 用 Ctrl+M 切换 paged/flow；大表在分页被截断，只能弹窗或切 flow [5]。两模式应共同以“首个可见字符”为逻辑位置，页号和 scrollTop 只是投影。**证据：直证（高）；投影结论为推断。**

3. **WebView 空白/错位多来自列布局、缩放单位与生命周期。** epub.js #760 给 body 强塞 20px 垂直 padding；#983 记录 WebKit 栏边界吞字，据该 issue 评论，Apple Books 会设置 `-webkit-line-box-contain:block glyphs replaced` 规避，但竖排仍溢出；#1125 报告竖排 gap 随 iframe 宽度增大 [9][14]。Thorium #1535 中内嵌字体/行高令分页模式冒出纵向滚动条，`overflow:hidden` 的修复又弄坏另一本重排书；#3165 中 CSS zoom 放大字号后 `vh` 失配，表格滚动条消失、内容截断，滚动容器内的批注点击还忽略 scroll offset（#3297）[15][16][18]。**证据：直证（中高）；无全局 CSS 补丁是推断。**

4. **批注锚点与载荷分离，重开后只重放 overlay。** foliate 用独立 SVG overlayer，按 Range 的 client rects 命中，并在布局变化时重绘；注入自身节点时用 filter 让 CFI 忽略它们 [6]。epub.js #1226 报告 `resize()` 使已有 highlight 抛异常；Thorium 在视口 resize 时出现过 highlight 未刷新（#2343），并给选区文本上下文设 200 字符/段上限，且要求 hydration 时也裁切（#4160）[12][20][21]。**证据：直证（高）。**

5. **注音、竖排、RTL 是独立渲染路径。** epub.js #888（仍 open）日文竖排 ruby 在页首/页尾被裁；#1093（open）竖排 `display(cfi)` 跳到节首；历史上 #1257 竖排+RTL 排列错、#1119 竖排截字、#957 中 WebKit 只显示章首 [10][11][14]。因此不能靠翻转 `direction` 敷衍，应围绕 writing-mode 轴、`page-progression-direction` 与 ruby 盒模型测试；若 P0，建议并行验证 foliate-js 或 Readium，而非只堆 epub.js 补丁。**证据：直证（中）；备选建议为推断。**

6. **图片、脚注、表格都需要越出版心看。** epub.js 的 `adjustImages` 会把 img/svg 限到栏宽和可用高度，并设 `break-inside:avoid` [26]。Calibre 认为大表不可重排，提供独立“View table”弹窗或切 flow [5]。Thorium 让跨 XHTML 脚注也能弹层，但需隔离样式，并保留跳转回退；同/跨文档是不同路径 [19]。Glow 当前“纸边注脚”读的是 112 词词典，不是 EPUB `noteref`；真实脚注应另有语义解析、弹层与返回栈。**证据：直证（高）；Glow 判断来自只读代码。**

7. **大书瓶颈在全书遍历，不在单次翻页。** foliate 的搜索极慢、作者建议增量返回；该库不要求整书入内存，图片按需载入 [6]。epub.js `locations.generate()` 会加载所有 section；continuous manager 预载下一节，作者称比 default 慢；#259 报告 >1000 个 `<p>` 的章节 `mapPage` 约 3 秒（旧平板）[7][8][13]。FTS5 支持 BM25/trigram，但中文需自备二元分词或评测 trigram [24]。应在导入时于 Rust/SQLite 建文本与字符长度索引，WebView 仅对命中按需映射 CFI。**证据：直证（中）；架构建议为推断。**

8. **Apple Books/Kindle 只能借行为，不能借实现。** 两者渲染内核未公开；可核验的是 issue 的外部观察：Apple Books 会给 html 加上述 `-webkit-line-box-contain`，且同一坏表格 CSS 在它和 Thorium 都会裁切（#983/#3300）[9][17]。Kindle 侧公开资料只到开放实现如何解析 MOBI/KF8：按 `<mbp:pagebreak>` 拆节以改善性能，KF8 HUFF/CDIC 仍可能慢 [6]。因此没有可复刻的分页公式，可迁移的是“位置不是页号或像素”。**证据：直证（中）；边界判断为推断。**

9. **导入安全必须纵深防御，净化还会改变锚点。** epub.js 默认禁脚本并沙箱 iframe，README 明言 `allowScriptedContent:true` 会让沙箱不安全，建议服务端净化 [7]。foliate 指出同源 blob 下无法安全执行脚本，部分 WebKit 还需 `allow-scripts` 才能显示，故必须用 CSP 禁掉非 self 脚本，并警告无 CSP 不渲染不可信 EPUB [6]。导入时做一次性 canonical EPUB：拦 ZIP 路径/炸弹、XML DTD、HTML/SVG/CSS 脚本与远程 URL，同时保留 id/ruby/表格语义；TXT 编码、Markdown 原始 HTML、DOCX 外链/宏、PDF 解压对象也要限额。[25] 之后以产物哈希生成 CFI；重净化会改 DOM 与 CFI，必须版本化。**证据：直证（高）；canonical 方案为推断。**

10. **本地优先模型要让合并具有确定性与可解释性。** Automerge 文档说明并发改同一属性只能选确定赢家，但会保留 loser 供 UI 处理；其 LWW 由操作 ID（counter+actor）而非墙上时钟决定 [22]。Yjs 强调每会话新 ClientID，重复 ClientID 可能损坏文档 [23]。Glow 的三向合并宜按字段而非整条记录：锚点不可变，note/color/tags 各自带 HLC+device_id，墓碑保留，同字段冲突保留双方；游标用最新 HLC，“最远进度”另存，避免旧设备回退或剧透。**证据：直证（高）；模型设计为推断。**

## Glow 的排障与架构建议
只读检查 `web/package.json`、`web/src/reader.ts`、`crates/core/src/bridge.rs`：epubjs 0.3.93；现有 generation/队列合并、锚点快照、字体/图片晚到稳定、`allowScriptedContent:false`、原地重排与底部 spacer 都是资产，不应推倒重来。

- **先量再改。** 依次记录 `reader.clientWidth/Height`、容器/iframe 的 `scrollHeight`、当前 mode/manager、`displayed()` 数与字体/图片完成时机。空白优先查 0×0 隐藏、晚到资源、`continuous` 填页或 spacer 计算；重开划线先查 CFI 可否解析、overlay 是否在 resize 后重绘，不要先改 CSS。[推断·中]
- **把 epub.js 补丁围进 adapter。** `patchViewManager` 依赖 `_stageSize/_layout/fill/counter/pane` 并覆盖 `trim()`；`trim` 置空且若无其他淘汰，远距滚动可能累积 iframe，必须测内存。锁版本，写“私有字段/调用序列”契约测试，再加章±N 视图窗口与淘汰。[代码直证/推断·中]
- **位置升级为 LocatorV2。** 当前桥接只传 `cfi/text/color` 和 `cfi/chapter/progress`。新增可选字段 book_hash、spine_idx/href、cfi、quote(exact/prefix/suffix)、char_range、progression、sanitizer_version；CFI 失败时按 quote 回退并标 needs_reanchor，`relTop/left` 仅留内存。[推断·中]
- **把全书工作移到 Rust。** `open()` 后立即 `locations.generate(1600)`，`searchBook` 逐 spine 载入并线性匹配；把章节可见文本、字符数、FTS5 放到导入阶段，进度用累计字符比例，搜索返回 href+block+char range，点击才 resolve CFI；首屏不生成 locations。[代码直证/推断·中]
- **补 RTL/竖排排版路径。** `restoreAnchorPosition` 的分页分支按非负 `scrollLeft`、LTR 正向几何写；RTL/vertical 的符号与轴不同。字号用 font-size/line-height，不用 CSS zoom；全局 `!important` 与 `body *` 规则要在 ruby、表格、出版社 CSS 上做覆盖测试。[代码直证/推断·中]
- **存储与合并。** books(content_hash, sanitizer_ver)、chapters(book_id, idx, href, text_len)、locators、annotations(anchor_id 不可变, payload fields, hlc, device_id, deleted_at)、sync_ops；改书/重导入产生新哈希，不硬迁旧 CFI；E2EE 解密后按字段合并。[推断·中]

## 测试清单
| 类别 | 必测与判据 |
|---|---|
| 位置 | 分页/滚动、最小/最大字号、行距、窗宽、主题、模式互切、重启前后取首字符；误差≤1 个可见字符；坏 CFI 能 quote 回退并提示 |
| 空白 | 短章/末章、慢字体、迟到大图、隐藏到 0×0 再显示、快速 resize/configure、连续章节边界；无持续空白，`scrollHeight` 连续，无残留 iframe |
| 批注 | 页首/页尾、跨行、颜色/备注编辑、resize/模式切换、嵌套 scroll 表格、重启、损坏 CFI；不崩溃、位置对齐、不丢备注 |
| 版式 | 日文 vertical-rl+ruby 页首尾、RTL 阿拉伯/希伯来、混合 bidi、spreads off；不裁切、翻页方向与 CFI 正确 |
| 结构 | 超长/超高图、无尺寸 SVG、宽/高表格、跨 XHTML noteref、返回；不截断，弹窗/返回栈可用，overlay 不偏 |
| 性能 | 50–100MB、单章>1000 节点、1000 条批注、索引 10 万段；冷开首屏、搜索取消、模式切换 p95、300 次章节跳转后 heap/iframe 数；先定基线阈值 |
| 安全 | ZIP 穿越/炸弹、XXE、脚本/事件属性/javascript URL、远程图片/CSS、SVG 脚本、DOCX 宏、畸形 PDF；无外联、无执行、无越界路径 |
| 同步 | 并发改同条备注/颜色、删/恢复、陈旧 base、时钟偏移、乱序合并、重复 ID；结果可交换/幂等，冲突可查看，无复活 |

## Contradictions
未发现事实层面的直接反证，但有三条路线分歧：Readium 允许 CFI/DOM Range/CSS，KOReader 用 XPointer，foliate 的 paginator 则完全不以 CFI 为运行锚点；这说明 CFI 不是跨引擎可移植身份。Thorium 的 `overflow:hidden` 修复既解决一本又破坏另一本（#1535），也否定了“一个全局 CSS 补丁包治百病”。

## Missing evidence
Apple Books/Kindle 的内部位置格式与渲染算法无公开权威资料，本报告只采信可观察行为。Glow 尚无基线数据；epub.js 0.3.93 是否仍复现上述旧 issue 未逐一实测；重净化前后 CFI 的失效率、同步冲突率也未知。自动化 `source_check` 因搜索配额未返回证据，关键结论均直接核对了所附原始 README、源码、issue 与规范页面。

## Sources
- Kept:
  - [1] Readium Architecture — Locators: https://readium.org/architecture/models/locators/
  - [2] Readium — Best Practices for Locators per Format: https://readium.org/architecture/models/locators/best-practices/format.html
  - [3] Readium — Locations for HTML Documents: https://readium.org/architecture/models/locators/extensions/html.html
  - [4] KOReader issue #5794 — bookmarks/highlights data structure: https://github.com/koreader/koreader/issues/5794
  - [5] calibre E-book viewer manual: https://manual.calibre-ebook.com/viewer.html
  - [6] foliate-js README (security, paginator, search): https://github.com/johnfactotum/foliate-js
  - [7] epub.js README (continuous manager, scripted content): https://github.com/futurepress/epub.js
  - [8] epub.js API (Locations.generate, Section.find): https://github.com/futurepress/epub.js/blob/master/documentation/md/API.md
  - [9] epub.js issue #983 — WebKit margin clipping: https://github.com/futurepress/epub.js/issues/983
  - [10] epub.js issue #1093 — vertical text display(cfi): https://github.com/futurepress/epub.js/issues/1093
  - [11] epub.js issue #888 — Ruby chopped off: https://github.com/futurepress/epub.js/issues/888
  - [12] epub.js issue #1226 — resize messes up annotations: https://github.com/futurepress/epub.js/issues/1226
  - [13] epub.js issue #259 — mapPage performance: https://github.com/futurepress/epub.js/issues/259
  - [14] epub.js issues #760, #1125, #1257, #1119, #957: https://github.com/futurepress/epub.js/issues/760 ; https://github.com/futurepress/epub.js/pull/1125 ; https://github.com/futurepress/epub.js/issues/1257 ; https://github.com/futurepress/epub.js/issues/1119 ; https://github.com/futurepress/epub.js/issues/957
  - [15] Thorium issue #1535 — embedded fonts/vertical scrollbar: https://github.com/edrlab/thorium-reader/issues/1535
  - [16] Thorium issue #3165 — table scrollbars / CSS zoom: https://github.com/edrlab/thorium-reader/issues/3165
  - [17] Thorium issue #3300 — table paginated clipping: https://github.com/edrlab/thorium-reader/issues/3300
  - [18] Thorium issue #3297 — annotations in scrollable containers: https://github.com/edrlab/thorium-reader/issues/3297
  - [19] Thorium issue #1606 — cross-file popup footnotes: https://github.com/edrlab/thorium-reader/issues/1606
  - [20] Thorium issue #4160 — selected text cap: https://github.com/edrlab/thorium-reader/issues/4160
  - [21] Thorium issue #2343 — highlights not refreshed after resize: https://github.com/edrlab/thorium-reader/issues/2343
  - [22] Automerge — Conflicts: https://automerge.org/docs/reference/documents/conflicts/
  - [23] Yjs — FAQ (ClientID): https://docs.yjs.dev/api/faq
  - [24] SQLite FTS5: https://www.sqlite.org/fts5.html
  - [25] W3C EPUB 3.3 — Scripted content: https://www.w3.org/TR/epub-33/#sec-scripted-content
  - [26] epub.js rendition.js (flow/onResized/adjustImages): https://github.com/futurepress/epub.js/blob/master/src/rendition.js
- Rejected/deprioritized: SEO 教程与论坛二手总结未采用；Apple Books 与 Kindle 官方出版指南未取得可核验全文，降级为缺失证据，不用二手转述替代。

## Next steps
先以 8–12 本夹具记录四项基线（冷开、locations、搜索、模式切换）和 heap/iframe，再决定是否把 locations/搜索迁到 Rust。若竖排/RTL/跨文件脚注是 P0，先做 foliate/Readium 小样对照；否则优先落地 LocatorV2、quote 回退和有界视图，别先重写引擎。
