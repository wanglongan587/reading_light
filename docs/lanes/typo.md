# lane/typo — 内嵌字体与排版

日期：2026-12-22。主工作区分支基线 `fbf3dc2`，本 lane 在独立 worktree `pi-worktree-7d2da948-…`（分支 `pi-subagents/typo-7d2da94-8da6-s0-t0`）内工作。

每项状态：【已验证通过】= 本 lane 实测有输出证据；【已实现未验证】= 代码在位且 `cargo check` / `npm run build` 通过，但没有端到端跑过；【已放弃】= 没做或已回退。

## 做了什么

### 1. 字体入库（`assets/fonts/**`、`assets/SOURCES.md`、`THIRD_PARTY_NOTICES.md`）【已验证通过】

| 文件 | 字体 / 版本 | 字节 | sha256 |
|---|---|---|---|
| `assets/fonts/LXGWWenKaiLite-Regular.ttf` | 霞鹜文楷 Lite Regular v1.530（2026-10-17） | 13,949,472 | `f799a538a3355877e597a0ae04050e897932c9ae7689eb9227c2953c5dd549ea` |
| `assets/fonts/LXGWWenKaiLite-Medium.ttf` | 霞鹜文楷 Lite Medium v1.530 | 13,801,408 | `9282063131640c9558a102560cf6d6f8ecc4bb441e74f2bcff032ce4786238d0` |
| `assets/fonts/Newsreader16pt-Regular.ttf` | Newsreader 16pt Regular（上游 `fonts/static/ttf`） | 121,824 | `0636887c9f72f77ce188f0b31029be58e65adae5a47e6d2887ad5020c2c75036` |
| `assets/fonts/Newsreader16pt-Medium.ttf` | Newsreader 16pt Medium | 136,428 | `ee2f66ee4c6c313acf211c952211f8c6c0c0d9fa6a17cd0ec0ceba13418b1aed` |

- 许可文本：`assets/fonts/OFL-LXGWWenKai.txt`、`assets/fonts/OFL-Newsreader.txt`（SIL OFL 1.1）。来源 URL、版本、sha256、保留名称说明写在 `assets/SOURCES.md` 末尾新增的「内嵌字体来源」表与 `THIRD_PARTY_NOTICES.md` 新增的「内嵌字体」表。
- 体积合计 27.8 MB（≤ 50 MB 预算）。**没有做子集化**：`sha256sum` 与上游发布包一致，文件原样入库，因此沿用原家族名，不触发 OFL 保留名称（「霞鹜 / 落霞孤鹜 / LXGW」）的改名义务；`scripts/dev/subset-fonts.py` 未创建（不需要）。
- 选 Lite 而非完整版：完整版 Regular + Medium 合计 51.7 MB，超预算；Lite 是上游为「嵌入软件」准备的官方版本（剔除谚文与较不常用汉字）。
- 用 fontTools 复核（`TTFont` 读 name 表与 cmap）：4 个文件全部是 `glyf` 轮廓、**无 CFF2 表**、非可变字体；家族名 `LXGW WenKai Lite` / `Newsreader 16pt`（Medium 用 nameID 16 = `LXGW WenKai Lite`、nameID 17 = `Medium`）；霞鹜两个字重都含 `chws` / `halt` / `fwid`，Newsreader 含 `kern`；霞鹜 Lite 覆盖 25,694 个码位（CJK 统一表 18,430、扩展 A 748、扩展 B 850、全角 173、假名 189，谚文 0）。

### 2. Web 构建（`web/build.mjs`）【已验证通过】

`build.mjs` 新增 `readdir`/`path` 导入与 `dist/fonts` 复制段：把 `../assets/fonts/*.ttf` 原样写入 `web/dist/fonts/`（`npm run build` 后实测 4 个文件就位）。

### 3. 原生协议路由（`crates/desktop/src/platform.rs`）【已实现未验证】

- 新增 `pub const EMBEDDED_FONTS: &[(&str, &[u8])]`（4 个 `include_bytes!`，**只内嵌一次**，Web 路由与原生文本系统共用）、`pub const EMBEDDED_EDITORIAL_FAMILY: &str = "LXGW WenKai Lite"`、`fn embedded_font(name) -> Option<&'static [u8]>`（精确文件名匹配，不做路径解析）。
- 阅读面协议：新增 `_ if path.starts_with("fonts/")` 分支，MIME `font/ttf`；响应体类型由 `Option<Vec<u8>>` 改为 `Option<Cow<'static, [u8]>>`（`index.html` / `reader.js` / `reader.css` / `book.epub` / `theme/` 五个分支同步改写），字体直接借用静态字节，避免每次请求拷贝 14 MB。
- 电台协议：在 `custom-bg/` 与 `OPTIONS` 之后新增 `fonts/` 早返回，走新的 `build_radio_font_response()`（`font/ttf` + CORS 头），HEAD 返回空体。
- 字体响应头 `Cache-Control: public, max-age=3600`（其余路径仍是 `no-store`）：epub.js 每章一个 iframe 文档，字体会被反复请求。
- 验证边界：`cargo check -p glow-reading --features ui-test --locked` 通过；**没有**在真实壳里打开一本书去确认 `/fonts/<file>` 返回 200（需要人工点开书页，本 lane 无 UI 自动化）。

### 4. 原生字体注册（`crates/desktop/src/app/mod.rs`）【已验证通过】

`App::new`（约 1796 行）在读 `all_font_names()` 之前注册内嵌字体，且先查重避免每个 `App` 重复解析 28 MB：

```rust
if !cx.text_system().all_font_names().iter().any(|name| name.eq_ignore_ascii_case(platform::EMBEDDED_EDITORIAL_FAMILY)) {
    let _ = cx.text_system().add_fonts(platform::EMBEDDED_FONTS.iter().map(|(_, bytes)| std::borrow::Cow::Borrowed(*bytes)).collect());
}
```

`editorial_candidates` 三个平台分支都把 `platform::EMBEDDED_EDITORIAL_FAMILY` 放第一位；`editorial_fallback`、UI 字体（`ui_font()`）与主题自带字体（`font_asset`）逻辑未动。

### 5. 阅读面 CSS / TS【已验证通过】

- `web/src/reader.css`：顶部新增 6 条 `@font-face`（`font-display: swap`；`"LXGW WenKai"` 家族下 4 条 = 霞鹜 Regular/Medium 覆盖 CJK 区间 + Newsreader Regular/Medium 覆盖 `U+0000-024F,U+1E00-1EFF`，另 2 条把同一批 Newsreader 声明成独立家族 `"Newsreader"`）；`:root --font` 改为 `"Newsreader","LXGW WenKai","Source Han Serif SC","Songti SC","Noto Serif CJK SC",serif`；`#fn-headword` 的字族同步。
- `web/src/reader.ts`：
  - 新增 `EMBEDDED_LATIN_RANGE` / `EMBEDDED_CJK_RANGE` / `EMBEDDED_FONT_FILES` / `EMBEDDED_KAI_FAMILY` / `EMBEDDED_LATIN_FAMILY`、`plainFamily()`、`embeddedKaiAllowed()`、`embeddedFontCss()`、`fontFormat()`、`bodyFontStack()`。
  - `syncIframeFont()` 重写：把 6 条 `@font-face`（URL 用 `new URL('fonts/<file>', document.baseURI)` 取绝对地址）连同原有的 `theme.font_url` 规则一起写进 iframe 的 `#glow-font` 样式，然后 `doc.fonts.load(...)`（样本文本 `微光阅读 Glow`，同时命中两段 unicode-range），仍用既有 `withTimeout(..., 2500)`；超时/失败只挂 `stabilizeAfterLateAsset`，不阻塞、不白屏。用户导入的字体（`theme.font_url`）仍然排在栈首，且当其家族名与 `LXGW WenKai` 撞名时不注入内嵌同名字族。
  - `syncIframeCssVars()` 与两处 `applyTheme` 把 `--glow-font` / `--font` 改成 `bodyFontStack()`。
  - `styles()` 的 `body` 规则新增：`line-break: strict`、`text-spacing-trim: space-all`、`font-synthesis: none`、`font-kerning: normal`、`font-feature-settings: "chws" 0`；`overflow-wrap: break-word` 与 `text-wrap: pretty` 保持不变，`--glow-width` / 字号 / 行距取值范围未动。
- 关键机制：Latin 与 CJK 用**同一个家族名的复合 @font-face**（不同 `unicode-range`）声明，因此宿主的字体栈只要写了 `LXGW WenKai`（电台、默认主题都是），拉丁就自动走 Newsreader，不需要改任何栈顺序，也不会盖过用户导入的字体。通用标点 `U+2000-206F` 故意留给霞鹜，保证中文书里的「“” —— …」仍是全角。

### 6. 电台（`web/src/radio/radio.css`、`web/src/radio/index.html`）【已验证通过】

- `radio.css` 顶部新增同样的 6 条 `@font-face`；`:root --font-editorial` 改为以 `"Newsreader", "LXGW WenKai"` 开头（运行时会被 `ui.ts::syncFont` 用宿主栈覆盖，复合 @font-face 保证覆盖后拉丁仍是 Newsreader）。
- `index.html` 的 `<head>` 增加两条 `rel="preload" as="font" type="font/ttf" crossorigin`（500 字重的霞鹜 + Newsreader，正是歌词卡 `#lyric-line` 用的字重）。

### 7. 测试（`web/tests/typo.lane.spec.ts`）【已验证通过】

两条用例（可带 `GLOW_TYPO_SHOTS=<dir>` 截图、`GLOW_TYPO_BEFORE=yes` 只截图不断言）：

- 阅读面：顶层文档与章节 iframe 都断言 `document.fonts.check('19px "LXGW WenKai"')` 与带文本版本为 true、400 字重霞鹜面与 CJK 区间面 `status === 'loaded'`、`Newsreader` 面 loaded、`"LXGW WenKai"` 与 `"Newsreader"` 下 `measureText('Glow reading')` 宽度一致（证明拉丁确实由 Newsreader 成形）、iframe `body` 的 `font-family` 首位是 `Newsreader`、`line-break: strict` / `text-spacing-trim: space-all` / `font-synthesis: none` / `font-kerning: normal` / `font-feature-settings` 含 `chws` / `overflow-wrap: break-word` / `text-wrap: pretty`。
- 电台：等 `__glowRadioDebug().renderer === 'webgl2'`，下发宿主默认字体栈的 `sync_state`，断言 `#lyric-line` 计算字族含 `"LXGW WenKai"`、`document.fonts.check` 为 true、500 字重霞鹜面 loaded、拉丁宽度与 Newsreader 一致。

### 8. Rust 单测（`crates/desktop/src/platform.rs` 底部）【已验证通过】

`#[cfg(test)] mod tests` 里的 `embedded_fonts_load_into_cosmic_text`：把 4 个内嵌字体的字节逐个交给 `cosmic_text::fontdb::Database::load_font_data`，断言 `LXGW WenKai Lite`（`EMBEDDED_EDITORIAL_FAMILY`）与 `Newsreader 16pt` 两个家族名都在 `db.faces()` 里，且 `embedded_font("LXGWWenKaiLite-Regular.ttf")` 命中、`embedded_font("../../etc/passwd")` 不命中。

坑：测试模块里写 `use super::*;` 时 `cargo test` 报 `recursion limit reached while expanding #[test]`（`platform.rs:892`）；改成显式 `use super::{EMBEDDED_EDITORIAL_FAMILY, EMBEDDED_FONTS, embedded_font};` 后正常（该文件顶部有 `gpui_kit::assets::icon_assets!` 展开，glob 导入会把它们带进测试模块）。测试模块里保留了这条注释。

## 为什么（引用研究编号）

- 字体方案与「立刻可做的三件事」：R08 摘要 5、P0-1/2/4。
- 关 `chws` 而不是 `halt`：R08 关键发现 7（Chromium 不应用字体默认声明的 `halt`，却会应用 `chws`；v1.53x `chws` 越界缺陷 #192 仍 OPEN）。
- `text-spacing-trim: space-all` 的选择与字体必须含 `halt`/`chws` 才生效：R08 关键发现 6。
- 内嵌许可红线（可内嵌、可捆绑，子集化必须改名；Lite 是官方嵌入版）：R08 摘要 4、关键发现 9、10。本 lane 因不做子集化而沿用原名。
- 禁止 CFF2 可变字体：R08 关键发现 11、摘要 3。本 lane 全部使用静态 `glyf` TTF。
- `font-synthesis: none` / `font-kerning: normal` / `line-break: strict`：R08「可直接落地的规格 B」。
- 与 DESIGN §2.3（正文 = 霞鹜文楷或思源宋体 + 拉丁 Newsreader）、§2.4（断行、版心、`book_style` 不动）一致；未改任何字号 / 行距 / 版心取值范围。

## 验证证据

1. `export CARGO_TARGET_DIR=E:/reading_light/target && cargo check -p glow-reading --features ui-test --locked` → `Finished dev profile [unoptimized] target(s) in 17.40s`（无错误）。
2. `export CARGO_TARGET_DIR=E:/reading_light/target && cargo test -p glow-reading --features ui-test --locked embedded_fonts` → `test platform::tests::embedded_fonts_load_into_cosmic_text ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 172 filtered out; finished in 0.83s`（测试二进制编译 9m19s）。
3. `cd web && npm run build`（`tsc --noEmit` + `node build.mjs`）→ 通过，`dist/fonts/` 下 4 个 TTF 就位。
3. `cd web && GLOW_E2E_PORT=4391 npx playwright test --project=lane tests/typo.lane.spec.ts` → `2 passed`（阅读面 5.4 s、电台 13.5 s，WebGL2 软件渲染）。**注意**：本 lane 后期把阅读面用例的 `expect.poll` 超时放宽到 90 s、测试超时放宽到 180 s（多 lane 并行抢 CPU 时首轮 8.4 分钟超时过一次）；放宽后的版本只单独跑过阅读面用例（`--grep "reading surface"` → `1 passed`），**没有再跑一次两条全绿**。
4. 截图（`target/typo-shots/`，均已用 read 工具看过）：
   - `after/reader-after.png` vs `before/reader-before.png`（同一本合成书、同一 19px/1.85/680 设置）：
     - 改动前：中文是 **Noto Serif SC**（宋体，横细竖粗、对比强），西文是 Noto Serif SC 自带的 Times 风格衬线，`The light falls gently across the page.` 被折成两行。
     - 改动后：中文是**霞鹜文楷**（楷体，笔画粗细均匀、起收笔带笔意），西文是 **Newsreader**（旧式文本衬线，字宽更紧），同一句拉丁文回到一行；中西文基线与灰度更接近，字面大小一致。
   - `after/radio-after.png`：WebGL2 舞台（`renderer === 'webgl2'`）上歌词卡「窗外雨声细密，Glow 的桌灯刚好照亮手边那一页。」为霞鹜文楷 500 字重，句中 `Glow` 为 Newsreader；`before/radio-before.png` 为改动前的系统回退字形。
   - `after/shelf-after.png`：沙箱数据目录（`GLOW_DATA_DIR=<worktree>/target/sandbox`）启动 `E:/reading_light/target/debug/glow-reading.exe` 后截的欢迎页；标题「挑一间今晚想待着的书房。」已是楷体（本机 `C:\Windows\Fonts` 没有 LXGW / 思源 / 仿宋，改动前 `editorial_font_family` 会落到 `Noto Serif SC`），正文仍是微软雅黑 UI。截图后已 `Stop-Process`。
5. 许可与字体元数据：`sha256sum`（见上表）+ fontTools 读出的 name/cmap/GSUB-GPOS 特性（无 CFF2、含 `chws`/`halt`）。

## 规格增量（需要写进 DESIGN.md 的条文）

1. §2.3 正文行：补一句「正文中文与拉丁字体随程序内嵌（`assets/fonts`，OFL-1.1），不依赖系统字体；内嵌字体为霞鹜文楷 **Lite** v1.530 与 Newsreader 16pt 的 Regular/Medium 静态 TTF，总体积 27.8 MB；不做子集化，沿用原家族名。」并说明 Lite 不含谚文与较不常用汉字（生僻字回落到系统字体）。
2. §2.4 新增一行「排版纪律」：正文 `line-break: strict`、`text-spacing-trim: space-all`、`font-synthesis: none`、`font-kerning: normal`、`font-feature-settings: "chws" 0`（理由：R08 发现 7 的 `chws` 越界缺陷），断行仍为 `overflow-wrap: break-word` + `text-wrap: pretty`。
3. §2.3 补一句「通用标点 U+2000-206F 由中文字体负责，保证中文书里的引号、破折号、省略号是全角；拉丁区间 U+0000-024F / U+1E00-1EFF 由 Newsreader 负责」。
4. 建议在 §7 或发布章节补一句「内嵌字体在原生侧以 `include_bytes!` 只内嵌一次，Web 协议 `/fonts/<file>` 与 `cx.text_system().add_fonts` 共用同一份常量」。

## 风险与未完成

- **`/fonts/` 协议未在真实壳里端到端验证**（第 3 项）；Web 侧只验证了静态服务器 + `page.route` 提供的同名字节。
- **既有 Playwright 项目未跑**：`--project=reader` / `--project=a11y` / `--project=radio-webgl` / `--project=radio-fallback` 在本 lane 内的两次尝试都没跑成（一次被我为清理进程而杀掉，一次因端口 4392 仍被占用而启动失败）。集成阶段必须跑一遍。预期影响：静态服务器目前不提供 `/fonts/`，这些项目会拿到 404 并回落到系统字体（因此渲染与改动前一致）；`visual` 项目的截图基线只有在测试服务器补上 `/fonts/` 路由后才需要重拍。
- **`document.fonts.check('19px "LXGW WenKai"')` 不带文本时在 Chromium 里可能恒为 true**（没有任何 face 需要加载），所以 lane 用例同时断言了带样本文本的 `check` 与已加载的 `FontFace` 列表。
- **每个章节 iframe 会各自请求一次字体**（协议层已给 1 小时缓存）；真实机上的首章打开耗时没有测。
- **exe 体积**：内嵌 27.8 MB 字体后 debug 构建从 94 MB 涨到 150 MB。
- 霞鹜 Lite 不含谚文与部分生僻字，这类字符会回落到栈内下一个家族（系统字体），观感可能不一致。

## 需要别人配合

1. **`web/test-server.mjs`（非本 lane 文件）**：加一条 `/fonts/<name>.ttf` 静态路由（读 `dist/fonts`，`font/ttf` + CORS 头），否则除本 lane 用例外所有项目都拿不到内嵌字体，`visual` 基线也不会覆盖新字体。
2. **集成阶段**：跑 `--project=reader` / `a11y` / `radio-webgl` / `radio-fallback`；若补了 `/fonts/` 路由，重拍 `visual` 基线。
3. **`web/src/radio/ui.ts` / `crates/desktop/src/app/radio_view.rs`（非本 lane 文件）**：不需要改即可生效（复合 @font-face）；若将来想让宿主栈显式写 `Newsreader`，再改 `sanitize_radio_font_family` 的默认串。
4. **DESIGN.md / CHANGELOG.md**：见「规格增量」，由主会话裁决后写入。
