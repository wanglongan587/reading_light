# 04　阅读位置、重排与原生冒烟

**上游**　03 的可证阅读边界。读 [D §3.2、§4.3、§7](../../DESIGN.md) 与 [R30、38、47、128–142](../POST_DEV_AUDIT_REPORT.md)。保留原样默认短章和独立合成长章两套样本。每套从 1280×820 和 1024×720 分别起步，宽窄往返，覆盖滚动与分页双向切换、字号、行距、版心、连续 resize、开合抽屉、字体与图片迟到、重启。

## P0-14

- **原证据**　R30、138、141，`A/native-first/` step 57 与 `A/native-narrow/` step 61。请求 `/6/8` 却到 `/6/10`，后者 `endCfi=/6/12`，`sameChapter=false`，出现 100% 和完读邀请。未证明存档永久损坏。`smoke.rs:302–332,550–575,596–619`、`actions.rs:950–959`、`web/src/reader.ts:1214–1246,1535–1549`。
- **调整范围**　切换前固定稳定句、活动端 CFI 和相对位置，合并布局变化。区分临时事件与稳定结果，仅采纳同会话已校准的位置，失效回退上次稳定视图。
- **反例与验收**　章末、短章多章同屏、反向跨行选择、长章中段各测。对照触发前、过渡、稳定后、落盘与重启的起止 CFI、活动端和原文。原句可见、同章同锚，临时位置不触发写史或完读。末章开头、舍入 100% 不弹邀请，末行确实可见才允许自动出现。复核 03 边界未扩大。

## P1-03

- **原证据**　R38、129、198–200。`web/tests/reader.spec.ts:81–94` 翻页后切滚动再改 24px，单跑五次四败，取不到 iframe，失败图只剩纸色。`web/src/reader.ts:1199–1201,1218–1241,1276–1280`。空窗不等于永久白屏。
- **调整范围**　原地更新同一正文与 iframe，保留 DOM、墨痕及可读帧。关联现有请求、布局完成和位置，不重开书、不清空容器、不新增协议字段。
- **反例与验收**　保留原失败步骤并在重排前启动逐帧采集。记录 iframe 身份、可见文字矩形、真实画面与位置事件。每一帧都有可读正文，无空纸、闪白、骨架替代或失选。另测乱序与定位失败，稳定或回退后锚点正确。不得仅等到 iframe 再现后断言。

## P1-12

- **原证据**　R47、139。`A/native-fresh/` 和 `A/native-defer/` 的 1280 新库均 step 40 超时，`loc_seq=22 target_loc_seq=22`。`smoke.rs:491–496,577–580,642–645` 关排版后再清抽屉，`actions.rs:1491–1513` 仅非空抽屉发 Restore。
- **调整范围**　追踪进入步骤时抽屉、会话、命令、请求标识、预期事件、实际回报和判断时点。分别判断未发命令、回报被丢、提前采样、稳定后漂移。以实际就绪及锚点为准，必要时用现有协议显式同步。
- **反例与验收**　默认打开与 `GLOW_SMOKE_DEFER_OPEN=1`、空和非空抽屉都验。有效路径过 40 并继续验证 57、61 和末步，故意缺少有效位置或收到旧会话事件应明确失败。R140 的 step 34 为样本缺“孤独”，保留该对照并独立准备含目标词的长章，禁止改默认样书或跳过搜索。

**重复与交接**　阅读位置竞态用例独立运行至少 10 次，每次使用新上下文，保留每轮成功和失败，不以重试抵消失败。逐次填下表，另附双样本 × 双起步全流程、原生实际子窗口与 Playwright 帧证据。交 05 可复用的锚点测量法、09 两套夹具哈希和逐轮产物路径。

| 轮次 / HEAD | 样本、起步与操作序列 | 请求与事件顺序 | 前 / 过渡 / 后 / 重开 CFI | 空帧及完读 | 断言、退出码、证据 |
|---|---|---|---|---|---|
| R01 / `790e1b4` | 短章 `1280×820` `scrolled` → `c3` → `pag(24)` → `1024×720` → `pag(26)` → `scr(20)` → `1280×820` → 重开 | `1:open(scr), 2:locate(c3), 3:cfg(pag,24), 4:cfg(pag,26), 5:cfg(scr,20), 1:open(reopen)`；5 次 `location@0.6` | `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` | 空帧 0；原 iframe 保留；未触发完读（`maxP=0.6`） | `ok=true sameChapter=true`，退出 0；`attempt-1-cont2/race-10x/round-01.{json,png}` |
| R02 / `790e1b4` | 短章 `1024×720` `paginated` → `c3` → `scr(24)` → `1280×820` → `scr(26)` → `pag(20)` → `1024×720` → 重开 | `1:open(pag), 2:locate(c3), 3:cfg(scr,24), 4:cfg(scr,26), 5:cfg(pag,20), 1:open(reopen)`；5 次 `location@0.6` | `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` | 空帧 0；原 iframe 保留；未触发完读（`maxP=0.6`） | `ok=true sameChapter=true`，退出 0；`attempt-1-cont2/race-10x/round-02.{json,png}` |
| R03 / `790e1b4` | 长章 `1280×820` `scrolled` → `c1` → `pag(24)` → `1024×720` → `pag(26)` → `scr(20)` → `1280×820` → 重开 | `1:open(scr), 2:locate(c1), 3:cfg(pag,24), 4:cfg(pag,26), 5:cfg(scr,20), 1:open(reopen)`；5 次 `location@0.5` | `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` | 空帧 0；原 iframe 保留；未触发完读（`maxP=0.5`） | `ok=true sameChapter=true`，退出 0；`attempt-1-cont2/race-10x/round-03.{json,png}` |
| R04 / `790e1b4` | 长章 `1024×720` `paginated` → `c1` → `scr(24)` → `1280×820` → `scr(26)` → `pag(20)` → `1024×720` → 重开 | `1:open(pag), 2:locate(c1), 3:cfg(scr,24), 4:cfg(scr,26), 5:cfg(pag,20), 1:open(reopen)`；5 次 `location@0.5` | `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` | 空帧 0；原 iframe 保留；未触发完读（`maxP=0.5`） | `ok=true sameChapter=true`，退出 0；`attempt-1-cont2/race-10x/round-04.{json,png}` |
| R05 / `790e1b4` | 短章 `1280×820` `paginated` → `c3` → `scr(24)` → `1024×720` → `scr(26)` → `pag(20)` → `1280×820` → 重开 | `1:open(pag), 2:locate(c3), 3:cfg(scr,24), 4:cfg(scr,26), 5:cfg(pag,20), 1:open(reopen)`；5 次 `location@0.6` | `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` | 空帧 0；原 iframe 保留；未触发完读（`maxP=0.6`） | `ok=true sameChapter=true`，退出 0；`attempt-1-cont2/race-10x/round-05.{json,png}` |
| R06 / `790e1b4` | 短章 `1024×720` `scrolled` → `c3` → `pag(24)` → `1280×820` → `pag(26)` → `scr(20)` → `1024×720` → 重开 | `1:open(scr), 2:locate(c3), 3:cfg(pag,24), 4:cfg(pag,26), 5:cfg(scr,20), 1:open(reopen)`；5 次 `location@0.6` | `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` | 空帧 0；原 iframe 保留；未触发完读（`maxP=0.6`） | `ok=true sameChapter=true`，退出 0；`attempt-1-cont2/race-10x/round-06.{json,png}` |
| R07 / `790e1b4` | 长章 `1280×820` `paginated` → `c1` → `scr(24)` → `1024×720` → `scr(26)` → `pag(20)` → `1280×820` → 重开 | `1:open(pag), 2:locate(c1), 3:cfg(scr,24), 4:cfg(scr,26), 5:cfg(pag,20), 1:open(reopen)`；5 次 `location@0.5` | `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` | 空帧 0；原 iframe 保留；未触发完读（`maxP=0.5`） | `ok=true sameChapter=true`，退出 0；`attempt-1-cont2/race-10x/round-07.{json,png}` |
| R08 / `790e1b4` | 长章 `1024×720` `scrolled` → `c1` → `pag(24)` → `1280×820` → `pag(26)` → `scr(20)` → `1024×720` → 重开 | `1:open(scr), 2:locate(c1), 3:cfg(pag,24), 4:cfg(pag,26), 5:cfg(scr,20), 1:open(reopen)`；5 次 `location@0.5` | `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` | 空帧 0；原 iframe 保留；未触发完读（`maxP=0.5`） | `ok=true sameChapter=true`，退出 0；`attempt-1-cont2/race-10x/round-08.{json,png}` |
| R09 / `790e1b4` | 短章 `1280×820` `scrolled` 突发连发（`pag(24)`+`pag(28)`+resize+`scr(20)`+resize）→ 重开 | `1:open, 2:locate(c3), 3..5:configure 合并, 1:open(reopen)`；4 次 `location@0.6` | `/6/8!/4/2/1:0` / 合并无中间跳章 / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` | 空帧 0；原 iframe 保留；未触发完读（`maxP=0.6`） | `ok=true sameChapter=true`，退出 0；`attempt-1-cont2/race-10x/round-09.{json,png}` |
| R10 / `790e1b4` | 长章 `1024×720` `paginated` 突发连发（`scr(24)`+`scr(28)`+resize+`pag(20)`+resize）→ 重开 | `1:open, 2:locate(c1), 3..5:configure 合并, 1:open(reopen)`；2 次 `location@0.5` | `/6/4!/4/2/1:0` / 合并无中间跳章 / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` | 空帧 0；原 iframe 保留；未触发完读（`maxP=0.5`） | `ok=true sameChapter=true`，退出 0；`attempt-1-cont2/race-10x/round-10.{json,png}` |

---

## 实施与取证记录 · 2026-12-14（第 1 轮，续跑 `attempt-1` → `attempt-1-cont2`）

### 1. 现场与隔离约束核对
- **HEAD / 分支**：`790e1b498d54db87fe6ac2bbc4df1c039f738a1a`（`main`，未提交、未暂存）。
- **受保护原件**：`docs/POST_DEV_AUDIT_REPORT.md`（SHA-256 `FDBC15ADCD27897056CC5C6F7E254C9723A91EFB0E0E6175077C4F99DF61E496`）、`web/dist/radio.js`（SHA-256 `EE01D1E1A2C1CF4D3E4184C4BFC7580A46335532FA6687E15F02CC06E1B45F6E`）、`crates/core/src/{bridge,model}.rs`、`web/src/bridge.generated.ts` 及历史只读目录 `target/cold-eye-1213/`、`target/smoke-check/artifacts/` 均未改动。
- **隔离运行**：全部 Cargo、Playwright 与原生冒烟均使用独立 `CARGO_TARGET_DIR=target/remediation-build-04`、`GLOW_ENV_FILE=<isolated>/empty.env`、空 `OPENAI_API_KEY`、独立数据目录/产物目录与回环端口 `4184`/`4185`，未读写 `.env.local` 或真实用户书库/密钥。
- **双样本与对照夹具（供 09 复用）**：
  - 原样默认短章样本 `target/remediation-evidence/20261214-004844/stage-04/attempt-1/fixtures/short-chapter-sample.epub`（5,183 bytes，SHA-256 `D538DFB44ED7450A25EE68EF8AFBDBCAE8C6144C1BECB1973146DF3A0629503B`，与 `assets/sample.txt` 6 章一致，未修改原样书）；
  - 独立合成长章样本 `target/remediation-evidence/20261214-004844/stage-04/attempt-1/fixtures/long-chapter-sample.epub`（3,296 bytes，SHA-256 `50104E7793AA90CB1C2723B265AE34772789E0A96173AC64FF882473EEABB317`，3 长章含插图与“孤独”搜索词）；
  - R140 对照夹具 `target/fixtures/book.epub`（SHA-256 `93C0FA65AEFC2CAE7010589E1ABEFCC6476F71995B852A36A3C5940887365AFD`，未改，缺“孤独”）；
  - 本轮重建正文产物 `web/dist/reader.js`（SHA-256 `C09BDEFFADF1A894BA399EEE9A4463F3D43CA18A9192361CC10B197F93D437AC`，仅重建 reader，未碰 `radio.js`）。

### 2. 修复前反例复现（归档于 `attempt-1/before/`）
- **P1-03**：`attempt-1/before/probe-p1-03-frames.json` 在 `paginated → scrolled + 24px` 实测 `removedIframes: 1`、`blankFrameCount: 5`（连续 5 帧 `iframeCount=0, visibleTextRects=0, visibleChars=0`），重建新 iframe UID `epubjs-view-db586979-...`。
- **P1-12**：`attempt-1/before/repro-p1-12-1280.log`（1280×820 新库）精确复现 step 40 超时：`drawer=`、`loc_seq=22 target_loc_seq=22`、`GLOW_SMOKE_FAILED step_timeout step=40`。
- **P0-14**：`attempt-1/before/repro-p0-14-1024.log` 在 1024→1280 `reflow_wide` 切回 `scrolled` 时出现 `cfi=/6/10`、`endCfi=/6/12` 越界进入末章；且本轮首跑 `attempt-1-cont2/smoke-short-1280-normal.log` 捕获真实生产缺陷：`captureLiveSelection()` 未校验选区是否位于当前视口内，导致 `scrolled` 连续模式下预渲染在视口上方的历史章 `c0.xhtml` 残留选区在 `reflow` 时将第 4 章 `/6/8` 拉回第 1 章 `/6/2`（`step=57 wide_restore_probe_failed`）。

### 3. 改动文件与生产路径实现
- `web/src/reader.ts`（并重建 `web/dist/reader.js`）：
  - **P1-03 原地零空帧重排**：`patchViewManager` + `applyInPlaceViewLayout` + `reflow` 原地切换 `paginated`/`scrolled` 与排版 CSS 变量，保留当前活体 iframe、DOM、墨痕与可见选区，不再 `destroy()` 重挂载；合并连续 `configure` / `ResizeObserver` 突发；重排失败回滚 `rollbackTheme`/`rollbackMode` 与上次稳定锚点；迟到字体/图片通过 `stabilizeAfterLateAsset` 锚定复原。
  - **P0-14 锚点固定与严格末行完读门禁**：`captureAnchorSnapshot` 固定活动端 CFI（含反向跨行选区 `activeSelectionReversed`/`activeEndSelectionCfi`）、可见首字二分锚点及相对位置；`captureLiveSelection` 强制校验选区焦点矩形位于当前视口内（隐藏态则限定同章），并在显式 `locate`/`next`/`prev` 清理过期 iframe 选区，杜绝离屏残留选区劫持；`syncScrolledBottomSpacer` 为短章末章补齐底距避免多章同屏误判；`isLastReadableContentVisible` + `progressFor` 仅在末可读 spine 章节末行真实进入视口时上报 `progress = 1`，非末行严格钳制 `<= 0.99`，绝不因四舍五入上报 100%。
- `crates/core/src/book_context.rs`：新增 `is_cfi_in_last_readable_chapter`，基于阶段 03 的 OPF/XHTML 解析器供宿主二次核验末章 CFI，不扩大阶段 03 防剧透边界。
- `crates/desktop/src/app/{mod,actions,reader}.rs`：在 `BridgeEvent::Location` 中拒绝空/非法 CFI，交叉核验末章 CFI 并以本会话确认态 `session_location_confirmed` / `session_end_reached_book` 门控自动「合上书」纸签（D174/D237），非末行显示进度钳制至 99%；重排临时位置离开末行时不重置已打开的完读编辑态。不改 `bridge.rs`、`model.rs`、`bridge.generated.ts` 与 SQLite 表结构。
- `crates/desktop/src/app/smoke.rs`：新增 `smoke_enter_step40` 与 step 62 探测，记录进入时 `drawer_before`、`session`、`cmd_sent`、`req_id`、`pre_loc_seq`、`pre_cfi`；当抽屉已空且 `CloseEcho` 未发 `Restore` 时，以冻结 v1 `BridgeCommand::Restore {}` 显式发起同会话位置同步，并在 step 40/62 严格校验 `session_location_confirmed`、`valid_cfi`、`ok=true`、`sameChapter=true`、`hidden=false`。
- `web/test-server.mjs`、`web/tests/reader.spec.ts`、`crates/desktop/src/app/tests.rs`：新增双样本测试端点、P1-03 逐帧无空帧+墨痕/选区保留+乱序/失败回退用例、P0-14 短章双起步+离屏残留选区回归+长章中段反向跨行选区+末章开头/末行严格门禁、宿主位置校验/旧会话拒收/阶段 03 边界未扩大单测。

### 4. 旧测试冲突裁决与失败轨迹留存
- **冲突旧用例**：`crates/desktop/src/app/tests.rs::slice3c_uncoated_paper_journal_undo_and_inline_closing_ritual`
- **旧断言与失败轨迹**：原测试在仅向持久化 `book.progress = Some(1.0)` 写入第 1 章 CFI `epubcfi(/6/2!/4/8/1:0)`（`chibi-sushi` 共 4 章，末章为 `/6/8`《临江仙》）且未收到本会话 WebView `Location` 确认时，收起久别重逢即断言 `reader-closing-slip` 立即出现。首次运行失败轨迹留存于 `attempt-1/desktop-conflict-trail.log`（88 passed / 1 failed，`:4934`）；补发 `/6/2` 后二次运行仍被宿主末章校验拦截，留存于 `attempt-1-cont2/test-desktop-ui-v2.log`（89 passed / 1 failed，`:4953`）。
- **设计条文与冲突原因**：D174（§4.3）规定收起前情后须按稳定布局复核末行仍可见才展开「合上书」；D237（§7.2）规定正文只在末 spine 最后可读内容可见时报告 `progress=1`，宿主以同会话末章位置交叉核对，缺证据只允许主动完读。旧断言绕过同会话校验且拿第 1 章当末章，与 D174/D237 直接冲突。
- **仍须保护的行为与新断言**：保留“久别重逢优先、同一时刻仅一张纸签、收起前情后由末行确认展开、内联完读编辑与选句归档原位更新”全部行为；补足双反例（仅持久化 `1.0` 无确认不弹、同会话第 1 章 `/6/2` 伪报 `1.0` 不弹）与正例（同会话第 4 章 `/6/8` 确认 `1.0` 弹出），更新后 `test-desktop-ui-v3.log` 90/90 全通过。

### 5. 命令、退出码与证据清单（`attempt-1-cont2/`）

| 验证项 | 命令摘要 | 退出码 | 结果与证据路径 |
|---|---|---:|---|
| TS 类型检查 + `reader.js` 打包 | `npx tsc --noEmit`；`esbuild src/reader.ts → dist/reader.js` | `0` / `0` | 零错误，`radio.js` 未变（注：第 1 轮未将两份日志落盘，已在第 2 轮复跑并落盘于 `attempt-2/tsc-check.log`、`attempt-2/esbuild-reader.log`） |
| 冒烟构建 | `cargo build -p glow-reading --features smoke-test --locked` | `0` | 隔离构建完成；`attempt-1-cont2/build-smoke.log` |
| 原生冒烟（修复中失败轨迹） | 1280 默认样书（修复离屏选区前） | `1` | 捕获 step 57 离屏 `c0` 选区拉回 bug；`attempt-1-cont2/smoke-short-1280-normal.log` |
| 原生冒烟 · 短章 1280 正常打开 | `smoke-windows.ps1`（默认样书，1280×820） | `0` | `GLOW_SMOKE_OK`，`/6/8` `sameChapter=true` `atBookEnd=false`，step 40 `drawer_before=""` → `explicit_restore` → `step40_synced`；`attempt-1-cont2/smoke-short-1280-normal-v2.log`、`native-short-1280-normal-v2-artifacts/` |
| 原生冒烟 · 短章 1280 延迟打开 | `GLOW_SMOKE_DEFER_OPEN=1`（默认样书，1280×820） | `0` | `GLOW_SMOKE_OK`，`/6/8` 全程同章，step 40 `explicit_restore` → `step40_synced`；`attempt-1-cont2/smoke-short-1280-defer.log` |
| 原生冒烟 · 短章 1024 起步 | `GLOW_SMOKE_START_SIZE=1024x720`（默认样书） | `0` | `GLOW_SMOKE_OK`，1024→1280 `scrolled` 保持 `/6/8` 不跳 `/6/10` 或 `/6/12`、`atBookEnd=false`，step 40 `drawer_before="type"` → `close_echo_restore` → `step40_synced`；`attempt-1-cont2/smoke-short-1024-normal.log`、`native-short-1024-normal-artifacts/` |
| 原生冒烟 · 长章 1280 / 1024 | `GLOW_SMOKE_IMPORT=long-chapter-sample.epub`（双起步） | `0` / `0` | `GLOW_SMOKE_OK`，`search_results=18`，`branches wide=true narrow=true`，step 40 空/非空抽屉双路径通过；`attempt-1-cont2/smoke-long-{1280,1024}-normal.log` |
| 原生冒烟 · R140 缺词对照 | `GLOW_SMOKE_IMPORT=target/fixtures/book.epub`（1280×820） | `1`（预期） | `reflow_wide` 通过后在 step 34 以 `search_results=0` 明确失败，证实未改样本/未跳过搜索；`attempt-1-cont2/smoke-control-fixture-step34.log` |
| Playwright P1-03 5× 复测 | `npx playwright test tests/reader.spec.ts:81 --repeat-each=5` | `0` | 5/5 通过（原 R129 为 1 过 4 败）；`attempt-1-cont2/pw-p1-03-5x.log` |
| Playwright 阅读全集 | `npx playwright test tests/reader.spec.ts` | `0` | 32/32 通过（含 P1-03 逐帧/选区/回退、P0-14 双样本/离屏选区/反向选区/末行门禁）；`attempt-1-cont2/pw-reader-full.log` |
| 10× 独立上下文竞态 + P1-03 帧探针 | 10 轮独立 `newContext()` + `MutationObserver`/`rAF` 逐帧采样 | `0` | `RACE_10X_PASSED=10/10`，`P1_03_PROBE removedIframes=0 blankFrames=0 totalFrames=16 lastUids=["orig-0"]`；`attempt-1-cont2/{race-10x.log,probe-p1-03-frames.json,probe-p1-03-after.png}`、`attempt-1-cont2/race-10x/` |
| Rust 契约 / Core / FFI / Desktop UI / E2E | `glow-core bridge`、`glow-core --features network`、`glow-mobile-ffi`、`glow-reading --features ui-test`、`glow-e2e` | `0` 全通过 | 8/8、95/95、5/5、90/90、20/20 全通过；`attempt-1-cont2/{test-core-bridge,test-core,test-mobile-ffi,test-desktop-ui-v3,test-e2e}.log` |
| Clippy 门禁 | `clippy -p glow-reading --all-targets --features ui-test -- -D warnings`；`clippy --workspace --all-targets -- -D warnings` | `0` / `0` | 零警告；`attempt-1-cont2/{clippy-ui-test-v2,clippy-final-v2}.log` |

### 6. 视觉核查、下游交接与未测范围
- **视觉截图核查**：已人工查阅 `attempt-1-cont2/probe-p1-03-after.png`（1280×820 亮色 24px 中文正文第 10–14 段清晰无空帧）、`attempt-1-cont2/race-10x/round-01.png`（1280×820 亮色第 4 章「四 慢慢长大的事」居顶、进度 60%、无完读误判）、`native-short-1024-normal-artifacts/typography.png`（1024×720 125% 缩放亮色 GPUI 宿主层，页眉「四 慢慢长大的事」、21pt/1.9/720px 紧凑底栏、无误弹完读）与 `native-short-1280-normal-v2-artifacts/reader-1024.png`（1024×720 125% 缩放亮色 GPUI 宿主层，60% 进度无 100%）。
- **交 05 可复用锚点测量法**：在 `web/src/reader.ts` 复用 `extractSelectionActiveEnd` + `getFocusPointRect`（将 iframe 内 Range 逐行/焦点矩形叠加 `frameEl.getBoundingClientRect()` 换算至主文档视口坐标），以及 `window.__glowCheckRestore(preCfi, expectedMode)`、`window.__glowDebug()` 与 `startFrameProbe/stopFrameProbe`（`MutationObserver` + `requestAnimationFrame` 统计 `iframeCount` 与可见文本矩形数）。
- **交 09 夹具与产物路径**：双样本夹具位于 `target/remediation-evidence/20261214-004844/stage-04/attempt-1/fixtures/{short,long}-chapter-sample.epub`（SHA-256 见上）；本轮完整验证产物位于 `target/remediation-evidence/20261214-004844/stage-04/attempt-1-cont2/`（前序修复前反例与初轮冲突轨迹保留于 `attempt-1/`）。
- **未测范围**：GPUI 原生 `PrintWindow` 截图不合成 WebView2 子窗口像素（正文像素由 Playwright 逐帧截屏与 WebView2 运行时 DOM/rect 探针交叉验证）；真实物理触摸屏手势拖拽、非 Windows 平台及 `radio.spec.ts` 视频切换（归阶段 08）未在本阶段实测。

---

## 实施与取证记录 · 2026-12-14（第 2 轮复核阻断项修复，`attempt-2`）

### 1. 现场、隔离边界与复核阻断项对照
- **HEAD / 分支**：`790e1b498d54db87fe6ac2bbc4df1c039f738a1a`（`main`，未提交、未暂存）。
- **受保护原件核验**：`web/dist/radio.js`（SHA-256 `EE01D1E1A2C1CF4D3E4184C4BFC7580A46335532FA6687E15F02CC06E1B45F6E`，未改）、`docs/POST_DEV_AUDIT_REPORT.md`（SHA-256 `FDBC15ADCD27897056CC5C6F7E254C9723A91EFB0E0E6175077C4F99DF61E496`，未改）、`crates/core/src/{bridge,model}.rs`、`web/src/bridge.generated.ts` 及历史只读目录 `target/cold-eye-1213/`、`target/smoke-check/artifacts/`、`attempt-1/`、`attempt-1-cont2/` 均未覆盖或改动。
- **本轮重建正文产物**：仅重建 `web/dist/reader.js`（SHA-256 `FE64CA8D0CEE24BE52A6BF11F2D0B6F35FE4841593F1B88F0C7032A392B0CE6F`），隔离重建 `target/remediation-build-04/debug/glow-reading.exe` 以嵌入最新 `reader.js`。全部验证运行于独立端口 `4186`/`4187`、独立 `GLOW_ENV_FILE=attempt-2/empty.env`、空 `OPENAI_API_KEY` 与独立数据/产物目录，未读写 `.env.local` 或真实用户书库/密钥。
- **逐项关闭第 1 轮独立复核阻断项**：
  1. **缺盘日志补齐与引用修正**：修正上表第 76 行悬空引用，独立执行 `npx tsc --noEmit` 与 reader-only `esbuild`，并将含退出码的完整日志落盘至 `attempt-2/tsc-check.log` 与 `attempt-2/esbuild-reader.log`（`web/dist/radio.js` 哈希不变）。
  2. **迟到图片/字体锚点生产缺陷修复与章末回归补齐**：
     - **修复前反例（`attempt-2/repro-before-late-asset.log`）**：在 `/sample-long-late.epub` 第二章（`/6/4`）停留于 `p10` 时释放上游 320×960 迟到图片，`p10.offsetTop` 真实下移 >700px 后，旧版 `stabilizeAfterLateAsset` 在偏移后才调用 `captureAnchorSnapshot(currentCfi)` 且仅调用 `target.expand()`，导致 `p10` 被彻底推出视口（`postImg.visible=false`，退出码 1）。
     - **修复中捕获并一并消除的 3 个真缺陷**：(a) `epub.js` 内置 `ResizeObserver` 调用 `content.textHeight()` 时以 `Range.bottom` 忽略 `body` 底边距，在 `scrolled` 模式下将 iframe 高度回缩 47px（`3206 < 3253`）；(b) `restoreAnchorPosition` 在滚动差为 0 时仍置 `manager.ignore=true` 导致下一次真实用户滚动被吞；(c) `stabilizeAfterLateAsset` 漏检 `anchorPinActive` 且 `locate`/`next`/`prev` 未置 `relocating=true`，在短章 `locate(c3.xhtml)` 期间打断 `manager.display` 发出临时 `/6/6` 位置事件。

### 2. 本轮改动文件与真实生产路径修复
- `web/src/reader.ts`（并仅重建 `web/dist/reader.js`）：
  - 新增偏移前稳定锚点跟踪 `lastStableAnchor`、`buildCfiAnchor`、`updateStableAnchor`、`captureStableAnchorFromViewport`、`resolvePreShiftAnchor`，仅在稳定落位、选区建立或非程序回声的真实用户滚动时更新，并在 `manager.display` 结束及 `manager.counter` 同步程序滚动偏移；
  - 重写 `stabilizeAfterLateAsset(content)`：增加 `anchorPinActive` 守卫，直接恢复偏移前 `resolvePreShiftAnchor()`（即使原 `currentCfi` 已被上游迟到图片/字体推出视口也绝不回落 `firstVisibleTextAnchorInView` 误锁他段），`scrolled` 模式调用 `expandViewVerticallyIfNeeded(target)`、`paginated` 模式重排水平分栏并 `target.expand()`，若尺寸/滚动实际变化则在下一动画帧复核锚点并调用 `captureLocation(true)`（保留 `lastStableAnchor`）；
  - 在 `prepareContent` 绑定捕获阶段 `doc.addEventListener('load', ..., true)`（覆盖所有初始未完成及懒加载图片）、`doc.fonts.addEventListener('loadingdone', ...)`，并在 `syncIframeFont` 超时后挂接延迟完成回调；在 `scrolled` 模式修补 `content.textHeight` 包含 `body.scrollHeight`/`offsetHeight`；在 `restoreAnchorPosition` 仅实际发生滚动位移时才置 `manager.ignore=true`；在 `locate`/`next`/`prev` 期间置 `relocating=true` 杜绝临时跨章事件外泄。
- `web/test-server.mjs`：新增合成高宽指标真 TrueType 字体 `/late-font.ttf`（`buildSyntheticTallTtf`，ASCII + CJK 映射，通过 Chromium OTS 零警告）、320×960 迟到测试图 `/late-tall.png` 与长章迟到资源样本 `/sample-long-late.epub`。
- `web/tests/reader.spec.ts`：新增 2 条覆盖测试（总计 34 条）：
  - `stage04 P0-14/P1-03: delayed image and delayed webfont preserve pre-shift anchor without off-screen jump or blank frames`（覆盖 `scrolled` 迟到 960px 图片、`scrolled` `theme.font_url` 超时后迟到真实 TTF 字体、以及 `paginated` 迟到图片三路，断言真实 `offsetTop` 偏移、原锚点仍可见且 `|ΔrelTop|<=48`、`iframeHeight>=docScrollHeight-4`、`sameChapter=true`、`atBookEnd=false`、`progress<1`、`blankFrameCount=0`、`removedIframes=0`）；
  - `stage04 P0-14/P1-03: non-last long-chapter end (章末) stays anchored across mode switches, typography, resize, and reopen`（双起步 `1280×820` 与 `1024×720`，在非末长章第二章章末 `p21` 且第三章已预渲染于下方时执行宽窄 resize、滚动/分页双向切换与字号/行距/版心变更及重载重开，断言 `sameChapter=true`、章末锚点可见、`blankFrameCount=0`、活动章 iframe 保留、`atBookEnd=false`、`progress<1`）。

### 3. 第 2 轮 10× 独立上下文竞态复验（`attempt-2/race-10x/`）

| 轮次 / HEAD | 样本、起步与操作序列 | 请求与事件顺序 | 前 / 过渡 / 后 / 重开 CFI | 空帧及完读 | 断言、退出码、证据 |
|---|---|---|---|---|---|
| R01 / `790e1b4` | 短章 `1280×820` `scrolled` → `c3` → `pag(24)` → `1024×720` → `pag(26)` → `scr(20)` → `1280×820` → 重开 | `1:open(scr), 2:locate(c3), 3:cfg(pag,24), 4:cfg(pag,26), 5:cfg(scr,20), 1:open(reopen)` | `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` | 空帧 0；活动 iframe 保留；未完读（`maxP=0.6`） | `ok=true sameChapter=true`，退出 0；`attempt-2/race-10x/round-01.{json,png}` |
| R02 / `790e1b4` | 短章 `1024×720` `paginated` → `c3` → `scr(24)` → `1280×820` → `scr(26)` → `pag(20)` → `1024×720` → 重开 | `1:open(pag), 2:locate(c3), 3:cfg(scr,24), 4:cfg(scr,26), 5:cfg(pag,20), 1:open(reopen)` | `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` | 空帧 0；活动 iframe 保留；未完读（`maxP=0.6`） | `ok=true sameChapter=true`，退出 0；`attempt-2/race-10x/round-02.{json,png}` |
| R03 / `790e1b4` | 长章 `1280×820` `scrolled` → `c1` → `pag(24)` → `1024×720` → `pag(26)` → `scr(20)` → `1280×820` → 重开 | `1:open(scr), 2:locate(c1), 3:cfg(pag,24), 4:cfg(pag,26), 5:cfg(scr,20), 1:open(reopen)` | `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` | 空帧 0；活动 iframe 保留；未完读（`maxP=0.5`） | `ok=true sameChapter=true`，退出 0；`attempt-2/race-10x/round-03.{json,png}` |
| R04 / `790e1b4` | 长章 `1024×720` `paginated` → `c1` → `scr(24)` → `1280×820` → `scr(26)` → `pag(20)` → `1024×720` → 重开 | `1:open(pag), 2:locate(c1), 3:cfg(scr,24), 4:cfg(scr,26), 5:cfg(pag,20), 1:open(reopen)` | `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` | 空帧 0；活动 iframe 保留；未完读（`maxP=0.5`） | `ok=true sameChapter=true`，退出 0；`attempt-2/race-10x/round-04.{json,png}` |
| R05 / `790e1b4` | 短章 `1280×820` `paginated` → `c3` → `scr(24)` → `1024×720` → `scr(26)` → `pag(20)` → `1280×820` → 重开 | `1:open(pag), 2:locate(c3), 3:cfg(scr,24), 4:cfg(scr,26), 5:cfg(pag,20), 1:open(reopen)` | `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` | 空帧 0；活动 iframe 保留；未完读（`maxP=0.6`） | `ok=true sameChapter=true`，退出 0；`attempt-2/race-10x/round-05.{json,png}` |
| R06 / `790e1b4` | 短章 `1024×720` `scrolled` → `c3` → `pag(24)` → `1280×820` → `pag(26)` → `scr(20)` → `1024×720` → 重开 | `1:open(scr), 2:locate(c3), 3:cfg(pag,24), 4:cfg(pag,26), 5:cfg(scr,20), 1:open(reopen)` | `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` | 空帧 0；活动 iframe 保留；未完读（`maxP=0.6`） | `ok=true sameChapter=true`，退出 0；`attempt-2/race-10x/round-06.{json,png}` |
| R07 / `790e1b4` | 长章 `1280×820` `paginated` → `c1` → `scr(24)` → `1024×720` → `scr(26)` → `pag(20)` → `1280×820` → 重开 | `1:open(pag), 2:locate(c1), 3:cfg(scr,24), 4:cfg(scr,26), 5:cfg(pag,20), 1:open(reopen)` | `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` | 空帧 0；活动 iframe 保留；未完读（`maxP=0.5`） | `ok=true sameChapter=true`，退出 0；`attempt-2/race-10x/round-07.{json,png}` |
| R08 / `790e1b4` | 长章 `1024×720` `scrolled` → `c1` → `pag(24)` → `1280×820` → `pag(26)` → `scr(20)` → `1024×720` → 重开 | `1:open(scr), 2:locate(c1), 3:cfg(pag,24), 4:cfg(pag,26), 5:cfg(scr,20), 1:open(reopen)` | `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` | 空帧 0；活动 iframe 保留；未完读（`maxP=0.5`） | `ok=true sameChapter=true`，退出 0；`attempt-2/race-10x/round-08.{json,png}` |
| R09 / `790e1b4` | 短章 `1280×820` `scrolled` 突发连发（`pag(24)`+`pag(28)`+resize+`scr(20)`+resize）→ 重开 | `1:open, 2:locate(c3), 3..5:configure 合并, 1:open(reopen)` | `/6/8!/4/2/1:0` / 合并无中间跳章 / `/6/8!/4/2/1:0` / `/6/8!/4/2/1:0` | 空帧 0；活动 iframe 保留；未完读（`maxP=0.6`） | `ok=true sameChapter=true`，退出 0；`attempt-2/race-10x/round-09.{json,png}` |
| R10 / `790e1b4` | 长章 `1024×720` `paginated` 突发连发（`scr(24)`+`scr(28)`+resize+`pag(20)`+resize）→ 重开 | `1:open, 2:locate(c1), 3..5:configure 合并, 1:open(reopen)` | `/6/4!/4/2/1:0` / 合并无中间跳章 / `/6/4!/4/2/1:0` / `/6/4!/4/2/1:0` | 空帧 0；活动 iframe 保留；未完读（`maxP=0.5`） | `ok=true sameChapter=true`，退出 0；`attempt-2/race-10x/round-10.{json,png}` |

### 4. 第 2 轮命令、退出码与证据清单（`attempt-2/`）

| 验证项 | 命令摘要 | 退出码 | 结果与证据路径 |
|---|---|---:|---|
| 修复前反例（迟到图片） | `npx playwright test tests/reader.spec.ts -g "delayed image\|non-last long-chapter end"`（未修 `reader.js`） | `1`（预期） | 实证迟到 960px 图片将 `p10` 推出视口（`postImg.visible=false`）；`attempt-2/repro-before-late-asset.log` |
| TS 类型检查 | `npx tsc --noEmit` | `0` | 零错误；`attempt-2/tsc-check.log` |
| Reader 独立打包 | `npx esbuild src/reader.ts --bundle --outfile=dist/reader.js --format=iife --target=es2020 --minify --legal-comments=linked` | `0` | 468.4kb，`radio.js` 未碰（SHA-256 不变）；`attempt-2/esbuild-reader.log` |
| Playwright 迟到资源 + 章末专项 | `npx playwright test tests/reader.spec.ts -g "delayed image\|non-last long-chapter end"` | `0` | 2/2 通过；`attempt-2/pw-late-asset-after.log` |
| Playwright P1-03 5× 复测 | `npx playwright test tests/reader.spec.ts:81 --repeat-each=5` | `0` | 5/5 通过；`attempt-2/pw-p1-03-5x.log` |
| Playwright 阅读全集 | `npx playwright test tests/reader.spec.ts` | `0` | 34/34 全通过；`attempt-2/pw-reader-full.log` |
| 10× 独立上下文竞态 + P1-03 帧探针 | 10 轮独立 `newContext()` + `MutationObserver`/`rAF` 逐帧采样 | `0` | `RACE_10X_PASSED=10/10`，`P1_03_PROBE removedIframes=0 totalFrames=6 blankFrames=0 lastUids=["orig-0"]`；`attempt-2/race-10x.log`、`attempt-2/race-10x/summary.json`、`attempt-2/probe-p1-03-frames.json`、`attempt-2/probe-p1-03-after.png` |
| 隔离冒烟构建（嵌入最新 `reader.js`） | `cargo build -p glow-reading --features smoke-test --locked`（`CARGO_TARGET_DIR=target/remediation-build-04`） | `0` | 构建通过；`attempt-2/build-smoke.log` |
| 原生冒烟 · 短章 1280 正常 / 延迟打开 | `smoke-windows.ps1`（正常与 `GLOW_SMOKE_DEFER_OPEN=1`） | `0` / `0` | `GLOW_SMOKE_OK`，`/6/8` `sameChapter=true` `atBookEnd=false`，step 40 `drawer_before=""` → `explicit_restore` → `step40_synced`；`attempt-2/smoke-short-1280-normal.log`、`attempt-2/smoke-short-1280-defer.log` |
| 原生冒烟 · 短章 1024 起步 | `smoke-windows.ps1`（`GLOW_SMOKE_START_SIZE=1024x720`） | `0` | `GLOW_SMOKE_OK`，1024→1280 `scrolled` 保持 `/6/8`、`atBookEnd=false`，step 40 非空抽屉 `close_echo_restore` 通过；`attempt-2/smoke-short-1024-normal.log` |
| 原生冒烟 · 长章 1280 / 1024 起步 | `smoke-windows.ps1`（`GLOW_SMOKE_IMPORT=long-chapter-sample.epub` 双起步） | `0` / `0` | `GLOW_SMOKE_OK`，`search_results=18`，`sameChapter=true`、`atBookEnd=false`，step 40 双路径通过；`attempt-2/smoke-long-1280-normal.log`、`attempt-2/smoke-long-1024-normal.log` |
| 原生冒烟 · R140 缺词对照 | `smoke-windows.ps1`（`GLOW_SMOKE_IMPORT=target/fixtures/book.epub`） | `1`（预期） | `reflow_wide` 通过后于 step 34 以 `search_results=0` 明确失败；`attempt-2/smoke-control-fixture-step34.log` |

- **视觉核查（第 2 轮）**：已查阅 `attempt-2/probe-p1-03-after.png`（1280×820 亮色 24px 第 10–14 段清晰无空帧）与 `attempt-2/race-10x/round-01.png`（1280×820 亮色第 4 章「四 慢慢长大的事」居顶、进度 60%、无误弹完读）。
- **未测范围**：与第 1 轮相同（GPUI 原生 `PrintWindow` 不合成 WebView2 子窗口像素，正文像素由 Playwright 与 WebView2 DOM 探针交叉核验；真实物理触控手势、非 Windows 平台及电台视频切换未在本阶段实测；本轮未改 Rust 源码，Rust 全量单测/E2E/Clippy 基线延用 `attempt-1-cont2/` 且隔离冒烟二进制已用最新 `reader.js` 重新编译并通过全部 6 组原生冒烟）。


### 独立只读复核记录（阶段 04 · 第 2 轮 · PASS · 2026-12-14 10:56:22）
- **结论**：`PASS`（独立只读 Agent 复核，未修改任何源码）
- **核验生产路径**：docs/remediation/04_READER_ENGINE.md、docs/remediation/DECISIONS.md、docs/remediation/TRACKER.md、docs/remediation/HANDOFF.md、web/src/reader.ts、web/dist/reader.js、web/dist/radio.js、web/test-server.mjs、web/tests/reader.spec.ts、crates/core/src/book_context.rs、crates/desktop/src/app/actions.rs、crates/desktop/src/app/mod.rs、crates/desktop/src/app/reader.rs、crates/desktop/src/app/smoke.rs、crates/desktop/src/app/tests.rs
- **核验运行证据**：target/remediation-evidence/20261214-004844/stage-04/attempt-1/before/probe-p1-03-frames.json、target/remediation-evidence/20261214-004844/stage-04/attempt-1/before/repro-p1-12-1280.log、target/remediation-evidence/20261214-004844/stage-04/attempt-1/before/repro-p0-14-1024.log、target/remediation-evidence/20261214-004844/stage-04/attempt-1-cont2/test-core-bridge.log、target/remediation-evidence/20261214-004844/stage-04/attempt-1-cont2/test-core.log、target/remediation-evidence/20261214-004844/stage-04/attempt-1-cont2/test-mobile-ffi.log、target/remediation-evidence/20261214-004844/stage-04/attempt-1-cont2/test-desktop-ui-v3.log、target/remediation-evidence/20261214-004844/stage-04/attempt-1-cont2/test-e2e.log、target/remediation-evidence/20261214-004844/stage-04/attempt-1-cont2/clippy-ui-test-v2.log、target/remediation-evidence/20261214-004844/stage-04/attempt-1-cont2/clippy-final-v2.log、target/remediation-evidence/20261214-004844/stage-04/attempt-2/tsc-check.log、target/remediation-evidence/20261214-004844/stage-04/attempt-2/esbuild-reader.log、target/remediation-evidence/20261214-004844/stage-04/attempt-2/repro-before-late-asset.log、target/remediation-evidence/20261214-004844/stage-04/attempt-2/pw-late-asset-after.log、target/remediation-evidence/20261214-004844/stage-04/attempt-2/pw-p1-03-5x.log、target/remediation-evidence/20261214-004844/stage-04/attempt-2/pw-reader-full.log、target/remediation-evidence/20261214-004844/stage-04/attempt-2/race-10x.log、target/remediation-evidence/20261214-004844/stage-04/attempt-2/race-10x/summary.json、target/remediation-evidence/20261214-004844/stage-04/attempt-2/race-10x/round-01.png、target/remediation-evidence/20261214-004844/stage-04/attempt-2/probe-p1-03-frames.json、target/remediation-evidence/20261214-004844/stage-04/attempt-2/probe-p1-03-after.png、target/remediation-evidence/20261214-004844/stage-04/attempt-2/build-smoke.log、target/remediation-evidence/20261214-004844/stage-04/attempt-2/smoke-short-1280-normal.log、target/remediation-evidence/20261214-004844/stage-04/attempt-2/smoke-short-1280-defer.log、target/remediation-evidence/20261214-004844/stage-04/attempt-2/smoke-short-1024-normal.log、target/remediation-evidence/20261214-004844/stage-04/attempt-2/smoke-long-1280-normal.log、target/remediation-evidence/20261214-004844/stage-04/attempt-2/smoke-long-1024-normal.log、target/remediation-evidence/20261214-004844/stage-04/attempt-2/smoke-control-fixture-step34.log
- **未决风险/备注**：GPUI native PrintWindow screenshots do not composite WebView2 child window pixels (body rendering is cross-verified via Playwright screenshots and WebView2 runtime DOM/rect probes).；Physical touchscreen drag gestures, non-Windows platforms, and radio.spec.ts video switching (stage 08) remain outside stage-04 scope.；Note: attempt-2/pw-late-asset-after.log (10:32:33) was captured before the final 10:40:59 reader.js rebuild, while both identical tests (#33 delayed image/webfont and #34 non-last long-chapter end) were re-executed and passed against the final reader.js in attempt-2/pw-reader-full.log (10:43:56, 34/34 passed).
