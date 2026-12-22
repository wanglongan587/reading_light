# Web 界面自持检查单（Web Interface Checklist）

**用途**　在改动 `web/src/**`（阅读面、电台页）前后逐类目过一遍。本文件是**自持文本**：规则由本项目按 `DESIGN.md` v2.4 与 `docs/UI_TRIAGE_CONTRACT.md` 改写，不依赖任何外部技能文件，运行时不联网、不安装任何东西。

**来源与许可状态（如实记录）**

- 规则素材来自 Vercel 的 Web Interface Guidelines 快照：`vercel-labs/web-interface-guidelines` commit `434b7f91364665f2f733b310ec54809bf8f37937` 的 `command.md`（SHA-256 `d246b026f4f29b5823a9cc857f9edf3d2507002e055e32040cadeaf3b38e0234`），经 `vercel-labs/agent-skills` 的 `web-design-guidelines` 技能引用（`docs/research/round3/R11-skills-mcp-for-pi-2026.md` §7）。
- **不安装原技能**：其仓库 README 声明 MIT，但仓库内 `LICENSE` 文件两次返回 404，许可缺口未闭合。本文件只保留改写后的检查项，不复制原文，不引用其文件。
- **类目差异（如实记录）**：上游快照实际有 16 个小节；本文件按本轮任务指定的 11 个类目组织。`Security` 与 `Tooling` 两个类目**上游没有**，是本项目按本地优先与门禁现状自加的；上游的 Navigation & State、Touch & Interaction、Content Handling、Safe Areas & Layout、Hydration Safety、Hover & Interactive States、Content & Copy、Anti-patterns 未单列，其中与本项目相关的条目已并入 `Accessibility` / `Forms` / `Animation` / `Performance`。

**判定词**　`通过`（有证据）/ `不通过`（有反例）/ `未验`（没有证据）。没有证据一律 `未验`。取证口径见 `docs/DESIGN_REVIEW.md` §4。

---

## 1　Focus States

- [ ] 每个可交互元素都有可见焦点样式；`2px` 焦点环不改变布局（DESIGN §2.3）。
- [ ] 没有「去掉 outline 又不给替代」的写法；用 `:focus-visible` 而不是 `:focus`（点击不出现焦点环，键盘必出现）。
- [ ] 复合控件（工具条、墨条、调频盘）用 `:focus-within` 或容器级焦点样式，且工具条是**单 Tab 入口 + 方向键循环**（`role="toolbar"` + `focusgroup`，不支持时 roving tabindex）。
- [ ] 吸顶 / 吸底 / 浮层不得遮住当前焦点元素；以 1024×720、更窄分屏与 200% 缩放验末项可达。
- [ ] 强制颜色下焦点用系统高亮与真实边框，不用背景色差表达。

命令：`cd web && npx playwright test --project=a11y`；键盘路径用 `page.keyboard` 实走一遍再快照，不能只看键表。

## 2　Animation

- [ ] 只动 `transform` / `opacity` / `clip-path`；几何一次提交。
- [ ] 时长 140–200ms、曲线 `cubic-bezier(0.22, 1, 0.36, 1)`；减动分支只留 ≤ 100ms 淡入或立即呈现。
- [ ] 没有 `transition: all`、没有逐帧改宽高 / 边距。
- [ ] 系统减动（`@media (prefers-reduced-motion: reduce)`）与应用内开关（`html[data-reduced-motion="yes"]`）**两条路径都验**。
- [ ] 骨架、纸纹、灯光、播放状态图标全部静态；没有呼吸式骨架、装饰光标、持续指针追踪。
- [ ] 静止态 0 FPS（DESIGN §6.3；电台前台暂停呼吸是唯一例外）。

命令：`grep -rn "transition\|animation\|@keyframes" web/src`；`node scripts/check-contrast.mjs`（动效不改色）；原生侧 `cargo test -p glow-reading --features ui-test --locked`。

## 3　Typography

- [ ] 省略号用 `…`，不用 `...`；引号用弯引号 `“ ”`。
- [ ] 数字列、时间戳、字数、进度、频率用 `font-variant-numeric: tabular-nums`（DESIGN §2.3）。
- [ ] 正文 `overflow-wrap: break-word` + `text-wrap: pretty`；标题才用 `text-wrap: balance`；**禁止** `overflow-wrap: anywhere` 与 `word-break: break-all`（DESIGN §2.4）。
- [ ] 版心 `max-width: min(var(--glow-width), 44em)`；不出现横向滚动条。
- [ ] 只有两套字体角色；不引入 Inter / SimSun / Times New Roman / Georgia / Garamond / Palatino。
- [ ] 标题与提示只显示当前语言，说明不超过 65ch；没有装饰双语眉题。

命令：`grep -rn "overflow-wrap\|word-break\|text-wrap" web/src`（只应出现 `break-word` / `pretty` / 标题的 `balance`）；`cd web && npx tsc --noEmit`。

## 4　Dark Mode & Theming

- [ ] 暗色主题在 `<html>` 上声明 `color-scheme: dark`；正文与 iframe 同步 `color-scheme`（DESIGN §7.2）。
- [ ] 主题切换走 `configure` 原地更新 CSS 变量，不重新 `open`、不清空容器、不销毁 iframe、不出现白帧。
- [ ] 颜色全部走令牌（`var(--…)` / `color-mix(in oklab, …)`）；组件里没有裸十六进制单主题色。
- [ ] 每套空间只有一个功能强调色，HSL 饱和度 < 80%；没有纯黑底（电台点云画布除外）、霓虹、发光投影。
- [ ] 语义色与四色墨痕只表达状态或书摘分类；重叠墨痕不叠色。

命令：`node scripts/tokens-build.mjs --check`；`node scripts/check-contrast.mjs`；`node scripts/check-token-drift.mjs`；`cd web && npx playwright test --project=visual`。

## 5　Locale & i18n

- [ ] 日期时间用 `Intl.DateTimeFormat`，数字与货币用 `Intl.NumberFormat`；不写死格式串。
- [ ] 语言来自设置与 `navigator.languages`，不按 IP 猜；`zh-CN` 与 `en-US` 同等可用。
- [ ] 没有硬编码串语：切页、命令词、错误、读屏播报、电台提示都要复验两种语言。
- [ ] `aria-label` / `alt` 用当前语言；不给 generic 元素加 `aria-label`（先给 role）。
- [ ] 书名、代码、标识符等不应被自动翻译的内容标 `translate="no"`。

命令：`cd web && npx playwright test --project=reader`（含 en-US 用例）；`grep -rn "toLocaleDateString\|toLocaleString" web/src` 逐个核对是否走 `Intl.*`。

## 6　Forms

- [ ] 每个控件有 `<label>`（可点击）或 `aria-label`；标签在输入框上方，间距 6px。
- [ ] `type` / `inputmode` / `autocomplete` / `name` 语义正确；邮箱、验证码、用户名关掉拼写检查。
- [ ] **禁止**拦截粘贴；密钥、令牌、口令默认遮蔽，显隐与复制须主动触发，日志 / 通知 / 报告不回显。
- [ ] 错误紧跟字段并给出下一步动作；提交时把焦点移到第一个错误。
- [ ] 复选 / 单选的标签与控件共享同一命中区，没有死区。
- [ ] 有未保存编辑时离开要提示；提交按钮在请求开始前保持可用。

命令：`cd web && npx playwright test --project=reader --project=radio-webgl --project=radio-fallback`；`cd web && npx playwright test --project=a11y`。

## 7　Images

- [ ] `<img>` 写明 `width` / `height`（或等效的尺寸占位），避免布局抖动。
- [ ] 装饰图 `alt=""` + `aria-hidden="true"`；有意义的图有本地化 `alt`。
- [ ] 首屏关键图不懒加载；首屏以下 `loading="lazy"`。
- [ ] 用户上传的封面 / 背景走既有白名单与尺寸校验，不引入任意外链资源。
- [ ] 电台舞台的背景图 / 视频在减动、软件渲染、`renderScale < 0.8` 时正确回退，并如实呈现开关状态。

命令：`cd web && npx playwright test --project=radio-webgl --project=radio-fallback`；`cd web && npx playwright test --project=visual`。

## 8　Performance

- [ ] 渲染路径里不读布局（`getBoundingClientRect` / `offsetHeight` / `scrollTop`）；读写分批，不交替。
- [ ] 长列表（> 50 项）虚拟化或用 `content-visibility`；目录 ≤ 2,000 项、搜索 ≤ 100 条（DESIGN §7.3）。
- [ ] 静止态不取帧：转场结束、无输入后不再调度 RAF；页面隐藏与停放时注销 RAF。
- [ ] 关键字体 `font-display: swap`；不因为字体加载造成正文闪白或重排写入历史位置。
- [ ] 受控输入每次按键的开销足够小；拖动期间不做全量重排。

命令：`cd web && npx playwright test --project=radio-webgl`（含静止态断言）；原生侧 `cargo test -p glow-reading --features ui-test --locked`。

## 9　Accessibility

- [ ] 动作元素用 `<button>`，跳转用 `<a>`；不用 `<div onClick>`；优先语义 HTML 再用 ARIA。
- [ ] 图标按钮有本地化名称；装饰图标 `aria-hidden="true"`。
- [ ] 标题层级连续；正文容器有可聚焦的滚动区与本地化名称。
- [ ] 异步更新（状态、校验、换台播报）走 `aria-live="polite"` / `role="status"`，且不逐帧播报。
- [ ] 颜色不是唯一提示；命中区桌面 ≥ 32×32、触控 ≥ 44×44（DESIGN §2.3）。
- [ ] 每个打断都有 `Esc` 退路，焦点回到触发处；任何时刻只有一个阻塞层。

命令：`cd web && npx playwright test --project=a11y`；`cd web && npx tsc --noEmit`。

## 10　Security（本项目自加）

- [ ] 电台页严格 CSP，不用 `unsafe-inline`；新增资源前先确认 CSP 白名单。
- [ ] 密钥、令牌、口令只存本机，界面与日志都不回显；诊断报告不含正文与凭证。
- [ ] 书稿正文、手账内容不外发：新增网络请求前先确认是否属于「显式请求」路径。
- [ ] 桥接解析遵守既有上限（128 KiB、文本 ≤ 16,384 字节、CFI ≤ 4,096 等），超限给可操作错误，不截断后错写。
- [ ] 不引入把当前 UI 上传到第三方的设计代理或云端评审服务。

命令：`cargo test -p glow-core --all-features --locked bridge`；`grep -rn "unsafe-inline\|http://\|https://" web/src/radio/index.html`。

## 11　Tooling（本项目自加）

- [ ] 生成物与真源一致：令牌生成物、`web/src/bridge.generated.ts` 零漂移。
- [ ] 手写 Rust 颜色常量与令牌真源一致；Web 侧手写副本在迁移清单里登记。
- [ ] 着色器文件带来源声明，零第三方特征命中。
- [ ] 门禁退出码非 0 一律算未通过；变绿只能靠修实现或登记带删除条件的豁免。
- [ ] 不在 CI 里跑 `--update-snapshots`；基线更新只在基线机由人执行。

命令：`node scripts/tokens-build.mjs --check`；`node scripts/check-contrast.mjs`；`node scripts/check-token-drift.mjs`；`node scripts/check-shader-origin.mjs`；`task check:contracts`；`node scripts/verify-skills.mjs`（本机技能完整性）。

---

## 评审输出

按 `docs/DESIGN_REVIEW.md` §3 的模板输出；本检查单的每一类目在结论里写 `通过 / 不通过 / 未验` + 证据（文件:行 / 截图 / 命令输出）。命中 `docs/DESIGN_REVIEW.md` §2 反 AI-slop 清单任意一行即 `不通过`。
