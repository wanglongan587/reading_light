# 09　Windows 构建与全量回归

**上游**　汇总 01–08 逐号记录、失败与未测项。仅负责 P1-14，复验其他 31 组不改变归属。读 [Taskfile](../../Taskfile.yml)、[R49、105–160、182–214 及附录](../POST_DEV_AUDIT_REPORT.md)、[D §7–9](../../DESIGN.md)、[G §3](../GLOW_FEATURE_COVERAGE.md) 与 [T §4](../UI_TRIAGE_CONTRACT.md)。

## P1-14

- **原证据**　R49、109–118、124。Windows `core.autocrlf=true`，生成后 `git diff` 返回 0 但 `status --porcelain` 非空，两门禁和总任务退出 201。临时索引两项退出 0。七份 dist 重建前后字节相同，原始字节对 HEAD 仅 `radio.css` 换行不同，原桥接也有 CRLF 差异。初始化仍见 `radio.js` 状态异常。历史两份 exe 的嵌入检查不代表本轮构建。
- **调整范围**　核 `Taskfile.yml:64–76,139–150`、生成器、构建输出、Git 换行属性及 `crates/desktop/src/platform.rs:422–434,567–575` 实际嵌入。区分原始字节、规范化内容、索引元数据与真实产物变化，统一可重复生成的换行规则，保持漂移检查强度。
- **隔离**　从准确反映待验代码的干净 Windows 副本和正常索引运行，列明 HEAD、未提交整改如何纳入与逐文件哈希。排除真实 `.env.local`、书库、密钥和原审计产物。测试数据、模拟服务、构建、Playwright 输出、冒烟数据和截图均独立。不要更改用户索引、全局 Git 配置或占用进程。记录本机现状和隔离副本差异。
- **反例与验收**　生成前后列 `git ls-files --eol`、HEAD/索引/工作区哈希、原始及统一换行差异、分路径 `git diff --exit-code` 和 `git status --porcelain`，区分暂存、未暂存与未跟踪。干净重复生成应通过。在可丢弃副本分别引入换行差异、过时绑定、源码与 dist 不一致、漏文件、额外未跟踪产物及已暂存实质改动，验证可解释换行且真实漂移必失败。核对新构建内嵌的 `index.html`、`reader.js`、`reader.css`、`radio.html`、`radio.js`、`radio.css` 与生成字节，另查许可文件。严禁临时索引、清状态或忽略文件替代正常门禁。

## 必跑清单

| Windows 正常入口 | 核查点 |
|---|---|
| `task check:contracts` | 真实再生成与签入绑定一致。另跑 `cargo test -p glow-core bridge`，核生成一致性、11/15/6、非法输入、错会话、乱序、取消及电台独立协议 |
| `task check:web-dist` | 类型检查和打包后检查完整 dist、状态与嵌入链，保留首次结果 |
| `task test:all` | 按下列顺序核对每一项的执行、退出码和用例计数 |
| `task smoke:win` | 独立于总任务。记录默认样书全程，补两种起步宽度和长章、实际二进制及数据路径 |

总任务若提前退出，保留首败并逐项补跑所有未完成项，包括失败子任务中未执行的命令。顺序为 `task fmt:check` → `task lint:rust` → `task lint:web` → `task check:contracts` → `task check:web-dist` → `task test:core`（core 与 mobile-ffi）→ `task test:e2e` → `task test:ui` → `task test:web`。记录失败、忽略和重试，补跑后仍须正常全链复验。文件占用则另用独立构建与原脚本参数诊断，替代路径结果单列。

R124–142 历史对照为 core 88、FFI 4、UI 83、隔离 E2E 20 通过，Web 两轮 32/34、33/34，默认冒烟遇文件占用，独立短章失败，长章补样通过。复核测试清单变化、删改理由和新增断言，不以旧数量判定通过。

## 三份逐项清单

1. **32 组**　从 [TRACKER](TRACKER.md) 逐行重放反例与正常路径。每行给出 HEAD、条件、测试、实际结果、证据、原结论差异和剩余风险。保留所有失败轮次，核 04 竞态 ≥10 次和 08 视频 ≥3 次的独立记录。
2. **34 域**　按 G47–80、T80–113、D255–288、R70–103 的 01–34 原序逐项执行。每行记录合成前置数据、输入、可达入口、操作链、结果、重启、兼容性、证据与缺口。覆盖导入和阅读、主题、AI、TTS、混音与电台、手账、双语、同步备份、维护、快捷命令和移动宿主。自动转换从真实输入验，C-ABI 从宿主调用验。回环服务只证明所测协议，真机和外部服务未测单列。
3. **219 个原 Action**　以 R221–439 原名为固定分母，逐名核当前声明、挂载根、触发控件、上游、执行分支、结果、测试和证据。分类为真实入口、间接调用、已确认退役，缺链或存疑单列并阻断。新增、改名、拆并另列对应关系。核 `TtsStart`、`InspectThemePackage` 的间接上游，06 的快切两项和调节四项，08 的宠物残留与合法伴读。退役项须有设计依据、理由和保留行为断言。测试直调、未挂载子树、清错匹配或选择器不能证明可达。

## 取证与交接

默认短章和长章各从 1280×820、1024×720 起步并宽窄往返。保留 step 40、57、61、搜索与完整结束记录。补 900×680、540×720、125% 与 200%、两语言、键鼠触控、九主题和自定义明暗、锁与解锁、离线与模拟配置、减动。原生 GPUI 外壳、含 WebView2 正文的实际窗口、普通电台舞台和 Playwright 成功及失败截图分开归档，注明坐标、样本与渲染层。核旧 JSON、迁移、二端合并、解包恢复和真实导出。

每个运行目录保留命令、版本、退出码、逐项日志、截图及哈希。汇总三份清单的总数、缺项、冲突、反证和阻断，更新跟踪与交接。仅将待验快照和原始材料位置交给全新只读会话，最后才对照整改结论。

---

## 阶段 09 实施与全量回归记录（2026-12-15 · `attempt-1`）

### 1. 现场与隔离环境摘要

- **宿主仓库**：`E:\reading_light`，分支 `main`，HEAD 保持 `790e1b498d54db87fe6ac2bbc4df1c039f738a1a`（零暂存、未提交、未重置、未触碰用户 `.env.local` 及真实书库/密钥）。
- **只读基线保护**：`docs/POST_DEV_AUDIT_REPORT.md` SHA-256 保持 `FDBC15ADCD27897056CC5C6F7E254C9723A91EFB0E0E6175077C4F99DF61E496`；`web/src/bridge.generated.ts` 宿主工作区未改动（SHA-256 `A6ADA1ED2DD524F21DBE292FF7609ED14F08D76D7FB03C60EFC74611C9DA0931`）；历史目录 `target/cold-eye-1213/` 与 `target/smoke-check/artifacts/` 零改动。
- **隔离干净 Windows 副本**：从宿主 HEAD + 阶段 01–09 待验 tracked 修改与新增文件（显式排除 `.env.local`、`docs/POST_DEV_AUDIT_REPORT.md`、`docs/remediation/`、`target/`，逐文件哈希见 `replica-manifest.log`）经本地暂存提交再**二次全新克隆**至 `target/remediation-stage09-clean`（Run 3 副本 HEAD 见 `replica-manifest.log`）。副本内 `core.autocrlf=true`、`Test-Path .env.local == False`、初始与终态 `git status --porcelain` 均为空、独立 `target/`、独立 `GLOW_E2E_PORT=4219`、空 `GLOW_ENV_FILE`、`GLOW_NO_DIALOG=1` 与独立 `GLOW_DATA_DIR`。
- **工具链版本**：`git 2.53.0.windows.1`、`task 3.52.0`、`node v25.8.0`、`cargo 1.96.1`。
- **本轮证据目录**：`target/remediation-evidence/20261214-004844/stage-09/attempt-1/`。

### 2. P1-14 根因定位、修复与故障注入验收

- **根因复现（Case 0）**：Windows 全局 `core.autocrlf=true` 且仓库缺 `.gitattributes` 时，检出的 `web/src/bridge.generated.ts` 与 `web/dist/*` 为 CRLF（`w/crlf`），索引记录 CRLF 字节长度；`export_bridge` / `esbuild` 写出 LF 后 `git diff --exit-code` 归一化内容相同退出 0，但 `git status --porcelain` 仍报 ` M`，导致旧 `Taskfile.yml` 的 `test -z "$(git status --porcelain ...)"` 误报退出 201。另 `web/build.mjs` 对 4 份 `.html`/`.css` 使用原始 `copyFile`，会把 Windows 检出的 CRLF 源码带入 `web/dist/`，使 `include_bytes!`/`include_str!` 嵌入字节跨平台不稳定。
- **实施修复（改动文件）**：
  1. 新增 `.gitattributes`：将 `web/src/bridge.generated.ts` 与 `web/dist/**` 显式锁定为 `text eol=lf`。
  2. 修改 `web/build.mjs`：将 `copyFile` 替换为 `copyNormalizedLf`，确保 `web/dist/` 全部 7 份产物恒为确定性纯 LF 字节（即使 Windows 上 `web/src/*.html` / `*.css` 为 CRLF）。
  3. 新增 `scripts/check-generated-sync.mjs` 并更新 `Taskfile.yml`（`check:contracts`、`check:web-dist`）：严格只读（绝不改 `.git/index`、不用临时索引、不清状态、不忽略文件），同时核查 `git ls-files --eol`、`git diff --exit-code`、`git diff --cached --exit-code`、`git status --porcelain=v1 --untracked-files=all` 与逐文件 HEAD/索引/工作区原始 SHA-256 及 LF 归一化 SHA-256；明确区分并阻断 EOL-only 漂移（CRLF vs LF）、内容漂移、已暂存变更、缺失/删除文件、额外未跟踪产物；仅当 `diff==0`、`diff --cached==0`、工作区==索引==HEAD 逐字节一致且为纯 LF 时才将陈旧索引 `stat` 缓存记为 `INDEX-STAT-ONLY` 诊断说明而不误报。
  4. 统一执行 `cargo fmt --all`（仅格式化阶段 01–08 已改动的 18 个 Rust 文件，未触碰任何无关文件），重建 `web/dist/`（`web/dist/radio.css` 归一为纯 LF，SHA-256 `5BC196D117D2C3168E102FA07544A250893A9EE3F3AE56333F58AD4FD406E25B`；`web/dist/radio.js` 保持 `FF8A00DE74E6BBDE8C96718FEC0BF9550F6680513D67D5EF81ED36B85B68DBB0`）。
- **新增发现（干净检出无预生成 fixtures 暴露的 2 处回退样本缺陷，留存失败轨迹并修复）**：
  - 在无预生成 `target/fixtures/hundred-years.epub` 的干净副本运行 `task test:all` 时，Run 1 暴露 `crates/core/src/sync_client.rs:1181`（回退生成 24,000 段压缩后 813,462 B < 1,100,000 B，退出 201，留存 `task-test-all-run1-first-fail.log`）；Run 2 暴露 `e2e/tests/sync_e2ee_e2e.rs:474`（回退生成 24,000 段压缩后 968,987 B < 1,000,000 B，退出 201，留存 `task-test-all-run2-full.log`）。两处均提高回退段落数（`24_000→42_000`、`24_000→36_000`），**保持 `> 1_100_000` 与 `> 1_000_000` 断言严格不变**，并在干净无 fixtures 副本验证 Run 3 全链通过。
- **P1-14 故障注入矩阵（`p1-14-fault-matrix.log` + `p1-14-fault-matrix-case1b.log`）**：

| 场景 | 注入内容与入口 | 预期 | 实际退出码与判定 |
|---|---|---|---|
| Case 0 修复前基线 | HEAD `790e1b4` 干净克隆跑旧 `task check:contracts` | 复现 201 误报 | `201`（`git diff` 0、`status` 非空，精确复现） |
| 干净重复生成 | 干净副本连跑 2× `task check:web-dist` 与 2× `task check:contracts` | 全 0、status 空、`i/lf w/lf` | `0, 0, 0, 0`（`gate-check-web-dist.log`, `gate-check-contracts.log`） |
| Case 1a CRLF 注入 | 向 `web/dist/radio.css` 与 `bridge.generated.ts` 注入 CRLF | 预检报 `EOL-ONLY drift` 退出 1；经 `task` 重生成后 0 | 预检 `1, 1`；重生成 `0, 0` |
| Case 1b 仅陈旧索引 stat | 旧 CRLF 检出叠加 `.gitattributes` + LF 重生成（`status` 仍报 ` M`） | 字节三方一致且纯 LF，输出 `INDEX-STAT-ONLY` 说明退出 0 | `0`（`NOTE: INDEX-STAT-ONLY`） |
| Case 2 过期绑定 | 提交被篡改的 `bridge.generated.ts` 后跑 `task check:contracts` | 报 `CONTENT drift` 失败 | `201`（必失败通过） |
| Case 3 源码/dist 不一致 | 修改 `web/src/reader.ts` 不更新提交后跑 `task check:web-dist` | 报 `CONTENT drift` 失败 | `201`（必失败通过） |
| Case 4 缺文件 | 4a 删除磁盘 `radio.css`；4b `git rm` 提交后跑 `task check:web-dist` | 4a 报 `MISSING`；4b 报 `UNTRACKED` | `1` / `201`（均失败通过） |
| Case 5 多余未跟踪产物 | 新建 `web/dist/extra-untracked.js` 跑 `task check:web-dist` | 报 `UNTRACKED artifact` 失败 | `201`（必失败通过） |
| Case 6 已暂存实质改动 | 改 `reader.ts` 重建并 `git add web/dist/reader.js`（普通 `git diff` 退出 0） | 报 `STAGED change` / `STAGED content drift` 失败 | `201`（成功拦截普通 diff 漏检） |

- **二进制内嵌字节核验（`embedded-bytes-normal.json`、`embedded-bytes-smoke.json`）**：
  - 正常构建 `target/remediation-stage09-clean/target/debug/glow-reading.exe`（92,092,928 B，SHA-256 `02eb51c6...`）与冒烟构建 `glow-reading.exe`（93,521,920 B，SHA-256 `e3d3f12b...`）均 **6/6 逐字节精确命中** `index.html`、`reader.js`、`reader.css`、`radio.html`、`radio.js`、`radio.css`（全部 `hasCr: false` 纯 LF），`reader.js.LEGAL.txt`（665 B，SHA-256 `e14ba3fd...`）确认为伴随许可文件（未内嵌）。

### 3. 必跑清单与四组合原生冒烟结果

| 命令（均在隔离干净 Windows 副本运行） | 退出码 | 关键计数 / 结果 | 证据日志 |
|---|---:|---|---|
| `task check:contracts`（×2） | `0` | 2/2 通过，`i/lf w/lf`，`status entries=0` | `gate-check-contracts.log` |
| `cargo test -p glow-core bridge --locked` | `0` | **8/8 passed**（绑定一致性、11/15/6、非法/错会话/取消/电台协议） | `test-core-bridge.log` |
| `task check:web-dist`（×2） | `0` | 2/2 通过，7 份 dist 全纯 LF，`status entries=0` | `gate-check-web-dist.log` |
| `task test:all`（Run 1 / Run 2 失败轨迹保留） | `201` / `201` | Run 1 停在 `sync_client` 回退样本；Run 2 停在 `sync_e2ee_e2e` 回退样本（均已修复） | `task-test-all-run1-first-fail.log`, `task-test-all-run2-full.log` |
| **`task test:all`（Run 3 全链无中断）** | **`0`** | `fmt:check` 0 → `lint:rust` 0 警告 → `lint:web` 0 → `check:contracts` 0 → `check:web-dist` 0 → `glow-core` **97/97** + `glow-mobile-ffi` **5/5** → `glow-e2e` **20/20**（2+5+5+4+4）→ `glow-reading --features ui-test` **105/105**（0 RefCell/a11y 错）→ Playwright **43/43**（37 reader + 5 radio-webgl + 1 radio-fallback，4.8m） | `task-test-all-run3-full.log`, `task-test-all-run3-summary.log` |
| `cargo test -p glow-reading --locked -- quotecard::tests::...` | `0` | **2/2 passed**（黄金文本像素与包围盒） | `test-quotecard-golden.log` |
| **`task smoke:win`**（默认短章 1280×820） | **`0`** | `step40_synced`、`search_results=1`、`gallery_ready=true`、`radio_ok`、`branches wide=true narrow=true`、`GLOW_SMOKE_OK`（25 产物） | `smoke-matrix/01-task-smoke-win-short-1280.log`, `smoke-matrix/short-1280-task-smoke-win/` |
| `smoke-windows.ps1` 短章 1024×720 | `0` | `step40_synced`、`branches wide=true narrow=true`、`GLOW_SMOKE_OK`（25 产物） | `smoke-matrix/02-smoke-short-1024.log`, `smoke-matrix/short-1024/` |
| `smoke-windows.ps1` 长章 1280×820 | `0` | `external_import_ok`、`step40_synced`、`GLOW_SMOKE_OK`（25 产物） | `smoke-matrix/03-smoke-long-1280.log`, `smoke-matrix/long-1280/` |
| `smoke-windows.ps1` 长章 1024×720 | `0` | `external_import_ok`、`search_results=18`、`step40_synced`、`GLOW_SMOKE_OK`（25 产物） | `smoke-matrix/04-smoke-long-1024.log`, `smoke-matrix/long-1024/` |

- **对比 R124–142 历史基线**：`glow-core` 88→**97**、`glow-mobile-ffi` 4→**5**、`glow-reading ui-test` 83→**105**、`glow-e2e` 20→**20**、Playwright 32/34 & 33/34→**43/43**、原生冒烟由锁文件/step 40/57/61 失败→**4/4 全部 `GLOW_SMOKE_OK`**。既有测试变更均已在阶段 02/03/04/06/07/08 保留失败轨迹并完成设计冲突裁决，本阶段零删除断言、零放松断言。

### 4. 三份逐项清单汇总与未测边界

- **32 组缺陷复验**（完整逐行表见 `matrix-32-defects.md`）：32/32 全部复验闭环（含复核阶段 04 独立 10× 竞态 `stage-04/attempt-2/race-10x/summary.json` 10/10 与阶段 08 独立 3× 视频 `stage-08/attempt-1/video-runs/final-v2-run-{1,2,3}/video-trace.json` 3/3 及非测试生产窗口 10s 0 帧探针 `prod-probes/summary-radio-real-v2.json`）。
- **34 项功能域非回归**（完整 01–34 逐行表见 `matrix-34-domains.md`）：34/34 均有可达入口、合成数据实测与重启/兼容验证，零删减、零占位入口。
- **219 个原 Action 核对**（完整逐名表见 `matrix-219-actions.md` 与 `actions-219-audit.json`）：以 R221–439 的 219 项为固定分母，**真实入口 213、间接调用 2（`TtsStart`、`InspectThemePackage`）、已确认退役 4（阶段 06 `ToggleThemePopover`/`CloseThemePopover`、阶段 08 `PetInteract`/`ToggleShowCompanions`）、缺链或存疑 0**；另列阶段 06 新增 8 项（全部具备真实 UI 触发与处理分支），当前 `mod.rs` 共 223 项。
- **未测范围与模拟边界（如实单列，不冒充实测）**：真实付费云端 AI 提供商、真实 GitHub 私有仓库与真实 OPDS（Calibre/Komga/Kavita）外网服务、真实第三方音频流与物理扬声器 60s 音量曲线、真实 GitHub Releases 更新下载安装、iOS/Android/Flutter 物理真机运行、Playwright 使用 SwiftShader 软件 WebGL（非原生硬件 GPU 长时电台视频压力）、Linux/macOS 实机 CI 运行。
- **移交阶段 10**：所有整改已完成并归档于 `target/remediation-evidence/20261214-004844/stage-01..09/`，交由全新只读终审会话独立核查 `E:\reading_light` 工作树、原始审计报告及各阶段证据后再作最终放行判定。

---

## 阶段 09 第 2 轮实施记录（2026-12-15 · `attempt-2` · 阶段 10 终审退回项 E-01 / E-02）

### 1. 背景与范围

阶段 10 第 1 轮独立终审结论为**不予放行**：32/32 组整改独立复核全部成立、34 域保留、219 动作零缺链、Run3 全链门禁与四组合冒烟均真实通过、源码层无 D294 否决条件；但按终审契约「证据缺失、矛盾未解不得放行」，退回 E-01（正常 exe 内嵌证据二进制灭失）与 E-02（宿主环境残留）。本轮**不改业务逻辑**（N-01 属阶段 01 责任，见 `stage-01/attempt-2/`），仅在隔离副本以**当前待验源码**重取证、重跑全链与冒烟，并归档二进制本体。

- **宿主仓库**：`E:\reading_light`，分支 `main`，HEAD 仍为 `790e1b498d54db87fe6ac2bbc4df1c039f738a1a`（零暂存、未提交、未重置；未读取 `.env.local` 内容、未触碰真实书库/密钥）。
- **隔离副本**：`target/remediation-stage09-clean/`（`core.autocrlf=true`、无 `.env.local`、独立 `target/`）。本轮把 N-01 整改后的 3 个待验文件（`crates/core/src/exporter.rs`、`crates/desktop/src/app/features.rs`、`crates/desktop/src/app/tests.rs`）叠加为副本提交 `bd21df3`，提交前后 `git status --porcelain` 均为空；副本与宿主**全部 228 个 tracked 文件 LF 归一化 SHA-256 逐一相同**（原始字节差异仅为宿主 LF / 副本 CRLF 检出差异），清单见 `stage-09/attempt-2/replica-round2-manifest.log`。
- **运行环境**：`GLOW_E2E_PORT=4219`、空 `GLOW_ENV_FILE`、`GLOW_NO_DIALOG=1`；工具链 `cargo 1.96.1`、`node v25.8.0`、`task 3.52.0`、`git 2.53.0.windows.1`。
- **本轮证据目录**：`target/remediation-evidence/20261214-004844/stage-09/attempt-2/`。

### 2. E-01 整改：重建正常 exe、重采内嵌字节证据并归档二进制本体

- **灭失事实复核**：`attempt-1/embedded-bytes-normal.json` 记录的正常 exe `02eb51c6…`（92,092,928 B）已被同阶段后续 `task smoke:win` 重建覆盖为冒烟版 `e3d3f12b…`；终审全盘扫描确认无任何留存 exe 匹配 `02eb51c6…`，正常 exe 一半无法独立复验。
- **处置顺序（严格先采证归档、后跑任何覆盖 `target/debug` 的构建）**：
  1. 先把阶段 09 已被终审独立复核通过的冒烟 exe（`e3d3f12b…`）原样归档为 `binaries/stage09-attempt1-smoke-e3d3f12b.exe`（避免同类灭失复发）；
  2. 在隔离副本以当前待验源码执行 `cargo build -p glow-reading --locked`（**无 `ui-test` / `smoke-test`**），得到正常 exe `866b1706…`（92,092,928 B），立即采集 `embedded-bytes-normal-build1.json` 并归档 `binaries/glow-reading-normal-866b1706.exe`；
  3. 其后才运行 `task test:all`（Run 4）与四组合冒烟（会覆盖 `target/debug`）；
  4. 全部取证结束后再做一次同命令正常重建，得到 `ce32af64…`（同大小），采集为最终 `embedded-bytes-normal.json` 并归档 `binaries/glow-reading-normal-ce32af64.exe`；冒烟 exe `00093da1…` 同步归档。
- **取证脚本**：`stage-09/attempt-2/collect-embedded-bytes.mjs`（本轮新增并随证据归档，可复跑）：记录 exe 大小 / SHA-256 / mtime、6 份内嵌资源（`index.html`、`reader.js`、`reader.css`、`radio.html`、`radio.js`、`radio.css`）的字节数、CRLF 标记、SHA-256、exe 内偏移与逐字节匹配结果，`reader.js.LEGAL.txt` 记为伴随许可文件（未内嵌），并记录二进制是否含 `GLOW_SMOKE_OK` 冒烟标记以区分正常 / 冒烟构建。
- **结果**：

| 构建 | exe SHA-256 | 大小 | 冒烟标记 | 内嵌 6/6 精确匹配 | 证据 |
|---|---|---:|---|---|---|
| 正常（第一次重建） | `866b1706e61b4aa5d3adca4448b83a275b02fa986cddea197f2a58be6f745402` | 92,092,928 | 无 | **6/6**（全部 `hasCr=false` 纯 LF） | `embedded-bytes-normal-build1.json` + `binaries/glow-reading-normal-866b1706.exe` |
| 正常（最终重建） | `ce32af6449e62eb9e13152221f1b89abcc431f609293e70d26096037d70c5b31` | 92,092,928 | 无 | **6/6**（全部 `hasCr=false` 纯 LF） | `embedded-bytes-normal.json` + `binaries/glow-reading-normal-ce32af64.exe` |
| 冒烟（`--features smoke-test`） | `00093da19eee8d1394748a8056ca74fb00aaaf67c05dbb6b76cc67cd0a2eb396` | 93,522,432 | 有 | **6/6** | `embedded-bytes-smoke.json` + `binaries/glow-reading-smoke-00093da1.exe` |
| 阶段 09 冒烟（已复核，原样归档） | `e3d3f12b6f28d7eca5e523c4acaf810228d0b724c8feebd19fa1ec6a2ceb91ac` | 93,521,920 | 有 | 终审已独立复核 6/6 | `binaries/stage09-attempt1-smoke-e3d3f12b.exe` + `../attempt-1/embedded-bytes-smoke.json` |

- **如实记录的边界**：debug 构建**非逐位可复现**——两次同源码同命令的正常构建 exe 哈希不同（`866b1706…` vs `ce32af64…`），但 6 份内嵌 Web 资源在两次构建中均 6/6 逐字节精确匹配且均为纯 LF；因此「哈希对应二进制本体」必须与 JSON 一同留存（`binaries/README.md` + `SHA256SUMS.txt`）。契约禁止以 `include_bytes!` 静态推演替代实测，本轮证据均为对真实 exe 的字节扫描实测。

### 3. 整改后源码的全链与冒烟复验（Run 4）

| 命令（隔离干净 Windows 副本，HEAD `bd21df3`） | 退出码 | 关键计数 / 结果 | 证据日志 |
|---|---:|---|---|
| `task test:all`（Run 4，无中断全链） | **`0`** | `fmt:check` 0 → `lint:rust` 0 警告 → `lint:web` 0 → `check:contracts` 0 → `check:web-dist` 0 → `glow-core` **98/98** → `glow-mobile-ffi` **5/5** → `glow-e2e` **20/20**（2+5+5+4+4）→ `glow-reading --features ui-test` **106/106** → Playwright **43/43**（4.4m） | `task-test-all-run4-full.log`, `task-test-all-run4-summary.log` |
| `task smoke:win`（默认短章 1280×820） | `0` | `step40_synced`、`search_results=1`、`gallery_ready=true`、`radio_ok`、`branches wide=true narrow=true`、`GLOW_SMOKE_OK`（25 产物） | `smoke-matrix/01-task-smoke-win-short-1280.log`, `smoke-matrix/short-1280-task-smoke-win/` |
| `smoke-windows.ps1` 短章 1024×720 | `0` | `step40_synced`、`branches wide=true narrow=true`、`GLOW_SMOKE_OK`（25 产物） | `smoke-matrix/02-smoke-short-1024.log`, `smoke-matrix/short-1024/` |
| `smoke-windows.ps1` 长章 1280×820 | `0` | `external_import_ok`、`search_results=18`、`step40_synced`、`GLOW_SMOKE_OK`（25 产物） | `smoke-matrix/03-smoke-long-1280.log`, `smoke-matrix/long-1280/` |
| `smoke-windows.ps1` 长章 1024×720 | `0` | `external_import_ok`、`search_results=18`、`step40_synced`、`GLOW_SMOKE_OK`（25 产物） | `smoke-matrix/04-smoke-long-1024.log`, `smoke-matrix/long-1024/` |

- **计数变化说明**：`glow-core` 97→**98**、`glow-reading ui-test` 105→**106**，均为 N-01 新增测试（核心 1 条 + 桌面 1 条）；其余计数与阶段 09 Run 3 完全一致，**零删除断言、零放宽断言**。
- 长章样本沿用阶段 04 夹具 `stage-04/attempt-1/fixtures/long-chapter-sample.epub`（SHA-256 `50104e77…`，`toc=3`），已复制到副本 `target/fixtures/` 后以 `GLOW_SMOKE_IMPORT` 导入，与阶段 09 长章日志的 `toc=3` / `search_results=18` 一致。

### 4. E-02 附注：宿主环境残留、O-1 强制顺序规则与 O-5 发布前置条件

1. **宿主 `web/src/bridge.generated.ts` 为 CRLF**（46 处 CRLF、7,392 B、SHA-256 `A6ADA1ED2DD524F21DBE292FF7609ED14F08D76D7FB03C60EFC74611C9DA0931`），违反本轮新增 `.gitattributes` 的 `text eol=lf`；但其 **LF 归一化 SHA-256 为 `513FCDD189C4F02A43619C072FA128C29C14685F833C49CA006319CEF40A0ADD`，与 HEAD blob 及隔离副本工作区文件完全一致**——即**无内容漂移，仅换行差异**。门禁确定性重生成（`task check:contracts`）即消除；隔离副本为 LF 且双门禁 2× 通过。
2. **宿主发布前置条件（O-5）**：在宿主不经 `contracts:generate` 直接调用 `node scripts/check-generated-sync.mjs -- web/src/bridge.generated.ts` 会由 `scripts/check-generated-sync.mjs:167` 判为 `EOL-ONLY drift` 并退出 `1`（门禁强度有意保留，不得放宽）。因此，**宿主任何打包、取证或门禁前，必须先经 `task check:contracts`（含 `contracts:generate`）或 `task build:desktop`（含 `task build:web`）完成确定性重生成**，使 `web/src/bridge.generated.ts` 与 `web/dist/**` 归一为纯 LF；**不得绕过门禁直接调用 `node scripts/check-generated-sync.mjs`，也不得直接打包**。该自愈过程仅消除换行差异，**不产生任何内容漂移**；核验命令如下：
   ```powershell
   git ls-files --eol -- web/src/bridge.generated.ts web/dist
   sha256sum web/src/bridge.generated.ts
   node -e "const fs=require('fs'),c=require('crypto'),{execFileSync}=require('child_process');const h=b=>c.createHash('sha256').update(b).digest('hex');const norm=b=>Buffer.from(b.toString('utf8').replace(/\r\n/g,'\n'),'utf8');const f='web/src/bridge.generated.ts';console.log({wtNorm:h(norm(fs.readFileSync(f))),idx:h(execFileSync('git',['cat-file','blob',':'+f])),head:h(execFileSync('git',['cat-file','blob','HEAD:'+f]))});"
   ```
3. **宿主 `target/debug/glow-reading.exe`（SHA-256 `9ac166ec6373055df41596416f112e62985a5c183ab985e338646d44a2a21ec7`，91,279,872 B，2026-12-13 构建）为陈旧构建**，不含当前 `reader.js` / `reader.css` 等 5 份资源。**任何人不得以该旧 exe 作为验收对象**；发布或验收前必须先执行 `task build:desktop`（= `task build:web` + `cargo build -p glow-reading --locked`）重建，再对重建产物取证。
4. **强制顺序规则（O-1 / E-01）**：凡以 exe 为验收对象时，必须严格遵守 **「① 重建 → ② 采证并归档 exe 本体与哈希 → ③ 才允许运行任何会覆盖 `target/debug` 的构建（`task test:all` / `task smoke:win` / `cargo test --features ui-test` 等）」**；覆盖构建之后的任何再次重建都**必须重新采证并归档新 exe 本体与哈希，且不得用其产物替代或覆盖已归档证据**。仅凭哈希记录或 `include_bytes!` 静态推演不得作为内嵌资源证据。`attempt-2` 全程 UTC 时序与最终正常重建晚于冒烟的过程偏差评估见 `stage-09/attempt-2/order-of-operations.md`。

### 5. 未测边界（维持声明，不以模拟冒充）

真实付费云端 AI 提供商、真实 GitHub 私有仓库与真实 OPDS 外网服务、真实第三方音频流与物理扬声器、移动真机（iOS/Android/Flutter）、长待机与真实硬件 GPU 长时电台压力、Linux/macOS 实机 CI 仍为**未测**；本轮未补测这些外部项，回环 / 模拟结果不冒充实测。

### 6. 阶段 10 第 2 轮复审非阻断观察项固化（2026-12-15 · O-1 至 O-6）

阶段 10 全新只读第 2 轮复审已独立判定 E-01 / N-01 / N-02 / E-02 四项**闭环、无阻断项、可放行（限该范围）**。本轮未改动任何业务源码、测试断言、门禁脚本或只读原件，仅将复审记录的 5 条非阻断观察项 + 1 条补充观察固化为可复核证据/记录：

- **O-1（过程偏差固化）**：新增 `stage-09/attempt-2/order-of-operations.md`，按 UTC 时间线完整列出 `attempt-2` 及 O-2 复跑的构建 / 采证 / 归档 / 测试 / 冒烟与 exe 哈希，显式标注最终正常重建 `ce32af64…`（`03:14Z`）晚于冒烟（`03:08–03:11Z`）的偏差及「两份正常二进制均已归档且复审 4/4 自洽、4×6/6 内嵌匹配、灭失风险已消除」的影响评估，并在本节与 `HANDOFF.md` 固化三步强制顺序规则。
- **O-2（冒烟 exe 身份显式化，采用证据级方案，不改仓库 tracked 源码）**：新增 `stage-09/attempt-2/smoke-with-exe-identity.ps1`，在隔离副本 `bd21df3` 先核验 `binaries/SHA256SUMS.txt` 4/4 一致并记录覆盖前 exe（`ce32af64…`，留存于 `smoke-matrix-round2/pre-run-check-before-smoke-build.json`），再按 O-1 顺序重建冒烟 exe（`97701888381d0ba2b5f3054a918ebb7b2c6a77f2b9812f3a834c2550acc69f46`，93,522,432 B）→ 采集 `smoke-matrix-round2/embedded-bytes-smoke-round2.json`（6/6 精确匹配、`containsSmokeTestMarker=true`）并归档 `smoke-matrix-round2/glow-reading-smoke-97701888.exe` + `SHA256SUMS.txt` → 重跑四组合（默认短章 1280×820 `task smoke:win`、短章 1024×720、长章 1280×820、长章 1024×720；长章沿用 `long-chapter-sample.epub` SHA-256 `50104e77…`，`toc=3`）。结果写入 `stage-09/attempt-2/smoke-matrix-round2/`（未覆盖 `smoke-matrix/`）：**4/4 退出 `0`、`smokeOk=true`、各 25 产物，且四组合 `exe-identity.json` 均满足 `before == after == 97701888…`（与归档冒烟 exe 一致）**。
- **O-3（34 域矩阵附录）**：不改动 `attempt-1/matrix-34-domains.md`，新增 `stage-09/attempt-2/matrix-34-domains-addendum.md` 按 01–34 原序逐域标注变化，对域 26 / 27 / 28 明确 N-01 锁态单书 Markdown 额外省略 `## 完读纪念信` 与「关联手账与回响」段、解锁态与 Vault 输出逐字节不变（证据指向 `stage-01/attempt-2/` 与 `stage-09/attempt-2/task-test-all-run4-*.log`）；34 域矩阵以 `attempt-1` + `attempt-2` 附录合读。
- **O-4（D 编号溯源）**：新增 `docs/remediation/DECISION_INDEX.md` 覆盖全部 43 项去重 `D` 编号引用，映射至 `DESIGN.md` 章节号、行号与关键原文片段，过滤假阳性（`S01_HL_ALLOWED_UNIQUE_D04`、`D3D11`、`#3D7A52`、`#D99852`、`ED48C2E7DA67` 与 SHA-256 片段），并在 `docs/remediation/DECISIONS.md` 各行仅补 `DESIGN.md` 章节/行号锚点（未改动任何裁决内容，未修改 `DESIGN.md`）。
- **O-5（宿主 CRLF 发布前置条件）**：已写入本节第 2 条与 `HANDOFF.md`，未修改 `scripts/check-generated-sync.mjs`。
- **O-6（DESIGN §5 字面与 N-01 更严行为）**：已在 `docs/remediation/DECISIONS.md` 与 `docs/remediation/DECISION_INDEX.md` 记录「本轮行为严于 `DESIGN.md` §5 字面，属保守收紧、不构成冲突；`DESIGN.md` 未被修改」。

### 7. 移交

本轮观察项 O-1 至 O-6 已固化落盘，现移交**全新只读阶段 10 会话复审（第 3 轮）**（复审范围：5 条观察项 + 补充观察 O-6 的固化情况，以及本轮是否引入任何新的生产 / 门禁 / 断言改动）；整改与固化完成**不构成最终发布授权**。


---

## 阶段 09 第 3 轮整改记录（2026-12-15 · `attempt-3` · 阶段 10 第 3 轮复审退回项 N-03 / N-04 / N-05 / O-7 / 未解细节 1.5）

### 1. 背景、隔离环境与零改动边界

- 阶段 10 第 3 轮全新只读复审已独立判定：上一轮「零生产/门禁/断言改动」声明成立，O-2 / O-3 / O-4 / O-5 / O-6 固化成立，O-1 固化部分成立；因 N-03 / N-04 / N-05 / O-7 与未解细节 1.5 结论为「不予放行（限本轮范围）」。
- 本轮全部实测在隔离副本 `E:\reading_light\target\remediation-stage09-clean`（`HEAD = bd21df3367feeb0cd014cbed6d63b8738c633ad1`，`git status --porcelain` 为空，无 `.env.local`，`GLOW_E2E_PORT=4219`，`GLOW_ENV_FILE=""`，`GLOW_NO_DIALOG=1`）执行；工具链版本：`git 2.53.0.windows.1`、`task 3.52.0`、`node v25.8.0`、`cargo 1.96.1`、`rustc 1.96.1`。
- **零生产/门禁/断言改动**：经只读排查证实未解细节 1.5 非产品缺陷，本轮**未改动任何业务代码、测试断言、门禁脚本（`scripts/check-generated-sync.mjs`）、`Taskfile.yml`、`.gitattributes`、`web/build.mjs`、只读原件或既有 `stage-01..09` 证据文件**；所有宿主 git 只读查询均携带 `GIT_OPTIONAL_LOCKS=0` / `--no-optional-locks`，未改 `.git/index`。

### 2. 严守 O-1 强制顺序的建包与归档汇总

| 阶段 / 目录 | 构建命令 | exe 文件名与 SHA-256 | 大小 | 冒烟标记 | 内嵌 6/6 逐字节匹配 | 顺序合规性 |
|---|---|---|---:|---|---|---|
| `stage-08/attempt-2`（N-05，并供 `stage-05/attempt-2` N-04 复用） | `cargo build -p glow-reading --locked`（无 `ui-test`/`smoke-test`） | `glow-reading-normal-a49e88fa.exe` (`a49e88fa47cd900064fe0aa6eea2de6be281858e27c6523d8e0eff4b9559c618`) | 92,092,928 | 无 | **6/6**（全纯 LF，`embedded-bytes-normal.json`） | ① 重建 → ② 立即采证归档 → ③ 跑完 N-05 与 N-04 后才进入冒烟重建 |
| `stage-09/attempt-3/smoke-matrix-clean`（N-03 A 方案） | `cargo build -p glow-reading --features smoke-test --locked` | `glow-reading-smoke-d77bedb4.exe` (`d77bedb40546a3e0f4d36137935b2c82ef6e23cf8c65ed4fd66d808de02f90c6`) | 93,522,432 | 有 | **6/6**（全纯 LF，`embedded-bytes-smoke-clean.json`） | ① 重建 → ② 立即采证归档 → ③ 跑四组合干净冒烟；**跑后未再覆盖 `target/debug`** |

### 3. 逐项整改结果

1. **N-03（A 方案 · 全新空数据目录四组合冒烟 + O-1 时序附录）**：
   - 先备份副本原有 `smoke-check` 与 `smoke-round2-*` 4 份 `state.json` 至 `stage-09/attempt-3/round2-state-snapshots/`，将副本 `target/smoke-check` 迁出备份，确保 combo 1 `task smoke:win` 与 combo 2–4（`target/smoke-attempt3-{short-1024,long-1280,long-1024}`）全部从**全新空数据目录**启动；运行前校验 `stage-09/attempt-2/binaries/SHA256SUMS.txt` 4/4、`stage-08/attempt-2/SHA256SUMS.txt` 1/1 及长章夹具 `long-chapter-sample.epub`（SHA-256 `50104e77…`）。
   - 经 `stage-09/attempt-3/smoke-with-clean-data.ps1` 实测（`run-n03-clean-smoke.log`、`smoke-matrix-clean/summary.json`）：
     - `01-short-1280-task-smoke-win`：退出 `0`、`GLOW_SMOKE_OK`、25 产物、`before == after == d77bedb4…`、划线 1 条（`09:53:00.435Z`）与手账 2 条（`09:52:59.261Z` / `09:53:06.198Z`）全落于窗口 `09:52:52Z–09:53:25Z`；`echo-panel.png` 显示「留下划线」。
     - `02-short-1024`：退出 `0`、`GLOW_SMOKE_OK`、25 产物、`before == after == d77bedb4…`、划线 1 条（`09:53:32.855Z`）与手账 2 条全落于窗口 `09:53:27Z–09:53:57Z`；`echo-panel.png` 显示「留下划线」。
     - `03-long-1280`：退出 `0`、`GLOW_SMOKE_OK`、25 产物、`before == after == d77bedb4…`、划线 1 条（`09:54:04.860Z`）与手账 2 条全落于窗口 `09:53:59Z–09:54:31Z`；`echo-panel.png` 显示「留下划线」。
     - `04-long-1024`：退出 `0`、`GLOW_SMOKE_OK`、25 产物、`before == after == d77bedb4…`、划线 1 条（`09:54:37.861Z`）与手账 2 条全落于窗口 `09:54:32Z–09:55:02Z`；`echo-panel.png` 显示「留下划线」。
   - 新增 `stage-09/attempt-3/order-of-operations-addendum.md`（不改写 `attempt-2/order-of-operations.md`）：逐项补记 `2026-12-15T07:24:50Z–~07:27Z` 首轮四组合执行（含各数据目录、时间戳与 UTF-16LE 误报丢弃原因），显式列出 O-2 归档轮 combo 1/3/4 未新建划线的事实与原因，并附本轮完整 O-1 UTC 时序。
2. **N-04（会签阶段 05 · `stage-05/attempt-2/`）**：
   - 使用正常生产 exe `a49e88fa…` 与归档脚本 `capture-n04-echo-composites.ps1`（`Graphics.CopyFromScreen`，不改 `smoke.rs`），留存 Run 1/2 失败记录，Run 3 退出 `0` 完成 `1280×820`（`native-composite-1280-echo-panel.png`，`ef4501ee…`，逻辑 `928+16+300`，交集 `0`）与 `1024×720`（`native-composite-1024-echo-panel.png`，`9b68f5f8…`，逻辑 `672+16+300`，交集 `0`）两张原生桌面合成图与 `native-window-metrics.json`（DPI 120 / 1.25×），正文真实文字与蓝底选句清晰可读，与既有 `stage05_p1_01_*`（106/106）及 Playwright（43/43）一致。
3. **N-05（会签阶段 08 · `stage-08/attempt-2/`）**：
   - 使用正常生产 exe `a49e88fa…` 与 `GLOW_PERF_TRACE_FILE` 重跑阶段 08 场景集（留存 Run 1–4 失败轨迹，Run 5 退出 `0`，`before == after == a49e88fa…`）：书房冷启（>12s 无电台）、书房减动、手账（实达 `Journal`）、手账锁态（实达锁态 `Journal`，优于阶段 08）、真实书页（实达 `Reader`）、电台进台前 >2000ms 无实例 → 最小化 10s → 恢复 → 单次 `Esc` 返回 `Shelf` 10s，全 7 段 ≥10s 稳态观察窗均测得 `0` 重绘、`0` `motion_frame_requests` 增量、`0` 唤醒、`0` 子视图连续帧（详表对照见 `stage-08/attempt-2/README.md` 与 `summary.json`）。
4. **O-7（记录准确性）**：
   - 已在 `HANDOFF.md` 与 `TRACKER.md` 追加更正行，并落盘 `stage-09/attempt-3/o7-git-status-verification.txt`（47 内容差异 + 1 仅索引 stat `web/dist/radio.css` `5bc196d1…` + 4 未跟踪）。
5. **未解细节 1.5（combo 2 按钮标签核查）**：
   - 只读排查证实**非产品缺陷（零代码改动）**：原图 `smoke-matrix-round2/02-short-1024/artifacts/echo-panel.png`（`9cd69909…`，mtime `07:30:13.5029414Z`）实为启用态亮白「留下划线」（4 字，无琥珀激活环），且早于 `Action::Highlight` 写入时间（`07:30:13.5034886Z`，Δ = `+0.547 ms`），与代码逻辑完全一致，详见 `stage-09/attempt-3/combo2-highlight-label-investigation.md` 与 `combo2-crops/`。

### 4. 未测边界维持与移交第 4 轮全新只读复审

- **未测外部边界（如实单列，不以模拟冒充）**：真实付费云端 AI、真实 GitHub 私有仓库与真实 OPDS 外网、真实第三方音频流与物理扬声器、真实 GitHub Releases 下载安装、移动真机、长待机与真实硬件 GPU 长时压力、Linux/macOS 实机 CI 仍为未测。
- **移交声明**：本轮退回项整改与取证已全部落盘，现移交**全新只读阶段 10 会话（第 4 轮复审）**——要求：**先独立判定、最后对账；全程只读；不得代改记录；不得自行宣布放行；重点核查本轮退回项闭环与是否引入新的生产/门禁/断言改动。整改完成不构成最终发布授权。**
