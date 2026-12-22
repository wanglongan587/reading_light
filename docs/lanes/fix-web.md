# fix-web lane（阅读面与电台评审修复）

分支：`pi-subagents/fix-web-5dde8c6-ae82-s0-t0`　范围：`web/src/{index.html,reader.css,reader.ts}`、`web/src/radio/{index.html,radio.css,ui.ts}`、`web/tests/{reader.spec.ts,a11y.spec.ts,radio.spec.ts,tts.lane.spec.ts,fix-web.lane.spec.ts}`。

## 做了什么

**1　P1-1 专注态隐藏「正在读」条**　`reader.css` 新增 `html[data-focus="yes"] #tts-bar{display:none}`；`fix-web.lane.spec.ts` 断言专注态条不可见，`a11y.spec.ts` 的 zen 状态也断言不可见。

**2　P1-2 / 规格 P1-2 名称走 locale**　`index.html` 删掉 8 处硬编码双语 `aria-label` / 6 处 `title`；`reader.ts` 新增 `syncTtsBarLabels()`，由 `applyLocale()` 与 `updateTtsBar()` 共同调用，只写当前语言（`t('正在读','Now reading')` 等），`updateTtsBar()` 不再覆盖成双语。`tts.lane.spec.ts` 改成 zh-CN / en-US 两条单语断言（含 title 与「不含另一语言」的反向断言）；`a11y.spec.ts` 新增 `tts-bar` 可见状态扫描（原门禁从不扫隐藏区）。

**3　P1-3 睡眠定时每秒重发不再重建高亮**　`case 'tts_highlight'`：句子未变且 `ttsActiveCfi` 仍在时直接跳过 `highlightTtsSentence()`，只跑 `updateTtsBar()`（睡眠余量仍是轻量 `textContent` 比较写）。`reflow()` 开头清 `ttsLastSentence`，版式变化后仍会重贴高亮。测试断言重发同一句后 `g.glow-tts-active` 是同一个 DOM 节点。

**4　P1-4 电台字体**　`radio/index.html` 删掉两条 `<link rel="preload" as="font">`；`ui.ts` 新增 `scheduleFontWarmup()`（首帧后两帧 + `requestIdleCallback`）预热内嵌霞鹜文楷；控制台 / 顶栏 / 右栏本来就走 `--font-ui`，只有 `#lyric-line` 用 `--font-editorial`（已复核全文件只有这一处）。**未解决**：预热后移并没有消除卡顿，见「未完成」。

**5　视觉·书页 高**　删掉 `#reading-progress`（`index.html` + `reader.css` 全部规则 + `reader.ts` 的元素与三处写值，`updateProgressBar()` 只剩 `--progress` 与专注底栏读数）。首次挂载改为 `#reader[data-boot="yes"]{visibility:hidden}`，`open()` 置位、`opened` 前与命令队列 `catch` 里清位，恢复完成前不把「半张标题」当首帧。

**6　视觉·书页 中**　`body::before/::after` 各 12px 纸色渐隐遮罩（fixed、`pointer-events:none`、强制颜色下关闭）；滚动条拇指改 `color-mix(in oklab,var(--ink) 22%,transparent)`（宿主与 iframe 注入样式各一处）并删掉 `scrollbarThumbColor()` 及其三处调用；`@supports not (scrollbar-color:auto)` 分支补 `::-webkit-scrollbar-button{display:none}` 去掉原生三角；删掉 `styles()` 里「首段 / 标题后段落不缩进」两条豁免，首段与其余段落统一 2em。

**7　视觉·命令面板**　面板本体是 Rust（`crates/desktop/src/app/modals.rs`），不在本 lane 文件内，**只做了 web 侧**：`radio/index.html` 的 ⌘ 图标换成放大镜（keycap 文字版会让 axe `label-content-name-mismatch` 变红，已回退）、`ui.ts` 给 `[data-shortcut]` 的 title 与 aria-label 追加 `Ctrl+K`、电台页 `bindGlobalShortcuts()` 接上 `Ctrl+K → open_palette`。

**8　视觉·电台**　左上角同一时刻只留一颗返回胶囊（有书时「返回阅读」，否则「回到书房」）；侧栏开关补可见文字（与 aria-label 同源，`aria-pressed` 状态文案），并从圆形改回胶囊；右栏 9 颗按钮逐个复核，`data-i18n-aria` / `data-i18n-title` 齐全、全部走 locale（评审说的「10 颗无标签」在源码里不成立，已复核）；`#stage-shell` 的工具栏列改成 `minmax(var(--toolbar-col,84px),auto)`，工具栏不绘制时舞台列宽不变，卡片居中基准统一。

**9　P2-7 / P2-10**　`#tts-bar` 过渡改走 v2.5 令牌（进入 140ms / 退出 100ms），`showTtsBar()` 用 `requestAnimationFrame` 加 `is-visible`，`hideTtsBar()` 退出 100ms 后再置 `hidden`；`#tts-bar-sleep` 加 `role="timer"`；`#tts-bar-hint` 改 `max-width:min(44ch,40%)` + `white-space:normal` + `overflow-wrap:anywhere`。

**10　规格 P1-4 顶栏空闲态**　`html[data-top-idle="true"] #top-bar{opacity:.80}` 删除；改为只给 `.top-btn > *` 与 `.top-clock`（自身没有 `backdrop-filter` 的子元素）降透明度，`#top-bar` 恒为 opacity 1，不再产生 backdrop root。测试断言空闲态 `#top-bar` 计算 opacity 为 1、子元素为 0.8。

## 验证证据

| 命令 | 结果 |
|---|---|
| `cd web && npm run build`（tsc --noEmit + esbuild） | 通过 |
| `npx playwright test --project=lane tests/fix-web.lane.spec.ts tests/tts.lane.spec.ts` | 8 passed |
| `npx playwright test --project=reader` | 51 passed / 1 failed（缩进体例那条，断言的是被我改掉的旧行为）→ 已改成新体例后单跑通过 |
| `npx playwright test --project=a11y` | 3 passed（含新增 `tts-bar` 状态扫描；期间修掉一处 `label-content-name-mismatch`） |
| `npx playwright test --project=radio-webgl` | 6 passed / 1 failed（`P1-13`，我把 60 s 降到 15 s 后失败）→ 恢复 60 s 后该用例单跑通过 |

环境说明：本 worktree 没有 `target/fixtures/`，reader 用例全部报 `book load` 500；按共享缓存约定建了 `target` → `E:/reading_light/target` 的目录联接（只读夹具）后全部正常。

## 未完成

1. **电台页 20–25 s 卡顿没有真正解决。** 删 preload + 首帧后预热只是把卡顿挪到首帧之后；本机 software GL 实测 `ready` 仍需 > 15 s（15 s 期限失败，恢复 60 s 后 `P1-13` 用例 21.5 s 通过）。`radio.spec.ts` 两处期限保持 60 s / 120 s，并在注释里写明实测与失败记录。真正的修法是字体子集化（`assets/fonts` 27.8 MB，native / 字体 lane）或让歌词卡在字体就绪前不排版。
2. **四处截图未做**（书页首帧、命令面板 9 项、专注 + 正在读、电台右栏）：时间预算用尽，且命令面板本体不在 web 侧。`target/fix-web-shots/` 不存在。
3. **命令面板的 5 项**（行高 79px 不压缩 + 滚动、选中高亮等高、「仪式」图标、占位符缩短、遮罩 30% + 关闭按钮只留「×」）全部在 `crates/desktop/src/app/modals.rs`，本 lane 无权改。
4. **调频态卡片居中基准**：web 侧已让舞台列宽与工具栏是否绘制无关，但评审看到的 42px 偏移具体由哪个状态引起没有复现出来（web 页面里没有任何状态会把 `#right-toolbar` 移出布局），需要 native lane 确认。

## 需要别人配合

- **native lane**：命令面板 5 项（见上）；确认电台「调频态」下右栏是否被宿主隐藏或 WebView 宽度变化；确认侧栏 / 面板里仍有「回到书房」入口（有书时顶栏不再显示该胶囊）；`TtsBarSync` 的 `sleep_remaining_secs` 仍建议从重发指纹里摘掉（web 侧已 early-return，但宿主每秒仍在发）。
- **字体 / typo lane**：内嵌 CJK 字体子集化，否则电台页主线程卡顿无解。
- **视觉基线**：`visual.spec.ts` 的书页 / 电台截图基线会因本轮改动（顶栏空闲态、滚动条拇指、纸色遮罩、返回胶囊、侧栏文字、字体预热时机）变化，需要在基线机重新生成；本 lane 未跑 `task test:visual`。
- **docs lane**：`docs/UI_TRIAGE_CONTRACT.md` 里「消除原生底栏与正文双重进度」现在在 web 侧成立（`#reading-progress` 已删）。
