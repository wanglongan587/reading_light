# R10 · 色彩与主题系统：九套主题、昼夜随动、OKLCH 与对比度门禁（第三轮增量）

> 增量基线：`docs/research/round2/R01-calm-premium-visual-spec.md`、`design/tokens/glow.tokens.json`、`DESIGN.md` §2.1/§2.2、`scripts/tokens-build.mjs`、`scripts/check-contrast.mjs`、`crates/core/src/theme.rs`（均本轮只读）。第二轮 R09 已覆盖 DTCG/Style Dictionary/视觉回归，本报告只补**未覆盖的角度**：OKLCH 派生算法与工具能力边界、可核实的治愈系色板与手算对比度、昼夜随动与 WebView2 色彩方案接口、`.glowtheme` 的实际安全边界、主题切换交互规格。
>
> **检索限制（如实记录）**：本轮 `web_search` 的 Exa 配额几乎全程 429，只有 2 组查询返回结果（`contrast-color()`、`suncalc`）。因此**全部关键结论改为直接抓取权威 URL 核对**：MDN browser-compat-data 原始 JSON、apca-w3 仓库 README、culori 官方 API 文档、radix-ui/colors 源码、adobe/leonardo README、learn.microsoft.com、tailwindcss.com、ui.shadcn.com、designtokens.org、w3.org/TR/wcag-3.0。`source_check` 未使用。若干 URL 返回 404（`m3.material.io/styles/color/dark-theme`、AOSP `NightDisplayController.java` 两个分支、Cochrane 页面、WebAIM 所谓 contrast API），相关结论标「待核实」。
>
> **对比度数字的性质**：本报告所有 `CR` 与 `L` 均为**作者按 DESIGN.md §2.2 公式手算**（sRGB 归一化 → 分段线性化 → `L=0.2126R+0.7152G+0.0722B` → `(Lmax+0.05)/(Lmin+0.05)`，未四舍五入前判定）。线性化用 0.05 步长锚点表插值，方法已用两个已知值校准（`#808080` 得 0.2167 vs 精确 0.2159；`#767676` on `#FFFFFF` 得 4.53 vs 公认 4.54），**误差约 ±0.5%，落地前必须由 `scripts/check-contrast.mjs` 复核**。HSL 饱和度按 `theme.rs::hsl_saturation` 同式手算。

## 摘要（5 条可执行）

1. **「按目标对比度求解颜色」必须放在构建期，不能放在 CSS 里**：CSS 侧唯一能自动选色的是 `contrast-color()`，而它**只返回 `white` 或 `black`**，且 MDN 明确警告中间调背景「对黑色或白色前景都不够」，不能当主题派生器用。派生算法应落在 Node（`culori@4.0.2` + `@adobe/leonardo-contrast-colors`）或 Rust（已有 `derive_functional_border` / `derive_compliant_highlight_alpha` 可扩展）。
2. **本项目的「强调色 HSL 饱和度 < 80%」门禁会误杀暗色主题的柔和强调色**：Radix 暗色 step-11 的 `#9EB1FF` 手算 HSL 饱和度 = **100%**、`#FF977D` = **100%**、`#B1A9FF` = **100%**，全部会被 `validate_strict` 拒绝，而这三个颜色在 APCA 下是 Radix 官方保证的 Lc 90 文本色。建议把门禁改成 **OKLCH chroma 上限 + WCAG 比值**，HSL 饱和度降为仅告警。
3. **`.glowtheme` 有一处真实的不对称**：导出走 `validate()`（正文仅 ≥ 4.5:1），导入/保存走 `validate_strict()`（正文 ≥ 7.0:1）。用旧档导出再导入会被拒；且 `import_theme` 每次重写 id 为 `custom-<uuid>`，同一包重复导入会产生副本而不是更新。
4. **昼夜随动有一个现成的官方接口被忽略**：`ICoreWebView2Profile::PreferredColorScheme`（WebView2 1.0.1210.39 起）直接设置 WebView 的 `prefers-color-scheme`，默认 `AUTO` 跟随系统。主题由 `BridgeTheme` 驱动时必须把它钉成与主题极性一致，否则滚动条、表单控件、右键菜单和任何 `light-dark()` 会与纸面对不上。
5. **主题切换的动效会撞上 DESIGN §6.3**：§6.3 只允许 `transform / opacity / clip-path` 参与动效，而主题切换天然是 `color / background-color` 变化。建议**默认瞬切**；若要做渐变，必须先在 §6.3 增列「颜色类目 ≤ 200ms、减动时瞬切」，否则是规格冲突。

## 关键发现

### A. OKLCH 调色板生成：工具能力边界（都回源核对）

1. **CSS 侧能做什么、不能做什么**（[MDN BCD `css/types/color.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/types/color.json)，一手数据）：
   - `oklch()` / `oklab()` / `lch()` / `lab()` / `color()` / `color-mix()`：**Chrome 111** 起（Edge 镜像）；`color-mix()` 的 `<color-interpolation-method>` 参数在 Chrome 145 被移除（说明已变成必填语法）。
   - **相对颜色语法** `oklch(from …)`：Chrome **119 部分实现（`l` 通道错按 0–100 解析）、122 修正**；`color(from …)` 119；`rgb(from …)` / `hsl(from …)` / `hwb(from …)` 同为 119→122/125 修正。**WebView2 可用，但必须 ≥ Chromium 122**。
   - `light-dark()`：Chrome **123**。
   - `contrast-color()`：Chrome **147**（Firefox 146 / Safari 26，2026-04-10 达成 Baseline）。
   - **变参 `color-mix()`（3 个以上颜色）Chrome 未实现**（`crbug.com/493736782`），Firefox 150 / Safari 27 才有 → **WebView2 侧只能用两色混合**。
   - `alpha()`：Chrome 152；`color(display-p3-linear …)`：Chrome 144。
   - 证据类型：一手源码（BCD 原始 JSON）｜置信度：高
2. **`contrast-color()` 不能承担主题派生**：[MDN `contrast-color()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value/contrast-color) 原文——「returns a value of `white` or `black`, depending on which value has the greatest contrast」；并带 Warning：「WCAG AA (4.5:1) contrast is not capable of producing clearly readable text in all cases. Mid-tone background colors generally don't provide enough contrast with either black or white foreground… It is recommended, therefore, to use light or dark colors」。证据类型：官方文档｜置信度：高
3. **culori 4.0.2 没有 APCA**：[npm registry `culori/latest`](https://registry.npmjs.org/culori/latest) 显示 `version 4.0.2`、`license MIT`、`type module`、导出 `./fn` `./all` `./css`；[官方 API 文档](https://culorijs.org/api/) 的 WCAG 段只有 `wcagLuminance` 与 `wcagContrast`（并写明基于 WCAG 2.0），**全表无 `contrastAPCA`**。它有的是：`oklch` / `oklab` 模式、`clampChroma(color, mode='lch', rgbGamut='rgb')`（保色相降 chroma，二分法）、`toGamut(dest='rgb', mode='oklch', delta=differenceEuclidean('oklch'), jnd=0.02)`（**默认参数即 CSS Color 4 的 gamut mapping 算法**）、`displayable()` / `inGamut()`、`interpolate(colors, mode)`、`differenceCiede2000`、以及 CVD 模拟 `filterDeficiencyProt/Deuter/Trit`。证据类型：官方文档 + registry 元数据｜置信度：高
4. **APCA 只能来自 `apca-w3`**：[Myndex/apca-w3 README](https://github.com/Myndex/apca-w3/) —— 库版本 **0.1.9**、算法版本 **0.0.98G-4g（2021-02-15）**，并自述「code here is the only code that should be used」。可直接抄的常量：`exponents {mainTRC:2.4, normBG:0.56, normTXT:0.57, revTXT:0.62, revBG:0.65}`、`colorSpace {sRco:0.2126729, sGco:0.7151522, sBco:0.0721750}`、`clamps {blkThrs:0.022, blkClmp:1.414, loClip:0.1, deltaYmin:0.0005}`、`scalers {scaleBoW:1.14, loBoWoffset:0.027, scaleWoB:1.14, loWoBoffset:0.027}`。**查表规则（原文）**：正文文本「add Lc 15 for any value on the table lower than Lc 75」；次要文本可降 Lc 15 但**不低于 Lc 30**；非连续文本（版权、禁用、占位）可降 Lc 25 但**不低于 Lc 30**；「Fonts larger than 24px and weight 300 or more have a maximum contrast of Lc 90」。API：`calcAPCA(text, BG)`、`APCAcontrast(txYs, bgYs)`、`sRGBtoY`、`alphaBlend`、`fontLookupAPCA(Lc)`（返回 `[Lc, 100..900 九档字重对应的最小 px]`）、`reverseAPCA(Lc, knownY, 'bg', 'hex')`（**只返回灰度**）。README 示例：`fontLookupAPCA(-68.541)` → 400 字重对应 **20.5px**。证据类型：一手源码｜置信度：高
   - 落地含义（推断）：不要手抄 APCA 查找表（仓库里是图片），在脚本里直接调 `fontLookupAPCA` 反查「19px/400 需要多少 Lc」，再按「正文 +15」修正。
5. **WCAG 3 仍然没有对比度算法，APCA 不是标准的一部分**：[WCAG 3.0 Working Draft（2026-09-10）](https://www.w3.org/TR/wcag-3.0/) —— 「Text contrast sufficient (minimum)」的正文是「meets @@[contrast measure to be determined]」；enhanced 版附 Editor's note：「The contrast algorithm used in WCAG 3 is yet to be determined. For this draft, the requirement assumes the algorithm will include a size/weight factor.」全文（20.6 万字符）检索 **无 "APCA"**。同稿另有与主题直接相关的两条要求：**「Text color adjustable」** 与 **「Text customizations retained」**——后者正文为「Content that is exported, saved, or printed retains user-applied text-appearance customizations.」证据类型：官方文档｜置信度：高
   - 落地含义：门禁继续用 WCAG 2.2 比值（与 R09 一致，本轮复核仍成立）；APCA 只输出 Lc 供人看。**「Text customizations retained」是书摘卡 / 完读票根导出的新验收项**：导出 PNG 必须保留用户当前的主题与排版自定义。
6. **有现成的「按对比度生成色阶」的开源实现**：[adobe/leonardo](https://github.com/adobe/leonardo)（Apache-2.0）—— `new BackgroundColor({name, colorKeys, ratios})` + `new Color({name, colorKeys, colorspace, ratios, smooth, output})` + `new Theme({colors, backgroundColor, lightness, contrast, saturation, output})`，输出 `theme.contrastColors / contrastColorPairs / contrastColorValues`。插值色彩空间可选 `LCH / LAB / CAM02 / HSL / HSLuv / HSV / RGB`；输出格式含 `HEX/RGB/HSL/HSV/HSLuv/LAB/LCH/CAM02/CAM02p`。README 明说「目标比值往往输出略高」，因为 sRGB 离散性——对「最低对比度」要求无害。**它只算 WCAG 比值，没有 APCA 公式**（README 未提）。证据类型：一手源码｜置信度：高
7. **一个把 APCA 写进设计系统契约的真实先例**：[Radix Colors「Understanding the scale」](https://www.radix-ui.com/colors/docs/palette-composition/understanding-the-scale) —— 12 级色阶，每级有固定用途（1–2 背景、3–5 组件背景、6–8 边框、9–10 实底、11–12 文本），并写明「Steps `11` and `12` … are guaranteed to Lc 60 and Lc 90 APCA contrast ratio on top of a step `2` background from the same scale」；「Most step 9 colors are designed for white foreground text. `Sky`, `Mint`, `Lime`, `Yellow`, and `Amber` are designed for dark foreground text」。仓库 [radix-ui/colors](https://github.com/radix-ui/colors) 许可 **MIT**（Copyright 2021-2022 Modulz / 2022-Present WorkOS），`src/light.ts` 与 `src/dark.ts` 给出全部 hex 与 display-p3 值。证据类型：官方文档 + 一手源码｜置信度：高

### B. 治愈系色板：可核实的来源与「不可核实」的来源

8. **品牌类参考（Kinfolk / Cereal / Muji / Kvadrat / Farrow & Ball / Paper by FiftyThree / Things / iA Writer）本轮均未取得官方色值**：这些品牌不发布机器可读的 hex 规范；Farrow & Ball、Paper、Things 的主题在公开页面上是图片或应用内设置。本报告**不给它们的近似 hex**（那等同于编造），只保留其**结构性**可迁移点（无涂布纸面、单侧书脊、低饱和单一强调色），并把可落地的 hex 全部换成有明确出处或可计算的颜色。证据类型：检索受限后的判断｜置信度：中（**待核实**：若项目方能提供品牌色卡原件，可再补）
9. **可核实的纸/墨色来源一：CSS Color 4 命名色**（W3C 规范定义，hex 固定）：`oldlace #FDF5E6`、`antiquewhite #FAEBD7`、`papayawhip #FFEFD5`、`cornsilk #FFF8DC`、`floralwhite #FFFAF0`、`linen #FAF0E6`、`wheat #F5DEB3`、`bisque #FFE4C4`、`blanchedalmond #FFEBCD`、`darkslategray #2F4F4F`、`saddlebrown #8B4513`、`sienna #A0522D`、`firebrick #B22222`、`darkslateblue #483D8B`、`darkolivegreen #556B2F`、`mediumseagreen #3CB371`、`lightsteelblue #B0C4DE`、`dimgray #696969`、`gainsboro #DCDCDC`。**待核实**：本轮未逐字抓取 CSS Color 4 命名色表原文，hex 取自规范通行值，落地前请用 `culori.parse()` 断言一次。证据类型：官方文档（规范值）｜置信度：中高
10. **可核实的纸/墨色来源二：Radix Colors 的中性色阶**（MIT，一手源码 `src/light.ts` / `src/dark.ts`）：亮色 `sand2 #f9f9f8`、`sand3 #f1f0ef`、`sand5 #e2e1de`、`sand11 #63635e`、`sand12 #21201c`；`sage2 #f7f9f8`、`sage3 #eef1f0`、`sage11 #5f6563`、`sage12 #1a211e`；`mauve2 #faf9fb`、`mauve11 #65636d`、`mauve12 #211f26`；`slate2 #f9f9fb`、`slate11 #60646c`、`slate12 #1c2024`。暗色 `sandDark1 #111110`、`sandDark2 #191918`、`sandDark11 #b5b3ad`、`sandDark12 #eeeeec`；`sageDark1 #101211`、`sageDark2 #171918`、`sageDark11 #adb5b2`、`sageDark12 #eceeed`；`mauveDark1 #121113`、`mauveDark2 #1a191b`、`mauveDark11 #b5b2bc`、`mauveDark12 #eeeef0`；`slateDark1 #111113`、`slateDark2 #18191b`、`slateDark11 #b0b4ba`、`slateDark12 #edeef0`；强调 `tomatoDark11 #ff977d`、`irisDark11 #b1a9ff`、`plumDark11 #e796f3`、`indigoDark11 #9eb1ff`。证据类型：一手源码｜置信度：高
11. **「避免纯黑」有可核实的行业取值**：Radix 暗色最底一级不是 `#000` 而是 `#111110 / #101211 / #121113 / #111113`（L≈0.0060–0.0062）；本项目自己的 `night` 底色 `#111C1A`、`lantern` `#15121D`、`prism` `#0F151E` 也在同一区间。**推断**：把「暗色底 L（相对亮度）落在 0.005–0.02、纸面比底色高 0.002–0.005」写成可测区间，比写「不要纯黑」更可验收。证据类型：一手源码 + 本项目代码｜置信度：高（数值）／中（区间为推断）
12. **暖光/蓝光的有效性本轮未取得权威证据**：Cochrane 蓝光过滤镜片综述页面与 AOSP `NightDisplayController.java`（`master` 与 `main` 两个分支路径）均返回 404。因此本报告**不写任何色温默认值或疗效主张**，只把暖光定位为「体感与审美参数」，并要求界面文案不得出现疗效宣称（与第二轮 R11 一致）。证据类型：检索失败｜置信度：低（**待核实**）

### C. 昼夜随动：可用的接口与待核实项

13. **WebView2 可以直接钉住色彩方案**：[`ICoreWebView2Profile`](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2profile) —— `get/put_PreferredColorScheme`，「sets the overall color scheme of the WebView2s associated with this profile … by setting the media feature `prefers-color-scheme` for websites to respond to」，默认值 `COREWEBVIEW2_PREFERRED_COLOR_AUTO`「will follow whatever theme the OS is currently set to」；「Applies to: WebView2 Win32 **1.0.1210.39**」。取用方式：`ICoreWebView2_13::get_Profile` → `profile->put_PreferredColorScheme(value)`。证据类型：官方文档｜置信度：高
14. **日出日落计算有成熟实现**：`suncalc` npm **2.1.4**（`mourner/suncalc`，2026-11-10 发布 v2.1.4，修掉 `getTimes` 在 NaN/极值经纬度下挂死的问题；v2.0.0 起为「precision-focused rewrite」，对齐 timeanddate.com 与 U.S. Naval Observatory，基于 Jean Meeus《Astronomical Algorithms》，并提供 `index.d.ts`）。**许可本轮未核对（待核实）**。证据类型：一手源码（npm 页 / GitHub Releases）｜置信度：高（版本与行为）／低（许可）
15. **系统「夜间模式/护眼」色温无法作为可靠输入（本轮未证实任何公开 API）**：Windows 夜间模式、Android Night Light 的色温范围与默认值均未取得一手来源。**建议不要依赖它**：改为「应用内暖光滑块 + 昼夜两档主题」由用户显式控制。证据类型：检索失败｜置信度：低（**待核实**）

### D. 主题包与令牌工具链

16. **`.glowtheme` 的真实校验链（读 `crates/core/src/theme.rs`）**：
    - `inspect_theme_package`：`archive_bytes ≤ crate::library::MAX_ARCHIVE` → `unpack` → 读 `theme.json` → **`validate_strict`** → 声明素材必须存在 → 图片魔数（PNG/JPEG/WebP）、字体 `ttf_parser` 读家族名、音频魔数（RIFF/WAVE、`OggS`、`ID3`、MPEG 帧同步）→ **「主题包包含未声明文件」即拒**。
    - `validate`（宽松）：`version == 1`；名称 1–120 字节；id ≤ 80 且仅 `[A-Za-z0-9-]`；五个颜色必须 `#RRGGBB`；`font_size ∈ [14,36]`、`line_height ∈ [1.3,2.6]`、`width ∈ [400,1100]`、`overlay/volume ∈ [0,1]`；`font` ≤ 300 字符且**不含 `; { } \n " \`**；素材扩展名白名单 + `safe_path`；**正文对比度仅 ≥ 4.5:1**。
    - `validate_strict` = `validate` + `audit_theme`（正文/纸 ≥ 7.0、弱墨/纸 ≥ 4.5、强调/纸 ≥ 4.5、强调/底 ≥ 4.5、强调 HSL 饱和度 < 0.80）。
    - `save_theme` / `import_theme` 走 `validate_strict`；**`export_theme` 只走 `validate`**。
    - `import_theme` 把 id 重写为 `custom-<uuid>` 再落盘到 `themes/<id>/`。
    - 证据类型：一手源码｜置信度：高
17. **由此得到三处具体缺口**（推断，基于上面的代码顺序）：
    - **导出/导入不对称**：一个正文 5:1 的旧档可以 `export_theme` 成功，但导出的包 `import_theme` 会被 `validate_strict` 拒。修复方向：导出前先跑 `validate_strict`，或在导出时把实际比值写进包元数据并给出中文原因。
    - **重复导入产生副本**：id 被重写，`custom-<uuid>` 每次不同；同一包导入两次得到两个主题，且 `delete_custom_theme` 只删一个。修复方向：按内容哈希（`theme.json` 规范化后的 SHA-256）判重，命中则更新并保留原 id。
    - **预览路径未复验字体名**：`inspect_theme_package` 先 `validate_strict`、后 `theme.font = font_family(...)`，返回的 `preview.theme.font` 未再过 `validate` 的字符黑名单。导入路径因为随后 `save_theme → validate_strict → validate` 而闭合，但**任何直接消费 `preview.theme` 的调用方（预览卡片、诊断导出、未来的「仅预览」功能）都绕过了这道校验**。修复方向：`font_family()` 之后立刻对 `theme.font` 再跑一次 `validate` 的字体子集检查。
18. **自定义主题拿不到墨痕与语义色**：`theme.json` 只有 `background/paper/text/muted/accent` 五槽 + `image/font_asset/audio` 三个素材位 + `overlay/volume`。**没有**极性（亮/暗）、没有 `borderVariant`、没有四色墨痕、没有插画 id、没有声景配方 id。因此自定义主题运行时只能继承全局双极性语义色与墨痕（`is_dark_hex(paper)` 判极性，`derive_compliant_highlight_alpha` 现场降 alpha 保 7:1）。证据类型：一手源码｜置信度：高
19. **令牌真源已存在但未被消费**：`scripts/tokens-build.mjs` 生成 `web/src/tokens.generated.css`（头部注释：「Not imported by the reader yet: the existing theme code keeps its own values until the migration listed in `docs/lanes/web-quality.md` lands」）与 `crates/core/src/tokens.generated.rs`（「no module declares this file yet, so nothing in the workspace consumes it」）。`--check` 只能证明生成物与真源一致，**不能证明运行时用的是生成物**。证据类型：一手源码｜置信度：高
20. **DTCG 现状（复核，2026-12）**：[designtokens.org/technical-reports](https://www.designtokens.org/technical-reports/) 列表 —— **2025.10 / Stable / 2025-10-28** 仍是唯一 Stable；另有 Third Editors' Draft（2025-07-21）、Second（2022-06-14）、First（2021-09-23）与 **Preview / Experimental**（`/TR/drafts/`）。**没有 2026 版稳定稿**。证据类型：官方文档｜置信度：高
21. **Tailwind v4 / shadcn 的可借鉴部分是「约定」不是「框架」**：
    - [Tailwind v4 `@theme`](https://tailwindcss.com/docs/theme)：主题变量必须**顶层声明、不能嵌在选择器或媒体查询里**；`@theme inline` 让工具类内联变量值（解决 `var()` 在定义处解析的层级问题）；`@theme static` 强制输出全部变量；`--*: initial` 清空默认命名空间；命名空间前缀即 API（`--color-*` `--radius-*` `--ease-*` `--animate-*` …）。默认调色板已是 **OKLCH**（如 `--color-red-500: oklch(63.7% 0.237 25.331)`、`--color-stone-500: oklch(55.3% 0.013 58.071)`、`--color-taupe-*` / `--color-mist-*` / `--color-olive-*` / `--color-mauve-*`）。
    - [shadcn/ui theming](https://ui.shadcn.com/docs/theming)：语义令牌成对出现（`background/foreground`、`card/card-foreground`、`popover/popover-foreground`、`primary/primary-foreground`、`muted/muted-foreground`、`accent/accent-foreground`、`destructive`、`border`、`input`、`ring`），全部以 `oklch()` 书写；暗色用 `.dark` 覆写同名令牌；`--radius: 0.625rem` 为基值，派生 `--radius-sm: calc(var(--radius) * 0.6)`、`md ×0.8`、`lg ×1`、`xl ×1.4`、`2xl ×1.8`、`3xl ×2.2`、`4xl ×2.6`。
    - 落地含义（推断）：本项目**不引入 Tailwind/shadcn**，但可借三条约定：① 每个有字的面都要有配套前景令牌（补 `--glow-on-accent`）；② 圆角用「基值 × 系数」派生（基值 8px → 4.8 / 6.4 / 8 / 11.2）；③ 令牌变量集中在顶层声明，主题切换只覆写变量。
    - 证据类型：官方文档｜置信度：高

## 可直接落地的规格

### 1. 色板生成脚本思路（`scripts/palette-solve.mjs`，只读真源、输出候选，不写回 tokens）

```js
import { oklch, formatHex, toGamut, displayable, wcagContrast } from 'culori';
import { APCAcontrast, sRGBtoY } from 'apca-w3';           // 旁证，不参与放行
import { Theme, Color, BackgroundColor } from '@adobe/leonardo-contrast-colors';

const GATE = { body: 7.0, aux: 4.5, boundary: 3.0 };        // DESIGN.md §2.2
const cr = (a, b) => wcagContrast(a, b);                    // 与 check-contrast.mjs 同式

/** 在 OKLCH 里沿 L 二分，使 cr(fg, bg) 恰好达标（未四舍五入判定） */
function solveL({ h, c, bg, target, dir = -1 }) {
  let lo = dir < 0 ? 0 : 1, hi = dir < 0 ? 1 : 0;           // dir<0 = 往暗走
  for (let i = 0; i < 28; i++) {
    const mid = (lo + hi) / 2;
    const cand = toGamut('rgb', 'oklch')({ mode: 'oklch', l: mid, c, h });
    const pass = cr(formatHex(cand), bg) >= target;
    if (pass === (dir < 0)) lo = mid; else hi = mid;
  }
  return (lo + hi) / 2;
}

/** 以纸/墨为锚推导其余色槽 */
export function deriveSpace({ paper, ink, accentHue, accentChroma = 0.09 }) {
  const P = oklch(paper), K = oklch(ink);
  const backdrop = toGamut('rgb','oklch')({ mode:'oklch', l: Math.max(0, P.l - 0.05), c: Math.min(P.c, 0.02), h: P.h });
  const mutedL   = solveL({ h: K.h, c: K.c * 0.6, bg: formatHex(backdrop), target: GATE.aux, dir: K.l < P.l ? -1 : 1 });
  const muted    = toGamut('rgb','oklch')({ mode:'oklch', l: mutedL, c: K.c * 0.6, h: K.h });
  const accentL  = solveL({ h: accentHue, c: accentChroma, bg: formatHex(paper), target: GATE.aux, dir: K.l < P.l ? -1 : 1 });
  const accent   = toGamut('rgb','oklch')({ mode:'oklch', l: accentL, c: accentChroma, h: accentHue });
  // 边界色：复用 crates/core/src/theme.rs::derive_functional_border 的规则（≥3.0，失败则向墨色混到 ≥3.2）
  return { paper, ink, muted: formatHex(muted), accent: formatHex(accent), backdrop: formatHex(backdrop) };
}
```

- **放行条件（缺一即失败）**：`ink/paper ≥ 7.0`、`muted/paper ≥ 4.5`、`muted/backdrop ≥ 4.5`、`accent/paper ≥ 4.5`、`accent/backdrop ≥ 4.5`、`paper on accent ≥ 4.5`（实心主键反白）、`border/paper ≥ 3.0`。全部用未四舍五入比值。
- **APCA 只输出**：对每对算 `APCAcontrast(sRGBtoY(fg), sRGBtoY(bg))`，并用 `fontLookupAPCA(Lc)` 反查「19px/400 的最小 Lc」，正文再按 README 的 **+15** 规则修正；不参与放行。
- **饱和度门禁换成 OKLCH chroma**：建议 `accent.c ≤ 0.12`（**推断，需实测**），HSL 饱和度降为告警；理由见关键发现 2。
- **CSS 侧只做两色混合与相对色，不做达标求解**（`color-mix()` 变参 Chrome 未实现）：

```css
/* WebView2 可用：color-mix Chrome 111+；oklch(from …) Chrome 122+ */
html[data-theme] {
  --glow-line: color-mix(in oklch, var(--glow-ink) 12%, transparent);      /* 结构线，不代替交互边界 */
  --glow-hl-amber-soft: color-mix(in oklch, var(--glow-hl-amber) 24%, var(--glow-paper));
  /* 色相保持的弱墨候选（仅候选，必须由门禁复核后才写进 tokens） */
  --glow-muted-candidate: oklch(from var(--glow-ink) l calc(c * 0.6) h);
}
```

### 2. 参考色板（14 组，纸/墨/弱墨/强调/背景；结构线一律 = 墨 @12%）

CR 列为「墨/纸 · 弱墨/纸 · 强调/纸」。所有 CR 由本报告手算，须由 `scripts/check-contrast.mjs` 复核。

| # | 名称 / 意象 | 纸 | 墨 | 弱墨 | 强调 | 背景 | 墨/纸 · 弱墨/纸 · 强调/纸 |
|---|---|---|---|---|---|---|---|
| 1 | 宣纸 · 旧墨 | `#FDF5E6` | `#21201C` | `#63635E` | `#A0522D` | `#FFE4C4` | 14.94 · 5.56 · 5.57 |
| 2 | 象牙旧纸 · 赭墨 | `#FAEBD7` | `#21201C` | `#63635E` | `#8B4513` | `#FFEBCD` | 13.83 · 5.14 · 6.05 |
| 3 | 蛋壳纸 · 胭脂 | `#FFEFD5` | `#211F26` | `#65636D` | `#B22222` | `#FFE4C4` | 14.31 · 5.20 · 5.88 |
| 4 | 米黄纸 · 青墨 | `#FFF8DC` | `#2F4F4F` | `#63635E` | `#483D8B` | `#DCDCDC` | 8.37 · 5.65 · 8.47 |
| 5 | 沙色中性（Radix sand） | `#F9F9F8` | `#21201C` | `#63635E` | `#A0522D` | `#E2E1DE` | 15.37 · 5.72 · 5.73 |
| 6 | 鼠尾草（Radix sage） | `#F7F9F8` | `#1A211E` | `#5F6563` | `#556B2F` | `#EEF1F0` | 15.43 · 5.61 · 5.63 |
| 7 | 苔绿墨 | `#F9F9F8` | `#2F4F4F` | `#696969` | `#556B2F` | `#E2E1DE` | 8.46 · 5.21 · 5.65 |
| 8 | 冷灰纸 · 靛墨 | `#F9F9F8` | `#2F4F4F` | `#63635E` | `#483D8B` | `#DCDCDC` | 8.46 · 5.72 · 8.57 |
| 9 | 玫瑰笺 | `#FFEFD5` | `#21201C` | `#63635E` | `#B22222` | `#FFEBCD` | 14.31 · 5.32 · 5.88 |
| 10 | 靛蓝笺 | `#FFF8DC` | `#21201C` | `#63635E` | `#483D8B` | `#E2E1DE` | 15.20 · 5.65 · 8.47 |
| 11 | 沙夜（Radix sandDark） | `#191918` | `#EEEEEC` | `#B5B3AD` | `#FF977D` | `#111110` | 15.11 · 8.38 · 8.34 |
| 12 | 鼠尾草夜（sageDark） | `#171918` | `#ECEEED` | `#ADB5B2` | `#3CB371` | `#101211` | 15.12 · 8.42 · 6.62 |
| 13 | 紫灰夜（mauveDark） | `#1A191B` | `#EEEEF0` | `#B5B2BC` | `#E796F3` | `#121113` | 15.10 · 8.38 · 8.38 |
| 14 | 石板夜（slateDark） | `#18191B` | `#EEEEF0` | `#B0B4BA` | `#9EB1FF` | `#111113` | 15.15 · 8.43 · 8.52 |

**不合格示例（刻意保留，作为门禁演示）**：`seagreen #2E8B57` 在 `#FDF5E6` 上只有 **3.91**、`steelblue #4682B4` 只有 **3.78**，都低于 4.5；`saddlebrown #8B4513` 作**正文墨**在 `#FAEBD7` 上只有 **6.05**，低于 7.0（可作强调，不可作正文）。`#9EB1FF` / `#FF977D` / `#B1A9FF` 的 HSL 饱和度手算均为 **100%**，会被现有 `validate_strict` 拒绝（见关键发现 2）。

### 3. 六套新主题提案（可直接进 `design/tokens/glow.tokens.json` 的 `color.space`）

每套含：`com.glow.polarity`、`com.glow.borderVariant`、五色槽、插画与声景配对。墨痕四色与语义色沿用现有双极性全局令牌（不进主题）。

| id | 名称（ZH / EN） | 极性 / borderVariant | 纸 | 墨 | 弱墨 | 强调 | 背景 | 墨/纸 | 弱墨/纸 | 强调/纸 | 强调/背景 | 强调 HSL S |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `xuan` | 宣纸旧墨 · Xuan & Old Ink | light / warm | `#FDF5E6` | `#21201C` | `#63635E` | `#A0522D` | `#FFE4C4` | 14.94 | 5.56 | 5.57 | 4.92 | 56.1% |
| `kraft` | 牛皮纸与铁胆墨 · Kraft & Iron Gall | light / warm | `#FAEBD7` | `#21201C` | `#696969` | `#8B4513` | `#FFEBCD` | 13.83 | 4.68 | 6.05 | 6.08 | 76.0% |
| `sage` | 鼠尾草晨雾 · Sage Mist | light / cool | `#F7F9F8` | `#1A211E` | `#5F6563` | `#556B2F` | `#EEF1F0` | 15.43 | 5.61 | 5.63 | 5.23 | 39.0% |
| `rouge` | 胭脂旧笺 · Rouge Folio | light / warm | `#FFEFD5` | `#211F26` | `#65636D` | `#B22222` | `#FFE4C4` | 14.31 | 5.20 | 5.88 | 5.43 | 67.9% |
| `steel` | 钢蓝夜读 · Steel Night | dark / slate | `#18191B` | `#EEEEF0` | `#B0B4BA` | `#B0C4DE` | `#111113` | 15.15 | 8.43 | 9.87 | 10.54 | 41.1% |
| `pine` | 松针夜灯 · Pine Lamp | dark / slate | `#171918` | `#ECEEED` | `#ADB5B2` | `#3CB371` | `#101211` | 15.12 | 8.42 | 6.62 | 7.02 | 49.8% |

- 实心主键反白（`paper` 作字色压在 `accent` 上）在六套里都等于「强调/纸」那一列，全部 ≥ 4.5。
- 输入边界色直接用该套的 `muted`（全部 ≥ 4.5，远超 3.0）；若要独立色，套用 `derive_functional_border(surface, ink, preferred)`。
- **配对（四位一体）**：

| id | 插画（静态窗景/书脊） | 声景配方 | 卡片/票根纸 |
|---|---|---|---|
| `xuan` | 远山淡墨 + 一枝枯笔 | 「纸窗微风」（低频风 + 极轻纸响） | 纸面 `#FDF5E6` + 墨色细线，票根用朱砂印泥色 `#A0522D` 作唯一印章 |
| `kraft` | 牛皮纸书脊 + 铁胆墨渍 | 「旧书房」（木地板脚步级低频 + 钟摆） | 纸面 `#FAEBD7`，票根压一道 `#8B4513` 骑缝线 |
| `sage` | 晨雾中的窗台与草叶 | 「晨雾」（白噪 + 稀疏鸟鸣） | 纸面 `#F7F9F8`，票根用 `#556B2F` 作书签带 |
| `rouge` | 烛光下的信笺与封蜡 | 「壁炉」（低频噼啪 + 室内静） | 纸面 `#FFEFD5`，票根用 `#B22222` 作火漆 |
| `steel` | 夜雨后的石板与路灯 | 「雨停」（残余滴水 + 远处车流） | 纸面 `#18191B`，票根用 `#B0C4DE` 作冷压线 |
| `pine` | 松针与台灯 | 「松林夜」（风过针叶 + 低频虫鸣） | 纸面 `#171918`，票根用 `#3CB371` 作灯芯点 |

- 六套刻意避开「近黑 + 单一荧光信号色」与「奶油纸 + 赤陶 + 斜体衬线」两种 2025–26 模板（R01 #13）；`steel` 与 `pine` 的暗底都带色相（石板蓝灰 / 松绿灰），不是中性黑。

### 4. 主题切换交互规格

**入口与布局**
- 氛围胶囊主区 → 同一浮层的「阅读空间」页：九宫格（现有九套）+ 自定义主题区 + 两个控件（`随昼夜` 开关、`暖光` 滑块）。**不新增常驻项**，不新增侧栏项。
- 每格是一块 96×64 的真实纸色块，上排书名用该主题的墨色，下排一个 10px 强调色圆点 + 主题名。**当前主题**：2px 强调色描边 + 「当前」文字（不只靠颜色）。
- 浮层内 roving tabindex：←→↑↓ 移动，Home/End 到首尾，Enter/Space 应用，Esc 关闭并把焦点还给胶囊。

**应用路径（零闪白）**
1. Rust 写 `State::theme` → 走既有 `configure` 下发**完整** `theme`（与 §2.4「排版零闪白」同路）。
2. 正文 WebView 原地改 CSS 变量，**不重建 DOM、不清容器、不动 CFI、不丢墨痕与草稿光标**。
3. **同时**调用 `ICoreWebView2Profile::put_PreferredColorScheme`，值 = 主题极性（light→`LIGHT`，dark→`DARK`）；不要留 `AUTO`。
4. 电台 WebView 若在挂载，同步同一极性（避免两个 WebView 色彩方案不一致）。

**过渡**
- **默认瞬切（0ms）**。理由：主题切换是整屏颜色变化，200ms 渐变在阅读面属于「无事发生的动效」，且 §6.3 当前只允许 `transform/opacity/clip-path`。
- 若产品坚持渐变：必须先在 DESIGN §6.3 增列「颜色类目（`color`/`background-color`/`border-color`/`fill`/`box-shadow` 颜色项）≤ 200ms、`cubic-bezier(.22,1,.36,1)`、减动时瞬切」，并在 `duration` 令牌里新增 `theme-change`。
- 强制颜色（`forced-colors: active`）下不切换主题色，只切结构；主题格改用系统 Canvas/CanvasText + 2px 真实边框。

**反馈与可逆**
- 应用后浮层**保持打开**（便于连续比较），关闭浮层才算确认；不弹 Toast、不加「已应用」横幅。
- 不提供撤销条（会新增常驻项）；可逆性由「再点回原主题」保证，且切换不触碰排版自定义（对齐 WCAG 3 草案「Text customizations retained」）。

**昼夜随动（默认关）**
- 开关默认 **关**；用户手动选过主题后不自动改写，除非重新打开开关。
- 开启后需选两档：`日间主题` / `夜间主题`（各一套，默认 `forest` / `night`）。
- 切换点：日落后 **30 分钟** / 日出前 **30 分钟**（用 `suncalc.getTimes` 或等价 Rust 实现；极昼极夜或 `null` 事件时退化为固定 07:00 / 19:00，本地时区）。
- 每次切换只发一次 `configure`；不做「随时间连续插值主题」（会持续改色、且难以门禁）。
- 系统深浅变化（Windows 主题）**不作为自动触发源**，只在 `随昼夜` 关闭且用户选「跟随系统」时生效——避免两个自动源互相打架。

**暖光（独立于主题）**
- 滑块 0–100%，映射到一层 `mix-blend-mode: multiply` 的暖色层，alpha 0 → **0.12**（**上限必须由对比度门禁反解**，见下）。
- 文案只说「暖光」，不出现色温数值、不出现任何疗效词（本轮无权威证据支持蓝光过滤的收益）。
- **门禁要求**：暖光层叠加后的**最终合成色**必须重跑 `ink/paper ≥ 7.0`、`muted/paper ≥ 4.5`、`accent/paper ≥ 4.5`；`scripts/check-contrast.mjs` 目前**没有**这组合成对，需新增 `composite: { base, overlay: {token:'color.warm.filter'}, alpha }` 形态的 pair。

### 5. 最小可行主题编辑器（自定义主题）

- 五个取色器（背景 / 纸 / 墨 / 弱墨 / 强调）+ 名称输入；右侧实时预览一块真实纸卡（书名一行 + 正文三行 + 一个主按钮 + 一条结构线）。
- 实时校验面板固定四行，每行「色对 · 实测比值 · 阈值 · 通过/未通过」：`墨/纸 ≥ 7.0`、`弱墨/纸 ≥ 4.5`、`强调/纸 ≥ 4.5`、`强调/背景 ≥ 4.5`；另加一行 `强调 HSL 饱和度 < 80%`（**建议改为告警而非阻断**）。
- 一个「自动修正」按钮：对未达标的槽位调用 §1 的 `solveL` 沿 OKLCH 的 L 二分到刚好达标，并把新 hex 写回取色器；用户可再手调。
- **不通过即禁用「保存」**，并逐条列出不合格色对（中文），与 `theme.rs::failing_pairs` 的措辞保持一致；不允许「先保存再降级」。
- 保存走 `Store::save_theme`（`validate_strict`），导出走 `export_theme`（**应改为先 `validate_strict`**，见关键发现 17）。
- 编辑器**不提供**墨痕四色、语义色、插画、声景的编辑（保持继承），避免把编辑器做成设计工具。

### 6. 令牌工具链的增量建议（不重复 R09）

- **消费端接线才是 P0**：`tokens.generated.css` / `tokens.generated.rs` 已存在但无人 import/声明。先让 `web/src/reader.css` 的 `:root` 与 `html[data-theme]` 改读生成物，再让 `crates/core` 声明 `mod tokens_generated;`，否则 `--check` 只是自证。
- **`--check` 之外加一条「消费端漂移门禁」**：CI 里 grep 断言 `reader.css` 不再出现裸 hex（除生成物），`bridge.rs`/`theme.rs` 的九套色值与 tokens 一致。
- **shadcn 式成对令牌**：新增 `--glow-on-accent`（实心主键字色），让「面 + 面上文字」成对出现；其余五槽保持现有命名以免大改。
- **圆角派生**：借 shadcn 的「基值 × 系数」，`--glow-radius: 8px` → `sm 4.8 / md 6.4 / lg 8 / xl 11.2`；DESIGN §2.2 的「纸面 6–8px」对应 `md`–`lg`，`xl` 仅用于浮层。
- **DTCG 版本**：继续锁 `https://www.designtokens.org/tr/2025.10/`（唯一 Stable）；**不要**用 `/TR/drafts/` 或滚动地址。

## 对微光阅读的建议

**P0 立刻做**
1. **主题切换时同步 `ICoreWebView2Profile::PreferredColorScheme`**（`crates/desktop` 里 WebView2 环境/控制器创建处，参考 `ICoreWebView2_13::get_Profile`）。当前若留 `AUTO`，系统深色 + 亮色主题时滚动条/表单/右键菜单会反色。依据：关键发现 13。
2. **修 `.glowtheme` 的导出/导入不对称与 id 重写**（`crates/core/src/theme.rs` 的 `export_theme` / `import_theme`）：导出前跑 `validate_strict`；导入按 `theme.json` 规范化哈希判重、命中则更新原 id；`inspect_theme_package` 在 `font_family()` 之后补一次字体名白名单复验。依据：关键发现 16–17。
3. **把强调色饱和度门禁从 HSL 换成 OKLCH chroma（HSL 降为告警）**，否则暗色主题只能用高饱和强调色，与「治愈」相悖。依据：关键发现 2（`#9EB1FF` / `#FF977D` / `#B1A9FF` 手算 HSL S = 100%）。
4. **把「主题切换瞬切」写进 DESIGN §6.3**，并明确「颜色类目不属于当前允许的动效属性」；若要渐变，先改规格再实现。依据：关键发现 5。
5. **暖光层纳入对比度门禁**：`check-contrast.mjs` 的 pair 规格新增 `composite` 形态的暖光对（DESIGN §2.2 本来就要求「对暖光…逐一验」，脚本目前缺）。依据：关键发现 16 与 §2.2 原文。

**P1 值得做**
6. **落地 `scripts/palette-solve.mjs`**（§1），用于：新增主题提案、自定义主题的「自动修正」、昼夜随动的候选派生。依赖 `culori@4.0.2`（MIT）+ `apca-w3@0.1.9`（仅旁证）；`@adobe/leonardo-contrast-colors`（Apache-2.0）可作为「按比值生成整条色阶」的备选。放在仓库根 `package.json`，不进 `web/` 的构建。
7. **把六套新主题按 §3 写进 `design/tokens/glow.tokens.json`**，先只加 `color.space`（不动现有九套 id 与顺序），跑 `node scripts/check-contrast.mjs` 全绿后再考虑 UI 暴露。**注意**：`kraft` 的强调色 `#8B4513` 饱和度 76.0%，`steel`/`pine` 的暗底色相与现有三套暗色主题有重叠风险，需实机截图比较后再决定是否都上。
8. **接线生成物**：`web/src/reader.css` 改读 `web/src/tokens.generated.css`；`crates/core` 声明 `tokens.generated.rs`；CI 加消费端漂移门禁。依据：关键发现 19。
9. **自定义主题编辑器**按 §5 做最小版（五取色器 + 四行实时校验 + 自动修正 + 不通过禁存）。入口放在「偏好设置 → 阅读空间」既有卡片位，不新增首屏项。
10. **主题包 v2 的字段扩展（只加可选字段，缺省行为不变）**：`polarity`、`borderVariant`、`illustration`、`soundscape`、`card`；`version` 允许 `1 | 2`，`1` 的解析路径完全不变。依据：关键发现 18。

**P2 观察**
11. **昼夜随动**（日出日落 + 两档主题）：先做「两档 + 定时切换」的最小版，等 `suncalc` 许可核对完成、或 Rust 侧实现确定后再上；系统护眼色温不做自动输入。
12. **`contrast-color()`（Chrome 147）** 可用于「用户自选任意背景色时给一个安全字色」的兜底，但按 MDN 警告不能用于主题派生；等 WebView2 运行时基线明确后再评估。
13. **APCA 进入放行** — 继续观察 WCAG 3；当前草案仍是「contrast measure to be determined」。
14. **品牌色卡（Kinfolk / Cereal / Muji / Kvadrat / Farrow & Ball / Paper / Things / iA Writer）** 若项目方能提供原始色卡或截图，再做一次「结构性参考」专题；本轮不给近似 hex。

## 与现有实现的差距

| # | 现状（已核实路径） | 规范 / 本轮依据 | 差距 | 建议 |
|---|---|---|---|---|
| 1 | `DESIGN.md` §2.2：强调色「HSL 饱和度 < 80%」；`theme.rs::audit_theme` 用 `hsl_saturation` 判定 | Radix 暗色 step-11 手算 HSL S = 100%；APCA 侧它们是 Lc 90 文本色 | 门禁用错色彩模型，误杀柔和强调色 | 改 OKLCH chroma 上限 + WCAG；HSL 降为告警 |
| 2 | `theme.rs::export_theme` 调 `validate`（正文 ≥ 4.5），`import_theme`/`save_theme` 调 `validate_strict`（≥ 7.0） | 关键发现 16–17 | 导出包可能无法重新导入 | 导出前 `validate_strict` |
| 3 | `theme.rs::import_theme` 把 id 重写为 `custom-<uuid>` | 关键发现 17 | 重复导入产生副本，删除只删一个 | 内容哈希判重 + 保留原 id |
| 4 | `theme.rs::inspect_theme_package`：`validate_strict` → 之后才 `theme.font = font_family(...)` | 关键发现 17 | 预览返回值里的字体名未过字符黑名单 | 赋值后立即复验 |
| 5 | `theme.json` 无 `polarity` / `borderVariant` / 墨痕 / 插画 / 声景 | 关键发现 18 | 自定义主题无法四位一体，插画与声景只能靠 `image`/`audio` 单文件 | v2 可选字段 |
| 6 | `scripts/tokens-build.mjs` 生成物头部自述「Not imported by the reader yet」/「no module declares this file」 | 关键发现 19 | 真源存在但运行时仍是手写值，`--check` 只自证 | 接线 + 消费端漂移门禁 |
| 7 | `scripts/check-contrast.mjs` 的 pair 规格没有暖光/透明层合成对 | DESIGN §2.2 要求「对暖光、透明层、墨痕、悬停、禁用提示与退让后的最终合成色逐一验」 | 暖光层一旦上线即无门禁 | 新增 `composite` 形态的暖光对 |
| 8 | `check-contrast.mjs` 的覆盖检查只覆盖 tokens.json 内的色令牌 | 关键发现 18 | 自定义主题与新提案不在门禁内 | `palette-solve.mjs` 复用同一 `expandPairs`/阈值 |
| 9 | `web/src/reader.css` 无 `color-mix()` / `oklch(from …)` / `light-dark()` | BCD：Chrome 111 / 122 / 123 | 派生全靠 JS 或 Rust，CSS 侧零派生 | 结构线与墨痕软色可先改 `color-mix` |
| 10 | 未见任何 `PreferredColorScheme` 调用（未在本轮定位到 WebView2 环境创建代码，**待核实**） | 关键发现 13 | 主题极性与 WebView 色彩方案可能不一致 | 主题切换时同步设置 |
| 11 | DESIGN §6.3 只允许 `transform / opacity / clip-path` 参与动效 | 关键发现 5 | 主题切换若渐变即越界 | 规格先裁决，默认瞬切 |
| 12 | 九套主题的「Accent/Bg CR」在 §2.1 表里是基线值；`check-contrast.mjs` 会重算 | 一致，无差距 | — | 保持 |
| 13 | 无「Text customizations retained」类验收（导出书摘卡/票根是否保留用户主题与排版） | WCAG 3 草案 §2.2.1 | 导出物可能丢用户自定义 | 加一条导出回归断言 |

## 矛盾与缺口

**矛盾**
1. **「低饱和」与「HSL 饱和度 < 80%」不是同一件事**：HSL 的 S 在高亮度区会虚高（`#9EB1FF` 的 S=100%，但 OKLCH chroma 很低、观感很柔和）。门禁必须换模型，否则「治愈」与「门禁」互相拉扯。
2. **「按对比度生成」与「按设计意图取色」**：Leonardo 明说目标比值往往输出略高（sRGB 离散性），而手工取色（如 `#B0C4DE`）刚好落在阈值附近。任何自动派生都必须**保留人工覆写权**，派生结果不写回 tokens。
3. **「动效只解释因果」与「主题切换需要过渡」**：§6.3 的属性白名单与颜色过渡直接冲突；本报告选择瞬切，但这是产品裁决点。
4. **「跟随系统」与「跟随昼夜」**：两个自动源会打架；本报告建议只保留一个（默认跟随昼夜关闭、跟随系统需显式选）。
5. **DTCG「Stable」与「Preview 不要实现」并存**：2025.10 是唯一 Stable，`/TR/drafts/` 是 Experimental；锁版本不锁滚动地址（与 R09 一致，本轮复核仍成立）。

**缺口 / 待核实**
- 检索全程受限：Exa 429，只有 2 组查询返回；`source_check` 未用。所有关键数字来自一手源直接抓取，**未做第三方交叉验证**。
- 404 未取得：Material 3 dark theme 指南、Apple HIG dark mode（JS 渲染）、AOSP `NightDisplayController.java`（`master`/`main` 两路径）、Cochrane 蓝光过滤综述、WebAIM 所谓 contrast API。因此「避免纯黑」「降低蓝光」「字重补偿」的**厂商原文与色温默认值均未核实**；本报告只用 Radix 源码与本项目自身色值作证据。
- CSS Color 4 命名色 hex 未逐字抓取规范原文（**待核实**，落地前用 `culori.parse()` 断言）。
- `suncalc` 许可未核对；Rust 侧日出日落实现选型未定。
- Windows 夜间模式 / Android Night Light 是否有可读 API、色温范围与默认值：**未证实**。
- APCA 查找表的**具体数值**（仓库内为图片）未取得；`fontLookupAPCA` 的 19px/400 反查值需在脚本里实算。
- 本报告所有 CR / L / HSL S 为手算（方法已用 `#808080`、`#767676` 校准），**必须由 `scripts/check-contrast.mjs` 复核**；OKLCH chroma 上限 0.12 为推断，需实测。
- 未定位到 WebView2 环境/控制器创建代码，无法确认当前是否已设置 `PreferredColorScheme`。
- 未核实 `web/src/reader.css` 与 `crates/core/src/theme.rs` 中九套色值是否与 `glow.tokens.json` 完全一致（第二轮 R09 曾记 D2 的 `--muted-ink` 疑似漂移，本轮未复核）。

## 来源清单

**保留（一手 / 权威）**
- [MDN BCD `css/types/color.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/types/color.json) — `oklch`/`color-mix`/`light-dark`/`contrast-color`/相对颜色语法/变参 `color-mix` 的 Chrome 版本原始数据。
- [MDN `contrast-color()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/color_value/contrast-color) — 只返回 white/black；中间调不保证 AA 的官方警告。
- [Myndex/apca-w3 README](https://github.com/Myndex/apca-w3/) — 库 0.1.9 / 算法 0.0.98G-4g、常量、+15/−15/−25 与 Lc 30 下限、`fontLookupAPCA`、`reverseAPCA`。
- [culori 官方 API](https://culorijs.org/api/) + [registry `culori/latest`](https://registry.npmjs.org/culori/latest) — 4.0.2 / MIT / 无 APCA / `clampChroma` / `toGamut`（CSS Color 4 gamut mapping）。
- [adobe/leonardo](https://github.com/adobe/leonardo) + [`@adobe/leonardo-contrast-colors` README](https://raw.githubusercontent.com/adobe/leonardo/master/packages/contrast-colors/README.md) — Apache-2.0；`Theme/Color/BackgroundColor` API、插值空间、输出格式、「比值往往略高」。
- [Radix Colors · Understanding the scale](https://www.radix-ui.com/colors/docs/palette-composition/understanding-the-scale) — 12 级用途与「step 11/12 保证 Lc 60 / Lc 90」。
- [radix-ui/colors `src/light.ts`](https://raw.githubusercontent.com/radix-ui/colors/main/src/light.ts)、[`src/dark.ts`](https://raw.githubusercontent.com/radix-ui/colors/main/src/dark.ts)、[LICENSE](https://raw.githubusercontent.com/radix-ui/colors/main/LICENSE) — 全部 hex / display-p3 值与 MIT 许可。
- [WCAG 3.0 Working Draft（2026-09-10）](https://www.w3.org/TR/wcag-3.0/) — 「contrast measure to be determined」、无 APCA、「Text color adjustable」「Text customizations retained」。
- [designtokens.org · Technical Reports](https://www.designtokens.org/technical-reports/) — 2025.10 Stable（2025-10-28）仍为唯一稳定稿，另有 Experimental Preview。
- [learn.microsoft.com · ICoreWebView2Profile](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2profile) — `PreferredColorScheme`、默认 AUTO、WebView2 1.0.1210.39 起。
- [Tailwind CSS · Theme variables](https://tailwindcss.com/docs/theme) — `@theme` / `inline` / `static` / `--*: initial`、命名空间、默认 OKLCH 调色板。
- [shadcn/ui · Theming](https://ui.shadcn.com/docs/theming) — 成对语义令牌、OKLCH 书写、`.dark` 覆写、`--radius` 派生系数。
- [suncalc（npm）](https://www.npmjs.com/package/suncalc) + [Releases](https://github.com/mourner/suncalc/releases) — 2.1.4（2026-11-10）、v2 重写说明、`getTimes` 极值修复。
- 本仓库（只读）：`DESIGN.md` §2.1/§2.2/§2.3/§2.4/§6.3、`design/tokens/glow.tokens.json`、`scripts/tokens-build.mjs`、`scripts/check-contrast.mjs`、`crates/core/src/theme.rs`。

**弃用 / 未采用**
- `m3.material.io/styles/color/dark-theme` — 404，未取得 Material 暗色主题官方数值。
- `developer.apple.com/design/human-interface-guidelines/dark-mode` — JS 渲染，未取得正文。
- AOSP `NightDisplayController.java`（`master` 与 `main`）— 404，色温范围/默认值未核实。
- Cochrane 蓝光过滤镜片综述 — 404，未取得结论，故不写任何蓝光有效性主张。
- `webaim.org/api/contrast` — 404（该 API 不存在），故对比度改为手算并标注误差。
- 品牌色卡类来源（Kinfolk / Cereal / Muji / Kvadrat / Farrow & Ball / Paper by FiftyThree / Things / iA Writer）— 无官方机器可读色值，不给近似 hex。
- 各类「2026 配色趋势」聚合文章 — SEO 性强、无一手数据，未采用。
