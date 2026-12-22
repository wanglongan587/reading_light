# R08 · 中英混排排版与字体工程：2026 可用能力与最终字体方案（Round 3 增量）

> 检索时间：2026-12-18/19（浏览器版本、caniuse、MDN BCD、GitHub 仓库状态均为当日实测抓取）。
> 本报告只写**第三轮增量**：不重复 `docs/research/round2/R05-cjk-typography-css.md` 已给出的 clreq 数字、text-spacing-trim 基本支持面、字体许可分层结论；只补**更新的事实、更细的数字、没被覆盖的角度、可直接落地的规格**。
> 代码事实来源（本次只读复核）：`web/src/reader.ts` 的 `styles()`（约 1170–1195 行）、`syncIframeCssVars()`（约 1152 行）、`syncIframeFont()`（约 1465 行）、`web/src/reader.css`、`DESIGN.md` §2.3 / §2.4（2026-12-19 就地新增）。

---

## 摘要（5 条以内，可执行）

1. **引擎基线变了**：WebView2 Evergreen 稳定版 = **159.0.4402.55（2026-12-15）**，Preview 160，2 周一版。据此可以白拿 `text-spacing-trim`（123+）、`text-box-trim/edge`（133+，但**不支持 inline 元素**）、`hyphenate-limit-chars`（109+）、`scrollbar-gutter`（94+）；`text-autospace` 与 `hanging-punctuation` 仍然**零支持**（caniuse 明确标 Chrome 一直未支持到 162）。
2. **默认字体必须钉版本或关挤压**：霞鹜文楷最新是 **v1.530（2026-10-18）**，其 `chws` 越界缺陷 issue #192 **至今 OPEN**（最后回复 2026-12-12），作者只打算把三连标点的 `-250` 改成 `-50`，`？` 越界明确「暂不修复」。**Chromium 不应用字体默认声明的 `halt`，却会应用默认声明的 `chws`** —— 这是选择「关 `chws`」而不是「关 `halt`」的关键机制事实。
3. **字体方案定稿**：正文中文 = **思源宋体 SC（Source Han Serif 2.003，OFL）**；正文拉丁 = **Newsreader（opsz 6–72 / wght 200–800，OFL）**；UI 中文 = 系统无衬线（微软雅黑 UI / 苹方 / Noto Sans CJK SC），UI 拉丁 = **Geist（wght 100–900，OFL）**；等宽 = **JetBrains Mono（wght 100–800，OFL）**，CJK 代码回退到 Sarasa Mono SC（OFL）。**Windows 上禁止内嵌 CFF2 可变字体**（思源宋体官方 release 明文警告旧版 Win10/11 会造成文字损坏），可变字重一律用 TTF VF。
4. **内嵌字体的合规红线**：霞鹜文楷 OFL 明确允许「嵌入软件或 APP、与任何软件捆绑再分发」（须附 OFL.txt），但**子集化属于修改版**，保留名称为「霞鹜 / 落霞孤鹜 / LXGW」；README 只对「网页端渲染优化的子集化/格式转换且不作为可安装桌面字体公开下载」开了保留名称特例 → **内嵌子集一律改名**（如 `GlowKai`），并使用官方为嵌入准备的 **Lite 版**。
5. **立刻可做的三件事**（都只改 `web/src/reader.ts` / `web/src/reader.css`）：① `syncIframeFont()` 的 `@font-face` 补 `format()` + `font-display` + `unicode-range`（现在只有 `src:url()`）；② `styles()` 补 `line-break:strict`、`text-spacing-trim:space-all`、`font-synthesis:none`；③ `reader.css` 的 `--font` 拆成 CJK / 拉丁两族（现在拉丁 Newsreader 根本没进栈）。

---

## 关键发现

### 1. WebView2 Evergreen 当前版本与节奏
- **结论**：稳定版 Runtime **159.0.4402.55（2026-12-15）**，158.0.4370.33（11-21）、157.0.4341.42（11-06）；Preview 160；发布节奏 2 周，与 Edge 同步；可加载 WebView2 的最低版本仍是 86.0.616.0。
- **来源**：<https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/runtime/>（页面 updated_at 2026-12-18）
- **证据类型**：官方文档｜**置信度：高**

### 2. `text-autospace`：Chromium 至今零支持（与 R05 记录的状态相比，caniuse 已改口）
- **结论**：caniuse 的 `wf-text-autospace` 现在把 **Chrome 4–162 全部标为 Not supported**，Edge 12–159 同；Firefox 145+、Safari 27+ 才是 Supported。MDN BCD 仍记录「属性本身 Chrome 140 起存在，但 `ideograph-alpha` / `ideograph-numeric` / `auto` / `insert` 四个关键词 `version_added: false`（crbug 429178779）」，只有 `normal` / `no-autospace` 是 140。**R05 记录的「caniuse 显示 Chrome 140+ 支持」已过期**，现在 caniuse 与 BCD 口径一致。
- **来源**：<https://caniuse.com/wf-text-autospace>；<https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-autospace.json>
- **证据类型**：一手数据（BCD）+ caniuse｜**置信度：高**
- **落地含义**：中西文间距在 WebView2 上**必须自建**（导入期包 `<span class="lat">` 或放弃），不能写 `text-autospace` 了事。

### 3. `hanging-punctuation`：Chrome 仍未支持，Safari 26.5+ 完整
- **结论**：caniuse `wf-hanging-punctuation`：Chrome 4–162 / Edge 12–159 / Firefox 2–165 全部 Not supported；Safari 26.5–27.4+ Supported（iOS 同）。
- **来源**：<https://caniuse.com/wf-hanging-punctuation>
- **证据类型**：caniuse｜**置信度：高**（与 R05 的 BCD 结论一致，无变化）

### 4. `text-wrap`：pretty / balance / stable 的确切起始版本 + 一个尚无实现的规范值
- **结论**（BCD 逐值）：`text-wrap` 简写 Chrome 114 / Firefox 121 / Safari 17.4；`balance` Chrome 114 / Firefox 121 / Safari 17.5；`pretty` Chrome 117 / **Firefox 永不支持** / Safari 26；`stable` Chrome 130 / Firefox 121 / Safari 17.5。`text-wrap-style` 的规范语法里还有 **`avoid-short-last-line`**，MDN 明文「not yet supported in any browser」。
- **来源**：<https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-wrap.json>；<https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/text-wrap-style>
- **证据类型**：一手数据 + 官方文档｜**置信度：高**
- **注意**：MDN 同一页正文把该值称作 `avoid-orphans`，与形式语法里的 `avoid-short-last-line` 不一致（见「矛盾」）。

### 5. `text-box-trim` / `text-box-edge`：Chrome 133 起可用，但两个坑
- **结论**：`text-box-trim` 与 `text-box-edge` 的 Chrome/Edge 133+、Firefox 154+、Safari 18.2+ 支持；**坑一：Chrome 不支持作用于 inline 元素**（BCD 单列 `inline_elements: chrome false`，Firefox 154 支持，Safari 26.5 部分支持且竖排失效）；**坑二：对 CJK 最关键的 `ideographic` / `ideographic-ink` 两个 `<text-edge>` 值只有 Firefox 154 支持，Chrome 与 Safari 都是 `false`（且标 experimental）**。
- **来源**：<https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-box-trim.json>、<https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-box-edge.json>；<https://developer.chrome.com/blog/css-text-box-trim>（2025-01-14）
- **证据类型**：一手数据 + 官方博客｜**置信度：高**
- **落地含义**：WebView2 上只能对**块级**元素用 `text-box: trim-both cap alphabetic`（章节标题、票根、按钮），且 `cap` 对汉字没有意义（会按字体 cap-height 裁，汉字顶不到 cap 线）→ 章节页的「垂直光学居中」仍需手工 padding。

### 6. `text-spacing-trim`：MDN 2026-11-16 版的规则比 R05 更细，且是「字号感知」的
- **结论**：可实现值仍只有 `normal` / `space-all` / `space-first` / `trim-start`；`trim-both` / `trim-all` / `auto` **任何浏览器都没实现**。全角标点折叠规则是**上下文 + 字号感知**的：前一个字符是「全角开标点 / 全角间隔号 / 表意空格 / **字号相等或更大**的全角闭标点 / Unicode `Ps` 类」时把开标点压成半宽；后一个字符是「全角闭标点 / 全角间隔号 / 表意空格 / **字号更大**的全角开标点 / `Pe` 类」时把闭标点压成半宽。字体必须有 `halt` 或 `chws` 之一，否则整个属性被禁用。
- **来源**：<https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/text-spacing-trim>
- **证据类型**：官方文档｜**置信度：高**
- **落地含义**：**行内混排不同字号的标点（如正文里的小字注、`<small>`）时挤压行为会与纯正文不同**，回归测试必须覆盖「注脚小字 + 标点」的组合。

### 7. 霞鹜文楷 chws 缺陷：issue 仍 OPEN，作者给出部分修复方案并明确不修 `？`
- **结论**：v1.530（2026-10-18）是当前最新正式版；issue #192（2026-10-26 提交）**状态 OPEN，最后活动 2026-12-12**。实测数据（Chromium 150，26px）：`」；` 组合下 v1.522/v1.530 的 `；` 步进被压到 **3.9px（0.15em，upem 1000 下 150 单位）**，而该字形墨迹 x 范围是 **176…300** → 字形画出行内盒，被后继带背景的 `span` 完整覆盖；`font-feature-settings:"chws" 0` 或 `text-spacing-trim:space-all` 都只能得到「全部 1em」，**无法还原 v1.521 的观感**（唯一精确还原法是从 GPOS 删除 `chws`/`vchw`）。作者 lxgw 的处置：把 `features.fea` 里三连标点的 `-250` 改为 `-50`（`！：；` 恢复正常），但 `？`（墨迹右界 502，步进 350）与 `》`（481 / 450）仍越界，作者回复「全角问号宽度比半宽更宽，没办法做成半宽」「暂不修复 `？《` 组合」。
- **来源**：<https://github.com/lxgw/LxgwWenKai/issues/192>；<https://github.com/lxgw/LxgwWenKai/releases>（v1.530 / v1.530-RC / v1.522 / v1.521）
- **证据类型**：一手仓库 issue（含可复现数值与 GPOS 解析）+ 官方 release｜**置信度：中高**（数值为单一 issue 的实测，需本项目自测复核）
- **新增机制事实**：issue 实测「**Chromium 不会应用字体默认声明的 `halt`（`"halt" 0` 无变化，只有显式 `"halt" 1` 才生效），却会应用默认声明的 `chws`**」→ 关闭标点挤压的正确旋钮是 `text-spacing-trim: space-all` 或 `"chws" 0`，**不是 `"halt" 0`**。

### 8. 霞鹜文楷 v1.530 的其他新增（对打包与渲染有影响）
- **结论**：v1.530 新增 **`fwid` 特性**（把 `§°±·×÷‘’“”′″€∏∑√` 切全宽）；新增 Unicode 18.0 字符（含 50 个小篆字符、色子/麻将符号）；新增 nameID **1028 / 3076 / 5124**（繁体环境需卸载重装）；扩展 A 区仍有约 1000 字未重制、约 3000 字为 AI 生成。
- **来源**：<https://github.com/lxgw/LxgwWenKai/releases>
- **证据类型**：官方 release notes｜**置信度：高**
- **落地含义**：`fwid` 会与 `pwid`/`hwid` 冲突，子集化时若保留 `fwid` 要确认不会误触发；nameID 1028/3076/5124 属于「非标准 nameID」，`pyftsubset` 默认保留 0–255，需要 `--name-IDs=*` 才不丢。

### 9. 霞鹜文楷的许可细则：可内嵌、可捆绑，但子集化必须改名
- **结论**：README「授权信息」明确：个人与企业均可免费商用；**可安装于系统、嵌入软件或 APP，可与任何软件捆绑再分发或一并销售（再分发须附 OFL.txt）**；可修改但衍生字体必须同样 OFL。**保留名称 = 霞鹜（霞鶩）/ 落霞孤鹜 / LXGW**，衍生字体未经书面授权不得使用；仅两种特例可继续用保留名称：① 未改源码仅重编译；② **仅为网页端渲染优化（Web Font）之目的做子集化/格式转换，且不作为可安装桌面字体文件提供给公众下载**。另：不可与 GPL / IPA 协议字体混入同一字体文件。
- **来源**：<https://raw.githubusercontent.com/lxgw/LxgwWenKai/main/README.md>
- **证据类型**：一手仓库许可声明｜**置信度：高**
- **研究者推断**：桌面应用内嵌子集属于「修改版」，且不满足「不作为可安装桌面字体公开下载」以外的特例边界 → **内嵌时改用自有名称（如 `GlowKai`）是唯一零争议路径**。

### 10. 霞鹜文楷的「嵌入专用」版本与合并字体
- **结论**：官方提供 **Lite 版**（「剔除谚文及较不常用的汉字，便于开发者将字体嵌入软件中」，完整版有特性更新时 Lite 会跟进）、GB / GB-Lite（G 源字形、含 GB 18030-2022 实现级别 2）、TC、KR、Screen（以 Medium 为基准、度量对齐 Android Roboto）。西文搭配作者推荐 **Ysabeau**；已有合并字体 **LXGW Bright**（文楷 Lite + Ysabeau Office）与 **LXGW Bright Code**（文楷 Lite + Monaspace Argon 缩窄）。**可变字重不在计划内**（作者明确「工程量极大」），也没有 `mark`/`mkmk`（不适合严式音标与颜文字）。
- **来源**：同上 README
- **证据类型**：一手仓库文档｜**置信度：高**
- **落地含义**：默认正文字体若要内嵌，**Lite 版体积更合适**；「深色主题调字重」在文楷上只能换 Light/Regular/Medium 三个静态文件，无法用 `wght` 轴。

### 11. 思源宋体 2.003 + Windows CFF2 陷阱
- **结论**：最新 release 为 **2.003**（版权年份改为 2017–2024，修复若干轮廓/映射 issue）。release notes 顶部有强警告：**Windows 10（早于 Build 19045.3758）与 Windows 11（早于 22621.2506 / 22631.2506）处理 CFF2 可变字体有重大 bug，可能造成文字损坏，建议在 Windows 上使用 TTF 可变字体**。
- **来源**：<https://github.com/adobe-fonts/source-han-serif/releases>
- **证据类型**：官方 release notes｜**置信度：高**
- **落地含义**：本项目主战场就是 Windows + WebView2 → **内嵌思源宋体时只允许 `SourceHanSerifSC-VF.ttf`（TTF VF）或静态 OTF/TTF，绝不用 CFF2 VF**。

### 12. MiSans Global：官方自称「全球免费商用」，但授权原文未取到
- **结论**：小米官方字体站首页标语为「**全球免费商用字体 / Global Free Commercial-Use Fonts**」；MiSans Global 由小米主导、联合**蒙纳字库（Monotype）与汉仪字库**打造，覆盖 **20+ 书写系统 / 600+ 语言 / 100,000+ 字符**；「无一例外，所有字体都可变」，提供 **VF / OTF / TTF / WOFF / WOFF2**；另有「超大生僻字库」**MiSans L3**，新增 **60000+ 生僻字**、对齐 **GB18030-2022**。下载按钮前有「**授权提示 / 确认并开始下载**」 gate。
- **来源**：<https://hyperos.mi.com/font/zh/>（2026-12-18 抓取，含 `__NEXT_DATA__` 文案）
- **证据类型**：官方站点｜**置信度：中**（免费商用为官方标语；**具体内嵌/再分发条款原文未取到**，见缺口）
- **落地含义**：MiSans 可作为「UI 拉丁 + 中文」的可选内嵌候选，但因为是厂商自定义许可、且需接受授权提示，**不建议作为默认内嵌字体**；只作为用户自选字体（用户自行下载安装）。

### 13. 更纱黑体 Sarasa Gothic 的许可与构成
- **结论**：**SIL OFL 1.1**；版权声明包含 `Copyright (c) 2015-2025, Renzhi Li`、`Inter Project Authors`、`Adobe Systems Incorporated ... with Reserved Font Name 'Source'`、`Google Inc.`。构成 = **Inter（拉丁/希腊/西里尔）+ Iosevka（等宽）+ Source Han Sans（汉字）**；命名维度：Gothic（引号全宽）/ UI（引号窄）/ Mono（破折号全宽）/ Term / Fixed × CL/SC/TC/J/K/HC。
- **来源**：<https://raw.githubusercontent.com/be5invis/Sarasa-Gothic/master/LICENSE>、<https://github.com/be5invis/Sarasa-Gothic>
- **证据类型**：一手 LICENSE + 仓库 README｜**置信度：高**
- **落地含义**：Sarasa Mono SC 是「中英等宽」的现成解，但因含 Adobe 的 **Reserved Font Name 'Source'**，任何子集化/改版都**不得沿用「Source」字样**（Sarasa 本身不叫 Source，改名风险主要在自建子集时）。

### 14. 西文候选的可变轴与许可（Google Fonts 元数据实测）
| 字体 | 许可 | 轴 | 备注 |
|---|---|---|---|
| Newsreader | OFL | `opsz` 6–72（注册默认 16）、`wght` 200–800 | Production Type；正/斜各一个 VF |
| Literata | OFL | `opsz` 7–72、`wght` 200–900 | TypeTogether；Google Play Books 默认 |
| Source Serif 4 | OFL（**RFN 'Source'**） | `opsz` 8–60、`wght` 200–900 | Adobe；与思源宋体同源，风格最贴 |
| Inter | OFL | `opsz` 14–32、`wght` 100–900 | Inter 4.1；**DESIGN.md §2.3 明令禁用** |
| Geist | OFL | `wght` 100–900（**无 opsz**） | Vercel，2024-10 上架；DESIGN.md 指定的 UI 拉丁 |
| JetBrains Mono | OFL | `wght` 100–800 | 等宽；无 opsz |
| Monaspace | OFL | 5 族 × **3 个可变轴**（含宽度） | GitHub Next + Lettermatic；v1.4；`calt`=texture healing，连字分 `ss01`–`ss10`；官方提供 woff2 |
- **来源**：<https://raw.githubusercontent.com/google/fonts/main/ofl/newsreader/METADATA.pb>、`.../literata/METADATA.pb`、`.../sourceserif4/METADATA.pb`、`.../inter/METADATA.pb`、`.../geist/METADATA.pb`、`.../jetbrainsmono/METADATA.pb`；<https://github.com/githubnext/monaspace>
- **证据类型**：一手元数据 / 仓库 README｜**置信度：高**

### 15. `@font-face` 度量覆盖的官方推荐做法（size-adjust + local() 双向校准）
- **结论**：`size-adjust` Chrome/Edge/Firefox 92+、Safari 17+；`ascent-override` / `descent-override` / `line-gap-override` Chromium 87+、Firefox 89+。web.dev 给出的两条策略：**Remote target**（把本地回退字体 `local(Arial)` 用 `size-adjust` 调向品牌字体，Malte Ubl 的 calculator 就这么做）与 **Local target**（把下载字体调向本地字体）。关键警告：`font-family` 顺序决定优先级，且 `local()` 不一定在所有设备上存在，需要多级回退。
- **来源**：<https://web.dev/articles/css-size-adjust>
- **证据类型**：官方文档｜**置信度：高**
- **落地含义**：本项目正文字体是「系统已装字体 or 内嵌子集」二选一 → 用 **Remote target**：给 `Songti SC` / `Noto Serif CJK SC` / `SimSun` 各写一条 `@font-face{ src: local(...) ; size-adjust: X% }` 兜底，避免内嵌字体加载完成时的行高跳变（验收：同一 CFI 的 `top` 变化 ≤ 1px）。

### 16. `pyftsubset` 的默认值与四个此前没写进报告的关键开关
- **结论**：默认保留的 layout features 仍是 `calt, ccmp, clig, curs, dnom, frac, kern, liga, locl, mark, mkmk, numr, rclt, rlig, rvrn` + 脚本整形必需特性（**不含 halt/vhal/chws/vchw/palt/vert/vrt2/fwid**）。新增可用且对本项目关键的：
  - `--retain-all-variation-sequences`：保留所选基准字符的**全部 Unicode 变体序列**（霞鹜文楷用 UVS 切换标点宽度与笔画形态，默认需要逐个显式选择 → 必须开这个开关）；
  - `--no-layout-closure`：不因 layout 特性扩展字形集，只保留与已选字形相关的规则（子集更小，但可能破坏上下文挤压链）；
  - `--harfbuzz-repacker`（默认在 uharfbuzz 可用时自动启用）：GPOS/GSUB 序列化更小；
  - `--obfuscate-names`：把 nameID 1/2/3/4/6 换成占位串，使字体**无法被当作系统字体安装**（仍可作 webfont）——适合「只许在 WebView 里用、不许用户提取安装」的内嵌场景；
  - `--with-zopfli`（WOFF，比纯 zlib 小 3–8%）、`--name-IDs=*` / `--name-languages=*`（保留非英文与 1028/3076/5124 等扩展 ID）、`--font-number=`（TTC/OTC 取指定字体）。
- **来源**：<https://fonttools.readthedocs.io/en/latest/subset/index.html>
- **证据类型**：官方文档｜**置信度：高**

### 17. `hyphenate-limit-chars`：英文书断词质量的新开关
- **结论**：`hyphenate-limit-chars` Chrome 109+、Firefox 137+、Safari 27.3+（BCD）。可用于限制「至少几个字符才能断词」，配合 `hyphens:auto` 避免英文正文出现只剩 2 个字母的断词。
- **来源**：<https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/hyphenate-limit-chars.json>
- **证据类型**：一手数据｜**置信度：高**

### 18. `scrollbar-gutter`：分页/滚动切换时的版心稳定
- **结论**：`scrollbar-gutter` Chrome 94+、Firefox 97+、Safari 18.2+。
- **来源**：<https://caniuse.com/mdn-css_properties_scrollbar-gutter>
- **证据类型**：caniuse｜**置信度：高**
- **落地含义**：当前 `styles()` 给 `html` 写 `scrollbar-width:thin`，但没写 `scrollbar-gutter`；正文 iframe 内出现/消失滚动条会让版心宽度变化 → 分页列宽与 CFI 位置会抖。**建议 `html{scrollbar-gutter:stable}`**。

---

## 可直接落地的规格

### A. 字体与排版决策表（最终方案）

| 角色 | 首选 | 备选 / 回退栈 | 许可 | 打包策略 | 体积预算（研究者推断，需实测） |
|---|---|---|---|---|---|
| 正文 · 中文 | **Source Han Serif SC Regular/Medium（2.003）** | `"Songti SC","STZhongsong","Noto Serif CJK SC","SimSun"` | OFL（RFN 'Source'） | 默认**不内嵌**，靠系统字体；「离线包」可选内嵌 TTF VF 子集 | 单字重 woff2 子集 1.0–3.0 MB（沿用 R05 区间）；VF 2.5–6.0 MB |
| 正文 · 拉丁 | **Newsreader**（`opsz` 跟随字号，`wght` 400） | `"Iowan Old Style","Palatino Linotype",serif` | OFL | 内嵌 latin 子集 woff2（`unicode-range: U+0000-024F,U+2000-206F`） | ≤ 120 KB |
| 文艺模式 · 中文 | **霞鹜文楷 Lite / GB-Lite**（Regular=原 SemiBold） | 同上正文回退 | OFL（保留名称：霞鹜/落霞孤鹜/LXGW） | 内嵌时**必须改名** + 附 OFL.txt；默认关闭标点挤压 | Lite 单字重 woff2 子集 0.8–2.0 MB |
| 标题 · 中文 | Source Han Serif SC SemiBold/Bold | 站酷文艺体（仅封面/票根等场合化资产，禁正文） | OFL / 站酷自定义 | 同正文 | — |
| 标题 · 拉丁 | Newsreader `wght` 600 / `opsz` 48–72 | — | OFL | 同正文拉丁 | — |
| UI · 中文 | 系统无衬线：`"Microsoft YaHei UI","PingFang SC","Noto Sans CJK SC"` | `system-ui` | 系统自带 | 不内嵌 | 0 |
| UI · 拉丁 | **Geist**（`wght` 400–600） | `system-ui` | OFL | 内嵌 latin 子集 woff2 | ≤ 90 KB |
| 等宽 · 拉丁 | **JetBrains Mono**（`wght` 400） | `Consolas,"SF Mono","DejaVu Sans Mono"` | OFL | 内嵌 latin 子集 woff2 | ≤ 110 KB |
| 等宽 · 中文 | **Sarasa Mono SC**（仅当需要在代码块里对齐汉字） | 回落正文 CJK | OFL（含 RFN 'Source'） | 建议**不内嵌**（体积大），仅系统安装时启用 | — |
| 数字 | `font-variant-numeric: tabular-nums`（Web）/ 等宽数字特性（GPUI） | — | — | 沿用 DESIGN §2.3 | — |

**禁用清单（沿用 DESIGN §2.3 并补充）**：Inter、SimSun、Times New Roman、Georgia、Garamond、Palatino；**新增禁用：任何 CFF2 可变字体（Windows 文字损坏风险）**。

### B. 可直接粘贴的 CSS（增量于 `web/src/reader.ts` 的 `styles()`）

```css
/* —— 1. 断行与禁则（clreq §6.1；R05 已给结论，此处给出最终写法） —— */
body{
  line-break:strict;                 /* 行首行尾禁则；依赖 iframe <html lang> */
  word-break:normal;
  overflow-wrap:break-word;          /* 保持 DESIGN §2.4 现有值 */
  hyphens:auto;                      /* 仅英文书生效 */
  -webkit-hyphens:auto;
  hyphenate-limit-chars:8 4 4;       /* Chrome 109+：避免 2 字母断词 */
  text-wrap:pretty;                  /* 保持现有值；正文只影响段末孤字 */
}

/* —— 2. 标点挤压三态（默认关，见发现 7） —— */
body{ text-spacing-trim:space-all; }                        /* 默认：全角标点不挤压，兼容所有字体 */
html[data-punct="normal"] body{ text-spacing-trim:normal; } /* 标准挤压：需字体含 halt/chws */
html[data-punct="trim-start"] body{ text-spacing-trim:trim-start; } /* 行首开标点半宽 */

/* —— 3. 字体合成与渲染 —— */
body{
  font-synthesis:none;               /* 禁止 CJK 假粗体/假斜体 */
  font-kerning:normal;
  font-optical-sizing:auto;          /* Newsreader opsz 跟随 font-size */
  text-rendering:optimizeLegibility; /* Windows/Linux 生效，macOS 无效 */
  -webkit-font-smoothing:antialiased;/* 必须写进 iframe 文档，不跨 iframe 继承 */
}

/* —— 4. 标题：平衡断行 + 光学裁切（text-box 仅块级、Chrome 133+） —— */
h1,h2,h3,h4{
  text-wrap:balance;                 /* Chrome 114+，≤6 行 */
  text-box:trim-both cap alphabetic; /* 章节标题与纸签的垂直光学居中 */
  margin-block:1.6em 1.2em;
}

/* —— 5. 版心稳定 —— */
html{ scrollbar-gutter:stable; }     /* Chrome 94+：滚动条出现不抖版心 */

/* —— 6. 中英分族（配合 @font-face 的 unicode-range） —— */
body{ font-family:var(--glow-font-latin),var(--glow-font-cjk),serif; }
```

**`@font-face` 模板（替换 `syncIframeFont()` 现在只有 `src:url()` 的写法）**

```css
/* 内嵌拉丁（Newsreader） */
@font-face{
  font-family:"Glow Latin";
  src:url("file:///.../Newsreader-latin.woff2") format("woff2");
  font-display:swap;                 /* 本地文件读取快；避免 FOIT */
  unicode-range:U+0000-024F,U+2000-206F,U+2E00-2E7F;
  font-weight:200 800;
}
/* 内嵌 CJK 子集（改名后的 GlowKai / GlowSong） */
@font-face{
  font-family:"Glow Song";
  src:url("file:///.../GlowSong-Regular.woff2") format("woff2");
  font-display:swap;
  unicode-range:U+2E80-9FFF,U+3000-303F,U+FF00-FFEF;
  font-weight:400;
}
/* 系统回退的度量匹配（Remote target：把本地字体调向内嵌字体） */
@font-face{ font-family:"Glow Song Fallback"; src:local("Songti SC");        size-adjust:100%; }
@font-face{ font-family:"Glow Song Fallback"; src:local("Noto Serif CJK SC");size-adjust:100%; }
@font-face{ font-family:"Glow Song Fallback"; src:local("SimSun");          size-adjust:97%; }
body{ font-family:"Glow Latin","Glow Song","Glow Song Fallback",serif; }
```

> `size-adjust` 的具体百分比必须用本项目实测校准（脚本：同一段文字分别用内嵌字体与回退字体渲染，比较 `getBoundingClientRect().height` 与行宽），不要照抄示例值。

### C. 子集化流水线（构建期）

```bash
pip install fonttools brotli zopfli uharfbuzz

# 1) 霞鹜文楷 Lite → 内嵌子集（示例：GB2312 常用字 + 全角标点 + 拉丁）
pyftsubset LXGWWenKaiLite-Regular.ttf \
  --text-file=dist/fonts/charset-common.txt \
  --flavor=woff2 --with-zopfli \
  --layout-features+=halt,vhal,chws,vchw,palt,vert,vrt2,locl,fwid \
  --retain-all-variation-sequences \
  --name-IDs='*' --name-languages='*' \
  --no-hinting --desubroutinize \
  --output-file=dist/fonts/GlowKai-Regular.woff2

# 2) 改名（保留名称合规）：用 fontTools 改 nameID 1/2/3/4/6
python - <<'PY'
from fontTools.ttLib import TTFont
f=TTFont("dist/fonts/GlowKai-Regular.woff2")
for rec in f["name"].names:
    if rec.nameID in (1,2,3,4,6):
        rec.string = rec.toUnicode().replace("LXGW WenKai","GlowKai").replace("霞鹜文楷","微光楷")
f.save("dist/fonts/GlowKai-Regular.woff2")
PY

# 3) 拉丁子集（Newsreader / Geist / JetBrains Mono）
pyftsubset "Newsreader[opsz,wght].ttf" \
  --unicodes=U+0020-007E,U+00A0-024F,U+2000-206F,U+2E00-2E7F \
  --flavor=woff2 --layout-features='*' \
  --output-file=dist/fonts/Newsreader-latin.woff2
```

**验收数字（写进 CI）**
- 单片 woff2 ≤ 150 KB；首屏必需分片 ≤ 3 片、合计 ≤ 400 KB（沿用 R05）。
- 子集化后逐字符宽度回归：对测试串 `「……」；《》：“”；？！` 取 `Range.getBoundingClientRect().width`，与未子集化版本差异 ≤ 0.5px。
- UVS 回归：显式使用 `U+3002 U+FE00`（句号变体）等序列时字形与宽度不得回退。
- 加载前后同一 CFI 的 `getBoundingClientRect().top` 变化 ≤ 1px（度量匹配生效）。
- **禁止项检查**：产物字体若含 `CFF2` 表，CI 直接失败（Windows 风险）。

### D. 排版参数（与 DESIGN §2.3 / §2.4 对齐后的最终值）

| 参数 | 值 | 依据 |
|---|---|---|
| 字号 | 19px（范围 16–32） | DESIGN §2.3 |
| 行高 | 1.85（范围 1.5–2.2） | DESIGN §2.3 / clreq |
| 版心 | `min(var(--glow-width), 44em)`，滑块 540–820px | DESIGN §2.4（已落地） |
| 段距 | 默认 0.95em；`book_style` 开启时 0 | DESIGN §2.4（已落地） |
| 段首缩进 | `book_style` 开启时 2em；**当前实现让「每节第一段 / 标题后第一段」不缩进** | 现有 `styles()`；与 clreq「正文段落一律缩进」有出入（见差距） |
| 对齐 | `book_style` 开启时 `justify` + `text-justify:inter-character` | 现有 `styles()` |
| 断行 | `overflow-wrap:break-word` + `text-wrap:pretty` | DESIGN §2.4（已落地） |
| 禁则 | **待补** `line-break:strict` | clreq §6.1 |
| 标点挤压 | **待补** 默认 `space-all` | 发现 7 |
| 中西间距 | 无（Chromium 无 `text-autospace`）；如需自建用 0.125em | clreq ≤ 1/4 em |
| 字距 | 0（不加 `letter-spacing`） | CJK 网格对齐 |
| 深色字重 | 内嵌 VF 时 `wght` 400 → 380；静态字体换 Light | R05（中等置信） |

### E. 验收清单（在 R05 的 E 表基础上新增）

| 项 | 判据 |
|---|---|
| 禁则 | 随机抽 200 行，行首不得出现 `，。、；：？！）》」』】…—`；行尾不得出现 `（《「『【` |
| 标点遮挡 | 组合 `「……」；《》：“”` 与 `」？《` 在**带背景色的 span** 下不得出现字形被后继元素覆盖（发现 7 的回归） |
| 字号感知挤压 | 正文 19px + `<small>` 13px 混排时，标点折叠结果与纯正文一致（发现 6） |
| 标题光学裁切 | `h1` 的可见墨迹顶边到元素顶边 ≤ 2px（`text-box` 生效） |
| 版心稳定 | 滚动条出现/消失前后，同一 CFI 的 `left` 变化 ≤ 1px（`scrollbar-gutter`） |
| 断词 | 英文正文不得出现 ≤ 2 字母的断词行尾（`hyphenate-limit-chars`） |
| 字体加载 | FOIT = 0ms；加载前后同一 CFI `top` 变化 ≤ 1px |
| 许可 | 内嵌子集的 `name` 表中不得出现 `LXGW` / `霞鹜` / `落霞孤鹜` / `Source`（思源子集同样受 RFN 约束）；随包附带 OFL.txt |
| 平台 | Windows 上不加载任何含 `CFF2` 表的字体 |

---

## 对微光阅读的建议

### P0 · 立刻做（改动小、风险低、收益直接）

1. **`web/src/reader.ts` → `syncIframeFont()`（约 1465 行）**：把 `@font-face{font-family:"X";src:url("Y")}` 扩成带 `format()`（按扩展名推断 woff2/truetype/opentype）、`font-display:swap`、可选 `unicode-range`、`font-weight` 范围。现在没有任何 `font-display`，默认 `auto` 会有阻塞期（FOIT），且 `font_url` 若是 woff2 也没有 `format()` 提示。
2. **`web/src/reader.ts` → `styles()`（约 1170–1195 行）**：追加 `line-break:strict`、`text-spacing-trim:space-all`、`font-synthesis:none`、`-webkit-font-smoothing:antialiased`、`scrollbar-gutter:stable`（`html` 规则）。前三项分别解决「行首出现标点」「换字体即换排版」「CJK 假粗体」。
3. **`web/src/reader.ts` → `syncIframeCssVars()`（约 1152 行）**：在 iframe 的 `<html>` 上设置 `lang`（`zh-CN` / `en-US`，保留书籍自身 `xml:lang` 于 `body`）。`line-break` / `hyphens` / 字体回退都吃 `lang`，EPUB 常缺。现在只设了 `colorScheme` 与 CSS 变量。
4. **`web/src/reader.css`**：`--font` 当前是 `"LXGW WenKai","Source Han Serif SC","Songti SC","Noto Serif CJK SC",serif` —— **没有拉丁 Newsreader**（DESIGN §2.3 要求）。改为 `--font-latin` / `--font-cjk` 两个变量，并在 UI 字体栈里补 `Geist`。
5. **字体许可红线写进构建脚本**：任何内嵌字体子集必须改名 + 附 OFL.txt；CI 检查 `CFF2` 表与保留名称。

### P1 · 值得做

6. **标点挤压三态开关**（偏好设置 → 阅读空间，与既有「书籍体例」卡片同层，不新增首屏项）：`space-all`（默认）/ `normal` / `trim-start`，并在 UI 上注明「需字体支持」。理由见发现 7：换字体即换排版，必须显式声明。
7. **章节页 / 票根 / 纸签标题**：`text-box:trim-both cap alphabetic` + `text-wrap:balance`，让标题与装饰线的间距不再依赖字体的 half-leading（发现 5）。
8. **英文书**：`hyphens:auto` + `hyphenate-limit-chars:8 4 4`，配合 `lang="en-US"`。
9. **内嵌字体包（可选功能）**：以「离线字体包」形式提供 Source Han Serif SC（TTF VF 或静态）+ Newsreader + Geist + JetBrains Mono 的 latin 子集，总体积控制在 3 MB 内；用 `size-adjust` 做回退度量匹配（发现 15）。
10. **深色主题字重补偿**：仅当内嵌 VF 时用 `font-variation-settings:"wght" 380`；静态字体路径不做，避免无效代码。
11. **`book_style` 的首段不缩进**：现有规则 `html[data-book-style="yes"] :is(p:first-of-type,p:first-child){text-indent:0}` 让每节第一段不缩进。这与 clreq「书籍正文段落一律 2 字缩进」不同；建议改为「仅在紧跟标题后的第一段不缩进」（现已有 `h1..h6 + p` 规则，可删掉 `first-of-type/first-child` 规则）。

### P2 · 观察

12. `text-autospace`：等 Chromium 实现 crbug 429178779 后，用 `@supports (text-autospace:ideograph-alpha)` 做渐进增强，届时可移除自建中西间距方案。
13. `hanging-punctuation`：仅 Safari 26.5+ 可用，WKWebView（macOS）可做渐进增强，WebView2 不做。
14. `text-box-edge: ideographic`：目前只有 Firefox 154 支持，等 Chrome 实现后再考虑给汉字标题做真正的「字面框对齐」。
15. `text-wrap-style: avoid-short-last-line`：规范有、无浏览器实现，可用于未来的段落级断行优化。
16. 古籍/展示类字体（汇文明朝体、江西拙楷、演示佛系体、缝合怪、仓耳与墨）：**许可均未核实**，本轮检索受限，不建议进入内嵌清单；仅可作为「用户自带字体」。

---

## 与现有实现的差距

对照 `DESIGN.md` §2.3 / §2.4（2026-12-19 就地修订）与本次只读复核的代码：

| # | 现状（代码位置） | 与本轮结论的差距 | 建议 |
|---|---|---|---|
| 1 | `reader.ts` `syncIframeFont()` 约 1465 行：`@font-face{font-family:"${theme.font}";src:url("${theme.font_url}")}` | 无 `format()`、无 `font-display`、无 `unicode-range`、无 `font-weight` 范围、无 `size-adjust` | 见 P0-1 |
| 2 | `styles()` 的 `body` 规则（约 1176 行） | 无 `line-break`（禁则靠浏览器默认 `auto`）、无 `hyphens`、无 `text-spacing-trim`、无 `font-synthesis`、无 `-webkit-font-smoothing` | 见 P0-2 |
| 3 | `styles()` 的 `html` 规则（约 1175 行） | 有 `scrollbar-color` / `scrollbar-width`，**无 `scrollbar-gutter`** → 分页/滚动切换时版心宽度会变 | 加 `scrollbar-gutter:stable` |
| 4 | `syncIframeCssVars()`（约 1152 行） | 只写 `colorScheme` 与 `--glow-*` 变量、`data-reduced-motion`、`data-book-style`；**不设置 iframe 文档的 `lang`**（`applyLocale()` 只设宿主文档） | 见 P0-3 |
| 5 | `styles()` 标题规则 | `h1` 1.35em/500、`h2` 1.2em，**无 `text-wrap:balance`、无 `text-box`** → 标题与章节页的垂直间距随字体 half-leading 变化 | 见 P1-7 |
| 6 | `styles()` 的 `book_style` 规则 | 有 `text-indent:2em` + `justify` + `text-justify:inter-character`，但**无 `text-align-last`**（末行不两端对齐，clreq 允许，但需显式确认）、**无 `line-break:strict`**；且 `p:first-of-type,p:first-child` 一律不缩进（与 clreq 有出入） | 见 P1-11 |
| 7 | `reader.css` `:root{--font:"LXGW WenKai","Source Han Serif SC","Songti SC","Noto Serif CJK SC",serif}` | **拉丁 Newsreader 未进栈**；CJK 与拉丁没有分族，西文会落到 CJK 字体内置的西文字形 | 见 P0-4 |
| 8 | `reader.css` UI 字体栈 `"Microsoft YaHei UI","PingFang SC","Noto Sans CJK SC",system-ui,sans-serif` | **Geist 未进栈**（DESIGN §2.3 指定拉丁 Geist） | 同上 |
| 9 | `styles()` 的 `code,pre,kbd,samp`：`Consolas, "Courier New", monospace` | 未使用 JetBrains Mono；`monospace` 泛型在中文环境会落到系统等宽，中英宽度比不可控 | P1-9 一起处理 |
| 10 | 全工程未见 `@font-face` 的 `unicode-range` 分族与 `size-adjust` 回退 | 换字体/加载字体时会有行高与版心跳变 | 见 P1-9 |
| 11 | 字体素材来源未在代码中约束（`theme.font_url` 由宿主下发） | 无法在 CI 层阻止 CFF2 VF 与保留名称违规 | 见 P0-5 |
| 12 | 无排版回归测试覆盖「标点遮挡 / 字号感知挤压 / 标题裁切 / 版心稳定」 | 排版改动无护栏（R05 已指出，本轮补充了 4 个新判据） | 见验收清单 E |

> 说明：DESIGN.md §2.4 的「实现状态」段落里引用的行号（`reader.ts:1040` / `1058-1064`）与当前文件不符（当前 `syncIframeCssVars` 约 1152 行、`styles()` 约 1170–1195 行），**建议主会话统一刷新行号引用**（不影响行为）。

---

## 矛盾与缺口

**矛盾**
1. **`text-autospace` 的 caniuse 口径变了**：R05 记录「caniuse 显示 Chrome 140+ 支持」，本次实测 caniuse `wf-text-autospace` 把 Chrome 4–162 全部标为不支持。BCD 仍是「属性 140、关键词 false」。**以 BCD 为准：属性存在但无任何生效关键词**，caniuse 现在与之一致。
2. **Safari 的 `text-autospace` 版本**：caniuse 标 Safari 27+ 支持；BCD 标 `ideograph-alpha` / `ideograph-numeric` / `auto` 为 18.4，`insert` 为 27。差异来自 caniuse 的 web-features 聚合口径（可能要求 `insert`）。**以 BCD 为准**。
3. **`text-wrap-style` 未实现值的命名**：MDN 形式语法写 `avoid-short-last-line`，同页正文写 `avoid-orphans`（并说明「not yet supported in any browser」）。**规范语法以 `avoid-short-last-line` 为准**，正文表述视为笔误（待 CSSWG 确认）。
4. **霞鹜文楷 chws 的处置分歧**：报告者 TCOTC 给出「不改字距、只把盒子边界右移」的方案（`？` 步进 350→506、`《` 步进 1000→844 且 XPlacement −156，像素 diff 为 0）；作者 lxgw 认为会拉宽 `？《` 与 `：《` 之间的空隙，决定只把三连标点 `-250` 改 `-50`，`？` 越界保留。**issue 仍 OPEN，v1.530 未修复。**
5. **clreq 体例 vs 现有 `book_style`**：clreq 主张正文段落一律 2 字缩进；现有实现让每节首段与标题后首段不缩进。属体例取舍，但需显式决策（见 P1-11）。

**缺口（待核实）**
- **检索限制**：本轮 `web_search` 的 Exa provider 全程 429（DuckDuckGo HTML 端点触发验证码），因此**无法做关键词检索**，只能直取已知权威 URL。下列条目的许可条款原文**未取到**，一律标「待核实」：
  - 阿里巴巴普惠体 3.0（官网 SPA，未取到许可页）；
  - HarmonyOS Sans（developer.huawei.com 页面为 JS 渲染）;
  - OPPO Sans（coloros.com/DESIGN 404）;
  - 汇文明朝体、江西拙楷、演示佛系体、缝合怪、仓耳与墨（无已知权威 URL）;
  - MiSans 的「授权提示」全文（官网仅在下载按钮前 gate，未在页面内嵌文本）。
- Chromium 是否在 2026 年改进过 `text-wrap: pretty`（例如整段优化而非仅段末孤字）：**未找到权威来源，标待核实**；本报告按 Chrome 官方 2023 博客的「仅处理 orphans」描述使用。
- HarfBuzz `hb-subset` 文档（`harfbuzz.github.io/hb-subset.html`）404，其默认保留的 layout features 是否包含 `halt/chws` **待核实**（R05 引用的 harfbuzz issue #4451 亦未复核）。
- 思源宋体子集化后是否保留 `halt`/`chws`（思源系列是否含这两个特性）**未核实**；若不含，`text-spacing-trim` 在思源宋体上会被整体禁用（本项目必须自测）。
- 深色主题字重补偿对长文阅读的定量收益仍无实验证据（沿用 R05 结论）。
- 本项目实际 WebView2 版本上，霞鹜文楷 v1.530 的 chws 遮挡是否复现（必须自测）。

---

## 来源清单

**保留（关键，本轮实际抓取）**
- WebView2 Runtime Release Notes — <https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/runtime/>（159.0.4402.55 / 2026-12-15）
- caniuse：`wf-text-autospace` <https://caniuse.com/wf-text-autospace>、`wf-hanging-punctuation` <https://caniuse.com/wf-hanging-punctuation>、`wf-text-wrap-pretty` <https://caniuse.com/wf-text-wrap-pretty>、`mdn-css_properties_scrollbar-gutter` <https://caniuse.com/mdn-css_properties_scrollbar-gutter>
- MDN BCD 原始 JSON：`text-autospace` / `text-wrap` / `text-box-trim` / `text-box-edge` / `hyphenate-limit-chars` — <https://github.com/mdn/browser-compat-data>
- MDN：`text-spacing-trim`（2026-11-16）、`text-wrap`、`text-wrap-style`、`text-box-trim`、`text-box-edge`
- Chrome for Developers：`css-text-box-trim`（2025-01-14）<https://developer.chrome.com/blog/css-text-box-trim>、`css-text-wrap-pretty`（2023）<https://developer.chrome.com/blog/css-text-wrap-pretty>
- 霞鹜文楷：README（许可/保留名称/Lite/合并字体）<https://raw.githubusercontent.com/lxgw/LxgwWenKai/main/README.md>；Releases（v1.530）<https://github.com/lxgw/LxgwWenKai/releases>；issue #192（chws 越界，OPEN）<https://github.com/lxgw/LxgwWenKai/issues/192>
- 思源宋体 Releases（2.003 + CFF2 警告）<https://github.com/adobe-fonts/source-han-serif/releases>
- 更纱黑体 LICENSE <https://raw.githubusercontent.com/be5invis/Sarasa-Gothic/master/LICENSE> 与仓库 <https://github.com/be5invis/Sarasa-Gothic>
- MiSans 官方站 <https://hyperos.mi.com/font/zh/>
- Google Fonts METADATA.pb：newsreader / literata / sourceserif4 / inter / geist / jetbrainsmono
- Monaspace <https://github.com/githubnext/monaspace>
- fontTools subset 文档 <https://fonttools.readthedocs.io/en/latest/subset/index.html>
- web.dev `css-size-adjust` <https://web.dev/articles/css-size-adjust>

**降级 / 未采用**
- 各类「免费商用字体合集」SEO 页面 —— 未检索（本轮搜索受限），许可结论一律回上游 LICENSE。
- `harfbuzz.github.io/hb-subset.html`（404）、`coloros.com/DESIGN`（404）、`developer.huawei.com` 设计资源页（JS 渲染）、`alibabafonts.com`（SPA）—— 未取到内容，对应结论标「待核实」。
- DuckDuckGo HTML 搜索端点 —— 触发验证码，未使用。

**本轮未重复引用的旧来源**（结论沿用 R05）：W3C clreq、caniuse `wf-line-break`、LXGW issue #178、TCOTC/siyuan-packages issue #2、朱雀仿宋、小赖字体、Klee One、源流明体、站酷字库、font-display 策略、clagnut / Material 深色字重研究等。
