# lane/fix-b2 · 电台视觉评审四项（M5 / A7 / A9 / A10）

分支：`lane/fix-b2`　改动文件：`web/src/radio/radio.css`、`web/src/radio/index.html`、`web/src/radio/shaders/healing.ts`、`web/tests/radio-fallback.spec.ts`（外加本报告）。未改 `crates/core/src/bridge.rs` / `web/src/bridge.generated.ts` / `web/src/radio/engine.ts` / `web/src/shared/i18n.ts`，未改任何 Rust 文件。

## 做了什么

### M5　调频盘命中区 28px → 32px

- `web/src/radio/radio.css:447-451`：`#fm-dial` 的 `block-size` 由 `28px` 改为 `32px`（**二选一里选了「直接改高度」**；没有用 `::before` 扩命中区，因为 `#fm-dial` 自身带 `overflow: hidden`，伪元素扩出去的命中区会被裁掉，等于没扩）。
- 断言（新用例 `web/tests/radio-fallback.spec.ts:522`）：`#fm-dial` 的 `boundingBox()` 高、宽均 ≥ 32；并且在盘面上沿 +1px、下沿 −1px 处 `document.elementFromPoint` 仍落在 `#fm-dial` 内（证明整块 32px 都是真命中区，不是只有刻度线）。
- 副作用：FM 丝带随之高 4px（栅格行是 `auto`，不挤压舞台）；刻度锚在底边、指针 `inset-block: 3px`，视觉基线会变（已按任务说明交由主会话统一刷新）。

### A7　玻璃白色内发光 34% → 20% / 8%

- `web/src/radio/radio.css:1513-1516`：`--glass-rim` 由 `inset 0 0 2px 1px rgba(255,255,255,.34), inset 0 0 10px 4px rgba(255,255,255,.14)` 改为 `inset 0 0 2px 1px rgba(255,255,255,.20), inset 0 0 8px 3px rgba(255,255,255,.08)`（评审建议的 18–22% 区间取 20%）。
- 断言：同时读 `:root` 的 `--glass-rim` 令牌与 `#right-toolbar` 的计算后 `box-shadow`，两处白色层都必须是 2 层、最亮 ≤ 0.22、最淡 ≥ 0.08（`#lyric-card` 在 Canvas2D 舞台会换掉阴影，所以不用它取样）。

### A9　心形收藏钮 → 线性书签

- `web/src/radio/index.html:52-55`：歌词卡右上角 `#btn-favorite` 的空心心形 path 换成线性书签 path（`m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z`），线宽/端点风格与其它线性图标一致；`aria-pressed`、`data-i18n-aria` / `data-i18n-title`（`favoriteAdd` / `favoriteRemove`）与 `.meta-icon-btn[aria-pressed="true"] svg { fill: currentColor }` 全部不动——按下态即「实心书签」。
- 断言：按钮内只剩这一条书签 path；全文档 `svg path[d^="M19 14c1.49"]`（旧心形）计数为 0；未收藏 / 已收藏两种电台状态下 `aria-pressed` 与 `aria-label`（「收藏电台」/「取消收藏」）语义不变。

### A10　`snowfall_hush` 默认密度上限 0.6 + 大小/速度分层

- `web/src/radio/shaders/healing.ts:229-309`：
  - 新增可测参数 `SNOWFALL_DENSITY_CAP = 0.6`（导出常量，同时以 `const float HZ_SNOW_DENSITY_CAP = 0.60;` 注入片元着色器）：每个网格单元按 `step(hash12(id + seed * 3.7), HZ_SNOW_DENSITY_CAP)` 决定是否落雪片，即**默认密度上限 = 单元占用率 60%**，与密度档位、`?fullDensity=1` 无关。
  - 新增 `SNOWFALL_TIERS`（近→远三档，`cells` = 每屏高的网格数、`fall` = 每秒下落屏高、`radius` = 半径区间、`weight`、`seed`），GLSL 调用由 `snowfallTierCall()` 从这张表生成（单一真源，改表即改着色器）：
    - 近景 `{ cells: 12, fall: 0.085, radius: [0.05, 0.16], weight: 0.64 }`（大而快，屏上半径约 3–11px@800）
    - 中景 `{ cells: 22, fall: 0.052, radius: [0.07, 0.14], weight: 0.40 }`
    - 远景 `{ cells: 40, fall: 0.030, radius: [0.08, 0.16], weight: 0.20 }`（小而慢、最暗）
  - 旧实现三层在屏上的速度几乎相同（0.055/22、0.085/40、0.120/70 屏高每秒 ≈ 1.4–2 px/s），所以看起来是静止星空；现在速度按屏高计，近景约 68px/s、远景约 24px/s（@800 高）。
  - 光晕由 `size*2.2` 收到 `size*1.6`（权重 0.20 → 0.16），单元内抖动由 ±0.3 收到 ±0.2，保证「flake + halo」不越出单元（原来会贴边被裁）。低规格舞台仍然丢掉最细一档。
- 断言：`SNOWFALL_DENSITY_CAP === 0.6` 且着色器文本含对应 `const float`；三档的屏上最大半径与下落速度严格递减，且近景 ≥ 远景的 2 倍；三档参数都出现在着色器文本里。着色器本身能否编译/出图由既有 `radio.spec.ts`「every console preset compiles, resolves and paints」覆盖（`snowfall_hush` 在列表内，已跑）。
- 观感：`node tools/probe-many.mjs`（`?session=probe&renderScale=1&fullDensity=1`，1280×800）截了两张——底景 `station`（`web/shots/probe-a10/snowfall_hush.png`）与 `pure`（`web/shots/probe-a10-pure/snowfall_hush.png`）。纯玻璃底上能看出大/中/小三档与疏密变化，不再是均匀白点；`station` 底上因为 `scene-prism.png` 本身是星空图，仍有底图星点（属 A8 资产问题，不在本 lane）。

## 验证命令与结果

| 命令 | 结果 |
|---|---|
| `cd web && npm run build`（`tsc --noEmit` + `node build.mjs`） | 通过，零错误 |
| `cd web && GLOW_E2E_PORT=4213 npx playwright test --project=radio-fallback` | **3 passed**（既有 2 条 + 新增 1 条） |
| `cd web && GLOW_E2E_PORT=4213 npx playwright test --project=radio-webgl` | **7 passed**（既有 7 条全绿，含全部 24 个场景编译/出图） |
| `cd web && GLOW_E2E_PORT=4213 npx playwright test --project=a11y` | **2 passed**（电台页 0 violation；`#fm-readout` / `#volume-readout` 两处 color-contrast 仍是既有的 incomplete，非本次引入） |
| `cd web && node tools/probe-many.mjs shots/probe-a10 snowfall_hush station 3000 1280 800` | `snowfall_hush ok compile=true link=true glError=0` |
| `cd web && node tools/probe-many.mjs shots/probe-a10-pure snowfall_hush pure 3000 1280 800` | 同上 |
| `cargo fmt --all -- --check` | 干净（未改 Rust） |

未跑：`cargo clippy`（本 lane 零 Rust 改动，避免在共享 `target` 上产出与本 lane 无关的噪音）；`--project=visual`（视觉基线按任务说明由主会话合并后统一刷新，本次未刷）。

## 与 DESIGN.md 的关系

- §2.3「桌面命中区 ≥ 32×32px」+ §6.4「调频盘是电台底部唯一的频率入口」：M5 让 `#fm-dial` 的命中区高度回到 32px。
- §6.2 允许玻璃材质，但对亮度调制与「不抢戏」有约束；A7 把白色内发光压到 20% / 8%，玻璃感保留、暗底上的最亮一层减半。
- §3.4.3 已禁止书海行内出现收藏心形；A9 让电台收藏钮与之一致（线性书签），`aria-pressed` 与 `favoriteAdd` / `favoriteRemove` 语义未变。
- §6.2「场景… 歌词、调频带和控制台用玻璃表面」「`uTextRect` 避开歌词」未受影响；A10 只改 `snowfall_hush` 的雪片参数，雾霜（frost）、遮罩与歌词避让逻辑未动。

## 风险与未完成项

- **视觉基线会变**：`#fm-dial` 高 4px、`--glass-rim` 变淡、`snowfall_hush` 画面变化，`web/tests/__screenshots__` 需主会话刷新（本次未跑 `--project=visual`）。
- **`web/dist` 未提交**：`npm run build` 会重写被 git 跟踪的 `web/dist/{radio.js,radio.html,radio.css}`，但它不在本 lane 的授权文件清单内，所以已在提交前 `git checkout -- web/dist` 还原。**合并后必须重新 `cd web && npm run build`**，否则应用里仍是旧电台页面。
- **触控命中区未扩**：`@media (pointer: coarse)` 没有给 `#fm-dial` 抬到 44px（评审 M5 只提了桌面 32×32；改它会动 `@media (pointer: coarse)` 块，属超范围）。
- **Canvas2D 回退的落雪未改**：`web/src/radio/fallback2d.ts` 的 `snowfall_hush` 仍是 90 片固定循环（本来就有大小/速度差异，评审未点名），未套用 `SNOWFALL_DENSITY_CAP`。
- **`snowfall_hush` 只在软件 GL（SwiftShader）下截图验过**；真机 GPU 的观感与「fall 速度」在静帧上无法判断，需真机复核。
- 探针截图写在 `web/shots/`（已被 `.gitignore` 忽略），未入库；主会话若要复看需在本 worktree 重新跑一次 probe。

## 需要主会话裁决的事项

1. **`web/dist` 是否随 lane 一起提交**？本 lane 按「只改授权文件」还原了 dist；若主会话希望 lane 各自带构建产物，需要放宽该约束（或由主会话在合并后统一 build 一次）。
2. **A10「默认密度上限降到 0.6」的落地口径**：我按「每个网格单元 60% 概率落雪片」的常量上限实现，并把三档网格从 22/40/70 调成 12/22/40（最细一档原来亚 2px、数量占 70%，是「星空」主因）。整体雪片数约为旧实现的 1/5，比「降到 0.6」更稀疏；若主会话希望严格「旧密度 × 0.6」，只需改 `SNOWFALL_TIERS` 的 `cells`（表驱动，改一行即可）。
3. **触控命中区**：`#fm-dial` 在 `pointer: coarse` 下仍是 32px，是否补一条 44px 规则（§2.3 触控 ≥ 44×44）？
4. 视觉基线刷新范围：是否连同 `visual` 项目的电台基线一起刷新（本次改动不涉及阅读面）。
