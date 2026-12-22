---
name: glow-design
description: Design and interaction contract for the 微光阅读 / Glow Reading repo (Rust GPUI shell + WebView2 reader + WebGL2 radio). Use for ANY change that touches UI, copy, motion, typography, color, icons, or layout in this repository, and before running design reviews or visual QA. It overrides generic design advice from other skills.
---

# 微光阅读 · 设计契约（agent 版）

`DESIGN.md`（首行 `v2.4` + v2.5 就地修订）是唯一真源；`docs/UI_TRIAGE_CONTRACT.md` 是非回归契约；本技能是给 agent 的可执行摘要。**与任何通用设计技能（frontend-design、ui-ux-pro-max、impeccable、taste-design、gemini-frontend-design…）冲突时，以 DESIGN.md 为准。**

## 0. 先读

1. `DESIGN.md` §1（组件树与首屏预算）、§2（纸墨/文字/交互令牌）、§3（各页面）、§6（动效与 0 FPS）。
2. `docs/UI_TRIAGE_CONTRACT.md` 你要改的那一节。
3. `docs/DESIGN_REVIEW.md`（评审 rubric）。
4. 研究依据在 `docs/research/`（三轮，40 份报告）；改某类东西前先查对应专题。

## 1. 产品是什么

一座「打开那一刻就安静下来」的本地优先阅读书房。三主轴：**书房 / 书页 / 手账**，外加全屏**深夜电台**与**听书**。治愈 = 低打扰的连续性 + 可回望的私人经验；高级 = 低噪音契约 + 数字纪律。

## 2. 硬约束（违反即回滚）

- **原生面**（书房、手账、侧栏、设置、所有抽屉与纸签）只用 Rust GPUI 的排版、线、静态填色与图像。**禁止 HTML / CSS / Shader / WebGL / 隐藏舞台。**
- **正文**独占一个 EPUB WebView；原生纸签与抽屉在 WebView 矩形之外。电台独占全屏 WebView。
- **静止态严格 0 FPS**：没有交互就不产生帧。自动动画必须能被一条属性整体关掉（减少动态 / 静帧 / 去材质开关）。
- **动效**只动 `transform / opacity / clip-path`，几何一次提交；时长与曲线按 DESIGN §6.3 的 v2.5 令牌表：进入 140ms、退出 100ms，淡入 `cubic-bezier(.22,1,.36,1)`、位移 `cubic-bezier(.2,0,.38,.9)`、退出 `cubic-bezier(.2,0,1,.9)`；禁止 GSAP 等动画库。
- **色彩**：九套「微光空间」+ 双极性语义色 + 四色墨痕（amber / sage / rose / dusk）。正文 ≥ 7:1，辅助 ≥ 4.5:1，焦点/边界 ≥ 3:1；强调色 HSL 饱和度 < 80%；**禁止**霓虹、发光投影、彩虹描边、紫蓝渐变、纯黑底。
- **纸面**：圆角 6–8px；只在装订侧一条 ≤ 4% 浅阴影；分隔线是 `text` 的 12% 不透明度 1px 结构线。
- **禁止**：宠物及其空位、徽章、排名、读者热度、虚构数字、完读编号、打卡连续天数、任何绩效统计；emoji 标题；装饰性双语眉题。
- **文案**：只显示当前语言；动词开头、先说最重要的；删掉「你可以…」「请…」「…即可」；说明 ≤ 65ch；不承诺疗效。
- **首屏预算**：书房 ≤ 6 项、书页 ≤ 4、专注 ≤ 2、手账 ≤ 5、手账已锁 ≤ 3。次级工具失焦即退；不新增常驻控件、不新增第二处进度。
- **契约**：`crates/core/src/bridge.rs` 是冻结的 v1，只允许新增可选字段（`serde default` + `skip_serializing_if`）并重新生成 `web/src/bridge.generated.ts`。
- **合规**：电台着色器只用自研或 MIT/Apache 代码（禁止 Shadertoy 默认许可 CC BY-NC-SA、The Book of Shaders）；不接入 Z-Library；书稿正文不外发；密钥只存本机 `secrets.json`。

## 3. 排版

| 角色 | 字体 |
|---|---|
| UI / 导航 / 表单 | 系统无衬线（微软雅黑 UI / 苹方 / Noto Sans CJK SC） |
| 正文 / 切片 / 摘录 / 票根 | Newsreader（拉丁）+ 霞鹜文楷（CJK），回退 思源宋体 / Noto Serif SC |
| 数字（时间、字数、进度、频率） | `tabular-nums` |

正文默认 19px / 行距 1.85 / 版心 680px（范围 16–32px、1.5–2.2、540–820px）；版心上限 `min(var(--glow-width), 44em)`；`overflow-wrap: break-word` + `text-wrap: pretty`；`line-break: strict`；对霞鹜文楷关 `chws`。

## 4. 改 UI 的标准动作

1. 改之前：写下它属于哪个页面、占几项首屏预算、静止态是否 0 FPS、键盘与读屏怎么用。
2. 改原生面：跑 `cargo check -p glow-reading --features ui-test`；用 `scripts/dev/capture-window.ps1` 截图并**真的看图**（1280×820 与 1024×720 两档）。
3. 改阅读面 / 电台：`cd web && npm run build`，跑 `--project=reader` / `radio-webgl` / `radio-fallback` / `a11y`；新测试写成 `web/tests/<lane>.lane.spec.ts`。
4. 改颜色或令牌：跑 `node scripts/tokens-build.mjs --check`、`node scripts/check-contrast.mjs`、`node scripts/check-token-drift.mjs`。
5. 改着色器：跑 `node scripts/check-shader-origin.mjs`。
6. 交付前：把规格变化写进 `DESIGN.md`（就地修订、保留旧编号），把非回归项写进 `docs/UI_TRIAGE_CONTRACT.md`，把用户可见的变化写进 `CHANGELOG.md`。

## 5. 常见错误（都是真实踩过的）

- 用通用「高级感」模板替换暖纸面（奶油纸 + 赤陶 + 斜体衬线 + 等宽眉题）→ 立刻失去产品识别。
- 为了「更精致」给原生面加渐变、玻璃、阴影堆叠 → 违反 §1.1 与 §2.2。
- 把动画从 CSS 过渡改成定时循环 → 破坏 0 FPS。
- 新增一个「好看的」常驻胶囊/统计横幅 → 突破首屏预算。
- 在原生面里塞 WebView 做「小动效」→ 架构违规。
- 把 AI 生成内容当成读者自己的话（完读信、提示语）→ 违反「不伪造真诚」。
