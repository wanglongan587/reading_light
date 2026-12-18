# R05 · 阅读器排版与中英混排的 CSS/字体工程（Round 2 增量）

> 检索时间：2026-12（以 caniuse / MDN BCD / 官方仓库当前状态为准）。本报告只做增量：不重复 `docs/research/02-calm-visual-ia.md`、`04-reader-engineering.md` 已给出的产品与引擎结论，聚焦**排版 CSS 特性支持矩阵、中文排版规范的 CSS 落地、字体许可与子集化工程、阅读面参数验收数字**。
> 引擎前提（只读代码确认）：`crates/desktop/Cargo.toml` 使用 `wry = lb-wry 0.53.3`，即 Windows = WebView2（Evergreen）、macOS = WKWebView、Linux = WebKitGTK；正文渲染在 `web/src/reader.ts` 注入的 iframe 样式里。

---

## 摘要（可执行结论）

1. **Chromium 系（WebView2）能白拿的只有三项**：`text-spacing-trim`（Chrome 123+）、`word-break: auto-phrase`（119+，主要服务日语）、`text-wrap: pretty`（117+）。**`text-autospace` 在 Chromium 只有属性、没有可用关键词**（BCD：`ideograph-alpha/ideograph-numeric/auto` 均为 `version_added: false`，crbug 429178779），`hanging-punctuation` 在 Chromium 与 Firefox 都不支持 → 中西文间距与行首行尾悬挂**必须自建**，不能靠 CSS 声明。
2. **标点挤压是「字体 × 浏览器」的联合功能，且当前默认字体有实测缺陷**：`text-spacing-trim` 要求字体带 `halt` 或 `chws`，否则整体失效（MDN 明文）。霞鹜文楷 v1.500 起有 `halt/vhal`，v1.522 起加了 `chws/vchw`；但社区实测 v1.522/v1.530 的 `chws` 把 U+FF1B 步进压到 150（< 墨迹左界 176），字形被后继元素覆盖，且**没有任何 CSS 组合能还原 v1.521 的混合宽度**。默认字体要么钉在 v1.521，要么显式 `text-spacing-trim: space-all`。
3. **子集化会静默关掉标点挤压**：`pyftsubset` 默认保留的 layout features 不含 `halt/chws/palt/vhal/vchw`，必须显式 `--layout-features+=halt,vhal,chws,vchw`（或 `*`）。同理 `font-feature-settings` 只在字体真有该特性时生效。
4. **clreq 给了可直接当验收标准的数字**：正文行长 17–40 字（横排上限 48、竖排 55，下限 10），行距为字高的 50%–100%（即 `line-height` 1.5–2.0，超过字高不提升易读性），段首缩进 2 字且**段落间原则上不加间距**，汉字与西文/数字之间 ≤ 1/4 汉字宽且行首行尾不加，书籍正文应两端对齐。现有 680px/19px ≈ 35.8 字、1.85 行高**全部合规**；但当前用 `margin-bottom: 0.95em` 段距 + 无缩进 + 无两端对齐，与「书籍正文」体例冲突（见差距章节）。
5. **字体选型按许可分层**：OFL 可放心内嵌（霞鹜文楷、思源宋体/黑体、Noto Serif/Sans CJK、朱雀仿宋、小赖字体、Klee One）；**霞鹜新致宋/新晰黑是 IPA 协议**，作者仓库明确提示「应用软件/网站等嵌入用途需自行评估合规成本」；阿里巴巴普惠体是厂商自定义免费许可（可商用，但再分发/内嵌条款需逐条核实）；方正书宋需商业授权（条款待核实）。

---

## 关键发现

### 1. text-spacing-trim：Chrome 123+ 可用，Safari/Firefox 无，且强依赖字体特性
- **结论**：`text-spacing-trim` 在 Chrome/Edge 123+ 支持；Firefox 未实现（bugzilla 1951795，立场是性能）；Safari/WebKit 未实现（webkit.org/b/252068）。MDN 明确：**字体必须具备 OpenType `halt` 或 `chws`（或两者），否则该属性被禁用**。
- **来源**：<https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/text-spacing-trim>；BCD <https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-spacing-trim.json>；caniuse <https://caniuse.com/mdn-css_properties_text-spacing-trim>；Chrome Status <https://chromestatuslite.com/feature/5170044014690304>
- **证据类型**：官方文档 + 一手数据（MDN BCD）。**置信度：高**

### 2. text-autospace：Chromium 只有「空壳」，Firefox/Safari 才是完整实现
- **结论**：BCD 记录 Chrome 140 起支持 `text-autospace` 属性本身，但 `ideograph-alpha` / `ideograph-numeric` / `auto` 三个值均为 `version_added: false`（crbug 429178779）；Firefox 145、Firefox Android 145、Safari 18.4（iOS 同）完整支持。另注意各浏览器**初始值是 `no-autospace` 而不是规范写的 `normal`**（csswg-drafts #12386）。
- **来源**：<https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-autospace.json>；<https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/text-autospace>；web-features <https://web-platform-dx.github.io/web-features-explorer/features/text-autospace/>
- **证据类型**：一手数据（BCD）+ 官方文档。**置信度：高**
- **推论（研究者）**：WebView2 上写 `text-autospace: normal` 不会产生任何中西文间距；macOS 的 WKWebView（Safari 18.4+）会生效 → **三平台表现不一致**，必须做「引擎探测 + 手工补偿」或统一用自建方案。

### 3. hanging-punctuation：只有 Safari，且历史版本是「部分支持」
- **结论**：BCD：Chrome / Firefox `version_added: false`；Safari 26.5 起完整支持，Safari 10–26.5 为部分支持（`first`/`last` 不支持 U+0027、U+0022，见 WebKit bug 309123）。`allow-end` Safari 10+、`force-end` Safari 16.4+。
- **来源**：<https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/hanging-punctuation.json>；<https://caniuse.com/css-hanging-punctuation>；<https://webstatus.dev/features/hanging-punctuation>
- **证据类型**：一手数据。**置信度：高**
- **推论**：clreq 有「行尾点号悬挂」一节（§6.1.3），但 WebView2 上无法用 CSS 实现；只能作为 Safari 的渐进增强，或用 JS 在行尾测量后加负 margin（成本高、且与 epub.js 分页列宽耦合，不建议）。

### 4. line-break / word-break / overflow-wrap / hyphens / text-align-last：全部可用，但都吃 `lang`
- **结论**：
  - `line-break: strict` — Chrome 25+、Firefox 69+、Safari 13+（caniuse `wf-line-break`）。Baseline widely available（MDN 标注 2020-07 起）。
  - `word-break: auto-phrase` — Chrome/Edge 119+，Firefox/Safari 无（caniuse `wf-word-break-auto-phrase`）。Chrome 官方博客定位为**日语**短语断行。
  - `text-align-last` — Chrome 47+、Firefox 49+、Safari 16+。
  - `hyphens` — Chrome 55+（13+ 起有 `-webkit-`）、Firefox 43+；Safari 需 `-webkit-hyphens` 前缀（BCD 记录前缀支持，无前缀起始版本**待核实**）。
  - `overflow-wrap: anywhere` — 已支持（BCD 已取回，具体起始版本**待核实**）；当前实现用的是 `overflow-wrap: anywhere`（见差距章节）。
- **来源**：<https://caniuse.com/wf-line-break>、<https://caniuse.com/wf-word-break-auto-phrase>、<https://developer.chrome.com/blog/css-i18n-features>、<https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-align-last.json>、<https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/hyphens.json>、<https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/line-break>
- **证据类型**：官方文档 + 一手数据。**置信度：高（版本）／中（Safari hyphens 前缀细节）**
- **推论（研究者）**：`line-break`、`hyphens`、字体回退与 `text-autospace` 都依赖文档 `lang`；EPUB 的 XHTML 常常不带或带错 `lang`，必须在 iframe 文档上显式设置（当前实现未设置，见差距）。

### 5. text-wrap: pretty / balance
- **结论**：`text-wrap: balance` — Chrome 130+、Firefox 124+、Safari 17.5+（Baseline 2024-10）；`text-wrap: pretty` — Chrome/Edge 117+、Safari 26.0+，**Firefox 不支持**。Chromium 的 `pretty` 主要优化「段末孤字」。
- **来源**：<https://caniuse.com/css-text-wrap-balance>、<https://caniuse.com/wf-text-wrap-pretty>、<https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/text-wrap>、<https://github.com/web-platform-dx/web-features/issues/3458>（Baseline 状态争议）
- **证据类型**：一手数据 + 官方文档。**置信度：高**
- **推论**：中文正文用 `pretty` 的收益远小于英文（中文没有孤词问题）；建议**只给标题/书摘/票根用 `balance`**，正文不用 `pretty`（Chromium 侧有额外排版成本，且分页列宽计算可能被影响，需实测）。

### 6. font-feature-settings / font-optical-sizing / font-variation-settings / text-rendering / font-synthesis
- **结论**：
  - `font-optical-sizing` — Chrome 79+、Firefox 62+、Safari 13.1+（BCD）。
  - `text-rendering` — Chrome 4+ / Firefox 1+ / Safari 5+，但 **Chromium 仅在 Windows 与 Linux 生效**（macOS 上无效）；早期 Windows/Linux 版本有破坏字体替换、small-caps、letter-spacing 的 bug。
  - `font-synthesis` — CSS Fonts 4，MDN 已收录；三引擎均支持（**具体起始版本待核实**）。
  - `font-feature-settings` — 三引擎长期支持；`halt`/`palt`/`vert` 是否生效**完全取决于字体是否含该特性**（见发现 7、8）。
- **来源**：<https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/font-optical-sizing.json>、<https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-rendering.json>、<https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-synthesis>、<https://helpx.adobe.com/jp/fonts/web/language-support-and-opentype-features/open-type-syntax.html>
- **证据类型**：一手数据 + 官方文档。**置信度：高（optical-sizing / text-rendering）／中（font-synthesis 版本）**

### 7. 标点挤压的字体侧真相：halt/vhal 与 chws/vchw 互斥，且主流字体正在「二选一」
- **结论**：OpenType 规范规定 `chws` 与 `fwid/halt/hwid/palt/pkna/pwid/qwid/twid/pnum/tnum` **互斥**，应用 `chws` 时应关闭其他横向字宽特性。Chromium 默认同时启用 `halt` 与 `chws`，字体同时拥有两者时会出现**过度挤压**（标点重叠）；社区复现显示 Chromium 140 有回归（139 正常），并与 `Segoe UI` 回退相关。HarfBuzz 也曾讨论把 `halt/vhal/chws/vchw` 加入子集化默认特性列表（issue #4451）。
- **来源**：<https://github.com/lxgw/LxgwWenKai/issues/178>（作者 lxgw 与 NightFurySL2001 的实测对话）、<https://github.com/w3c/csswg-drafts/issues/8293>、<https://github.com/harfbuzz/harfbuzz/issues/4451>、<https://github.com/google/fonts/issues/7532>
- **证据类型**：一手源码/仓库讨论 + 社区实测。**置信度：中高**（Chromium 140 回归为社区复现，未见官方 issue 链接）

### 8. 霞鹜文楷 chws 的实测缺陷（直接影响默认字体决策）
- **结论**：v1.500（2024-09-29）引入 `halt`/`vhal`；v1.522（2026-03-17）加入 `chws`/`vchw`。但社区实测（Chromium 150，`Range.getBoundingClientRect()` + fontTools 解析 GPOS 交叉核对）：v1.522 把 U+FF1B（`；`）步进从 1000 压到 **150**（26px 下 3.9px = 0.15em），而该字形墨迹 x 范围是 **176…300**，步进小于墨迹左界 → 字形被画到行内盒之外，被后继带背景的 `span` 覆盖。**v1.530 的 chws 数据与 v1.522 相同，未修复**；上游已开 issue #192。三种 CSS 组合都不可用：`chws 0` / `text-spacing-trim: space-all` → 全部 1em（比旧版更松）；`"chws" 0, "halt" 1` → 全部半角（偏差更大）。唯一精确还原 v1.521 观感的方法是从 GPOS 整体删除 `chws`/`vchw`（属于分叉字体）。
- **来源**：<https://github.com/TCOTC/siyuan-packages/issues/2>（含逐字符宽度对照表）、<https://github.com/lxgw/LxgwWenKai/issues/178>、<https://github.com/lxgw/LxgwWenKai/issues/192>、<https://github.com/lxgw/LxgwWenKai/blob/main/documentation/add_glyphs_txt/20240929.md>
- **证据类型**：社区实测（含可复现数值）+ 一手仓库记录。**置信度：中高**（数值来自单一 issue 的实测，方法可信但需本项目自测复核）
- **落地含义**：默认字体若用 LXGW WenKai ≥ v1.522，应在阅读面显式 `text-spacing-trim: space-all`（或钉 v1.521），并把这个开关做成「排版调音台」里的可选项 + 出厂默认「关闭」。

### 9. W3C clreq 的可直接量化条款
- **结论**（原文摘录要点）：
  - **行长**：书籍正文一般 17–40 字；最小不宜少于 10 字；横排最大不宜长于 48 字，竖排不宜长于 55 字。
  - **行距**：版心行距多半介于字高的 50%–100%；行距一般不超过字号，超过也不增加易读性。行高 = 字号 + 行距。
  - **段首缩进**：中文出版品以 2 个汉字宽为标准；多栏、每栏字数少时可用 1 字。**书籍正文段落间原则上不加间距**，加空行表示「一节结束」。
  - **中西文间距**：汉字与西文字母/数字之间使用**不多于 1/4 汉字宽**的字距或空白；西文/数字出现在行首或行尾时不加。中文点号前后、开始夹注符号之后、结束夹注符号之前不调整。
  - **标点宽度调整**：大陆与香港多数出版物调整，台湾很多不调整；处理顺序是「先挤压、后禁则」，禁则采用「先挤进、后推出」。
  - **对齐**：中文书籍正文极少左齐右不齐，应两端对齐（末行不必对齐）。
  - **行首行尾禁则**分四级（none / basic / strict / …），并注明大陆依据《标点符号用法》GB/T 15834—2011。
- **来源**：<https://www.w3.org/TR/clreq/>（§2.3 版式、§6.1 换行与禁则、§6.2 对齐、§6.3 标点宽度调整）
- **证据类型**：官方规范。**置信度：高**

### 10. 竖排与 ruby：CSS 侧齐备，引擎侧是独立渲染路径
- **结论**：clreq 覆盖直排（竖排行长上限 55 字、直排中西混排把西文顺时针旋转 90°、直排注音需 1.5 倍以上行距）。CSS 侧 `writing-mode: vertical-rl` + `text-orientation` + `vert/vrt2` 特性齐备，但 `04-reader-engineering.md` 已记录 epub.js 的竖排/ruby 长期 issue（#888、#1093、#1125）。
- **来源**：<https://www.w3.org/TR/clreq/>；<https://github.com/futurepress/epub.js/issues/888>、<https://github.com/futurepress/epub.js/issues/1093>
- **证据类型**：官方规范 + 一手 issue。**置信度：高（规范）／高（issue 状态）**
- **推论**：竖排应继续按 README「已知边界」处理，不在本轮 CSS 补丁范围内；仅需保证新增 CSS 不破坏 `writing-mode`（例如不要全局 `body *` 覆盖 `text-orientation`）。

### 11. 开源可商用中文字体清单（2026 现状）

| 字体 | 许可 | 字重 | 屏显/场景判断 | 来源 |
|---|---|---|---|---|
| 霞鹜文楷 LXGW WenKai | SIL OFL 1.1 | Light / Regular / Medium（v1.500 起 Bold 改名为 Medium） | 楷体，文艺气质；作者自述「不太适合大段正文，更适合诗词等中等长度或注释排版」；单字重 TTF 约 24–27 MB | <https://github.com/lxgw/LxgwWenKai>、<https://github.com/lxgw/LxgwWenKai/releases/tag/v1.522> |
| 霞鹜文楷 GB | SIL OFL 1.1 | 同上 | 严格按 G 源字形修正，适合对字形规范敏感的正文 | <https://github.com/lxgw/LxgwWenkaiGB> |
| 思源宋体 Source Han Serif | SIL OFL 1.1，**LICENSE.txt 含 Reserved Font Name 'Source'** | 7 字重（ExtraLight→Heavy），v2.003 | 正文首选宋体；屏显小字号建议 Regular/Medium | <https://github.com/adobe-fonts/source-han-serif/blob/master/LICENSE.txt>、<https://tug.ctan.org/fonts/notocjksc/SourceHanSerifReadMe.pdf> |
| 思源黑体 Source Han Sans | SIL OFL 1.1 | 7 字重 | UI / 标题 | <https://github.com/adobe-fonts/source-han-sans> |
| Noto Serif CJK / Noto Sans CJK | SIL OFL 1.1（Google Fonts 打包） | 7 字重 | 与思源同源，Google Fonts 侧已做 unicode-range 分片 | <https://raw.githubusercontent.com/google/fonts/main/ofl/notoserifsc/OFL.txt> |
| 朱雀仿宋 Zhuque Fangsong | SIL OFL 1.1（© 2025 璇玑造字；西文暂用 Alegreya，同为 OFL） | Regular（技术预览阶段） | 仿宋正文，民国活字气质；团队请求正式版前暂缓大量传播他人修改版 | <https://github.com/TrionesType/zhuque> |
| 小赖字体 Xiaolai | SIL OFL 1.1（保留名称「小赖/Xiaolai/小濑/Kose」） | 1 字重 | 手写体，收字支持 GB 18030-2022 实现级别 2；适合手账/批注，不适合正文 | <https://github.com/lxgw/kose-font>、<https://sspai.com/post/101040> |
| Klee One | SIL OFL 1.1（Fontworks，2020 The Klee Project Authors） | Regular 400 / SemiBold 600 | 霞鹜文楷的上游；日文为主，汉字覆盖不足 | <https://github.com/fontworks-fonts/Klee>、<https://github.com/google/fonts/blob/main/ofl/kleeone/OFL.txt> |
| 源流明体 GenRyuMin | SIL OFL 1.1（But Ko，基于思源宋体） | 7 字重 | 繁体向、铅字感；**简体正文不建议** | <https://github.com/buttaiwan/genryu-font> |
| 源流黑体 | **未找到对应项目（待核实）** | — | ButTaiwan 系列中已知的是源样黑体 GenYoGothic / 源石黑体 GenSekiGothic | <https://blog.yucheng.me/post/open-source-chinese-font-list/> |
| 阿里巴巴普惠体 3.0 | 厂商自定义免费许可（非 OFL）：免费普通许可，可商用；**除明确授权外未授予其他权利** | 简体 9 字重（含 GB18030-2022 级别 1+2 的 7 字重） | UI/正文皆可；**内嵌与再分发条款需逐条核实** | <https://www.alibabafonts.com/>、<https://github.com/laogou717/dogsc/blob/main/Resources/Fonts/LICENSE.txt> |
| 站酷系列（高端黑/文艺体/酷黑/快乐体/庆科黄油体） | 站酷自定义：免费授权全社会使用（含商用），**禁止改名单独转售** | 单字重 | 标题/装饰，**不适合正文** | <https://www.zcool.com.cn/special/zcoolfonts/>、<https://www.zcool.com.cn/assets/7285916528359271437.html> |
| 方正书宋 | 需方正商业授权（**具体条款待核实**） | — | 传统书籍宋体；本项目不建议内嵌 | <https://www.foundertype.com/> |
| 霞鹜新致宋 / 新晰黑（晰致尚铭系列） | **IPA Font License 1.0（非 OFL）**；作者明确提示「应用软件、硬件操作系统、游戏、网站等嵌入用途需自行评估合规成本」 | — | **本项目（桌面应用内嵌）不建议** | <https://github.com/lxgw/lxgw/blob/main/fonts.md>、<https://ftp.fau.de/ctan/fonts/lxgw-fonts/lxgw.pdf> |

- **证据类型**：一手仓库 LICENSE / 官方站点。**置信度：高（OFL 类）／中（阿里、站酷自定义许可的再分发细节）／低（源流黑体存在性）**

### 12. 最终推荐组合（研究者建议，非来源直述）
- **正文（中文）**：思源宋体 Regular/Medium（Source Han Serif SC）——屏显稳定、7 字重、OFL；备选「霞鹜文楷 GB」作「文艺模式」（默认关闭标点挤压，见发现 8）。
- **正文（拉丁）**：Newsreader（DESIGN.md 已定），通过 `unicode-range` 单独 `@font-face`，避免拉丁字形被 CJK 字体里的西文替换。
- **标题**：思源宋体 SemiBold/Bold，或站酷文艺体仅用于封面/票根这类「场合化资产」。
- **UI**：思源黑体 / 系统无衬线（苹方、微软雅黑 UI、Noto Sans CJK SC）+ 拉丁 Geist（DESIGN.md 已定）。
- **等宽**：代码与密钥输入用系统等宽（Consolas / SF Mono / DejaVu Sans Mono）；**不要用 CJK 等宽字体做代码**。
- **手账/批注**：小赖字体（OFL）作可选「手写体」，仅用于手账与批注，不进正文。

### 13. 字体加载与子集化工程
- **结论**：
  - `pyftsubset` 默认保留的 layout features 为 `calt, ccmp, clig, curs, dnom, frac, kern, liga, locl, mark, mkmk, numr, rclt, rlig, rvrn` 及脚本整形必需特性——**不含 `halt/vhal/chws/vchw/palt`**，必须显式追加。
  - `--flavor=woff2` 需要 Brotli 扩展。
  - CJK 单字重 WOFF2 静态子集约 1.0–3.0 MB，多轴可变字体 2.5–6.0 MB；Google Fonts 把 Noto Sans JP 切成约 120 片、每片约 60 KB 的 `unicode-range` 分片。
  - `unicode-range` 只决定「何时应用某个资源」，**不会让一个大文件变小**；必须先真正切分文件。
  - `font-display`：`swap` 零阻塞期 + 无限交换期（首访必然 FOUT，可能产生 CLS）；`optional` 配合 `<link rel="preload">` 是 Chrome 官方推荐的「零布局抖动」组合（Chrome 83+）。
- **来源**：<https://fonttools.readthedocs.io/en/latest/subset/index.html>、<https://transang.me/unicode-range-and-font-slicing/>、<https://typedrawers.com/discussion/5124/multiple-unicode-range-export-webfont>、<https://github.com/myakura/cleome/blob/main/docs/architecture-and-rationale.md>、<https://web.dev/articles/font-best-practices>、<https://developer.chrome.com/docs/lighthouse/performance/font-display>、<https://web.dev/articles/preload-optional-fonts>
- **证据类型**：官方文档 + 一手仓库 + 评测。**置信度：高**

### 14. 深色主题的字重补偿（grade / halation）
- **结论**：浅色字在深色底上会「发胖」（irradiation / halation）。CHI 2023 的 grade 研究与 Material 3 的可读性研究指出：`grade` 轴可在不改变字宽、不触发重排的前提下调整视觉粗细；Material 的实验**未发现 grade 对深色模式可读性有显著影响**，但明确指出「长段落场景可能不同」，并建议按观感取值。CSS-Tricks / clagnut 的实践是深色下把可变字体的 `wght` 下调一档。
- **来源**：<https://dl.acm.org/doi/full/10.1145/3544548.3581552>、<https://m3.material.io/blog/readability-research>、<https://clagnut.com/blog/2437>、<https://css-tricks.com/dark-mode-and-variable-fonts/>
- **证据类型**：评测（CHI 论文）+ 官方设计文档 + 社区实践。**置信度：中**（对长文阅读的定量收益未被证实，属设计取舍）

### 15. 阅读面参数的经验区间（除 clreq 外的补充来源）
- **结论**：中文网页排版常见「舒适区」建议：字号 16–17px（英文 18–21px）、行高 1.8–1.9（英文 1.4–1.6）、每行 34–38 字（英文 60–75 字符）、段间距大于行高。另有 2019 IEEE ProComm 的中文技术文本行长实验、2021 Interacting with Computers 的简体中文字号/行距手机可读性实验（115 名被试）。**这些是二级来源，clreq 的数字优先级更高。**
- **来源**：<https://imwsz.com/posts/chinese-typesetting-on-web/>、<https://jerrylib.com/articles/20>、<https://dl.acm.org/doi/10.1109/ProComm.2019.00050>、<https://doi.org/10.1093/iwc/iwab020>
- **证据类型**：评测 + 社区总结。**置信度：中**

---

## 可直接落地的规格建议

### A. iframe 注入样式 v2（替换 `web/src/reader.ts` 的 `styles()`）

```css
/* 1) 变量与基础 —— 保持现有 --glow-* 契约不变 */
html{
  background:var(--glow-paper) !important;
  scrollbar-color:var(--glow-sb-thumb) var(--glow-paper);
  scrollbar-width:thin;
  /* 关键：让 line-break / hyphens / text-autospace / 字体回退拿到正确语言 */
  /* 由 JS 在 syncIframeCssVars() 里设置 <html lang>，见 B */
}
body{
  color:var(--glow-ink) !important;
  background:var(--glow-paper) !important;
  font-family:var(--glow-font) !important;
  font-size:var(--glow-font-size) !important;
  line-height:var(--glow-line-height) !important;
  padding:28px 36px !important;
  max-width:var(--glow-width);
  margin:0 auto !important;

  /* 断行：中文按禁则，英文按词 */
  line-break:strict;            /* 行首行尾禁则，clreq §6.1.1 */
  word-break:normal;
  overflow-wrap:break-word;     /* 替代当前的 anywhere：避免英文单词被硬切 */
  hyphens:auto;                 /* 英文书才需要；中文无效果 */
  -webkit-hyphens:auto;

  /* 对齐：clreq §6.2「中文书籍正文极少左齐」 */
  text-align:justify;
  text-align-last:auto;         /* 末行不两端对齐（clreq：末行无须对齐） */
  text-justify:inter-character; /* CJK 用字间调整而非词间 */

  /* 标点挤压：见「开关」小节，默认 space-all */
  text-spacing-trim:space-all;

  /* 渲染 */
  font-kerning:normal;
  font-variant-numeric:tabular-nums; /* 仅数字；不要全局 oldstyle */
  font-synthesis:none;          /* 禁止合成粗体/斜体 → 避免 CJK 假粗体缺字 */
  font-optical-sizing:auto;
  text-rendering:optimizeLegibility; /* Windows/Linux Chromium 生效，macOS 无效 */
  -webkit-font-smoothing:antialiased;   /* 必须写进 iframe 文档，不跨 iframe 继承 */
  -moz-osx-font-smoothing:grayscale;
}
body *:not(pre):not(code):not(blockquote){
  color:var(--glow-ink) !important;
  background-color:transparent !important;
  font-family:inherit !important;
}
p{
  line-height:var(--glow-line-height) !important;
  /* clreq：书籍正文用 2 字缩进、段间不加间距；保留 0.95em 段距作为「网络体例」开关 */
  text-indent:2em;
  margin:0 !important;
}
p + p{margin-top:0 !important}
h1{font-size:1.35em !important;font-weight:500;margin:1.6em 0 !important;text-wrap:balance}
h2{font-size:1.2em !important;text-wrap:balance}
h3,h4{text-wrap:balance}
blockquote{text-indent:0;text-align:start}
li,dd,dt{text-indent:0}
code,pre,kbd,samp{
  font-family:Consolas,"SF Mono","DejaVu Sans Mono","Courier New",monospace !important;
  color:var(--glow-ink) !important;
  text-align:start;hyphens:none;overflow-wrap:normal;
}
::selection{background:color-mix(in oklab,var(--glow-accent) 28%,transparent)}
html[data-reduced-motion="yes"] *{animation:none !important;transition:none !important}
```

**标点挤压开关（三种模式，做成排版调音台选项）**

```css
/* 模式 1「克制」（默认，兼容所有字体） */
body{ text-spacing-trim:space-all; font-feature-settings:normal; }

/* 模式 2「标准挤压」（仅当字体确认含 halt 或 chws 且版本安全时启用） */
@supports (text-spacing-trim:normal){
  body[data-punct="trim"]{ text-spacing-trim:trim-start; }
}

/* 模式 3「半角标点」（标题/短句用，谨慎） */
body[data-punct="halt"]{ font-feature-settings:"halt" 1,"vhal" 1; }
```

**中西文间距（Chromium 无 text-autospace 时的自建方案）**

```css
/* 方案 A（推荐，零 JS）：只在有 text-autospace 的引擎启用 */
@supports (text-autospace:ideograph-alpha){
  body{ text-autospace:ideograph-alpha ideograph-numeric; }
}
/* 方案 B（跨引擎一致，需在导入/渲染阶段包 <span class="lat">）：
   import 阶段用正则把「汉字↔拉丁/数字」边界包成 <span class="lat">…</span>，
   CSS 给 .lat 加 0.125em 两侧间距（clreq 上限 1/4 em，取一半留出 justify 余量） */
.lat{ margin-inline:0.125em; }
```

> 注意：方案 B 会**改变 DOM 与 CFI**。若采用，必须在「一次性规范化 EPUB」阶段做，并版本化 `sanitizer_version`（与 `04-reader-engineering.md` 的建议一致）；不要在 WebView 运行时改 DOM。

**深色主题字重补偿**

```css
html[data-dark="yes"] body{
  /* 可变字体才有效；静态字体请改为换更细的字重文件 */
  font-variation-settings:"wght" 380;   /* 亮色用 400，深色下调约 5% */
  -webkit-font-smoothing:antialiased;   /* 深色下减轻晕染 */
}
```
> 静态字体（如霞鹜文楷 Regular）没有 `wght` 轴，`font-variation-settings` 无效 → 只能在深色主题切到 Light 字重文件，或接受现状。**必须实测**：把同一段文字在明暗两套主题下截图，比较笔画视觉粗细。

### B. 必须补的 JS 侧动作（`web/src/reader.ts`）

```ts
// syncIframeCssVars(doc) 内追加：
const lang = theme?.locale?.toLowerCase().startsWith('en') ? 'en-US' : 'zh-CN';
if (doc.documentElement.lang !== lang) doc.documentElement.lang = lang;
// 同时把书籍自身的 xml:lang 保留在 body 上（若存在），避免覆盖出版方语义

// syncIframeFont(doc) 内把 @font-face 改成：
const rule = `@font-face{font-family:"${theme.font}";` +
  `src:url("${theme.font_url}") format("${ext}");` +
  `font-display:swap;` +                 // 本地文件读取快，swap 足够；避免 FOIT
  `unicode-range:${range};}`;             // 可选：仅覆盖 CJK 区间
```

### C. 参数表（可直接写进 DESIGN.md §2.3 与排版调音台）

| 参数 | 中文正文 | 英文正文 | 中英混排 | 依据 |
|---|---|---|---|---|
| 字号 | 18–20px（默认 19） | 19–21px | 19px | clreq 行距换算 + 现有默认 |
| 行高 | 1.75–1.95（默认 1.85） | 1.5–1.65 | 1.8–1.9 | clreq：行距 50%–100% 字高 → 1.5–2.0 |
| 版心宽 | 620–760px（默认 680 ≈ 35.8 字） | 60–72 字符 | 680px | clreq 17–40 字，横排上限 48 |
| 段首缩进 | 2em | 0 | 2em | clreq §6 |
| 段间距 | 0（书籍体例）/ 0.95em（网络体例，二选一） | 1em | 同中文 | clreq：段落间原则上不加间距 |
| 对齐 | justify | justify | justify | clreq §6.2 |
| 中西间距 | ≤ 0.25em（建议 0.125em） | — | ≤ 0.25em | clreq §6.1.4 |
| 字距 | 0（不要加 letter-spacing） | 0 | 0 | CJK 加字距会破坏网格对齐 |
| 字重 | 400（深色 380 或 Light） | 400 | 400 | grade 研究（中等置信） |
| 标点挤压 | 默认 `space-all` | — | `space-all` | 发现 8 |

### D. 字体子集化流水线（构建期，Rust 侧调用或 CI 脚本）

```bash
# 1) 安装
pip install fonttools brotli zopfli

# 2) 按书（或按全书字符集）做静态子集，必须保留标点挤压特性
pyftsubset LXGWWenKai-Regular.ttf \
  --text-file=book-chars.txt \
  --flavor=woff2 \
  --layout-features+=halt,vhal,chws,vchw,palt,vert,vrt2,locl \
  --no-hinting \
  --desubroutinize \
  --name-IDs='*' --name-languages='*' \
  --output-file=dist/fonts/LXGWWenKai-Regular.subset.woff2

# 3) 若要「动态覆盖」（导入任意书），按 unicode-range 分片（每片 1500–2500 字，≈60–120KB）
#    生成 N 个 @font-face + 一份 CSS；不要指望 unicode-range 本身减小单个文件
```

**验收数字（建议写进 CI）**
- 单片 woff2 ≤ 150 KB；整本书正文所需分片首屏 ≤ 3 片、合计 ≤ 400 KB。
- `font-display` 必须显式声明；FOIT（不可见文本）时长 = 0 ms。
- 字体加载完成后**不重排**：加载前后同一 CFI 的 `getBoundingClientRect().top` 变化 ≤ 1px（否则说明回退字体度量不一致，需调 `size-adjust` / `ascent-override`）。
- 子集化后必须回归标点宽度：对测试串 `「……」；《》：“”；` 逐字符取 `Range.getBoundingClientRect().width`，与未子集化版本差异 ≤ 0.5px。

### E. 阅读面排版验收清单（可测试）

| 项 | 判据 |
|---|---|
| 行长 | 19px/680px 下每行 34–38 个汉字；任何断点不得 < 10 字或 > 48 字 |
| 行首行尾禁则 | 随机抽 200 行，行首不得出现 `，。、；：？！）》」』】…—`；行尾不得出现 `（《「『【` |
| 段首缩进 | 首行左边界 = 正文左边界 + 2em（±0.5px） |
| 两端对齐 | 除末行外，每行右边界与版心右边界差 ≤ 1px |
| 中西间距 | 汉字与拉丁/数字之间视觉间隙 ∈ [0, 0.25em]；行首行尾为 0 |
| 标点宽度 | 连续标点（如 `。」`、`：「`）宽度 ≤ 1.5em；单标点宽度 = 1em 或 0.5em（依模式），不得出现字形被后继元素覆盖 |
| 深色字重 | 明暗两主题同一段落截图，笔画平均宽度差 ≤ 5%（或明确接受差异并记录） |
| 分页/滚动一致 | 同一 CFI 在两种模式下的「首个可见字符」一致（沿用 04 报告判据） |

---

## 与现有实现的差距

对照 `web/src/reader.ts`、`web/src/reader.css`、`crates/core/src/theme.rs`、`DESIGN.md` §2.3、`docs/research/README.md`：

| # | 现状（代码位置） | 问题 | 建议 |
|---|---|---|---|
| 1 | `reader.ts` `styles()`：`body{overflow-wrap:anywhere}` | `anywhere` 会把英文单词在任意字母处硬切，英文书观感差；且影响最小内容宽度计算 | 改 `overflow-wrap:break-word` + `hyphens:auto` |
| 2 | `styles()` 无 `line-break` | 中文行首行尾禁则依赖浏览器默认（`auto`），标点可能出现在行首 | 加 `line-break:strict` |
| 3 | `styles()` 无 `text-align` | 中文正文左齐右不齐，与 clreq「书籍正文应两端对齐」冲突，行尾会出现 1–2 字空洞 | `text-align:justify` + `text-align-last:auto` |
| 4 | `styles()` 用 `p{margin-bottom:0.95em}`，无 `text-indent` | 与 clreq「段首缩进 2 字、段落间不加间距」相反；两种体例混用 | 提供「书籍体例（缩进 2em、无段距）」与「网络体例（段距 0.95em）」二选一，默认书籍体例 |
| 5 | `styles()` 无 `text-spacing-trim` / `font-feature-settings` | 标点挤压行为完全由「字体 + Chromium 默认」决定；换字体即换排版，不可控 | 显式声明 `text-spacing-trim:space-all` 作为默认，并提供模式开关（发现 8） |
| 6 | `syncIframeCssVars()` 不设置 iframe 文档的 `lang` | `line-break`/`hyphens`/`text-autospace`/字体回退都依赖 `lang`；EPUB 常缺 `lang` | 在 iframe `<html>` 上设置 `zh-CN`/`en-US`（保留书籍自身 `xml:lang` 于 body） |
| 7 | `syncIframeFont()` 生成的 `@font-face` 只有 `src:url(...)` | 无 `format()`、无 `font-display`、无 `unicode-range` → 默认 `auto`（有阻塞期，可能 FOIT） | 加 `format()` + `font-display:swap`（本地文件）或 `optional`（配合 preload） |
| 8 | `crates/core/src/theme.rs` `validate()`：字体素材只允许 `ttf/otf` | 无法使用 woff2；用户自带 CJK 字体动辄 20+ MB，全量注入 WebView | 允许 `woff2`，并在导入时做子集化（保留 `halt/chws` 等特性） |
| 9 | `validate()` 范围：字号 14–36、行高 1.3–2.6、版心 400–1100 | 与 DESIGN.md §2.3 的 16–32 / 1.5–2.2 / 540–820 不一致；下限 14px 与 clreq 屏显建议冲突 | 统一到 DESIGN.md 区间，并把 clreq 的 17–40 字换算成「版心 = 字号 × 34~38」的校验 |
| 10 | `reader.css` 的 `-webkit-font-smoothing:antialiased` 只在宿主文档 | 该属性**不跨 iframe 继承**，正文 iframe 内不生效 | 写进 `styles()` 注入的 iframe 样式 |
| 11 | 无 `font-synthesis` | CJK 粗体会被合成（faux bold），README 记录的「三点缺字/粗体回退」问题即此类 | `font-synthesis:none`，并为粗体提供真实字重文件 |
| 12 | 无深色字重补偿 | 深色主题下笔画视觉发胖（发现 14） | 可变字体用 `font-variation-settings`；静态字体换更细字重或实测后记录「接受差异」 |
| 13 | `--glow-font` 是单一家族字符串，DESIGN.md 要求「拉丁 Newsreader」 | 拉丁与 CJK 没有分族，西文会落到 CJK 字体自带的西文字形 | 拆成 `--glow-font-cjk` 与 `--glow-font-latin` + `unicode-range` 分族（BridgeTheme 字段不变，用 CSS 变量在 iframe 内组合） |
| 14 | README「已知边界」已声明竖排/RTL/ruby 不支持 | 与本轮结论一致 | 保持；仅需确保新增 CSS 不覆盖 `writing-mode`/`text-orientation` |
| 15 | 无任何排版回归测试（Playwright 只测位置/空白/批注） | 排版改动无护栏 | 按上文 E 表新增「排版断言」用例（行长、禁则、缩进、对齐、标点宽度） |

---

## 矛盾与缺口

**矛盾**
1. **`text-autospace` 支持状态**：caniuse 的 MDN 派生页显示 Chrome 140+「支持」（<https://caniuse.com/mdn-css_properties_text-autospace>），而 web-features explorer 标为「Chrome 不支持」（<https://web-platform-dx.github.io/web-features-explorer/features/text-autospace/>）。以 BCD 原始 JSON 为准：属性自 140 起存在，但三个实际生效的关键词均为 `false`。**caniuse 的「支持」会误导实现。**
2. **`hanging-punctuation` 的 Safari 版本**：caniuse 页面显示 Safari 17.4+ 完整支持，BCD 显示 26.5 才完整、10–26.5 为部分支持（`first`/`last` 不含 U+0027/U+0022）。以 BCD 为准。
3. **思源宋体是否含 Reserved Font Name**：仓库 `LICENSE.txt` 现文含 `with Reserved Font Name 'Source'`；但仓库 issue #161（2022，已关闭）称没有 RFN。**当前 LICENSE.txt 为准**（修改版不得沿用「Source」名）。
4. **Chromium 的 `chws`+`halt` 双重启用**：作者 lxgw 观察到 Edge 143 上标点重叠；NightFurySL2001 复现为 Chromium 140 的回归（139 正常，且与 Segoe UI 回退相关）。**未找到对应的 Chromium 官方 issue，结论待核实。**
5. **clreq vs 常见网页实践**：clreq 主张书籍正文「段间不加间距 + 2 字缩进 + 两端对齐」，而中文网页/设计系统普遍用「段间距 > 行高 + 无缩进」。**不是事实矛盾，是体例选择**，但必须显式选一个，不能混用（现状混用）。

**缺口（待核实）**
- WebKitGTK（Linux）与 WKWebView（macOS）当前对应的 Safari/WebKit 版本号，以及它们对 `text-spacing-trim`（WebKit bug 252068 仍开放）的实际状态。
- `overflow-wrap: anywhere` 与 `font-synthesis` 的精确起始版本（BCD 已取回但未逐条读取）。
- Safari 无前缀 `hyphens` 的起始版本。
- 方正书宋的当前授权条款与是否在「方正免费字体」名单内。
- 阿里巴巴普惠体 3.0 是否允许**随桌面应用内嵌分发字体文件**（官方声明只明确「下载、安装、使用」）。
- 「源流黑体」是否存在独立项目（ButTaiwan 已知为源样黑体/源石黑体/源流明体）。
- GB/T 15834—2011《标点符号用法》原文未取得（仅通过 clreq 的引用确认其存在与作用），具体条款**待核实**。
- 深色主题字重补偿对**长文阅读**的定量收益（CHI 2023 与 Material 研究均未覆盖长段落场景）。
- 霞鹜文楷 v1.530 的 `chws` 缺陷在本项目实际 WebView2 版本上的复现结果（必须自测）。

---

## 来源清单

**保留（关键）**
- W3C《中文排版需求》clreq — <https://www.w3.org/TR/clreq/>（行长/行距/缩进/中西间距/禁则/对齐的全部数字依据）
- MDN `text-spacing-trim` — <https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/text-spacing-trim>（字体需 halt/chws 的硬性条件）
- MDN BCD `text-autospace.json` — <https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-autospace.json>（Chromium 关键词未实现）
- MDN BCD `text-spacing-trim.json` / `hanging-punctuation.json` / `text-align-last.json` / `font-optical-sizing.json` / `text-rendering.json` / `hyphens.json` — <https://github.com/mdn/browser-compat-data>（版本矩阵）
- caniuse：`wf-line-break` <https://caniuse.com/wf-line-break>、`wf-word-break-auto-phrase` <https://caniuse.com/wf-word-break-auto-phrase>、`css-text-wrap-balance` <https://caniuse.com/css-text-wrap-balance>、`wf-text-wrap-pretty` <https://caniuse.com/wf-text-wrap-pretty>
- Chrome for Developers：CSS i18n 新特性 — <https://developer.chrome.com/blog/css-i18n-features>；Chrome Status `text-spacing-trim` — <https://chromestatuslite.com/feature/5170044014690304>
- LXGW WenKai 仓库与 issue：<https://github.com/lxgw/LxgwWenKai>、<https://github.com/lxgw/LxgwWenKai/issues/178>、<https://github.com/lxgw/LxgwWenKai/issues/192>、<https://github.com/lxgw/LxgwWenKai/blob/main/documentation/add_glyphs_txt/20240929.md>
- 霞鹜 chws 实测缺陷 — <https://github.com/TCOTC/siyuan-packages/issues/2>
- 霞鹜字体总览与 IPA 提示 — <https://github.com/lxgw/lxgw/blob/main/fonts.md>
- 思源宋体 LICENSE — <https://github.com/adobe-fonts/source-han-serif/blob/master/LICENSE.txt>；Read Me v2.003 — <https://tug.ctan.org/fonts/notocjksc/SourceHanSerifReadMe.pdf>
- 朱雀仿宋 — <https://github.com/TrionesType/zhuque>；小赖字体 — <https://github.com/lxgw/kose-font>；Klee One — <https://github.com/fontworks-fonts/Klee>、<https://github.com/google/fonts/blob/main/ofl/kleeone/OFL.txt>
- 源流明体 — <https://github.com/buttaiwan/genryu-font>
- 阿里巴巴普惠体 — <https://www.alibabafonts.com/>、<https://github.com/laogou717/dogsc/blob/main/Resources/Fonts/LICENSE.txt>
- 站酷字库 — <https://www.zcool.com.cn/special/zcoolfonts/>
- fontTools subset 文档 — <https://fonttools.readthedocs.io/en/latest/subset/index.html>
- unicode-range 分片实践 — <https://transang.me/unicode-range-and-font-slicing/>、<https://github.com/myakura/cleome/blob/main/docs/architecture-and-rationale.md>、<https://typedrawers.com/discussion/5124/multiple-unicode-range-export-webfont>
- font-display 策略 — <https://web.dev/articles/font-best-practices>、<https://developer.chrome.com/docs/lighthouse/performance/font-display>、<https://web.dev/articles/preload-optional-fonts>、<https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@font-face/font-display>
- WebView2 Runtime 版本 — <https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/runtime/>
- 深色模式字重 — <https://dl.acm.org/doi/full/10.1145/3544548.3581552>、<https://m3.material.io/blog/readability-research>、<https://clagnut.com/blog/2437>
- CSS Text Module Level 4（ED，含 2026-08-14 WD 之后的变更）— <https://drafts.csswg.org/css-text-4/>

**降级/未采用**
- 各类「免费商用字体合集」SEO 页面（popopot、maoken 二手页、100font 等）——仅用于交叉验证，许可结论一律回到上游 LICENSE。
- `imwsz.com`、`jerrylib.com`、`uxuiopen.com` 等排版经验文章——作为补充区间，不作为验收依据（clreq 优先）。
- 方正字库官网首页（未取到免费字体条款页）——方正书宋授权状态标为待核实。
