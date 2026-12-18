# Lane · web-quality（无障碍门禁 / 视觉基线 / 设计令牌真源）

分支 `lane/quality`，worktree `E:/wt/quality`，Playwright 端口 `GLOW_E2E_PORT=4203`。

## 做了什么

1. **axe-core 无障碍套件** — 新增 `web/tests/a11y.spec.ts`（新增 devDependency `@axe-core/playwright@4.14.1`，已写入 `web/package.json` / `package-lock.json`）。
   - 扫描对象：阅读面（`/index.html` 用桥接 `open` 打开 `/book.epub` 之后的真实状态）与电台页（`/radio.html` 收到 `sync_stations` + `sync_state` + `set_active` 之后）。
   - 规则集：`wcag2a` / `wcag2aa` / `wcag21a` / `wcag21aa`（未启用 `wcag22aa`：axe-core 只有 `wcag22aa` 累积 tag 且 2.2 规则默认关闭，本轮不纳入判定）。
   - 判定：`critical` / `serious` 必须为 0；`moderate` / `minor` 必须逐条登记在 `ACCEPTED_NON_BLOCKING`（含理由与目标选择器），未登记即失败；`incomplete` 只上报不判定，完整结果以 `axe-<surface>.json` 附件落盘。
   - 已知例外走 `disableRules`（两条，见下文「需要主会话裁决的事项」），注释里写明违规选择器、修法、责任 lane 与删除时机。

2. **视觉回归基线** — 新增 `web/tests/visual.spec.ts`，**8 张基线**提交在 `web/tests/__screenshots__/visual/`：
   - 阅读面 3 套主题 × 2 种排版：`reader-{paper,night,spirited}-book-style-{on,off}-win32.png`（`paper` 经典亮色、`night` 暗色、`spirited` 为六套水彩空间之一）。
   - 电台 2 个场景：`radio-rain-glass-win32.png`、`radio-aurora-veil-win32.png`。
   - 固定项：project 里钉死 viewport `1024×720` + `deviceScaleFactor: 1` + SwiftShader GL 参数；断言显式传 `animations: 'disabled'`、`caret: 'hide'`、`scale: 'css'`、`threshold: 0.1`、`maxDiffPixelRatio: 0.01`；阅读面用钉死的字体栈（`"Noto Serif SC"` 打头，本机已安装）且不发 `font_url`；电台用 `?renderScale=1&particleDensity=0.35` 关掉分辨率调速器、`reduced_motion: true` 冻结舞台、`page.clock.setFixedTime` 钉死顶栏时钟、显式关掉首进仪式提示并等 `data-top-idle="true"` 收敛态。
   - 阅读面主框架注入冻结样式（禁动画/过渡/光标、隐藏 `#reading-progress`——其宽度随 CFI 抖动）；电台因 CSP `style-src 'self'` 不能注入内联样式，改用上面的时钟/状态固定手段。

3. **设计令牌真源 + 对比度门禁**
   - `design/tokens/glow.tokens.json`：W3C DTCG 2025.10 形态（颜色为 `{"colorSpace":"srgb","components":[...],"hex":"..."}` 对象型，尺寸/时长为 `{value,unit}` 对象型），收录 DESIGN.md §2.1 九套空间、§2.2 双极性语义色 + 四色墨痕 + 输入边界色、§2.3 排版与命中区尺寸、§6.2 电台三色、§6.3 动效时长与曲线；根 `$extensions["com.glow.contrast"]` 声明阈值与必须验算的前景/背景组合。
   - `scripts/tokens-build.mjs`（零依赖）：校验 DTCG 形状 + hex↔components 互逆，生成 `web/src/tokens.generated.css`（`:root` 扁平变量 + 九个 `html[data-theme="<id>"]` 作用域块）与 `crates/core/src/tokens.generated.rs`（**只生成不接线**，无任何 `mod` 引用，rustfmt 干净）。支持 `--check`（LF 归一化后比对，防 Windows autocrlf 误报漂移）。
   - `scripts/check-contrast.mjs`：对 218 个前景/背景组合（含墨痕 0.24/0.30 合成后的正文对比）按 DESIGN.md §2.2 公式算未四舍五入的比值，断言正文 ≥7.0、辅助/强调 ≥4.5、焦点/边界 ≥3.0；另加「每个颜色令牌至少出现在一个组合里」与「声明极性与纸面亮度一致」两条防漏检查，不达标非零退出。

4. **Playwright 配置与 Taskfile**
   - `web/playwright.config.ts`：新增 `a11y` 与 `visual` 两个 project，并新增 `snapshotPathTemplate: '{testDir}/__screenshots__/{projectName}/{arg}-{platform}{ext}'`（默认会落到 `visual.spec.ts-snapshots/`，与要求的目录不符）。既有三个 project 未改。
   - `Taskfile.yml`：**已新增** `check:contrast`、`test:a11y`、`test:visual` 三个 task（只新增，未改任何已有 task）。

## 验证命令与结果

| 命令 | 结果 |
|---|---|
| `node scripts/tokens-build.mjs` | 通过，生成 94 个令牌到两个生成物 |
| `node scripts/tokens-build.mjs --check` | 通过（生成物与真源一致，幂等） |
| `node scripts/check-contrast.mjs` | **通过**：218 组合、0 不达标、65 个颜色令牌 0 未覆盖 |
| `cd web && npm run build` | 通过（`tsc --noEmit` + esbuild 干净） |
| `GLOW_E2E_PORT=4203 npx playwright test --project=a11y` | **2 passed**（14.3s） |
| `GLOW_E2E_PORT=4203 npx playwright test --project=visual --update-snapshots` | **8 passed**，写入 8 张基线 |
| `GLOW_E2E_PORT=4203 npx playwright test --project=visual`（复跑） | **8 passed**（36.5s），8 张全部与基线一致，软件 GL 下无抖动 |
| `cargo fmt --all -- --check` | 干净 |
| `rustfmt --edition 2021 --check crates/core/src/tokens.generated.rs` | 干净 |

对比度门禁末行输出：

```
[check-contrast] 218 pairs checked across 9 spaces; 0 failing; 65 color tokens, 0 unchecked.
[check-contrast] OK: every declared pair meets its DESIGN.md §2.2 threshold.
```

抽查与 DESIGN.md §2.1/§2.2 公布值一致（例：`body-text-on-paper.forest 12.69:1`、`accent-on-backdrop.forest 4.92:1`、`input-border-on-paper.night 3.37:1`、`semantic-on-paper.forest.danger 5.59:1`）。门禁非空转已验证：把 `forest.muted` 改成 `#9fb0c0` 后，`aux-text-on-paper.forest 2.16`、`aux-text-on-backdrop.forest 1.83` 立即被判失败。

**axe 结果（本次实跑）**

- 阅读面：0 违规、0 incomplete、17 条规则检查通过。
- 电台页：0 违规、**2 条 incomplete**（`color-contrast` on `#fm-readout` / `#volume-readout`）——文字压在动画画布与玻璃层上，axe 无法自动判定，需人工复核；21 条规则检查通过。
- `moderate` / `minor`：**本次为 0 条**，因此 `ACCEPTED_NON_BLOCKING` 为空数组（后续若出现必须逐条登记理由，否则套件失败）。
- 被 `disableRules` 关闭的两条（原始 axe 输出）：
  - `serious scrollable-region-focusable` — `#epubjs-container-<uuid>`（`.epub-container`）：`Element should have focusable content / Element should be focusable`。
  - `serious aria-prohibited-attr` — `.vol-icon-label`：`aria-label attribute cannot be used on "label" elements with no valid role attribute`。

## 与 DESIGN.md 的关系

- 令牌数值逐项取自 DESIGN.md §2.1（九空间五色槽）、§2.2（语义色/墨痕/输入边界）、§2.3（字号、版心、命中区、焦点环）、§6.2（电台胡桃底/灯琥珀/纸字）、§6.3（140/160/200ms + 减动 100ms + `cubic-bezier(0.22,1,0.36,1)`）。
- 对比度门禁的三个阈值就是 §2.2 的正文 ≥7.0、辅助/强调 ≥4.5、焦点/边界 ≥3.0，判定用 §2.2 规定的归一化 → 相对亮度 → 未四舍五入比值；与 `crates/core/src/theme.rs` 的 `relative_luminance` / `contrast_u32` / `blend_over` 公式一致。
- 视觉基线只做「回归取证」，不替代 DESIGN.md 的主观验收；主题选择覆盖 §2.1 的经典亮色、暗色与水彩各一。
- 本轮**没有改任何现有主题代码去消费令牌**（避免双真源），生成物仅落盘。

## 风险与未完成项

1. **`book_style` 开关目前不产生差异**：本 worktree 的 `web/src/reader.ts` 尚未消费 `BridgeTheme.book_style`（契约字段已存在，reader lane 正在接 `data-book-style`）。实测 `reader-*-book-style-on` 与 `-off` 基线 **MD5 完全相同**。reader lane 合并后必须重跑 `--project=visual --update-snapshots` 重新生成 `on` 那三张。
2. **基线是机器相关的**：Playwright 明确渲染随 OS/浏览器构建/硬件/电源变化，基线只在生成它的环境（Windows + 仓库锁定的 Chromium + SwiftShader）有意义；`snapshotPathTemplate` 已带 `-win32` 后缀防止跨平台误比。
3. **电台基线冻结的是「减动一帧」态**，不是动态播放态；动态观感仍靠人工/CUA 走查。
4. **两条 serious 违规是真实缺陷**，目前以 `disableRules` 暂时放行（见下）。修复合并后需删掉对应条目并重跑 `test:a11y`。
5. **电台 2 条 `color-contrast` incomplete 未判定**，需人工确认 `#fm-readout` / `#volume-readout` 在玻璃层上的实际对比。
6. **令牌迁移清单（本轮只建真源与门禁，未接线）**：
   - `web/src/reader.css` 的 `:root` 手写值（`--paper:#f8fcff` / `--ink:#1a324c` / `--muted-ink:#4a627a` / `--accent:#1f66a6` …）与 `html[data-dark="yes"]` 墨痕覆写 → 改为引用 `tokens.generated.css`；注意 CSS 默认 `--muted-ink:#4a627a` 与 DESIGN `forest` 的 `#425F7D` 不一致，属既有数值漂移，迁移时需裁决。
   - `web/src/reader.ts` 的 `mutedInkColor()` / `scrollbarThumbColor()` 派生逻辑 → 与令牌里的 `muted` / `border` 对齐（当前 WebView 侧 muted 由 paper+text 派生，桥接不传 muted/backdrop）。
   - `crates/desktop` 的 `BridgeTheme` 拼装（`crates/desktop/src/app/mod.rs`）与 `crates/core/src/theme.rs` 的主题表 → 由 `tokens.generated.rs` 供给；接线时给 `crates/core` 加 `mod tokens_generated;`。
   - `web/src/radio/radio.css` 的胡桃底/灯琥珀/纸字 → 引用令牌里的 `color.radio.*`。
   - 接线后把 `node scripts/tokens-build.mjs --check` 与 `check:contrast` 接进 CI（`test:all` / `ci` 本轮**未改**）。
7. 未运行 reader / radio 既有套件（按指令不扩范围）；未跑 `cargo clippy`（本轮无 Rust 编译单元变化，生成文件不在模块树内）。

## 需要主会话裁决的事项

1. **两条 serious 违规的处理（已按主会话裁决执行，待修复合并后收口）**
   - `scrollable-region-focusable` / `.epub-container`（`#epubjs-container-<uuid>`）→ reader lane 修（`tabindex="0"` + `role="region"` + 可访问名称）。
   - `aria-prohibited-attr` / `label.vol-icon-label`（`web/src/radio/index.html:120` 的 `data-i18n-aria`）→ radio lane 修（去掉该属性，滑块本身已有 `aria-label`）。
   - 合并后请删除 `web/tests/a11y.spec.ts` 里 `DISABLED_RULES` 的对应条目并重跑 `test:a11y` 确认门禁变严且仍绿。
2. **令牌迁移的落地顺序与 `--muted-ink` 漂移**（CSS 默认 `#4a627a` vs DESIGN `#425F7D`）由谁改、改成哪个值。
3. **是否把 `check:contrast` / `tokens-build --check` / `test:a11y` / `test:visual` 接进 `Taskfile.yml` 的 `test:all` 与 `ci`**（本轮按「只新增 task」的要求未改这两个既有 task）。
4. **视觉基线的更新策略**：是否要求基线变更走独立 PR + 设计负责人审批，以及是否固定一台 Windows runner 复现。
