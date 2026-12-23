# Lane · radio（第五轮，从被超时停止的 worktree 恢复）

提交 `7c7b5eb`（`feat(radio): lane/radio`），父提交 `54934bb`。改动 7 个文件：`web/src/radio/ui.ts`（+225 / −41）、`web/src/radio/engine.ts`（+144 / −12）、`web/src/radio/radio.css`（+101 / −34）、`web/src/radio/index.html`（+16 / −2）、`web/src/radio/fallback2d.ts`（+3）、`web/src/radio/glass.ts`（−1）、`web/tests/radio-round5.lane.spec.ts`（+524，新增）。**没有改任何 Rust、没有改 `crates/core/src/bridge.rs`、没有改 `web/src/radio/shaders/**`、没有改 `design/tokens/**`。** 该 lane 在提交前被工作流超时杀死，代码由主会话从 worktree 恢复并合并进 `main`；lane 自己没有写过报告，也没有跑完自测。行号均为当前 `main` 工作区的真实行号（用 `git show 7c7b5eb` 逐条核对）。

## 做了什么

1. **右栏纳入可读性求解**（R08 摘要 1 / §可直接落地规格 2；评审 §8「右栏 10 颗图标全部无标签」同段的可读性问题）
   - `ui.ts:129` 把原来的 `requiredCardMaskAlpha()` 拆成通用 `requiredMaskAlpha(backdropLuma, colors, target)`；`ui.ts:149` 保留导出名 `requiredCardMaskAlpha()`（`CARD_CONTRAST_TARGET = 4.6`，`ui.ts:65`），新增 `ui.ts:157` `requiredToolbarMaskAlpha()`（`TOOLBAR_CONTRAST_TARGET = 3.0`，`ui.ts:67`，DESIGN §2.2 必要图形）。
   - `ui.ts:540` `toolbarIconColors()` 取 `.tool-btn:not(.tool-btn-primary)` 的计算色（主播放键自绘强调色底，图标不与玻璃比较）。
   - `ui.ts:560–579` `applyCardGlassFloor()` 追加写 `--toolbar-glass-floor`：程序化舞台恒 `0.38`；媒体底景取 `max(0.62, 求解值)`，上限 `CARD_MASK_MAX`。
   - `radio.css:1709` `#right-toolbar{background:rgba(16,12,10,var(--toolbar-glass-floor,0.38))}`，位置在 `radio.css:421` 的基础规则之后，故覆盖生效（已核对顺序）。
2. **FM 盘：预览后提交 + 相对拖动**（R08 摘要 2 / §4；评审 §8 建议 3 的「提交时机」部分）
   - `ui.ts:1690` `mhzFromDragDelta()` 取代 `mhzFromClientX()`：按下不再跳到指针位置，按「频段宽度 / 轨宽」换算指针位移。
   - `ui.ts:1698` `commitDialPreview()`：只有预览值与 `dialCommittedMhz` 不同时才发 `tune_mhz`（拖动 1731、键盘 keyup 1781、滚轮 1799–1800 三条路径共用）。
   - 滚轮改为 `DIAL_WHEEL_COMMIT_MS = 150`（`ui.ts:73`）静默后提交一次；`dialWheelPending` 期间 `syncState` 不覆盖预览（`ui.ts:663–668`）。
3. **键盘音量与 32px 命中区**（R08 §4；DESIGN §2.3 桌面命中区）
   - `ui.ts:75` `VOLUME_KEY_STEP = 0.05`；`ui.ts:1958–1970` 全局 `ArrowUp` / `ArrowDown` 调音量，焦点在 `#fm-dial`、右栏或台单 listbox 时不接管（§6.4 契约）；`ui.ts:2005` `nudgeVolume()` 与滑块同一 clamp（0.05–1.0）、同一 `set_volume` 事件，并播报「音量 N%」。
   - `radio.css:827` `input[type="range"]{block-size:32px}`（原 20px）；视觉轨 4px / 滑块 14px 未变。
4. **顶栏时间并入定时胶囊**（评审 §8 建议 2）
   - `index.html:44` `#top-clock` 从两颗胶囊之间移进 `#btn-sleep-timer` 内，保留 `aria-hidden="true"`（胶囊可访问名仍是「定时关闭」）。
   - `radio.css:246–257` `.top-clock` 去掉 `padding: 0 6px`，新增 `::before{content:"·"; color: var(--border-strong)}`；`radio.css:180–190` 空闲态 / 悬停态选择器去掉 `.top-clock`。
   - `glass.ts:26` 删除 `{ key: 'clock', selector: '.top-clock', bevel: 8 }`（时间不再是独立玻璃表面）。
5. **底栏隐喻统一**（评审 §8 建议 3「三选一」）
   - 删除 `#fm-station-dots` 元素（`index.html` 原第 133 行前）与 `.fm-station-dot` / `.fm-station-dot[data-active]` 规则；`ui.ts` 删除 `fmStationDots` 字段与 `renderStationDots()`，`syncStations()`（`ui.ts:582`）与 `syncState` 不再调用。
   - `radio.css:565` `#fm-needle::before` 去掉 `box-shadow: 0 0 8px rgba(217,148,78,.45)`（发光琥珀头）；`radio.css:550` 留注释「刻度 + 指针 + 读数，不画台点、不画发光头」。
   - `radio.css:1590` 强制颜色分支同步删掉 `.fm-station-dot[data-active="true"]`。
6. **调速器滞回 + GPU 计时查询**（R22 摘要 2）
   - `engine.ts:186` `GOVERNOR_UPGRADE_STREAK = 240`（原 90）、`188` `GOVERNOR_UPGRADE_COOLDOWN_MS = 10_000`、`191` `nextRenderScaleUp()`（升档落到阶梯值，原 `+0.1`）、`201` `governorAllowsUpgrade()`；`engine.ts:2078` 降档记 `lastDowngradeAt`，`2087–2088` 升档走这两个门。
   - `engine.ts:2057` 调速器输入改为 `gpuQueryMsEwma ?? gpuFrameMsEwma`；`2074` / `2091` 每次换档把 `gpuQueryMsEwma` 置 null。
   - 新增 `EXT_disjoint_timer_query_webgl2` 路径：`engine.ts:505` `acquireTimerExt()`（构造时 471、上下文恢复 1307 各调一次）、`1895` `beginGpuTimer()`、`1917` `pollGpuTimer()`（不阻塞、disjoint 丢弃、2s 未回报则丢弃）、`1942` `timedFrame()`。`renderFrame` 的 5 个调用点全部改为 `timedFrame`（1052 / 2004 / 2026 / 2079 / 2093，已核对无遗漏）。
   - `RadioDebugSnapshot` 新增 `gpuTimerQuery` / `gpuQueryMs` / `lastDowngradeAt`（`engine.ts:87–92`），`fallback2d.ts:836–839` 补齐三个字段。
7. **「不自动换句」开关 + 不更新原因行**（R08 摘要 3 / §金句卡 v3；DESIGN §6.3 ⑥ 登记的「未做」项）
   - `index.html:377–385` fx 面板新增 `control-block` 与 `#btn-lyric-hold`（`role="switch"`、`aria-checked`），`index.html:74` 新增 `#lyric-reason`。
   - `ui.ts:946` `applyLyricHoldState()`（写 `aria-checked`，并把 `#lyric-line` 的 `aria-live` 在 `off` / `polite` 之间切换）、`ui.ts:952` `syncLyricReason()`（离线 / 无段落 / 已暂停三种原因，相同则不重写）、`ui.ts:1221` 点击处理（解除时补显示宿主已推进到的句子）、`ui.ts:383–402` `holdLyric` 随 `FX_PREFS_KEY` 落 `localStorage`。
   - `ui.ts:81` `RADIO_LOCAL_COPY`（本 lane 自带的中英文案表，注释写明共享文案表属于另一条 lane）；`radio.css:747–800` `.switch-row` / `.switch-track` 样式，并纳入 44px（1449）、减动（1469 / 1616）与强制颜色（1538–1556）分支。
8. **新增 `web/tests/radio-round5.lane.spec.ts`**（524 行、6 条用例，跑在既有 `lane` project）：右栏 floor（明亮底景 ≥0.62、图标 ≥3:1）、滚轮预览后提交一次且按下不跳台、`ArrowUp` / `ArrowDown` 音量 ±5% 且 `M` 无效果、时钟在定时胶囊内 / 底栏单一隐喻 / 滑块 32px、`gl.getError` 不进帧路径且调速器暴露滞回输入、「不自动换句」保句并给出原因。

### 任务点名核查的四项

- **底栏**：`radio.css:550–570`（注释 + `#fm-needle::before` 去发光）与被删除的 `#fm-station-dots` / `.fm-station-dot`（`index.html`、`radio.css`、`ui.ts` 三处同时删净，仓库内已无残留引用）。
- **顶栏时间**：`index.html:44` + `radio.css:246–257` + `radio.css:180–190` + `glass.ts:26`。
- **右栏可读性**：`ui.ts:157` / `540` / `560–579` + `radio.css:1709`。
- **每帧 `gl.getError()`**：**本提交没有改任何 `getError` 代码。** `engine.ts:583–591` 的 `sampleGlError()`（注释：只在预热、程序链接后、上下文恢复与调试快照调用，绝不每帧）在 `7c7b5eb^` 里已经一字不差地存在（`git show 7c7b5eb^:web/src/radio/engine.ts` 第 537–543 行）；`engine.ts:1519` 的清队列循环同样早已存在。本 lane 只新增了第 5 条用例去**锁住**这个既有事实（把 `WebGL2RenderingContext.prototype.getError` 换成计数器，断言一段时间内调用 ≤2 次）。提交信息里的「每帧 getError 移除」是对既有实现的复述，不是本 lane 的改动（R22 摘要也写明 R07 的这条 P0「已全部落地」）。
- **调速器滞回**：`engine.ts:186` / `188` / `191` / `201` / `2057` / `2074` / `2078` / `2087–2093`。
- **`M` 静音：没有做（符合裁决）。** `ui.ts:2025` `private emitMuted(_muted: boolean): void {}` 是**空实现**，只留注释与 `TODO(native lane, see docs/lanes/radio.md …)`；`grep -rn "set_muted" web/src crates` 只命中这段注释，没有任何桥接变体。宿主音量 clamp 到 0.05–1.0（`nudgeVolume()` 自己用同一 clamp），把音量压到 5% 仍可闻，所以不做假静音。第 3 条用例明确断言按 `m` / `M` 后 `__glowRadioEvents` 为 0 且 `#volume-readout` 不变。

## 验证证据

**已合并但未完成 lane 自测。** 该 lane 在提交前被工作流超时杀死：没有写过 lane 报告，也没有跑过自己新增的 `web/tests/radio-round5.lane.spec.ts`（6 条用例**从未执行过**）。合并后由主会话跑的门禁（不是本 lane 的自测）：

| 门禁 | 结果 | 备注 |
|---|---|---|
| `npx tsc --noEmit` + `npm run build`（`cd web`） | 通过 | 主会话合并后执行 |
| `cargo check -p glow-reading --features ui-test --locked --all-targets` | 通过 | 4 条既有 `tests.rs` 告警，非本 lane 引入（本 lane 未改 Rust） |
| `node scripts/tokens-build.mjs --check` / `check-contrast.mjs` / `check-token-drift.mjs` / `check-shader-origin.mjs` / `verify-skills.mjs` / `scan-skill-ioc.mjs` | 全绿 | 本 lane 未改令牌与着色器 |
| `node scripts/check-css-audit.mjs` | 重新基线化后 0 违规 0 腐烂 | `design/slop-exemptions.json`（主会话工作区未提交改动）里 `radio.css` 手写颜色 86 → 87，新增 1 处是右栏玻璃底 `rgba(255,255,255,0.05)` |
| Playwright `radio` / `radio-fallback` / `a11y` / `lane` project、`cargo test` | **未跑** | 结果以主会话后续门禁为准，见 `docs/lanes/GATES.md` |

本报告里所有「已核对」都只来自 `git show` / `git diff` / `grep` 只读检查，**没有跑过任何浏览器、构建或测试**。

## 需要修订 DESIGN.md 的条目

1. **§6.2 ⑥「调速器输入改为 GPU fence 延迟且阈值按实测帧间隔归一（真机未验证）」** → 建议改为：「优先 `EXT_disjoint_timer_query_webgl2` 的 `TIME_ELAPSED`（disjoint 样本丢弃、2s 未回报丢弃），扩展不可用时回落 GPU fence 延迟；升档需连续 240 个健康帧且距上次降档 >10s，升档落到 `RENDER_SCALE_STEPS` 的下一档而非 +0.1」。真机可用性仍未验证，需如实保留。
2. **§6.3 ⑥「『冻结即停止自动更新歌词』需另开开关，**未做**」** → 已做：「不自动换句」开关（fx 面板、`role="switch"`、持久化到 `localStorage`），开启后 `#lyric-line` 离开 polite live region 且卡片给出一行原因。
3. **§6.4 提交时机表** → 补两行：滚轮「预览 + 停止输入 150ms 后提交一次」、按下为相对拖动（不跳到指针位置）；并登记全局 `↑` / `↓` 音量 ±5%（焦点在调频盘 / 右栏 / 台单时不接管）。
4. **§6.2 ④ 词卡遮罩** → 补一句：右侧工具栏纳入同一求解器，目标 3:1（必要图形），程序化舞台 0.38、媒体底景下限 0.62。顶栏胶囊仍是固定 0.54，**未**纳入求解（R08 §2 建议纳入），需登记为差距。
5. **§2.3 命中区** → 登记 `input[type="range"]` 命中区 32px（视觉轨 4px / 滑块 14px 不变）。
6. **§1.2 / §6.2 顶栏** → 登记「墙上时间并入『定时关闭』胶囊、`aria-hidden`、以间隔号分隔」，并登记 `glass.ts` 不再把 `.top-clock` 当独立玻璃表面。
7. **§6.2 底栏** → 登记「FM 带只保留刻度 + 指针 + 频率读数三种元素，不画台点、不画发光播放头」。

## 需要别人配合

1. **native lane：`set_muted` 可选桥接变体。** 要做 `M` 静音必须按 DESIGN §7.1 的三个条件走：① 缺省不传 / 不发，旧宿主与旧正文可安全忽略；② 重新生成 `web/src/bridge.generated.ts` 并过 `task check:contracts`；③ 在 DESIGN §7.1 如实登记变体名与用途。`ui.ts:2025` 的 `emitMuted()` 已留好唯一落点，注释直接指向本文件这一节。
2. **i18n / web-ts lane：把 `RADIO_LOCAL_COPY`（`ui.ts:81`）的 5 条文案并入 `web/src/shared/i18n.ts`。** 现在是双轨：共享表里没有 `lyricHold` / `lyricReasonOffline` / `lyricReasonEmpty` / `volumeAnnouncement`，且 `applyLanguage()` 只在 `this.state` 存在时刷新原因行。
3. **主会话：跑 `web/tests/radio-round5.lane.spec.ts`（6 条）+ 既有 `radio` / `radio-fallback` / `a11y` 回归。** 第 1 条（右栏 ≥3:1）依赖真实媒体底景的 `backdropLuma`，第 5 条依赖 `EXT_disjoint_timer_query_webgl2` 在测试机上的可用性，两者都可能因环境而红。

## 未完成与风险

1. **lane 被超时杀死、未写报告、未完成自测**；6 条新用例从未跑过。
2. **提交信息与 diff 不一致**：「每帧 getError 移除」在本提交里没有任何对应代码改动（见上文核查），只有一条锁住既有行为的用例。若按提交信息验收会误以为本 lane 修了一个 bug。
3. **`emitMuted()` 是空方法 + `TODO` 注释（`ui.ts:2025`）。** 它是死代码：`web/tsconfig.json` 未开 `noUnusedLocals`，所以 `tsc --noEmit` 不会报，但它与「不留 placeholder」的约定冲突，要么等 `set_muted` 变体落地后接线，要么删掉。
4. **GPU 计时查询未验证**：`EXT_disjoint_timer_query_webgl2` 在目标 WebView2 上是否暴露、精度与开销如何，都没有实测；不可用时整条路径回落 fence 延迟（等于本条改动的一半不生效）。`pollGpuTimer()` 只在两个帧路径调用（`engine.ts:2006` / `2028`），视频帧路径（1052）与换档重绘（2079 / 2093）只开查询不收结果；每次换档把 `gpuQueryMsEwma` 置 null（2074 / 2091），换档后头几帧没有查询样本。
5. **右栏 3:1 求解有前提**：只有 `mediaBackdrop && backdropLuma !== null` 时才求解，否则恒 0.38（`ui.ts:570–579`）；顶栏胶囊 / 纯享胶囊 / 入场提示仍是固定 0.54，R08 §2 建议一并纳入，本 lane 未做。
6. **时间并入胶囊后屏幕阅读器读不到时间**（`aria-hidden="true"` 保留在 `#top-clock` 上），这是评审建议 2 的直接后果，需要确认可接受。
7. **底栏删掉台点后**，读者在调频带上不再能看到「哪里有台」，只能靠刻度 + 指针 + 读数；`#fm-needle` 的入场扫动（`radio.css:560` `fm-needle-sweep`）保留。
8. **代码注释里的 R08 编号与报告摘要对不上（待核实）**：`ui.ts:1690` 的「Relative drag (R08 #1)」——R08 摘要 #1 是右栏对比度，滚轮 / 按下跳台是 #2；`ui.ts` 原因行路径的「R08 #4」——R08 摘要 #4 是暂停时的舞台取向，歌词不可用原因对应的是摘要 #3 / §A4 与「金句卡 v3 · 不可用态」。不影响实现，但引用链需要修正。
9. **滑块 32px 命中区未在真机验证**（`radio.css:827` 只改了 `block-size`，视觉轨与滑块尺寸未变）。

## 规格增量登记

- **桥接**：**无。** 未改 `crates/core/src/bridge.rs`，未新增 `set_muted`（`M` 静音按裁决未做），未重新生成 `web/src/bridge.generated.ts`。
- **颜色令牌**：未改 `design/tokens/**`，未新增令牌。新增的 CSS 自定义属性只有运行时写入的 `--toolbar-glass-floor`（由 `ui.ts::applyCardGlassFloor()` 写，CSS 兜底 0.38）。新增 1 处手写颜色（右栏玻璃底 `rgba(255,255,255,0.05)`），已由主会话登记进 `design/slop-exemptions.json`（86 → 87）。
- **着色器**：无。未触碰 `web/src/radio/shaders/**`，`check-shader-origin` 仍绿。
- **新增门禁**：无。新增的 `web/tests/radio-round5.lane.spec.ts` 挂在既有 Playwright `lane` project 下。
