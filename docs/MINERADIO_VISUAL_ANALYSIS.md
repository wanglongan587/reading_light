# Mineradio 视觉与交互分析 → 微光电台改造方案

> 参考仓库：<https://github.com/XxHuberrr/Mineradio-paused>（GPL-3.0，Electron + Three.js）。
> 本文先做**设计与交互分析**（每条结论都给出仓库内的证据文件），再给出微光阅读电台（`web/src/radio/`）的改造落点与验证方式。
> **未拷贝 Mineradio 任何源码或素材**：所有着色器、CSS、交互逻辑均为本项目按其设计语言独立实现。

## 1. Mineradio 的视觉设计语言

| 维度 | 做法 | 证据（仓库内路径） |
| --- | --- | --- |
| 舞台底色 | 纯黑舞台；背景图只以极低不透明度垫底（`bgFade: 0.20`） | `public/js/modules/00-state/04-fx-defaults.js` |
| 粒子 | 单一**点云**（封面采样成点阵），点极小、加色混合、边缘羽化；亮度用 `pow(0.5+0.5·sin, k)` 做闪烁 | `public/js/modules/02-visual/00-pointer-cover-particles.js`、`03-lyrics-star-river.js` |
| 粒子形态 | 同一批点在不同预设下**变形**成不同图形：封面粒子 / 滚筒（隧道）/ 星球 / 虚空 / 唱片 / 星河 / 安魂 / 音域回响 ×2 / 月蚀圣环 / 雨幕霓虹 / 折光蝶群 / 深海绽放 | `public/js/modules/07-fx/00-preset-archive-data.js`（`presetMeta` 13 项，`presetDisplayOrder` 13 项） |
| 配色 | 颜色来自封面取色 + 预设自带双色（冷边/暖金、青/粉/琥珀、深海/紫/珠光） | 各预设 `vColor = mix(coverColor, palette, …)` |
| 音频驱动 | `uBass / uBeat / uMid / uTreble` 直接进入顶点着色器：低频推半径/尺寸，节拍做瞬时增亮，高频做细丝/日冕闪烁 | 同上 |
| 玻璃 UI | `rgba(0,0,0,.10)` + `backdrop-filter: blur(12px) saturate(1.8) brightness(1.16)`；**SVG 位移滤镜做 RGB 三通道色散**（R/G/B scale 180/170/160，screen 合并，末尾 `feGaussianBlur 0.5`）；内嵌白色高光描边 `inset 0 0 2px 1px rgba(255,255,255,.35)`；多层柔和投影；50px 胶囊圆角 | `docs/GLASS_SVG_TEXTURE.md`、`public/index.html` `:root`、`public/css/index.css` |
| 质感红线 | 明确拒绝「普通毛玻璃」「中间糊成一团」「大面积白色扫光」「右侧缺角/错位」「套用后性能明显下降」 | `docs/GLASS_SVG_TEXTURE.md` |
| 预设卡片 | `.preset-grid { grid-template-columns: repeat(2, minmax(0, 1fr)) }`；卡片 = 图标 + 名称 + 一句话描述，激活态描边发光 | `public/css/index.css`（`.preset-grid` / `.preset-card.active`） |

**结论：Mineradio 的「纯净」不是没有东西，而是把复杂度压进三件事——纯黑底、极细的点、真正的玻璃折射。**

## 2. Mineradio 的交互设计

- **控制台是悬浮入口**：右侧 `fx-fab` 圆形玻璃按钮唤起贴边控制台（自动显隐）；内部第一块就是 2 列**预设卡片网格**（名称 + 一句话描述 + 图标 + 激活态描边发光）。
- **预设即一键切换**：切预设 = 同一批粒子变形到新形态，不是换一张背景图。
- **快捷键**：Space 播放/暂停、←/→ 上一首/下一首、↑/↓ 音量、F 全屏（`public/js/modules/10-shell/01-viewport-resize-shortcuts.js`）。
- **状态胶囊**：右上角小玻璃胶囊汇报异步状态（「正在分析节奏…」，`public/js/modules/03-beat/01-audio-beat-analysis.js`），不打断主任务。
- **性能教条**（`docs/LOW_SPEC_OPTIMIZATION_DOCTRINE.md`）：每个新视觉必须回答——是否增加每帧工作量？不可见/后台/未播放时能否停掉？是否有预算与分批？是否有低配降级？能否被用户关闭？默认优先稳定帧时间而不是拉满特效。

## 3. 微光电台原状的问题（对照分析）

| 现象 | 原因 | 对应改造 |
| --- | --- | --- |
| 粒子「脏乱、不通透」 | `dust_particles` 把底图采样成 19,200 个**半透明圆盘 + 大光斑**，再叠在原图上 | 重写为极细加色点云；底图要么隐藏、要么以点阵呈现 |
| 背景不纯净 | 电台原画/自选图直接铺满，粒子与照片互相污染；`fluid` 底景是两块不透明色块，前面的玻璃被染成一块平板 | 默认底景「纯净玻璃」；`fluid` 改为近黑底上的两色低光；原画改为「封面粒子」点阵 |
| 缺少玻璃质感 | 控件是深色实底/简单描边，没有折射与色散 | 全套控件改为 Mineradio 式玻璃（色散位移 + 内高光 + 多层投影），并可降级 |
| 特效少、切换生硬 | 只有 4 个场景，切换即硬切 | 内置 11 个点云预设，切换时同一批粒子**变形过渡** |
| 月光焦散发脏 | 纯玻璃底上没有可折射的内容，长虹玻璃把灯晕拉成一道道竖向灰带 | 焦散改为细丝；长虹折射仅在有图片/视频底景时启用 |

## 4. 改造落点（已实现）

1. **纯净玻璃舞台**（默认底景 `pure`）：近黑底 + 灯色微光 + 玻璃斜向反光 + 极细颗粒；`common.ts::pureGlassStage`。
2. **点云系统**（`shaders/pointCloud.ts`，36,864 个实例化四边形，加色混合）：
   `dust_particles` 星尘 · `cover_mosaic` 封面粒子 · `star_river` 星河 · `eclipse_halo` 月蚀圣环 · `neon_drizzle` 雨幕霓虹 · `prism_flock` 折光蝶群 · `abyssal_bloom` 深海绽放 · `sonic_topography` 音域回响 · `vinyl_orbit` 唱片 · `tunnel_drum` 滚筒 · `planet` 星球。
   全部由 `uBass/uBeat/uMid/uTreble/uBands` 驱动，切换时双形态插值变形；指针划过有视差与排斥涟漪。
   「举一反三」的三条：唱片把 Mineradio 的「唱片」预设换成唱机母题（同心纹路 + 蝶形反光 + 标签 + 唱臂）；滚筒把「隧道」做成迎面飞来的离散环；星球做成灯照气态星 + 带缝隙的星环。侧置形态（唱片、星球）会停在词卡左侧，焦点不会被卡片挡住。
   Mineradio 的「安魂」（骷髅·YUI7W）涉及第三方角色形象，**故意不移植**。
3. **玻璃 UI**（`radio.css` + `glass.ts`）：卡片/右侧工具栏/调频条/顶部胶囊/控制台统一玻璃；内联 SVG 位移滤镜做 RGB 色散，带能力检测与「轻量毛玻璃」降级开关。
4. **交互**：控制台首屏为预设卡片网格（`auto` + 15 个预设）；`[` / `]` 切换特效、`G` 切换玻璃色散；粒子密度三档（细腻/均衡/节能）。低配教条生效时色散按钮禁用，按钮按下态永远显示**实际生效**的模式。
5. **既有特效清理**：`hearth_ember`、`moonlit_caustics` 去掉雾蒙叠层与粗重光带，改为细点 / 细丝 + 薄玻璃；`rain_glass` 保留 Heartfelt 实现。
6. **底景**：`fluid` 改为近黑底上的双色低光（`common.ts::dualToneFluid`），不再是两块不透明色块。
7. **降级路径**：Canvas2D 回退渲染同款纯净舞台与全部 15 个预设的简化点云；`prefers-reduced-motion` 关闭变形与流动。

## 5. 验证

- `web/tests/radio.spec.ts`「every console preset compiles, resolves and paints…」：逐个走完控制台里的全部预设，断言 `compileOk / linkOk / glError === 0` 且画布有像素；再验证 `]` / `[` 切预设、密度档位写入 `localStorage`、零 CSP 违规。
- `web/tests/radio-fallback.spec.ts`：禁用 WebGL 后逐个走完全部预设（`pure` / `fluid` 交替），断言 Canvas2D 画面有像素。
- `cargo fmt --check`、`cargo clippy --workspace --all-targets -D warnings`、`cargo test -p glow-core`、`cargo test -p glow-reading --features ui-test`、`cargo test -p glow-e2e` 全绿。
- 视觉走查脚本（仅开发用，不进包）：`web/tools/shots-scenes.mjs`（逐场景截图）、`web/tools/shot-glass.mjs`（色散玻璃开/关对比裁切）、`web/tools/shot-console.mjs`（控制台）。
- 仅供验证的 URL 开关：`?renderScale=1`（锁定分辨率）、`?fullDensity=1`（软件 GL 上也画满密度）、`?glass=dispersion`（软件 GL 上强制色散玻璃）。宿主从不设置它们。

## 6. 许可说明

Mineradio 为 GPL-3.0。本项目仅借鉴其**设计语言与交互模式**（纯黑点云、玻璃色散、预设网格、性能教条），
所有实现均为独立编写的 WebGL2 GLSL / CSS / TypeScript，未复制其代码或素材。
