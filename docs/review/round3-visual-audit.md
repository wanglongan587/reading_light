# 微光阅读 · 视觉与交互评审（lane: visual-audit）

**评审对象**　`E:/reading_light` 工作树，`0bb6c4c docs(changelog): record the round-3 landing (10 parallel lanes)`（工作树干净，`git status --porcelain` 为空）。
**真源**　`DESIGN.md` v2.4（首行版本号）、`docs/UI_TRIAGE_CONTRACT.md`、`docs/DESIGN_REVIEW.md`（R-01…R-08 + 反 AI-slop 清单）、`docs/research/round2/README.md`。
**性质**　只读评审。未修改仓库任何源码；新增文件全部落在 `target/review/`（已被 `/target/` gitignore）。

---

## 0　取证与证据强度

| 证据 | 命令 / 产物 | 强度 |
|---|---|---|
| 电台 4 场景 | `PROBE_PORT=4293 node tools/probe-many.mjs ../target/review/shots/radio rain_glass,ink_wash_hills,aurora_veil,snowfall_hush station 3000 1280 800` → `shots/radio/*.png`（4 张，着色器 `compile=true link=true glError=0`） | **中**：软件 GL（SwiftShader）单帧，`rafCount` 8–54，**不能判断运动速度与帧时间**；色彩与构图可信 |
| 电台静止态 + DOM 测量 | `target/review/scripts/footnote-radio-shots.mjs` → `shots/radio/05-rain-glass-resting.png` + `measurements-radio.json` | **高**（DOM/计算样式为实测值） |
| 阅读面 9 张 | `target/review/scripts/reader-shots.mjs` → `shots/reader/01…09*.png` + `measurements.json` | **高**（同一页与仓库基线 `web/tests/__screenshots__/visual/reader-night-book-style-on-win32.png` 版式一致，说明本机渲染环境与基线机一致） |
| 书摘卡 / 票根 PNG | `GLOW_DUMP_CARD=… GLOW_DUMP_SHORT_CARD=… GLOW_DUMP_TICKET=… cargo test -p glow-reading --bin glow-reading quotecard -- --nocapture` → `shots/card/*.png`，**15 passed / 0 failed**（日志 `target/review/quotecard-test.log`） | **高**（真实光栅化，非版式估算；已 `touch crates/core/src/lib.rs crates/desktop/src/app/mod.rs` 后重编译，日志显示 `Compiling glow-core / glow-reading`） |
| 像素级测量 | PIL 脚本对上述 PNG 做墨迹包围盒 / 空白带 / 对比度实算（数值见 §3、§4 与 §8 附录） | **高** |

**证据边界（必须随结论一起读）**

1. 全部截图是 **Chromium 仿真视口 + 软件 GL**，不是真机窗口。真实 GPU 下的色散玻璃、帧时间、暂停呼吸均**未验**。
2. 本机**没有安装霞鹜文楷**（`C:/Windows/Fonts` 无 LXGW/WenKai），默认字体栈 `crates/core/src/model.rs:1215` 实际落到 **Noto Serif SC**。所有「字阶/行长/字形」的判断都是在 Noto Serif SC 上取得的；换回霞鹜文楷后字宽与断行会变，**版心与行长的结论仍成立，笔画粗细与灰度结论需重取**。
3. 电台 4 场景用 `fullDensity=1`（`probe-many.mjs` 硬编码），**粒子密度是上限而非默认值**；`05-rain-glass-resting.png` 同样是 `fullDensity=1`。
4. 电台 4 场景的台是 `deep-space-sleep`（深空星眠声景），其背景图 `assets/scene-prism.png` 由 `crates/desktop/src/radio.rs:402` 真实指派，**不是探针替身**。
5. 票根 PNG 里的完读信来自**单元测试夹具**（`quotecard.rs` 测试里的短句），不是 `crates/core/src/mood.rs:268 offline_completion_letter()` 的出厂默认（约 130 字）。§4.3 中「票根中部 324px 空白」这一条**随信的长短变化**，见该条目的限定。
6. 我在探针里用 `selectNodeContents` + 合成 `mouseup` 造选区，与 `web/tests/reader.spec.ts` 同法；**真实指针拖选的手柄避让未验**。

---

## 1　逐张评审

### 1.1 阅读面（`shots/reader/`）

| 截图 | 观察 | 结论 |
|---|---|---|
| `01-reader-book-style-off.png` | 19px / 35.15px（1.85），正文墨 `#1A324C` on `#F8FCFF` = **12.69:1**（AAA）。文本列 x=208…816，**左右各 208px 完全居中**；段距 18.05px（0.95em）。整页只有一个强调色元素（顶部 2px 进度条，0% 时几乎不可见）。 | 留白与密度：**通过**。1024 宽下正文占 59%、留白 41%，接近 Kinfolk 式书页。 |
| `02-reader-book-style-on.png` | 首行缩进 **38px = 2em**、两端对齐、段距 0；像素实测两端对齐行右缘 **x=814**，版心右缘 816（差 2px）；`text-justify: inter-character`。开关由 `configure` 原地完成：`sameIframeElement=true`、`iframeCount=1`、`opened` 事件仍为 1、`error` 事件 0、CFI 前后一致。 | 体例开/关：**通过**（§2.4 + §7.2 零闪白）。 |
| `03-reader-jump-back.png` | 条位于 y=614、**距底 64px**（与 §3.5 一致）；`role=group`；主按钮文案 `回到「第一章 窗边」`（带原章节名）；容器 190×42，主按钮 140×32，关闭钮 **32×32**；只动 `opacity/transform`，160ms `cubic-bezier(.22,1,.36,1)`。 | 位置/动效/可达：**通过**。两处与文档不符，见 §3-M2、§3-M3。 |
| `04-reader-selection-pill.png` | 微墨条 366×42、`border-radius:8px`、纸色实底；**距选区上方 10px、水平偏差 1px、不与原句相交**；四墨点命中区 32×32（可见 18px 圆点 + 2px 纸色描边）；三组（墨点 / 注脚 / 回响+摘录）。 | 第一阶：**通过**。但条**盖住了上一行文字**（`今天有些疲…` 被遮一半），见 §4-A3。 |
| `05-reader-highlight-margin.png` | 琥珀墨 `#9E5E16` 填充（≈24%），文字仍清晰；页边色标 3×20px、0.88 不透明度、命中区 32×32。 | 墨痕：**通过**。色标离正文右缘 **174px**（贴在窗口最右），见 §4-A4。 |
| `06-reader-night-book-style-on.png` | 墨/纸 **13.10:1**；派生 muted `#A2ABA7` **6.50:1**；强调 `#6BC29E` **7.17:1**。暗色下角部暖/冷晕可辨但克制。 | 暗色空间：**通过**。 |
| `07/08-style-sample-off/on.png` | 体例边界逐条实测：首段 `indent 0`、第二段 `38px`、行内居中 / 样式表居中 / blockquote / li 全部 `indent 0`、末段 `38px`、h1 `text-align:start` 不参与两端对齐。 | §2.4 全部条款：**通过**。blockquote **无任何视觉标识**（`border-left:0px`、背景透明），见 §4-A5。 |
| `09-reader-footnote-card.png` | 300×151、8px 圆角、3px 强调色左边线；词头 15px 衬线 600、拼音 12px 无衬线强调色（**实拍确认是无衬线，不是 Times New Roman**）、释义 13px、来源 12px muted。 | 卡片本体：**通过**。关闭钮 28×28，见 §3-M4。 |

**阅读面共性**：`document.getAnimations()` 在 3 秒前后都返回同一条 **`ambient-drift`（54s、infinite、`will-change:transform`）** → 阅读面默认持续取帧。这是本次评审唯一的**规格级**问题，见 §3-M1。

### 1.2 电台（`shots/radio/`）

| 截图 | 观察 | 结论 |
|---|---|---|
| `rain_glass.png` / `05-rain-glass-resting.png` | 自研珠粒/细流场：珠滴有折射高光与擦雾轨迹，**卡片内的珠滴被 `backdrop-filter: blur(12px)` 正确模糊**（放大对比 `crops/radio-card-inside.png` vs `crops/radio-card-outside.png`）。静止态已按基线做法 dismiss 首入提示。 | 雨窗：**通过**，是本项目最有辨识度的自研视觉。 |
| `ink_wash_hills.png` | 远山/水汽分层、底部雾带，无粒子噪声；与歌词卡不争。 | **通过**，最「治愈」的一个。 |
| `aurora_veil.png` | 竖向光幕，色彩收敛在青绿—蓝紫，低饱和。 | **通过**。 |
| `snowfall_hush.png` | 全屏均匀白点，`fullDensity=1` 下密度偏高、颗粒感明显；更像「星空」而不是「落雪」。 | 密度：**待调**（默认密度未验）。 |
| 顶栏 / 控制轨 / 调频带 | 顶栏按钮 100×36、控制轨 9 颗 40×40（均 ≥32）；强调色只有 `#D9944E`（= §6.2 灯琥珀）一种，出现在「101.4 MHz」、指针、音量滑块、当前台按钮；`aria-valuetext="101.4 MHz，深空星眠声景"` 已带台名；空闲 4s 后 `data-top-idle=true`（容器降到 0.8 不透明度）。 | 单一强调色与可达：**通过**。调频盘高度 28px，见 §3-M5。 |

**电台共性**：玻璃（`--glass-rim: inset 0 0 2px 1px rgba(255,255,255,.34), inset 0 0 10px 4px rgba(255,255,255,.14)` + 6 层 5% 阴影）是 §6.2 明确允许的材质，**不是 AI-slop**；但白色内发光 34% 是暗底上最亮的一层，见 §4-A7。背景图 `scene-prism.png` 的紫蓝渐变 + 彩虹色散光束是**出厂资产**（`radio.rs:402`），是全套里最接近「紫蓝渐变」slop 的一处，见 §4-A8。

### 1.3 书摘卡与完读票根（`shots/card/`）

| 截图 | 观察 | 结论 |
|---|---|---|
| `quote-sky.png`（短摘录） | 960×1240；墨色正文 KaiTi 400、约 36px、**实测每行 18–19 个全角字**（box 710px）；强调色 `#1F66A6` 用了 7 处（上下光束、页眉胶囊 + 装饰圆点、引号图形、批注左条与标签、出处短横、页脚徽标）。空白带实测：**页眉→引号 215px**、**批注→出处 214px**（合计约 35% 画布）。 | 材质与克制：**通过**；短摘录的空洞与页眉胶囊：**待改**（§3-M6、§4-A1、§4-A2）。 |
| `quote-stress.png`（长摘录） | 同版式下最大空白带仅 83px，版面被内容填满。 | **通过**。证明空洞是「固定画布 + 居中」在短内容下的产物。 |
| `ticket-lantern.png` | 无编号、无分钟数、无打卡统计（测试 `ticket_png_carries_zero_performance_markers` 断言）；撕线 + 两侧半圆缺口 + 朱砂印，版式完整。**但**：① 书名标题渲染成**无衬线粗体**（`crops/ticket-title.png`），而同一张票的引文是 KaiTi（`crops/ticket-quote.png`）；② 印章填色是硬编码 `0xb43d2c`（= §2.2 的 **Danger** 令牌）；③ 日期出现两次（右上 `2026-12-07` 与 `梭罗 · 完读于 2026-12-07`）；④ 票根底部内边距 143px vs 顶部 66px。 | 概念：**通过**；三处必须改（§3-M7、§3-M8、§3-M9）。 |

---

## 2　值得保留（不要在后续迭代里被改掉）

| # | 事实 | 证据 |
|---|---|---|
| K1 | 正文 AAA 与唯一强调色纪律：12.69:1 / 13.10:1，辅助字 5.33 / 6.50，强调字 5.80 / 7.17，全部过线；静止页面上除 2px 进度条外没有第二个彩色元素 | `measurements.json` + 截图像素 |
| K2 | 书籍体例的**原地热切换**：同一 iframe 元素、`opened` 事件不增加、CFI 不变、零 error | `hotSwitch` |
| K3 | 体例边界条件逐条正确（首段/居中/引用/列表不缩进，标题不两端对齐） | `styleSampleOn` |
| K4 | 微墨条几何：距原句 10px、水平偏差 1px、不压原句、8px 圆角、纸色实底、墨点 32×32 命中 | `pillPlacement` / `selectionPill` |
| K5 | 跳转回退条：距底 64px、带原章节名、160ms 只动 opacity/transform、关闭钮 32×32 | `jumpBack` |
| K6 | 雨窗自研着色器 + 玻璃模糊分层；电台单一强调色 + `aria-valuetext` 带台名 | `crops/radio-card-*`、`measurements-radio.json` |
| K7 | 票根**零编号、零统计、零徽章**；撕线与印章的器物感是全套里最「高级」的一处 | `ticket-lantern.png` |
| K8 | 墨色四色与语义色分家：墨点用 `#9E5E16 / #2C7352 / #AF4556 / #4D5E91`，与 §2.2 表逐值一致 | `selectionPill.dots` |

---

## 3　必须改（附最小修法与像素/参数）

**M1　阅读面默认持续取帧（违反 DESIGN §6.3「静止态严格 0 FPS」「灯光全部静态」与 §2.2「静态暖晕」）**
`web/src/reader.css:19-21` 的 `#ambient-light` 挂 `animation: ambient-drift 54s … infinite` + `will-change:transform`。实测：打开书后 3 秒前后 `document.getAnimations()` 均为 `[{name:"ambient-drift", playState:"running", duration:54000, iterations:∞}]`（`measurements.json → motion`）。减动时两条路径都已关闭（`:22-23`），但**默认状态（reduced_motion=false）下阅读面永远在出帧**。
最小修法：删掉 `@keyframes ambient-drift` 与 `will-change`，把 `#ambient-light` 固定为静态渐变；或把动效改成「仅在电台/专注等明确场景开启」。若要保留呼吸感，至少把它挪进 `html[data-reduced-motion="false"]` 之外的可选开关，并在 §6.3 的例外清单里登记。
补充：角部实测色偏仅 **≤3%**（左上 `(246,247,246)`、右下 `(241,248,255)` vs 纸 `(248,252,255)`），**视觉强度是克制的**——问题只在帧，不在观感。

**M2　`#selection-pill` 及其祖先没有 `font-family`，拉丁文本会落到 Times New Roman（§2.3 明令禁用）**
`web/src/reader.css:4`（`html,body`）与 `:68`（`#selection-pill`）都没有声明字体族；实测 `#selection-pill` 的计算字体是 **`16px "Times New Roman"`**。今天条内可见文字都在 `.pill-action`（`:82` 自带 12.5px 雅黑栈）里，所以**尚未可见**；但只要往条里加一个不带字体的元素（或 en-US 下出现拉丁标签），就会踩到禁用字体。同一处还让条的字号与其它浮层不一致（16px vs `#zen-bar`/`#jump-back` 的 12.5px）。
最小修法：给 `html,body` 加 `font-family:"Microsoft YaHei UI","PingFang SC","Noto Sans CJK SC",system-ui,sans-serif`，并在 `:68` 补 `font:500 13px/1.2 <同一栈>`。

**M3　`DESIGN.md` §3.5「已知缺口 ②」已过期：关闭钮现在是 32×32**
实测 `closeRect = 32×32`（`reader.css:64` 已写 `min-inline-size:32px;min-block-size:32px`）。缺口 ①（`aria-label` 固定中文）**仍然成立**（实测 `aria-label="跳转回退"`、`closeAria="关闭回退条"`，未随语言切换）。
最小修法：改文档把 ② 划掉；① 按 §8 第 29 项接 i18n。

**M4　纸边注脚卡的关闭钮 28×28，低于 §2.3 的 32×32 桌面下限（与 §3.5 记录的是同一类问题，但文档没记这一处）**
`web/src/reader.css:98`：`#fn-close{min-inline-size:28px;min-block-size:28px}`，实测 `28×28`。
最小修法：改成 32px（与 `#jump-back-close` 一致）。

**M5　调频盘命中区高度 28px，低于 §2.3 的 32×32（它是 §6.4 唯一的频率入口）**
`web/src/radio/radio.css:447`：`#fm-dial{block-size:28px}`，实测 924×28；没有 `::before` 扩命中区。
最小修法：`block-size:32px`，或加 `#fm-dial::before{content:"";position:absolute;inset:-6px 0}` 把命中区扩到 40px 而不改视觉（FM 丝带高 40px，空间够）。

**M6　书摘卡页眉胶囊是固定 300px 宽，短标题下有 119px（40%）空胶囊**
`crates/desktop/src/quotecard.rs:1313` 写死 `BoxRect::new(pad_x, cy+56, 300, 36)`。像素实测：胶囊 x=144…443（300px），内容（装饰圆点 + `晴空旧书房 · 书摘`）只到 x=324 → 右侧 **119px 空着**。票根同款（`:1706` 216px 宽，`完读纪念票根` 只占约 130px）。
最小修法：按 `measure_text_width` 结果取 `text_w + 34 + 24` 作为胶囊宽；或直接去掉胶囊与 8px 圆点，改成 13px muted 标签 + 1px 12% 结构线（同时消掉「徽章感」）。

**M7　票根书名标题渲染成无衬线粗体，与同卡引文（KaiTi）不是同一字族**
`quotecard.rs:1758` 请求 `font_family:"KaiTi", weight:700`；`crops/ticket-title.png` 是等线粗体（YaHei/Noto Sans Bold 一类），`crops/ticket-quote.png`（weight 400）才是 KaiTi。同一 `resolve_font_family`（`:1931`）在 400 下解析成功、700 下落到无衬线——最可能的原因是 KaiTi 家族没有粗体字面、cosmic-text 在该字重下回退到了通用无衬线（**未验证，标记为假设**）。
最小修法：标题改 `weight:500/400`（KaiTi 48px 本身已足够有分量），或标题改用有真粗体的 `Noto Serif SC`。

**M8　票根印章用了 §2.2 的 Danger 令牌色，且是硬编码**
`quotecard.rs:1650`：`let seal_bg = QuoteCardPalette::rgb_bytes(0xb43d2c)`（Brick Terracotta，§2.2 的 Danger/Destructive）。§2.2 规定「语义色与墨色只表达状态或书摘分类」——印章既不是状态也不是分类；而且写死色值，九套空间里它都是同一个红。实测印章对灯笼纸 `#201B26` 只有 **2.92:1**（印章内白字 5.48:1 达标）。
最小修法：二选一——① 在 §2.2 增一个 `seal` 令牌（如 `#A8422E`）并在九套空间里逐一验 3:1；② 印章填色改走 `palette.accent_hex`（灯笼为 `#D99852`，与整卡同色系）。**需要主会话裁决**，因为「朱砂印」是文化选择。

**M9　票根日期重复 + 底部内边距失衡**
日期出现两次（右上 `2026-12-07` 与 `梭罗 · 完读于 2026-12-07`）。卡内上下内边距实测 **顶部 66px / 底部 143px**（印章下沿 y=997，卡片下缘 y≈1140）。
最小修法：删掉 `ticket_meta` 里的 `完读于 {date}`（保留右上日期），或反过来删右上；把 `tear_y`（`:1692`，现为 `cy + ch - 300`）改成 `max(content_bottom + 48, cy + ch - 300)` 并让卡片高度随内容收缩，底部内边距回到 66px。

---

## 4　可以更妙（不改也不违规，但改了会更「高级、优雅、治愈」）

**A1　短摘录的两段 215px 空洞**　`quote-sky.png` 实测：页眉→引号 215px、批注→出处 214px，合计约占画布 35%；`quote-stress.png`（长摘录）最大空白仅 83px。设计意图是「正文组居中」（有测试 `short_excerpt_is_vertically_centered…`），但结果是出处被钉在底部、离正文 214px。建议：短摘录（≤3 行）把画布高度降到 960，或把出处上移 到「批注下沿 + 40px」，只让页脚钉底。

**A2　书摘卡正文行长只有 18–19 字**　box 710px、字号约 36px → 19.7 字/行；`MAX_CJK_CHARS_PER_LINE=26` 没有成为约束。clreq 横排建议 24–48 字。建议正文降到 **32–34px**（→ 21–22 字/行），可读性更稳、行数从 3 降到 3 但行内节奏更匀。

**A3　微墨条会盖住上一行文字**　`fitsClean` 只避让**选区所在行**（`reader.ts:494-497`），不避让其它行；实测条盖住了上一段 `今天有些疲…` 的右半。建议：把「选区上方最近的文本行」也加入避让，优先落在 18px 段间空隙里。

**A4　页边色标离正文 174px**　`reader.css:31` 是 `position:fixed; right:2px`，1024 宽下贴在窗口最右，正文右缘在 816。建议：`right:max(2px, calc((100vw - var(--glow-width)) / 2 - 40px))`，让它读作「页边」而不是「窗口边」。

**A5　blockquote 没有任何视觉标识**　实测 `border-left:0px`、背景透明，只剩浏览器默认 40px 缩进；§2.4 只要求体例不改它的背景，没禁止加结构线。建议注入 `blockquote{border-inline-start:1px solid color-mix(in oklab,var(--glow-ink) 12%,transparent);padding-inline-start:1em}`（§2.2 的 12% 结构线）。

**A6　选区底色是强调色蓝，与四色墨痕不是同一套语言**　`reader.ts:1054` 的 `::selection` 用 28% accent；于是「选中」是蓝、「划线」是琥珀/苔/玫/暮。建议 `::selection` 改 12% 墨色，让页面上唯一的彩色标记只有四色墨。

**A7　电台玻璃的白色内发光 34% 偏亮**　`radio.css:1513`。暗底上它是全页最亮的一层（截图里每个胶囊都有明显亮边）。建议降到 **18–22%**（`rgba(255,255,255,.20)` + `inset 0 0 8px 3px rgba(255,255,255,.08)`），玻璃感仍在、噪音减半。

**A8　`scene-prism.png` 的紫蓝渐变 + 彩虹光束**　这是出厂资产（`radio.rs:402` 给 `deep-space-sleep`），也是本套里唯一命中「紫蓝渐变」slop 判据的画面；它是**内容/资产**问题，不是 chrome 问题。建议：把色散光束收到 2 个色相、把饱和度降到 35% 以下，或给「深空星眠」换 `scene-night.png`。

**A9　电台心跳形收藏钮**　歌词卡右上角的空心心形（`crops/radio-card-inside.png`）是全套里最「通用 App」的一个符号；§3.4.3 已禁止书海行内出现心形。建议换成书签/「收藏」文字或线性书签图标。

**A10　`snowfall_hush` 密度**　`fullDensity=1` 下像星空而非落雪。建议默认密度上限降到 0.6，并让雪片有大小/速度分层（当前颗粒几乎等大）。

**A11　阅读面派生 muted 比主题 muted 更淡**　forest 派生 `#586B7E`（5.33:1）vs 主题 `#425F7D`（6.43:1）；night 派生 `#A2ABA7`（6.50:1）vs 主题 `#9FB8AF`。两者都过 4.5:1，但 WebView 与原生外壳的辅助字不是同一个灰。建议：主题 id 已知时直接用主题 muted，自定义主题才派生。

**A12　阅读面首屏顶部留白**　实测 iframe 在外壳里 `y=-69`（= 28px body padding + 41px h1 margin 正好被滚出视口），章节标题的墨迹落在 y=13…37，**距 WebView 顶边 13px**。仓库基线图同样是这个偏移，所以是稳态而非探针假象；但真实窗口里 WebView 之上可能还有原生页眉，**未验**。建议在真机确认：若 WebView 顶就是窗口内容顶，把锚点对齐到 `y=28px` 而不是 0。

---

## 5　反 AI-slop 逐行（`docs/DESIGN_REVIEW.md` §2）

| 禁止项 | 结论 | 证据 |
|---|---|---|
| 打卡 / 连续天数 / 断签 | **未命中** | 票根无分钟数、无天数（`ticket-lantern.png` + `ticket_png_carries_zero_performance_markers`） |
| 排行 / 热度 / 「N 人在读」 | **未命中** | 三张卡与全部截图无比较类文案 |
| 完读编号 | **未命中** | 票根草稿 `ticket_no: 42` 未被渲染，PNG 里只有日期 |
| 装饰双语眉题 / 全大写眉题 | **未命中** | 页眉胶囊为单语 `晴空旧书房 · 书摘` / `完读纪念票根` |
| 徽章 / 胶囊 / 统计条 | **部分命中（弱）** | 书摘卡与票根的页眉胶囊（固定宽、内容不足 60%）——M6；电台顶栏胶囊由 §6.2 授权 |
| 吉祥物 / 宠物 / 表情 / 火花 / 拖尾 | **未命中** | 无角色化装饰；心形是 SVG 图标（A9） |
| 庆祝动效 / 成功弹窗 | **未命中** | 无；票根只有静态印章 |
| 打断式 Toast（成功路径） | **未命中** | 划线后零 Toast、零抢焦点（`05` 截图 + 事件流） |
| 模板话术 / 预写感悟 / 单字硬配古诗 | **未命中（需注意）** | 完读信是 §4.3 允许的「离线完读信」，且 `mood.rs:268` 用真实书名/分钟/首条划线拼装；但它仍是模板句式，票根上会印出「恭喜你安静地走完了…最后一页」，建议在 §5 里显式登记为「允许的模板」以免后续评审误判 |
| 运营横幅 / 推荐墙 / 封面墙 / 等大网格 | **未命中** | 阅读面与电台均无 |
| 硬编码单主题色 / 纯黑底 / 霓虹 / 彩虹描边 / 发光投影 | **命中 1 处** | 印章 `0xb43d2c` 硬编码（M8）；电台背景图是彩虹色散（A8，资产） |
| 呼吸式骨架 / 装饰光标 / 指针追踪 | **命中 1 处** | 阅读面 `ambient-drift` 无限循环（M1）；加载骨架本身是静态的 |
| 第二处进度 / 常驻播放条 / 计时胶囊 | **未命中** | 阅读面只有顶部 2px 一处进度；电台进度/音量属不同页 |
| 阅读中付费弹窗 / 开屏推广 / 强制登录 | **未命中** | — |

---

## 6　未验（需要补证据，不要写成通过）

1. 真机窗口（非 Chromium 仿真）下的全部结论；特别是 A12 的顶部留白、电台色散玻璃、暂停呼吸。
2. 霞鹜文楷实际安装时的字形/字宽/断行（本机落到 Noto Serif SC）。
3. 电台 `snowfall_hush` / `rain_glass` 的**默认**粒子密度（探针固定 `fullDensity=1`）。
4. 减动、强制颜色、200% 缩放、390 宽与 en-US 下的阅读面与电台（本次只跑了 zh-CN、1024×720 / 1280×800、减动关闭）。
5. 真实指针拖选时的手柄避让与「空间不足翻到下方」分支。
6. 票根在短完读信以外的**默认**长信（约 130 字）下的版面——本次 PNG 用的是测试夹具短句。
7. `ambient-drift` 是否真的产生合成帧：本次证据是「无限运行动画 + `will-change:transform`」，未在真机用 `motion_frame_requests` 或外部帧计数复核。

---

## 7　需要主会话裁决

1. **M8 印章色**：保留朱砂红但从 Danger 令牌里拆出来，还是改走 accent？（文化选择 vs 令牌纪律）
2. **M1 阅读面 0 FPS**：直接静态化，还是作为「可选的纸面呼吸」并写进 §6.3 例外清单？
3. **§2.2「实心主键反用 paper 作字色」在电台不可满足**：纸字 `#F4EBDD` on 灯琥珀 `#D9944E` 实算只有 **2.14:1**；实现用的是胡桃底 `#16110E`（**7.40:1**）。建议把条文改成「反用后 < 4.5:1 时改用该空间深底墨色」，否则实现永远与条文冲突。
4. **版心语义**：滑块值是 `body` 的 border-box 宽度（含两侧 36px 内边距），默认 680px 实际只给 **608px 文本列（32 字/行）**。是改 `box-sizing:content-box` 让 680 真的是版心，还是在 UI/文档里写明「含内边距」？

---

## 8　附录：关键实测值

```
阅读面（1024×720，forest，19px/1.85，width=680）
  body max-width 680 / box-sizing border-box / padding 28px 36px
  → 文本列 608px，x=208…816（左右各 208px 居中），32 个全角字/行
  墨/纸 12.69:1 · 派生 muted 5.33:1 · 强调 5.80:1
  两端对齐行右缘 x=814（版心右缘 816）
  首行缩进 38px（2em）· 段距 0（体例开）/ 18.05px（体例关）
  微墨条 366×42 r=8 · 距选区 10px · 水平偏差 1px · 墨点命中 32×32
  跳转回退条 190×42 · 距底 64px · 主按钮 140×32 · 关闭钮 32×32 · r=999px
  页边色标 3×20px @0.88 · 命中 32×32 · 距正文右缘 174px
  注脚卡 300×151 r=8 · 左边线 3px accent · 关闭钮 28×28
  动效：ambient-drift 54s infinite（running）
电台（1280×800，deep-space-sleep，fullDensity=1）
  accent #D9944E · ink #F4EBDD · muted #C4B09D
  歌词卡 680×224 r=18 · 底 rgba(16,12,10,.38) · backdrop blur(12px)
  歌词 28px/47.04px · text-shadow 0 2px 14px rgba(14,10,8,.42)
  顶栏按钮 100×36 · 控制轨 40×40 · 调频盘 924×28
  glass-rim inset 白 34% + 14%
书摘卡 / 票根（960×1240）
  短摘录空白带 215px + 214px；长摘录最大 83px
  页眉胶囊 300px 宽，内容仅占 162px
  票根：信与撕线之间 324px；卡内上/下内边距 66px / 143px
  印章 #B43D2C on #201B26 = 2.92:1；印章内白字 5.48:1
  电台实心主键：#16110E on #D9944E = 7.40:1（纸字方案 2.14:1 不达标）
```

**产物清单**（全部在 `target/review/`，已被 gitignore）
`shots/reader/01…09*.png` + `measurements.json`；`shots/radio/{rain_glass,ink_wash_hills,aurora_veil,snowfall_hush,05-rain-glass-resting}.png` + `measurements-radio.json`；`shots/card/{quote-sky,quote-stress,ticket-lantern}.png`；`crops/*.png`（11 张放大对照）；`scripts/{reader-shots,footnote-radio-shots}.mjs`；`quotecard-test.log`。
