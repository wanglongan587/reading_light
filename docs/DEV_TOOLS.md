# 开发工具与门禁（DEV_TOOLS）

> 本文件记录仓库里**只在开发期使用**的探针、护栏与视觉基线的口径，避免把「工具失败」误读成「产品回归」。
> 面向用户的规格仍以 `DESIGN.md` 与 `docs/UI_TRIAGE_CONTRACT.md` 为准。

## 1. 电台舞台探针（`web/tools/`）

| 工具 | 用途 | 典型命令 |
|---|---|---|
| `probe-scene.mjs` | 单场景 WebGL2 截图 + 调试快照（`compileOk` / `linkOk` / `glError` / `rafCount`） | `node tools/probe-scene.mjs rain_glass station shots/x.png 3000` |
| `probe-many.mjs` | 一次会话截多个场景 | `node tools/probe-many.mjs shots/final rain_glass,aurora_veil station 4000` |
| `shot-*.mjs` / `seq*.mjs` | 控制台弹层、连续帧、单点截图 | 见 `web/tools/` |
| `perf-guard.mjs` | 三个代表场景的帧时间 p50/p95 护栏 | `node tools/perf-guard.mjs` |

**`perf-guard.mjs` 的口径（重要）**：预算为 p95 ≤ 50ms，**在软件光栅（SwiftShader）下必然失败**——本机实测
`rain_glass` p50 16.7ms / p95 299.9ms、`aurora_veil` p50 16.7ms / p95 183.3ms、`star_river` p50 16.7ms / p95 266.7ms
（数据取自共享机器单轮，renderScale 1.00 / 1.00 / 0.72）。它是**开发期护栏**，用来在真 GPU 机器上发现回归，
**不接 CI**；在无 GPU 的 CI 或本机软件 GL 下看到非零退出码属于预期，不代表产品退化。

## 2. 视觉回归基线（`web/tests/__screenshots__/visual/`）

- 由 `web/tests/visual.spec.ts` 用 `expect(page).toHaveScreenshot()` 生成，固定 viewport / DPR / 字体 / `animations: 'disabled'`，
  阈值 `maxDiffPixelRatio: 0.01`。
- **基线是平台相关的**（文件名带 `-win32`）。非 Windows 机器跑 `--project=visual` 会因缺基线失败；
  `task test:web` 与 CI 只跑 `reader` / `radio-webgl` / `radio-fallback`，视觉项目由 `task test:visual` 单独跑。
- 刷新基线：`cd web && npx playwright test --project=visual --update-snapshots`，**随后必须再跑一次不带 `--update` 的全绿**才算稳定。
- 基线只证明「同一环境下画面没变」，不证明「设计更好」——审美判断见 `docs/DESIGN_REVIEW.md` 与 `docs/review/`。

## 3. 无障碍门禁（`web/tests/a11y.spec.ts`）

- `@axe-core/playwright`，tag 限 `wcag2a/2aa/21a/21aa`；**critical / serious 必须为 0**。
- moderate / minor 必须在 `ACCEPTED_NON_BLOCKING` 里逐条登记理由；`incomplete`（如电台读数的 `color-contrast`）只上报、不判定。
- `DISABLED_RULES` 目前为空：第三轮发现的两条 serious（`scrollable-region-focusable`、`aria-prohibited-attr`）已修复并重新启用规则。

## 4. 设计令牌与对比度（`design/tokens/`、`scripts/`）

- 真源：`design/tokens/glow.tokens.json`（W3C DTCG 2025.10）。
- `node scripts/tokens-build.mjs [--check]` → 生成 `web/src/tokens.generated.css` 与 `crates/core/src/tokens.generated.rs`（**本轮只生成、未接线**，避免双真源）。
- `node scripts/check-contrast.mjs` → 对真源声明的前景/背景组合逐条验 WCAG 2.2 比值（正文 ≥7.0、辅助/强调 ≥4.5、焦点/边界 ≥3.0），当前 218 组组合 0 不达标。
- `node scripts/check-token-drift.mjs`（`task check:tokens`）→ 断言真源与 `crates/core/src/theme.rs` 的九套内置空间配色不漂移；派生色显式登记为不校验。

## 5. 评审与取证

- `docs/review/`：第三轮的三份只读评审报告（代码评审 / 证据审计 / 视觉评审），含像素级实测与证据边界。
- `docs/lanes/`：各实现 lane 的自述报告（做了什么、验证命令、风险与待裁决）。
- 真机取证用 `cua_repl` + 真实 `glow-reading.exe`（`GLOW_DATA_DIR` 隔离数据）；CUA 截图在 GPUI/WebView 合成下偶发缺字形，
  文本级结论应以窗口级截图或 AX 树复核。
