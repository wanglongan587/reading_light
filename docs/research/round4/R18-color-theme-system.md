# R18 · 色彩与主题系统：九套「微光空间」的科学升级（第四轮增量）

> **增量基线**：`docs/research/round3/R10-color-tokens-theming.md`（第三轮，已覆盖 OKLCH 派生工具边界、APCA/WCAG 3 现状、Radix 色阶、`.glowtheme` 校验链、昼夜随动接口、Leonardo/culori）。本轮**只写它没写的东西**：① 九套强调色/墨痕/语义色的 **OKLCH 实测值**与由此暴露的门禁模型错误；② **色觉障碍可辨性**的量化风险排序与零成本修法；③ 暗色模式明度/彩度补偿的**一手实证**（含其适用边界）；④ 一个**不需要修订 §6.3** 的主题切换过渡方案；⑤ 现有 tokens 与 `web/src/reader.css` 的逐条问题清单（带行号）。
>
> **检索限制（如实记录）**　本轮 `web_search` 的 Exa provider 全程 HTTP 429（免费配额耗尽），`tavily` 无 key，因此**零「搜索发现型」证据**；`source_check` 未使用。全部证据改为直接抓取权威 URL：**Europe PMC REST API**（替代搜索引擎做文献检索，本轮 4 组查询）、PMC 全文 JATS XML、MDN / MDN browser-compat-data 原始 JSON、DTCG 2025.10 规范、pantone.com、jfly.uni-koeln.de（Okabe & Ito）、colorspacious 文档、crates.io API、npm registry、GitHub raw LICENSE。**Pantone 2027 年度色、WGSN/Coloro 2026–2027 年度色本轮未取得（404 / 页面未给色号），标「待核实」。**
>
> **本轮无计算工具**　运行环境只有文件读写与网络工具，**没有 shell**，因此**无法执行 `node scripts/check-contrast.mjs` 或任何求解脚本**。本报告所有 OKLCH / 对比度 / ΔE 数字均为**作者按公开公式手算**，方法与误差见下；**没有给出任何新的 hex**（新 hex 必须由构建期脚本生成并过门禁）。

## 摘要（5 条可执行）

1. **强调色门禁必须从 HSL 饱和度换成 OKLCH chroma。** 九套强调色的实测显示两者排序不一致（Spearman ρ ≈ 0.60）：`howl` 的 HSL S 全场最低（29.9%）但 chroma 排第 5；`spirited` 的 HSL S 只有 47.4% 却是**全场最高 chroma（0.134）**。现行「S < 80%」既没有限制感知彩度，也会在暗色端误杀柔和色（R10 已用 Radix 暗色 step-11 指出，本轮用项目自身色值给出「漏放」这一半）。
2. **四色墨痕与语义色在红绿色盲下有两对会塌缩，且修法几乎免费。** 亮色「苔藓/干玫」的 OKLab b 差只有 **−0.002**、暗色只有 **+0.016**（两者的区分几乎全在红绿轴上）；亮色「危险/警告」与暗色「危险/成功」同理。修法不是改色相，而是**把明度差从 0.02–0.04 拉到 ≥ 0.05**，四个 hex 的色相/彩度都不动，对比度门禁仍全部通过。
3. **主题切换不要做颜色渐变，改做「色片展开」**：从被点中的空间色块上长出一块同色矩形，用 `transform` 在 140ms 内铺满，铺满后揭掉。**只动 transform，完全落在 §6.3 的属性白名单与 0 FPS 约束内**，不需要修订规格；代价是原生面与正文 WebView 必须各画一块并同步。
4. **令牌真源锁死 sRGB 且强制 `hex`，而 DTCG 2025.10 明确支持 `oklch` 并把 `hex` 降为可选 fallback。** 放宽 `scripts/tokens-build.mjs` 的 `colorSpace === "srgb"` 断言，是把 OKLCH 变成真源（而不是旁路脚本）的唯一前提。
5. **立即可修的六个实现缺陷（都不需要改规格）**：`reader.css` 的 `--muted-ink` 默认值与 forest 令牌漂移；`html[data-dark="yes"]` 让三套暗色空间共用一个不在令牌里的 `--muted-ink`；`:root{color-scheme:light dark}` 与主题极性可能打架；`#ambient-light` 的暖晕在几何上覆盖正文栏左上角约 6% α（与「不触及阅读栏」的注释不符）；`.zen-btn` 过渡了 `background-color`/`border-color`（超出 §6.3 白名单）；`#warm-filter` 用 180ms（不在 v2.5 的 140/100 令牌表里）且其颜色没有令牌、没有对比度对。

## 关键发现

### A. 调色板科学：本项目色值的 OKLCH 实测

**方法与校准（必须先读）**　sRGB 分量按 §2.2 线性化（`c ≤ 0.04045 ? c/12.92 : ((c+0.055)/1.055)^2.4`），相对亮度 `Y = 0.2126R + 0.7152G + 0.0722B`；OKLab 用 Björn Ottosson 公布的矩阵（`l = 0.4122214708r + 0.5363325363g + 0.0514459929b` 等）后开立方再线性组合；`C = √(a²+b²)`、`h = atan2(b,a)`。**校准**：同一套算术复现了 DESIGN §2.1/§2.2 公布的 **7 个比值**，最大偏差 ≤ 0.01——forest 墨/纸 12.690（公布 12.69）、forest 强调/底 4.924（4.92）、亮色墨痕 sage 5.534（5.53）/ rose 5.347（5.35）/ warning 5.906（5.91）、暗色墨痕 rose 5.995（5.99）、暗色 danger 6.070（6.07）。HSL S 按 `crates/core/src/theme.rs:70-87` 的同式手算（`denom = 1 − |2l − 1|`）。**误差**：L ±0.005、C ±0.004、h ±1.5°、比值 ±0.5%（整数通道取整）。**必须由 `scripts/check-contrast.mjs` 与一个 OKLCH 求解脚本复核后才可写进令牌。**

1. **九套强调色的 OKLCH 实测**（来源：`design/tokens/glow.tokens.json` + DESIGN §2.1 的色值；OKLCH 为本报告手算）。证据类型：**计算**（一手色值 + 公开公式）｜置信度：中（色值高，派生值中）

   | id | 强调色 hex | HSL S（DESIGN 公布） | OKLCH L | OKLCH C | OKLCH h | 备注 |
   |---|---|---|---|---|---|---|
   | `forest` | `#1F66A6` | 68.5% | 0.500 | 0.123 | 250.0° | 默认主题；chroma 第 2 高 |
   | `paper` | `#8A5E3B` | 40.1% | 0.521 | 0.076 | 58.6° | chroma 第 2 低 |
   | `totoro` | `#336E47` | 36.6% | 0.487 | 0.088 | 152.8° | |
   | `spirited` | `#A8443C` | 47.4% | 0.519 | **0.134** | 27.2° | **chroma 全场最高** |
   | `howl` | `#5F5196` | **29.9%** | 0.481 | 0.109 | 291.1° | HSL S 最低，chroma 却排第 5 |
   | `kiki` | `#9F5027` | 60.6% | 0.521 | 0.118 | 45.9° | 与 `paper` 强调色 ΔE_OK 仅 0.047 |
   | `night` | `#6BC29E` | 41.6% | 0.749 | 0.100 | 165.1° | |
   | `lantern` | `#D99852` | 64.0% | 0.730 | 0.117 | 66.2° | 暗色里 chroma 最高 |
   | `prism` | `#7FA9CE` | 44.6% | 0.718 | 0.071 | 245.6° | chroma 全场最低 |

2. **HSL 饱和度与 OKLCH chroma 在本项目内部就已经不是同一件事。** 按上表求秩相关：**Spearman ρ ≈ 0.60**（Σd² = 48，n = 9），且存在三处明确倒置——`howl`（HSL 最低 / chroma 第 5）、`prism`（HSL 第 5 / chroma 最低）、`spirited`（HSL 第 6 / chroma 最高）。也就是说：**现行门禁放行了全场彩度最高的颜色，同时对最柔和的暗色强调色保持误杀风险**。来源：同上表 + `crates/core/src/theme.rs:70-87,178,252`。证据类型：**计算 + 一手源码**｜置信度：高（结论）/ 中（数值）

3. **R10 建议的「accent.c ≤ 0.12」会把默认主题判为不合格。** `forest` 强调色的 chroma 实测 **0.123**，高于 0.12；`spirited` 0.134、`kiki` 0.118、`lantern` 0.117 也在边缘。**不要把 0.12 写成常量**，改为「上限 = 现有九套实测 chroma 最大值 × 1.25，且新提案不得超过该上限」，由脚本算出并写进令牌扩展。来源：本报告计算 + R10 §1。证据类型：**计算**｜置信度：中

4. **强调色的明度是分极性锁死的，这决定了修订的可行域。** 六套亮色强调色的 L 全部落在 **0.481–0.521**（带宽 0.040），三套暗色落在 **0.718–0.749**（带宽 0.031）。含义：① 强调色对纸/底的对比度几乎完全由**极性**决定，「性格」只来自色相与彩度；② **任何修订只要不动 L（±0.01）就基本不动 §2.2 的门禁结果**，但必须注意 WCAG 只看相对亮度——同 L 不同 C 的 Y 可差约 7%（`forest` L 0.5004 → Y 0.1255，`spirited` L 0.5194 → Y 0.1279，`paper` L 0.5211 → Y 0.1373），所以仍须复核。来源：本报告计算。证据类型：**计算**｜置信度：中

5. **两套亮色空间的强调色在 OKLab 里几乎重合。** `paper`（L 0.521 / C 0.076 / h 58.6°）与 `kiki`（L 0.521 / C 0.118 / h 45.9°）的 **ΔE_OK ≈ 0.047**（L 差 0.000，a 差 −0.042，b 差 −0.020）；作为对照 `forest` 与 `howl` 为 0.085、`forest` 与 `spirited` 为 0.240。含义：切换这两套空间时**强调色几乎不变**，两套空间的差异全靠纸/底/墨色承担。来源：本报告计算。证据类型：**计算**｜置信度：中

6. **墨痕与语义色的 chroma 分布（同一方法）**：

   | 令牌 | 亮色 hex · OKLCH (L / C / h) | 暗色 hex · OKLCH (L / C / h) |
   |---|---|---|
   | 墨痕 amber | `#9E5E16` · 0.543 / 0.116 / 62.5° | `#E0A854` · 0.768 / 0.121 / 75.3° |
   | 墨痕 sage | `#2C7352` · 0.501 / 0.089 / 160.4° | `#6CC096` · 0.743 / 0.103 / 160.7° |
   | 墨痕 rose | `#AF4556` · 0.537 / 0.139 / 13.3° | `#DF8A97` · 0.725 / 0.104 / 10.2° |
   | 墨痕 prism | `#4D5E91` · 0.491 / 0.085 / 269.1° | `#92A8D6` · 0.732 / 0.071 / 264.9° |
   | 语义 danger | `#B43D2C` · 0.527 / **0.158** / 31.0° | `#E68A82` · 0.729 / 0.114 / 25.6° |
   | 语义 success | `#2B6B4A` · 0.477 / 0.085 / 158.2° | `#78C29B` · 0.755 / 0.094 / 160.0° |
   | 语义 warning | `#8D551A` · 0.503 / 0.103 / 62.2° | `#DFAC60` · 0.776 / 0.111 / 75.6° |

   **亮色 danger 的 chroma 0.158 是整个令牌文件里最高的值**（高于任何强调色）。如果把「低饱和」写成全站 chroma 预算，语义色与 rose 墨痕会先超标。来源：`design/tokens/glow.tokens.json` + 本报告计算。证据类型：**计算**｜置信度：中

### B. 色觉障碍可辨性（第三轮完全没覆盖的角度）

7. **Okabe & Ito 的官方页面明确写着「低饱和色更难分辨」，这与本项目的「治愈低饱和」品牌方向正面冲突。** 原文（[Color Universal Design](https://jfly.uni-koeln.de/color/)，Masataka Okabe / Kei Ito，2002 首发、2008 修订）：「Compared to vivid colors (with higher saturation), low saturation colors are especially hard to distinguish. For example, "sky blue and pink", "gray, pale sky blue and pale green"」；「Avoid the combination of colors that have the same brightness but different only in hue」；「Avoid using red characters on dark background」；「dark red appears almost as black」（红色盲）；「When using two warm colors or two cool colors, put distinct differences in brightness or saturation」。同页给出患病率：**白人男性 1/12（8%）、亚洲男性 1/20（5%）、非洲男性 1/25（4%）** 为红绿色盲；蓝色盲（tritanope）约 **0.001%**。同页的调色板规则：红用朱红（vermilion）而非纯红、绿用偏蓝绿、黄绿区间全部回避、紫用偏红紫、暖冷交替使用。**该页的调色板色值以图片给出、正文未列 hex，本报告不给近似 hex。** 证据类型：**官方文档（一手，两位作者均为强红色盲）**｜置信度：高

8. **本项目四色墨痕的实际 CVD 风险排序（量化）。** 用「把 OKLab 的 a 轴置零」作为红绿色盲的**一阶近似**（真实 Machado 矩阵会同时改变 L 与 b，红色盲还会让红变暗；本近似**只用于排序风险，不用于放行**）：

   | 极性 | 色对 | ΔE_OK（正常视觉） | a 轴置零后 | 判定 |
   |---|---|---|---|---|
   | 亮 | 墨痕 sage ↔ rose | 0.222 | **0.036** | ⚠ 最高风险 |
   | 亮 | 语义 danger ↔ warning | 0.091 | **0.026** | ⚠ |
   | 亮 | 语义 danger ↔ success | 0.226 | 0.070 | 可辨 |
   | 亮 | 墨痕 amber ↔ rose | 0.108 | 0.071 | 可辨 |
   | 暗 | 墨痕 sage ↔ rose | 0.202 | **0.024** | ⚠ 最高风险 |
   | 暗 | 语义 danger ↔ success | 0.193 | **0.031** | ⚠ |
   | 暗 | 墨痕 amber ↔ rose | 0.129 | 0.107 | 可辨 |
   | 暗 | 语义 danger ↔ warning | 0.096 | 0.075 | 可辨 |

   根因：**亮色 sage 与 rose 的 OKLab b 分别是 +0.0300 与 +0.0319（差 −0.002），暗色是 +0.0342 与 +0.0185（差 +0.016）**——两者的区分几乎全部落在红绿轴上，正是 Okabe & Ito 点名的「同亮度、仅色相不同」。同类问题在语义色上换了一对（亮色是 danger↔warning，暗色是 danger↔success）。来源：本报告计算 + 上一条。证据类型：**计算 + 官方文档**｜置信度：中（排序高，绝对值低）

9. **精确模拟有现成的权威实现，不必自己写矩阵。** [colorspacious 参考文档](https://colorspacious.readthedocs.io/en/latest/reference.html) 提供 `machado_et_al_2009_matrix(cvd_type, severity)`，支持 `protanomaly` / `deuteranomaly` / `tritanomaly` 与 `severity ∈ [0,100]`（非 10 的倍数时线性插值），矩阵取自 Machado et al. 2009 的补充数据；文档同时给出 `deltaE()`（默认在 CAM02-UCS 里算欧氏距离）。同页的 CVD 患病率与 Okabe & Ito 一致（protanomaly ≈ 2% 白人男性、deuteranomaly ≈ 6%、tritanomaly < 0.1%）。来源：colorspacious 官方文档。证据类型：**官方文档**｜置信度：高

10. **v2.5 已经落地了形状编码，这是一半的解法；剩下的一半是明度差。** DESIGN §2.2 v2.5 修订已给四色各一种形状（琥珀＝圆/胶囊、苔藓＝方、干玫＝三角、暮蓝＝菱形），`web/src/reader.css` 的 `.margin-mark[data-color]::before` 与 `.hl-dot[data-color]` 实现了它，并写明「颜色不得作为唯一提示」。因此 CVD 风险**不是无障碍缺陷，而是「颜色通道冗余度不足」**；把明度差拉开后，即使形状被裁掉（如强制颜色下）颜色仍可辨。来源：DESIGN §2.2 v2.5 + `web/src/reader.css`（`.margin-mark` 段）。证据类型：**一手源码 + 规格**｜置信度：高

### C. 暗色模式的明度 / 彩度补偿：有一手实证，但适用边界很窄

11. **「亮色变暗、暗色变亮、彩度按原彩度比例下降」有 2026 年的实证模型。** [Kim, Lee & Suk, *PLOS One* 21(1):e0339392（2026-01-21，CC BY）](https://europepmc.org/article/MED/41564014)：实验一让 **31 名设计专业学生**在黑底上手工调整 **18 个虚构 logo** 的颜色；结论是「bright colors became darker, whereas dark colors became brighter」「overall the adjusted colors … became more grayish and less saturated」；**彩度越高降得越多**（Spearman **ρ = −0.88, p < .01, N = 18**），低彩度色几乎不动；**除红与蓝外色相变化 < 4°**，红、蓝需要色相修正（降彩度时红向紫、蓝向绿微调，引用 Hung & Berns 的查找表）。实验二用 **89 名参与者**、36 个 logo（18 虚构 + 18 商业，含 Samsung / Starbucks / IKEA）做偏好调查，调整后的版本总体更受偏好，**对原本偏暗的颜色效果最明显**；且「调整幅度大 ≠ 偏好下降」（ρ = −0.13, p = .46）。来源：[Europe PMC 全文 JATS XML](https://www.ebi.ac.uk/europepmc/webservices/rest/PMC12822999/fullTextXML)。证据类型：**一手研究**｜置信度：中
    - **适用边界（必须一起引用）**：作者自陈局限——只有 18 个颜色、**8 个高彩度色 + 1 个灰**、两个色调档；「its effectiveness in adjusting low-chroma colors remains limited」，低彩度色的目标值更多来自插值而非实测；背景只测了**纯黑**，而真实暗色界面是各种灰与有色底。**本项目九套强调色的 chroma 只有 0.071–0.134，正落在该模型的数据域之外；三套暗色纸面是 `#192825` / `#201B26` / `#161F2B`，也不是纯黑。** 因此只能引用它的**方向**（彩度按比例降、红蓝做色相修正、亮暗向中间收敛），**不能引用它的具体数值**。
    - **同行评议记录里有一条对统计的批评**（同一 PMC 页面的 reviewer comment）：全文只有两个 Spearman 检验、组间差异既无表也无图、**对比度变化「not quantified nor tested for significance」**。这进一步把该文的证据强度压到「方向可用、数值不可用」。

12. **暗色下文字颜色有可引用的方向性证据。** [Fan et al., *Sensors* 24(11):3516（2024）](https://europepmc.org/article/MED/38894307)：负极性下**红色文字视觉疲劳最高、黄色最低**，黄色与白色的认知表现更好；提高环境照度可减轻疲劳但幅度随文字颜色而变。另一项 2026 年的色立体视研究（[Ramasubramanian et al., *Br Ir Orthopt J* 22(1)](https://europepmc.org/article/MED/41797875)，30 名受试者，iPad 50cm）：黑底上**纯蓝文字的调节滞后最大（0.61 D）**、**73.33%** 的受试者认为最难读，红色滞后最小（0.18 D）。含义（推断）：`lantern` 的暖墨 `#F5E9D6` 与琥珀强调色方向正确；`prism` 的冷蓝强调色应保持低彩度（本已 0.071，最低）。证据类型：**一手研究**｜置信度：中（单研究、样本小）

13. **「暗色主题更易读」没有证据支持；正极性（深字浅底）在一批研究里一致更优。** [Pan et al., *AEM Educ Train* 5(2):e10505（2021）](https://europepmc.org/article/MED/33898909) 综述 32 篇：14pt 字号显著优于更小字号、Verdana/Arial 显著优于 Times New Roman、**正极性在多项测量上显著优于负极性**、亮度越高字符识别准确率越高；[Dobres et al., *Ergonomics* 59(10)（MIT AgeLab + Monotype）](https://europepmc.org/article/MED/26727912)：humanist 字体显著优于 square grotesque、**黑字白底显著优于白字黑底**；[Muhamad & Amali, *Iran J Public Health* 52(8)（2023）](https://europepmc.org/article/MED/37744537) 系统综述 28 篇：高亮度对比 + 正极性 + 适当颜色更受偏好。**含义（推断）**：暗色空间是舒适与审美选择，不是易读性选择，因此**不要为了「柔和」去压低暗色墨/纸对比度**——本项目三套暗色的墨/纸已在 13.10–14.09，方向正确，应保持；柔和度应从 chroma 与墨色暖度来。证据类型：**一手研究（综述 + 实验）**｜置信度：中

14. **暖光 / 蓝光：第三轮的「待核实」本轮核实了，结论是不写疗效。** [Cochrane 系统综述 CD013244.pub2（Singh et al., 2023-08）](https://europepmc.org/article/MED/37593770)：纳入 **17 项 RCT**（5–156 人，随访 <1 天至 5 周），结论是蓝光过滤镜片**可能不减轻**短期用眼疲劳（低确定性）、**对 CFF 无临床意义差异**、**对最佳矫正视力「很可能几乎无影响」**（MD 0.00 logMAR，95% CI −0.02 至 0.02，156 人，中等确定性）、**睡眠质量效果不确定**（6 项 RCT 148 人，3 项有改善 3 项无差异）、**没有任何 RCT 评估 colour discrimination / contrast sensitivity / 血清褪黑素**。[2026 年综述（Khorrami-Nejad et al., *Ther Adv Ophthalmol*）](https://europepmc.org/article/MED/41602785) 方向一致。**反例（必须记录）**：[Sahihalnasab et al., *Clin Optom* 18:655502（2026-11-27）](https://europepmc.org/article/MED/43121999) 的双盲 RCT（96 人、3 个月）报告蓝光过滤镜片显著降低 DES 症状评分并提高泪膜稳定性（TBUT P=0.002），但对调节、双眼视与睡眠相关参数无显著纵向效应。**产品口径**：暖光是体感与审美参数，界面文案不得出现疗效宣称，也不得宣称「护眼」。证据类型：**一手研究（系统综述 + RCT）**｜置信度：高（综述结论）/ 中（单 RCT 反例）

15. **昼夜随动依赖的 `suncalc` 许可本轮核实了。** npm registry 的 `suncalc/latest` 元数据（**2.1.4**，`_id: suncalc@2.1.4`，`_npmUser: mourner`）**没有 `license` 字段**；仓库 [`LICENSE`](https://raw.githubusercontent.com/mourner/suncalc/master/LICENSE) 原文为「Copyright (c) 2026, Volodymyr Agafonkin. All rights reserved.」+ 两条再分发条件 + 免责声明 = **BSD-2-Clause**。这关闭了 R10 与第三轮总纲的「suncalc 许可待核实」。**注意：许可必须从仓库 LICENSE 取，不能从 registry 元数据取。** 证据类型：**一手源码**｜置信度：高

### D. 2026 色彩趋势（只写能核实的）

16. **Pantone 2026 年度色是 `PANTONE 11-4201 TCX Cloud Dancer`；2025 是 `PANTONE 17-1230 TCX Mocha Mousse`。** 来源：[pantone.com 官网「Past Colors of the Year」列表](https://www.pantone.com/color-of-the-year)（页面同时列出 2024 `13-1023 TCX Peach Fuzz`、2023 `18-1750 TCX Viva Magenta` 等）。**连续两年是暖中性、低彩度方向**（暖棕 → 云白），与本项目的暖纸面识别同向。**官网只给 TCX 编号，不发布 sRGB hex，本报告不给近似 hex。** 同页已上线「Pantone Color of the Year 2027」入口（文案「Four cities. One unforgettable moment.」），但**本轮抓取到的页面未给出 2027 的色号与名称 → 待核实**。WGSN/Coloro 的 2026–2027 年度色页面返回 404 → **待核实**。证据类型：**官方文档**｜置信度：高（2025/2026）/ 低（2027）

17. **「自然视觉特征影响心理结果」有 2026 年的综述，但颜色本身没有被单独分离出来。** [El Madani et al., *JMIR Ment Health* 13:e102807（2026-11）](https://europepmc.org/article/MED/43056182) 范围综述纳入 **61 项研究、4630 名参与者**：沉浸式虚拟自然（IVN）总体改善心理健康与自然联结；环境特征比较类研究（n=30）指出**视觉特征（亮度与植被密度）、听觉刺激与交互性显著影响结果**；作者同时声明证据受方法学异质性、实验室单次干预为主、青少年样本稀少限制。**推断**：这条支持「电台场景的亮度与植被密度、以及声景联动值得做」，但**不能**用来支持任何具体的色相或彩度取值。证据类型：**一手研究（范围综述）**｜置信度：中

### E. 主题体验与令牌工具链

18. **DTCG 2025.10 的 color 模块明确支持 `oklch`，且 `hex` 是可选 fallback。** [DTCG Color Module（2025.10，Candidate Recommendation，标注「This specification is considered stable」）](https://www.designtokens.org/tr/2025.10/color/)：支持的 `colorSpace` 键包含 `srgb / srgb-linear / hsl / hwb / lab / lch / oklab / oklch / display-p3 / a98-rgb / prophoto-rgb / rec2020 / xyz-d65 / xyz-d50`；OKLCH 分量为 `Lightness [0–1]`、`Chroma [0–∞)（实践 ≤ 0.5）`、`Hue [0–360)`；`hex` 为 optional，「A string that represents a fallback value … MUST be formatted in 6 digit CSS hex」；gamut mapping 一节是**非规范性的**（「translation tools MAY use the gamut mapping algorithm that best fits the use case」）。含义：`scripts/tokens-build.mjs` 里 `assertType(colorSpace === "srgb", …)` 与「必须带 hex」两条断言**比规范更严**，放宽它们不违反 DTCG。证据类型：**官方规范**｜置信度：高

19. **View Transitions 在 WebView2 可用，但第三轮已把它列入「不做」清单。** [MDN BCD `api/Document.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/api/Document.json)：`Document.startViewTransition` **Chrome 111**（`options` / `types` / `update` 参数 **Chrome 125**）、Firefox 144；`Document.activeViewTransition` **Chrome 142**。第三轮总纲 §3.2 明确把「View Transitions、interpolate-size、呼吸式骨架」列为与 §6.3 冲突而否决。本轮**不复活它**：给出一个不需 View Transitions、不需修订 §6.3 的方案（见「规格 §4」）。证据类型：**一手数据（BCD 原始 JSON）+ 内部裁决记录**｜置信度：高

20. **封面取色自适应与现行规格直接冲突。** DESIGN §2.2 v2.5 把书房封面暖晕的色锚点钉死为 `0xd8a65a`「不随主题」，并登记为「封面暖晕唯一允许的固定锚点」的明示例外；同时 §2.2 规定「每套只用一个功能强调色」。因此**「封面取色 → 改强调色」在任何情况下都不可做**；封面取色若要做，只能落在**不承载功能**的面上（例如封面图未加载时的占位底色、书摘卡/票根的装饰线），并且必须先在 §2.2 登记为第二个明示例外。原生侧取色可用 [crates.io `kmeans_colors` 0.7.1](https://crates.io/api/v1/crates/kmeans_colors)（2025-09-08，**MIT OR Apache-2.0**，1935 行 Rust，`default = ["app"]`，作为库使用需 `default-features = false` + `palette_color`），但新增 Rust 依赖按 AGENTS §6.2 必须单独立项。证据类型：**规格 + registry 元数据**｜置信度：高（冲突与许可）/ 中（可用性）

21. **程序化纸纹在 WebView 侧有规范依据，但与第三轮的「noise 0」结论冲突。** [MDN `feTurbulence`](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Element/feTurbulence)（规范：Filter Effects Module Level 1）提供 `baseFrequency` / `numOctaves` / `seed` / `stitchTiles` / `type` 五个属性，其中 `stitchTiles` 正是让噪声**可无缝平铺**的开关，因此可以在构建期生成一张 128×128 的可平铺噪声瓦片并以 data URI 平铺，运行时零图片资源、零帧。**但第三轮 R01 #13 把「`depth 0` / `noise 0`」列为「高级感」的量化要素**（第三轮总纲 §1.2 复述）。因此纸纹**只能进封面 / 票根 / 书摘卡等「物件」**，不能进正文阅读面与书房底面。证据类型：**官方文档 + 内部裁决记录**｜置信度：高

## 可直接落地的规格

### 1. 强调色门禁替换规格

| 项 | 现状 | 建议 | 落点 |
|---|---|---|---|
| 阻断判据 | `accent_saturation < 0.80`（HSL S） | `oklch_chroma(accent) ≤ C_MAX[极性]`，`C_MAX` 由脚本从现有九套实测最大值 × 1.25 生成（当前实测最大：亮色 0.134 / 暗色 0.117） | `crates/core/src/theme.rs:178`（`is_passing`）、`:229-241`（`failing_pairs`）、`:252`（`audit_theme`） |
| 告警判据 | — | HSL S ≥ 0.80 只出告警，不阻断；文案保留现有中英措辞 | 同上 |
| 新增报告字段 | — | `accent_oklch: (L, C, h)`、`accent_chroma` | `ThemeContrastReport`（`theme.rs:163-170`） |
| 极性一致性 | 已有（`is_dark_hex`，L < 0.179） | 保留；另加一条「纸面 L 与声明极性一致」 | `theme.rs:53-56` |
| 令牌侧 | 只有 thresholds + pairs | `com.glow.contrast` 扩展里加 `chromaCeiling: { light, dark }` 与一条 `accentChroma` 断言 | `design/tokens/glow.tokens.json` + `scripts/check-contrast.mjs` |
| DESIGN | §2.2「HSL 饱和度 **< 80%**」 | 改为「OKLCH chroma ≤ 脚本生成的上限；HSL 饱和度仅告警」——**需修订 DESIGN §2.2** | DESIGN.md §2.2 |

### 2. 九套空间的调色板修订建议

原则：**不动 L（保持 ±0.01）、不动纸/墨/弱墨**（它们已通过全部门禁），只允许动强调色的 C 与 h；所有新值必须由构建期求解器生成 hex 并过 `check-contrast.mjs` 的全部 15 类对。**下表的目标值是 OKLCH 目标，不是 hex；本轮不给 hex。**

| id | 保留 / 修订 | 目标 OKLCH（强调色） | 理由（证据） | 必须满足的门禁 |
|---|---|---|---|---|
| `forest` | 保留（可微降 C） | L 0.500 / C 0.115–0.123 / h 250° | 默认主题，chroma 已达 0.123；R10 的 0.12 上限会误判它 | 强调/纸 ≥ 4.5、强调/底 ≥ 4.5、纸/强调 ≥ 4.5、边界 ≥ 3.0 |
| `paper` | 保留 | L 0.521 / C 0.076 / h 58.6° | chroma 第 2 低，无 CVD 风险 | 同上 |
| `totoro` | 保留 | L 0.487 / C 0.088 / h 152.8° | — | 同上 |
| `spirited` | **建议降 C** | L 0.519 / C ≤ 0.120 / h 27.2° | 实测 chroma 全场最高（0.134），HSL S 只有 47.4% 说明门禁看不到它 | 同上；另需复核 `accent-on-backdrop`（现 4.77） |
| `howl` | 保留 | L 0.481 / C 0.109 / h 291.1° | HSL S 最低但 chroma 中上，是「HSL 门禁不可用」的最佳反例 | 同上 |
| `kiki` | 保留（可与 `paper` 拉开 h） | L 0.521 / C 0.118 / h 45.9° → 可选 h 38–42° | 与 `paper` 强调色 ΔE_OK 仅 0.047，切换时强调色几乎不变 | 同上 |
| `night` | 保留 | L 0.749 / C 0.100 / h 165.1° | 暗色里 chroma 适中 | 同上 |
| `lantern` | **建议降 C** | L 0.730 / C ≤ 0.105 / h 66.2° | 暗色里 chroma 最高（0.117）；KAIST 方向是「彩度越高降得越多」（ρ=−0.88），但该模型对低彩度与有色暗底不适用 → 只作方向，不作数值 | 同上 |
| `prism` | 保留 | L 0.718 / C 0.071 / h 245.6° | chroma 全场最低；黑底纯蓝文字调节滞后最大（0.61 D），保持低彩度正确 | 同上 |

**明确不做**：不新增第十套空间（R10 已提 6 套新主题提案，本轮不重复）；不改纸/墨/弱墨；不引入第二个品牌色。

### 3. 色觉障碍修复规格（四个 hex，色相与彩度都不动）

| # | 令牌 | 现状 L | 目标 L | 目标 ΔL | 预估对比度变化（一阶估计，Y ∝ L³，误差可达 ±10%） | 门禁 |
|---|---|---|---|---|---|---|
| 1 | 亮色墨痕 `sage` `#2C7352` | 0.501 | **≤ 0.470** | 与 rose（0.537）从 0.036 → ≥ 0.067 | sage/纸 5.53 → 约 6.3（更安全） | 墨痕/纸 ≥ 4.5、墨/合成填充 ≥ 7.0 |
| 2 | 暗色墨痕 `rose` `#DF8A97` | 0.725 | **≤ 0.690** | 与 sage（0.743）从 0.018 → ≥ 0.053 | rose/纸 5.99 → 约 5.3 | 同上 |
| 3 | 亮色语义 `warning` `#8D551A` | 0.503 | **≤ 0.470** | 与 danger（0.527）从 0.024 → ≥ 0.057 | warning/纸 5.91 → 约 6.2 | 语义/纸 ≥ 4.5、语义/底 ≥ 4.5 |
| 4 | 暗色语义 `danger` `#E68A82` | 0.729 | **≤ 0.700** | 与 success（0.755）从 0.026 → ≥ 0.055 | danger/纸 6.07 → 约 5.5 | 同上 |

- **同一条规则**：四色墨痕两两、语义色两两，在 `a 轴置零` 近似下的 ΔE_OK **≥ 0.05**（推断阈值；须用 `machado_et_al_2009_matrix(…, severity=100)` 的真实模拟复核后定值）。
- **配套**：形状编码（v2.5 已落地）保持不变；强制颜色下形状与系统描边必须保留。
- **需修订 DESIGN §2.2**（表中的 hex 与公布比值都要改）。
- **不要用「改色相」来修**：把 rose 转向品红或把 sage 转向青绿在 OKLab 里只能把 |Δb| 拉到 0.04–0.05，且会改变「干玫 / 苔藓」的意象；明度差是更便宜、更稳的手段。

### 4. 主题切换体验规格：「色片展开」（只动 transform，不需修订 §6.3）

**入口与布局**（与 R10 一致，不重复）：氛围胶囊主区 → 同一浮层的「阅读空间」页；九宫格 + 自定义区 + `随昼夜` 开关 + `暖光` 滑块；不新增常驻项。

**应用路径（零闪白，R10 已定，本轮只补两条）**
1. Rust 写 `State::theme` → 走既有 `configure` 下发**完整** `theme`（与 §2.4「排版零闪白」同路）；正文 WebView 原地改 CSS 变量，不重建 DOM、不动 CFI、不丢墨痕与草稿光标。
2. **同时**把 WebView 的 `prefers-color-scheme` 钉成与主题极性一致（`ICoreWebView2Profile::put_PreferredColorScheme`，WebView2 1.0.1210.39 起；R10 已给），并且**把 `web/src/reader.css:12` 的 `color-scheme: light dark` 改成由 `html[data-dark]` 驱动**（见问题清单 #3）。
3. 电台 WebView 若在挂载，同步同一极性。

**过渡：色片展开（140ms，`cubic-bezier(.22,1,.36,1)`，只动 `transform`）**

| 步 | 动作 | 约束 |
|---|---|---|
| 0 | 记录被点中色块的屏幕矩形 `R0`（原生侧由 GPUI 给出；WebView 侧由 `getBoundingClientRect()` 给出） | 不新增常驻结构，只临时插入一个节点 |
| 1 | 插入色片：`background = 新主题的 paper`，`border-radius: 8px`，`transform-origin: 0 0`，初始 `transform: translate(R0.x, R0.y) scale(R0.w/vw, R0.h/vh)` | 色片是**纯色矩形**，不含文字、不含阴影、不含渐变 |
| 2 | 同一帧内把新主题写进 CSS 变量（色片之下已是新主题） | 一次 `configure`，一次 style recalc |
| 3 | `transition: transform 140ms cubic-bezier(.22,1,.36,1)` → `transform: translate(0,0) scale(1,1)` | 只动 transform；不写 `transition: all` |
| 4 | `transitionend` 后移除色片（不做淡出，或 ≤ 100ms opacity 淡出） | 结束后静止态 0 FPS |

- **必须两块同步**：原生面用 GPUI 画一块纯色矩形并做 transform 动画（原生面禁止 HTML/CSS，但纯色矩形 + transform 属于「排版、线、静态填色」）；正文 WebView 在自己的矩形内画同几何的第二块。DESIGN §1.1 禁止「浮层穿透子窗口」，所以**色片不能跨表面**。
- **不同步的最坏情况**：两块色片边缘错开 ≤ 1 帧，且两块同色，视觉上不可见（推断，需实测）。
- **减动 / `GLOW_EINK=1` / `App::reduce_motion()` 任一为真**：不生成色片，直接瞬切（0ms）。
- **强制颜色**：不切换主题色，只切结构；色块改用系统 Canvas/CanvasText + 2px 真实边框。
- **反馈**：应用后浮层**保持打开**（便于连续比较），关闭浮层才算确认；不弹 Toast、不加「已应用」横幅、不提供撤销条；切换不触碰排版自定义。
- **验收线**（对齐第三轮 reader-motion 的口径）：转场期间 `ΔLayoutCount = 0`、`ΔRecalcStyleCount ≤ 1`、静止 10 秒 `beginFrame.hasDamage === false`、转场期间 0 条 LoAF。
- **不要做**：颜色类目的 CSS 过渡（`color` / `background-color` / `border-color`）；`@property` + 自定义属性过渡；View Transitions（第三轮已否决）；随时间连续插值主题。

### 5. 程序化纸纹规格（限定范围）

- **只允许出现在**：封面、完读票根、书摘卡。**禁止**进入正文阅读面、书房底面、手账书写区、任何承载文字的容器（与第三轮 R01「`noise 0`」一致）。
- **生成方式**：构建期用确定性 PRNG（固定 seed）生成 128×128 单通道噪声，alpha 上限 **≤ 0.03**（与 §2.2 的「材质 ≤ 4%」同口径），编码为可平铺 PNG data URI 或直接由 Rust 生成 RGBA 位图；WebView 侧可用 `feTurbulence` + `stitchTiles="stitch"` 离线栅格化一次后固化为瓦片，**运行时不挂 SVG 滤镜**（避免滚动时重栅格化）。
- **必须过门禁**：纸纹叠加后的**最终合成色**要重跑正文 ≥ 7.0 / 辅助 ≥ 4.5（`check-contrast.mjs` 需新增 `composite` 形态的纸纹对）。
- **0 FPS**：纸纹是静态位图，不产生帧；但**不得**用 `mix-blend-mode` 把它铺满全窗口（与 `#warm-filter` 同类风险，见问题清单 #6）。

### 6. 令牌管线改造（把 OKLCH 变成真源）

1. 放宽 `scripts/tokens-build.mjs` 的两条断言：允许 `colorSpace` 为 `oklch`（DTCG 2025.10 §4.2.8），`hex` 改为可选 fallback（规范里 `hex` 本就是 optional）。**保留**「hex 与 components 必须一致」的现有校验，只在提供 hex 时执行。
2. 生成物同时输出 `oklch()` 与 hex 两种形式：`web/src/tokens.generated.css` 用 `oklch()`，`crates/core/src/tokens.generated.rs` 保留 hex 常量（原生 GPUI 只吃 sRGB）。
3. `design/tokens/glow.tokens.json` 的 `com.glow.contrast` 扩展新增：`chromaCeiling`、`cvdMinDeltaE`、`composite` 形态的暖光对与纸纹对。
4. `scripts/check-contrast.mjs` 新增三件事：chroma 上限断言、CVD 模拟后的两两 ΔE 断言、暖光/纸纹合成对。
5. **消费端接线仍是 P0**：`crates/core/src/lib.rs` 目前**没有**声明 `tokens_generated`（本轮已核对模块列表），`web/src/reader.css` 也没有 import 生成物；在此之前 `--check` 只是自证。

## 落地候选 Top 5

| # | 名称 | 一句话 | 落在哪 | 成本 | 风险 | 是否需修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | **强调色门禁换 OKLCH chroma** | 用脚本生成的 chroma 上限替换 HSL S<80%，HSL 降为告警 | `crates/core/src/theme.rs:70-87,178,229-241,252` + `scripts/check-contrast.mjs` + tokens 扩展 | 小 | 低（需先实测 chroma 分布；不改变任何现有色值） | **是**：§2.2「HSL 饱和度 < 80%」条目 | 高（本项目九套实测 + R10 的 Radix 反例） |
| 2 | **墨痕/语义色明度差修复** | 四个 hex 只改 L，把红绿色盲下会塌缩的两对拉开到 ΔL ≥ 0.05 | `design/tokens/glow.tokens.json` 的 `color.highlight.*` / `color.semantic.*` + `web/src/reader.css:12-13` 的硬编码副本 | 小 | 低（四项对比度都仍 ≥ 4.5，其中两项反而更安全；预估值为一阶估计，须复核） | **是**：§2.2 表中的 hex 与公布比值 | 中（排序高；绝对值与阈值待真实模拟） |
| 3 | **主题切换「色片展开」** | 140ms、只动 transform 的纯色矩形铺满，替代瞬切 | 原生 `crates/desktop` 氛围浮层 + `web/src/reader.ts`（新 `#theme-chip`）+ `web/src/reader.css` | 中 | 中（两套时钟、跨表面不同步；需 CDP 验收） | **否**（transform 在白名单内、140ms 在 v2.5 令牌表内）；建议在 §6.3 补一句「主题切换属状态转场」以免后续被误判 | 中（规格自洽；实现未验证） |
| 4 | **令牌真源放宽到 oklch + 补齐 v2.5 曲线 + 新增暖光/纸纹对** | 让 OKLCH 成为真源而不是旁路脚本，并修掉 duration/easing 的口径漂移 | `scripts/tokens-build.mjs`、`design/tokens/glow.tokens.json`、`scripts/check-contrast.mjs`、`crates/core/src/lib.rs` | 中 | 中（改生成器会影响两个生成物；需重跑 `tokens-build --check` / `check-contrast` / `check-token-drift`） | **是**：§6.3 令牌表与 tokens.json 的 duration/easing 需对齐（见问题清单 #8–#10） | 高（DTCG 2025.10 原文 + 本项目源码） |
| 5 | **修 reader.css 的六处硬编码与越界** | muted-ink 漂移、暗色共用 muted、`color-scheme`、ambient-light 覆盖正文栏、`.zen-btn` 颜色过渡、`#warm-filter` 180ms | `web/src/reader.css:12,13,35-36,41-42,43-45` 与 `.zen-btn` 规则 | 小 | 低（都是把实现改回合规；`#ambient-light` 需实机截图确认） | **否**（是修实现以符合 §2.2 / §6.3） | 高（逐行核对） |

## 与现有实现的差距（含「现有 tokens 的问题清单」）

### 现有 tokens / 主题实现的问题清单（13 条，均本轮逐行核对）

| # | 问题 | 证据（file:line） | 规范 / 依据 | 建议 |
|---|---|---|---|---|
| 1 | **暗色 `--muted-ink` 三套空间共用一个值，且不在令牌里**：`html[data-dark="yes"]{--muted-ink:#b4c2bc}`，而令牌里 night / lantern / prism 的 muted 分别是 `#9fb8af` / `#c4b09d` / `#9ba9bc` | `web/src/reader.css:13` vs `design/tokens/glow.tokens.json` 的 `color.space.{night,lantern,prism}.muted` | DESIGN §2.1 九套空间表 | 改为按 `data-theme` 逐空间注入，或由 `reader.ts` 从 `BridgeTheme` 写入 |
| 2 | **默认 `--muted-ink` 与 forest 令牌漂移**：CSS 写 `#4a627a`，令牌与 DESIGN §2.1 都是 `#425F7D` | `web/src/reader.css:12` | DESIGN §2.1；这确认了第三轮总纲 §5-A-9 的「`--muted-ink` 漂移」 | 改为令牌值 |
| 3 | **`:root{color-scheme:light dark}` 与主题极性脱钩**：UA 会按系统 `prefers-color-scheme` 决定滚动条/表单/右键菜单，而主题由 `data-theme` / `data-dark` 驱动 | `web/src/reader.css:12` | R10 关键发现 13（`PreferredColorScheme`，WebView2 1.0.1210.39 起） | 改为 `html[data-dark="no"]{color-scheme:light}` / `html[data-dark="yes"]{color-scheme:dark}`，并在原生侧同步 `put_PreferredColorScheme` |
| 4 | **`#ambient-light` 的暖晕几何上覆盖正文栏**：注释写「never reaches the reading column」，但 `radial-gradient(120% 90% at 10% 6%, rgba(255,206,146,.075), transparent 62%)` 的水平半径是 1.2×视口宽，62% 处才归零 → 1280px 宽窗口下正文栏（23%–77%）左上角仍在渐变内，手算该处 α ≈ **0.061**，栏中心 ≈ 0.034；正文墨/纸因此从 12.69 降到约 12.40（−2.3%） | `web/src/reader.css:35-36` | DESIGN §2.2「对…透明层…的最终合成色逐一验」 | 要么把渐变收进正文栏之外，要么把它纳入对比度门禁；两种颜色（暖 `255,206,146` / 冷 `150,196,255`）也应令牌化 |
| 5 | **`#paper-vignette` 按主题硬编码颜色**：`html[data-theme="paper"]` 用 `rgba(138,94,59,.035)`（值等于 paper 强调色但未走令牌），`html[data-theme="lantern"]` 用 `rgba(8,6,14,.14)`（近黑，无令牌） | `web/src/reader.css:41-42` | AGENTS §1.2「组件禁止硬编码单主题色」 | 改用 `color-mix(in oklab, var(--accent) …)` 或新增令牌 |
| 6 | **暖光层没有令牌、也没有对比度对**：颜色硬编码 `rgba(255,196,118,.12)`（multiply）与 `rgba(255,184,96,.06)`（screen）；`check-contrast.mjs` 的 pair 规格里没有任何暖光合成对 | `web/src/reader.css:43-45` vs `design/tokens/glow.tokens.json` 的 `com.glow.contrast.pairs` | DESIGN §2.2 明确要求「对暖光…逐一验」 | 新增 `color.warm.filter` 令牌与 `composite` 形态的暖光对。**本轮手算（按 `theme.rs::blend_multiply` 同式）**：forest 墨/纸 12.69 → 12.03（−5.2%）、强调/底 4.92 → 4.92（−0.1%），因为 multiply 同时作用于前景与背景；结论是**在 α ≤ 0.12 时暖光对对比度的影响很小，但门禁仍应存在** |
| 7 | **`#warm-filter` 的 180ms 不在 v2.5 令牌表内**：进入应为 140ms、退出 100ms | `web/src/reader.css:43` | AGENTS §2.1（v2.5 令牌表） | 改用 `--dur-enter` / `--dur-exit` |
| 8 | **tokens.json 的 duration 仍是 v2.4 之前的口径**：`state-change 140ms`、`surface-enter 200ms`、`surface-exit 160ms`、`reduced 100ms`，描述里写「DESIGN.md §6.3 140–200ms」 | `design/tokens/glow.tokens.json` 的 `duration` 组 | AGENTS §2.1 的 v2.5 令牌表（进入 140 / 退出 100） | 明确 `surface-enter` / `surface-exit` 与 v2.5 的关系，或直接改值 |
| 9 | **tokens.json 缺两条 v2.5 曲线**：只有 `easing.standard = (.22,1,.36,1)`，而 `reader.css` 自己定义了 `--ease-move: cubic-bezier(.2,0,.38,.9)` 与 `--ease-exit: cubic-bezier(.2,0,1,.9)` | `design/tokens/glow.tokens.json` 的 `easing` 组 vs `web/src/reader.css:12` | AGENTS §2.1 | 补 `easing.move` / `easing.exit` 两条令牌 |
| 10 | **令牌真源锁死 sRGB 且强制 hex**：`assertType(colorSpace === "srgb", …)` + `assertType(typeof hex === "string", …)` | `scripts/tokens-build.mjs`（`colorToHex`，约 :85-105） | DTCG 2025.10 §4.2.8 支持 `oklch`、`hex` 为 optional | 放宽两条断言（见规格 §6） |
| 11 | **自定义主题的校验面比令牌门禁窄得多**：`audit_theme` 只算 4 对（墨/纸、弱墨/纸、强调/纸、强调/底）+ HSL S；令牌门禁有 15 类对 × 9 空间 + 电台 2 对（含「实心主键反白」「边界 ≥ 3.0」「墨痕合成填充 ≥ 7.0」「语义色对纸与底」） | `crates/core/src/theme.rs:245-254`（`audit_theme`）、`:173-179`（`is_passing`） | `design/tokens/glow.tokens.json` 的 pairs 列表 | 至少补上「纸/强调（实心主键反白）」与「边界/纸 ≥ 3.0」两对 |
| 12 | **自定义主题的排版范围超出 DESIGN**：`validate` 允许 `font_size 14–36`、`line_height 1.3–2.6`、`width 400–1100`，而 DESIGN §2.3 与令牌是 `16–32px`、`1.5–2.2`、`540–820px` | `crates/core/src/theme.rs:282-284` vs DESIGN §2.3 / tokens `dimension.typography.*`、`number.leading.*` | DESIGN §2.3 | 收窄到 `16–32` / `1.5–2.2` / `540–820`，或明确「自定义主题允许超出正文范围」并给出理由 |
| 13 | **`.zen-btn` 过渡了颜色属性**：`transition:background-color 140ms ease,border-color 140ms ease,transform 100ms ease`，且 `:active` 改 `background`；§6.3 只允许 `transform / opacity / clip-path` 参与动效 | `web/src/reader.css` 的 `.zen-btn` 与 `.zen-btn:active` 规则（按顺序计数约 :67–69，本轮未逐行核号） | DESIGN §6.3、AGENTS §2.1 | 去掉颜色类目的 transition；`background` 改为瞬时切换，只保留 `transform`/`opacity` |

### 其他已核对的现状（无差距或已确认）

- `crates/core/src/lib.rs` 的模块列表里**没有** `tokens_generated` → 生成物仍是死文件（R10 结论本轮复核成立）。
- `scripts/check-contrast.mjs` 已实现 `composite` 形态（用于墨痕填充）、「每个颜色令牌必须参与至少一对」与「声明极性 vs 实测纸面亮度」三项检查；缺的是 chroma、CVD、暖光/纸纹。
- `crates/core/src/theme.rs` 已有 `blend_over` / `blend_multiply` / `blend_screen` / `derive_functional_border`（5% 步进直到 ≥ 3.2）/ `derive_compliant_highlight_alpha`（0.02 步退到 ≥ 7.0），暖光与纸纹的合成对可以直接复用它们。
- 四色墨痕的形状编码（`.margin-mark[data-color]::before` 的 pill / 方 / 三角 / 菱形 + `clip-path`）已落地，且对被 `clip-path` 裁掉的两种形状补了 `drop-shadow` 细边。
- `derive_compliant_highlight_alpha` 的下界是 0.08；`is_dark_hex` 的阈值 0.179 与 DESIGN §2.2 一致。
- `#jump-back` 的边框用 `color-mix(in oklab, var(--ink) 14%, transparent)`，与 §2.2 的「text 的 12% 不透明度 1px」不一致（同文件其它结构线用 12%），属轻微漂移。

## 矛盾与缺口

**矛盾**
1. **「低饱和」品牌 vs Okabe & Ito 的「低饱和更难分辨」**：原文点名「pale sky blue / pale green / pink」这类低彩度组合对红绿色盲尤其难分，而本项目四色墨痕正是低彩度。解法不是提高彩度（会破坏品牌），而是**明度差 + 形状**（本报告 §3 + v2.5 已落地的形状）。
2. **R10 的「accent.c ≤ 0.12」 vs 实测**：默认主题 `forest` 的 chroma 是 0.123，会被该阈值判为不合格。阈值必须由脚本从实测分布生成，不能写死。
3. **第三轮 R01「`noise 0`」 vs 本专题的程序化纸纹**：纸纹只能进封面/票根/书摘卡，不得进正文与书房底面。
4. **「封面取色自适应」 vs §2.2 固定锚点 `0xd8a65a` 与「每套只用一个功能强调色」**：封面取色不能改强调色；若要落地必须先登记第二个明示例外。
5. **暖光疗效**：Cochrane 2023（17 RCT）与 2026 综述说「可能无益 / 不确定」，2026 年一项 96 人双盲 RCT 说 DES 症状与泪膜稳定性有改善 → 产品文案不得宣称疗效，也不得宣称护眼。
6. **暗色主题的定位**：一批研究显示正极性更易读（Dobres 2016、Pan 2021、Muhamad 2023），而 KAIST 2026 的参与者更偏好暗色下调整过的颜色 → 暗色是审美/舒适选择，**不要**为了「柔和」压低暗色墨/纸对比度（本项目 13.10–14.09 应保持）。
7. **KAIST 模型的适用域 vs 本项目色值**：该模型只有 8 个高彩度色 + 1 灰、纯黑背景，且同行评议记录批评其统计与对比度量化；本项目强调色 chroma 0.071–0.134、暗底有色 → 只能引方向，不能引数值。

**缺口 / 待核实**
- **本轮无计算工具**：所有 OKLCH / ΔE / 对比度 / 几何 α 均为手算，**必须**由 `scripts/check-contrast.mjs`、一个 OKLCH 求解脚本与真实渲染复核；本报告**没有给出任何新 hex**。
- CVD 的「a 轴置零」是一阶近似；真实值须用 `machado_et_al_2009_matrix(…, severity=100)` 计算（该函数存在已由 colorspacious 文档确认，但**矩阵数值本轮未取得**）。「ΔE_OK ≥ 0.05」为推断阈值。
- `#ambient-light` 覆盖正文栏的 α 与对比度影响是按 CSS 几何手算的，未做真实渲染取色。
- Pantone 2027 年度色、WGSN/Coloro 2026–2027 年度色：**未取得**（页面 404 或未给色号）。Pantone 只发布 TCX 编号，不发布 sRGB hex。
- Okabe & Ito 调色板的具体 hex 在原页以图片给出，正文未列 → 本报告不给近似 hex。
- CSS Color 4 命名色 hex（R10 标待核实）本轮未核实。
- **「暗色模式下字重补偿」本轮未找到一手证据**：Europe PMC 的 4 组查询里没有一篇把 `font weight` / `typeface` 与暗色模式直接关联的实验研究（命中的 13 篇多为无关或只讨论极性）。因此**不建议**做字重补偿；要补偿就补偿 chroma 与墨色暖度（有证据）。
- 未核实 `web/src/reader.ts` 是否已逐空间注入 `--paper/--ink/--muted-ink/--accent`（本轮只读了 `reader.css`）。
- 未核实原生侧是否已调用 `put_PreferredColorScheme`（R10 同样标待核实）。
- Rust 侧日出日落实现选型未定；`suncalc` 许可已核实为 BSD-2-Clause（仓库 LICENSE），但 registry 元数据无 `license` 字段。
- 封面取色所需的 GPUI 图像/纹理能力与 alpha 混合支持未核实。

## 来源清单

**保留（一手 / 权威）**
- [DTCG Color Module 2025.10](https://www.designtokens.org/tr/2025.10/color/) — `oklch` 是受支持的 `colorSpace`（L [0–1] / C [0–∞) / h [0–360)）、`hex` 为可选 fallback、gamut mapping 非规范性。
- [MDN BCD `api/Document.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/api/Document.json) — `startViewTransition` Chrome 111（options/types/update 125）、`activeViewTransition` Chrome 142。
- [MDN `feTurbulence`](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Element/feTurbulence) — `baseFrequency` / `numOctaves` / `seed` / `stitchTiles` / `type`；规范为 Filter Effects Module Level 1。
- [Okabe & Ito · Color Universal Design](https://jfly.uni-koeln.de/color/) — 低饱和更难分辨、避免同亮度仅色相不同、红字勿放暗底、红色盲把暗红看成黑、患病率 8% / 5% / 4%、调色板规则。
- [colorspacious 参考文档](https://colorspacious.readthedocs.io/en/latest/reference.html) — `machado_et_al_2009_matrix(cvd_type, severity)`、`deltaE()`、CVD 患病率。
- [Kim, Lee & Suk, *PLOS One* 21(1):e0339392（2026）](https://www.ebi.ac.uk/europepmc/webservices/rest/PMC12822999/fullTextXML) — 暗色下亮变暗/暗变亮、chroma ρ = −0.88、红蓝色相修正、局限与同行评议批评。
- [Singh et al., Cochrane CD013244.pub2（2023）](https://europepmc.org/article/MED/37593770) — 17 项 RCT；蓝光过滤镜片对眼疲劳/CFF/BCVA/睡眠的结论；无 RCT 评估 colour discrimination。
- [Khorrami-Nejad et al., *Ther Adv Ophthalmol*（2026）](https://europepmc.org/article/MED/41602785) — 与 Cochrane 方向一致的 2026 综述。
- [Sahihalnasab et al., *Clin Optom* 18:655502（2026-11-27）](https://europepmc.org/article/MED/43121999) — 96 人双盲 RCT 的反例。
- [Fan et al., *Sensors* 24(11):3516（2024）](https://europepmc.org/article/MED/38894307) — 负极性下红色文字疲劳最高、黄色最低。
- [Ramasubramanian et al., *Br Ir Orthopt J* 22(1)（2026）](https://europepmc.org/article/MED/41797875) — 黑底纯蓝文字调节滞后 0.61 D、73.33% 认为最难读。
- [Pan et al., *AEM Educ Train* 5(2):e10505（2021）](https://europepmc.org/article/MED/33898909) — 32 篇综述：14pt、Verdana/Arial、正极性更优。
- [Dobres et al., *Ergonomics* 59(10)（2016）](https://europepmc.org/article/MED/26727912) — humanist 字体与正极性显著更易读。
- [Muhamad & Amali, *Iran J Public Health* 52(8)（2023）](https://europepmc.org/article/MED/37744537) — 28 篇系统综述：高亮度对比 + 正极性更受偏好。
- [El Madani et al., *JMIR Ment Health* 13:e102807（2026-11）](https://europepmc.org/article/MED/43056182) — 61 项研究 4630 人；亮度与植被密度显著影响结果。
- [pantone.com · Color of the Year](https://www.pantone.com/color-of-the-year) — 2026 = 11-4201 TCX Cloud Dancer、2025 = 17-1230 TCX Mocha Mousse；2027 入口已上线但色号未给出。
- [crates.io `kmeans_colors`](https://crates.io/api/v1/crates/kmeans_colors) — 0.7.1（2025-09-08）、MIT OR Apache-2.0、1935 行、`default = ["app"]`。
- [npm registry `suncalc/latest`](https://registry.npmjs.org/suncalc/latest) + [仓库 LICENSE](https://raw.githubusercontent.com/mourner/suncalc/master/LICENSE) — 2.1.4；registry 无 `license` 字段；仓库 LICENSE 为 BSD-2-Clause。
- 本仓库（只读）：`DESIGN.md` §1.1/§1.2/§2.1/§2.2/§2.3/§2.4、`design/tokens/glow.tokens.json`、`scripts/tokens-build.mjs`、`scripts/check-contrast.mjs`、`crates/core/src/theme.rs`、`crates/core/src/lib.rs`、`web/src/reader.css`、`docs/research/round3/README.md`、`docs/research/round3/R10-color-tokens-theming.md`。

**弃用 / 未采用**
- Exa / Tavily 检索结果 — 全程 429 / 无 key，零搜索发现型证据。
- `pantone.com/color-of-the-year/2026` 与 `/articles/color-of-the-year/color-of-the-year-2026` — 提取失败 / 404，改用官网主页面。
- `wgsn.com/coloro/en/colour-of-the-year` — 404。
- 各类「2026 配色趋势」聚合文章 — 无一手数据，且本轮无检索通道。
- 「暗色模式字重补偿」类建议 — 本轮未找到一手证据，不采用。
- R10 提到的 culori `filterDeficiencyProt/Deuter/Trit` — 本轮核对 culori **main 分支的 `src/filter.js` 全文**，该文件只有 sepia / saturate / grayscale / hueRotate / brightness / contrast / invert 七个滤镜，**没有 CVD 滤镜**；这些函数可能位于其它模块或已在 v4 移除（**待核实**）。CVD 模拟建议直接用 colorspacious 的 Machado 矩阵。
