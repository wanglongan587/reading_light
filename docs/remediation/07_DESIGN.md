# 07　视觉层级、主题与中英文

**上游**　02 五秒语义、05 尺寸与截图方法、06 真实入口和旧数据过滤。依据 [D §1–3、§8](../../DESIGN.md)、[T §1、§3](../UI_TRIAGE_CONTRACT.md) 与 [R40–41、44、50、56–57、162–208](../POST_DEV_AUDIT_REPORT.md)。每个编号均保留代表性前后截图，附语言、缩放、窗口、主题、状态、输入和焦点。

## P1-05

- **原证据**　R40，`S/journal.png`、`S/prism-mood.png` 在中文显示 `all / echo / mood / ticket`。`mood_journal.rs:1319–1328`、`theme_meta.rs:591–597,630–633` 显示与选择键混用，`actions.rs:1360,2248–2258` 中文直写。
- **调整与验收**　分离稳定键与本地化显示名。zh-CN、en-US 来回切换，逐项点击并核筛选结果、读屏名称、删除反馈、错误、命令、确认、票根与电台。保留真实格式名和品牌，不能靠隐藏标签消除串语。

## P1-06

- **原证据**　R41，`S/shelf.png` 同书试读与书列重复，栏目和状态常驻，手账多个入口争抢焦点。`shelf.rs:49–69,376–407,847–891,931`、`mood_journal.rs:895–986,1319–1369`、`mod.rs:1139–1140,1875–1887`。原手账截图停在呼吸面板，缺默认收起态。
- **调整与验收**　按 D §1.2 侧栏默认收起、展开 184px，完成引导、无悬停与展开层时逐项计数。书房 ≤6、书页 ≤4、专注 ≤2、手账 ≤5、锁态 ≤3。空库、单书、多书、无效续读、筛空与锁态分别截图。默认按书 ID 去重，找书和搜索可恢复全量。手账突出书写与时间线，更多内能完成日历、呼吸、筛选、明信片、导出与管理。核键盘、触控、返回焦点和旧入口。

## P1-09

- **原证据**　R44、168–180。`shelf.rs:171,180,585,594,1523,1579`、`theme_meta.rs:80–86,353–365,390–395`、`modals.rs:410` 有固定黑白透明线、书目色和暗边框。原九套基础令牌过线，未测实际混色，不推断有整块黑白底。
- **调整与验收**　覆盖 `forest`、`paper`、`totoro`、`spirited`、`howl`、`kiki`、`night`、`lantern`、`prism` 和自定义明暗各一套以上。以当前纸墨派生书脊、边框与遮罩。逐主题复算暖光、四色墨痕、透明层、悬停、退让、禁用提示与焦点最终合成色。按 D §2.2 线性化 sRGB，未舍入判定正文 ≥7∶1，辅助与强调字 ≥4.5∶1，强调对纸面和背景均 ≥4.5∶1，必要边界、焦点和图形 ≥3∶1，强调饱和度 <80%。区分结构线与功能边界。补不合格自定义色阻止应用、强制颜色和暗色冷启首帧。

## P1-15

- **原证据**　R50。`mood_journal.rs:1704,1842`、`crates/desktop/src/quotecard.rs:63–72`、`modals.rs:637–700` 将 night 归 Prism，未知 ID 回到 Sky，预览调色固定。
- **调整与验收**　从划线与手账打开书摘卡，默认继承当前空间。逐主题比对预览与实际 PNG 的文字、纸面及强调色，专测 night、prism 和自定义暗色切换。独立样式须主动选择，保留切换、复制和另存。锁态不泄漏旧预览。

## P2-01

- **原证据**　R56。`mood_journal.rs:1380–1395` 秒数下取整首帧可见 4，`features.rs:155–159` 仅过期通知，静止可能停秒。
- **调整与验收**　按 02 截止时间验证无输入首帧、每秒、4.999 秒、到期和连续删除。完整五秒可撤，显示固定时限或按可见秒变化更新，不能提早结束或依赖其他重绘。隐藏与锁定无细节泄漏或持续刷新。

## P2-02

- **原证据**　R57，`S/themes.png` 六卡首帧五卡无图。`themes_view.rs:15–26`、`theme_meta.rs:123–134`、`smoke.rs:677–684` 首轮即采样，尚不能认定永久缺资源。
- **调整与验收**　冷缓存、慢加载、命中缓存、解码失败与重开各验。首帧有对应纸色占位，按就绪事件再取图，失败可辨且可操作。16∶10 预览、完整名称、选中反馈与切换持久化均保留。

**交接**　交付逐主题混色表和代表图、双语逐控件结果、首屏计数与隐藏入口复走表、书摘 PNG 对照、撤销时序与画廊首帧及就绪帧。向 08 标记可见值变化与静止边界，向 09 提供截图索引。

---

## 实施与验收记录（2026-12-14 · 第 1 轮 `attempt-1-cont2`）

- **基线与隔离**：HEAD `790e1b498d54db87fe6ac2bbc4df1c039f738a1a`（`main`，未提交、未暂存）；保护文件哈希校验前后完全一致：`docs/POST_DEV_AUDIT_REPORT.md`（`FDBC15ADCD27897056CC5C6F7E254C9723A91EFB0E0E6175077C4F99DF61E496`）、`web/dist/radio.js`（`EE01D1E1A2C1CF4D3E4184C4BFC7580A46335532FA6687E15F02CC06E1B45F6E`）、`web/src/bridge.generated.ts`（`A6ADA1ED2DD524F21DBE292FF7609ED14F08D76D7FB03C60EFC74611C9DA0931`）。全程使用独立构建目录 `target/remediation-build-07`、空 `GLOW_ENV_FILE`、`GLOW_NO_DIALOG=1` 与隔离 `GLOW_DATA_DIR`，未读取 `.env.local` 或真实用户书库/密钥。
- **证据目录**：`target/remediation-evidence/20261214-004844/stage-07/attempt-1-cont2/`（完整保留前序 `attempt-1/git-baseline.txt`）。
- **本阶段修改文件**：
  - `crates/core/src/theme.rs`
  - `crates/desktop/src/platform.rs`、`crates/desktop/src/quotecard.rs`
  - `crates/desktop/src/app/{actions.rs,features.rs,mod.rs,modals.rs,mood_journal.rs,reader.rs,shelf.rs,sidebar.rs,smoke.rs,tests.rs,theme_meta.rs,themes_view.rs}`
  - `web/src/reader.css`、`web/dist/reader.css`（仅在 `@media (forced-colors:active)` 隐藏 `#warm-filter`）

### 逐缺陷改动、反例与实测结果

| 缺陷 | 前置反例（证据） | 生产路径修复 | 验收入口与结果 |
|---|---|---|---|
| **P1-05** | `before/smoke-1280/journal.png` 中文手账筛选条直显 `all / echo / mood / ticket`；`actions.rs`、`features.rs` 与 `quotecard.rs` 存在硬编码中文通知/错误/文件框/PNG 标签 | 引入具名 `SegmentedOption<'a, T>`（`mod.rs`、`theme_meta.rs`）从类型层隔离可见标签与稳定选择器，并补齐 `.aria_label()`；中英切换核 `journal-filter-{all,echo,mood,ticket}`、`sidebar.rs` 图标按钮、删除/撤销/取消/导出/书摘与票根 PNG 文案全面本地化，保留真实格式与品牌名 | `stage07_p1_05_...` 与 `phase4_bilingual_...` 通过；`after/smoke-1280/journal.png` 与 `after/smoke-en-night-1280/{shelf,journal,themes}.png` 逐屏无内部键与串语 |
| **P1-06** | `before/smoke-1280/shelf.png` 侧栏常驻 184px、同书试读与书列重复、4 标签+5 状态常驻；`before/smoke-1280/journal.png` 顶部 4 入口+呼吸面板+筛选条常驻 | `sidebar_collapsed: true`（D48，点击菜单/`Alt+M` 展开 184px，`Esc` 全页可收起）；空库仅菜单+示范首段+唯一主键「导入书籍」+次级「浏览微光公版馆」（4≤6）；有书无有效续读点直移书列（去示范重复），损坏 CFI 显示保留旧位置的重试/目录恢复条；续读按 ID 去重；「找书」「搜索」收起切片恢复全量书列、`Esc` 复原；手账首屏仅菜单、书写区、保存、时间线、更多（5≤5），编辑后才现可选心情/字数/取消；「更多」首行仅阅读记录与呼吸室（互斥二级抽屉），下挂搜索与筛选、重逢明信片、锁、导出与清空；锁态（含空库）严格 3 项 | `stage07_p1_06_...` 通过；`after/smoke-1280/{shelf,shelf-resume,journal}.png` 与 `after/smoke-en-night-1280/{shelf,journal}.png` 实证首屏预算与隐藏入口复走 |
| **P1-09** | `theme_meta.rs:377,384` 暗边框硬编码 `0xe7edf5`、`:416` 白线 `0xffffff`；`shelf.rs` 书脊硬编码 `0x000000`/`0xffffff`；`catalog_accent_hex` 亮色跳过对比度；`core/theme.rs` 仅验 `4.5:1`；WebView 冷启无暗色底；`forced-colors` 未隐 `#warm-filter` | 边框与 `specular_line`、书脊 `spine_shadow_color`/`spine_highlight_color`、统一 `modal_scrim` 全由当前纸墨强调派生；`input_border_hex` 走 `derive_functional_border` 保 ≥3:1；`catalog_accent_hex` 双极性验 AA 与饱和度 <80%；新增 `core/theme.rs::validate_strict` 强制 D §2.2 未舍入五项指标（保留 `validate` 兼容旧存档）；`themes_view.rs` 显 AAA ≥7.0:1 与实时不合格色对并替换禁用字体 Georgia→Newsreader；`platform.rs::ReaderBootTheme` 为 WebView2 设 `.with_background_color` 与首帧内联主题变量消除暗色闪白；`reader.css` `forced-colors` 隐 `#warm-filter` | `stage07_p1_09_...` 实算 11 套主题（9 官方 + 自定义明暗）全部通过且拦截非法自定义色；`after/smoke-en-night-1280/{shelf,journal,themes}.png` 验证静夜冷启与零漏色 |
| **P1-15** | `quotecard.rs:70-72` 将 `night` 归 `Prism`、未知/自定义暗色落回 `Sky`；`modals.rs:653-718` 独立硬编码调色板与 PNG 脱节 | 新增 `QuoteCardStyle::Active`（默认继承）与 `QuoteCardStyle::Night`（9 官方完整枚举）及唯一颜色源 `QuoteCardPalette`；从划线/回响/手账打开均调用 `QuoteCardDraft::from_active_theme` 继承当前空间，独立样式须主动点击切换，预览与 PNG 共享 `resolved_palette()`；`CompletionTicketDraft` 同源支持 `palette` 与双语；锁态立即关闭手账书摘卡 | `stage07_p1_15_...` 逐像素采样 `night`（`#192825`/`#6BC29E`）与自定义暗色（`#172320`）PNG 与预览一致，验证切换/复原与上锁关闭；`quotecard::tests` 6/6 通过 |
| **P2-01** | `mood_journal.rs:56-74` 仅单次睡满 5s，静止无输入依赖无关轮询重绘 | 新增纯函数 `pending_delete_visible_secs`（`0..999ms→5`…`4999ms→1`，`5000ms→None`）与截止时间驱动 `next_undo_wakeup_delay` / `schedule_next_undo_wakeup`（带 `undo_wakeup_gen` 取消旧任务）：手账可见时仅在可见秒边界唤醒，切页隐藏时仅在最终截止点单次唤醒（零中间刷新），上锁即清零停止 | `stage07_p2_01_...` 验证 `0/1/999/1000/2000/3000/4000/4999/5000ms`、连续删除独立截止、隐藏零中间唤醒与锁定清空 |
| **P2-02** | `before/smoke-1280/themes.png` 6 卡首帧 5 卡全空；`themes_view.rs` 裸 `img(scene)` 无纸色底与失败可操作态 | 新增 `GalleryImageState`（`Loading / Ready(Arc<RenderImage>) / Failed`）与后台 PNG 解码器（RGBA→BGRA）；冷缓存首帧先绘对应主题纸色/底色/强调色静态 16:10 占位，解码就绪事件触发 `cx.notify()` 切换实图并缓存复用，解码失败显示可辨错误与可点击「重试加载预览」（阻断冒泡，卡片仍可切主题并持久化）；`smoke.rs` 分拍 `themes-first-frame.png` 与 `gallery_ready=true` 后的 `themes.png` | `stage07_p2_02_...` 验证冷缓存首帧、就绪、重开命中缓存与损图失败重试；`after/smoke-1280/{themes-first-frame,themes}.png` 与 `after/smoke-en-night-1280/themes.png` 实证零空卡 |

### 十一套空间未舍入线性 sRGB 实算混色表（`after/contrast-matrix.md`）

| Theme | Polarity | Text/Paper | Muted/Paper | Accent/Paper | Accent/Bg | Accent Sat | Warm Text/Paper | Min HL Ink/Paper | Min HL Text/Fill (fallback) | Hover Text/Surface | Input Border/Paper |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `forest` | light | 12.69:1 | 6.43:1 | 5.80:1 | 4.92:1 | 68.5% | 12.26:1 | 5.01:1 | 8.95:1 | 11.02:1 | 4.00:1 |
| `paper` | light | 13.75:1 | 7.17:1 | 5.48:1 | 4.66:1 | 40.1% | 13.21:1 | 5.04:1 | 9.71:1 | 12.02:1 | 4.55:1 |
| `night` | dark | 13.10:1 | 7.25:1 | 7.17:1 | 8.16:1 | 41.6% | 11.62:1 | 5.99:1 | 7.02:1 | 9.48:1 | 3.37:1 |
| `prism` | dark | 14.09:1 | 6.95:1 | 6.69:1 | 7.39:1 | 44.6% | 12.53:1 | 6.50:1 | 7.59:1 | 10.60:1 | 3.65:1 |
| `totoro` | light | 12.57:1 | 7.14:1 | 5.86:1 | 4.99:1 | 36.6% | 12.07:1 | 4.99:1 | 8.88:1 | 10.96:1 | 3.99:1 |
| `spirited` | light | 13.71:1 | 8.12:1 | 5.66:1 | 4.77:1 | 47.4% | 13.14:1 | 4.95:1 | 9.72:1 | 11.90:1 | 4.47:1 |
| `howl` | light | 13.83:1 | 7.87:1 | 6.53:1 | 5.52:1 | 29.9% | 13.31:1 | 4.99:1 | 9.76:1 | 11.97:1 | 3.99:1 |
| `kiki` | light | 13.44:1 | 7.86:1 | 5.65:1 | 4.79:1 | 60.6% | 12.89:1 | 5.08:1 | 9.50:1 | 11.71:1 | 4.59:1 |
| `lantern` | dark | 14.05:1 | 8.06:1 | 6.87:1 | 7.54:1 | 64.0% | 12.52:1 | 6.60:1 | 7.50:1 | 10.62:1 | 3.71:1 |
| `custom-light-ivory` | light | 14.56:1 | 6.80:1 | 5.98:1 | 5.10:1 | 35.6% | 13.96:1 | 4.83:1 | 10.31:1 | 12.65:1 | 3.86:1 |
| `custom-dark-inkwell` | dark | 13.65:1 | 6.84:1 | 6.77:1 | 7.50:1 | 43.1% | 12.10:1 | 6.36:1 | 7.29:1 | 10.18:1 | 3.57:1 |

### 首屏预算与隐藏入口复走表（D §1.2）

| 场景 | 预算 | 实测默认可见元素 | 折叠/隐藏入口复走路径 |
|---|---:|---|---|
| 书房（空库） | ≤6 | 菜单、示范首段（`shelf-empty-state`）、导入书籍、浏览微光公版馆（**4**） | 点「浏览微光公版馆」展开找书四栏；菜单（`Alt+M`）展开 184px 侧栏 |
| 书房（单书/多书续读） | ≤6 | 菜单、接着读切片（去重）、书列（单书 0 行）、搜索、导入书籍、找书（**6**） | 点「找书」展开 4 栏并恢复全量书列；点「搜索」/`Ctrl+F` 展开 5 状态筛选与全量；`Esc` 复原切片与焦点 |
| 书房（有书无有效续读） | ≤6 | 菜单、书列（前移，无示范重复）、搜索、导入书籍、找书（**5**） | 损坏 CFI 显示 `shelf-invalid-resume-notice`（重试/目录定位，保旧位置） |
| 手账（默认） | ≤5 | 菜单、书写区（无常驻心情墙）、保存随笔、时间线、更多（**5**） | 编辑后显心情/字数/取消；「更多」首行阅读记录/呼吸室（互斥二级抽屉），下挂搜索与筛选、明信片、锁、导出、清空 |
| 手账（已锁，含空库） | ≤3 | 菜单、无内容遮罩说明、解锁手账（**3**） | 解锁后恢复时间线与「更多」 |

### 旧测试与设计冲突裁决及失败轮次

1. **旧存档兼容失败轮次（`before/core-conflict-trail.log`）**：第 1 轮把严格 D §2.2 校验直接写入 `core/theme.rs::validate` 后，`store::tests::sqlite_migrates_legacy_json_...`（`store.rs:1789`）加载 v1 旧档 `#3D7A52`（`accent/bg = 4.21:1`）报错。保留该失败轨迹，拆分为 `validate()`（保护旧档迁移兼容）与 `validate_strict()`（用于新建/编辑/预览/导入拦截），复跑 `glow-core` **97/97** 全过。
2. **11 项旧 UI / QuoteCard 测试与明确设计冲突（`before/desktop-conflict-trail.log`）**：
   - 8 项旧测试（`navigation_mood_and_journal_use_real_controls`、`focus_timer_modal_...`、`mixer_companion_tts_...`、`late_night_fm_radio_...`、`radio_station_switching_...`、`modal_backdrops_...`、`phase3_sidebar_...`、`stage06_p0_10_and_p0_11_...`）假定冷启时 184px 侧栏默认展开，与 D48「侧栏默认收在菜单内」冲突 → 改为先断言收起态 `sidebar-edge-trigger`，点击展开 184px 侧栏后保留全部下游断言。
   - `slice3a_...`（`tests.rs:4347`）断言空库存在「翻开试读」主键，与 D40/D116「空库仅导入书籍与浏览微光公版馆」冲突 → 改为校验空库四项与无重复试读按钮，保留读者自动收起、防剧透摘录与 0 FPS 断言。
   - `slice3c_...`（`tests.rs:4851`）断言手账顶栏常驻日历/明信片/呼吸按钮，与 D43/D135「手账首屏 ≤5，二级入口收进更多」冲突 → 改为先断言顶栏隐藏，再经「更多」逐项点击验互斥与收起。
   - `quotecard::tests::renders_valid_png_...`（`quotecard.rs:1576`）断言 `QuoteCardStyle::ALL.len() == 8`，与 P1-15/D §2.1 九空间独立（`Night` 不并入 `Prism`）冲突 → 更新为 `9` 并补 `night`/`custom-midnight` 反例与正例。
3. **第 2 轮测试与 Clippy 修正**：`stage07_p2_02` 初次点击滚出视口的 `theme-card-9` 未命中及 5 项 Clippy（`if_same_then_else` 2 处、`platform.rs` 参数过多 3 处→收敛为 `ReaderBootTheme`）修正后全量通过。

### 命令、退出码与代表截图索引

| 命令 | 退出码 | 关键结果与日志 |
|---|---:|---|
| `cargo test -p glow-core --all-features --locked` | 0 | 97 passed, 0 failed（`after/test-core.log`） |
| `cargo test -p glow-mobile-ffi --locked` | 0 | 4 passed, 0 failed（`after/test-mobile-ffi.log`） |
| `cargo test -p glow-core bridge --locked` | 0 | 8 passed, 0 failed（`after/test-bridge.log`） |
| `cargo test -p glow-reading --features ui-test --locked` | 0 | 103 passed, 0 failed（`after/test-desktop-ui.log`） |
| `cargo test -p glow-reading --features ui-test --locked stage07_ -- --nocapture` | 0 | 6/6 passed + 11 套混色实算矩阵（`after/test-stage07-nocapture.log`, `after/contrast-matrix.md`） |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | 0 warnings（`after/clippy.log`） |
| `npx tsc --noEmit`（`web/`） | 0 | 0 errors（`after/tsc-check.log`） |
| `scripts/smoke-windows.ps1`（zh-CN `1280×820`） | 0 | `GLOW_SMOKE_OK` + `gallery_ready=true`（`after/smoke-1280.log`） |
| `scripts/smoke-windows.ps1`（en-US + `night` 暗色冷启 `1280×820`） | 0 | `GLOW_SMOKE_OK` + `gallery_ready=true`（`after/smoke-en-night-1280.log`） |

**代表性前后截图索引**（`target/remediation-evidence/20261214-004844/stage-07/attempt-1-cont2/`，均为 Windows 原生 GPUI 渲染层，`DPI=120 / 125%`，`1280×820` 逻辑窗，无悬停焦点默认态）：
- 修复前：`before/smoke-1280/shelf.png`（zh-CN/`forest`/常驻侧栏+示范重复+4栏5筛）、`before/smoke-1280/journal.png`（zh-CN/`forest`/`all/echo/mood/ticket` 漏键+呼吸展开）、`before/smoke-1280/themes.png`（zh-CN/`forest`/6 卡 5 空+4.5:1 徽章）
- 修复后（zh-CN/`forest`）：`after/smoke-1280/shelf.png`（收起侧栏+单书无重复）、`after/smoke-1280/shelf-resume.png`（续读切片去重+精简工具行）、`after/smoke-1280/journal.png`（默认收起态 ≤5 预算）、`after/smoke-1280/themes-first-frame.png`（冷缓存首帧 6 卡纸色占位零空白）、`after/smoke-1280/themes.png`（`gallery_ready=true` 6 卡实图+AAA ≥7.0:1 徽章）
- 修复后（en-US/`night` 暗色冷启）：`after/smoke-en-night-1280/shelf.png`、`after/smoke-en-night-1280/journal.png`、`after/smoke-en-night-1280/themes.png`（全英文无串语、静夜深青墨冷启无闪白与零边框漏色）

### 未测范围与向下游交接
- **未测范围**：未在 Windows 系统高对比度开关实际开启环境下人工逐屏目检 GPUI 宿主（Web 阅读面 `forced-colors` 规则已更新静态覆盖，真实高对比度系统切换留待人工或终审补查）；`cargo fmt --all -- --check` 存在阶段 01–06 既有文件的格式差异，未越权改写非本阶段文件，留待阶段 09 统一回归整理。
- **交接阶段 08**：撤销倒计时已改为按可见秒边界/最终截止时间驱动的 `next_undo_wakeup_delay`（切页隐藏零中间唤醒、上锁零唤醒），不依赖 80ms 轮询；画廊加载仅在解码完成事件触发一次 `cx.notify()` 后静止。
- **交接阶段 09**：上述前后截图索引与 `after/contrast-matrix.md` 已归档，供全量门禁与 32/34/219 明细引用。
