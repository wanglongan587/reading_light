# 第四轮 · 规格与无障碍独立审计（round-4 spec audit）

审计对象：`git diff 4b65205..HEAD`（13 条 lane 合并 + 门禁 + 文档），分支 `pi-subagents/review-spec-54dc908-50fb-s0-t0`。
审计人：独立规格与无障碍评审，**只读源码**（本文件是唯一写入）。
判定口径：`DESIGN.md`（v2.4 首行 + v2.5 就地修订）> `docs/UI_TRIAGE_CONTRACT.md` > `AGENTS.md`；WCAG 2.2 A/AA。
结论四档：**满足 / 部分 / 不满足 / 无法验证**。「部分」= 规格与实现都在但有缺口或冲突；「不满足」= 声称的能力或条文在实现里找不到。

## 0　方法与证据边界

本轮实际执行（零依赖、可复跑，全部在本 worktree 内）：

| 命令 | 结果 |
|---|---|
| `node scripts/tokens-build.mjs --check` | exit 0，生成物与令牌真源一致 |
| `node scripts/check-contrast.mjs --quiet` | exit 0，218 对 / 9 套空间 / 0 failing / 65 令牌 0 未覆盖 |
| `node scripts/check-token-drift.mjs --quiet` | exit 0，70 槽位 0 漂移，1 个显式豁免 |
| `node scripts/check-shader-origin.mjs` | exit 0，7 文件 7 声明齐全、2 个自写 `sd*` 登记 0 腐烂、0 违规 |
| `node scripts/verify-skills.mjs --quiet` | exit 0，110 技能，新增/缺失/改写/异常 均 0 |
| `node scripts/check-generated-sync.mjs -- web/dist` | exit 0，`web/dist` 与 HEAD/index 逐字节一致，4 个 TTF 只做字节比对 |

其余为源码静态核对（`file:line` 均为本 worktree 的 `HEAD`）。

**未能独立复核**（因此相关「已验证通过」只按 `docs/lanes/GATES.md` 的自报计为「无法验证」）：本 worktree 没有 `web/node_modules`，`AGENTS.md` §6.2 禁止 `npm install` / `npm ci`，故未重跑任何 Playwright project（`a11y` / `reader` / `visual` / `radio-*` / `lane`）；未跑 `cargo`（磁盘与时限）；未做原生窗口截图。颜色对比度只覆盖**令牌对**（218 对），运行时派生色（旅程河流档位、封面 4% 阴影、书摘卡模板）不在任何门禁内。

## 1　① 逐条 lane「规格增量」是否落到实现

### 1.1 tooling（4 条）

| 增量 | 证据 | 结论 |
|---|---|---|
| 1 §1/§6.2 着色器来源声明 + `check-shader-origin.mjs` 为门禁 | 脚本存在；实跑 7/7 齐全 0 违规；DESIGN v2.5 §6.2 ① 点名该门禁 | 满足 |
| 2 治理节（AGENTS.md / DESIGN_REVIEW §7 / 修订传播） | `AGENTS.md` 新建；`docs/DESIGN_REVIEW.md` §7 新增；`Taskfile.yml` + `.github/workflows/ci.yml` 接线 | 部分 |
| 3 视觉基线机与机器指纹 | DESIGN_REVIEW §7 写明机器绑定与「CI 禁 `--update-snapshots`」，但**没有指定基线机、没有机器指纹** | 部分 |
| 4 命中区口径裁决记录（32/44 为准，24/48 为外部建议） | DESIGN §2.3 仍是「桌面 ≥32×32、触控 ≥44×44」，未写入该裁决记录 | 部分 |

- 增量 2 的缺口：`docs/DESIGN_REVIEW.md` §7 仍写「着色器来源 … **当前仓库有 4 个文件缺声明**，所以先不进 CI」——与实跑（7 文件声明齐全、0 违规）矛盾，属**文档失准**（P2-1）。
- 增量 1 的门禁至今**未接进 CI**（`ci.yml` 无 `check:shaders`），仅 `task check:shaders`；在声明已补齐后这已无技术理由（`design-gates` 是零依赖 job）（P2-2）。

### 1.2 radio-scenes（3 条）

| 增量 | 证据 | 结论 |
|---|---|---|
| 1 §6.2 场景数 15 → 26 加 `auto` | `crates/core/src/model.rs::valid_radio_scene` 27 项（含 `auto`）；`web/src/radio/index.html` 26 张 `preset-card`、27 个 `data-scene`；`fallback2d.ts` 的 `POINT_CLOUD_SCENES`(11) + `HEALING_SCENE_KINDS`(11) + 其余 4 = 26 | 满足 |
| 2 §6.2 默认舞台 `glow-night-talk → rain_glass` | `crates/desktop/src/radio.rs::station_default_scene` `"glow-night-talk" => "rain_glass"`；`fallback2d.ts:263` 同步；DESIGN v2.5 §6.2 ② | 满足 |
| 3 §6.2「共 15 场景」的旧表述未修 | DESIGN §6.2 原文仍写「共 15 场景加 `auto`」，v2.5 ① 以「场景数由…改为 26」明示取代 | 部分（P2-3） |

### 1.3 radio-bugs（7 条）

| 增量 | 证据 | 结论 |
|---|---|---|
| 1 §6.2 玻璃祖先链不得出现 `opacity<1`/`filter`/`mask`/`will-change:opacity` | `#stage-shell` 的 `opacity:1 + transition` 与非激活态 0.92 已删；DESIGN v2.5 §6.2 ③ 写入；**但 `web/src/radio/radio.css:174` `html[data-top-idle="true"] #top-bar{opacity:0.80}` 原样保留** | 部分（**P1-4**） |
| 2 §6.2 词卡遮罩 α = floor + 透光×0.16，floor 按底景求解 | `radio.css:71-72`（`--card-glass-floor:0.38` / `--card-glass-span:0.16`）、`radio.css:1603-1642`（程序化 0.38 / Canvas2D 0.58）；`ui.ts:89 requiredCardMaskAlpha()`、`ui.ts:452 applyCardGlassFloor()`；DESIGN v2.5 §6.2 ④ | 满足 |
| 3 §6.2 色散滤镜链 `url(#id) blur(10px) saturate(1.2)` | `web/src/radio/glass.ts:154` `url(#${b.id}) blur(10px) saturate(1.2)`；DESIGN v2.5 §6.2 ⑤ | 满足 |
| 4 §6.3 Canvas2D 回退与 WebGL2 对齐，「实现落差」删除 | `fallback2d.ts:160-162`（`AMBIENT_IDLE_TIME_SCALE=0.45` / `MIN_INTERVAL_MS=50`）、`:475 isAmbientIdle()`；DESIGN v2.5 §6.3 ⑤ | 满足 |
| 5 §6.1/§6.2 WCAG 2.2.2 静帧口径 | `ui.ts:408 applyFrozenState()`、`ui.ts:389` 时钟定时器；DESIGN v2.5 §6.3 ⑥ | 满足 |
| 6 §6.2 上下文属性与调速器口径 | `engine.ts:2413-2427`（`alpha:true` / `powerPreference:'default'` 注释与取值）、`:1784-1826`（fence + `gpuFrameMsEwma`）、`:541 sampleGlError()`；DESIGN v2.5 §6.2 ⑥ 已标「真机未验证」 | 满足（真机未验，已如实登记） |
| 7 顶栏空闲态 `opacity:0.80` 命中同一条但未改 | 同增量 1；DESIGN 未给该条豁免 | 不满足（**P1-4**，与增量 1 同源） |

### 1.4 typo（4 条）

| 增量 | 证据 | 结论 |
|---|---|---|
| 1 §2.3 内嵌字体（Lite v1.530 + Newsreader 16pt，27.8 MB，不子集化） | `assets/fonts/*.ttf` 4 个 + 2 份 OFL；`web/src/reader.css` 与 `web/src/radio/radio.css` 各 6 条 `@font-face`（实测各 6）；`web/dist/fonts/` 4 个文件就位；DESIGN v2.5 §2.3 | 满足 |
| 2 §2.4 排版纪律（`line-break: strict` / `text-spacing-trim: space-all` / `font-synthesis: none` / `font-kerning: normal` / `chws 0`） | DESIGN §2.4 表新增「排版纪律（v2.5 新增）」行；`reader.ts::styles()` 写入（lane 报告 + `typo.lane.spec.ts` 断言） | 满足（未独立复跑，见 §0） |
| 3 通用标点 U+2000-206F 归中文字体、拉丁区间归 Newsreader | DESIGN v2.5 §2.3 末句；`reader.css` 6 条 `@font-face` 的 `unicode-range` 分区 | 满足 |
| 4 `include_bytes!` 只内嵌一次，Web 协议与 `add_fonts` 共用 | `crates/desktop/src/platform.rs:86 EMBEDDED_FONTS`、`:106 EMBEDDED_EDITORIAL_FAMILY`；`app/mod.rs:1826 cx.text_system().add_fonts(...)`；DESIGN v2.5 §2.3 末句 | 满足 |

### 1.5 reader-motion（7 条）

| 增量 | 证据 | 结论 |
|---|---|---|
| 1 §6.3/§3.4.9 曲线令牌表 | `reader.css:12-15`（`--ease-out/--ease-move/--ease-exit/--dur-enter:140ms/--dur-exit:100ms`）；5 个浮层的基础态=退出参数、打开态=进入参数（`reader.css:70-135`）；DESIGN v2.5 §6.3 ① | 满足 |
| 2 §3.5 回退条 160ms → 140/100ms | `reader.css:91-92` 用 `--dur-exit/--dur-enter`；DESIGN v2.5 §3.5 ④ | 满足 |
| 3 §6.3 环境光改滚动驱动 | `reader.css:40-47`（`timeline-scope` + `scroll-timeline` + 唯一一条 `animation`）；`reader.ts:261-264 ambientScrollDriven`；`reader.css` 现存 `animation` 声明仅 3 处（1 条滚动时间线 + 2 条减动 `animation:none`） | 满足 |
| 4 定位脉冲改离散台阶 + 帧时钟释放 | `reader.ts:130-132 PULSE_STEP_ALPHAS/START_MS/MS`、`:1455-1458` 台阶规则、`:3672` 台阶推进；DESIGN v2.5 §6.3 ③ | 满足 |
| 5 翻页 settle 6% ≤120ms / 减动 ≤100ms | `reader.css:19`（`opacity 60ms`）+ `:193-194`（减动 `50ms linear`）；DESIGN v2.5 §6.3 ④ | 满足 |
| 6 微墨条几何 6 常量 | `reader.css:104`（`max-inline-size:min(92vw,520px)`、`flex-wrap`、`100ms` 退出）；DESIGN v2.5 §4.1 ③ | 满足 |
| 7 越界项仅记录（`scale(.98)` / `scale(1.16)`） | `reader.css:104` `scale(.98)`、`:152` `scale(1.16)` 仍在；DESIGN v2.5 §6.3 ⑦ 如实登记 | 满足（如实登记） |

- 残留：`reader.css:56` `.margin-mark::before` 仍声明 `transition:inline-size 140ms …`——`inline-size` 是几何属性，与本轮自己写入 DESIGN §6.3 ① 的「只动 `transform`/`opacity`/`clip-path`」冲突；hover 已改用 `transform:scaleX(1.4)`（`reader.css:154`），该声明已无触发源，属应删的残留（P2-4）。
- 同类：`.hl-dot`（120ms）与 `.margin-mark`（140ms）硬编码 `cubic-bezier(.22,1,.36,1)`，未走新令牌（P2-5）。

### 1.6 reader-a11y（7 条）

| 增量 | 证据 | 结论 |
|---|---|---|
| 1 §4.1 `Alt+M`/`Shift+F10` 进墨条、动作后还焦、出现时不抢焦点 | `reader.ts:1915`（两个快捷键）、`focusSelectionPill()`、`:359 returnFocusToSelection()`（临时 `tabindex="-1"` + `blur` 移除）；DESIGN v2.5 §4.1 ① | 满足 |
| 2 §4.1 `Alt+Shift+←/→/↑/↓` 选文、裸方向键不拦截 | `reader.ts:1923`、`extendSelectionByUnit()`；`:1943` 分页翻页分支仍只拦裸方向键；DESIGN v2.5 §4.1 ② | 满足 |
| 3 §3.2 `Shift+Ctrl+K`「我在哪」礼貌播报、不新增可见控件 | `reader.ts:1891`（排在 `Ctrl+K` 之前）、`announceWhereAmI()` → `#live-feedback`（`role=status`+`polite`+`atomic`）；DESIGN v2.5 §3.2 | 满足 |
| 4 §2.2 四色墨痕形状 + 强制颜色保留 | `reader.css:112-121`（`.hl-dot[data-color]` 圆/方/三角/菱形）、`:57-67`（`.margin-mark` 同形）、`:176-185`（`forced-colors` 描边）；DESIGN v2.5 §2.2 | 满足 |
| 5 §3.2 失败 `alert`+`assertive`+`atomic`、信息类 `status`+`polite` | `reader.ts:245-250 setStatus()`（role 与 aria-live 同步切换、先写属性再写文本）；`index.html:35` `#status` 恒带 `aria-atomic`；`:1039`/`:1657` 失败走 alert；DESIGN v2.5 §3.2 | 满足 |
| 6 §3.5 回退条悬停/聚焦暂停 + 「不再自动消失」开关 + 减动默认开 | `reader.ts:519-528`（`jumpBackDefaultPinned()` = `prefers-reduced-motion` **或** `theme.reduced_motion`）、`:531` 暂停判定、`:603-607` 切换与播报；`index.html:31` `#jump-back-pin[aria-pressed]`；DESIGN v2.5 §3.5 ①② | 满足（`theme.reduced_motion` 扩展已在 DESIGN 落字） |
| 7 §2.5.3 关闭按钮可访问名称必须含可见文字「×」 | `index.html:32/87`、`reader.ts:1607-1616`（`× 关闭回退条` / `× Close jump back bar` / `× 收起注脚`）；**DESIGN.md 只有 §2.1–§2.4，不存在 §2.5.3**，规则只落在 §3.5 ③ | 部分（P2-6） |

### 1.7 tts（4 条）

| 增量 | 证据 | 结论 |
|---|---|---|
| 1 §7.1 桥接登记（6 个可选字段 + `TtsControl` 可选事件，不升版） | `crates/core/src/bridge.rs:6 BRIDGE_PROTOCOL_VERSION = 1`；`web/src/bridge.generated.ts:10/12/22/34`（`TtsPlayState` / `TtsControlAction` / `tts_highlight` 可选字段 / `tts_control` 事件）；DESIGN §7.1 登记段 | 满足 |
| 2 §8 第 17 项补充（350ms 句间、预取、单段跳过、连续 3 段停、降级提示） | `tts.rs:15 DEFAULT_SEGMENT_GAP_MS=350`、`:19 MAX_CONSECUTIVE_FAILURES=3`、`:143 prefetch_index()`、`:112 FailureTracker`、`:353 synth_worker_loop`；DESIGN v2.5 §8 | 满足 |
| 3 §8 第 18 项补充（−12 dB、停后 1.2 s、600ms 斜坡未落地） | `tts.rs:25 DUCK_GAIN_DB=-12.0`、`:42 DuckEnvelope`；DESIGN v2.5 §8 明写「600 ms 压低斜坡未落地」 | 满足（如实登记） |
| 4 契约 §1「正在读」条按需出现、不计书页 ≤4、不新增第二处进度、不进专注工具条 | 落在 `docs/UI_TRIAGE_CONTRACT.md` §7 **N-08**；**`DESIGN.md` 全文没有任何「正在读」条 / `#tts-bar` 的视觉、交互、预算或无障碍条文**（仅 §7.1 提到它由桥接字段驱动） | 部分（P2-7） |

### 1.8 soundscape（5 条）

| 增量 | 证据 | 结论 |
|---|---|---|
| 1 §8 #19 事件间隔服从指数分布、密度不变 | `soundscape.rs:326 poisson_gap_frames()`；DESIGN v2.5 §8 第 19 项 | 满足 |
| 2 §8 #19 衰减由频率决定 | `soundscape.rs:334 bubble_damping()` / `:344`；DESIGN 同上 | 满足 |
| 3 §8 #19 风铃 5 模态、硬度=接触时长 | `soundscape.rs:570 Mode`、`:651 ModalVoice`、`:790 EarlyReflections`；DESIGN 同上 | 满足 |
| 4 §8 #19 粉噪任意采样率 1/f + 一致电平 | `soundscape.rs:374 PINK_TARGET_RMS`、`:386 PinkFilter`、`:445 impl`；DESIGN 同上 | 满足 |
| 5 与 R06 的分歧（琴音间隔：R06 建议对数均匀，实现取带 0.35 s 下限的指数） | `soundscape.rs` 琴音间隔实现；**DESIGN / GATES / 契约均未登记该分歧** | 不满足（P2-8） |

### 1.9 quotecard（6 条）

| 增量 | 证据 | 结论 |
|---|---|---|
| 1–6（明信片 1350×1080 横版、夜色调色板规则、长图 3–8 条硬约束、长图页脚无标语、单卡 300 字上限仍省略号截断、`SAFE_MARGIN_Y` 死常量） | `crates/desktop/src/quotecard.rs` 全部 API 存在且带 `#[allow(dead_code)]`；`grep render_template_png\|save_template_png\|render_long_png\|save_long_png crates/desktop/src/app/` **0 命中**（UI 未接线）；DESIGN 仅在 v2.5 头部把「书摘卡接线」登记为待实现；契约 N-12 明写「不得判为通过」 | 不满足（P2-9：6 条增量既未进 DESIGN 也未进契约，只有 lane 报告） |

### 1.10 shell（4 条）

| 增量 | 证据 | 结论 |
|---|---|---|
| 1 §6 窗口状态记忆落 `<store root>/window-state.json`（version 1 + 平台落差） | `crates/desktop/src/main.rs:21 WINDOW_STATE_FILE`、`:251 resolve_window_bounds()`、`:290 capture_window_state()`、`:384-425` 单测；**DESIGN.md 无任何窗口状态 / 壳层条文**；契约 N-14 有 | 部分（P2-10） |
| 2 §2.2 封面工艺（圆角 6px、阴影/暖晕各 ≤4%、锚点 `0xd8a65a`） | `shelf.rs::cover_craft()`（`rounded(px(6.))`、`.opacity(0.04)` ×2、`COVER_WARM_ANCHOR=0xd8a65a`）+ `cover_craft_opacity_and_shadow_stay_within_design_limits`；DESIGN v2.5 §2.2 | 部分（P2-11：`0xd8a65a` 不在 `design/tokens/**`，与 `AGENTS.md` §1.2「组件禁止硬编码单主题色」冲突） |
| 3 §2.2/§6.3 去材质总开关（主题减动 / `App::reduce_motion()` / `GLOW_EINK`） | `shelf.rs::cover_materials()` + `cover_materials_enabled()`（为假时不生成元素）；DESIGN v2.5 §2.2 | 部分（P2-12：DESIGN §2.2 要求材质「强制颜色下移除」，`crates/**` 全库 0 命中 `forced_color` / `high_contrast`，原生侧只能靠减动/eink 近似） |
| 4 §2.1 Mica 未上线（默认 Opaque） | `main.rs` 的 `env_flag("GLOW_MICA")` 开关、默认 Opaque；DESIGN v2.5 头部登记为待实现 | 满足（如实登记） |

### 1.11 journal（4 条）

| 增量 | 证据 | 结论 |
|---|---|---|
| 1 §5 锁态通知面 | DESIGN v2.5 §3.3 ⑤ 明写「待实现 … 本轮无通知实现，仅登记规格」 | 满足（如实登记） |
| 2 §3.3 草稿落 `journal-draft.txt`、不进 state/同步/备份/导出、锁态不读写 | `mood_journal.rs:280 JOURNAL_DRAFT_FILE_NAME`、`:283 JOURNAL_DRAFT_AUTOSAVE_DELAY=800ms`、`:909-950` 读写/清空/恢复、`:910/918/934/950/966/993/1026/1042` 锁态复查；DESIGN v2.5 §3.3 ③ | 满足 |
| 3 §3.3 提示语只来自本机最近真实划线、不联网不调用模型、无划线不显示 | `crates/core/src/journal_prompts.rs`（`OpenFlags::SQLITE_OPEN_READ_ONLY`、`memory_fts WHERE kind='highlight'`、`prompt_line_text(line, today, en)` 中英双分支）；DESIGN v2.5 §3.3 ④ | 满足 |
| 4 §2.3 书写区 17px、时间线 14px 待裁决 | DESIGN v2.5 §3.3 ② 明写「是否把时间线也提到 ≥16px 待裁决」 | 满足（如实登记） |

### 1.12 shelf-craft（5 条）

| 增量 | 证据 | 结论 |
|---|---|---|
| 1 §1.2 首启零遮罩 + 就地隐私便签、选空间移出首启 | `modals.rs:146-147`（`first-run-privacy-note`）；`welcome-onboarding-overlay` 仅剩测试断言（`modals.rs:3422`、`shelf.rs:4551`）；DESIGN v2.5 §1.2 | 满足 |
| 2 契约 §1 的 D 从 `welcome-onboarding-overlay` 改为 `first-run-privacy-note` | `docs/UI_TRIAGE_CONTRACT.md` §7 N-11 | 满足 |
| 3 §1.2/§3.1 空库 6 项 / 首启 6 项 | `shelf.rs:4581-4613 shelf_first_screen_stays_within_six_operations`（空库 4 按钮 + 菜单 + 示范卡 = 6；首启 4 按钮含便签关闭 + 菜单 + 示范卡 = 6）；DESIGN v2.5 §1.2 | 满足 |
| 4 §3.1「示范不计入书库」与空库「读这一段」会入库的冲突 | DESIGN v2.5 §3.1 就地修订**如实登记冲突**并指向 GATES 裁决；契约 N-11 同；实现仍会入库 | 部分（冲突已登记未解，属已知差距，非本轮可判失败） |
| 5 §3.1 公版馆「今晚想被怎样对待」四入口（不占书房预算、只过滤不重排） | `shelf.rs` `TonightPick` / `TONIGHT_PICKS` / `tonight_pick()` / `catalog-tonight-bar`；`shelf.rs:4618 tonight_pick_lists_only_its_mapped_books_and_toggles_back`；DESIGN v2.5 §1.2 末句 + 契约 N-10 | 满足 |

### 1.13 journey（7 条）

| 增量 | 证据 | 结论 |
|---|---|---|
| 1 §3.3 手账「更多」第二行新增「阅读旅程」，第一行仍两个 | `mood_journal.rs:1962-1963 journal-open-journey`（在 `discovery_row` 内）；第一行 `journal-more-primary-row` 仍只有 `journal-toggle-calendar` + `journal-header-breathing`；DESIGN v2.5 §3.3 ① | 满足 |
| 2 §8 新增第 35 项 | DESIGN §8 第 35 行 + §3.6 | 满足 |
| 3 河流坐标轴口径（一自然月一行） | DESIGN §3.6「时间河流口径（v2.5 裁决）」；`journey.rs::journey_river()` 按月分行、96px 月份标签 | 满足 |
| 4 句子墙取最近 12 条（时间倒序） | `crates/core/src/journey.rs::recent_sentences()`（按 `date_prefix` 倒序、`truncate(limit)`）；DESIGN §3.6 | 满足 |
| 5 开头句零数字 | `journey.rs::journey_opening()` 文案无任何计数；`crates/core/src/journey.rs:359 opening()` 只取读者原句；DESIGN §3.6 | 满足 |
| 6 「写给明年」落本机文件 | `journey.rs::journey_note_path()` = `<store root>/journey-next-year.txt`；DESIGN §3.6 | 满足 |
| 7 书脊配色回落规则（对当前纸面 <3:1 回落当前 accent） | `crates/core/src/journey.rs::spine_colors()` + `spine_colors_keep_ink_readable_against_the_fill`；DESIGN §3.6 | 满足 |

## 2　② DESIGN 硬约束

| 约束 | 声称 | 证据 | 结论 |
|---|---|---|---|
| 首屏预算 · 书房 ≤6 / 首启 ≤6 | 空库 6、首启 6 | `shelf.rs:4581-4613` 逐项计数断言（4 按钮 + 菜单 + 示范卡）；`import_btn` 已改按需构造（`shelf.rs:1729-1738` 在 `hero_card_present` 分支内） | 满足 |
| 首屏预算 · 书页 ≤4 | 「正在读」条按需出现、不计常驻 | `#tts-bar` 缺省 `hidden`，仅 `tts_highlight` 驱动时 `showTtsBar()`；契约 N-08 | 满足（DESIGN 无条目，见 P2-7） |
| 首屏预算 · 手账 ≤5 / 锁态 ≤3 | 旅程入口在「更多」抽屉第二行 | `mood_journal.rs:1962`；契约 N-09「不新增手账首屏常驻项（手账仍 ≤5）」 | 满足 |
| 0 FPS · 阅读面 | 环境光滚动驱动、其余动效用户触发 | `reader.css` 只有 1 条 `animation`（`glow-ambient-drift` + `animation-timeline:--glow-scroll`）；`reader.ts` 无 `setInterval`，`requestAnimationFrame` 仅 4 处且均由用户动作触发（`reader.ts:568/1147/2068/3676`） | 满足 |
| 0 FPS · 旅程页 | 静止态 0 FPS，仅页面切换淡入 | `crates/desktop/src/app/journey.rs` 全文 0 命中 `set_interval` / `set_timeout` / `Timer` / `spawn` / `request_animation` / `animation`；`cx.observe(&input)` 只在输入变化时 notify | 满足 |
| 0 FPS · 电台 | 暂停时慢呼吸是 §6.3 明示唯一例外 | `fallback2d.ts:160-162`、DESIGN v2.5 §6.3 ⑤ | 满足 |
| 禁止项 · 零绩效/排名/编号/连胜/徽章 | 旅程页零绩效 | `journey.rs:675-686 FORBIDDEN`（12 词）+ `journey_text/journey_copy` 唯一出口 + `:774` 逐条否定；渲染函数内无任何计数变量 | 满足（断言保真度见 P2-13） |
| 禁止项 · 成功 Toast / 庆祝动效 | 无 | 旅程用既有 `set_notice`（`mod.rs:3287`，原生内联通知条，与「已移除这条书签。」同一形态），非 Toast；无动效 | 满足（形态需主会话确认） |
| 禁止项 · emoji / 宠物 / 装饰双语眉题 / 运营横幅 | 无 | 新增文案逐条核对无 emoji；标题单语言（`journey_section_title(zh,en)` 走 `tr()`） | 满足 |
| 圆角 6–8px | 纸面圆角 | 封面 `rounded(px(6.))`；旅程卡片 `rounded(px(8.))`（`:388`/`:470`）、空态/锁态 `rounded_lg()`；**旅程书脊 `rounded(px(4.))`（`journey.rs:254`）低于 6–8px** | 部分（P2-14） |
| 阴影 ≤4% / 仅装订侧一条 | 封面 | `cover_craft()` 阴影 0.04、暖晕 0.04；`cover_craft_opacity_and_shadow_stay_within_design_limits` 断言 | 满足 |
| 对比度（正文 ≥7 / 辅助 ≥4.5 / 必要图形 ≥3） | 令牌对全绿 | `check-contrast` 218 对 0 failing；`check-token-drift` 0 漂移。**门禁不覆盖运行时派生色** | 部分（见下） |
| 对比度 · 旅程河流 | 1–3 档自校验 ≥3:1，0 档约 1.3:1 判为非必要图形 | `journey.rs:165-181 journey_tier_color()`：1–3 档 `while contrast < 3.0 { alpha += 0.04 }`，0 档固定 `blend_over(ink, 0.10, paper)`；DESIGN §3.6 如实登记 1.3:1 与「若判定为必要图形必须提到 3:1」 | 部分（已登记；本审计不推翻「非必要图形」裁决，但 0 档与 1 档的可见差是本图唯一的信息轴，需人工眼验） |
| 字体只有两套角色 | 无第三套 | 旅程用 `display_font()`（`mod.rs:2372`，实为 `ui_font()` 或主题字体）、`editorial_font()`、`ui_font()`；内嵌只加 `LXGW WenKai Lite` + `Newsreader 16pt` 两个家族 | 满足 |
| 颜色走令牌 / 禁硬编码单主题色 | 封面暖晕锚点 | `COVER_WARM_ANCHOR = 0xd8a65a` 在 `design/tokens/**`、`tokens.generated.*` 中 0 命中；DESIGN v2.5 §2.2 明确「不随主题」，`AGENTS.md` §1.2 明确「组件禁止硬编码单主题色」 | 部分（P2-11，两份同轮文档互相矛盾） |
| 桥接 v1 冻结 | 只追加可选字段/可选变体，不升版 | `bridge.rs:6` 仍为 1；6 个字段全部 `serde default` + `skip_serializing_if`；`bridge.generated.ts` 同步；契约零漂移 | 满足 |

## 3　③ WCAG 2.2（A/AA）

| 条目 | 声称 | 证据 | 结论 |
|---|---|---|---|
| 2.1.1 键盘可达 · 墨条 | `Alt+M` / `Shift+F10` 进墨条 | `reader.ts:1915` + `focusSelectionPill()`；`reader-a11y.lane.spec.ts` 覆盖 | 满足 |
| 2.1.1 键盘可达 · 键盘选文 | `Alt+Shift+方向键` 逐词/逐行 | `reader.ts:1923` + `extendSelectionByUnit()`；裸方向键不被拦截（`:1943` 仅分页翻页分支） | 满足 |
| 2.1.1 键盘可达 · 「正在读」条 | Tab 可达、Esc 关闭 | 6 个按钮均为原生 `<button>`，无 `tabindex="-1"`；但见 P1-1 | 部分（**P1-1**） |
| 2.1.1 键盘可达 · 旅程页 | 句子卡整卡可点 + 卡内「回原文」按钮 | 卡片 `on_click` 挂在 `v_flex`（不可聚焦、不可键盘触发），但卡内 `Button` 提供等价键盘路径 | 满足（备注：整卡点击是仅指针的冗余热区） |
| 2.1.2 无键盘陷阱 | 墨条/注脚卡 Esc 可退 | `reader.ts:1892-1913`；**听书时 Esc 被状态条抢占** | 部分（**P1-1**） |
| 2.4.3 焦点顺序 / 焦点归还 | 动作后焦点回选区起点 | `reader.ts:359 returnFocusToSelection()`（临时 `tabindex="-1"`，`blur` 移除）；注脚卡关闭后 `footnoteBtn.focus()` | 满足 |
| 2.4.7 焦点可见 | 2px 焦点环不改布局 | `reader.css:129/185/202`（`.hl-dot` / `.margin-mark` / `#jump-back-*` / `.tts-bar-btn` 的 `:focus-visible{outline:2px …}`）；强制颜色下用 `Highlight`（`:185`、`:215`） | 满足 |
| 2.5.3 标签含名称 | 关闭钮名称含「×」 | `index.html:32/87` + `reader.ts:1609-1618`（`× 关闭回退条` / `× Close jump back bar` / `× 收起注脚`）；axe 仍报 `label-content-name-mismatch` incomplete（lane 报告如实记录） | 满足（incomplete 未消，已登记） |
| 2.5.8 目标尺寸 | 桌面 ≥32×32、触控 ≥44×44 | `#jump-back-go/-close/-pin` `min-block-size:32px`（`reader.css:94-96`）、`@media (pointer:coarse)` 44（`:159`）；`.tts-bar-btn` 32 / 44（`reader.css:199/211`）；`.hl-dot` / `.margin-mark` 32 / 44（`:110/55/157`）；a11y 门禁显式启用 `target-size` 并断言其真的运行（`a11y.spec.ts:179/203/300`） | 满足（web 面）。旅程页原生按钮未做几何断言 → 无法验证 |
| 2.2.2 暂停/停止/隐藏 | 阅读面无自动持续动画；静帧同时停时钟 | `reader.css` 唯一 `animation` 为滚动时间线；`ui.ts:408 applyFrozenState()` + 时钟定时器停止；DESIGN v2.5 §6.3 ⑥ | 满足 |
| 2.3.1 三次闪烁 | 脉冲 1.5 s 单次、settle 6% 溶解 | `reader.ts:130-132` 四级台阶、`reader.css:19` 60ms | 满足 |
| 1.4.1 颜色不是唯一提示 · 墨痕 | 四色各有形状 | `reader.css:112-121`、`:57-67`；强制颜色下 `filter:drop-shadow(0 0 1px CanvasText)` | 满足 |
| 1.4.1 颜色不是唯一提示 · 回退条开关 | `aria-pressed` 双向可切换 | `index.html:31` + `reader.ts:523-527`；**可见态只有 `color:var(--accent)`（`reader.css:97`），无图标/下划线/底色/文案变化**；播报走 `announceLive`（仅读屏） | 部分（**P2-15**） |
| 1.4.3 对比度（文本） | 令牌对全绿 | `check-contrast` 218 对 0 failing；词卡遮罩按实测底景求解到 ≥4.5:1（`ui.ts:89`） | 满足（令牌层）；新派生色不在门禁内 |
| 1.4.11 非文本对比度 | 焦点/边界/必要图形 ≥3:1 | 河流 1–3 档自校验 ≥3:1，0 档 1.3:1 判为非必要图形（DESIGN §3.6 登记）；`#tts-bar` 边框 `ink 14%`（与既有浮层同口径） | 部分（0 档，见 §2） |
| 4.1.3 状态消息 | 失败 `alert`+`assertive`+`atomic`，信息类 `status`+`polite` | `reader.ts:245-250`、`:1039`、`:1657`；`index.html:35/58`；`#tts-bar-hint` `role=status`+`polite` | 满足 |
| 4.1.2 名称/角色/值 | 新控件均有角色与名称 | `#tts-bar role=toolbar` + 6 按钮 `aria-label`；`#jump-back-pin aria-pressed`；`#status` / `#live-feedback` 角色齐备 | 部分（名称语言，见 **P1-2**） |
| 1.3.1 信息与关系 / 章节 iframe | `frame-title-unique` serious incomplete（两枚 iframe 同标题） | lane 报告如实登记为「需别人配合」；本轮未修 | 不满足（**P2-16**，已知缺口） |
| 3.1.1 语言 | 正文 `lang` 随语言切换 | `reader.ts:1599` `document.documentElement.lang`；**EPUB 内容文档 `lang` 注入未做**（lane 明列【已放弃】，R19 P0-5） | 不满足（P2-17） |
| 门禁覆盖 | a11y 门禁升级为状态驱动 + `wcag22aa` + incomplete 单独成表 | `a11y.spec.ts:26 WCAG_TAGS`、`assertGate()`（critical/serious 必为 0，未登记的 moderate/minor 也失败）、`printIncompleteTable()`；**只跑 `locale:'zh-CN'`（`:62`/`:92`），且状态驱动扫描为 selection-pill / margin-markers / footnote-card / jump-back / zen-bars，不含 `#tts-bar`** | 部分（**P2-18**） |

## 4　④ 中英文案双语同步与冗余词

| 项 | 证据 | 结论 |
|---|---|---|
| 新增 Rust 文案中英成对 | 旅程全部走 `journey_copy(zh,en)` / `self.tr(zh,en)`（含占位符 `journey.rs:84-93`、错误 `:139-143`、空态 `:627`）；`journal_prompts::prompt_line_text(line, today, en)` 中英 6 个分支；首启隐私便签 `modals.rs:174-177` 的 `tr()` 中英齐备（含「知道了 / Got it」）；shelf-craft 三条路径 | 满足 |
| 新增 web 文案随语言切换 | `applyLocale()`（`reader.ts:1597-1666`）覆盖 `#jump-back` / `#fn-close` / `.hl-dot` / 墨条 / 注脚 / 专注按钮；**未覆盖 `#tts-bar` 的 8 个 `aria-label` 与 6 个 `title`** | 不满足（**P1-2**） |
| 「正在读」条标签 | `index.html:37-56` 全部写成 `中文 / English` 并列；`reader.ts:3415` 播放/暂停标签同样并列；`tts.lane.spec.ts:111-115/165` 把并列串断言锁死 | 不满足（**P1-2**） |
| tts 状态提示 | `tts.rs:667`「合成稍慢，这一句正在准备…」、`:733`「朗读已停止」、`:753`「有一句没能合成，已跳过，继续往下读。」**只有中文**，经 `features.rs:863/880` → `tts_highlight.hint` → `#tts-bar-hint`（可见、`role=status`） | 不满足（**P1-3**） |
| 电台三场景 i18n | `web/src/shared/i18n.ts` 中英各 3 组 name/desc（`:281-286` / `:450-455`） | 满足 |
| 冗余词「你可以 / 请 / 即可」 | 新增可见文案里 0 命中（`git diff` 全量 `+` 行扫描：仅注释与文档命中「即可」） | 满足 |
| 冗余词 · 英文 `you can` | 本轮新增/改写的回退条播报保留 `you can`：`reader.ts:574-575`「Jumped. The jump back bar stays open so you can return to where you were.」/「Jumped. You can return to where you were for 15 seconds.」——与 shelf-craft 本轮采用的 GOV.UK / Microsoft「删 you can」口径不一致 | 部分（P2-19） |
| 未动的既有冗余 | shelf-craft 自报「书海 / OPDS 视图里的『即可 / 请 / 也可以』未动」 | 遗留（已知） |

## 5　⑤ 是否把 AI 生成内容当成读者自己的话

| 面 | 证据 | 结论 |
|---|---|---|
| 旅程「一句话开头」 | `crates/core/src/journey.rs:359-380 opening()`：只从 `state.books[].highlights` 取**读者自己最早的**真实划线（要求非空 + `valid_cfi`），无模型、无网络、无预写文案；零数据退到中性句 `JourneyOpening::Trace` | 满足 |
| 手账空态提示 | `crates/core/src/journal_prompts.rs`：只读打开本机 `glow.db`，`SELECT … FROM memory_fts WHERE kind='highlight'`，不联网、不调用模型；日期不可解析时退回「你划过的这一句」，不编造「昨天」 | 满足 |
| 旅程句子墙 / 书脊墙 / 时间河流 | 全部来自 `State` 的 `highlights` / `books.finished_at` / `reading_sessions`，无生成内容；`journey_prompts` / `journey` / `journal_prompts` 三个新文件对 `ai_` / `model` / `llm` / `共读` 的命中均为 0（仅 `crate::model` 路径） | 满足 |
| 书摘卡模板与长图 | 只画读者划线原文 + 书名/作者 + 空间名；邮戳不写日期/编号/面值，地址线为空 | 满足 |
| 听书状态条 | 显示的是书内当前句原文（`cmd.text`），非生成内容 | 满足 |
| 反例扫描 | 本轮新增文案中未发现以读者口吻呈现的模型输出（旅程页明确避开「AI 生成的总结」，并把「不做 AI 总结」写进 `journey.md` 的理由表） | 满足 |

## 6　问题清单（P0 / P1 / P2）与修法

**P0：无。** 未发现阻断级（数据丢失、隐私泄露、门禁被绕过、契约破坏）问题。

### P1（须在下一轮修）

**P1-1　听书时 Esc 语义被状态条劫持（键盘 / 焦点）**
证据：`web/src/reader.ts:1892-1899` —— `onKey` 的 `Escape` 分支**先**判 `ttsBarVisible`，命中即 `preventDefault()` + `sendTtsControl('close')` + `hideTtsBar()` + `return`，把注脚卡（`:1900`）与微墨条（`:1908`）的 Esc 关闭路径挡在后面；`crates/desktop/src/app/features.rs::handle_tts_control` 的 `Close => Action::TtsStop`。
后果：① 听书期间注脚卡与微墨条**无法用 Esc 关闭**（DESIGN §7.1「`Esc` 先处理本地层再转 `escape`」被破坏）；② 读者按 Esc 想收起浮层时会**停止朗读**。
修法：把 `ttsBarVisible` 分支移到注脚卡 / 微墨条之后；或 Esc 只 `hideTtsBar()`（收起但不停止朗读），停止交给 `×`。

**P1-2　「正在读」条的名称与提示不随语言切换，且被测试锁死（双语 / 4.1.2）**
证据：`web/src/index.html:37-56`（8 个 `aria-label`、6 个 `title` 全为「中文 / English」并列）；`web/src/reader.ts:3415`（播放/暂停标签并列）；`applyLocale()`（`reader.ts:1597-1666`）未涉及 `#tts-bar`；`web/tests/tts.lane.spec.ts:111-115/165` 断言并列串。
后果：英文界面下读屏与悬停提示同时念/显示两种语言；违反 DESIGN §2.3「标题和提示只显示当前语言」与项目既有惯例（`#jump-back` / `#fn-close` / `.hl-dot` 均随语言切换）。
修法：`applyLocale()` 内按 `isEnglish()` 写 `#tts-bar`（toolbar）、6 个按钮、`.tts-bar-rate`（group）、`#tts-bar-rate`（output）、`#tts-bar-sleep` 的 `aria-label` + `title`；`updateTtsBar()` 改用 `t()`；同步改 `tts.lane.spec.ts` 的 6 条断言。

**P1-3　听书三条新提示只有中文（双语）**
证据：`crates/desktop/src/tts.rs:667`、`:733`、`:753`（新增行，见 `git diff`）；经 `app/features.rs:863/880` 的 `hint` 字段进入可见的 `#tts-bar-hint`。
修法：`TtsExtra.hint` 改带 `(zh, en)` 或按宿主 locale 生成；`tts.rs:730` 的 `s.error` 与 `:695/698` 的错误串一并双语（基线已缺，本轮新增的 3 条不应再欠）。

**P1-4　顶栏空闲态 `opacity:0.80` 与本轮新写入的 DESIGN §6.2 ③ 直接冲突**
证据：`web/src/radio/radio.css:174-177`（`html[data-top-idle="true"] #top-bar{opacity:0.80}`，基线已有，本轮未改）；同文件 `:155-158` 的注释已写明「Never give the shell (or any glass ancestor) opacity < 1 …」，而 33 行后同一文件就违反它；DESIGN v2.5 §6.2 ③ 把该约束升为条文。`#top-bar` 是 `.top-btn` 玻璃胶囊的父元素 → 空闲 4s 后胶囊静默失去 `backdrop-filter`（与 `#stage-shell` 已修掉的 bug 同型）。
修法（二选一）：① 按 radio-bugs 已给方案改成对子元素降透明度或去掉变暗；② 把 §6.2 ③ 的适用范围明确写成「舞台玻璃（`#stage-shell` 及其后代）」并把顶栏登记为已知例外。不得两处都留现状。

### P2（应登记或顺手修）

| 编号 | 问题 | 证据 | 修法 |
|---|---|---|---|
| P2-1 | `docs/DESIGN_REVIEW.md` §7 写「当前仓库有 4 个文件缺声明」，实跑 7/7 齐全 | 实跑 `check-shader-origin` exit 0 | 改该行；并把 `check:shaders` 并入 `design-gates`（P2-2） |
| P2-2 | 着色器来源门禁在声明补齐后仍未进 CI | `.github/workflows/ci.yml` 无 `check:shaders` | 加进零依赖的 `design-gates` job |
| P2-3 | DESIGN §6.2 仍保留「共 15 场景加 `auto`」的旧句 | DESIGN §6.2 原文 + v2.5 ① | 删旧句或加删除条件 |
| P2-4 | `.margin-mark::before` 仍声明 `transition:inline-size`（几何属性） | `web/src/reader.css:56` | 删除该声明（hover 已走 `transform`） |
| P2-5 | `.hl-dot` / `.margin-mark` 硬编码曲线与 120/140ms，未走 v2.5 令牌 | `reader.css:55/110` | 改用 `--ease-out` / `--dur-enter` |
| P2-6 | reader-a11y 增量 7 指向的「§2.5.3」在 DESIGN 中不存在 | DESIGN 只有 §2.1–§2.4 | 在 §2.3 控件表补一条通用规则，或改写增量指向 §3.5 ③ |
| P2-7 | 「正在读」条只在契约 N-08，DESIGN 无视觉/交互/预算/无障碍条文 | `grep 正在读 DESIGN.md` 仅 §7.1 一处 | 在 DESIGN §3.2 或 §2.2 补一条（含 180ms 与令牌表的冲突，见 P2-20） |
| P2-8 | soundscape 与 R06 的琴音间隔分歧未登记 | `soundscape.md` 规格增量 5；DESIGN §8 只写 4 条 | 写进 DESIGN §8 第 19 项或 GATES 待裁决 |
| P2-9 | quotecard 6 条规格增量既未进 DESIGN 也未进契约；API 死代码 42 处 `#[allow(dead_code)]` | `quotecard.md`；`grep app/ 0 命中` | 登记为「未上线」或随接线一起清理 |
| P2-10 | 窗口状态记忆无 DESIGN 条文 | `grep window-state DESIGN.md` 0 命中 | 在 DESIGN §6 补壳层小节（含 Windows 平台落差） |
| P2-11 | 封面暖晕锚点 `0xd8a65a` 不在令牌真源，与 `AGENTS.md` §1.2「禁硬编码单主题色」冲突 | `design/tokens/**` 0 命中；DESIGN v2.5 §2.2 允许 | 二选一：加为令牌，或在 AGENTS §1.2 写明该例外 |
| P2-12 | 原生侧无强制颜色通道，封面材质「强制颜色下移除」只能靠减动/eink 近似 | `crates/**` 0 命中 `forced_color` / `high_contrast` | 登记为平台落差 |
| P2-13 | 零绩效断言记录了未渲染的完整书名（`journey.rs:244` 先记整条标题，再只渲染截断后的 7 字 + `…`） | `journey.rs:244` 注释自陈 | 断言只应覆盖真实渲染文本；改为记录实际渲染的字符序列 |
| P2-14 | 旅程书脊圆角 4px 低于 DESIGN §2.2 的 6–8px | `journey.rs:254 rounded(px(4.))` | 提到 6px，或在 §3.6 登记「书脊是图形不是纸面」 |
| P2-15 | `#jump-back-pin` 的按下态只有颜色变化（1.4.1） | `reader.css:97`；播报走 `announceLive`（仅读屏） | 加图标 / 下划线 / 底色或文案变化 |
| P2-16 | `locate` 之后两枚章节 iframe 标题相同（`frame-title-unique` serious incomplete） | reader-a11y 报告表 | 在 `syncFrameTitle()` 给多视图唯一标题 |
| P2-17 | EPUB 内容文档 `lang` 未注入（3.1.1） | reader-a11y【已放弃】项 | 内容管线补 `lang` |
| P2-18 | a11y 门禁只跑 `zh-CN`，状态驱动扫描不含 `#tts-bar` | `a11y.spec.ts:62/92`、`:352-379` | 加 `en-US` 变体与 tts-bar 状态 |
| P2-19 | 回退条播报英文保留 `you can`，与本轮采用的微文案口径不一致 | `reader.ts:574-575` | 改为「Jumped. The jump back bar stays open.」/「Jumped. Return within 15 seconds.」 |
| P2-20 | `#tts-bar` 用 180ms + 硬编码曲线，未走 v2.5 令牌表；`radio.css` 另有 320ms 入场与 1200ms 过渡 | `reader.css:196`；`radio.css:1329/561` | 统一到 `--dur-enter:140ms` / `--ease-out` |
| P2-21 | 旅程页窄窗未适配：句子卡固定 `w(px(300.))`、河流行最小宽约 406px，容器只有 `overflow_y_scroll` | `journey.rs:385`、`:308-330`；lane 自报 | 加 `flex_shrink` / 换行或横向滚动 |
| P2-22 | `opening()` 用完整 `created_at` 字符串做 `min_by` 字典序比较，RFC3339 带/不带小数秒时顺序会错 | `crates/core/src/journey.rs:373`；`recent_sentences` / `finished_spines` 已改用 `date_prefix` 故无此问题 | 同样先取 `date_prefix` 再比较 |
| P2-23 | 锁态下 `open_journey()` 仍先读 `journey-next-year.txt` 并写入输入框状态（锁后才判） | `crates/desktop/src/app/journey.rs:98-106`（`journey()` 才判 `journal_locked`）；锁态 ui-test 只断言 spines/river/sentences 未渲染 | 入口先判 `journal_locked` 再读盘 |

## 7　结论

- 13 条 lane 的规格增量里，**journey（7/7）、typo（4/4）、journal（4/4）、reader-motion（7/7）、radio-scenes（2/3）、shelf-craft（4/5 + 1 项已登记冲突）** 基本完整落到实现与规格；**radio-bugs（1 条不满足、1 条部分）、tts（1 条部分）、shell（3 条部分）、tooling（3 条部分）、soundscape（1 条不满足）、quotecard（6 条不满足）、reader-a11y（1 条部分）** 存在缺口，绝大多数是「规格条文没写进 DESIGN / 契约」而非实现缺失。
- DESIGN 硬约束层面：首屏预算、0 FPS、禁止项、字体角色、桥接冻结**均满足**；圆角（书脊 4px）、硬编码暖晕锚点、运行时派生色对比度（河流 0 档）是三处需要裁决的偏离。
- WCAG 2.2 层面：键盘可达、焦点归还、目标尺寸、减少动态、错误播报、墨痕形状**均满足**；**Esc 语义被听书状态条劫持（P1-1）**、**「正在读」条名称不随语言切换（P1-2）**、**回退条开关的按下态只有颜色（P2-15）** 是三处实质缺口。
- 双语层面：Rust 侧基本成对；**听书新增的 3 条提示只有中文（P1-3）**、**「正在读」条标签中英并列且被测试锁死（P1-2）**。
- 未发现把 AI 生成内容当作读者自己的话（⑤ 满足）。
- 本审计未重跑 Playwright 与 cargo（见 §0），`docs/lanes/GATES.md` 的「全绿」结论本轮**无法验证**，只能按自报引用。
