# 第六轮收尾报告（合并后）

日期：2026-12-23。主工作区 `E:/reading_light`，`main`。
范围：合并第六轮 7 条 lane → 补做 `tts-finish` 剩余三项 → `quotecard-ui` 专属 ui-test → 两项「只给裁决建议」的 DESIGN 裁决。
纪律：未 `git push`；未改 `DESIGN.md` / `AGENTS.md` 条文；未删 / 放宽任何既有断言。

## 1　合并（7 条，全部 `--no-ff`，无冲突）

| lane | 合并提交 | 备注 |
|---|---|---|
| tts-finish | `66692a9` | 只有首尾静音裁剪 + 句/段/章三档停顿（`7754bf4`）；剩余三项见 §2 |
| quotecard-ui | `944caa7` | 命令面板键帽 / 导航 + 书摘卡 UI 接线 + 宽幅 16:9 |
| native-finish | `4f43d29` | 占位符无障碍口径、月历过滤、首启 6 项、禁用词 |
| reader-finish | `a9bc274` | 纸纹接线、墨条收条、跨章标签 |
| soundscape-rain | `9081a76` | 细雨事件率 50 档气泡群 + CPU 实测 |
| copy-gate | `c52a79a` | 禁用词清理 + `scripts/check-copy.mjs` |
| bridge-radio | `2b435ea` | 真静音 `set_muted` + 顶栏胶囊纳入可读性求解 |

合并后 `crates/core/src/tts.rs`、`crates/desktop/src/tts.rs` 无冲突；`web/dist` 由合并后源码重建（`npx tsc --noEmit && npm run build`）。

## 2　`tts-finish` 剩余三项

### ② 停顿三档 350 / 700 / 1200 ms —— 已在 `7754bf4` 落地，本次复核

`7754bf4` 除首尾静音裁剪外已同时落地 `SENTENCE_PAUSE_MS = 350` / `PARAGRAPH_PAUSE_MS = 700` / `CHAPTER_PAUSE_MS = 1200`、`SegmentBoundary`、`boundary_after()`（按 `chapter_index` 与 `char_start/char_end` 判定句 / 段 / 章）、`pause_for_boundary()`；播放「播完」与「单段失败跳过」两条推进路径都按边界取停顿。本次核对无误，既有 2 条回归继续通过：
`boundary_after_tells_sentence_paragraph_and_chapter_apart`、`pause_for_boundary_uses_the_three_tiers_and_honours_the_sentence_override`。

### ③ OpenAI 轨道退役处理（`crates/core/src/tts.rs` + `crates/core/src/model.rs` + 设置页 / 抽屉 / 播放器）

| 要求 | 落地 | 回归 |
|---|---|---|
| 默认模型不再写死 `tts-1` | `TtsRuntimeConfig::default().model == ""`；`from_store` 空串保留为空（不再回落 `tts-1`）；`TtsSettings::default().model == ""`；`SaveTtsSettings` 空串就存空串；`effective_model()` 为 `None` 时请求体不发 `model` 字段（兼容服务端决定）；OpenAI 官方主机没有显式模型时不走 API（自动双轨直接落系统语音；显式神经轨道报错写明关停日期） | `default_model_is_not_hardcoded_to_tts_1`、`empty_model_is_not_sent_on_the_wire`、`openai_host_without_explicit_model_refuses_the_api_instead_of_sending_tts_1` |
| host 为 `api.openai.com` 时提示关停日期 | `OPENAI_SPEECH_SHUTDOWN_DATE = "2027-01-06"`、`is_openai_speech_endpoint()`、`TtsRuntimeConfig::openai_retirement_hint(en)` + `openai_retirement_hint_text(en)`（中英成对）；只在 host == `api.openai.com`（或其子域）时给出，本地 Kokoro / 其他主机返回 `None`；设置页 `#settings-tts-openai-retirement-hint` 与听书抽屉 `#tts-openai-retirement-hint` 用 `warning_hex()` 显示 | `openai_host_gets_the_shutdown_date_hint_and_other_hosts_do_not`、ui-test `tts_settings_hint_openai_shutdown_date_and_disclose_synthesized_cloud_voice` |
| 云端音色披露「合成语音」 | `cloud_voice_disclosure(en)`（「这是合成语音，不是真人录音。」/ "This is synthesized speech, not a human recording."）+ `TtsRuntimeConfig::uses_cloud_voice()`（非 `system` 轨道、API 可用、非本地端点）；设置页 `#settings-tts-cloud-voice-disclosure` 与抽屉 `#tts-cloud-voice-disclosure` 各显示一次；首次开始朗读时由播放器 `TtsHint::SynthesizedSpeech` 经状态条提示披露一次（每个播放器实例一次，离线系统 / 本地 Kokoro 不披露） | `cloud_voice_discloses_synthesized_speech_and_offline_voice_does_not`、`tts_hints_carry_cloud_fallback_disclosure_and_chapter_end_in_both_locales`、ui-test（含纯离线轨道不披露） |
| 401 / 404 自动落系统语音 | `OpenAiCompatibleTtsProvider::synthesize` 把非成功状态码改成带类型的 `SpeechHttpStatusError(status)`；`should_fall_back_to_system(status)` 只认 401 / 404；`synthesize_with_config_and_fallback` / `synthesize_with_config_detailed`：`openai_compatible` 轨道 401/404 落系统语音并报告 `fell_back_to_system = true`（其它错误仍报错）；`auto` 轨道照旧任何失败都兜底，401/404 额外打标；桌面合成线程把结果回传，播放器收到打标后把本会话后续段落钉在 `provider = "system"` 上，并经状态条给一次 `TtsHint::CloudUnavailable` 提示（中英成对） | `openai_compatible_track_falls_back_to_system_only_on_401_and_404`（回环 stub 真实发 401 / 404 / 500） |

### ④ 听书定时新增「读到本章末」档（复用既有睡眠定时 + 末 60 s 渐弱链路）

- **纯逻辑（`crates/desktop/src/tts.rs`）**：`SLEEP_FADE_SECS = 60`、`CHAPTER_END_CHARS_PER_SEC = 4.5`、`sleep_fade_factor()`（与静读计时最后 60 秒同一条 `remaining / 60` clamp 0.08..=1 公式，静读计时侧也改调它）、`remaining_chapter_chars()`、`chapter_passed()`（真实章界，不靠估算）、`ChapterEndSleep`（锚定章 + 当前段起点；段内按已过时间线性递减，段切换 / 暂停自动重置计时，所以估值偏差只影响渐弱起点，不改变停播位置）。
- **播放器**：`TtsCommand::SleepAtChapterEnd(Option<usize>)` / `TtsPlayer::stop_at_chapter_end()`；一旦设了锚定章，播完锚定章最后一段（`boundary_after` 为 `Chapter` 或 `BookEnd`）立即停播、不进入下一章，并在 `TtsExtra.chapter_end_stopped` 打标。
- **宿主**：`ReadingApp.sleep_chapter_end: Option<tts::ChapterEndSleep>`；`Action::ToggleChapterEndSleepTimer`（未在听书时拒绝并给可操作错误；与静读计时互斥；再触发即取消）；`Action::StartFocusTimer` / `StopFocusTimer` / `TtsStart` / `TtsStop` / `TtsVoice` 换档时正确清理或按新起点重新锚定；`tick` 里在末 60 s 用 `sleep_fade_factor` 同步压低人声与声景音量（与静读计时一致），到真实章末走 `finish_sleep_at_chapter_end()`——与静读计时完成相同的收尾链（恢复 `player.set_volume(1.0)`、`stop_audio_smoothly()` 淡出声景、超过 1 分钟记入阅读时长、善后提示「已读到本章末，声音已轻声淡出，晚安。」/ EN、`begin_reader_session()`）。
- **`next_deadline_wakeup()`**：只在该档生效、听书在播且未暂停时预约唤醒——`remaining > 60` 只等渐弱起点，渐弱窗口内每秒推进一档；暂停不空转、在播外的章内空闲 0 追加唤醒。
- **界面**：静读计时面板「快捷时长」下新增「听书定时 · 读完当前章即停」行与「读到本章末 / End of Chapter」pill（选中即生效）；听书抽屉开关区新增同一档 pill 与说明；标题行在生效时显示「读到本章末 · 约剩 mm:ss」；状态条睡眠余量（`tts_sleep_remaining_secs`）在该档生效时给估算秒数，仍只是「正在读」条的子项、不新增第二处进度、不新增首屏常驻控件。
- **回归**：`sleep_fade_factor_reuses_the_focus_timer_curve`、`chapter_end_sleep_tracks_remaining_chars_and_the_real_chapter_boundary`、ui-test `tts_sleep_at_chapter_end_anchors_current_chapter_and_reuses_the_sleep_finish_chain`。

## 3　`quotecard-ui` 缺的两项

### 3.1 「Esc 退子页」—— 按 DESIGN 裁决：**不新造子页**；补专属 ui-test

- **裁决依据**：DESIGN §1.2 只规定「`Esc` 每次只退一层」：输入法 → 未保存编辑 / 顶层确认 → 词签 / 墨条 / 抽屉 / 侧栏 → 专注 / 电台纯享 → 电台。命令面板是**顶层单层阻塞弹层**（`active_modal` 单值；`run_palette_command` 先关面板再跳转，不存在可退的「面板子页」）。R27 G-12 的「子页 / 面包屑」是研究建议，DESIGN 未采纳为条文；新造子页属新增产品行为，本轮不做，页脚仍写「Esc 或点击空白处关闭」。
- **专属 ui-test**：`app::modals::tests::palette_escape_backs_out_one_layer_without_touching_lower_layers` —— 面板带输入打开、下层同时有侧栏 + 专注：第一次 Esc 只关面板（输入一并收起、不跳页、侧栏与专注不动），第二次 Esc 才收侧栏，第三次才退专注。

### 3.2 书摘卡接线专属 ui-test

- `app::modals::tests::quote_card_wiring_switches_layouts_by_keyboard_and_gates_long_image_and_lock`：
  开模态 → 默认信笺 `quote_card_export == Template(Classic)` 且真实 PNG 预览非空 → ←/→ 逐档切纸签 / 明信片 / 夜色 / 宽幅（每档预览重渲、无错误、不翻页、不关模态）→ 只有 1 条划线时长图不可用且切换会跳过 LongImage → 补到 3 条划线后重开长图可用、→ 连按 5 次选中 `LongImage` 且预览非空 → `commit_save_quote_card_export` 手账来源锁态 / `journal_lock_epoch` 不符均拒绝且不写文件、正常时写出真实 PNG。

## 4　两项「只给裁决建议」的 DESIGN 裁决

### 4.1 native-finish「书房窗景强度」—— **不实现**（维持现状，登记为规格缺口）

- **事实核对**：`crates/desktop/src/app/mod.rs` 把 `scene_asset_for(&t.id)` 铺在所有非书页页面之下，`.opacity(if dark { 0.13 } else { 0.20 })`，注释写明是刻意取「soft watercolour wash rather than a nearly invisible tint」。
- **DESIGN 核对**：全文检索无「窗景是环境光」这句话，也没有任何书房背景插画 / 空间背景图的不透明度数值；§3.4.2 的「静态窗景图」只约束**书海页**的装饰窗景，§2.2 的「环境光」指正文页的 ambient-light 遮罩（v2.5 已改滚动驱动）。native-finish 报告建议的「亮 ≤ 0.08 / 暗 ≤ 0.05」是自行拟定的数值，没有条文依据。
- **裁决**：不改。九套空间各有一张场景插画，其不透明度属于空间视觉识别的一部分（AGENTS §1.1 品牌识别不得私自替换；§0.1 不得私自改规格）；在 DESIGN 没有数值条文前下调等于凭空改视觉。若主会话希望收窄：先在 DESIGN §3.1 补一条带上限的条文，再改 `mod.rs` 这一行并出前后对比截图（`scripts/dev/capture-window.ps1`）。

### 4.2 bridge-radio「玻璃成本封顶」—— **不实现**（需先有真实硬件测量，再谈修订 §6.2）

- **DESIGN 核对**：§6.2 写「歌词、调频带和控制台用玻璃表面」「支持时开启 SVG 色散，软件渲染、减动、`renderScale < 0.8` 或用户关闭时回退普通磨砂并准确呈现开关状态」；v2.5 ⑤ 固定色散滤镜链 `url(#id) blur(10px) saturate(1.2)`。**没有**「同时启用 SVG 色散的表面 ≤ 2」的条文，也没有每帧玻璃重算的帧预算数值。
- **证据状态**：R22 #4 的「7 个表面全挂 SVG 色散 = 最大成本嫌疑」是读码 + 推断，**未实测**；R22 自己写明「不要凭读码 + 推断修订 §6.2，先在集成阶段实测再决定」。
- **裁决**：不把「≤ 2 个表面」写进代码或规格。理由：① 若直接给 5 个表面去掉色散，是用户可见的观感变化，且削减了 §6.2 明文要求的「支持时开启 SVG 色散」；② 现有规格已经给了用户 `G` 开关与四条自动回退条件（软件渲染 / 减动 / `renderScale < 0.8` / 用户关闭）；③ 本机 Playwright 的 WebGL 走 SwiftShader 软件渲染，测出来的帧间隔不能代表真实 GPU / WebView2，不能作为封顶依据。**后续测量方案**：在真机上用 `?glass=dispersion` 对「当前全部表面」与「仅 `#lyric-card` + `#fm-ribbon`」跑同场景 ≥300 帧，取 rAF 间隔与 `RadioDebugSnapshot.gpuQueryMs` 中位数；只有测出超预算，才先修订 §6.2 再改 `radio.css` / `glass.ts`。

## 5　合并后顺带收口

- `design/copy-exemptions.json`：合并后豁免腐烂 7 条（quotecard-ui / native-finish / bridge-radio 已把对应文案清零；modals 按钮超长 5 → 4）。已按真实计数删除 6 条清零豁免、把 `button-length crates/desktop/src/app/modals.rs` 收紧为 4。`node scripts/check-copy.mjs` 现为 exit 0：扫描 62 文件 / 命中 59 / 豁免 59 / 违规 0 / 腐烂 0。
- `web/dist/**`：因 reader-finish / bridge-radio 的 web 改动重建（index.html / radio.css / radio.html / radio.js / reader.css / reader.js）。

## 6　验证证据（真实命令输出）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过（`Finished dev profile`） |
| `cargo test -p glow-core --all-features --locked` | **227 passed / 0 failed**（收尾后重跑 tts 子集 20/20，含 6 条新增） |
| `RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked` | **269 passed / 0 failed / 1 ignored**（含 6 条新增：tts 3 条 + ui-test 3 条） |
| `node scripts/check-copy.mjs` | exit 0（违规 0 / 豁免腐烂 0） |
| `node scripts/check-css-audit.mjs` | exit 0（282 命中 / 282 豁免 / 0 违规 / 0 腐烂） |
| `cd web && npx tsc --noEmit && npm run build` | exit 0 |

未跑：`task test:visual`（机器绑定，纪律禁止）；Playwright 全量（本轮改动集中在 Rust 与桌面 ui-test；`web/dist` 只随合并重建）。

## 7　规格增量 / 待写进 DESIGN 的条目

1. §8 第 17 项 v2.6 的「待实现：首尾静音裁剪；停顿三档；OpenAI 退役处理；读到本章末」四项本轮已全部落地（实现与证据见 §2；首尾静音裁剪与停顿三档由 `7754bf4` 落地）。
2. §8 第 17 项可补记：默认模型留空由服务端 / provider 决定；`api.openai.com` 提示 2027-01-06 关停；云端音色设置页 / 抽屉 / 首次朗读披露「合成语音」；401 / 404 自动落系统语音并提示一次。
3. §8 第 17 项 / 听书定时可补记：「读到本章末」档与静读计时互斥、与末 60 s 渐弱同链路；停播点是真实章边界，渐弱起点按 4.5 非空白字符/秒 × 语速估算；状态条余量为估算秒数。
4. §1.2 / 命令与返回可补记（可选）：命令面板没有子页；`Esc` 对面板就是关闭整层（裁决见 §3.1）。
5. 书房窗景不透明度与电台色散表面数：DESIGN 无条文，本轮不改（裁决见 §4）。
