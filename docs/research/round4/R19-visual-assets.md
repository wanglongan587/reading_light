# R19 · 视觉资产管线（第四轮增量）：封面生成规格 v2、图标系统统一、空状态插画 6 例、纹理与印章

> 定位：只在 `docs/research/round3/R17-covers-illustration-icons.md`（图标/插画库许可、10 个程序化封面风格、纸纹 CSS、封面设计史）与 `docs/lanes/shell.md`（封面工艺已落地）之上，补**更新的事实、更细的数字、没被覆盖的角度、可直接落地的规格**。不复述旧结论。
>
> **检索限制（如实记录）**：本轮 `web_search` 全程不可用（Exa MCP 429 限流；Tavily 无 API key）；`source_check` 未使用（无可用 provider）。**全部结论来自 `fetch_content` 直接抓取原始页面/仓库文件/crates.io API/规范原文**，并已逐条回读。凡未取得一手来源的，一律写「待核实」，不写推测数字。
>
> **本轮未能核实的专题项（重要）**：任务要求参考 Apple Books / Kindle / Calibre / Zotero / StoryGraph / Literal / 微信读书的「无封面生成封面」做法。**本轮一条也没能核实**（无搜索、且这些产品的具体算法不在公开文档里）。因此本报告**不写任何关于这些产品封面生成做法的结论**，只写可从规范与本仓代码推导的规格。参见「矛盾与缺口」。
>
> 证据类型：**[官方文档]** 标准/厂商官方页面；**[一手源码]** 仓库 LICENSE / README / SVG / crates.io 元数据；**[评测]** 第三方；**[社区反馈]** 博客/讨论；**[推断]** 本报告推理。置信度：高/中/低。

## 摘要（5 条可执行）

1. **Rust 侧已经有一台 SVG 光栅化机器，不要新增依赖**：`gpui-pre 0.3.11`（本项目经 `gpui-kit =0.9.0` 锁定）**非可选地**依赖 `resvg ^0.46.0` + `usvg ^0.46.0`（features: `text` / `system-fonts` / `memmap-fonts` / `raster-images`）。因此「自写 SVG → resvg → tiny-skia → PNG（`image` crate 已带 `png` feature）」是**零新增依赖**的封面/印章/票根/纸纹生成管线，且 resvg 自 0.45.0 起已是 **Apache-2.0 OR MIT**（0.44.0 还是 MPL-2.0），与仓库 MIT 声明兼容。
2. **封面生成规格 v2 的核心是「令牌进、PNG 出、一次生成」**：底色只取 `theme_cover_palette()` 的 4 个 slot + `paper/text/muted/accent`；书名色对底色走**本仓已有的对比度守卫**（`catalog_accent_hex` 同款 8% 步进混合，判据 `contrast_u32 ≥ 4.5` 且 `hsl_saturation < 0.80`）；色域收敛用 CSS Color 4 的 OkLCh 降 chroma 二分（JND = 0.02）；slot/style 由 `hash(book.id)` 决定（不再随列表顺序漂移）；产物按 `theme_id + style + size` 缓存。
3. **图标只留一档线宽（2px），取消「1.5px 光学档」**：Lucide 官方设计规范现有 14 条，其中第 3 条是「描边必须 2px，**不得混用线宽**」。本轮据此**修正 R17 的建议**（R17 建议 ≤16px 渲染改 1.5px 光学档）：桌面 Lucide 资产固定 2px，双档会让同一图标在两端不同。做法是把 Web 侧内联 SVG 的 `stroke-width="1.8"` 改成 `2`、渲染尺寸从 14px 提到 16px，并加一条 lint 门禁。
4. **自绘图标/插画有可抄的数值了**：Lucide 规范给出 90° 角圆角分档（≥8px 的形状 2px、<8px 的 1px、对角线交角 2.41px = 1+√2）、元素间距 ≥2px 及「塞一个 2px 圆不重叠」的判定法、视觉重量以 `circle`/`square` 为参照、几何贴像素网格。这套数值直接用于本项目必须自绘的四色墨点形状、纸签、印章、书脊、票根。
5. **外部插画库本轮结论更严**：unDraw 许可页首段新增「如果你把 unDraw 插画放在你所做事情的中心（例如售卖或再分发、训练 AI 模型、**把它们加进 app**），那你大概不该继续」，并新增「未经同意不得以自动化或非自动化方式链接、嵌入、抓取、搜索或下载站内素材」。**结论不变且更强：产品内零外部插画，6 个空状态全部自绘**（规格见下）。

## 关键发现

### A. 渲染管线与许可（决策关键）

1. **`gpui-pre 0.3.11` 已经把 resvg + usvg 带进依赖树（非可选）**。crates.io 依赖 API（`/api/v1/crates/gpui-pre/0.3.11/dependencies`）逐字包含：`{"crate_id":"resvg","req":"^0.46.0","optional":false,"default_features":false,"features":["text","system-fonts","memmap-fonts","raster-images"],"kind":"normal"}` 与 `{"crate_id":"usvg","req":"^0.46.0","optional":false,...}`。`gpui-kit 0.9.0` 的依赖为 `gpui-base ^0.9.0`、`gpui-pre =0.3.11`、`gpui-pre-macros`、`gpui-pre-platform`（features `font-kit`/`x11`/`wayland`/`runtime_shaders`）、可选的 `gpui-component` / `gpui-fast` / **`gpui-kit-assets`**（本项目 `gpui-kit = "=0.9.0"` 用默认 features，是否启用 `gpui-kit-assets` **待核实**）。来源：<https://crates.io/api/v1/crates/gpui-pre/0.3.11/dependencies>、<https://crates.io/api/v1/crates/gpui-kit/0.9.0/dependencies>。**[一手源码] 高**（依赖声明逐字）；**Cargo.lock 中实际锁定的 resvg/usvg 版本本轮未核对**（无法定位行）。
2. **resvg 的许可在 0.45.0 变了**：`resvg 0.44.0`（`created_at 2024-09-28`）`license: "MPL-2.0"`；`resvg 0.45.0`（`2025-02-26`）与 `0.46.0`（`2026-01-11`）均为 `"Apache-2.0 OR MIT"`；最新 `0.51.0`（`2026-12-07`）同为 `Apache-2.0 OR MIT`。README 亦写「Licensed under either of Apache License 2.0 / MIT license, at your option」。来源：<https://crates.io/api/v1/crates/resvg/0.44.0>、<https://crates.io/api/v1/crates/resvg/0.45.0>、<https://crates.io/api/v1/crates/resvg/0.46.0>、<https://crates.io/api/v1/crates/resvg>、<https://raw.githubusercontent.com/linebender/resvg/main/README.md>。**[一手源码] 高**
3. **resvg 的能力边界正好卡住「封面生成」的需求**：README 原文——只支持 **static SVG 子集**（「no `a`, `script`, `view` or `cursor` elements, no events and no animations」，且「There are no plans on implementing them either」）；**无原生文本渲染**（「`resvg` doesn't rely on any system libraries, which implies that we cannot use native text rendering」）；**逐像素可复现**（「if you render an SVG file on x86 Windows and then render it on ARM macOS - the produced image will be identical」）；解析与渲染分离（`usvg` + `resvg`）；CLI 体积 < 5MB、纯 Rust。来源：<https://raw.githubusercontent.com/linebender/resvg/main/README.md>。**[一手源码] 高**
   - **推断**：这三条对本项目分别是——① 天然满足「静止态 0 FPS / 不做逐帧」；② 封面文字必须**显式加载字体**（`assets/fonts/` 内嵌的霞鹜文楷 Lite v1.530 + Newsreader 16pt，见 DESIGN §2.3 v2.5），不能指望系统字体；③ 封面 PNG 在 Windows 与 macOS 上**完全一致**，可作为可预期的视觉资产（也意味着视觉回归基线可以跨平台）。
4. **resvg 测试套件的 SVG 支持表里 `feTurbulence` 一行存在**，且含 `stitchTiles=stitch`、`numOctaves`、`seed`、`primitiveUnits`、`color-interpolation-filters=sRGB` 等用例列。来源：<https://linebender.org/resvg-test-suite/svg-support-table.html>。**[官方文档] 中**（该表是跨渲染器对比表，各用例的具体通过率本轮未逐格核对 → 纸纹滤镜可用性标「中」，落地前需实测一次）。
5. **GPUI 已独立成库并带一整套 SVG API**：`gpui.rs` 文档站与 `zed-industries/gpui` 仓库；docs.rs 上 `gpui`（文档构建于 2026-12-08）导出 `svg()`（「Create a new SVG element」）、`Svg`（「An SVG element」，含 `with_timed_transformation`）、`ParsedSvg`（「A parsed SVG document that can be rasterized at any scale」）、`SvgRenderer`、`RenderSvgParams`、`SvgSize`（「The size in which to rasterize the SVG」）、`SvgTextFont`（「The font of an SVG `<text>` element」）、常量 `SMOOTH_SVG_SCALE_FACTOR`（「we render them at twice the size to get a higher-quality result」）、以及矢量路径族 `Path` / `PathBuilder` / `PaintedPath` / `LineCap` / `LineJoin`、无 GPU 环境用的 `HeadlessAtlas`（「glyph, SVG, and image painting can run to completion in tests and headless platforms」）。GPUI 许可 Apache-2.0。来源：<https://docs.rs/gpui/latest/gpui/>、<https://gpui.rs>。**[官方文档] 高（针对最新 `gpui`）**
   - **必须标注的落差**：本项目锁的是 `gpui-pre =0.3.11`（crates.io 描述「Zed's GPU-accelerated UI framework (gpui-pre snapshot of zed@f816e1f)」，发布于 2026-11-02），而 `gpui-pre` 最新为 `0.3.16`（2026-12-07）。**`ParsedSvg` / `SvgTextFont` / `SvgSize` 是否已存在于 0.3.11，本轮未核实**（`docs.rs/gpui-pre/...` 404）。→ 落地前先在本地 `~/.cargo/registry/src/*/gpui-pre-0.3.11/` 查符号，**不要按最新文档写代码**。
   - **推断**：`Svg::with_timed_transformation` / `TimedTransformation` 说明新版 GPUI 支持 SVG 定时变换——**本项目不得使用**（DESIGN §6.3：只动 transform/opacity/clip-path、进入 140ms / 退出 100ms、静止态 0 FPS；且 `docs/lanes/shell.md` 已实测 `gpui-pre 0.3.11` 的 `Style` 没有 transform/transition）。

### B. 图标系统（补 R17 的空缺与「待核实」）

6. **Lucide 官方设计规范现在是 14 条，新增可直接抄的数值**（R17 只引了前 8 条的粗略版）：① 24×24 画布；② ≥1px 安全区；③ **描边必须 2px，「Don't use thicker or thinner strokes, or mix stroke widths」**；④ 圆角连接（round join）；⑤ 圆头（round cap）；⑥ 居中描边；⑦ **圆角分档**：≥8px 宽/高的形状用 **2px** 圆角，<8px 的用 **1px**，**对角线以直角相交时通常需要 2.41px（1+√2）** 才能贴网格；「多条线交汇处保持尖角」；⑧ 元素间距 **≥2px**，并给出判定法「塞一个 2px 宽的圆进去不重叠即合格」，形状内部间隙同此；⑨ 视觉重量以 `circle` / `square` 为参照（并排后模糊两者比较）；⑩ 视觉居中（对称图形必须几何居中）；⑪ 密度低（模糊后发暗的区域细节过多）；⑫ 曲线尽量用简单弧与二次曲线；⑬ **贴像素网格**（含子元素与斜线，斜线离网格会变糊且显得更粗）；⑭ **复用既有形状时不得改几何、位置或朝向**。来源：<https://lucide.dev/guide/design/icon-design-guide>。**[官方文档] 高**
7. **Lucide 官网自定义器把线宽当作官方旋钮**：`lucide.dev` 页面内联脚本读取 `icon-size`（夹到 16–256）、`icon-stroke-width`（夹到 **0.5–3**）、`icon-color`、`icon-non-scaling-stroke` 四个 localStorage 键并写入 `--customize-size` / `--customize-strokeWidth`。来源：<https://lucide.dev/guide/lab>（该 URL 返回 404 页，但其 HTML 头部的自定义器脚本可读）。**[一手源码] 中**（是站点脚本而非文档条文）。
   - **推断**：官方工具允许 0.5–3 的线宽，说明「同一套图标换线宽」是被承认的用法；但设计规范第 3 条禁止**混用**。→ 本项目的正确姿势是「全站一个值（2px）」，而不是「按尺寸分档」。
8. **Fluent UI System Icons = MIT，且它是填充路径系统，不能与 Lucide 混排**（R17 只覆盖了 Fluent Emoji，未覆盖 System Icons）。LICENSE 原文「MIT License / Copyright (c) 2020 Microsoft Corporation」；README 当前版本 `1.1.348`，官方 SVG 包为 `@fluentui/svg-icons`。实测 `assets/Book/SVG/ic_fluent_book_24_regular.svg`：`viewBox="0 0 24 24" fill="none"`，**唯一一条 `<path … fill="#212121"/>`，无 stroke、颜色硬编码**，图形占 4–20 区间。来源：<https://raw.githubusercontent.com/microsoft/fluentui-system-icons/main/LICENSE>、<https://raw.githubusercontent.com/microsoft/fluentui-system-icons/main/README.md>、<https://raw.githubusercontent.com/microsoft/fluentui-system-icons/main/assets/Book/SVG/ic_fluent_book_24_regular.svg>。**[一手源码] 高**
   - **推断**：① 它没有「线宽」这个概念，无法满足本项目「统一线宽」的诉求；② 若真要取用，必须把 `fill="#212121"` 换成 `currentColor`；③ 它的 `metadata.json` 带 `directionType`（`unique` / `mirror`）与 `_ltr` / `_rtl` 变体，中英双语界面用不上但会多出一倍文件。**结论：不采用。**
9. **Iconoir 的描边宽度已核实（补 R17「待核实」）**：`icons/regular/book.svg` 原文为 `<svg width="24" stroke-width="1.5" height="24" viewBox="0 0 24 24" fill="none">`，子路径 `stroke="currentColor" stroke-linecap="round"`（部分带 `stroke-linejoin="round"`）。来源：<https://raw.githubusercontent.com/iconoir-icons/iconoir/main/icons/regular/book.svg>。**[一手源码] 高**
   - **推断**：Iconoir 与 Heroicons 同属 **1.5px 档**，与 Lucide 的 2px 混排必然不一致 → 维持 R17 结论「不引入第二套」，本轮补上判据数字。
10. **Lucide 仓库存在「Lab」图标集，但细节未取得**：根 `package.json` 的 scripts 含 `"checkLabIcons": "node ./scripts/checkLabIcons.mts"`（另有 `checkIconsAndCategories`、`generate:sponsors` 等），说明仓库内有独立的 lab 图标目录；`lucide.dev/guide/lab` 返回 404，**Lab 的许可与内容待核实**。来源：<https://raw.githubusercontent.com/lucide-icons/lucide/main/package.json>。**[一手源码] 中（存在性） / 低（内容）**
    - 顺带：根 `package.json` 的 `engines.node = ">=24.11.1"`、`packageManager: pnpm@12.23.0`；`packages/lucide/package.json` 的 `license: "ISC"`，`version: "0.0.1"`（monorepo 占位，**真实版本号本轮未取得** → 不写版本号）。

### C. 插画库许可（本轮复核）

11. **unDraw 许可页措辞比 R17 记录的更严**。页首段原文：「If you find unDraw or its illustrations to be in the center of what you are doing (e.g. sell or re-distribute one/some of them, train an ai model, **add them in an app**), then you probably should not proceed.」许可段新增一句：「This extends to automated and non-automated ways to link, embed, scrape, search or download the assets included on the website without our consent.」AI 禁令列举由四类扩到五类，末项为「Any automated processing of the assets for AI/ML model development」。版权行仍为「Copyright 2026 Katerina Limpitsouni」。来源：<https://undraw.co/license>。**[官方文档] 高**
    - **推断**：「加进 app」被点名，意味着**即便只取一张图内联进桌面产品也落在「大概不该继续」的劝阻范围**。这比 R17 记的「可免费商用但禁再分发/禁 AI」更保守，结论从「不用」升级为「不用，且内部流程也不许碰」。
12. **其余插画库本轮仍未取得许可**：Storyset `https://storyset.com/license` → **404**；Streamline `https://www.streamlinehq.com/pages/license` → **429**；Humaaans 首页只有功能文案（「Use it on onboardings, grids, or empty/error/success states」），**无许可段落**；ManyPixels 未取。来源：<https://www.humaaans.com/>（正文）、其余为 HTTP 状态码。**[官方文档] 低（未取得）** → 维持「核实前不得进入产品」。

### D. 封面取色与对比度的规范依据

13. **WCAG 2.2 的「大字号」定义与两档阈值（可用于封面文字）**：术语表 `large scale (text)` = 「with at least **18 point or 14 point bold** or font size that would yield equivalent size for Chinese, Japanese and Korean (CJK) fonts」；SC 1.4.3（AA）：文本与**文字图像**对比度 ≥ **4.5:1**，**大字号文本 ≥ 3:1**；SC 1.4.6（AAA）：≥ 7:1，**大字号 ≥ 4.5:1**。来源：<https://www.w3.org/TR/WCAG22/>（术语表与 1.4.3 / 1.4.6 原文）。**[官方文档] 高**
    - **推断**：封面书名在 480 宽画布上 ≥24px（=18pt）时，WCAG 只要求 3:1；但 **DESIGN §2.2 要求「辅助字、淡页眉页脚、强调字 ≥ 4.5:1」「必要图形 ≥ 3:1」**，封面属于「文字图像」，按项目更严的 **4.5:1** 验收（大字号只是 WCAG 的放宽，不是本项目的放宽）。
14. **OkLCh 色域映射有规范算法，不是自创**。CSS Color Module Level 4 原文：在感知均匀的极坐标空间里「**holding the hue constant, and reducing the chroma until the color falls in gamut**」，可解析求交或迭代，「For performance reasons, iteration is typically performed by **binary search**」；规范列三种实现——**Binary Search Gamut Mapping with Local MINDE**（色差公式 deltaEOK，OkLCh 下 **1 JND = 0.02**）、**EdgeSeeker**、**Ray Trace**——三者都是**相对色度意图**，色域内的颜色**不变**。来源：<https://www.w3.org/TR/css-color-4/>（§14 Gamut Mapping）。**[官方文档] 高**
    - **推断**：封面取色的「降饱和但不改色相」可以直接照抄这套：**固定 L 与 H，二分降 C 直到落入 sRGB**；本项目已有 `hsl_saturation < 0.80` 的硬约束，两者叠加即可（HSL 饱和度是品牌约束，OkLCh chroma 是色域约束）。
15. **本仓已有全部需要的颜色工具，不要新写**：`crates/core/src/theme.rs` 提供 `relative_luminance`（sRGB 分量 `c ≤ 0.04045 → c/12.92`，否则 `((c+0.055)/1.055)^2.4`；`L = 0.2126R+0.7152G+0.0722B`）、`is_dark_hex`（`L < 0.179` 判暗）、`contrast_u32`（未四舍五入）、`hsl_saturation`、`blend_over`、`blend_multiply`、`blend_screen`、`derive_functional_border`（`preferred` 不达标则向 ink 步进 20..=100 直至 ≥3.2:1）。`crates/desktop/src/app/theme_meta.rs::catalog_accent_hex` 已实现「**向 `text` 方向按 8% 步进混合最多 10 步，直到 `contrast_u32(c, paper) ≥ 4.5` 且 `hsl_saturation(c) < 0.80`，仍失败则回落 `accent`**」。`scripts/check-contrast.mjs` 按 WCAG 2.2 相对亮度、阈值 7.0 / 4.5 / 3.0，且**要求每个颜色令牌至少参与一个色对**（覆盖率门禁）。来源：本仓文件（只读）。**[一手源码] 高**
16. **取色 crate 可选**：`kmeans_colors` 最新 `0.7.1`（`updated_at 2025-09-08`），描述「Simple k-means clustering to find dominant colors in images」，关键词含 `lab` / `rgb`，分类 `multimedia::images` / `mathematics` / `graphics`。来源：<https://crates.io/api/v1/crates/kmeans_colors>。**[一手源码] 中**（**许可字段本轮未读到 → 待核实**；且是否需要它取决于是否做「从真实封面取色」，见下）。
    - **推断**：本项目**只有「用户自备封面」才需要取色**，而自备封面按 R17 决策是「原样显示、不改不裁比例」。因此取色算法不是 P0；真要做时用 k-means in Lab/OkLab 并把结果送进第 15 条的守卫即可。

### E. 现有封面资产（本地核实）

17. **九套空间各有一张位图插画 `scene-*.png`**：`theme_meta.rs::scene_asset_for(id)` 返回 `scene.png` / `scene-totoro.png` / `scene-spirited.png` / `scene-howl.png` / `scene-kiki.png` / `scene-lantern.png` / `scene-night.png` / `scene-prism.png`（`forest` 用 `scene.png`，`paper` 无）。来源：`crates/desktop/src/app/theme_meta.rs`（约 122–136 行）。**[一手源码] 高（存在性）**
    - **缺口**：这 8 张位图的**来源、作者、许可、生成方式在仓库里未见登记**（R17 的 P0-4「第三方视觉资产登记」至今没有落地证据）。**待核实**——这直接关系到仓库 `license = "MIT"` 的声明是否成立。
18. **封面兜底与工艺的现状**（`docs/lanes/shell.md` + `theme_meta.rs`，本轮复核）：`theme_cover_palette()` 为九套空间各硬编码 4 个 hex，自定义主题走 `blend_over(accent,0.72,bg)` / `blend_over(muted,0.68,paper)` / `blend_over(text,0.52,accent)` / `blend_over(accent,0.55,text)` 派生；`spine_shadow_color()` 暗色用 `blend_over(background, 0.78, 0x0a0d12)`、亮色用 `text`，不透明度 0.34 / 0.24；`cover_craft()` 外层 `rounded(px(6.))` + 装订侧 3px `text@4%` + 右下 14×14 暖晕 `≤4%`（锚点 `COVER_WARM_ANCHOR = 0xd8a65a`）；`cover_materials(theme_reduced_motion, system_reduced_motion, eink)` 一条判断控制全部材质。**[一手源码] 高**

## 可直接落地的规格

### 1. 封面生成规格 v2

#### 1.1 管线（零新增依赖）

```text
模板 SVG（自写字符串，占位符 = 令牌 + 文本）
   └─ usvg::Tree::from_str(&svg, &usvg::Options{ fontdb, .. })     // resvg 0.46+ / usvg 0.46+
        └─ resvg::render(&tree, tiny_skia::Transform::from_scale(s,s), &mut pixmap)
             └─ pixmap.encode_png()  →  image::load_from_memory → 写盘
                  └─ <store root>/covers/<book_id>-<theme_id>-<style>-<size>.png
```

| 项 | 规格 | 依据 |
|---|---|---|
| 依赖 | **不新增**：`resvg` / `usvg` / `tiny-skia` 已在树里（经 `gpui-pre`）；`image` 0.25 已带 `png` feature | 关键发现 1、2；`crates/desktop/Cargo.toml` |
| 若需显式声明 | `resvg = { version = "0.46", default-features = false, features = ["text","system-fonts","memmap-fonts","raster-images"] }`，**版本必须与 gpui-pre 的 `^0.46.0` 兼容**，避免树里出现两份 resvg | 关键发现 1；新依赖按 AGENTS §6.2「单独立项」 |
| 字体 | 用 `fontdb` **显式加载** `assets/fonts/` 的霞鹜文楷 Lite v1.530 + Newsreader 16pt Regular/Medium（DESIGN §2.3 v2.5 已内嵌）；**禁止回落系统字体**（resvg 无原生文本渲染） | 关键发现 3 |
| 尺寸档 | 缩略 `96×134`（= 38×52 / 40×56 的 2×）、中 `240×336`、导出 `960×1344`；比例 **0.714**（A6 = 0.709，现有 40×56 = 0.714） | R17 已核的 A6 比例；本轮固定为三档 |
| 缓存键 | `book_id + theme_id + style + size`；换主题即失效重算；生成失败**回落现有「色块 + 首字」兜底**并写一条可读错误 | — |
| 触发 | 只在书目首次渲染 / 换主题 / 手动换风格时生成一次；**绝不逐帧**；后台线程生成，UI 不阻塞 | DESIGN §6.3 静止态 0 FPS |
| 确定性 | 同一输入必须产出**逐像素相同**的 PNG（resvg 承诺跨平台一致）；禁止在 SVG 里用随机数，纹理 `seed` 固定 | 关键发现 3 |
| 原生面合规 | 产物是 **PNG 图像**，用 `img()` 贴图 → 属于 DESIGN §1.1 允许的「图像」；**不要**在原生面引入 SVG DOM / CSS / Shader | DESIGN §1.1、§4.1 |

#### 1.2 配色算法（令牌进，合格色出）

```text
slot   = hash(book.id) % 4                 // 稳定，不随列表顺序变化（替换现有 i % 4）
style  = (hash(book.id) / 4) % 4           // 风格也由 ID 决定
base   = theme_cover_palette()[slot]       // 只有这 4 个色 + paper/text/muted/accent 可用
ink    = guard(paper, base)                // 书名色：见下
rule   = blend_over(text, 0.12, base)      // 结构线：text 的 12% 不透明度 1px（§2.2 同口径）
```

**对比度守卫 `guard(fg, bg)`（照抄 `catalog_accent_hex` 的形状）**

```rust
fn guard(preferred: u32, bg: u32, fallback_ink: u32, fallback_accent: u32) -> u32 {
    let ok = |c: u32| contrast_u32(c, bg) >= 4.5 && hsl_saturation(c) < 0.80;
    if ok(preferred) { return preferred; }
    for step in 1..=10 {                       // 8% 步进，最多 10 步
        let a = step as f32 * 0.08;
        let c = blend_over(fallback_ink, a, preferred);
        if ok(c) { return c; }
    }
    fallback_accent                           // 仍失败 → 回落主题 accent，并由门禁报错
}
```

| 判据 | 阈值 | 依据 |
|---|---|---|
| 书名 / 作者对底色 | **≥ 4.5:1**（书名 ≥24px 时 WCAG 只要求 3:1，按 DESIGN 取严） | 关键发现 13；DESIGN §2.2 |
| 必要图形（书脊线、题签边框、印章） | **≥ 3:1** | DESIGN §2.2；`quotecard.rs::GRAPHIC_CONTRAST_MIN = 3.0` |
| HSL 饱和度 | **< 0.80**（`hsl_saturation`） | DESIGN §2.2 |
| 色域 | OkLCh 固定 L/H、二分降 C 至 sRGB 内，JND 阈值 **0.02** | 关键发现 14 |
| 硬禁止 | 纯黑底、霓虹、发光投影、渐变堆叠、第二个强调色 | DESIGN §2.2、AGENTS §1 |

#### 1.3 四个风格（在 38×52 缩略尺寸下仍可辨认；R17 的 10 风格收敛到 4）

画布一律 `480×672`（导出档 ×2）。所有风格**禁止**复刻具体出版品牌的徽标、版式比例、系列色编码与字体（R17 已逐条写明，本轮沿用）。

| # | 风格 | 几何（@480×672） | 配色 | 排印 |
|---|---|---|---|---|
| **S1 横带** | 上带 `y 0–148`（22%）、中带 `148–524`（56%）、下带 `524–672`（22%）；中带留白；上带右对齐一枚 **直径 6px** 圆点作系列标记（**不是徽标**） | 上下带 = `base`；中带 = `paper`；圆点 = `paper@60%` | 书名居中于中带，`28px`、行高 1.25、最多 3 行、超出截断为「……」；作者 `14px` 置于上带左内边距 32px |
| **S2 竖栅格** | 左栏 `x 0–86`（18%）实底；中栏 `86–394`（64%）书名块；右栏 `394–480`（18%）；书名块左内边距 38px | 左栏 = `base`；中栏 = `paper`；右栏 = `muted@16%` | 书名左对齐、贴中栏上 1/3；作者 `14px` 贴中栏下缘；最多 3 行 |
| **S3 满版单色 + 双细线** | 整幅 `base`；`y=80`（12%）与 `y=605`（90%）各一条 **2px** 水平细线 | 底 = `base`；线 = `paper@40%` | 书名居中偏上，字号占画布宽 62%（`≈ 40px`），最多 2 行；作者 `14px` 置于底线之上 16px |
| **S4 线装书衣 + 题签** | 满版书衣；右侧题签 `x 356–424`（14% 宽）、`y 54–618`（上下各留 8%）；书脊侧距左边缘 **48px（=1cm @480 宽对应 A6 105mm 的 0.1）** 处画 **4 个直径 6px** 圆点作「四眼」 | 书衣 = `base`；题签 = `paper` + 1px `text@22%` 边框；四眼 = `paper@50%` | 题签内**竖排**书名，字距 1.0em，每列 ≤6 字；作者 `12px` 置于题签下端 |

**共同排印纪律**：只用两套字体角色（§2.3）；封面不写编号、不写系列徽标、不做装饰性双语眉题、不写任何热度/排名；封面文字若与书名行重复出现，则封面**纯装饰**（不进无障碍树）。

#### 1.4 书脊、压纹与纸感（静态）

| 层 | 规格 | 状态 |
|---|---|---|
| 书脊压暗带 | 左侧 `5px`，`spine_shadow_color()`（亮 `text@24%` / 暗 `blend_over(bg,0.78,0x0a0d12)@34%`）+ `1px` 高光缝（`spine_highlight_color`） | **已存在**；DESIGN §2.2 v2.5 记为「书脊是封面图形、阴影是纸面材质」，本轮维持，**是否受 ≤4% 约束仍待裁决** |
| 压纹（deboss） | 一对相邻线：`1px paper@10%` 高光 + `1px text@8%` 暗线，间距 `1px`，沿题签边框或横带下缘；**静态、无动画** | 新增；总强度 ≤ 4% 量级 |
| 纸感 | 一张 `256×256` 可平铺噪点（SVG `feTurbulence type="fractalNoise" baseFrequency="0.85" numOctaves="3" seed="7" stitchTiles="stitch"` + `feColorMatrix`），`multiply` 混合，**不透明度 ≤ 0.03（暗色 ≤ 0.022）**；**只在生成 PNG 时跑一次** | R17 已给 CSS 参数；本轮改为「resvg 离线生成 → PNG 平铺」，原生面不跑滤镜 |
| 外侧暖晕 | 右下 `14×14` `linear-gradient(315°, 0xd8a65a@4% → 0%)` | 已存在（`cover_craft`）；锚点不随主题，DESIGN §2.2 v2.5 已登记为例外 |
| 去材质 | `cover_materials()` 为假（主题减动 / 系统减动 / `GLOW_EINK=1`）时**不生成**压纹与纸感层 | 已存在；本轮把新层挂到同一条判断上 |

### 2. 图标系统选型与统一方案

#### 2.1 选型结论（与 R17 的差异已标注）

| 库 | 许可（一手核对） | 画布 / 线宽 | 本轮结论 |
|---|---|---|---|
| **Lucide** | ISC（含 Feather MIT 派生清单，R17 已核） | 24×24 / **2px 居中、圆头圆角** | **主系统，保持不变**；桌面由 `gpui-kit` 提供 |
| Iconoir | MIT（R17 已核） | 24×24 / **1.5px**（本轮核实） | 不引入（与 Lucide 差一档线宽） |
| Heroicons | MIT（R17 已核） | 24 outline = 1.5px | 不引入（同上） |
| Tabler | MIT（R17 已核） | 24×24 / 2px | 备用；不引入（避免两套 2px 语义） |
| Phosphor | MIT（R17 已核） | 16×16 起稿、256 网格填充路径 | 不引入；只借鉴「≤16px 要更少细节」 |
| **Fluent UI System Icons** | **MIT**（本轮核） | 24×24 / **填充路径、`fill="#212121"` 硬编码** | **不采用**（无线宽概念、需改色、含 ltr/rtl 变体） |
| Material Symbols / MDI | Apache-2.0 / 条款自相矛盾（R17 已核） | — | 不采用 |
| SF Symbols | 无一手条款（R17 未取得） | — | 不采用 |
| RemixIcon | Remix Icon License v1.0（2026-01，R17 已核） | — | **禁止新采用** |

#### 2.2 统一方案（一句话：**全站一个线宽 2px，不做光学档**）

> **与 R17 的分歧（如实记录）**：R17 建议「渲染 ≤16px 时改用 1.5px 光学档」。本轮依据 Lucide 官方规范第 3 条「不得混用线宽」+ 桌面 Lucide 资产固定 2px + Web 侧与桌面侧必须是同一枚图标，**改为只保留 2px 一档**，靠「渲染尺寸 16px + 细节更少」保证小尺寸清晰。**这是本报告的推断，需主会话裁决。**

| 项 | 规格 | 现状（沿用 R17 核实，本轮未复核） |
|---|---|---|
| 画布 | `viewBox="0 0 24 24"`，≥1px 安全区 | 一致 |
| 描边 | `stroke-width="2"`、`stroke-linecap="round"`、`stroke-linejoin="round"`、居中 | Web 侧手写 SVG 为 `1.8`（`web/src/index.html`） |
| 渲染尺寸 | 桌面 `Icon::new(...).size(px(16.))`；Web `.pill-action svg{width:16px;height:16px}` | 桌面 14–16px、Web 14px |
| 圆角 | 90° 角：形状 ≥8px 用 **2px**；<8px 用 **1px**；对角线直角相交用 **2.41px**；多线交汇处保持尖角 | 自绘图标尚无规范 |
| 间距 | 元素间 ≥2px；判定法：塞一个 2px 宽的圆不重叠 | — |
| 颜色 | `currentColor`；颜色不作唯一提示；强制颜色下用系统色 | 一致 |
| 命中区 | 桌面 ≥32×32、触控 ≥44×44（DESIGN §2.3 v2.5 已裁决） | 一致 |
| 动画 | 默认无；仅状态变化 ≤140ms `transform/opacity`，减动下完全静止 | 一致 |

**必须自绘的图标（不属任何图标库）**：四色墨痕形状（琥珀＝圆/胶囊、苔藓＝方、干玫＝三角、暮蓝＝菱形，DESIGN §2.2 v2.5）、纸签、印章、书脊、票根、窗景原语。全部按上表几何绘制。

**建议新增的门禁（`scripts/check-icons.mjs`，不进首屏、不改运行时）**：

```js
// 对 web/src/**/*.html 与 *.css 内联 SVG 断言：
//   viewBox === "0 0 24 24"      | stroke-width === "2"
//   stroke-linecap === "round"    | stroke-linejoin === "round"（开放路径必须）
//   无 fill（除 .hl-dot[data-color] 这类形状标记）
// 退出码非 0 视为未通过；豁免须登记在 docs/ 下并写删除条件。
```

#### 2.3 Rust 侧如何渲染 SVG（三种路径，按合规性排序）

| 路径 | 做法 | 合规性 | 备注 |
|---|---|---|---|
| **A（推荐）** | 自写 SVG → `usvg`/`resvg` → PNG → `img()` | 明确属于 DESIGN §1.1 允许的「图像」 | 零新增依赖；产物可缓存、可回归 |
| B | `gpui::svg()` / `Svg` 元素（若 0.3.11 已有） | **需裁决**：SVG 元素在原生面是否算「图像」而非「HTML/CSS」 | 关键发现 5 的 API 属于**最新版 `gpui`**，0.3.11 是否有**待核实**；`SMOOTH_SVG_SCALE_FACTOR` 的 2× 超采样意味着每枚图标按 2× 光栅化 |
| C | GPUI `canvas` + `paint_quad` / `Path`（沿用 `online_window_scene` 模式） | 明确合规（现成先例） | 适合纯色块几何插画；文字仍走 GPUI 文本 |

### 3. 空状态插画 6 例（文字规格，全部自绘）

**共享词汇（三件套，禁止吉祥物 / 宠物 / emoji / 徽章 / 胶囊 / 统计条 / 庆祝动效）**

- 画布 `96×64`（3:2），逻辑尺寸可等比放大到 `144×96`；线宽 **2px @96 宽**（= 画布宽的 2.08%）；圆角 **6px**（§2.2 纸面圆角 6–8px）；元素 ≤ 3 个，元素间距 ≥2px（Lucide 规则）。
- 只用三色：`paper`（底）、`text@60%`（线与物件）、`accent@40%`（**最多一个点**，且该点不得承担语义）。结构线一律 `text` 的 12% 不透明度 1px。
- 物件只允许：一张纸片、一条 1px 结构线、一个由 2px 圆头描边构成的物件（书签 / 放大镜 / 空抽屉 / 合上的书 / 断开的线 / 一枚印章轮廓）。**不得出现人物、动物、表情、星星、火焰、心形。**
- 无障碍：插画 `aria-hidden`、不进 Tab 序、不进无障碍树；语义全部由文案承担。
- 动效：**无**；仅在空态出现时 ≤140ms 淡入（`--ease-out`），减动时立即呈现。静止态 0 FPS。
- 去材质：与 `cover_materials()` 同一条判断（主题减动 / 系统减动 / `GLOW_EINK=1`）为假时，不画纸感与暖晕，只留线稿。
- 文案：只显示当前语言，≤65ch，句末不加感叹号，不做装饰性双语眉题。

| # | 空态（DESIGN 依据） | 图形（几何描述） | 文案（ZH / EN） | 动作 | 备注 |
|---|---|---|---|---|---|
| **E1** | 书房 · 找书筛空（§3.1「筛空可一键重置」） | 一张 `56×40` 圆角 6px 纸片（`paper` 底 + 1px `text@12%` 边），纸上画三道 2px 短横线（长度 36/28/20px，间距 8px）；纸片右上角一枚 `accent@40%` 直径 4px 圆点 | 「没有符合条件的书。换个筛选条件试试。」/「No books match these filters. Try another filter.」 | 一个文字动作「重置筛选 / Reset filters」（沿用既有入口，不新增控件） | 插画不计入首屏预算的「操作项」，但**不得**因此新增常驻元素 |
| **E2** | 书海 · 结果空态（§3.4.5「空态原位替换结果区」） | 一枚 2px 圆头描边的放大镜（外圆直径 24px、手柄长 14px、45°），镜内空白；下方一条 1px `text@12%` 横线（宽 64px） | 「这一带没有找到书。换个来源，或者直接导入。」/「Nothing found here. Try another source, or import a book.」 | 既有「重置」+ 书源 / 导入指引 + **一行可复制的 OPDS 纯文本地址**（纯文本，非链接） | 保持 §3.4.5「不新增页面、不弹窗、不给容器加 `role="status"`」 |
| **E3** | 书海 · 错态（§3.4.5「错态原位给中文原因 + 重试」） | 一条 2px 圆头描边的**断开**横线：左段 28px、右段 20px，中间缺口 12px，缺口两侧各一枚 2px 短竖线（高 6px）；**不用红色**、不用叉号 | 「没能连上这个来源。稍后再试一次。」/「Couldn't reach this source. Try again in a moment.」 | 既有「重试」；失败行 `role="alert"` | 颜色不作唯一提示；错态不使用 `danger` 色块做图形 |
| **E4** | 手账 · 空时间线（§3.3「空历史留写作入口」） | 左侧一张 `34×46` 竖纸片（`paper` 底 + 1px `text@12%` 边），右侧三道 2px 短横线（长度 30/22/14px）；纸片右下角一枚 `accent@40%` 直径 4px 圆点 | 「这里还空着。写一句今天想留下的。」/「Nothing here yet. Write a line you want to keep today.」 | 聚焦既有书写区（**不新增按钮**） | 锁态下不渲染任何内容（§5），插画同样不渲染 |
| **E5** | 手账 · 搜索无结果（§3.3「搜索无结果原位重置」） | 一张 `44×32` 圆角 6px 纸片，纸上画一个 2px 圆头描边的空抽屉（矩形 24×12px + 上沿 2px 横线）；**不用问号** | 「没有找到匹配的记录。」/「No matching entries.」 | 既有「重置」原位动作 | 与 E1 视觉同族（同为「纸 + 物件」），但物件不同以便区分 |
| **E6** | 书页 · 加载失败（§3.2「失败提供重试、返回和读屏警报」） | 一本合上的书：2px 圆头描边的矩形 30×38px + 左侧 2px 书脊竖线 + 封面上一条 1px `text@12%` 斜线（表示未打开）；**不用警告三角** | 「这一页没能打开。可以重试，或者回到上一处。」/「This page didn't open. Retry, or go back to where you were.」 | 既有「重试」「返回」；`role="alert"` + `aria-live="assertive"` | 加载骨架仍按 §3.2「同色静态骨架原位替换正文」，插画只在失败态出现 |

**落地方式**：6 张全部按 1.4/2.3 的路径 A 生成 PNG（`192×128` = 2× 画布）并缓存；或按路径 C 用 GPUI quad 画（更适合纯几何）。**不要**把 6 张图打进一个「插画包」文件——按状态各自内联/引用，避免与 §1.1「原生面只用排版、线、静态填色和图像」的最小面冲突。

### 4. 纹理、印章与票根（补充，不重复 R17）

| 资产 | 规格 | 依据 / 现状 |
|---|---|---|
| 纸纹 | 单一 `256×256` 可平铺 SVG（`feTurbulence` + `stitchTiles="stitch"` + 固定 `seed`），由 resvg **离线**生成 PNG；Web 用 data-URI 背景、`multiply` ≤3%（暗色 `screen` ≤2.2%）、用 `mask-image` 挖空正文列；原生用 `img()` 铺在 backdrop 与 paper 之间 | R17 已给参数；本轮补「resvg 离线生成」这一步，使原生与 Web 同源 |
| 印章 | 沿用 `quotecard.rs` 常量：`TICKET_SEAL_SIZE = 102`、`TICKET_SEAL_ALPHA = 0.92`、`GRAPHIC_CONTRAST_MIN = 3.0`；印章是**必要图形** ≥3:1；**不写编号 / 日期 / 面值**（§4.4） | 沿用 R17 核实结果 |
| 邮戳 | §4.4 已规定「邮戳不写日期、编号、面值，地址线为空」→ 图形只留「圆环 + 两条波纹线」；波纹线用 2px 圆头描边、波长 12px、振幅 3px | DESIGN §4.4 |
| 票根齿孔 | 用 SVG `<mask>` 打圆孔（半径 4px、间距 12px、距边 6px），由 resvg 一次栅格化；**原生面不用 CSS 渐变做齿孔** | 关键发现 1 |
| 纹理总开关 | 与 `cover_materials()` 同一条判断；`GLOW_EINK=1` 时纸纹、压纹、暖晕全部不生成 | DESIGN §2.2 v2.5；`docs/lanes/shell.md` |

## 落地候选 Top 5

| # | 名称 | 一句话 | 落在哪个文件 / 页面 | 成本 | 风险 | 是否需要修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | **封面生成管线 v2（SVG→resvg→PNG 缓存）+ 四风格** | 无封面书不再只是「色块 + 首字」，而是按 ID 稳定生成 S1–S4 四种排版封面 | 新增 `crates/desktop/src/app/cover_gen.rs`；`crates/desktop/src/app/shelf.rs`（替换 `cover_colors[i % 4]`）；`theme_meta.rs::theme_cover_palette` 只读不改 | 中 | 字体加载（resvg 无原生文本渲染）、生成耗时、`resvg` 显式声明可能与 `gpui-pre` 的 `^0.46` 撞版本；缓存目录进 store root 需与备份/迁移口径一致 | **需要**：§2.2（封面工艺：新增「程序化封面」小节 + 明确书脊压暗带是否受 ≤4% 约束）、§8 第 05 项（「更换封面」扩展为可选「更换风格」，仍不新增首屏项） | 高（依赖、许可、算法、规范全部一手核实） |
| 2 | **图标线宽收敛到单一 2px + lint 门禁** | 把 Web 侧 `1.8` 改 `2`、14px 改 16px，并加一条可执行 lint 防止回退 | `web/src/index.html`、`web/src/reader.css`、新增 `scripts/check-icons.mjs`（需登记进 §6 门禁表） | 小 | 与 R17 的「1.5px 光学档」建议冲突，需裁决；`gpui-kit` 图标资产是否 100% 为 Lucide 仍未核实 | **需要**：§2.3（补「图标几何」一条：24 画布 / 2px / 圆头 / 圆角分档 / 间距 ≥2px / 单一档） | 高（Lucide 官方 14 条 + Iconoir/Fluent 一手 SVG） |
| 3 | **自绘视觉原语规范（墨点四形 / 纸签 / 印章 / 书脊 / 票根 / 窗景）** | 把 Lucide 的圆角分档与间距判定法写成项目内的自绘规范，替代「凭感觉画」 | `DESIGN.md` §2.3 附录或 `docs/` 新规范文件；实现侧 `shelf.rs` / `quotecard.rs` | 小 | 规范与现有 `quotecard.rs` 版式常量可能冲突（需逐条比对） | **需要**：§2.3 附录（新增，不改既有条文） | 高 |
| 4 | **空状态插画 6 例（全部自绘）** | 给筛空 / 书海空态 / 书海错态 / 手账空时间线 / 手账搜索无结果 / 书页加载失败各配一张「纸 + 线 + 物件」插画 | 书房（`shelf.rs`）、书海（在线页）、手账（`mood_journal.rs`）、书页失败态（原生壳 + 正文 WebView 各自一处） | 中 | 首屏预算（插画不是操作项，但需确认不新增常驻元素）；风格一致性；原生面必须走 PNG 或 quad，不得用 HTML/CSS | **需要**：§3.1（筛空）、§3.3（空时间线 / 搜索无结果）、§3.4.5（空态 / 错态）、§3.2（加载失败）各补一句「配图」与「插画 `aria-hidden`、不承担语义」 | 中（规格为设计推断；DESIGN 依据充分，但无外部一手「空状态插画规范」可引——Carbon / Atlassian / Polaris 页面本轮 404 或 JS 渲染） |
| 5 | **静态纸纹 / 压纹 / 票根齿孔的「一次生成」管线** | 用 resvg 在启动或首次需要时把 SVG 纹理栅格化为 PNG，Web 与原生同源，静止 0 FPS | `web/src/reader.css`（Web 侧 data-URI）+ 原生 `img()` 平铺；`quotecard.rs`（齿孔与印章） | 小–中 | `mask-image` 在 WebView2 的重排成本未实测；3% / 2.2% 不透明度在九套空间下的实际观感未实测；`feTurbulence` 在 resvg 的逐用例通过率未逐格核对 | **需要**：§6.3（纸纹「全部静态」已承诺，本条是实现口径）、§2.2（纹理强度 ≤4% 与去材质开关） | 中（参数来自 R17 + 规范；渲染性能与观感未实测） |

## 与现有实现的差距

| # | 现状（路径 / 行号） | 规范 / 依据 | 差距 | 建议 |
|---|---|---|---|---|
| 1 | 封面兜底只有「色块 + 书名首字」一种样式，颜色按列表序号取（`crates/desktop/src/app/shelf.rs`，`cover_colors[i % 4]` / `cover_colors[orig_idx % 4]`；**沿用 R17 核实，本轮未复核**） | 本报告 §1.3 四风格；slot/style 由 ID 哈希决定 | 同一本书在搜索 / 筛选 / 删除后会换色；且只有一种版式 | 落地候选 1 |
| 2 | `theme_cover_palette()` 为九套空间硬编码 4 个 hex，自定义主题走 `blend_over` 派生（`crates/desktop/src/app/theme_meta.rs`，约 185–212 行，本轮 read 估算） | DESIGN §2.2「组件禁止硬编码单主题色」；本报告 §1.2 | 官方九套属设计资产（可接受），但**没有与风格绑定**，也没有对比度守卫 | 保留色表，新增「风格 × 色位」绘制层 + `guard()` |
| 3 | `catalog_accent_hex()` 已实现「8% 步进 ×10、判据 `contrast ≥ 4.5` 且 `hsl_saturation < 0.80`、失败回落 accent」（`theme_meta.rs`，约 90–110 行，本轮 read 估算） | 本报告 §1.2 `guard()` | **算法已存在但只用于公版馆卡片强调色**，封面未复用 | 抽出共用函数，封面与公版馆同源 |
| 4 | 书脊压暗带不透明度 0.34 / 0.24（`theme_meta.rs::spine_shadow_color`，约 214 行起） | DESIGN §2.2 v2.5「装订侧阴影与外侧暖晕各 ≤ 4%」，并注明「书脊是封面图形、阴影是纸面材质，本轮未改」 | **同一条规则下存在两个强度口径**（4% vs 34%），尚未裁决 | 由主会话裁决：若判为材质则降到 ≤4%，若判为图形则保留并写清 |
| 5 | 暗色书脊色用 `blend_over(background, 0.78, 0x0a0d12)`——含一个硬编码近黑常量（`theme_meta.rs::spine_shadow_color`） | DESIGN §2.2「禁止纯黑底」（电台点云画布除外） | `0x0a0d12` 不是纯黑但仍是**与主题无关的固定深色**；AGENTS §1.2 只给 `0xd8a65a` 开了例外 | 改为由 `text`/`background` 派生，或登记为第二个例外 |
| 6 | Web 侧图标为手写内联 SVG，`stroke-width="1.8"`、14px（`web/src/index.html`、`web/src/reader.css` 的 `.pill-action svg`；**沿用 R17 核实，本轮未复核**） | Lucide 官方 2px 且「不得混用线宽」；本报告 §2.2 | 三套线宽并存（2 / 1.8 / 1.5 惯例） | 落地候选 2 |
| 7 | 桌面图标由 `gpui-kit::assets::IconName` 提供（`shelf.rs` / `themes_view.rs`，14–16px） | Lucide 官方；`gpui-kit 0.9.0` 的 `gpui-kit-assets` 为**可选依赖** | **未核实**：`gpui-kit` 默认 features 是否启用 `gpui-kit-assets`；`IconName` 是否 100% 来自 Lucide（R17 已标待核实，本轮仍无法核实——无 `gpui-kit` 源码访问） | 集成阶段读 `~/.cargo/registry/src/*/gpui-kit-0.9.0/Cargo.toml` 确认 |
| 8 | 九套空间各有一张位图 `scene-*.png`（`theme_meta.rs::scene_asset_for`，约 122–136 行） | 仓库 `license = "MIT"`；R17 P0-4「第三方视觉资产登记」 | **8 张位图的来源 / 作者 / 许可 / 生成方式未见登记**（本轮无法列目录核实） | 补资产登记；未登记前不得对外声称「全部视觉资产自有」 |
| 9 | 阅读面材质只有 `#paper-vignette` 与 `#ambient-light`，**无纸纹**（`web/src/reader.css`；**沿用 R17 核实，本轮未复核**） | DESIGN §6.3「加载骨架、**纸纹**、灯光、播放状态图标全部静态」 | **规格承诺了纸纹，实现没有** | 落地候选 5 |
| 10 | 票根 / 书摘卡版式已达标（`crates/desktop/src/quotecard.rs`：`TICKET_SEAL_SIZE = 102`、`TICKET_SEAL_ALPHA = 0.92`、`GRAPHIC_CONTRAST_MIN = 3.0`、安全边距与禁则处理；**沿用 R17 核实**） | 本报告 §4 | 已达标；印章与题词的排版纪律可直接作为封面字体的参照 | 无需改 |
| 11 | `Cargo.toml` 未显式声明 `resvg` / `usvg`（`crates/desktop/Cargo.toml`） | 关键发现 1、2 | 依赖已在树里但**不可直接 `use`**（未声明即不可用） | 若走路径 A，需显式加依赖并锁 `^0.46`；按 AGENTS §6.2「需要新依赖时单独立项」 |
| 12 | `gpui-pre` 锁 `=0.3.11`（2026-11-02），最新 `0.3.16`（2026-12-07） | 关键发现 5 | 落后 5 个补丁版本；新版 API（`ParsedSvg` / `SvgTextFont` / `SvgSize`）不可假定可用 | 升级属独立立项（`gpui-kit =0.9.0` 也钉死 `=0.3.11`，需同步） |

## 矛盾与缺口

**矛盾 / 分歧（如实记录，不自行裁决）**

1. **线宽：R17 的「1.5px 光学档」vs 本轮的「单一 2px」**。R17 依据 Phosphor 的 16px 起稿逻辑建议 ≤16px 渲染用 1.5px；本轮依据 Lucide 官方「不得混用线宽」+ 桌面资产固定 2px + 两端必须是同一枚图标，建议只留 2px 并把渲染尺寸提到 16px。**两者不能同时成立**，需主会话裁决。
2. **unDraw 的「可免费商用」vs「加进 app 大概不该继续」**。R17 记录的是「可免费商用 + 禁再分发 + 禁 AI」；本轮抓到的页首措辞把「add them in an app」列入劝阻示例。**以本轮原文为准（更严）**；但页首段是劝阻性表述（"you probably should not proceed"），正式授权仍在下一段——**法律效力边界本轮未核实**。
3. **DESIGN §2.2 的「阴影 ≤ 4%」vs 兜底封面书脊压暗带 24% / 34%**。DESIGN v2.5 已把它记为「书脊是封面图形、阴影是纸面材质，本轮未改」，但**同一节里两个强度口径并存**，验收时容易打架。
4. **`0xd8a65a` 是唯一登记的固定色例外 vs `spine_shadow_color` 里的 `0x0a0d12`**。后者同样是与主题无关的固定深色，却未登记为例外。
5. **「高级感要材质」vs「正文不叠纹理」**：本报告沿用 R17 的 `mask-image` 挖空方案，但**该方案在 WebView2 的重排成本未实测**。
6. **仓库 MIT 声明 vs 未登记的 `scene-*.png`**：若这些位图来自第三方，仓库许可声明不成立。**必须先核实**。

**缺口 / 未核实（本轮无法取得）**

- **检索工具全程不可用**：`web_search`（Exa 429 / Tavily 无 key）、`source_check`（无 provider）。所有结论均为直接抓取，**无第三方交叉验证**。
- **Apple Books / Kindle / Calibre / Zotero / StoryGraph / Literal / 微信读书的生成封面做法：全部未核实**（本报告因此不写任何相关结论）。
- **设计系统的空状态插画规范：未取得**。`carbondesignsystem.com/patterns/empty-state-pattern/` 与 `/patterns/empty-state/` 均 404；`atlassian.design/components/empty-state/` 与 `polaris.shopify.com/patterns/empty-state` 为 JS 渲染或已改版；`m2.material.io/design/communication/empty-states.html` 为 JS 渲染。→ §3 的 6 例规格是**本报告的设计推断**，非引用外部规范。已取得的唯一一手参考是 Ant Design `Empty` 组件（v6.7.4）：`PRESENTED_IMAGE_SIMPLE` / `PRESENTED_IMAGE_DEFAULT` 两档内置图、`opacityImage` 令牌（默认 1）、`colorTextDescription` 默认 `rgba(0,0,0,0.45)`、「When To Use：无数据时给出友好提示 / 在全新场景下引导用户创建」——风格与本项目不符，仅作「空态三要素 = 图 + 描述 + 动作」的结构佐证。
- `Cargo.lock` 中 `resvg` / `usvg` / `tiny-skia` 的**实际锁定版本**未核对（无法在 11k 行 lock 文件中定位）。
- `gpui-pre 0.3.11` 是否导出 `svg()` / `Svg` / `ParsedSvg` / `SvgTextFont` / `SvgSize`：**未核实**（`docs.rs/gpui-pre/...` 404；Zed 仓库内路径已迁移到 `zed-industries/gpui`，旧路径 404）。
- `gpui-kit 0.9.0` 默认 features 是否启用可选的 `gpui-kit-assets`；`IconName` 是否 100% 来自 Lucide：**未核实**。
- `kmeans_colors 0.7.1` 的许可字段：**未读到 → 待核实**。
- Lucide Lab 的内容与许可：**待核实**（`lucide.dev/guide/lab` 404，仅从根 `package.json` 的 `checkLabIcons` 脚本推断其存在）。
- Lucide 的真实版本号与图标总数：**未取得**（`packages/lucide/package.json` 的 `version` 为占位 `0.0.1`；本报告不写版本号，沿用 R17 的「2000+」）。
- Storyset（404）、Streamline（429）、ManyPixels、Humaaans（页面无许可段落）许可：**仍未取得**，维持禁用。
- resvg 测试套件中 `feTurbulence` 各用例的**逐格通过率**未核对（只确认该行与 `stitchTiles=stitch` 用例存在）。
- **未实测**：纸纹 3% / 2.2% 在九套空间下的观感与对比度；`mask-image` 在 WebView2 的重排成本；四个封面风格在 38×52 下的可辨认度；resvg 生成 480×672 封面的耗时；`feTurbulence` 经 resvg 栅格化的实际输出。
- **未复核**（沿用 R17 结论，本轮未重新读代码）：`web/src/index.html` 的 `stroke-width="1.8"`、`web/src/reader.css` 的 `.pill-action svg{14px}`、`shelf.rs` 的 `cover_colors[i % 4]`、`web/src/reader.css` 无纸纹。

## 来源清单

**保留（一手 / 权威，已逐个抓取并回读）**

- <https://crates.io/api/v1/crates/gpui-pre/0.3.11/dependencies> — resvg `^0.46.0` / usvg `^0.46.0` 非可选依赖（决策关键）。
- <https://crates.io/api/v1/crates/gpui-kit/0.9.0/dependencies> — `gpui-pre =0.3.11`、`gpui-kit-assets` 为可选。
- <https://crates.io/api/v1/crates/resvg/0.44.0> / <https://crates.io/api/v1/crates/resvg/0.45.0> / <https://crates.io/api/v1/crates/resvg/0.46.0> / <https://crates.io/api/v1/crates/resvg> — 许可 MPL-2.0 → Apache-2.0 OR MIT 的版本分界与发布日期；最新 0.51.0（2026-12-07）。
- <https://raw.githubusercontent.com/linebender/resvg/main/README.md> — 静态子集 / 无动画 / 无原生文本渲染 / 逐像素可复现 / 双许可。
- <https://linebender.org/resvg-test-suite/svg-support-table.html> — `feTurbulence` 行与 `stitchTiles=stitch` 用例存在。
- <https://docs.rs/gpui/latest/gpui/> — `svg()` / `Svg` / `ParsedSvg` / `SvgRenderer` / `RenderSvgParams` / `SvgSize` / `SvgTextFont` / `SMOOTH_SVG_SCALE_FACTOR` / `HeadlessAtlas` / `Path`·`PathBuilder`·`PaintedPath`；GPUI Apache-2.0。
- <https://gpui.rs> — GPUI 独立文档站（`zed-industries/gpui`）。
- <https://crates.io/api/v1/crates/gpui-pre> — 描述「gpui-pre snapshot of zed@f816e1f」；0.3.11 发布 2026-11-02，最新 0.3.16（2026-12-07）。
- <https://lucide.dev/guide/design/icon-design-guide> — 14 条规范，含圆角分档（2 / 1 / 2.41px）、间距判定法、像素网格、不得混用线宽。
- <https://lucide.dev/guide/lab>（404 页）— 自定义器脚本：`icon-stroke-width` 夹到 0.5–3、`icon-size` 16–256、`non-scaling-stroke`。
- <https://raw.githubusercontent.com/lucide-icons/lucide/main/package.json> — `checkLabIcons` 脚本、pnpm 12.23.0 / node ≥24.11.1。
- <https://raw.githubusercontent.com/lucide-icons/lucide/main/packages/lucide/package.json> — `license: "ISC"`（版本号为占位）。
- <https://raw.githubusercontent.com/microsoft/fluentui-system-icons/main/LICENSE> — MIT，Copyright (c) 2020 Microsoft Corporation。
- <https://raw.githubusercontent.com/microsoft/fluentui-system-icons/main/README.md> — 版本 1.1.348、`@fluentui/svg-icons`、`directionType`。
- <https://raw.githubusercontent.com/microsoft/fluentui-system-icons/main/assets/Book/SVG/ic_fluent_book_24_regular.svg> — 填充路径、`fill="#212121"`、无 stroke。
- <https://raw.githubusercontent.com/iconoir-icons/iconoir/main/icons/regular/book.svg> — 24×24、`stroke-width="1.5"`、round cap（补 R17 待核实）。
- <https://undraw.co/license> — 页首「add them in an app」劝阻、禁自动化抓取/嵌入、AI 禁令五类。
- <https://www.w3.org/TR/WCAG22/> — `large scale` 定义、SC 1.4.3（4.5:1 / 大字号 3:1）、SC 1.4.6（7:1 / 大字号 4.5:1）。
- <https://www.w3.org/TR/css-color-4/> — OkLCh 色域映射（固定 L/H 降 C、二分、local MINDE、deltaEOK、1 JND = 0.02、三种算法、相对色度意图）。
- <https://crates.io/api/v1/crates/kmeans_colors> — 0.7.1、描述与关键词（许可未读到）。
- <https://ant.design/components/empty> — v6.7.4；两档内置图、`opacityImage`、`colorTextDescription`、「When To Use」。
- <https://www.humaaans.com/> — 无许可段落（仅功能文案）。

**弃用 / 未取得**

- `https://storyset.com/license`（404）、`https://www.streamlinehq.com/pages/license`（429）、`https://www.manypixels.co/*`（未取）、`https://www.freepik.com/license`（R17 已记 403）— 许可未取得。
- `https://carbondesignsystem.com/patterns/empty-state-pattern/` 与 `/patterns/empty-state/`（404）、`https://atlassian.design/components/empty-state/`（JS 渲染失败）、`https://polaris.shopify.com/patterns/empty-state`（已改版为 references 页）、`https://m2.material.io/design/communication/empty-states.html`（JS 渲染）、`https://component.gallery/components/empty-state/`（JS 渲染）— 空状态设计规范未取得。
- `https://api.github.com/repos/lucide-icons/lucide/releases/latest`（403 限流）、`https://docs.rs/gpui-pre/0.3.11/gpui_pre/` 与 `/latest/`（404）、`https://raw.githubusercontent.com/zed-industries/zed/main/crates/gpui/src/{lib.rs,svg.rs,elements/svg.rs}`（404，GPUI 已迁出 Zed 仓库）— 版本号 / 0.3.11 API 未取得。

**本仓内已核对的实现文件（只读）**

- `DESIGN.md`（v2.4 首行 + v2.5 就地修订：§1.1、§1.2、§2.1、§2.2、§2.3、§2.4、§3.1、§3.2、§3.3、§3.4.2、§3.4.3、§3.4.5、§3.6、§4.4、§6.3、§7.1、§8 第 05/17/18/19/26/35 项、§9）
- `crates/core/src/theme.rs`（`color` / `relative_luminance` / `is_dark_hex` / `contrast_u32` / `contrast` / `hsl_saturation` / `blend_over` / `blend_multiply` / `blend_screen` / `derive_functional_border`，约 32–140 行）
- `crates/desktop/src/app/theme_meta.rs`（`catalog_accent_hex`、`scene_asset_for`、`theme_cover_palette`、`spine_shadow_color`、`modal_scrim`、`theme_hud_palette`，约 90–260 行；行号为本轮 read 估算）
- `crates/desktop/Cargo.toml`（`gpui-kit = "=0.9.0"`、`image = { version = "0.25", default-features = false, features = ["png"] }`、`cosmic-text = "0.19"`、无 `resvg`/`usvg`）
- `scripts/check-contrast.mjs`（WCAG 2.2、阈值 7.0 / 4.5 / 3.0、令牌覆盖率门禁）
- `docs/research/round3/R17-covers-illustration-icons.md`、`docs/lanes/shell.md`（旧结论与已落地封面工艺，已读，避免重复）
