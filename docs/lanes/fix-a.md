# Lane 报告 · fix-a（分支 `lane/fix-a`，提交 `92b729f`）

## 做了什么

### F1 搜索脉冲生产不可达（`BridgeCommand::Locate.pulse`）
- `crates/desktop/src/app/actions.rs`
  - 新增 `ReadingApp::locate_with_pulse(target, pulse, cx)`：与原 `Action::Locate` 同构（按 `epubcfi(` 前缀分流 `cfi` / `href`、收抽屉），但把 `pulse` 一并下发；空串/纯空白脉冲会被丢掉。
  - 新增 `ReadingApp::act_locate_with_pulse(target, pulse, window, cx)`：`act(Action::Locate(..))` 的等价外壳（busy 守卫、清 error/notice、`schedule_next_deadline_wakeup`、`notify`）。
  - `Action::Locate` 处理器改为 `self.locate_with_pulse(target, None, cx)`——**既有调用方（目录、划线「回到原文」、AI 引用、smoke）行为不变，仍是 `pulse: None`**。
  - 新增 `bookmark_pulse_text(book, cfi)` + `cfi_paragraph_key(cfi)`：书签结构只有 `label` + `location`，所以脉冲取**落在同一位置上的划线原文**（先精确 CFI，再同段落父路径）；没有划线则不带脉冲（契约允许「`pulse` 缺省时无脉冲」）。
  - 新增 `postcard_pulse_for(book_id, cfi)`：只有当跳转目标正好等于**当前明信片**的 `(book_id, cfi)` 时才返回卡片摘录（用 `daily_rediscovery()` 判定），因此「回到原书」等非明信片 `OpenAt` 不会带脉冲。
  - `Action::OpenAt`：先写入 `pending_locate_pulse`，`open()` 失败时清空并返回错误；`open()` 后若会话已就绪（预热被采纳）立即补发。
  - `BridgeEvent::Opened` 里调用 `flush_pending_locate_pulse(cx)`：取出待发脉冲 → 校验（活动书、书签位置 CFI、仍是同一封明信片）→ 发 `BridgeCommand::Locate { cfi, pulse }` → **无论是否发出都清空**。
  - actions.rs 内其余 open 路径（`recover_stalled_reader`、`Page(Reader)` 自动开书、`Action::Open`、换编码后重开）在 `self.open(..)` 前清空待发脉冲；`features.rs` / `mod.rs` 里我改不到的 open 路径由上面的「仍是同一封明信片」校验兜底。
- `crates/desktop/src/app/reader.rs`
  - 搜索命中条目（点击 / Enter / Space）改调 `act_locate_with_pulse(cfi, Some(查询词))`——脉冲 = 产生这批结果的查询词（`self.search_query`）。
  - 书签条目改为自建按钮（id `bookmark-jump-{idx}`，debug_selector 仍是标签文字，样式与原 `button_with_icon` 一致），点击发 `act_locate_with_pulse(cfi, bookmark_pulse_text(..))`。
- `crates/desktop/src/app/mod.rs`（**仅两处，共 3 行**）
  - `1205`：`/// 重逢明信片跳转待发的脉冲文本：…`（注释行）
  - `1206`：`pending_locate_pulse: Option<String>,`
  - `1954`：`pending_locate_pulse: None,`

### F2 摘录被双重格式化
- `actions.rs` 新增 `copy_excerpt_payload(text, title, en)` + `is_formatted_quote()`：文本（trim 后）以 `「` 或 `“` 开头即视为 Web 侧 `reader.ts::formatExcerpt` 已格式化的引文，**原样复制**；只有裸摘录才补一层引号 + 书名出处。判定是确定的字符前缀，不改 `bridge.rs`（`copy` 事件没有额外字段可用）。
- `BridgeEvent::Copy` 改用该函数。

### F7 呼吸室残留 4-7-8 文案
- `actions.rs`：`ToggleBreathing` 开始提示改为随所选节奏生成（默认 `吸气 4 秒 · 呼气 6 秒`），文案与 `mood_journal::start_breathing_session` 对齐，只承诺「只帮你把呼吸放慢」；60 秒完成提示改为「已完成 1 分钟呼吸。」+ `mood_journal::breath_room_ending()`（中英成对，不再写节奏名与「放松」）。
- `modals.rs`：命令面板两条呼吸条目 + 快捷键面板条目改为中性措辞（`仪式 · 启动呼吸引导（1 分钟）` / `Ritual · Start Breathing Guide (1 min)` 等），keywords 去掉 `4-7-8`。
- `radio_view.rs`：电台灯模式副标题去掉「4-7-8 助眠呼吸」→「呼吸氛围灯」/「Breathing Lamp」，模式胶囊 `4-7-8` → 「呼吸」/「Breath」。

### S-4 `task test:web` 被 visual project 污染
- `Taskfile.yml`：`test:web` 的最后一条改为 `npx playwright test --project=reader --project=radio-webgl --project=radio-fallback`（与 `.github/workflows/ci.yml:221` 一致），并加了一行注释说明 visual 基线由 `task test:visual` 单独跑；`test:visual` / `test:a11y` 未动。

### 新增 ui-test（`crates/desktop/src/app/tests.rs`）
1. `locate_pulse_reaches_search_bookmark_and_postcard_jumps`：搜索命中 / 书签 / 明信片三条路径各自断言发出的 `BridgeCommand::Locate` 带非空 `pulse`；明信片覆盖「重新打开会话（OpenAt → Ready → Opened）后仍带脉冲」；并断言残留脉冲不会污染下一次普通跳转、普通过 `Action::Locate` 保持 `pulse: None`。
2. `copy_event_copies_a_formatted_quote_verbatim`：已格式化引文剪贴板文本与原文逐字相等（不双包）；裸摘录只格式化一次；英文纯函数同样断言。
3. `breathing_copy_only_promises_slower_breathing`：开始提示含默认 6 次/分节奏且只承诺放慢呼吸；60 秒完成提示不含 `4-7-8` / 「放松」；命令面板中英标题不含 `4-7-8`。
4. `desktop_breathing_copy_never_names_the_4_7_8_cadence`：源码扫描 `actions.rs` / `modals.rs` / `radio_view.rs`，不允许再出现 `4-7-8` 与「助眠呼吸」。

## 验证命令与结果

| 命令 | 结果 |
|---|---|
| `cargo check -p glow-reading --features ui-test --locked` | 通过 |
| `cargo test -p glow-reading --features ui-test --locked -- --list` | 链接成功，**154 tests**（含本 lane 4 条新增） |
| `cargo test -p glow-reading --features ui-test --locked -- app::` | **117 passed / 0 failed**（30.2s），含全部 4 条新增用例 |
| `cargo test -p glow-reading --features ui-test --locked`（全量） | **未跑完**：既有 `quotecard::tests::quotecard_render_contains_text_pixels` 跑超过 60 秒后进程异常退出（exit code 1）。该用例不在本 lane 改动范围内（`git status` 只含本 lane 7 个文件），其余 39 条非 `app::` 用例未跑完 |
| `cargo fmt --all -- --check` | 干净（0 diff） |
| `cargo clippy -p glow-reading --all-targets --locked -- -D warnings` | **干净**（0 告警） |

共享 target 备注：链接一度被另一个 lane 卡死的同名测试进程（PID 5060，fix-d 的 `quotecard --test-threads=1`，8 分钟只用了 1.56s CPU）占用导致 `LNK1104`，经主会话授权后 `taskkill` 才恢复；跑测试前已按要求 `touch crates/core/src/lib.rs crates/desktop/src/app/mod.rs` 并用 `-- --list` 确认用例数属于本 worktree。

## 与 DESIGN.md 的关系
- §7.1 / `UI_TRIAGE_CONTRACT.md` N-03：只使用基线已有的可选字段 `BridgeCommand::Locate.pulse`，未新增协议字段、未改 `bridge.rs`；搜索 / 书签 / 明信片三条跳转同路带脉冲，`pulse` 缺省时无脉冲，过期搜索结果不会回填（结果只在 `search_id` 匹配时才渲染）。
- 低密度：未新增页面、弹窗、常驻项；书签行只是把原按钮换成同款式的自建按钮。
- 呼吸文案与 R11 §S1/§S2 对齐：只承诺「帮你把呼吸放慢」，不写节奏名、不做疗效/助眠宣称。

## 风险与未完成项
1. **全量 `cargo test` 未完成**：被既有 `quotecard_render_contains_text_pixels` 的挂起打断（见上）。建议主会话确认该用例是否属 fix-d 的新代码。
2. **明信片脉冲的测试受环境限制**：本测试环境没有 WebView2 Runtime，`open()` 会失败（并按设计清空待发脉冲），因此用例在 `OpenAt` 之后手动按同一顺序写入 `pending_locate_pulse` 再验证 `Opened` 补发；`OpenAt` 分支本身的写入逻辑只在真实环境（或 WebView2 可用的机器）才能端到端验证。
3. **书签脉冲的来源**：书签不存正文，只有当同一位置上有划线时才带脉冲；否则保持 `pulse: None`（契约允许）。若要求书签跳转始终脉冲，需要 core 给 `Bookmark` 增加摘录字段（另开 lane）。
4. **prism.rs 未改（不在允许文件内）**：`RadioLampMode::label_for` 仍返回「4-7-8 助眠呼吸」/「4-7-8 Breathing」，电台切换灯模式时的 toast 仍会显示该文案；`breathing_phase_for` 的阶段提示仍含「感受微光充满胸腔」「把疲惫交给风」等情绪暗示。需 radio lane 处理。
5. **radio_view.rs 仍保留 `GENRE_SEARCH_TAGS` 里的「深空助眠 / Ambient Sleep」**：那是电台曲风标签、非呼吸疗效宣称，按最小改动未动。
6. `DESIGN.md` §8 第 23 项与 `UI_TRIAGE_CONTRACT.md` 第 23 行仍写「4-7-8 呼吸室」，与实现不一致，需主会话决定是否同步修订（desktop-journal lane 已提出同一事项）。
7. 未跑 Playwright / CUA（`test:web` 改动只是 Taskfile，未在本地执行）。

## 需要主会话裁决的事项
1. `Taskfile.yml` 的 `test:web`：本 lane 已改为显式三 project；主会话提到 fix-c 也改了同一行——**合并冲突以 fix-c 为准**，两处语义一致。
2. `crates/desktop/src/prism.rs` 的 `RadioLampMode::label_for` / `hint_for`（「4-7-8 助眠呼吸」）是否派给 radio lane 清理。
3. 全量 `cargo test` 的 `quotecard_render_contains_text_pixels` 挂起是否由 fix-d 跟进。
4. 是否给 core 的 `Bookmark` 增加摘录字段，使书签跳转在任何情况下都能带脉冲。
