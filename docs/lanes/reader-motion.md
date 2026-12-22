# reader-motion lane · 阅读面动效与性能（第三轮）

> 状态图例：【已验证通过】＝有本轮命令与输出为证；【已实现未验证】＝代码已落地但没有对应自动化证据；【已放弃】＝做过实验后按实测否决。

## 做了什么

1. **进/出分离** — 【已验证通过】（`web/src/reader.css`，lane 用例 1）
   - 基础态＝关闭态＝**退出参数**：`opacity/transform 100ms var(--ease-exit)`（`overlay`/`display` 的 `allow-discrete` 同为 100ms）。涉及 `#selection-pill`、`#footnote-card`、`#jump-back`、`#zen-bar`、`#zen-bottom-bar`。
   - 打开态＝**进入参数**：`opacity 140ms var(--ease-out)` + `transform 140ms var(--ease-move)`，写在 `:popover-open` / `.is-visible` / `html[data-focus="yes"][data-zen-top="yes"] …` / `:focus-within` / `@media (hover:hover)` 的 `:has(.zen-btn:hover)` 上；`@supports not selector(:popover-open)` 的 `[data-popover-open="yes"]` 回退态同样带进入参数。
   - 只动 `transform` / `opacity`（外加 popover 必需的 `overlay` / `display` 离散过渡）；lane 用例逐条断言了 5 个浮层的关闭态 `0.1s` + `cubic-bezier(0.2, 0, 1, 0.9)`、打开态 `0.14s` + `cubic-bezier(0.22, 1, 0.36, 1)`（opacity）/ `cubic-bezier(0.2, 0, 0.38, 0.9)`（transform）。
2. **曲线令牌** — 【已验证通过】（`:root`，lane 用例 1 断言取值）
   - `--ease-out:cubic-bezier(.22,1,.36,1)`（仅淡入）、`--ease-move:cubic-bezier(.2,0,.38,.9)`（位移，带缓入段）、`--ease-exit:cubic-bezier(.2,0,1,.9)`（退出加速）、`--dur-enter:140ms`、`--dur-exit:100ms`。
3. **环境光改滚动驱动** — 【已验证通过】（`reader.css` + `reader.ts`，lane 用例 2 与 reader.spec 改写用例）
   - 删除 `AMBIENT_CYCLE_MS` / `AMBIENT_CYCLES` / `AMBIENT_KEYFRAMES` / `wakeAmbientBreath()` / `stopAmbientBreath()` / `ambientMotionAllowed()` / `.is-breathing`（WAAPI 54s×3 自动循环）。
   - 新增 `body{timeline-scope:--glow-scroll}`、`html[data-glow-mode="scrolled"] .epub-container{scroll-timeline:--glow-scroll block}`、`@supports (animation-timeline:scroll()) and (timeline-scope:--glow-scroll)` 门控的 `#ambient-light{animation:glow-ambient-drift auto linear both;animation-timeline:--glow-scroll}`；`@keyframes glow-ambient-drift` 幅度从 `scale(1.08)` 收到 `1.06`。
   - `reader.ts` 新增 `ambientScrollDriven`（`CSS.supports` 双检测 → `documentElement.dataset.ambient='scroll'|'static'`，运行时不支持即静态渐变）与 `syncModeAttribute()`（`data-glow-mode`，分页模式不注册滚动时间线）；减动下 `animation:none`。
4. **定位脉冲去掉逐帧全文档重算** — 【已验证通过】（`reader.ts` `styleText()` / `applyLocatePulse()` / `clearLocatePulse()`，lane 用例 3）
   - 删除 `@keyframes glow-locate-pulse` 与 `html[data-glow-pulse="fade"]{animation:…}`；`--glow-pulse-alpha` 仍是注册属性，但只在 `html[data-glow-pulse="fade"]` 上静态取 1，再由 `data-glow-pulse-step="1..4"` 依次取 `.8/.6/.4/.2`（`PULSE_STEP_ALPHAS`，`PULSE_STEP_START_MS=1305`，步长 39ms），移除高亮即第五次变化。
   - 释放时机**仍由帧时钟决定**（rAF 链，首帧 ≥1500ms → `reason='animation-end'`），墙钟仍是静帧看门狗（`armPulseWatchdog`，`reason='timeout'`）；`data-glow-pulse="fade"` / `pulseTimeline.mode='fade'` / `CSS.highlights` 注册表全部保留，`pulseTimeline` 新增 `steps` 计数。
5. **翻页 settle** — 【已验证通过】（`reader.css` + `triggerPageTransition()`，lane 用例 4）
   - `#reader{transition:opacity 60ms var(--ease-out)}` + `#reader.page-settling{opacity:.94}`（幅度 6%，**无位移**）；`triggerPageTransition()` 用 60ms（减动 50ms）定时释放 class，不再在减动下提前 return。
   - **减动下的行为**：新增 `html[data-reduced-motion="yes"] #reader{transition:opacity 50ms linear!important}` 与 `@media (prefers-reduced-motion:reduce){#reader{…}#ambient-light{animation:none!important}}`，覆盖原来的 `transition:none!important`——从「瞬时变暗到 0.88」变成「≤100ms、幅度 6% 的轻微溶解」，不闪断。
6. **选区浮层 6 个定位常量** — 【已验证通过】（`reader.ts` `positionSelectionPill()` + `reader.css`；回归由 `--project=reader` 52 条全绿覆盖）
   - `PILL_GAP_PX=10`（与选区间距）、`PILL_SAFE_PX=8`（距视口四边安全边，原为 10）、`PILL_HANDLE_PX=24`（翻到下方时与选柄/活动端的最小间距，原先没有）、`PILL_MAX_WIDTH_PX=520` + `PILL_MAX_WIDTH_VW=0.92`（最大宽度 `min(92vw,520px)`，CSS 侧镜像为 `max-inline-size`）、换行策略＝`flex-wrap:wrap;white-space:nowrap`（整组换行、绝不裁切按钮）、消失时机＝基础态 100ms 退出过渡，触发路径（选区消失 / 滚动 / `Esc` / 正文内按下）沿用既有 `hideEcho()`。
7. **WCAG 2.2.2 核对** — 【已实现未验证】（静态核对，无自动化断言）
   - 环境光改造后阅读面不再有任何「自动开始、持续 >5 秒」的动画；其余动效全部由用户动作触发且 ≤1.5s（脉冲 1.5s、settle ≤120ms、浮层 ≤140ms、回退条 15s 为静态文本）。`reader.css` 现存 `animation` 声明只有滚动时间线那一条。
8. **测试** — 【已验证通过】
   - 新建 `web/tests/reader-motion.lane.spec.ts`（4 用例）。
   - 按主会话授权**只改写** `web/tests/reader.spec.ts` 里「the ambient light breathes for a bounded number of cycles, then rests static until the next interaction」一条，改名为「the ambient light is scroll-driven: no frames at rest, drifts with scroll, static under reduced motion and when hidden」，断言：① 静止 1.5s 内 `RecalcStyleCount` 增量 ≤2、`LayoutCount` 增量 =0、transform 不变，且只有 1 个 `ScrollTimeline` 动画、0 个 `document.timeline` 动画；② 滚动到 60% 后 transform 变化；③ 减动下动画数 0、`animationName:'none'`、`transform:'none'`；④ 页面隐藏时仍只有滚动时间线动画且 600ms 内无 style/layout 增长。其余用例一字未动。

## 为什么

- R09 摘要 1/2/3/4、§1 token 表 v2、M2/M3/M4/M7/M9、§4 量化表；R03 摘要 1/2、§S1 #12/#13、§S2 参数表。
- 脉冲实验结论（本 lane 实测，Chromium 159.0.8154.6）：`::highlight()` 上写 `animation`/`transition` **不被接受**（章节 frame 内 `document.getAnimations()` 返回 `[]`，无 `pseudoElement` 动画），故按任务允许的退路实现。

## 验证证据

环境：`cd web && npm run build`（tsc --noEmit + esbuild 通过）；Chromium 159.0.8154.6（Playwright 1.65.1）。

**脉冲 RecalcStyleCount / LayoutCount（CDP `Performance.enable` + `getMetrics`，同一条 locate、同一 1.7s 窗口）**

| 实现 | RecalcStyleCount | LayoutCount |
|---|---|---|
| 改动前（含旧 WAAPI 环境光） | **+195** | +0 |
| 改动前，同窗口但不带 pulse（仅旧环境光呼吸） | +105 | +0 |
| 改动后，带 pulse | **+8** | +1 |
| 改动后，同窗口不带 pulse（背景） | +1 | +0 |

脉冲本身约 +90 次（≈每帧 1 次）→ +7 次（4 个台阶 + 注册 + 移除）。唯一 1 次 layout 来自高亮注册本身，不是逐帧。

**环境光 RecalcStyleCount / LayoutCount（静止 1.5s）**

| 状态 | RecalcStyleCount | LayoutCount | transform |
|---|---|---|---|
| 改动前（旧 WAAPI 呼吸在跑） | +105 / 1.7s（≈每帧 1 次） | +0 | 随时间变化 |
| 改动后，静止 1.5s | **+0 ~ +1** | **+0** | 不变 |
| 改动后，滚动到 50% 后 | — | — | `matrix(1.02028,…)` → `matrix(1.0416,…)` |

**【已放弃】脉冲专用时钟元素**：按主会话 A′ 方向实现过一个隐藏 `<i id="glow-pulse-clock">`（只动 transform 的 WAAPI 动画决定释放时机）。实测它**每帧产生 1 次 style recalc**：带 pulse 的窗口从 +8 升到 +95（读不读 `currentTime`、加不加 `will-change` 都一样），等于把要消灭的代价又请回来。故回退该元素，保留既有帧时钟释放链（`reason='animation-end'`）＋墙钟看门狗，**没有**退化成「一次性切换 + 墙钟定时器」。

**Playwright（收尾自检）**
- `npm run build` → 通过。
- `GLOW_E2E_PORT=4215 npx playwright test --project=lane tests/reader-motion.lane.spec.ts` → **4 passed (15.9s)**。
- `GLOW_E2E_PORT=4216 npx playwright test --project=reader` → **52 passed (1.7m)**。
- 说明：lane 超时那次的 `--project=reader` 曾有 8 条红，原因是环境（`ENOSPC: no space left on device` + 机器满载导致 `opened` 5s 超时 / 140ms 预算超时）；本轮在同样代码上重跑为 52 全绿，未做任何回退。
- 未跑 `a11y` / `visual` / `radio-*`（本 lane 只改阅读面 CSS/TS 与阅读面用例）。

## 规格增量（需要主会话裁决写进 DESIGN.md）

1. **§6.3 / §3.4.9 曲线条文冲突**：现行写「一般转场 140–200ms，`cubic-bezier(0.22,1,0.36,1)`」。本 lane 按任务引入「位移 `--ease-move` + 退出 `--ease-exit` + 进入 140ms / 退出 100ms 不对称」，与该条文不一致，需改写为令牌表。
2. **§3.5 回退条**条文写「160ms `cubic-bezier(0.22,1,0.36,1)`」，实现改为进入 140ms / 退出 100ms。
3. **§6.3「灯光全部静态」**：环境光改为滚动驱动（不滚动 0 帧，滚动时按进度 scrub），需要如实登记。
4. **定位脉冲实现**：改为「离散台阶 + 帧时钟释放」，语义（1.5s、末段淡出、减动静态 2s）不变，但不再是连续淡出；专用时钟元素方案已实测否决。
5. **翻页 settle**：默认档 6% 溶解 ≤120ms、减动 ≤100ms 溶解（替代原 150ms / 0.88）。
6. **微墨条几何 6 常量**：10px / 8px / 24px / `min(92vw,520px)` / 整组换行不裁切 / 100ms 退出（选区消失、滚动、Esc、点击外部）。
7. 未改动的越界项（仅记录）：`#selection-pill` 仍带 `scale(.98)`、`.hl-dot:hover::before{scale(1.16)}`（R09 差距 #3，任务未要求）。

## 风险与未完成

- 离散台阶不是平滑淡出：4 步、每 39ms 一次，观感接近但没有人工看过截图；若不可接受可改为「一次性切换」（表中数字仍成立）。
- 脉冲仍有 1 次 layout（高亮注册），未清零。
- 分页模式靠 `data-glow-mode` 不注册时间线；若将来分页容器可滚动需复核。
- WCAG 2.2.2 核对为静态核对，没有自动化断言。
- 未做原生界面自检（本 lane 无 Rust 改动）；未跑 a11y / visual / radio 项目。

## 需要别人配合

- DESIGN.md §6.3 / §3.4.9 / §3.5 条文按「规格增量」改写（我不改 DESIGN.md）。
- 若要把脉冲的 1 次 layout 也清零，需要放弃 CSS Custom Highlight API 改 SVG 覆盖层——那会让 `web/tests/reader.spec.ts` 现有的 4 条脉冲断言全红，需要另一个人改那些断言。
