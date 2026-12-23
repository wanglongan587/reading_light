# R05 · 书房 / 书架页：让「打开就想读」的第一屏（第四轮增量）

> 检索时间：2026-12（本轮）。口径：只写比前三轮**更新、更细、可直接落地**的增量；`docs/research/round3/R02-onboarding-first-30-seconds.md`（首启 / 空态 / 空状态三规则）、`round2/R02-reading-products-2026.md` 已覆盖的结论不重复。
> 证据类型：`[官方文档]` `[一手源码]` `[评测/一手体验]` `[社区反馈]` `[推断]`。
> **检索限制（如实记录）**：本轮 `web_search` 的 Exa 在 4 次查询上返回 429（Readwise 网格、Kavita 封面尺寸、微信读书 iPad、Zotero 7），其余成功；`source_check` 未使用（本轮无争议性数字需要仲裁）。**3 个关键页面未能回原文**：Trusted Reviews（Kindle 新首页，HTTP 403）、Hardcover Letterbooks（403）、Microsoft Edge Add-ons 微信读书增强页（正文 JS 渲染，只取到页脚）。凡未取回原文的一律标「待核实」，不作断言。GitHub PR 页面因匿名 API 限流无法直接取，改用 `patch-diff.githubusercontent.com` 的 `.diff/.patch` 原文（成功）。

---

## 摘要（5 条可执行）

1. **不要改封面比例，要补「宽高比容差带」。** 本轮实测到的四个书架封面框分别是：Apple Books ≈1.40（第三方测量）、微信读书网页 3:4＝1.333（第三方复刻描述，待核实）、Audiobookshelf 库级 1.6、Calibre「保持原始比例」。微光书列 38×52＝**1.368**、续读卡 40×56＝**1.40**，已经落在合理区间中央；真正的缺陷是**所有封面一律 `ObjectFit::Cover` 硬裁**——Audiobookshelf 的做法是「与库比例差 > 0.15 才改 contain，否则拉伸」。给微光加同一条容差带，比换比例收益大得多。
2. **书脊压暗带应按封面宽度的比例封顶，而不是固定 px。** Citadel 在 2026-11 把「左缘 9% 宽、深带 + 白高光」的压暗改成「≤6.3% 宽的浅色 multiply 渐变 + 1–3px 独立边缘高光」，理由是深色带在浅色/文字密集封面上「吃掉画面」。微光 38px 封面上的 3px 固定条＝**7.9% 宽**（40px 续读卡上 3px＝7.5%），且是平涂墨色；把宽度改为 `max(2px, 0.063 × 封面宽)` 即可对齐。
3. **筛选在静止态不可达是当前书房最影响「书一多就找不到」的一条。** `shelf.rs` 只在 `is_searching`（点了「搜索」或已有筛选）时才挂载筛选分段与输入框；Kindle 2026-12 的新书库反过来把 **Downloaded / In progress / Unread 三个筛选常显**。把微光已有的 5 段筛选并入常显工具行，**首屏项数不变**（搜索键与筛选分段是同一行的展开态），但需要修订 DESIGN §1.2 表格的构成措辞。
4. **书列必须虚拟化。** Audiobookshelf 只挂载可见索引、滚动停 500ms 后卸载、每个槽位先渲染同尺寸骨架；GPUI 提供 `uniform_list`（等高行、只渲染视口内）。微光书列是 `v_flex` 全量构造，1000 本书时每帧都要为全部行做布局。
5. **「多久没读」值得进续读卡，但要配关闭开关。** Readwise 在 2026-12-11 给「Last session recap」加了关闭开关，原因是「每次回到书都会弹」；微光的「久别重逢」已有 >72h 判定与「收起一次移除」，但续读卡本身没有任何时间信息，读者无法判断「这本书是不是该先放一放」。

---

## 关键发现

### F1 · Apple Books 阅读卡的一组实测尺寸（本轮最有决策价值的一组）

**结论**：KMReader 在 2026-10-03 合并的 PR #1187 里，为了「对齐 Apple Books」把自家横向阅读卡整体缩小，并把这组测量写进了代码注释与 `LayoutConfig`：

| 项 | 值 | 出处 |
|---|---|---|
| 横向阅读卡宽 | **250pt**（iPhone / iPad / macOS 一致；tvOS 500） | `horizontalCardWidth` |
| 卡内边距 | **8pt**（tvOS 16） | `horizontalCardPadding` |
| 封面与文字列间距 | **= 卡内边距**（8pt），使封面到卡边与到文字等距 | `horizontalCardCoverSpacing` |
| 卡内封面宽 | iPad **48** / iPhone **43** / macOS **45** / tvOS 96 | `horizontalCoverWidth` |
| 卡内封面高 | 注释称 Apple Books 封面「iPad ≈67pt、iPhone ≈60pt」，并明确「Apple Books crops covers to a **narrower-than-√2** frame」 | 注释原文 |
| 标题字号 | **13pt**（iPhone / iPad 一致；tvOS 26） | `horizontalCardFontSize` |
| 次行 / meta 行 | 标题 **−2** / **−3**（注释：Apple Books 的次行下降幅度大于 1pt，约 0.8×） | `horizontalCardSeriesFontSize` / `…MetaFontSize` |
| 尾部配件图标 | 15pt（tvOS 30） | `horizontalCardAccessoryIconSize` |
| 卡圆角 | 12pt | `BookHorizontalCardView.swift` |

**换算**：封面框 h/w ≈ 67/48 = **1.396**（iPad）、60/43 = **1.395**（iPhone）——比 √2（1.414）略窄。文字列高度按「4 行 ≈ 5.2×字号 + 4pt 间距」反推封面高度，使**卡不高于自己的文字列**。
**来源**：<https://github.com/kmworks/kmreader/pull/1187>（diff 原文：<https://patch-diff.githubusercontent.com/raw/kmworks/kmreader/pull/1187.diff>）　**证据类型**：`[一手源码]`（KMReader 自己的常量）+ `[评测/测量]`（对 Apple Books 的测量，**非 Apple 官方文档**）　**置信度**：中（KMReader 侧高；Apple Books 侧为第三方测量，未见 Apple 文档佐证）

### F2 · 微信读书网页书架：第三方一致抱怨「没有分类入口」

**结论**：2026-10-27 一篇掘金文章（作者 huowolf）写他给微信读书网页版写分类扩展的动机：「打开微信读书网页版，想找一本书，滚了半天还在封面里打转。书名和作者小小地缩在下面，手机 App 里分好的组，网页端一个入口都没有。」该扩展提供三种视图（官方分类 / App 书单 / AI 主题）+ 搜索（书名、作者、分类、主题）+ 筛选（全部 / 未读 / 在读 / 读完）+ 排序（最近阅读、书名、阅读进度、阅读时长）+ 分组可折叠且**记住折叠状态**。同一时期另一款 Edge 插件的商店描述称其结果网格「和官方书架长得一样——**1120 宽度下同样 7 列、封面 3:4**」，并在封面左下角加进度角标、左上角加自定义标签角标。
**来源**：<https://juejin.cn/post/7701102801288544292>（正文已取回）；Edge Add-ons 页 <https://microsoftedge.microsoft.com/addons/detail/befnenolfijbpembdidpoofdbdiadpen>（**正文 JS 渲染未取回，仅检索摘要**）　**证据类型**：`[社区反馈]`　**置信度**：中（掘金文章）／**低**（「7 列、3:4」未回原文，**待核实**）

### F3 · Kindle 5.20.x 新书库（2026-12）：标签上移、筛选常显、进度移出封面

**结论**：the-ebook-reader 在 2026-12-08 记录（Kindle Scribe，5.20.3，需服务端开关）：

- 标签系统取代 collections，**书库顶部常显 hashtag 行**，`#All tags` 进入全部标签页（旧版 collections 列表的等价物）；合集现在**带封面**（此前是空白封面）。
- **排序项常显**：「Downloaded / In progress / Unread」始终出现在书库列表上，不再藏在菜单里。
- 已下载的书**不再在封面上打勾**；未下载的书在**封面下方**（列表视图在右侧）显示云图标。
- **封面视图里「Read」与百分比不再叠在封面上，改为显示在封面下方**；列表视图再次移除了「书长」指示（作者称这是第三次移除）；列表视图显示标签而封面视图不显示；列表视图不再显示「文档」指示。
- 作者评价：「封面视图少了叠在封面上的横幅和菜单按钮，更干净；列表视图还可以再改。」
- 仍需手工逐本加标签，**没有自动标签**。
**来源**：<https://blog.the-ebook-reader.com/2026/12/08/kindles-getting-new-tags-features-and-new-look-for-library-view/>　**证据类型**：`[评测/一手体验]`（作者自述在自家设备上看到，附演示视频）　**置信度**：中（单一来源；服务端灰度，版本要求作者自述「不确定」）

### F4 · Kindle 新首页的负面反馈（旁证，未回原文）

**结论**：检索摘要显示 Trusted Reviews 在 2026-10-15 报道「Amazon 正在测试的 Kindle 新首页在测试用户中引发分歧」，标题引用用户原话 "It looks terrible"，并称改动涉及封面呈现方式。**原页 HTTP 403，未取回**，本报告只把它当作「书架改版会招致强烈反对」的旁证，不引用任何具体改动细节。
**来源**：<https://www.trustedreviews.com/news/it-looks-terrible-amazons-supposed-new-kindle-homescreen-is-dividing-users-testing-it-out>　**证据类型**：`[社区反馈·未核]`　**置信度**：低

### F5 · Audiobookshelf 书卡（`LazyBookCard.vue`，一手源码）

**结论**（全部取自源码，逐条可复算）：

| 机制 | 实现 |
|---|---|
| 卡高 | `height` 默认 **192**，实际 `coverHeight = height × sizeMultiplier` |
| 封面宽 | `coverWidth = width \|\| coverHeight / bookCoverAspectRatio`（库级封面比例；`1` 视为方形） |
| 进度 | 封面**底边**一条 `h-1e`，宽 = `coverWidth × userProgressPercent`；完读用 success 色、在读用黄 |
| 悬停 | 整卡 `bg-black/40` 遮罩 + 居中播放/阅读键、右上编辑、左上单选、右下更多 |
| 选择模式 | 遮罩升到 `bg-black/60`，选中加 `border-2` 黄色描边；单选按钮在左上 |
| 图片加载 | `imageReady=false` 时 `opacity: 0`（`transition-opacity duration-300`），底下垫一层**标题文字占位** |
| 无封面占位 | 用标题 + 作者排版出占位封面：标题 >**60** 字符截到 57 + `...`，作者 >**30** 字符截到 27 + `...`；标题 `0.75em`、作者 `0.6em`、内边距 `0.8em`、作者底距 `0.75em` |
| **宽高比容差** | 读 `naturalWidth/naturalHeight`；与库比例差 **> 0.15** 时改 `object-contain` 并铺一层模糊封面背景，否则 `object-fill` 拉伸 |
| 角标 | 右上角系列序号 `#N` 或「N books」；左下角缺失/无效错误 tooltip |

**来源**：<https://github.com/advplyr/audiobookshelf/blob/a87ea327/client/components/cards/LazyBookCard.vue>（raw 已取回）　**证据类型**：`[一手源码]`　**置信度**：高（仓库快照 a87ea327；**该快照的日期未标注，待核实**）
**注**：库级封面比例的**默认值**本轮未核实（另一仓库的 PR 描述称「方形是服务端默认、1:1.6 是标准书本形」，与 `squareAspectRatio` 判据一致但未回原文）。

### F6 · Audiobookshelf 虚拟书架（`LazyBookshelf.vue`，一手源码）

**结论**：

- 每行卡数 `entitiesPerShelf = max(1, floor((书架宽 − shelfPadding) / (卡宽 + 24 × sizeMultiplier)))`；`shelfPadding` 在书架宽 **< 640** 时为 32，否则 64；行高 `shelfHeight = cardHeight + (16 + 隔板 24) × sizeMultiplier`。
- **只挂载可见索引区间**：`getVisibleIndices(scrollTop)` 由 `firstShelfIndex × entitiesPerShelf` 到 `lastShelfIndex × entitiesPerShelf + entitiesPerShelf`；滚动停止 **500ms** 后（`postScroll`）卸载区间外组件。
- 分页取数 `booksPerFetch = entitiesPerShelf × shelvesPerPage`，其中 `shelvesPerPage = ceil(视口高 / shelfHeight) + 2`。
- 滚动速率 **> 5 px/ms** 时改为 25ms 去抖再处理，否则每次 scroll 都处理。
- **未加载的槽位先渲染同尺寸骨架卡**（`bookshelfRow` + `box-shadow-book`），不是空白。
- **Shift + 点击 = 区间多选**；选择模式由「已选数量 > 0」自动进入/退出（`newIsSelectionMode = !!selectedMediaItems.length`）。
**来源**：<https://github.com/advplyr/audiobookshelf/blob/64cbf596/client/components/app/LazyBookshelf.vue>（raw 已取回）　**证据类型**：`[一手源码]`　**置信度**：高（快照日期未标注，**待核实**）

### F7 · Citadel 把封面「书脊压暗」减到 6.3% 宽并改用 multiply（2026-11）

**结论**：PR #286（2026-11-20 提交，2026-11-22 合并）标题即「Lighter book binding on covers, closer to Apple Books」，问题描述写明：「左缘的折痕是相当重的叠加层（**深色带 + 白色高光覆盖前 9%**），在浅色或文字密集的封面上会吃掉画面。」改动：

- 旧：`--ctd-cover-spine-bg` 是 `to right` 渐变，`0%` 处黑 0.55 → `1%` 白 0.4 → … → `9%` 透明。
- 新：书脊层改为一条**浅色**渐变（`#f7f7f7` → … → `#fff`，**止于 6.3%**）并加 `mix-blend-mode: multiply`；**另起一层 `--ctd-cover-edges`** 画 1–3px 的边缘高光：左缘 1px `rgb(110 110 110 / .32)` + 1–2.5px 黑 0.09/0.03；右缘 0.5px 白 0.2；上缘 1px 白 0.35；下缘 1px 黑 0.22。
- 封面圆角 **4px → 2px**（理由：更接近 Apple Books）；封面阴影换成 5 层接触阴影。
**来源**：<https://github.com/everydaythingssoftware/citadel/pull/286>（diff 原文：<https://patch-diff.githubusercontent.com/raw/everydaythingssoftware/citadel/pull/286.diff>）　**证据类型**：`[一手源码]`　**置信度**：高
**对微光的边界**：其**阴影配方不得采纳**（DESIGN §2.2 限 ≤4%）；可采纳的只有「书脊带按宽度比例封顶 + 浅色 multiply 保白 + 独立边缘高光」这一结构。

### F8 · Calibre 封面网格：圆角默认关、自动尺寸保证「至少三张」

**结论**：commit `2dd1114`（2024-05-19）为封面网格新增 `cover_grid_corner_radius`，**默认值 0（不圆角）**，选项提示原文：「A value of 10 looks good with typical cover sizes. Adjust to your preference. A value of zero disables rounding.」；实现方式是用 `QPainterPath.addRoundedRect` 做**裁剪**（`clip_border_radius`）而不是缩放图片。另一 commit `fc49852`（2017-05-11）的说明：「The resizing algorithm ensures that **at least three covers fit along the smaller of the window width/height**.」
**来源**：<https://github.com/kovidgoyal/calibre/commit/2dd1114c5a351b0bae9f9e2208070f23de3bb33e.patch>；<https://github.com/kovidgoyal/calibre/commit/fc49852f18af233920ec8581a9a8ba16302656a8>（仅提交说明，未取 diff）　**证据类型**：`[一手源码]`　**置信度**：高（2dd1114）／中（fc49852 仅摘要）

### F9 · Readwise 官方 changelog：书架页的 6 条 2026-12 事实

**结论**（逐条为官方 changelog 原文要点）：

| 日期 | 条目 | 要点 |
|---|---|---|
| 2026-12-11 | **Ratings on Covers** | 评分以「星 + 分」小徽标加在**封面底部**；列表视图改为作者下方显示星 |
| 2026-12-18 | **Fixed E-ink Lists** | 墨水屏模式下无封面文档与分类小图标几乎不可见 → 给缩略图**加深色描边**、图标加深 |
| 2026-12-11 | **Fixed Custom Lists** | 自定义列表每次重开都退回 Gallery 视图；一次添加约 10 本以上会卡住 → 列表**记住布局**、大批量一次保存 |
| 2026-12-11 | **Last session recap** | 「上次阅读」面板每次回到书都弹 → 在设置里加了**关闭开关**，「View last session」仍可从阅读器菜单进 |
| 2026-12-18 | **Annual Reading Stats** | 年度回顾的封面尺寸可调，**Small → Huge** |
| 2026-12-18 | **Fixed Cover Progress** | 同一本书多格式阅读时，封面进度跟随**最后读的格式** |

**来源**：<https://docs.readwise.io/changelog>（已取回，含上述日期与原文）　**证据类型**：`[官方文档]`　**置信度**：高
**对微光的直接命中**：`GLOW_EINK=1` 时微光把封面材质**全部关掉**（`cover_materials`），但没有为墨水屏补「缩略图描边」——Readwise 的修法说明这不是可选项。

### F10 · Kavita：卡片尺寸可调至今是未实现的需求

**结论**：2026-06-02 的讨论 #4737 请求「分区卡片尺寸可调」，理由原文：「更小的卡片能在一屏放更多、浏览更快，但有些用户为了封面可见性 / 可访问性更偏好大卡片」；建议「像 Plex 那样的滑块或 Small / Medium / Large / Extra Large 几档预设」。该条目**仍是 idea，未实现**。另有 issue #4156 记录「封面尺寸设为 Extra Large 后过一段时间自动退回 Default」。
**来源**：<https://github.com/Kareadita/Kavita/discussions/4737>（已取回）　**证据类型**：`[社区反馈]`　**置信度**：高（原文）／中（"未实现"为检索摘要推断）

### F11 · 批量操作在 2026-12 是书架的默认能力

**结论**：yomitomo v0.19.0（2026-12-21 发布）新增「多选模式 + 浮动批量操作条」，可跨页或跨合集选择条目，批量**加入合集 / 移出合集 / 置顶或取消置顶 / 删除本地条目**，并「安全跳过只读的微信读书记录」。BookOrbit 的表格视图把「编辑、排序、筛选、批量操作」放在同一页，行右键菜单可达。
**来源**：<https://github.com/xingkaixin/yomitomo/releases>；<https://bookorbit.app/table-view/>　**证据类型**：`[一手源码/官方文档]`（yomitomo release notes、BookOrbit 文档）　**置信度**：中（两者均为第三方/小众项目，BookOrbit 页仅检索摘要）

### F12 · 微信读书生态的第三方复刻：状态泳道 + 更大封面 + 多视图

**结论**：Obsidian 微信读书插件的 release notes 记录：3.9.13（2026-12-13）把书架按「正在阅读 → 尚未阅读 → 已读完」分泳道、**封面加大到 84×120**、每本下方显示进度条 + 百分比（未开始＝0%）、未读按分类筛选；3.8.1 恢复「卡片视图」，工具栏可在「卡片 / 封面 / 拟物书架」间切换，**文件夹卡片左侧最多三张封面错位叠放、最新一本在最上**，旧版保存的「列表」视图自动打开为卡片视图。3.9.14（2026-12-14）另记：「书架接口本身不返回进度字段，此前除读完标记外一律显示『未读 0%』」。
**来源**：<https://github.com/zhaohongxuan/obsidian-weread-plugin/releases>　**证据类型**：`[社区反馈]`（第三方插件的自述，**不是微信读书官方规格**）　**置信度**：中

### F13 · GPUI 的虚拟列表能力（决定「书列虚拟化」可行性）

**结论**：`uniform_list` 的文档写明「renders only the rows in the viewport. It measures one row, then places every row at `index * height`, so it never runs layout on rows that are off screen. Use `list` when rows have different heights.」；`list` 用 `SumTree` 记录尺寸，「allowing efficient random access, insertion, deletion, and vertical scrolling across thousands or millions of elements」；官方指南建议「短列表直接渲染全部子元素；等高多行用 `uniform_list`；高度不同或会变用 `list`（渲染视口 + 配置的 overdraw）」。
**来源**：<https://docs.rs/gpui/latest/gpui/struct.UniformList.html>；<https://docs.rs/gpui-ce/latest/src/gpui/elements/uniform_list.rs.html>；<https://deepwiki.com/zed-industries/gpui/3.4-list-uniformlist-and-virtualized-scrolling>　**证据类型**：`[官方文档/一手源码]`　**置信度**：高（框架事实）／**本仓库锁定的 gpui 版本是否暴露这两个元素：待核实**

---

## 可直接落地的规格

### S1 · 书房页组件规格表

「层级」= 视觉与焦点优先级（1 最高）。所有尺寸为逻辑 px，均在 DESIGN §2.2/§2.3 令牌范围内，不新增颜色。

| 组件 | 尺寸 | 层级 | 状态 | 交互 | 可访问性 |
|---|---|---|---|---|---|
| **续读纸页卡** `continue-reading-strip` | 宽 100%（内容最大 1160），`px_6 py_5 gap_4`，圆角 8；封面 40×56；标题 20/600 衬线；作者·章节 13 muted；摘录 ≤176 字、16px/1.8、左侧 2px accent 45% 竖线；底部 140×3 进度条 + 状态文字 + 主键「接着读」 | 1 | 有位置 / 位置失效（`shelf-invalid-resume-notice`）/ 无位置（不渲染） | 整卡 hover 预热阅读器；右击＝书目更多；主键回存档 CFI | 主键是唯一 `primary`；更多键 32×32 + `aria_label`「书目更多操作：书名」 |
| **示范卡** `shelf-empty-state` | 同上卡体；示范首段 120–180 字；状态说明 13 muted；底部学习线索 + 3–4 个动作 | 1（仅空库/首启） | 空库 / 首启（`first_run` 隐藏「浏览公版馆」以守住 6 项） | 「读这一段」装入随包示范书并打开 | 状态说明必须是**文本**（不是图片），供读屏播报「这是空态不是加载中」 |
| **书列行** | `min_h 64`、`px_3 py_2 gap_3`、行间距 8；封面 38×52；标题 14/600；meta 行 13 muted（作者 + ≤2 个 `#tag` + 来源徽标）；右侧状态文字 13 muted | 2 | 默认 / hover（accent 50% 边框 + hover 底）/ 选中（**新增**，见 S5） | 整行左区为唯一打开目标；右击与「更多」进书目菜单；hover 280ms 后预热 | 行 `role=button` + `aria_label`＝书名·作者·来源·未核验提示；封面 `aria-hidden` |
| **封面** | 38×52（行）/ 40×56（续读卡），圆角 6，**h/w = 1.368 / 1.40** | 3 | 有图 / 加载中 / 无图（首字 + 主题封面色 + 书脊条） | hover 只改 `opacity .92` | 装饰性，`aria-hidden`；无图时首字不单独播报 |
| **书脊进度标** | 4×52 竖条，圆角 2，底色 text 12%，自下而上按真实进度填 accent | 3 | 0%（未记录进度）/ 部分 / 100% | 无（不可点） | 进度百分比以**文字**形式出现在行内或封面下方，颜色不是唯一提示 |
| **筛选分段** | 容器 `p_1 gap_1` 圆角 8；每段 `min_h 30 px_2p5 py_1` 圆角 6；13px | 2 | 全部 / 在读 / 想读 / 已完读 / 搁置 | 点击切换；**建议常显**（S3） | 目前**无 role/aria**——建议补 `role="radiogroup"` + 每段 `role="radio"` + `aria_checked` |
| **搜索** | 输入框宽 220；触发键 ghost + 图标 | 2 | 收起 / 展开（自动聚焦） | 书名 / 作者 / 标签子串（当前 `to_lowercase().contains`） | 展开后焦点进输入框；关闭后焦点回 `self.focus` |
| **导入 / 找书** | 主按钮高 36；hero 卡存在时导入降为 outline | 2 | 常态 / `busy` 禁用 | `Ctrl+O` 导入；拖入窗口 | 文本按钮，非纯图标 |
| **找书标签条** | 5 项，`gap_5`，每项 `min_h 44 min_w 44`，选中下划线 2px | 2（仅展开态） | roving tabindex：选中 `tab_index(0)`，其余 −1 | 点击 / ← →（动作层）/ Home / End | `role=tablist` + `role=tab` + `aria_selected` + `aria_label`（已实现） |
| **筛空态** `shelf-filter-empty-state` | `py_10 px_6`，44px 圆底 + 18px 图标，标题 17/600 + 说明 14 + 主键「重置筛选」 | 2 | 仅 `is_filtering && filtered_books.is_empty()` | 一键重置 | 图标 `aria-hidden`；说明文本承担语义 |
| **书目更多菜单** | 由 32×32 `Ellipsis` 触发 | 3 | — | 改元数据 / 换封面 / 导出笔记 / 删除 | `aria_label` 含书名 |
| **隐私便签**（首启） | 右上角可关闭 | 2（仅首启） | 显示 / 关闭后写 `privacy_seen` | 关闭即消失 | 计入首启 6 项预算 |

### S2 · 封面规格 v2（容差带 + 书脊带比例化 + 占位）

```text
封面框（不变）：书列 38×52，续读卡 40×56，圆角 6px（COVER_RADIUS）
宽高比容差带（新增）：
  ar = naturalHeight / naturalWidth
  if |ar − 框比例| ≤ 0.15   → ObjectFit::Cover（现状行为，硬裁）
  else                      → ObjectFit::Contain + 底色 = 该书的主题封面色（cover_colors[i % 4]）
                              上下留边用同一底色，不加模糊背景（避免与「禁止发光投影 / 渐变堆叠」冲突）
书脊带（改）：宽度 = max(2px, round(0.063 × 封面宽))
  38px → 2.4px（现状 3px = 7.9%）；40px → 2.5px（现状 3px = 7.5%）
  颜色：text 4% 不透明度平涂（≤4% 硬上限不变）
  若 GPUI 支持混合模式，改用浅色 + multiply 以保住浅色封面的白底（待核实，见缺口）
  另加 1px 纸色内缘高光（对应 Citadel 的 --ctd-cover-edges），强度 ≤4%
占位（新增）：图片未就绪时渲染「主题封面色 + 书脊条 + 书名首字」，与无封面兜底完全一致
  → 加载完成前后的视觉差异为 0，不需要骨架、不需要呼吸动画
悬停（不变）：只改 opacity 0.92；不加位移、不加投影、不加 3D 倾斜
```

**不采纳**：Citadel 的 5 层接触阴影（>4%）；ABS 的封面底边进度条（DESIGN §3.1「封面无覆盖物」）；ABS 的模糊封面背景；Readwise 的封面底部评分徽标（徽章禁令）；Calibre 的「默认不圆角」。

### S3 · 筛选常显 + 排序（预算内）

| 项 | 规格 |
|---|---|
| 构成改写 | 书房默认 6 项由「菜单、接着读、书列、搜索、导入、找书」改为「菜单、接着读、书列、**搜索与筛选**、导入、找书」——**项数不变** |
| 筛选常显条件 | `!empty_library && shelf_tab == Library && !is_discovering`（现状是 `is_searching`） |
| 排序 | 默认「最近打开」；可选「书名 / 进度 / 加入时间」；排序控件**只在搜索条展开态出现**，不常驻、不占首屏项 |
| 排序实现 | 渲染前对 `filtered_books` 排序（现状完全不排序，见差距表） |
| 筛空 | 保留现有 `shelf-filter-empty-state` + 「重置筛选」 |
| 依据 | F3（Kindle 把三项筛选常显）、F2（微信读书网页版缺分类入口导致「滚半天」） |
| **需修订规格** | DESIGN §1.2 表格「书房 6」构成措辞；§3.1「找书、搜索或筛选中」一行需补「筛选常显时切片不收起」 |

### S4 · 书列虚拟化（≥ 200 本时启用）

| 项 | 规格 |
|---|---|
| 元素 | `gpui::uniform_list`（行等高）；行高 = 64 + 8 间距 = **72**；overdraw 视口上下各 1 屏 |
| 挂载 | 只构造视口内行；封面图只在挂载行请求 |
| 占位 | 未挂载槽位不渲染（GPUI 自行处理），**不得**出现空白跳动：首帧先算 `total × 72` 的滚动高度 |
| 阈值 | 书数 < 200 时保留现有 `v_flex` 全量构造（避免为小库引入回归） |
| 验收 | 1000 本：首帧布局 ≤ 1 帧；滚动 60fps；静止态 `motion_frame_requests` 增量为 0；`debug_selector` 计数类 ui-test 需按「挂载行」重写 |
| 依据 | F6（ABS）、F13（GPUI） |

### S5 · 批量操作（进入式，不常驻）

| 步 | 规格 |
|---|---|
| 入口 | 书目更多菜单 →「选择多本」；**不新增常驻控件** |
| 选择态 | 行左侧出现 32×32 单选位（透明命中区 44×44）；Shift+点击＝区间选择（参照 F6）；选中行加 2px accent 描边（不是黄色） |
| 批量条 | 顶部**一行状态条**（不是浮动胶囊、不是统计条）：「已选 N 本 · 移入标签 · 改状态 · 删除 · 取消」；`role="status"` + `aria-live="polite"` 只播报条数变化 |
| 退出 | `Esc` 一次退出并清空选择（进 §1.2 的 Esc 栈，不与其他层抢） |
| 危险操作 | 删除走明确动词确认 + 5 秒撤销（沿用 §3.3 删除契约） |
| **需修订规格** | DESIGN §1.2「激活后出现的次级工具失焦即退」——批量条是有意的持续态，须登记为例外；§3.1「书列每行一个打开目标」需补「选择态下每行两个目标（单选 + 打开）」 |

### S6 · 三套布局提案

**A · 零书（`state.books.is_empty()`）——首屏 6 项**

```text
┌ 菜单 ─────────────────────────────────────────────── 隐私便签 ┐
│  ┌ 示范卡（px_6 py_5，圆角 8，纸面）──────────────────────────┐ │
│  │ 20/600 衬线  示范短篇标题                                │ │
│  │ 13 muted    作者                                          │ │
│  │ 16/1.85 衬线  真实首段 120–180 字（版心 ≤ 680）           │ │
│  │ 13 muted    「书房还是空的。这一段是随程序附带的示范短篇。」│ │
│  │ ─────────────────────────────────────────────────────── │ │
│  │ 13 muted 拖入提示        [读这一段*] [载入公版示例] [导入]│ │
│  └──────────────────────────────────────────────────────────┘ │
└───────────────────────────────────────────────────────────────┘
* = 唯一 primary；首启时把「浏览微光公版馆」换成隐私便签以守住 6 项（现状已实现）
```
**不变量**：无插画、无封面墙、无推荐、无统计；示范首段是**可读原文**而不是 decoration。

**B · 只有一本（有可恢复位置）——首屏 4 项**

```text
┌ 菜单 ─────────────────────────────────────────────────────────┐
│  ┌ 续读纸页卡 ──────────────────────────────────────────────┐ │
│  │ [40×56 封面] 20/600 书名                        [⋯ 32×32] │ │
│  │              13 muted  作者 · 当前章                        │ │
│  │              ┌ 13 muted 来源标签（最近划线 / 章节 / 摘要）  │ │
│  │              │ 16/1.8 衬线 真实原文 ≤176 字                │ │
│  │              └                                             │ │
│  │ ──────────────────────────────────────────────────────── │ │
│  │ 140×3 进度条 + 42%          [接着读*]                       │ │
│  │ 13 muted 相对时间（新增，见 S7）                            │ │
│  └──────────────────────────────────────────────────────────┘ │
│  [搜索] [找书]                                    [导入书籍]    │
│  ┌ 书列（仅这 1 本，不补第二张卡）──────────────────────────┐ │
│  └──────────────────────────────────────────────────────────┘ │
└───────────────────────────────────────────────────────────────┘
```
**不变量**：不补第二张书卡；进度不伪造（未记录进度显示 0%）。

**C · 多本（≥ 2 本且有续读点）——首屏 6 项**

```text
┌ 菜单 ─────────────────────────────────────────────────────────┐
│  续读纸页卡（占 0.60H，与 A/B 同构）                           │
│  ──────────────────────────────────────────────────────────── │
│  [搜索] [找书]   [全部|在读|想读|已完读|搁置]      [导入书籍]   │  ← 筛选常显（S3）
│  ┌ 行 64 ───────────────────────────────────────────────────┐ │
│  │ ▌[4×52 书脊进度][38×52 封面] 14/600 书名        13 状态   │ │
│  │                              13 muted 作者 #tag #tag 来源 │ │
│  └──────────────────────────────────────────────────────────┘ │
│  ┌ 行 …（uniform_list，72px 节距，≥200 本时虚拟化）──────────┐ │
└───────────────────────────────────────────────────────────────┘
```
**不变量**：当前书在书列中去重（现状已实现）；720px 高至少露出一行藏书；宽屏不加项。

### S7 · 续读卡的「多久没读」一行（配关闭开关）

| 项 | 规格 |
|---|---|
| 文案 | 13 muted，≤ 40 字：「3 天前停在这里」/「昨天停在这里」/「今天读过」；> 72 小时时用「很久没翻了」 |
| 位置 | 续读卡底部进度行下方一行，不新增控件 |
| 数据 | 本次打开前最后阅读时间（§3.2「久别重逢」已在读同一字段） |
| 开关 | 「设置 → 通用与快捷键」加一个二值开关，默认开；关闭后该行与「久别重逢」自动展示**一起**关闭 |
| 依据 | F9（Readwise 2026-12-11 给 Last session recap 加开关） |
| **需修订规格** | DESIGN §3.1 表格首行「书名、当前章、上次停留处真实连续原文」需补「最后阅读时间」；它不是今日分钟 / 连续天数 / 统计条，不触禁令 |

---

## 落地候选 Top 5

| # | 名称 | 一句话 | 落点 | 成本 | 风险 | 是否需修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | **封面容差带 + 书脊带比例化** | 差 > 0.15 的封面改 contain + 主题底色；书脊带宽度从 3px 改为 `max(2px, 0.063×宽)` | `crates/desktop/src/app/shelf.rs` 书列封面（≈1240–1300）、续读卡封面（≈700）、`cover_craft`（4293–4332）、`COVER_RADIUS` 常量 | 小 | GPUI 是否支持混合模式待核实；不做混合则只降宽度 | **否**（§2.2 已允许 ≤4% 与 6px） | 强（F5 一手源码 + F7 一手源码 + F1 测量） |
| 2 | **筛选分段常显 + 排序** | 把 5 段筛选从「点了搜索才出现」改为书列非空时常显，并补排序 | `shelf.rs` 的 `shelf-search-bar` 挂载条件（≈1790–1830）、`filtered_books` 构造（≈560–600） | 中 | 首屏项数需重新计数并更新 ui-test 断言 | **是**（§1.2 表「书房 6」构成措辞；§3.1「找书、搜索或筛选中」一行） | 强（F3 一手体验 + F2 社区反馈） |
| 3 | **书列虚拟化** | ≥200 本时改 `uniform_list`，行高 72，只构造视口内行 | `shelf.rs` 的 `books` 构造（≈1215–1470） | 中 | 锁定 gpui 版本是否暴露 `uniform_list` 待核实；`debug_selector` 计数类 ui-test 需重写 | 否 | 强（F6 一手源码 + F13 官方文档） |
| 4 | **续读卡「多久没读」+ 关闭开关** | 底部加一行相对时间，设置里可关 | `shelf.rs` 续读卡底部（≈1090–1140）、设置页 | 小 | 时间字段缺失/时钟倒退时的口径（§3.2 已有判据可复用） | **是**（§3.1 表格首行） | 中（F9 官方 changelog 佐证「自动回顾需要开关」，时间行本身是推断） |
| 5 | **进入式多选批量条** | 书目更多 →「选择多本」，Shift 区间选择，顶部一行状态条 | `shelf.rs` 书列行 + 新增选择态；Esc 栈 | 大 | 与「不新增常驻控件」「每行一个打开目标」正面相关；Esc 层级需裁决 | **是**（§1.2 次级工具失焦即退的例外；§3.1 每行一个打开目标） | 中（F6 + F11） |

---

## 与现有实现的差距（对照 DESIGN.md v2.4 + v2.5 就地修订与代码路径）

| 规范 / 外部证据 | 微光现状（本轮实读） | 差距 | 建议 |
|---|---|---|---|
| DESIGN §3.1「书名**至多两行**」 | `shelf.rs:1420–1427` 标题用 `text_ellipsis()`，**单行截断** | 规格允许两行，实现只给一行；长书名被过早截断 | 改为 `line_clamp(2)`，行高随之从 64 放宽到 72（与 S4 的 72px 节距一致） |
| DESIGN §3.1「书列按…排序」未明说；R02 称「按最近打开排序（已实现）」 | `shelf.rs` 的 `filtered_books`（≈560–600）**只过滤不排序**，直接沿用 `store.state.books` 顺序 | 渲染路径无排序；**store 侧是否按最近打开重排本轮未核实**（R02 的断言待核实） | 先核实 `crates/core/src/store.rs` 的书序，再决定排序控件是否必要 |
| F3：Kindle 把筛选常显 | `shelf.rs:1790–1830` 的 `shelf-search-bar`（含 `filter_segments`）**仅在 `is_searching` 时挂载** | 静止态下无法按状态筛选，必须先点「搜索」 | 候选 2 |
| F5：ABS 宽高比容差 0.15 | 书列封面 `img(...).w(38).h(52).object_fit(ObjectFit::Cover)`（≈1240）、续读卡 40×56 同 | **无容差带**：方形 / 超宽封面被硬裁掉边缘 | 候选 1 |
| F7：Citadel 书脊带 ≤6.3% 宽 + multiply | `cover_craft`（4293–4332）左缘固定 `w(px(3.))` + `text` 4% 平涂；外侧 14×14 暖晕 4%（`COVER_WARM_ANCHOR = 0xd8a65a`） | 38px 封面上 3px = **7.9%**，40px 上 7.5%；无边缘高光层；无 multiply | 候选 1 |
| F5：图片未就绪时垫占位 | 兜底封面（主题色 + `cover_spine_strip` + 首字）**只在 `book.cover` 为 None 时**渲染；有封面但未加载完成时无占位 | 加载前后有可见跳变 | 候选 1（占位段） |
| F6 / F13：只构造视口内行 | `shelf.rs` 的 `books` 是 `v_flex`，**全量构造每一行**（含 hover / 右击 / aria / 3 个 listener） | 1000 本时每帧全量布局；封面图一次性全部请求 | 候选 3 |
| F6 / F11：Shift 区间多选 + 批量条 | 无任何多选或批量能力 | 移标签 / 改状态 / 删除只能逐本进「更多」 | 候选 5 |
| F9（2026-12-18）：墨水屏给缩略图加描边 | `cover_materials()`（≈4230）在 `GLOW_EINK=1` 时**关闭全部封面材质**，且没有任何墨水屏专用补偿 | 墨水屏下封面与纸面的边界可能不可辨（Readwise 明确修过同类问题） | 在 `GLOW_EINK` 分支加 1px `text` 12% 描边（结构线，符合 §2.2 分隔线口径） |
| DESIGN §3.1「封面无覆盖物」 | 书脊进度标是封面**旁边**的独立 4×52 竖条（≈1300–1320），不叠在封面上 | **已合规**，与 Kindle 2026 的方向一致、与 ABS 相反 | 保持 |
| DESIGN §1.2 书房 6 项 | 常规态：菜单 / 续读卡 / 书列 / 搜索 / 找书 / 导入 = 6；空库 6；首启 6（`first_run` 隐藏「浏览公版馆」） | 合规；S3 需重新计数 | 候选 2 须同步更新契约 §1 |
| DESIGN §2.2 圆角 6–8px | `COVER_RADIUS = 6.`、卡圆角 8、筛选分段 6、图标键 6 | 合规；Citadel（2px）与 Calibre（默认 0）都更方，**不跟随** | 保持 |
| DESIGN §2.3「辅助 13/500，首屏不小于 13px」 | `online_spine_tag` 用 `text_size(px(10.))`（非首屏，书海结果行） | 书海行内 10px 低于 12px 下限（§2.3「其余不小于 12px」） | 顺带修：10 → 12 |
| F9（2026-12-11）：列表记住布局 | 微光书列只有一种形态，无视图切换 | 无需跟随（DESIGN 禁止等大网格与第二套推荐） | 不做 |

---

## 矛盾与缺口

**矛盾（记录不调和）**

1. **「标准封面比」没有共识**：Apple Books ≈1.40（F1，第三方测量）、微信读书 3:4＝1.333（F2，待核实）、Audiobookshelf 库级 1.6（F5）、Calibre 保持原始比例（F8）。微光 1.368 / 1.40 恰在中间。**结论是不改比例、只加容差带**——但这本身是研究者推断，不是任何来源的原话。`[推断]`
2. **进度放哪**：Kindle 2026 把「Read / 百分比」移出封面、放到封面下方（F3）；Audiobookshelf 把进度条叠在封面底边（F5）。DESIGN §3.1「封面无覆盖物」站 Kindle 一侧，Readwise 的评分徽标也叠在封面底部（F9）。三方做法互斥，微光现有实现（封面旁独立竖条）是第四种，**不要因为外部证据改动它**。
3. **圆角方向相反**：Citadel 为贴近 Apple Books 把 4px 降到 2px（F7）、Calibre 默认 0（F8）；微光 6px 是 DESIGN 的纸面品牌决定。外部证据在此**不适用**。
4. **封面尺寸可调 vs 宽屏不加项**：Kavita 用户长期要 S/M/L/XL 预设（F10）、Readwise 年度回顾给 Small→Huge（F9）；DESIGN §1.2 明确「宽屏不加项、不新增常驻控件」。**记录冲突，不建议做滑块**。
5. **Kindle 自身的新旧两版都被骂**（F3 作者称封面视图更干净、列表视图更差；F4 报道新首页被部分用户称 "It looks terrible"，未回原文）：改书架是高风险区，改动应可回退。

**缺口（本轮未能核实）**

1. **微信读书网页书架「1120 宽 7 列、封面 3:4」**：Edge Add-ons 页正文 JS 渲染未取回，仅有检索摘要 → **待核实**。
2. **Trusted Reviews 的 Kindle 新首页报道**：HTTP 403 → 只作旁证，不引用细节。
3. **Hardcover 的 Shelf / Card / Table 三视图与 Letterbooks 排序能力**：403 未取回 → 本报告不对 Hardcover 作任何断言。
4. **Audiobookshelf 两个源码快照（a87ea327 / 64cbf596）的日期**：仓库快照未标日期 → **待核实**；其库级封面比例的**默认值**（方形还是 1.6）同样待核实。
5. **本仓库 `store.state.books` 的排序规则**（是否按最近打开重排）：本轮只读到 `shelf.rs` 渲染路径，**未读 `crates/core/src/store.rs`** → R02 的「书列按最近打开排序（现状已实现）」**待核实**。
6. **本仓库锁定的 gpui 版本是否暴露 `uniform_list` / `list`**：未查 `Cargo.lock` → **待核实**（docs.rs 上 `gpui` 与 `gpui-ce` 均有）。
7. **GPUI 是否支持 `mix-blend-mode` 一类混合模式**：未核实 → 候选 1 的 multiply 变体待定。
8. **`store.install_sample()` 的实际行为**（R02 缺口 1）：本轮仍未核实；它决定「零书空态」在真实首启是否可达。
9. **Kindle 5.20.3 新书库的精确版本要求与灰度范围**：作者自述「不确定从哪一版开始」，服务端开关 → **待核实**。
10. **Apple Books 数字的官方佐证**：F1 全部来自第三方测量，Apple 无公开文档 → 只能作量级参考。
11. **Zotero 7 / Panels / Yomu / Komga / BookFusion / 多看 / 豆瓣阅读 / Literal.club / Oku.club / StoryGraph 的书架页**：本轮检索配额不足或无一手来源，**均未取得证据，不作任何断言**。

---

## 来源清单

**保留（一手 / 官方 / 直接相关）**

- KMReader PR #1187 diff <https://patch-diff.githubusercontent.com/raw/kmworks/kmreader/pull/1187.diff> — Apple Books 阅读卡尺寸与封面框比例的唯一具体数字来源
- Audiobookshelf `LazyBookCard.vue` <https://github.com/advplyr/audiobookshelf/blob/a87ea327/client/components/cards/LazyBookCard.vue> — 封面容差带、占位、悬停/选择态、进度条
- Audiobookshelf `LazyBookshelf.vue` <https://github.com/advplyr/audiobookshelf/blob/64cbf596/client/components/app/LazyBookshelf.vue> — 虚拟化参数、骨架、Shift 区间多选
- Citadel PR #286 diff <https://patch-diff.githubusercontent.com/raw/everydaythingssoftware/citadel/pull/286.diff> — 书脊带 9% → 6.3%、multiply、边缘高光层、圆角 4→2
- Calibre commit `2dd1114` patch <https://github.com/kovidgoyal/calibre/commit/2dd1114c5a351b0bae9f9e2208070f23de3bb33e.patch> — 封面网格圆角默认 0、裁剪式实现
- the-ebook-reader《Kindles Getting New Tags Features, and New Look for Library View》（2026-12-08）<https://blog.the-ebook-reader.com/2026/12/08/kindles-getting-new-tags-features-and-new-look-for-library-view/> — 标签上移、筛选常显、进度移出封面
- Readwise Changelog <https://docs.readwise.io/changelog> — 2026-12-11 / 12-18 六条书架相关事实
- Kavita discussion #4737 <https://github.com/Kareadita/Kavita/discussions/4737> — 卡片尺寸可调需求原文
- 掘金《书一多就找不到？我给微信读书网页版写了个分类扩展》（2026-10-27）<https://juejin.cn/post/7701102801288544292> — 微信读书网页版无分类入口的一手用户叙述
- GPUI `UniformList` 文档 <https://docs.rs/gpui/latest/gpui/struct.UniformList.html>、`uniform_list.rs` 源码 <https://docs.rs/gpui-ce/latest/src/gpui/elements/uniform_list.rs.html>、DeepWiki《List, UniformList and Virtualized Scrolling》<https://deepwiki.com/zed-industries/gpui/3.4-list-uniformlist-and-virtualized-scrolling>
- yomitomo releases <https://github.com/xingkaixin/yomitomo/releases>（v0.19.0，2026-12-21）— 多选 + 浮动批量条
- Obsidian 微信读书插件 releases <https://github.com/zhaohongxuan/obsidian-weread-plugin/releases> — 第三方复刻的泳道 / 84×120 封面 / 三视图（仅作趋势）

**本仓库实读（源码与规格）**

- `crates/desktop/src/app/shelf.rs`（4629 行，本轮实读 1–1830、3800–4629）：`shelf()` 全路径、`filtered_books`、`continue-reading-strip`、`shelf-empty-state`、`shelf-invalid-resume-notice`、书列行、`filter_segments`、`shelf-search-bar`、`cover_craft`（4293–4332）、`cover_materials` / `COVER_WARM_ANCHOR` / `COVER_RADIUS`、`online_spine_tag`、`shelf_cover_craft_tests`
- `DESIGN.md`（v2.4 首行 + v2.5 就地修订）：§1.2 首屏预算、§2.2 封面工艺与圆角/分隔线、§2.3 排版与控件、§3.1 书房、§3.2 久别重逢
- `docs/research/round3/R02-onboarding-first-30-seconds.md` — 空状态三规则、首启时间轴（本轮不重复）

**降权 / 未采用**

- Trusted Reviews（Kindle 新首页）— 403，未核，仅旁证。
- Hardcover《Introducing Letterbooks》与 roadmap 条目 — 403 / 仅检索摘要，不作断言。
- Microsoft Edge Add-ons「微信读书增强」页 — 正文 JS 渲染未取回，「7 列 / 3:4」不作断言。
- `advance.automator.ai`《Exploring the apple books app design and ecosystem》— 疑为 AI 生成稿，无一手依据，弃用。
- `uiskillbook.com` / `awesome-ios-design-md` 的 Kindle 设计系统稿 — 第三方推测性描述，与一手体验（F3）冲突，弃用。
- `ixd.prattsi.org` Apple Books 设计批评（2022）、MacStories / TidBITS / iMore（2018）— 版本过旧，仅作背景。
- `webzooo.com` / `dezzayn.com` / `saasframe.io` 的 UI 画廊页 — 无具体数值，弃用。
- `weread-shelf-grid` / `weread-bookshelf` 等个人可视化项目 — 生成式封面，非微信读书官方呈现，弃用。
- BookOrbit 文档页 — 仅检索摘要，保留为弱旁证。
