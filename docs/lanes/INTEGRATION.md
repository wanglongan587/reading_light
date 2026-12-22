# 集成报告 · 13 条 lane 合并进 main

日期：2026-12-22。主工作区 `E:/reading_light`，基线 `4b65205`（`aca6b2b` 之后）。
纪律：只做合并 + 编译通过；未跑全量门禁（Playwright 各 project、design gates 均未跑）；未 `git push`。

## 逐 lane 结果

| # | lane | 分支 | 合并结果 | 冲突文件与解决方式 | 丢弃项 |
|---|---|---|---|---|---|
| 1 | tooling | `pi-subagents/tooling-916c027-2378-s0-t0` | `--no-ff` 干净合并 `c918631` | 无 | 无 |
| 2 | radio-scenes | `pi-subagents/radio-scenes-2000bd9-ab4c-s0-t0` | 干净合并 `2b8f155` | 无 | 无 |
| 3 | radio-bugs | `pi-subagents/radio-bugs-069c4a1-9171-s0-t0` | 合并 `10e94fe`（`ui.ts` / `fallback2d.ts` 文本自动合并） | 无文本冲突；已核对两侧意图同时在位：三个新场景仍在 `RadioSceneKind` / `HEALING_SCENE_KINDS` / `drawHealingScene`，`rain_glass` 默认仍在；radio-bugs 的 `AMBIENT_IDLE_*` / `measureBackdropLuma` / `requiredCardMaskAlpha` / `applyCardGlassFloor` / `applyFrozenState` 全在 | 无 |
| 4 | typo | `pi-subagents/typo-7d2da94-8da6-s0-t0` | 合并 `158cf5b`（`radio/index.html`、`radio.css` 自动合并） | 无文本冲突；已核对 6 条 `@font-face` + preload 与 radio-bugs 的 `--card-glass-floor/span`、radio-scenes 的三个场景按钮同文件共存 | 无 |
| 5 | reader-motion | `pi-subagents/reader-motion-6b7ccc6-4f54-s0-t0` | 合并 `ae022c2` | `web/src/reader.css` 文件头 `:root` 行：保留 typo 的 6 条 `@font-face` 与 `--font:"Newsreader","LXGW WenKai",…`，同时保留 reader-motion 的 `--ease-out/--ease-move/--ease-exit/--dur-enter/--dur-exit` 令牌（合并进同一条 `:root`）。`reader.ts` 自动合并，`ambientScrollDriven` / `syncModeAttribute` / `PULSE_STEP_ALPHAS` 与 typo 的 `embeddedFontCss` / `bodyFontStack` 都在 | 无 |
| 6 | reader-a11y | `pi-subagents/reader-a11y-e685090-6e5e-s0-t0` | 合并 `9fbb9b2` | `web/src/reader.css` 减动块：保留 a11y 的 `.margin-mark:hover::before` 两条减动规则，同时保留 reader-motion 的 `#reader{transition:opacity 50ms linear}` 与 `#ambient-light{animation:none}`（顺序不变，后者仍在其后覆盖 `transition:none`） | 无 |
| 7 | tts | `pi-subagents/tts-f24e49c-2c3e-s0-t0` | 合并 `de1f243` | ① `web/src/index.html`：保留 a11y 的 `#status[aria-atomic="true"]` 与 tts 的整块 `#tts-bar`（顺序上把 `#status` 放在 `#tts-bar` 之前；两者为兄弟节点、`#tts-bar` 为 `position:fixed`，不影响行为）。② `web/src/reader.css`：保留已合并的 motion+a11y 减动块，再追加 tts 的 `#tts-bar` 样式与其自身的减动 / 触控 / forced-colors 块。`reader.ts`、`app/mod.rs`、`app/features.rs` 自动合并，`onKey` 中 a11y 的 `Shift+Ctrl+K` / `Alt+M` / `Alt+Shift+方向键` 与 tts 的 Esc 关闭状态条共存 | 无（仅 `#status` 与 `#tts-bar` 的 DOM 先后顺序与 tts 分支不同） |
| 8 | soundscape | `pi-subagents/soundscape-b9fbbc8-7394-s0-t0` | 干净合并 `01c0680` | 无 | 无 |
| 9 | quotecard | `pi-subagents/quotecard-dbf05ba-cffb-s0-t0` | 干净合并 `632f271` | 无 | 无 |
| 10 | shell | `pi-subagents/shell-76f534c-97bd-s0-t0` | 干净合并 `53549a4` | 无 | 无 |
| 11 | journal | `pi-subagents/journal-93131cc-5241-s0-t0` | 合并 `eeefabd`（`app/mod.rs` 自动合并） | 无文本冲突；已核对 journal 的 5 个新字段与 typo 字体注册、tts 的 3 个字段同在 `ReadingApp` | 无 |
| 12 | shelf-craft | `pi-subagents/shelf-craft-4f10078-8940-s0-t0` | 合并 `a889c32` | `crates/desktop/src/app/shelf.rs` 文件尾：shell 的 `cover_materials` / `COVER_WARM_ANCHOR` / `impl ReadingApp { cover_craft }` / `shelf_cover_craft_tests` / `shelf_cover_ui_tests` 与 shelf-craft 的 `mod tests`（示范卡 / 今晚选书 / 首屏预算）**两侧都保留**，只补了 shell 侧模块缺失的收尾 `}`。`shelf()` 内 shell 的两处 `cover_craft(…, materials, …)` 调用在 shelf-craft 重写后仍在（`shelf.rs:831`、`:1339`） | 无 |
| 13 | journey | `pi-subagents/journey-f99c133-cd4f-s0-t0` | 合并 `6e131bb` | `crates/core/src/lib.rs`：journal 的 `pub mod journal_prompts;` 与 journey 的 `pub mod journey;` 都保留（按字母序）。`app/features.rs`、`app/mod.rs`、`app/mood_journal.rs` 自动合并；journey 的入口 A（`journal-open-journey` → `open_journey`）与 journal 的草稿 / 提示语改动共存 | 无 |

未交付 lane：无（13 条分支 `git log main..<branch>` 均非空）。

## 集成阶段的额外修复（合并副作用，非 lane 改动）

1. `576573a` `fix(web): keep dist font binaries byte-identical` —— 既有 `.gitattributes` 的 `web/dist/** text eol=lf` 会把 `web/build.mjs` 拷进 `web/dist/fonts/` 的 TTF 当文本做 CRLF→LF 归一化，首次提交后 blob 的 sha256 与 `assets/fonts/` 原件不一致（字体被破坏）。已在 `.gitattributes` 追加 `web/dist/**/*.ttf binary` 并重提交 4 个字体；现在 `git cat-file` 的 blob sha256 与 typo lane 记录的原件哈希逐一相同。
2. `939b916` `chore(rust): cargo fmt --all after merges` —— 只改了 `crates/desktop/src/platform.rs` 里 typo lane 新增测试的一处 `assert!` 换行。

## 编译验证（合并后实际跑过）

- `cd web && npx tsc --noEmit` → exit 0（每次冲突解决后都跑）。
- `cd web && npm run build` → 通过，`web/dist` 重建并提交（`ca200fe`）。
- `cargo fmt --all` → 之后工作区干净。
- `cargo check -p glow-reading --features ui-test --locked` → `Finished dev profile`，exit 0，3 条 warning（见下）。
- `cargo check -p glow-reading --features ui-test --locked --tests` → exit 0（两条 lane 的测试模块可同时编译）。
- `cargo check -p glow-core --all-features --locked --tests` → exit 0。
- `cargo test -p glow-core --locked --lib bridge::tests::` → **9 passed / 0 failed**，含 `generated_typescript_bindings_are_up_to_date`（tts 的 `bridge.rs` 纯追加与 `web/src/bridge.generated.ts` 一致）。

## 遗留（未在本轮处理，需主会话裁决）

1. `web/test-server.mjs` 没有 `/fonts/<name>.ttf` 路由（typo lane 的「需要别人配合」第 1 条，非任何 lane 的文件）→ 现有 Playwright 项目拿不到内嵌字体，`visual` 基线也不会覆盖新字体。
2. `node scripts/check-shader-origin.mjs` 仍对 `web/src/radio/shaders/common.ts` 报 `missing-origin-declaration`（radio-scenes 补齐了 healing / hearthEmber / indoorLight / moonlitCaustics）；该门禁按 tooling lane 的决定暂未接进 CI。
3. journey 的入口 B（`Ctrl+K` 条目，`modals.rs::filtered_palette_commands`）未做——该文件由 shelf-craft lane 拥有。
4. 编译 warning 三条，均来自 lane 自身而非合并：`Action::OpenJourney` never constructed（入口 A 直接调 `open_journey`）、`specular_line` never used、`soundscape::Mode` 的 `freq/t60/gain` never read。
5. 各 lane 自报的未验证项仍在（quotecard 从未执行渲染、shelf-craft / journey 未跑 ui-test、radio-bugs 的调速器未做真机验证等），本轮按纪律未跑全量门禁。

## `git log --oneline 4b65205..HEAD`

```
939b916 chore(rust): cargo fmt --all after merges
576573a fix(web): keep dist font binaries byte-identical (gitattributes text eol=lf corrupted TTF)
ca200fe chore(web): rebuild dist from merged sources
6e131bb merge: lane/journey — 阅读旅程回顾页
a889c32 merge: lane/shelf-craft — 首启就地隐私便签/空状态示范卡/今晚选书行
eeefabd merge: lane/journal — 书写区字体/草稿自动保存/来自划线的提示语
53549a4 merge: lane/shell — 窗口状态记忆/封面工艺/去材质总开关
632f271 merge: lane/quotecard — 三套书摘卡模板与长图导出
01c0680 merge: lane/soundscape — Poisson 事件/频率相关衰减/模态合成/采样率感知粉噪
de1f243 merge: lane/tts — 听书逐句跟随/预取/单段容错与正在读状态条
9fbb9b2 merge: lane/reader-a11y — 墨条键盘可达/键盘选文/形状反馈/警报播报
ae022c2 merge: lane/reader-motion — 进/出分离曲线令牌 + 环境光滚动驱动 + 脉冲去逐帧重算
158cf5b merge: lane/typo — 内嵌霞鹜文楷/Newsreader 与排版纪律
10e94fe merge: lane/radio-bugs — 舞台玻璃/词卡可读性/调速器修正
2b8f155 merge: lane/radio-scenes — 三个新治愈场景 + 默认舞台改雨窗
c918631 merge: lane/tooling — 设计门禁接线进 CI + AGENTS.md agent 契约
8ba0b5b test: lane/quotecard — 三模板与长图的单测（resume 收尾，未跑）
6ec62aa chore: lane/radio-scenes — 补齐着色器来源声明（healing/hearthEmber/indoorLight/moonlitCaustics）
a3421ac docs: lane/reader-motion — 报告与收尾
f7c9584 docs: lane/shell — 报告与收尾
0972109 docs: lane/typo — 报告与收尾
d7712d3 docs: lane/journal — 报告与收尾
bd82d6a docs: lane/journey — 报告与收尾
c468d24 docs: lane/radio-bugs — 报告与收尾
4f60586 docs: lane/quotecard — 报告与收尾（dead_code 标注 + 报告）
3515fa8 docs: lane/soundscape — 报告与收尾
3bb0000 docs: lane/shelf-craft — 报告与收尾
68d3c72 docs: lane/reader-a11y — 报告与收尾
c770998 wip: lane/shelf-craft — checkpoint recovered from stash at lane timeout (report pending)
feca624 wip: lane/journey-f99c133-cd4f-s0 — checkpoint at lane timeout (report pending)
0e91b54 wip: lane/reader-a11y-e685090-6e5e-s0 — checkpoint at lane timeout (report pending)
fdef82f wip: lane/quotecard-dbf05ba-cffb-s0 — checkpoint at lane timeout (report pending)
e04b043 wip: lane/soundscape-b9fbbc8-7394-s0 — checkpoint at lane timeout (report pending)
72c1a16 wip: lane/journal-93131cc-5241-s0 — checkpoint at lane timeout (report pending)
46912aa wip: lane/typo-7d2da94-8da6-s0 — checkpoint at lane timeout (report pending)
0350273 wip: lane/reader-motion-6b7ccc6-4f54-s0 — checkpoint at lane timeout (report pending)
fea9feb wip: lane/shell-76f534c-97bd-s0 — checkpoint at lane timeout (report pending)
353c205 wip: lane/radio-scenes-2000bd9-ab4c-s0 — checkpoint at lane timeout (report pending)
74c7aae wip: lane/radio-bugs-069c4a1-9171-s0 — checkpoint at lane timeout (report pending)
137ccde lane/tts: 听书逐句跟随、下一句预取、单段容错与「正在读」状态条
a1adcad chore(tooling): wire design gates into CI + AGENTS.md agent contract
aca6b2b docs(research): round-3 synthesis — first principles, 13-lane landing map, boundaries, skills/MCP verdict
```

（本文件自身的提交不在上面这份清单里。）
