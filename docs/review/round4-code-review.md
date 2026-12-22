# 第四轮代码评审（round 4）

- 评审范围：`git diff 4b65205..HEAD`（13 条 lane 的全部改动，107 文件 / +15 656 −1 359）
- 评审方式：只读源码 + 逐文件读 diff；不改任何源码 / 测试 / 配置
- 复核命令（本次实跑）：`node scripts/check-shader-origin.mjs`（OK）、`node scripts/tokens-build.mjs --check`（OK）、`node scripts/check-token-drift.mjs --quiet`（OK）、`node scripts/check-generated-sync.mjs -- web/src/bridge.generated.ts web/src/tokens.generated.css web/dist`（字体二进制豁免生效；`web/src/tokens.generated.css` 在本 worktree 报 EOL-only drift，属本机检出状态，非本轮改动）
- 未复核：`cargo test`（core / desktop）、`npm run build`、Playwright 全部 project（时间预算外）。下文凡写「门禁声称」的都是引用 `docs/lanes/GATES.md` 的自述，不是本次复跑结果。

严重度口径：**P0 = 必须修**（按 DESIGN §9.3 可判否决放行）；**P1 = 应该修**（本轮或下一轮内）；**P2 = 可以留**（登记即可）。

---

## P0（必须修）— 2 条

### P0-1　「正在读」条是书页上的常驻播放条 + 计时胶囊，DESIGN 未修订，豁免只写在低优先级文档里

- 位置：`web/src/index.html:37-49`、`web/src/reader.css:196-197`、`web/src/reader.ts`（`showTtsBar` / `hideTtsBar` / `updateTtsBar`）、`crates/desktop/src/app/features.rs:840-888`
- 问题：书页在听书期间常驻一条 `position:fixed; bottom:16px` 的控制条，内含 6 个按钮（上一句 / 播放暂停 / 下一句 / 语速± / 关闭）、语速读数、睡眠倒计时 `mm:ss` 与提示行；只在 `tts_clear` 或 Esc 时消失，**不随失焦收起**。
- 契约冲突：
  - DESIGN §1.2 表格「书页 | 硬上限 4 | 正文含页眉章节名、单处页脚章节进度。菜单与工具为两个边缘触发位，默认隐去」，并写「激活后出现的次级工具失焦即退」。
  - DESIGN §1.2 氛围胶囊段末句：「**禁止另挂播放条、主题条、计时器或装饰胶囊。**」
  - DESIGN §5.2：「全书进度只有正文页脚一处。禁止第二处进度、常驻播放条、计时胶囊。」
  - 本轮 DESIGN v2.5 就地修订**没有**动 §1.2 的书页预算与这三句禁止；豁免只写在 `docs/UI_TRIAGE_CONTRACT.md` §7 N-08（「仅听书时出现，不计入书页 ≤ 4 常驻、不新增第二处进度、不进专注工具条」）。按 AGENTS §0 的优先级（DESIGN.md > docs/UI_TRIAGE_CONTRACT.md > AGENTS.md），契约文档不能给 DESIGN 的硬上限开口子。
- 证据：`web/src/reader.css:196` 无 `data-focus` / 失焦分支；`web/tests/tts.lane.spec.ts` 的三条用例都断言「条在听书期间保持可见」；`docs/lanes/tts.md` 与 N-08 都把「不计入预算」当既成事实。
- 建议修法（二选一，必须在同一轮里做完）：
  1. 改实现：把条挂进既有的边缘工具位（或失焦 / 停止操作后自动收起），睡眠余量只在边缘工具里显示，条本身不常驻；补一条「书页静止态可数项 ≤ 4」的实测。
  2. 改规格：在 DESIGN §1.2 与 §5.2 就地修订，写明「听书期间书页预算为 5，其中 1 项为正在读条（可关闭）」与「睡眠余量属于该条的子项，不另计」，并同步 §8 第 17 项的验收指令。
- 风险：按 DESIGN §9.3「主路径出现装饰噪音 … 均拒绝放行」，这一条在当前状态下不能判为已落地。

### P0-2　锁态下 `open_journey()` 仍然从磁盘读「写给明年」，且上锁时不清理旅程 / 手账派生缓存

- 位置：`crates/desktop/src/app/journey.rs:98`（`fs::read_to_string(self.journey_note_path())`）、`crates/desktop/src/app/mod.rs:3398-3443`（`invalidate_sensitive_state_on_lock`）
- 问题：`open_journey()` 在任何锁检查之前就把 `journey-next-year.txt` 读进 `journey.note_saved` 并 `set_value` 进输入框。`journey()` 渲染分支确实先判 `journal_locked`（`journey.rs:544`），所以锁态下不显示；但 DESIGN §5 写的是「**在取数、显示、异步返回与写出前复查当前锁**」——取数已经发生了。
- 连带：`invalidate_sensitive_state_on_lock()` 清了 20 多项手账 / AI 缓存，却**没有**清 `journey.note_saved`、`journey.note_input`、`journal_prompt_line`、`journal_draft_disk`；`save_journey_note()` 也没有锁复查（当前只能靠「锁态不渲染该段」间接挡住）。
- 证据：`journey.rs:88-116` 全文无 `journal_locked` 判断；`mod.rs:3398-3443` 全文无 `journey` / `journal_prompt_line` / `journal_draft_disk`；锁态用例 `locked_journal_renders_no_reading_data_on_the_journey_page` 只断言选择器不出现，测不到「取数」。
- 建议修法：`open_journey()` 开头加 `if self.store.state.journal_locked { /* 只渲染锁态面，不读盘、不建输入框 */ }`；`save_journal_note()` 与 `save_journey_note()` 同样加锁复查；`invalidate_sensitive_state_on_lock()` 追加清空上述四项。补一条「锁态进入旅程页不得触碰 `journey-next-year.txt`（用 mtime 或只读权限夹具断言）」的用例。
- 风险：按 DESIGN §9.3「隐私泄露 … 拒绝放行」。

---

## P1（应该修）— 7 条

### P1-1　专注模式下「正在读」条与专注底栏几何重叠

- 位置：`web/src/reader.css:81`（`#zen-bottom-bar{position:fixed;bottom:14px;left:50%;…;z-index:60}`）与 `:196`（`#tts-bar{position:fixed;left:50%;bottom:16px;…;z-index:57}`）
- 问题：两者都是 fixed、水平居中、贴底，垂直位置只差 2px；专注态下 zen 底栏（z 60）直接压在 tts 条（z 57）上，播放控件与翻页控件互相遮挡。N-08 写的「不进专注工具条」只做到不共用 DOM，没有做互斥。
- 建议：`html[data-focus="yes"] #tts-bar{display:none}`（专注态只留正文与单处进度，正好回到 §1.2 专注 ≤ 2），或把控件并入 zen 底栏的既有位；补一条专注态断言。

### P1-2　「正在读」条的可访问名称是硬编码双语，不随语言切换；a11y 门禁从不扫描它

- 位置：`web/src/index.html:37-49`（`aria-label="正在读 / Now reading"` 等 8 处）、`web/src/reader.ts`（`updateTtsBar()` 用 `'暂停朗读 / Pause reading'` / `'播放朗读 / Play reading'` 覆盖 aria-label 与 title）
- 问题：阅读面其它控件都在 `applyLocale()` 里按语言写 aria-label（`reader.ts:1605-1630`），新条完全没有接入；`updateTtsBar()` 每次都用双语覆盖，即使接入也会被立刻改回去。DESIGN §2.3「标题和提示只显示当前语言」+ 首行「简体中文与英语同等可用」+ §1.4「禁装饰双语眉题」。
- 测试反向固化：`web/tests/tts.lane.spec.ts` 把双语字符串断言为期望值（注释写「双语可访问名称」）；`web/tests/a11y.spec.ts` 全文没有 `tts`（条默认 `hidden`，axe 不看隐藏区），所以新增的最大的控件面**不在 a11y 门禁覆盖内**。
- 建议：条上所有名称走 `t()` / `applyLocale()`；`tts.lane.spec.ts` 改成分别用 `locale: 'zh-CN'` 与 `'en-US'` 断言单语；`a11y.spec.ts` 增加「tts_bar 可见」状态扫描。

### P1-3　睡眠定时开着时，宿主每秒重发 `tts_highlight`，web 侧每秒全文档搜句 + 重建高亮

- 位置：`crates/desktop/src/app/features.rs:840-888`（`TtsBarSync` 含 `sleep_remaining_secs`）、`web/src/reader.ts`（`case 'tts_highlight'` → `highlightTtsSentence()` → `applyTtsAnnotation()` 开头无条件 `clearTtsHighlight()`）
- 问题：`tts_sleep_remaining_secs()` 每秒变化 → 指纹每秒变 → 每秒重发一次完整 `tts_highlight`。web 侧 `allowScroll` 靠 `sentence !== ttsLastSentence` 挡住了滚动，但仍然每秒执行 `findSentenceInDocument()`（逐内容文档全文匹配）+ `clearTtsHighlight()` + 重建 SVG 注解，视觉上是高亮每秒闪一次。代码注释「同一句不会重复推（避免无谓的滚动与重排）」与实际行为不符。
- 建议：把 `sleep_remaining_secs` 从重发指纹里摘掉，改为独立的轻量命令（或让状态条自己按秒衰减）；或者在 web 侧对「句子未变」直接 early-return，不重跑查找与重建。

### P1-4　内嵌 13.8 MB CJK 字体在软件 GL 下让电台页主线程卡 20–25 s，只抬了测试超时

- 位置：`web/tests/radio.spec.ts:894-907`（注释与 `{ timeout: 60000 }`）、`web/src/radio/radio.css:1-46`（6 条 `@font-face`，`font-display:swap`）、`assets/fonts/*`（27.8 MB，不子集化）
- 问题：本轮自己实测「`ready` 在冷浏览器 0.5 s 落地，GPU 进程已预热时 20–25 s」，原因是内嵌字体解析后光栅化控制台标签。`font-display:swap` 只挡首帧，挡不住主线程在字体就绪后的重排 / 重绘。修复方式只有把 Playwright 的 `expect.poll` 超时抬到 60 s。
- 建议：做字体子集化（至少按实际用字 + 常用汉字表），或把电台控制台标签的字体族与正文分开（控制台用 UI 字体），或把字体预热移到 `requestIdleCallback`；补一条「电台页 `ready` ≤ 3 s」的实测而不是抬超时。

### P1-5　「读这一段」把示范书入库并写阅读史，与 DESIGN §3.1 冲突且未裁决

- 位置：`crates/desktop/src/app/shelf.rs:159-176`（`demo_passage_book_id` → `store.install_catalog_book`）
- 问题：DESIGN §3.1 原文「示范不计入书库和阅读史，加载真实书时不能拿它占位」；v2.5 就地修订如实登记了冲突但没裁决（`DESIGN.md` §3.1 v2.5 条 + `docs/UI_TRIAGE_CONTRACT.md` N-11「规格冲突未决」）。按 §9.1「未填证据位置…均不得判为通过」，N-11 的现状栏却写「已落地」。
- 建议：本轮给出裁决（core 提供「不入库、不写进度与划线」的临时示范会话，或明确接受入库并改 §3.1），并把 N-11 的状态从「已落地」改为「规格冲突未决」，别让下游按「已落地」验收。

### P1-6　宿主侧 TTS 控件分发、草稿去抖、旅程锁态三处「改了但没测」

- 位置：`crates/desktop/src/app/actions.rs:670`（`tts_pending_control`）、`crates/desktop/src/app/features.rs:566-590`（`handle_tts_control`）、`crates/desktop/src/app/mood_journal.rs:965-990`（`schedule_journal_draft_autosave`）、`crates/desktop/src/app/journey.rs:88-116`
- 问题：
  - `handle_tts_control`（6 个动作的分发 + 错误上抛）没有任何测试；`tts.lane.spec.ts` 只验到「web 发出 `tts_control`」，宿主收到后是否真的调 `TtsPauseResume` / `TtsRate` 没有回归。
  - 草稿去抖（800 ms、代数取消、`flush_journal_draft`）在 `if cfg!(test) { return; }` 下**完全不执行**，只有 `write/read/clear` 三个纯函数有测；「保存成条目 / 清空输入时 `settle_journal_draft` 顶掉未到期任务」这条并发路径没测。
  - P0-2 的锁态取数缺口没有任何用例。
- 建议：给 `handle_tts_control` 补 6 条动作映射用例（`ui-test`）；把去抖逻辑抽成不依赖 `cx.spawn` 的纯状态机（`DraftScheduler::on_input(now)` / `due(now)`）并单测；补锁态取数用例。

### P1-7　时间河流 0 档墨色 1.3:1，「是否必要图形」仍留给评审

- 位置：`crates/desktop/src/app/journey.rs:165-186`（`journey_tier_color(0)` = `blend_over(ink, 0.10, paper)`）、DESIGN §3.6「河流 0 档墨色（v2.5 裁决，如实登记）」
- 问题：§2.2 要求「必要图形 ≥ 3:1」。0 档格子与 1–3 档同形同尺寸、同一行连续排列，读者无法把它与「数据」区分开；DESIGN 把判定写成「若评审判定为必要图形，必须把 0 档提到 3:1」，等于把规格留空。
- 建议：本轮给出明确裁决并写进 §2.2（推荐：0 档改为「不画墨色、只画 1px 结构线」或提到 3:1 并接受密度感下降），不要留一句「若评审判定」。

---

## P2（可以留）— 11 条

| # | 位置 | 问题 | 建议 |
|---|---|---|---|
| P2-1 | `crates/desktop/src/soundscape.rs:690-697` | `ModalVoice::strike()` 先写 `self.spec = spec` 再等 5 ms release；release 期间 `excitation()` 用**新** spec 的 taps/amp + **旧** `excite_age/excite_len` 驱动**旧**模态组。正常间隔下 `excite_age >= excite_len` 所以无输出，但敲击间隔 < 约 15 ms 时会串音 | release 期间用旧 spec（把 `self.spec` 的赋值挪到 `begin()`），或 release 期间直接 `excitation()` 返回 0 |
| P2-2 | `crates/core/src/journey.rs:159-173` | `spine_colors()` 的 ink 回落分支直接用 `current.paper`，没有复核它对 `source.accent` ≥ 4.5:1；注释却写「书名永远 ≥ 4.5:1」 | 回落分支加一次 `contrast` 判定，不达标时退到 `source.paper` / 纯墨色 |
| P2-3 | `crates/desktop/src/quotecard.rs`（+2 033 行） | 三套模板 + 长图渲染 API 全部未接线（N-12 自述「不得判为通过」），只有 27 条单测、对比度未人工复算 | 留到接线轮再合，或本轮只留接口 + 一套模板；避免 2 000 行无人调用的渲染代码进主干 |
| P2-4 | `crates/desktop/src/soundscape.rs:1355-1400` | `with_mix_handle_and_signals_at_rate` 只有单测调用；生产三处（`app/mod.rs:2988`、`radio.rs:1916`、`radio.rs:3049`）仍走 44.1 kHz 默认 + rodio 重采样。DESIGN §8-19「任意设备采样率保持 1/f 与一致电平」在产品里不成立 | 要么在生产路径接上设备采样率，要么把 §8-19 的措辞改成「合成器支持任意采样率，当前宿主固定 44.1 kHz」 |
| P2-5 | `crates/desktop/src/main.rs:290-320` | `WindowState.display_uuid` 只写不读（恢复只做「完整落在某台显示器内」判定）；跨两台显示器的窗口每次重启都会回退居中默认 | 用 `display_uuid` 做首选显示器匹配，匹配失败再走 containment；或删掉该字段 |
| P2-6 | `crates/core/src/journal_prompts.rs:63-90` + `mood_journal.rs:1023` | `usable_lines` / `pick_prompt_line` 的 `seen` 参数在生产调用点永远是 `&[]`，「已提示过不再出现」是死路径；且只取最近 8 条候选，8 条全不合格时不会回落到更早的可用划线 | 持久化已提示 id（不进 state.json 的本地文件），或把 `seen` 参数删掉 |
| P2-7 | `web/src/reader.css:196-197` | `#tts-bar` 声明的 180 ms 进 / 出过渡是死代码（`hidden` 与 `is-visible` 同一帧切换，`display:none → flex` 不会过渡），且时长不遵 v2.5 令牌表（140 / 100 ms） | 与 `#jump-back` 一样用 `requestAnimationFrame` 加 class，或直接删掉过渡声明 |
| P2-8 | `AGENTS.md` §0.2（本轮新增） vs `crates/core/src/bridge.rs:336` | AGENTS 写「不新增变体」，本轮新增了 `BridgeEvent::TtsControl` 事件变体；DESIGN §7.1 登记为「可选事件变体」并引用 2026-12-19 裁决。两份同轮产物相互矛盾 | 同步 AGENTS §0.2 的措辞（允许「可选变体 + 三条件登记」），或把该变体降级为既有 `Escape` 之外的字段 |
| P2-9 | `Taskfile.yml:128-137`、`.github/workflows/ci.yml:145-149` | `RUST_MIN_STACK=8 MiB` 只抬测试线程栈。注释实测元素树需要 1.75–2.0 MB（debug 测试线程）；Windows 主线程默认 1 MB，release 是否安全没有量过 | 在 release 真机上量一次书页 / 公版馆渲染的栈深，或把渲染拆成更小的子树 |
| P2-10 | `web/src/index.html:47-48` | `#tts-bar-sleep` 是无 role 的 `<span>` + `aria-label`（AT 会忽略该名称）；`#tts-bar-hint` 限宽 26ch，中文提示（如「有一句没能合成，已跳过，继续往下读。」约 36ch）会被视觉截断 | 睡眠余量加 `role="timer"` 或改成文本标签；提示行改成 `max-width: min(26ch, 40%)` + 允许换行 |
| P2-11 | `crates/desktop/src/platform.rs:733-742`、`crates/desktop/src/app/shelf.rs:150-158` | ① reader 协议给 `fonts/` 发 `Cache-Control: public, max-age=3600`，应用升级后 WebView 可能继续用旧字体最多一小时；② `demo_passage_book_id()` 按**标题**匹配示范书，读者自己导入的同名书会被当成示范书打开 | ① 改成 `no-cache` + ETag，或把版本号放进 URL；② 改成按 catalog id / source 标记匹配 |

---

## 复核通过、无需改动的项（抽样）

- 桥接可选字段：`TtsHighlight` 的 6 个新字段全部 `serde default` + `skip_serializing_if` + `ts(optional)`，旧形状 JSON 仍可解析，单测覆盖缺省 / 全量 / 未知动作 / 多余字段四条（`bridge.rs:1480-1580`）。`parse_event` 白名单与拒收行为与登记一致。
- 字体路径：`embedded_font()` 是常量表精确匹配，`../../etc/passwd` 返回 `None`（有单测）；`web/test-server.mjs` 的 `/fonts/` 拒绝 `/`、`\`、`..`。`.glowbackup` 导出只打包快照 + `books/<id>/book.epub` + 封面，**不会**带上 `journal-draft.txt` / `journey-next-year.txt` / `window-state.json`（`diagnostics.rs:250-330` 逐文件白名单）。
- 密钥：`synthesize_with_config` 的错误串只含状态码 / reqwest 错误，不回显 API Key；TTS 失败提示不写日志。
- 着色器来源门禁：7 文件声明齐全、0 违规（本次实跑）。
- 生成物同步门禁：`check-generated-sync.mjs` 对 `attr/-text` 的解析与 `git ls-files --eol` 的实际输出格式一致（字段以空格填充、路径前只有一个 TAB），字体二进制豁免确实生效（本次实跑）。
- 0 FPS：环境光改为 `animation-timeline: --glow-scroll` + `timeline-scope`，减动 / `prefers-reduced-motion` 下 `animation:none`；定位脉冲改 4 级离散台阶；翻页 settle 走 `setTimeout`（帧时钟停摆也能释放）。Canvas2D 回退与 WebGL2 的暂停语义已对齐。

## 残余风险

- 13 条 lane 的门禁结论（core 213 passed、Playwright 103 passed 等）本次未复跑；P1-4 说明其中至少一条是靠抬超时变绿的。
- 旅程页的「原生窗口截图」「书脊竖排长书名观感」、窗口状态恢复的真机行为、GPU fence 调速器，Mica 材质，都仍标为未验证（`docs/UI_TRIAGE_CONTRACT.md` §7 放行条件已如实登记）。
