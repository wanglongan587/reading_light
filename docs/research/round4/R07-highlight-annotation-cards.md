# R07 · 划线 / 批注 / 摘录 / 分享卡片：交互与视觉的极致（第四轮增量）

> 轮次：Round 4（增量）｜专题：划线 / 批注 / 摘录 / 分享卡片｜口径：**只写旧报告（`round3/R03`、`round3/R13`、`round3/R17`、`DESIGN.md` v2.4+v2.5）没覆盖的事实、更细的数字、没被覆盖的角度、可直接落地的规格**；旧结论不重述。
> 证据分级：**官方文档** ＞ **一手源码** ＞ **评测** ＞ **社区反馈** ＞ **推断**。凡「本项目建议值」一律显式标注，不冒充行业事实。
> **检索限制（如实记录）**：① Exa 在本轮多次 429（仅部分批次成功），Tavily 无 Key；② `support.apple.com`（iOS 27 批注页）本轮复取 429，**Apple Books 条目沿用 R03 已核结论并标注未复取**；③ `amazon.com/gp/help`（Kindle for Web 高亮页）403，只取到官方 **Kindle Paperwhite 用户指南 PDF**（kindle.s3.amazonaws.com）；④ GitHub API 限流，epub.js issue #1347 / #1164 **未取到正文**，仅搜索摘要；⑤ flomo 官网为 JS 渲染未取到正文；⑥ Readwise 导出格式文档 URL 404，本轮**不写导出格式的行业结论**；⑦ `source_check` 未使用（无有效 provider），所有决策关键结论均已 `fetch_content` 回原始页面核对。

---

## 摘要（5 条，可执行）

1. **跨章划线现在被静默截断成「第一章那一段」，这是 P0 缺陷。** `web/src/reader.ts` 的 `captureLiveSelection()` 遍历 `rendition.getContents()` 并**返回第一个**有非空选区的 content，`fullCfi` 只覆盖该章；epub.js 的 `Annotation` 本身带 `sectionIndex`（单章），因此「一条跨章划线」在数据模型上就不成立。必须在写入前显式处理（拆成多条并标「跨 N 章」，或拒绝并提示），不能继续静默丢弃。
2. **划线渲染层建议从 epub.js 的 SVG 矩形迁到 CSS Custom Highlight API，但这条要修订规格。** 规范明文规定「同一 custom highlight 内重叠的 range 按并集绘制」（直接满足 DESIGN §2.2「重叠不叠色」），`::highlight()` 可用 `text-decoration`（因此下划线 / 波浪线可行），且 range 随 DOM 重排自动跟随。代价是：**`::highlight()` 没有过渡动画，也没有事件与命中测试**（规范 §6 Event Handling 仍是 TBD），因此 §4.1「点击后 180ms 内完成显影」必须改为「同帧呈现、无过渡」，点击已有划线要自建命中测试。
3. **分享卡的行业事实已经更新：Readwise 在 2026-11/12 上线 21 套模板 + 4 种画幅（Post / Square / Story / 2026-12-11 新增 Landscape 16:9）；微信读书生态的分享卡是 1080 宽、正文 46px、字号 75%–150% 每档 5%、长内容自动增高不截断。** 微光 `quotecard.rs` 已有 4 套模板 + 长图但**全部 `#[allow(dead_code)]`、UI 未接线**（DESIGN §4.4 已如实登记）。最高投入产出比是**先接线**，再补第 5 套「宽幅 16:9」。
4. **做「随机重逢 / 每日回顾」时必须做 CJK 友好的句子判定，否则中文短划线会被当成碎片过滤掉。** Readwise 官方文档自陈其 Highlight Quality Filter 会把汉字 / 假名 / 阿拉伯文的短句误判为片段；2026-12-18 又修了「以全角标点（。」）结尾的高亮被追加多余『...』」。微光的回顾、导出与卡片都必须**禁止给完整句加省略号**，并按全角句末标点判定完整性。
5. **颜色语义在导出与分享里普遍丢失，微光可以领先一步。** Readwise Reader 官方明确「不支持多色高亮，请改用标签」；Kindle 有 4 色（2026-02 起 Colorsoft 加第 5 色绿）但黑白机型显示灰、`My Clippings.txt` 与导出都不带颜色。微光已有「四色 + 四形状」，建议**导出与书摘卡把墨色写成文字标签**（如「琥珀」），让语义在颜色丢失的环境里存活。

---

## 关键发现

### A. 选区菜单形态与动作集

1. **Kindle 的选区菜单按「选了几个词」分两套（官方用户指南）**：选定**单个字词**时，点【更多】才出现【添加笔记】，其他选项「可能包括标注选定文本、分享、在维基百科中搜索、翻译选定字词、搜索或报告内容错误」；选定**多个字词或句子**时，对话框直接显示【添加笔记】【分享】【标注】【更多】，【更多】里是【维基百科】【翻译】【报告内容错误】。**来源**：<https://kindle.s3.amazonaws.com/UserGuide/Paperwhite/Kindle_Paperwhite_User_Guide_CN.pdf>（第 19 页「笔记和标注」）｜**官方文档**｜**高**。
2. **Kindle 的跨页标注是「拖到角落翻页继续选」**：如需标注下一页内容，把手指拖到屏幕**右下角**即翻页，「您可以一直拖动对多个页面进行标注」；上一页是**左上角**。**来源**：同上｜**官方文档**｜**高**。**推断**：微光分页模式下没有等价机制（`web/src/reader.ts` 的选区逻辑不触发翻页），跨页选区只能靠 epub.js 自身行为，需实测。
3. **Kindle 的标注范围可事后调整**：「点击并按住标注内容起止两端的手柄，然后拖动到理想位置」，且「除个别语言外，仅当您选择两个或以上字词时才会显示手柄」。**来源**：同上｜**官方文档**｜**高**。
4. **Kindle 的笔记在正文里是上标数字**，点击数字查看；笔记列表「距离您的当前阅读位置最近的笔记和标注会优先在列表显示」。**来源**：同上｜**官方文档**｜**高**。**推断**：这是「划线列表默认排序」的一个可借用人性化规则（微光现状需核）。
5. **Kindle 的热门标注是多人标注段落显示下划线**，可在「设置 → 阅读选项 → 笔记和标注」里关闭「热门标注」与「公开笔记」。**来源**：同上｜**官方文档**｜**高**。**对照微光**：DESIGN §2.3 禁虚构热度，微光**不做**这一条，只记录行业形态。
6. **Readwise Reader 的选区菜单是动态定位的**：2025-12 平板更新写明「Dynamic position for the annotation menu based on where you highlighted (so you can easily add notes, undo highlights, etc.)」；2026-12-11 changelog 又修「高亮菜单、笔记与标签浮层会被右侧栏裁切」，改为「kept the popovers inside the reading pane」，并让 `N` / `T` 作用于**刚做的那条高亮**。**来源**：<https://readwise.io/reader/update-dec2025>、<https://docs.readwise.io/changelog>｜**官方文档**｜**高**。
7. **Readwise Reader 的键盘契约（官方 FAQ）**：`↑/↓` 逐段移动焦点、`H` 高亮当前段、`T` 打标签、`N` 写笔记、`Shift+N` 写文档笔记、`Shift+H` 切换自动高亮、按住 `Alt`（Windows）可临时禁用自动高亮以便复制、笔记框 `Enter` 保存 / `Shift+Enter` 换行、标签框 `Cmd/Ctrl+Enter` 保持打开继续加标签。**来源**：<https://docs.readwise.io/reader/docs/faqs/highlights-tags-notes>｜**官方文档**｜**高**。
8. **Readwise 的键盘高亮目前只到段落级**：「keyboard-based highlighting and annotating is limited to the paragraph level, but it's on our roadmap to make this finer grained」。**来源**：同上｜**官方文档**｜**高**。**对照微光**：微光已有 `Alt+Shift+←/→` 逐词、`Alt+Shift+↑/↓` 逐行（§4.1 v2.5），**已领先**。
9. **Readwise 的高亮边界可拖动调整，并可把两条高亮合并成一条**（"You can also use this method to merge disparate highlights into a single highlight"）。**来源**：同上｜**官方文档**｜**高**。
10. **Apple Books（iOS 27 官方页）**：控件在选中文本**上方**；可选**颜色或下划线**；删除分两档（Remove Note / Remove Highlight & Note）。**来源**：<https://support.apple.com/guide/iphone/annotate-books-iph17bf340c1/27/ios/27>（**本轮复取 429，沿用 `round3/R03` 已核结论**）｜**官方文档（未复取）**｜**中**。

### B. 四色 / 多色划线的语义与样式

11. **Readwise Reader 官方明确不支持多色**：「Reader doesn't support multiple colors of highlights. If you use highlight colors as a kind of workflow or system (as opposed to as a visual affordance), you might try using highlight tags instead.」**来源**：<https://docs.readwise.io/reader/docs/faqs/highlights-tags-notes>｜**官方文档**｜**高**。**推断**：微光坚持「四色墨痕 + 形状」是差异化选择，但必须自己解决「颜色语义如何跨设备存活」。
12. **Readwise 的高亮底色是「淡黄」而不是强琥珀**：2026-12-18 changelog「PDF highlights made in the app were a strong amber, unlike the pale yellow on web and Mac. Rasul made the app use the same pale yellow, for new and existing highlights.」**来源**：<https://docs.readwise.io/changelog>｜**官方文档**｜**高**。第三方设计分析给出 web 端三个色值 `#FBDA83` / `#E4938E` / `#8DBBFF`（<https://blakecrosley.com/guides/design/readwise-reader>｜**评测**｜**中**，未回源核对色值）。
13. **Kindle 的颜色现状（2026-09-29 对照 Amazon 指南，软件 5.19.6）**：Colorsoft 全系为黄 / 橙 / 蓝 / 粉，**2026-02 的 5.19.2 更新加了绿色与彩色书签**；黑白机型（Kindle / Paperwhite / Oasis / 黑白 Scribe）**没有取色器且把彩色高亮显示为灰**；App 与 Kindle for Web 可取色并同步；**`My Clippings.txt` 只记录书名、位置、日期与正文，不含颜色**；导出（含第三方工具）也**不带颜色**；笔记本可按颜色筛选（Colorsoft / Scribe Colorsoft）。**来源**：<https://www.clippings.io/zh/kindle-highlight-colors/>｜**评测 / 社区**｜**中**（文中自陈「Amazon 产品页与用户指南仍写四色」，与「已加绿色」矛盾，见「矛盾与缺口」）。
14. **微信读书的划线数据模型（第三方接口文档，MIT 插件）**：划线 `type=1`，带 `bookmarkId`、`chapterUid`、`markText`、`range`（`"起始-结束"`，可构造深度链接）、`createTime`、**`colorStyle`（整数，示例中出现 0 与 1）**；想法 `type=1` 为划线想法、`type=4` 为章节点评、`type=6` 为整书评，`abstract` 是对应划线原文；热门划线接口固定返回 TOP20 并带 `totalCount`（划线人数）。**来源**：<https://github.com/zhaohongxuan/obsidian-weread-plugin/blob/main/docs/weread-agent-api.md>｜**一手源码（第三方）**｜**中**。`colorStyle` 的完整枚举**待核实**。

### C. 跨页 / 跨章渲染与底层技术

15. **CSS Custom Highlight API 的规范级保证（W3C TR）**：① **同一 custom highlight 内重叠的 range 按并集绘制**（规范原文给出反例：两个半透明 range 叠加出更深的颜色是「incorrect」）；② `Highlight.priority` 决定叠放次序，同优先级时**后注册者在上**；③ custom highlight 的 overlay 绘制在**原生 highlight 伪元素（`::selection` 等）之下**；④ collapsed range 不绘制；⑤ 来自**其它 window** 的 range 必须被忽略；⑥ 不合法的 `StaticRange` 被忽略。**来源**：<https://www.w3.org/TR/css-highlight-api-1/>（§4.2.4 / §4.2.5 / §5.2）｜**官方文档**｜**高**。
16. **`::highlight()` 可用的属性只有一小撮（MDN）**：`color`、`background-color`、`text-decoration` 及其子属性、`text-shadow`、`-webkit-text-stroke-color/-width`、`-webkit-text-fill-color`；**`background-image` 被忽略**（因此不能用渐变做划线）。**来源**：<https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/::highlight>｜**官方文档**｜**高**。**推断**：波浪线可行（`text-decoration: underline wavy`），渐变 / 墨痕纹理**不可行**。
17. **Range vs StaticRange 的取舍（规范 + MDN）**：`Range` 是活区间，DOM 变化时浏览器会调整边界并重绘，但「Updating all Range objects as the DOM is modified has a significant performance cost」；`StaticRange` 不随 DOM 更新，作者必须自行监听并重建。**来源**：同 15、<https://developer.mozilla.org/en-US/docs/Web/API/CSS_Custom_Highlight_API>｜**官方文档**｜**高**。**推断**：微光的正文 iframe 在重排时保留 DOM（`applyInPlaceViewLayout`），用 `Range` 可以让墨痕自动跟随字号 / 行距 / 版心变化。
18. **没有事件、没有命中测试**：规范 §6「Event Handling」标注为 TBD；MDN 提醒 custom highlight「do not inherently provide semantic meaning」，`Highlight.type` 目前只有 `highlight / spelling-error / grammar-error` 三种语义，且辅助技术支持因平台而异。**来源**：同 15、16｜**官方文档**｜**高**。**推断**：点击已有划线打开「页边回响」必须自建命中测试（现有 epub.js annotation 的 click 回调不能直接沿用）。
19. **支持度（caniuse，2026-12 抓取）**：`::highlight()` 在 Edge / Chrome **105+**、Safari **17.2+**、Firefox **149+**（140–148 为 partial）支持；MDN 标注 `::highlight()` 为 Baseline 2026「Since March 2026 newly available」，CSS Custom Highlight API 为 Baseline 2025「Since June 2025」。**来源**：<https://caniuse.com/mdn-css_selectors_highlight>、<https://developer.mozilla.org/en-US/docs/Web/API/CSS_Custom_Highlight_API>｜**官方数据**｜**高**（caniuse 未单列 WebView2；**本机 WebView2 Runtime 版本待核**）。
20. **epub.js 官方 API 的硬边界**：`annotations.add(type, cfiRange, data, cb, className, styles)` 的 `type` 只有 `"highlight"` / `"underline"` / `"mark"`；`Annotation` 对象带 `sectionIndex`（**属于单一 spine 项**）；`annotations.show()` / `hide()` 标注为 **[Not Implemented]**。**来源**：<https://raw.githubusercontent.com/futurepress/epub.js/master/documentation/md/API.md>｜**官方文档**｜**高**。**推断**：跨章的单条 annotation 不成立；`underline` 型其实一直可用（微光未用）。
21. **epub.js 的两个长期未关 issue**：#1347「Cross page highlights」（2023-08 开）与 #1164「Highlights disappear after scrolling」（2021-01 开）。**来源**：GitHub issue 标题与摘要（**本轮 GitHub API 限流，未取到正文**）｜**社区反馈**｜**低**。
22. **微光现状（只读核对）**：`web/src/reader.ts` 的 `addHighlight()` 走 `rendition.annotations.highlight(cfi, data, cb, 'glow-highlight', {fill, 'fill-opacity': dark?'0.30':'0.24', 'mix-blend-mode': dark?'screen':'multiply', cursor:'pointer'})`；`appliedHighlights` 以 `` `${fill}|${dark?'d':'l'}` `` 为签名缓存，签名相同即**早退**；重排（`reflow()`）末尾会调用 `applyHighlights(bookHighlights)`。**来源**：本仓库只读核对（`web/src/reader.ts` 约 1198–1240、约 3283 行）｜**一手源码**｜**高**。**推断（待实测）**：签名不含字号 / 行距 / 版心，若 epub.js 不在视图 resize 时重绘 marks，则重排后**墨痕几何可能陈旧**而页边色标（`syncMarginMarkers()` 每次用 `getBoundingClientRect()` 重算）是正确的——两者会不一致。

### D. 划线列表、回顾与导出

23. **Readwise Daily Review 的抽样与衰减（官方）**：某文档被抽中的概率与其划线数成正比（「500 条里某书占 100 条 → 20% 概率」）；「Each time a highlight is shown, its probability of resurfacing is significantly decreased」；Mastery 用**回忆概率半衰期**而非日期（`soon` 7 天 / `later` 14 天 / `someday` 28 天），回忆概率 ≤ 50% 才进入 Daily Review 后半段。**来源**：<https://docs.readwise.io/highlights/docs/faqs/reviewing-highlights>｜**官方文档**｜**高**。
24. **Readwise 的「质量过滤器」会误伤字符型文字（官方自陈）**：「some users (especially those whose highlights are primarily in character-based writing systems such as Hanzi, Kanji, or Arabic) might see an error … the quality filter is mistaking shorter sentences (containing a smaller number of characters than expected) as fragments and hiding them.」可关闭。**来源**：同上｜**官方文档**｜**高**。
25. **Readwise 2026-12-18 修复全角标点结尾被加省略号**：「Highlights ending in full-width punctuation like 。 or 」 got a stray "..." at the end in your Daily Review email and review pages. Tadek made that punctuation count as a proper ending.」**来源**：<https://docs.readwise.io/changelog>｜**官方文档**｜**高**。
26. **Readwise 回顾的交互细节（官方）**：Review Mode 一次一条，**用方向键翻页算「跳过」不计入处理**，必须点 Discard 或 Keep 才算处理；软删除（Discard）而非硬删，理由是「僵尸高亮」——源端未删则下次同步会重新导入；回顾可**听**（TTS 播放条，支持 ±15 秒与暂停）。**来源**：同 23｜**官方文档**｜**高**。
27. **Readwise 回顾的快捷键（官方）**：`←/→` 上一条 / 下一条、`Enter` 标记已读并下一条、`t` 标签、`m` 掌握、`` ` `` 反馈、`f` 收藏、`d` 丢弃、`e` 编辑、`n` 笔记、`s` 分享、`cc` 复制、`ll` 切换卡片 / 列表。**来源**：同 23｜**官方文档**｜**高**。
28. **Readwise 的划线搜索只做了「去重音 / 去元音标记」**（拉丁、阿拉伯、希伯来、希腊、俄），**未覆盖 CJK**。**来源**：<https://docs.readwise.io/changelog>（2026-12-18）｜**官方文档**｜**高**。**推断**：微光 FTS5 若不做繁简 / 异体归一，中文划线搜索会漏（现状**待核**）。
29. **微信读书生态的「旧句重逢」与「那年今日」（第三方插件，MIT）**：今日页从「旧句重逢」找回往日划线，可**排除整本书或公众号**；回顾页按笔记创建日期的日历浏览，「那年今日」按年份分组；笔记缓存默认每天校验一次。**来源**：<https://github.com/zhaohongxuan/obsidian-weread-plugin>｜**一手源码（第三方）**｜**中**。

### E. 分享卡片模板、画幅与付费点

30. **Readwise Books 2026-11/12 上线「Quote Cards」**：点高亮的 Share 打开卡片，「swipe through **21 templates**, and adjust it in Customize」，可复制文字、保存或分享图片，或加入阅读会话。**来源**：<https://wiseup.readwise.io/wiseup-vol-96/>（2026-12-03）｜**官方文档**｜**高**。
31. **Readwise 卡片画幅**：原为 **Post / Square / Story** 三种，2026-12-11 新增 **「Landscape · 16:9」**；2026-12-04 还修了「分享到 Instagram Stories 出现黑角」（改为直角）并让 Quick Lookup 的释义也能做成卡片。**来源**：<https://docs.readwise.io/changelog>｜**官方文档**｜**高**。**推断**：微光现有 9:16 / 5:4 / 4:5 / 1:1，**缺 16:9**。
32. **微信读书生态分享卡的工程参数（第三方插件文档）**：四套模板「纸间 / 书封 / 夜读 / 素纸」；**PNG 宽 1080、高度随正文**；四种模板**正文在 100% 时均为 46 px**；字号 **75%–150%，每档 5%**，拖动时重新换行且行距同步；**长内容自动增加图片高度，不以省略号截断**，超出单张图片安全尺寸时明确提示；可独立勾选**页眉、封面、署名、书名、作者、章节、日期**；正文字体可选宋 / 黑 / 楷、本机字体文件（TTF/OTF/WOFF/WOFF2）与系统字体，「最近使用」保留 **8** 款；署名回退链为**自定义 → 微信读书昵称 → 「阅读者」**；导出三态为复制图片 / 保存图片 / 系统分享。**来源**：<https://github.com/zhaohongxuan/obsidian-weread-plugin/blob/main/docs/quote-share-cards.md>｜**一手源码（第三方）**｜**高**。
33. **微光 `quotecard.rs` 现状（只读核对）**：`QuoteCardTemplate::{Classic, PaperSlip, Postcard, Nightfall}` + 长图；`TEMPLATE_SAFE_MARGIN = 72`、`TEMPLATE_EXCERPT_MAX_CHARS = 300`、`TEMPLATE_NOTE_MAX_CHARS = 180`；长图 `LONG_IMAGE_WIDTH = 1080`、条数硬约束 `3..=8`、卡宽 900、卡内边距 56、卡间距 48、单条正文最大高 520、外边距 96；**模板与长图 API 全部标 `#[allow(dead_code)]`（未接线）**。**来源**：本仓库只读核对（`crates/desktop/src/quotecard.rs` 约 2640–2720、约 3060–3600）｜**一手源码**｜**高**。
34. **版权边界有官方提示**：W3C 选择器文档在 TextQuoteSelector 一节明确「If the content is under copyright or has other rights asserted on its use, then this method of selecting text is potentially dangerous … For static texts with access and/or distribution restrictions, the use of the Text Position Selector is perhaps more appropriate.」**来源**：<https://www.w3.org/TR/selectors-states/>（§3.4）｜**官方文档**｜**高**。**推断**：微光「短引用 + 强制出处 + 不提供整章导出为图片」的既有边界与该提示一致，应写进规格理由。

---

## 可直接落地的规格

### S1　划线与批注交互规格 v2

> 「建议值」= 本项目建议（非行业事实）；「官方」= 上表有来源支撑。时长从触发事件起算。**标注「需修订规格」的条目必须先改 DESIGN.md 对应章节。**

| # | 场景 | 触发 | 反馈 | 时长 / 曲线 | 可访问性 | 反例（禁止） |
|---|---|---|---|---|---|---|
| 1 | 选区微墨条 | 非空有效选区、指针松开 / 触控选柄结束 / 键盘选定 | 选区**上方** 10px 出现；空间不足翻到下方并避开选柄 24px；视口安全边 8px；宽上限 `min(92vw,520px)` | 进入 140ms `--ease-out`；退出 100ms `--ease-exit` | `role="toolbar"` + 单一 Tab 停靠 + 方向键循环（已具备）；出现时不抢焦点 | 等 IPC / 词典返回才出现；出现即抢焦点导致 `Ctrl+C` 失效 |
| 2 | 划线显影（**需修订规格 §4.1**） | 点墨点 | 同帧呈现文字底层墨色 + 页边出现 3×20px 色标 | **0ms（无过渡）**：Custom Highlight 不支持过渡 | 零 Toast、零抢焦点；颜色不作为唯一提示（四形状） | 保留「180ms 内完成显影」却改用 Custom Highlight（无法实现） |
| 3 | 划线样式（**建议新增，需登记 Bridge 可选字段**） | 第二阶纸条 / 工具 → 划线 → 改样式 | `fill`（现状）/ `underline`（`text-decoration: underline 2px`，`text-underline-offset: 3px`）/ `wavy`（P2） | 0ms | 抽屉里用文字标签写明样式，不靠颜色 | 一次给 3 样式 × 4 色 = 12 组合进第一阶（§4.1 只允许三组） |
| 4 | 重叠划线 | 两条同色划线区间重叠 | **按并集绘制，不叠色**（Custom Highlight 规范保证） | — | — | SVG 矩形叠加导致重叠处更深（现状风险） |
| 5 | 跨章 / 跨页划线（**P0**） | 选区跨越两个 spine 项 | 拆成 N 条独立划线（每章一条），抽屉条目显示「跨 N 章」；回到原文跳到起点章；写入前校验 | 0ms | 抽屉条目写明章名 | **静默只保留第一章那一段**（现状） |
| 6 | 划线边界调整（**P2**） | 长按 / 拖动划线两端手柄（仅选区 ≥2 词时显示） | 实时预览新范围；松手后 `unhighlight(旧 CFI)` + `highlight(新 CFI, 同色)` | 预览 0ms | 手柄命中区 ≥32×32，键盘等价：选中划线后 `Alt+Shift+←/→` 调整端点 | 手柄出现导致误翻页（Readwise 2026-12 修过同类问题） |
| 7 | 批注编辑 | 第二阶纸条的一行输入 | `Enter` 保存；**`Shift+Enter` 换行**；保存后追加手账草稿 | 保存 0ms | 输入框有名称；输入法组合中不截键 | `Enter` 直接提交导致多行批注写不进去 |
| 8 | 划线列表排序 | 工具 → 划线 | 默认按创建时间倒序；提供「本章」筛选；列表首条为**离当前阅读位置最近**的一条（Kindle 官方做法） | 0ms | 列表项含颜色名 + 形状 + 原文前 28 字 | 只按颜色分组不给文字标签 |
| 9 | 划线删除 | 抽屉内删除 | 两档作用域（只删批注 / 删划线与批注）；确认后 **5 秒撤销**（与手账一致） | — | 确认框焦点陷阱，`Esc` 取消 | 一个「删除」同时毁掉划线与批注且不可撤销 |
| 10 | 随机重逢 / 回顾 | 手账 → 更多 → 重逢明信片；书页工具内入口 | 一次一条：原文 + 书名 + 章节 + 日期；可「换一封」「回到书中这一段」 | 出现 140ms | 无计数、无连续天数、无「已重逢 N 次」 | 用「字符数阈值」当质量过滤器（会误伤中文短句） |
| 11 | 句子完整性判定 | 回顾 / 卡片 / 导出前 | 以**全角句末标点**（。！？…」』）或西文 `.!?` 结尾即视为完整；**不追加省略号** | — | — | 给以「。」结尾的划线加「...」（Readwise 2026-12 修过） |
| 12 | 导出 | 手账 → 更多 → 导出 / 单书 Markdown | 每条写：原文、书名、作者、章节、批注、**墨色文字标签**、创建日期；不含编号 / 条数 / 排名 | — | — | 导出只带颜色不带文字标签（语义在别处丢失） |
| 13 | 单卡引用长度 | 生成书摘卡 | 单卡 ≤ **300 字**（现状）；超出走长图（3–8 条），**不做静默截断** | — | — | 整章导出为图片 |

### S2　划线渲染层迁移规格（CSS Custom Highlight）

```css
/* 注入到每个章节 iframe 文档（与 reader.ts 的 syncIframeCssVars 同一路径） */
::highlight(glow-hl-amber){ background-color: color-mix(in oklab, var(--hl-amber) 24%, transparent); }
::highlight(glow-hl-sage) { background-color: color-mix(in oklab, var(--hl-sage)  24%, transparent); }
::highlight(glow-hl-rose) { background-color: color-mix(in oklab, var(--hl-rose)  24%, transparent); }
::highlight(glow-hl-prism){ background-color: color-mix(in oklab, var(--hl-prism) 24%, transparent); }
html[data-dark="yes"] ::highlight(glow-hl-amber){ background-color: color-mix(in oklab, var(--hl-amber) 30%, transparent); }
/* 第二样式：下划线（text-decoration 在 ::highlight() 上可用；background-image 不可用） */
html[data-hl-style="underline"] ::highlight(glow-hl-amber){ background-color: transparent; text-decoration: underline 2px var(--hl-amber); text-underline-offset: 3px; }
```

```ts
// 每个 iframe 文档一个 Highlight 对象 / 每色一个；priority 让后加的色在上（同优先级时后注册者在上）
const REG = new Map<string, Highlight>();           // key: `${docId}|${color}`
function applyHighlight(doc: Document, cfi: string, color: string) {
  const range = content.range(cfi);                  // epub.js 的 Range（活区间，重排自动跟随）
  const name = `glow-hl-${color}`;
  let h = REG.get(name);
  if (!h) { h = new (doc.defaultView as any).Highlight(); h.priority = 0; doc.defaultView.CSS.highlights.set(name, h); REG.set(name, h); }
  h.add(range);
}
// 命中测试（规范没有事件）：点击坐标 → caretRangeFromPoint → 与已登记 range 做 compareBoundaryPoints
function hitHighlight(doc: Document, x: number, y: number): string | null {
  const r = (doc as any).caretRangeFromPoint?.(x, y); if (!r) return null;
  for (const [cfi, range] of rangesIn(doc)) {
    if (r.compareBoundaryPoints(Range.START_TO_START, range) >= 0 && r.compareBoundaryPoints(Range.END_TO_END, range) <= 0) return cfi;
  }
  return null;
}
```

| 参数 | 建议值 | 依据 |
|---|---|---|
| 每色一个 registry 名 | `glow-hl-amber/sage/rose/prism` | 规范建议「一个 highlight 只用一个名字」 |
| `priority` | 0（同色并集、异色按注册序） | 规范 §4.2.5 |
| 底色不透明度 | 亮 0.24 / 暗 0.30 | DESIGN §2.2（现状） |
| 回退 | `CSS.highlights` 缺失时保留现有 epub.js SVG 方案 | caniuse：Chromium 105+ 才有 |
| 重排 | 用 `Range`（活区间）而非 `StaticRange` | 规范 §5.2 的性能告警 |
| 帧 | 注册 / 注销只在数据变化时发生，无持续帧 | DESIGN §6.3 静止 0 FPS |
| 强制颜色 | **待核实**：`::highlight()` 在 `forced-colors` 下的表现未见规范条文 | — |

### S3　书摘卡 5 套模板的精确版式

> 数值全部取自 `crates/desktop/src/quotecard.rs`（只读核对）；**第 5 套「宽幅」是本报告建议的新模板，需修订 DESIGN §4.4**。所有模板共同遵守：安全边距 72px（X/Y）、正文 32→20px 每次降 2px、行高 1.6、每行 ≤26 全角字、中西文间隙 0.25em、行首行尾禁则、超宽截断为「……」、正文 ≥7:1 / 辅助 ≥4.5:1 / 必要图形 ≥3:1、颜色只取 palette（`paper/text/muted/accent/border/note_bg`）。

| 项 | ① 信笺 Classic | ② 纸签 PaperSlip | ③ 明信片 Postcard | ④ 夜色 Nightfall | ⑤ 宽幅 Landscape（**建议新增**） |
|---|---|---|---|---|---|
| 画布 | 960 × 960（正文 ≤3 行）/ 960 × 1240 | 1080 × 1920（9:16） | 1350 × 1080（横 5:4） | 1080 × 1350（4:5） | **1920 × 1080（16:9）** |
| 卡片本体 | (76, 86, 808, H−172)，圆角 30，边 2px `border@0.55` | (200, 170, 680, 1580)，圆角 12；内描边内缩 16 / 圆角 8 / 1.2px `accent@0.25` | (70, 70, 1210, 940)，圆角 18；内描边内缩 16 / 1.2px `accent@0.28` | (70, 70, 940, 1210)，圆角 26；暖光边三层（2.5@0.92 本体 / 2.0@0.42 外扩 7 / 1.5@0.20 外扩 14） | (96, 96, 1728, 888)，圆角 30，边 2px `border@0.55` |
| 内容左缘 / 内容宽 | 144 / 672 | 260 / 560 | 138 / 566（左栏） | 138 / 804 | 左栏 168 / 1040；右栏 1296 / 456；竖分隔线 x=1248，2px，y 168→912 |
| 页眉胶囊 | 高 36，19px/600，装饰圆点 8px | y=298 | y=126 | y=126 | y=152 |
| 摘录区 | top 236 → bottom（`attr_y−40`） | top 390 → bottom 1514 | top 210 → bottom 840 | top 220 → bottom 1056 | 左栏 top 236 → bottom 820 |
| 引号装饰 | 两枚几何引号（36×36 圆 + 22×28 尾），占高 50，与正文间距 24 | 同左 | 同左 | 同左 | 同左 |
| 批注框 | 圆角 18，`note_bg@0.92`，左 5px accent 条；标题「读时批注」17px/600；正文 21→17px；高 108–184；与正文间距 32 | 同左 | 同左 | 同左 | 同左（限左栏） |
| 出处 | 34×3 accent 短横 + 23px/500 muted 单行，y=`footer_div_y−46` | y=1554 | y=880（左栏） | y=1096 | 右栏 y=236；可选章节名 y=300（17px muted） |
| 页脚 | 1px 分隔线 `border@0.45` + 印章 46×46（圆角 13，`accent@0.92`，「微」24px）+「微光阅读」21px/600 + 标语 16px | 印章 + 品牌，y=1632 | 右栏底部 y=894 | 分隔线 y=1142 + 品牌 y=1172 | 右栏底部 y=868 |
| 模板专属装饰 | 背景三段竖渐变 + 两处径向光晕（亮 0.38 / 0.12，暗 0.16 / 0.14）+ 6 层软阴影 | 顶部打孔（圆心 540,268，r=26）+ 书签带（宽 46，从画布顶到 y=308） | 邮票位 150×184（描边 2px/1.2px）+ 邮戳双圈（r=58/42）+ 4 条销票波浪（振幅 4 / 波长 44）+ 4 条地址线（y=470/548/626/704） | 上下两道光带（宽 `card.w−84`，高 5 / 4）+ 背景光晕 ≤4% | 右侧竖分隔线；无额外装饰 |
| 调色板 | 当前空间或所选空间 | 同左 | 同左 | 暗色草稿沿用；**亮色改用「雨夜灯笼巷」** | 同 Classic |
| 对比度回归取样点 | 引号装饰 vs 纸面 | 打孔书签带 (530,258) vs (540,215) | 邮戳外圈 (968,220) vs (974,300) | 暖光边 (66,670) vs (110,675) | 竖分隔线 vs 卡内纸面（**需新增断言**） |

**含出处与不含编号（全部模板统一）**

- **必含**：划线原文（不截断为省略号除非超 300 字）、书名 + 作者（`attribution`）、空间名（页眉胶囊，如「晴空旧书房 · 书摘」）。
- **可选**：读者批注（`note`）、章节名、日期（仅当原文有记录）。
- **禁止**：任何编号（`#001` / `No.0001` / `NO.0007`）、条数、阅读时长、进度百分比、排名、评分、热度、完读编号、连续天数、二维码或回链（本地优先）、邮戳上的日期 / 面值 / 编号、装饰性双语眉题、emoji。
- **长图**：页脚只有印章 + 「微光阅读」，**不带标语**（§4.4）；条数 3–8 硬约束，超出或不足直接报错，不静默截断。

---

## 落地候选 Top 5

| # | 名称 | 一句话 | 落在哪 | 成本 | 风险 | 是否需修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | **跨章划线不再静默截断** | 选区跨章时拆成 N 条并标「跨 N 章」，或拒绝并提示，绝不只留第一章那一段 | `web/src/reader.ts`（`captureLiveSelection` / `requestHighlight`）+ 原生划线抽屉 | 小 | 低（写入侧需幂等去重） | 否（属实现缺陷修复） | 强（代码直证 + epub.js `sectionIndex` 官方文档） |
| 2 | **划线渲染迁到 CSS Custom Highlight** | 用 `::highlight()` 取代 epub.js SVG 矩形：重叠不叠色、可加下划线、重排自动跟随 | `web/src/reader.ts`（`addHighlight` / `removeHighlight` / 重排路径）+ 章节 CSS 注入 | 中 | 中：无事件与命中测试（需自建）、`::highlight()` 无过渡、本机 WebView2 版本待核 | **是**：§4.1「180ms 内显影」改为「同帧呈现、无过渡」；§2.2 补一句「同色重叠按并集绘制」 | 强（W3C TR + MDN + caniuse） |
| 3 | **书摘卡接线 + 第 5 套宽幅 16:9 + 字号 3 档** | 把已实现的 4 套模板与长图接进 UI，补 16:9 画幅与 100%/125%/150% 三档字号 | `crates/desktop/src/quotecard.rs`（去 dead_code）+ 划线抽屉 / 手账时间线的「书摘卡」入口 | 中 | 中：UI 入口要占位（不得新增首屏常驻项） | **是**：§4.4 新增第 5 套模板与画幅表；§8 第 11 / 22 项的验收指令补「模板可选」 | 强（Readwise 21 模板 / 4 画幅、微信读书插件 1080+46px 参数） |
| 4 | **回顾与导出的 CJK 友好规则** | 句子完整性按全角句末标点判定、禁止给完整句加省略号、导出把墨色写成文字标签 | `crates/core`（导出与重逢抽样）+ `web/src/reader.ts`（卡片文本归一） | 小 | 低 | 否（属实现口径，但建议在 §4.2 / §5 补一句「不以字符数阈值过滤短划线」） | 强（Readwise 官方自陈误伤 + 2026-12-18 修复记录） |
| 5 | **批注 `Shift+Enter` 换行 + 划线列表「最近优先」** | 两条低成本人性化：多行批注可写、列表首条是离当前阅读位置最近的那条 | `web/src/reader.ts`（第二阶纸条输入）+ 原生划线抽屉排序 | 小 | 低 | 否（§4.2 已有「一行批注」，多行属增量，建议在 §4.2 写明） | 中（Readwise 键盘契约官方 + Kindle 列表排序官方） |

---

## 与现有实现的差距

> 「现状」列为本轮**只读核对**所得；行号为近似值（按 `read` 偏移推算），以函数名为准。

| # | 现状（代码 / DESIGN.md） | 本轮证据指向 | 差距与动作 |
|---|---|---|---|
| 1 | `web/src/reader.ts` `captureLiveSelection()` 遍历 `rendition.getContents()`，**返回第一个**有非空选区的 content，`fullCfi = content.cfiFromRange(range)` | epub.js `Annotation` 带 `sectionIndex`（单章）；Kindle 官方支持跨多页标注 | 跨章选区被静默截断 → Top 5-1 |
| 2 | `addHighlight()` 用 `rendition.annotations.highlight(...)` + SVG marks，签名 `` `${fill}\|${dark}` `` 早退；`reflow()` 末尾 `applyHighlights(bookHighlights)` | 规范：同 highlight 内重叠按并集绘制；`Range` 随 DOM 重排 | 重叠可能叠色；重排后墨痕几何是否重绘**待实测** → Top 5-2 |
| 3 | 只用 `highlight` 型；epub.js 另有 `underline` / `mark` 型未用 | MDN：`::highlight()` 支持 `text-decoration`；Apple 官方「颜色或下划线」 | 缺第二样式 → S1 #3（需登记 Bridge 可选字段） |
| 4 | `web/src/index.html` 的 `#selection-pill`：四墨点 + 分隔符 + 注脚 + 回响 + 摘录；`#echo` 带 `hidden`，在 `restoreLiveSelection()` 里才 `echo.hidden=false` | Readwise 菜单动态定位 + 不被侧栏裁切；Kindle 两套菜单 | 结构与命中区已达标；`#echo` 的显示条件需在规格里写明（何时隐藏 / 何时显示） |
| 5 | `requestExcerpt()` → `formatExcerpt()`：中文 `「原文」——《书名》`、英文 `“原文” — 书名`，走既有 `BridgeEvent::Copy` | Readwise 摘录卡与微信读书插件都保留章节 / 日期可选 | 摘录文本**不含作者与章节**，与书摘卡的 `attribution` 不一致 → 建议统一（不新增桥接变体） |
| 6 | `crates/desktop/src/quotecard.rs`：4 套模板 + 长图，**全部 `#[allow(dead_code)]`**；`fit_block` 装不下时缩字号后**截断为「……」** | 微信读书插件：长内容自动增高、**不截断**、超出安全尺寸才提示；Readwise 21 模板 + 4 画幅 | UI 未接线；单卡 300 字上限与「不截断」冲突（§4.4 已如实登记 R13 建议未实现）→ Top 5-3 |
| 7 | 长图条数硬约束 3–8、页脚只有印章 + 「微光阅读」 | 与 Readwise / 微信读书插件的「不静默截断」一致 | **已领先**，接线时保持 |
| 8 | 页边色标 `syncMarginMarkers()` 每次用 `getBoundingClientRect()` 重算，并用 `placedTops` 做 24px 防重叠 | Kindle 笔记列表「离当前阅读位置最近优先」 | 色标定位已稳；但**列表排序**规则未见规格 → S1 #8 |
| 9 | `reader.ts` 已有 `CSS.highlights` 的定位脉冲（`PULSE_HIGHLIGHT`）与离散台阶释放 | 同一 API 可承载划线 | 已有先例，迁移成本比预期低（**但脉冲是临时层，划线是持久层，语义不同**） |
| 10 | DESIGN §4.2「一行批注」；`Enter` 或点保存触发 | Readwise：`Enter` 保存 / `Shift+Enter` 换行 | 多行批注写不进去 → Top 5-5 |
| 11 | DESIGN §4.1「文字底层在点击后 180ms 内完成显影」 | `::highlight()` 无过渡 | 迁移渲染层必须同步修订该条 → Top 5-2 |
| 12 | 导出格式本轮**未核**（`crates/core` 导出实现未读） | Kindle / Readwise 导出都丢颜色 | 墨色文字标签是否已存在**待核** → Top 5-4 |

---

## 矛盾与缺口

**矛盾 / 分歧**

1. **Readwise 自己前后不一致**：Reader 官方说「不支持多色」，而 Readwise Books 的高亮与卡片体系又允许颜色 / 画幅定制；2026-12-18 还修了「app 强琥珀 vs web 淡黄」的不一致。**结论：颜色不是可靠语义载体，标签才是。**
2. **Kindle 的颜色数量**：clippings.io（2026-09-29）写「2026-02 的 5.19.2 加了绿色与彩色书签」，同时自陈「Amazon 产品页与用户指南仍列四色」。**不替 Amazon 裁决**，本报告只采用「四色确定、第五色待官方确认」。
3. **`::highlight()` 的能力边界与微光规格冲突**：规范保证「重叠并集」与 `text-decoration`，但**不给过渡、不给事件**；DESIGN §4.1 要求 180ms 显影、且现有实现依赖 epub.js annotation 的 click 回调。**必须二选一**：要么修订 §4.1，要么保留 SVG 方案只取「重叠不叠色」的其它实现方式。
4. **划线列表排序**：Kindle 按「离当前位置最近」优先，Readwise 按时间 / 回顾状态，微光未规定。**建议默认时间倒序 + 本章筛选 + 首条最近**，不照搬任一家。

**缺口（本轮未取到证据）**

- **待核（本仓库）**：本机 WebView2 Runtime 版本（决定 `CSS.highlights` 是否可用）；epub.js 是否在视图 resize 时重绘 marks（决定重排后墨痕是否陈旧）；`#echo` 的完整显示条件；`crates/core` 导出是否已带墨色标签；划线抽屉当前排序规则；FTS5 是否做繁简 / 异体归一。
- **未取到正文**：Apple Books iOS 27 批注页（429）；Kindle for Web 高亮页（403）；epub.js issue #1347 / #1164（GitHub API 限流）；flomo 官网（JS 渲染）；Readwise 导出格式文档（404）；微信读书 `colorStyle` 的完整枚举；`::highlight()` 在 `forced-colors` 下的规范条文；Readwise 21 套模板的逐套版式（官方只给数量与画幅）。
- **本轮未覆盖**：Medium / Substack Notes / 豆瓣阅读 / 掌阅 / 多看 / 句读 / 纸条 / Blotato / Read.cv / Literal 的选区菜单与卡片模板——**检索受限（Exa 429），未核实故不写**。R13 已核 Readmate（¥18 买断、模板 + 长图 + 出处完整），本轮不重复。
- **未做**：任何真机走查、截图比对或性能测量；本报告全部为文档 / 源码层面结论 + 本项目建议值。

---

## 来源清单

**保留（官方文档 / 一手源码 / 标准）**

- [W3C · CSS Custom Highlight API Module Level 1](https://www.w3.org/TR/css-highlight-api-1/) — 重叠并集、priority、绘制次序、适用属性、Range/StaticRange 取舍、事件 TBD（决策关键）。
- [MDN · `::highlight()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Selectors/::highlight)｜[MDN · CSS Custom Highlight API](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Custom_Highlight_API) — 可用属性清单、`background-image` 被忽略、Baseline 时间、无障碍提醒。
- [caniuse · `::highlight()`](https://caniuse.com/mdn-css_selectors_highlight) — Edge/Chrome 105+、Safari 17.2+、Firefox 149+（140–148 partial）。
- [W3C · Selectors and States（Web Annotation）](https://www.w3.org/TR/selectors-states/) — TextQuoteSelector / TextPositionSelector 定义与版权风险提示。
- [epub.js · API.md（官方文档源码）](https://raw.githubusercontent.com/futurepress/epub.js/master/documentation/md/API.md) — annotations 三型、`sectionIndex`、`show/hide` 未实现。
- [Readwise Docs · Highlights, Tags, and Notes](https://docs.readwise.io/reader/docs/faqs/highlights-tags-notes) — 不支持多色、键盘契约、边界手柄与合并、段落级限制。
- [Readwise Docs · Reviewing Your Highlights](https://docs.readwise.io/highlights/docs/faqs/reviewing-highlights) — 抽样权重、衰减、Mastery 半衰期、质量过滤器误伤 CJK、Review/Scroll 模式、软删除、快捷键。
- [Readwise Docs · Changelog](https://docs.readwise.io/changelog) — 2026-12-18 / 12-11 / 12-04 的高亮与卡片修复、Quote Cards 画幅、全角标点省略号、PDF 高亮色一致。
- [Readwise · Reader Public Beta Update #13](https://readwise.io/reader/update-dec2025) — 选区菜单动态定位、误触高亮、菜单粘滞、8,191 字符上限。
- [Readwise WiseUp! Vol. 96](https://wiseup.readwise.io/wiseup-vol-96/) — Quote Cards 上线、21 套模板。
- [Readwise Docs · Sharing](https://docs.readwise.io/reader/docs/faqs/sharing) — 「Share highlight as image」入口、打印带批注。
- [Kindle Paperwhite 用户指南（官方 PDF，中文）](https://kindle.s3.amazonaws.com/UserGuide/Paperwhite/Kindle_Paperwhite_User_Guide_CN.pdf) — 两套选区菜单、跨页标注、手柄、上标数字笔记、列表最近优先、热门标注下划线、我的剪贴。
- [obsidian-weread-plugin · README](https://github.com/zhaohongxuan/obsidian-weread-plugin)｜[quote-share-cards.md](https://github.com/zhaohongxuan/obsidian-weread-plugin/blob/main/docs/quote-share-cards.md)｜[weread-agent-api.md](https://github.com/zhaohongxuan/obsidian-weread-plugin/blob/main/docs/weread-agent-api.md) — 分享卡工程参数、旧句重逢 / 那年今日、微信读书划线数据模型（MIT，第三方）。
- 本仓 `DESIGN.md`（§2.2 / §2.3 / §4.1 / §4.2 / §4.4 / §5 / §7.1 / §8 第 11、22 项）、`web/src/reader.ts`、`web/src/reader.css`、`web/src/index.html`、`crates/desktop/src/quotecard.rs` — 现状与差距。

**保留（评测 / 社区）**

- [clippings.io · Kindle 标注颜色（2026-09-29）](https://www.clippings.io/zh/kindle-highlight-colors/) — 四色 + 2026-02 第五色、黑白机显示灰、导出丢色、按颜色筛选。
- [blakecrosley.com · Readwise Reader 设计分析](https://blakecrosley.com/guides/design/readwise-reader) — 三个高亮色值（未回源核对）。

**降权 / 未采用**

- Amazon 帮助页 `gp/help`（Kindle for Web 高亮、笔记本）— 403，仅用搜索摘要。
- Apple 支持 iOS 27 批注页 — 本轮 429，沿用 R03。
- epub.js issue #1347 / #1164 — 未取到正文，仅记录标题。
- flomo 官网 — JS 渲染未取到正文。
- 「书摘卡片生成器」类 GitHub 小工具、Inkard / textcard / 妙记文卡等卡片生成站 — 与桌面本地优先产品形态不符，且未回源核对参数，不作为规格依据。
