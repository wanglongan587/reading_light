# Changelog

All notable changes to **微光阅读 · Glow Reading** are documented in this file.

## [Unreleased] · M2 书海

### Added & Improved (2026-12-23, 第五轮：7 条 lane)

7 条实现 lane（web-css、web-ts、radio、native-ui、quotecard-palette、audio、tooling）合并进 `main` 后的用户可见变化。每条写明「做了什么 / 落在哪个文件·函数 / 证据来自哪条门禁或哪份 lane 报告」。**本轮没有第五轮门禁报告**（`docs/lanes/GATES.md` 仍是第四轮 2026-12-22 的），因此下文的「证据」一律是 lane 报告或提交本身，不是全量门禁。

- **墨条四形统一与视觉等大、当前墨色环、禁用态去虚线（web-css）**：圆 / 方仍是 18px 墨点；三角（rose）与菱形（prism）改由两层未裁剪的层（`.hl-dot .hl-ink` 2px 纸色描边 + `::after` 1px 墨色发丝）画外框，并取视觉等大（三角 20.88px = 18 × 1.16、菱形 19.98px = 18 × 1.11），删掉原来兜底的 `filter: drop-shadow`；`.hl-dot[aria-pressed="true"]` 画当前墨色环；`.pill-action[aria-disabled="true"]` 去掉虚线边框只留 `--muted-ink`。落在 `web/src/reader.css` + `web/src/index.html`。证据：`docs/lanes/web-css.md`（合并后主会话跑过 `tsc --noEmit` + `npm run build`、`cargo check`、五条零依赖设计门禁与 `check-css-audit` 重新基线化；**新增的 `web/tests/reader-css.lane.spec.ts` 7 条用例从未执行**）。
- **margin-mark 死 transition 修复、hover / active 收敛到令牌、warm-filter 拆进出（web-css）**：`.margin-mark` 的 `inline-size` / `ease` 换成 `transform` / `opacity` + v2.5 令牌（原来的 `inline-size` transition 从不触发）；`.zen-btn` / `.pill-action` / `.hl-dot` 的 `background` / `border-color` / `box-shadow` 过渡全部删掉、只留 `transform`（绘制属性变化改为瞬时）；warm-filter 基础态 `--dur-exit` + `--ease-exit`、开启态 `--dur-enter` + `--ease-out`（原为单条 180ms）。落在 `web/src/reader.css`。证据：同上。
- **阅读面图标 2px、muted-ink 对齐令牌、ambient-light 不覆盖正文栏（web-css）**：`web/src/index.html` 的 5 处内联 SVG 由 `stroke-width="1.8"` 改为 `2`；`reader.css` 的 `:root` `--muted-ink` 改为与 forest 令牌同值 `#425f7d` 并删掉 `html[data-dark="yes"]` 里不在令牌里的 `#b4c2bc`（`reader.ts` 的 `THEME_MUTED` 早已按九套空间写入，不是本轮新增）；`#ambient-light` 加遮罩，正文列左右各 32px 内 alpha 0、向外 48px 羽化。落在 `web/src/reader.css` + `web/src/index.html`。证据：同上。
- **跨章划线不再静默截断、听书条幂等、滚动回调 rAF 收口（web-ts）**：跨章选区拆成每章一条划线并幂等写入（不再只留第一章那一段）；`showTtsBar()` 改为幂等（睡眠定时重发同一句时不再申请帧，消除 R22 记的 1 FPS）；滚动回调不再在事件里读布局，单帧布局读取不随事件数增长。落在 `web/src/reader.ts`。证据：提交 `e3182cd` + `web/tests/reader-ts.lane.spec.ts`（8 条用例）；**该 lane 没有写报告，自测是否跑过未知**。
- **墨条不压住下一行、当前墨色 `aria-pressed`、内容文档 `lang` + `epub:type`→role、摘录带上下文句、正文元素规格包（web-ts）**：墨条包围盒不与下一行文字相交（行首 / 行尾 / 跨行 / 章末）；当前墨色写在 `aria-pressed` 上并跨刷新记住；内容文档补 `lang`、`epub:type` 映射 DPUB role 且不覆盖出版方已有值；摘录带前后各一句上下文（总长有上限、书名出处不变）；引用块 2em、表格只留 1px 12% 横线且可横向滚动、链接非悬停不下划线、行内 code 4px。落在 `web/src/reader.ts`。证据：同上。
- **电台右栏纳入可读性求解、底栏隐喻统一、顶栏时间并入胶囊（radio）**：`ui.ts` 把 `requiredCardMaskAlpha()` 拆成通用 `requiredMaskAlpha()` 并新增 `requiredToolbarMaskAlpha()`（目标 3:1），`#right-toolbar` 消费 `--toolbar-glass-floor`（程序化舞台 0.38、媒体底景下限 0.62）；删除 `#fm-station-dots` 与发光琥珀指针头，FM 带只留刻度 + 指针 + 读数；`#top-clock` 移进 `#btn-sleep-timer`（保留 `aria-hidden`、以间隔号分隔），`glass.ts` 不再把它当独立玻璃表面。落在 `web/src/radio/{ui.ts,radio.css,index.html,glass.ts}`。证据：`docs/lanes/radio.md`（合并后主会话跑过 `tsc --noEmit` + `npm run build`、`cargo check`、五条零依赖设计门禁；**新增的 `web/tests/radio-round5.lane.spec.ts` 6 条用例从未执行**）。
- **FM 盘预览后提交 + 相对拖动、键盘音量、滑块 32px 命中区、调速器滞回、「不自动换句」开关（radio）**：滚轮改为「预览 + 停止输入 150ms 后提交一次」、按下改为相对拖动（不再跳到指针位置），三条路径共用 `commitDialPreview()`；全局 `↑` / `↓` 调音量 ±5%（焦点在调频盘 / 右栏 / 台单时不接管）；`input[type="range"]` 命中区 20px → 32px（视觉轨与滑块不变）；调速器优先 `EXT_disjoint_timer_query_webgl2`、升档需连续 240 个健康帧且距上次降档 > 10s、升档落到 `RENDER_SCALE_STEPS` 下一档；fx 面板新增 `#btn-lyric-hold`（`role="switch"`，持久化到 `localStorage`）与 `#lyric-reason` 一行原因。落在 `web/src/radio/{ui.ts,engine.ts,radio.css,index.html,fallback2d.ts}`。证据：同上。**真机未验证**：`EXT_disjoint_timer_query_webgl2` 在目标 WebView2 上是否暴露未实测。
- **书房视觉债、封面容差带与书脊压暗带、首启找书、侧栏几何（native-ui）**：书列元信息统一用间隔号「·」与 `--muted-ink`，来源徽标与同名标签去重、不再做胶囊；封面比例差 > 0.15 才改 `Contain`（`COVER_ASPECT_TOLERANCE`），书脊压暗带宽度改为 `max(2px, 0.063 × 封面宽)`；隐私便签未点掉时也显示「找书」（`first_run_find_books_bar()`，只挂「找书」一颗、不含「搜索」），「载入公版示例」降级为示范卡内文字链接；侧栏内边距 12px、组间距 12px、三轴导航行高 36px、图标槽 40×40、底部三行统一 36px 裸行，「深夜电台」改为带文字入口并拿到独立焦点。落在 `crates/desktop/src/app/{shelf.rs,sidebar.rs,theme_meta.rs,mod.rs}`。证据：`docs/lanes/native-ui.md`（合并后主会话跑过 `cargo check`；**新增 / 修改的单测从未跑过**）。
- **手账文案、占位符自绘层、提示去重与「换一个」、机制说明首次后收起、成功 Toast 清零（native-ui）**：书写区内建占位符置空，改由自绘层 `journal-writer-placeholder` 承担（UI 字体 15px + `--muted-ink`、绝对定位在透明底输入框下层），文案「写下随笔后可以保存」；提示语新增 seen 文件 `<store.root>/journal-prompt-seen.txt`（上限 30 条、先进先出、不进 `state.json` / 同步 / `.glowbackup` / 导出、锁态不读不写）与「换一个」；写法建议不带研究主张且只在写下第一篇随笔前出现；去掉 5 处成功 Toast（载入公版示例、撤销与重试删除、呼吸开始与结束）。落在 `crates/desktop/src/app/mood_journal.rs` + `app/mod.rs` + `app/actions.rs`。证据：同上。
- **指标三开关 + 节气窗景、示范书翻开前不计入（native-ui）**：偏好设置 → 阅读空间新增四项各自可关的开关（`show_weekly_snapshot` / `show_word_count` / `show_reading_pace` **默认关** / `seasonal_window_scene`），关闭后显示「这一项已关闭」而不是空白，周快照关闭时不查月历；书房窗景按本机日期的 24 节气换季（平晴 / 雨露 / 雁阵 / 落雪，不联网、不取位置）；示范书在读者真正翻开前不计入阅读史、旅程与阅读记录。落在 `crates/core/src/{model.rs,journey.rs}` + `crates/desktop/src/app/{themes_view.rs,mood_journal.rs,actions.rs,shelf.rs,mod.rs}`。证据：同上。
- **命令面板标题命中优先于描述命中（quotecard-palette）**：搜「手账」时第一条原本是「备份 · 导出完整备份包」（描述里含「手账」），`Enter` 直接弹出系统保存对话框；改为「标题完全匹配 > 标题前缀 > 标题包含 > 描述 / 关键词包含」的分级 + 稳定排序，命中集合不变、只改顺序、空查询不重排。落在 `crates/desktop/src/app/modals.rs::filtered_palette_commands`。证据：`docs/lanes/quotecard-palette.md`（ui-test `palette_ranks_title_matches_above_description_matches` 记为 ok）。
- **书摘卡墨色文字标签、续页渲染、导出选择枚举（quotecard-palette）**：页眉胶囊追加 ` · <墨色>`（琥珀 / 苔藓 / 干玫 / 暮蓝），页眉圆点改用墨色并 `contrast_safe` 到 ≥ 3:1，四套版式全接线；单卡 300 字截断改为续页（先缩字号、仍装不下时**不追加省略号**，断点优先落在句读 / 空白之后，超过 24 页直接报错不丢字，续页写同目录 `<stem>-<页码>.<ext>`）；新增 `QuoteCardExport`（四套版式 + 长图）。落在 `crates/desktop/src/quotecard.rs`。证据：`docs/lanes/quotecard-palette.md`（`cargo test … -- quotecard::tests` 29 tests：28 passed / 0 failed / 1 ignored = `dump_quotecard_shots`）。
- **ducking 600ms 斜坡 + 1.2s 保持 + 600ms 回升（audio）**：请求压低 → 600ms 线性降到 −12 dB（`DUCK_GAIN_DB = -12.0`，`duck_gain() = 0.2512`，取代旧落点 0.24 ≈ −12.4 dB）；请求撤回 → 保持 1.2s → 600ms 线性回升；恢复途中再次请求压低则从当前电平继续下行。宿主 6 处 `set_ducking` 全部传 `bool`、签名不变，时间策略整体搬进音频线程；`tts.rs` 的 `DuckEnvelope` 改为直通（避免叠成 2.4s）。落在 `crates/desktop/src/{soundscape.rs,tts.rs}`。证据：`docs/lanes/audio.md`（`cargo test … -- soundscape tts` 31 个用例：29 passed / 2 failed，其中 1 条是测试自身阈值写错已改、1 条 `rodio_default_output_pulls_real_frames_from_soundscape` 为环境抖动，回退到 `HEAD~1` 与回到 `HEAD` 复跑均 ok）。
- **夜虫层按实测蟋蟀重写、事件幅度重尾 + 背景耦合（audio）**：删掉原「28 Hz 颤音 × 9.7 s 起伏」层，换成 4 只实测蟋蟀（每组 4 脉冲 × 23ms、脉冲间隔 16ms、组周期 400–600ms、载波 4.9 / 4.7 / 5.3 / 4.4 kHz、各自固定声像）；事件幅度由均匀分布改为重尾 `A = a_max · u^4`（雨滴 `0.26 · u^4`、柴火爆裂 `0.88 · u^4`），柴火背景层增益跟随爆裂能量（τ = 120ms）。落在 `crates/desktop/src/soundscape.rs`。证据：同上（② 21 passed / 0 failed；③ 23 passed / 0 failed）。
- **门禁接线与技能安全（tooling）**：着色器来源门禁接进 CI `design-gates`（阻塞）并补全 `changes.design` 过滤器；`task test:all` 补 `check:tokens-build` / `check:contrast` / `check:shaders` / `test:a11y`，`task ci` 补 `check:shaders`；新增 `scripts/check-css-audit.mjs`（8 条规则 + `design/slop-exemptions.json` 基线，CI 里非阻塞）、`scripts/scan-skill-ioc.mjs`（只读、不联网）、`web/tools/idle-frames.mjs`（0 FPS 探针）与 `task check:skills` / `check:skill-ioc` / `check:css-audit` / `check:shaders` 入口；`AGENTS.md` §7.7–§7.11 写下技能供应链三件套（关遥测 ≠ 已看过审计、源白名单、审计前置、禁止上传 UI）与 `modern-web-guidance` 边界。证据：`docs/lanes/tooling.md`（9 条命令全绿 + 反向对照证明门禁会红）。

#### 未上线 / 已知差距（第五轮）

- **书摘卡 UI 未接线**：`app/mod.rs` / `app/actions.rs` / `app/modals.rs` / `app/reader.rs` 里没有任何 `render_template_png` / `save_template_png` / `render_long_png` / `save_long_png` / `QuoteCardExport` 调用，界面上不可达；新增段仍带 `#[allow(dead_code)]`。**样张未产出**（`dump_quotecard_shots` 默认忽略，从未用 `read` 看过任何图片）；**对比度未做人工复算**（只有单测里的实拍像素断言，深色「夜色」模板的合成表面列表未独立核对）。
- **纸纹层未接线**：`web/src/index.html` 的 `#paper-grain` 与 `reader.css` 的 `--glow-grain` / `html[data-grain="yes"]` 都已写好，但**没有任何代码写 `data-grain`**（`data-eink` 同样无写入方），`#paper-grain` 恒为 `display:none`，且未注入章节 iframe（iframe 的 `html` / `body` 仍是不透明纸色），当前渲染结果里看不到纸纹。
- **月度静读日历未过滤未翻开的示范书**：`crates/core/src/db.rs::monthly_reading_summary()` 直接按日期聚合 `reading_sessions`，没有套 `window_without_unopened_demo()`；只有 `record_reader_seconds()` 的宿主守卫间接保护新建会话，旧数据 / 同步进来的会话仍会出现在月历里。宿主守卫只看 `last_book`；`is_bundled_demo_book()` 只认两本示范书，「载入公版示例」装入的三本照常计入。
- **手账占位符自绘层缺 `aria-hidden`**：该层只有 `debug_selector` + 绝对定位 + 字体 / 颜色，全仓库 `aria_hidden` 零命中；「无 role 的纯文本 div 不进无障碍树、读屏不会读两遍」是推断而非验证。
- **`M` 静音未做**：`web/src/radio/ui.ts::emitMuted()` 是空实现 + `TODO`，仓库内没有 `set_muted` 桥接变体；宿主音量 clamp 到 0.05–1.0，把音量压到 5% 仍可闻，所以不做假静音。
- **细雨事件率未做**：`RAIN_DROP_RATE_HZ` 仍为 `44_100 / 8_100 ≈ 5.4 /s`，未按 R10 的 van den Doel 轻雨 Λ ≤ 1000/s 调整。
- **听书静音裁剪未做**（首尾静音裁剪），**停顿三档未做**，**OpenAI `tts-1` 退役处理未做**（`crates/core/src/tts.rs` 与 `features.rs` 仍写死 `tts-1`，无退役提示 / 迁移路径），**「读到本章末」未做**。
- **三条 lane 未完成自测**：`web-css`（7 条新用例从未执行）、`radio`（6 条新用例从未执行）、`native-ui`（新增 / 修改的单测从未跑过）均在提交前被工作流超时杀死；`web-ts` **没有 lane 报告**，自测状态未知。本轮也**没有第五轮门禁报告**。
- **电台侧图标线宽未统一**：`web/src/radio/index.html` 仍有 23 处 `stroke-width="1.8"` 与 2 处 `1.9`（阅读面 5 处已改 2px）。
- **顶栏 / 纯享 / 入场提示胶囊未纳入可读性求解**：仍是固定 0.54；右栏求解只在 `mediaBackdrop && backdropLuma !== null` 时生效。
- **成功 Toast 只清了本 lane 触及的 5 处**：`actions.rs` 的「1 分钟呼吸完成」与「静读计时已满」仍在发成功通知，全库仍有 42 处 `set_notice(`。
- **§9 第 4 条的禁用词在实现里尚未清理**：`actions.rs` / `features.rs` / `modals.rs` 仍有「护眼」字样；契约 §4 第 09 行的入口路径也仍写「护眼暖光」。
- **首屏预算口径待裁决**：「载入公版示例」现在是 `role(Role::Button)` 的可点击 div、不进 `rendered_button_ids`，按「独立可操作」数首启是 **7** 项（超过 §1.2 的 6）；该文字链接没有 `track_focus`，键盘 / 读屏不可达。
- **指标导出路径未核实**：设置项文案承诺「关闭后不进入任何导出、PNG 与分享」，本轮未在导出路径里核实。
- **书摘卡两条截断路径并存**：非续页路径仍按 300 字省略号截断，续页路径已落地；UI 接线时只能暴露一条，需裁决。
- **听感待人工试听**：声景本轮只有数值 / 时序验证。

### Added & Improved (2026-12-22, 第四轮：纸上有光)

13 条 lane 合并进 `main` 后的用户可见变化。每条写明「做了什么 / 落在哪个文件·函数 / 验证证据来自哪条门禁」；门禁编号、真实输出与已知差距见 [`docs/lanes/GATES.md`](docs/lanes/GATES.md)。本节取代此前同日的「13 条 lane 落地并过全量门禁」简报（内容并入，无删减）。

- **设计门禁接线（tooling）**：设计门禁接进 `Taskfile.yml` 与 `.github/workflows/ci.yml`；新增 `scripts/check-shader-origin.mjs`（着色器来源声明 + 第三方特征否定断言）、`scripts/verify-skills.mjs`（本机技能基线校验），`scripts/check-generated-sync.mjs` 增加生成物与 HEAD / index 的逐字节比对（内嵌 TTF 按 `attr/-text` 只做字节比对，不套 EOL 归一化）；`AGENTS.md` 写下 agent 契约（真源顺序、门禁表、skills 使用边界）。证据：门禁 9 五条全绿（`check-contrast` 218 对 0 failing、`check-token-drift` 70 槽位 0 漂移、`check-shader-origin` 7 个着色器文件声明齐全、`verify-skills` 110 个技能 0 漂移）与门禁 10（`check-generated-sync -- web/dist` exit 0）。
- **阅读字体内嵌与排版纪律（typo）**：正文与电台内嵌霞鹜文楷 Lite v1.530 与 Newsreader 16pt（Regular / Medium，OFL-1.1，许可文本在 `assets/fonts/`），`web/src/reader.css` 与 `web/src/radio/radio.css` 各 6 条 `@font-face`；正文补 `line-break: strict`、`text-spacing-trim: space-all`、`font-synthesis: none`、`font-kerning: normal`、`font-feature-settings: "chws" 0`；`web/test-server.mjs` 补 `/fonts/` 静态路由（`font/ttf`），Playwright 全部 project 用真实字体渲染。证据：门禁 8（`npm run build` + 全部 project 103 passed；`--project=visual` 的 6 张 reader 基线随之更新）。
- **进 / 出分离曲线、环境光滚动驱动、脉冲离散台阶（reader-motion）**：`web/src/reader.css` 新增 `--ease-out` / `--ease-move` / `--ease-exit` 与 `--dur-enter: 140ms` / `--dur-exit: 100ms`；`web/src/reader.ts` 的 `ambientScrollDriven`（环境光改由滚动进度 scrub，不滚动 0 帧）与 `PULSE_STEP_ALPHAS`（定位脉冲改离散台阶 + 帧时钟释放，1.5s 语义与减动静态 2s 不变）；翻页 settle 改 6% 溶解 ≤ 120ms（减动 ≤ 100ms）。证据：门禁 8（`--project=reader` 与 `reader-motion.lane.spec.ts`）。
- **墨条键盘可达、键盘选文、形状反馈、警报播报（reader-a11y）**：`web/src/reader.ts` 的 `Alt+M` / `Shift+F10`（焦点送进微墨条）、`Alt+Shift+←/→/↑/↓`（逐词 / 逐行选文）、`Shift+Ctrl+K`（「我在哪」礼貌播报，不新增可见控件）；`web/src/index.html` 的 `#status` 恒带 `aria-atomic="true"`，失败时切 `role="alert"`；四色墨痕除颜色外各有形状（`web/src/reader.css` 的 `.hl-dot[data-color]` / `.margin-mark[data-color]`）；回退条倒计时在悬停 / 聚焦时暂停并新增「不再自动消失」开关（`#jump-back-pin`）。证据：门禁 8（`--project=reader`、`--project=a11y`、`reader-a11y.lane.spec.ts`）。
- **听书逐句跟随、预取、单段容错与「正在读」状态条（tts）**：`crates/core/src/bridge.rs` 的 `BridgeCommand::TtsHighlight` 追加 6 个可选字段（`index` / `total` / `state` / `rate` / `hint` / `sleep_remaining_secs`）与可选事件 `BridgeEvent::TtsControl`（线上 `tts_control`），均缺省不传、不改信封与 `BRIDGE_PROTOCOL_VERSION`；`web/src/index.html` 的 `#tts-bar`「正在读」条按需出现（仅听书时、不占书页常驻预算、不新增第二处进度）。证据：门禁 3（core 213 passed，含 `generated_typescript_bindings_are_up_to_date`）、门禁 7（契约零漂移）、门禁 8（`--project=reader` 与 `tts.lane.spec.ts`）。
- **声景 Poisson 事件、频率相关衰减、模态合成、采样率感知粉噪（soundscape）**：`crates/desktop/src/soundscape.rs` 的 `poisson_gap_frames()`（事件按速率而非固定帧数触发）、频率相关衰减（van den Doel `d = 0.043f + 0.0014f^1.5`）、风铃 5 模态合成与「敲击硬度＝接触时长」、采样率无关的 `PinkFilter` 粉噪。证据：门禁 5（219 passed，含 soundscape 的统计 / 数值用例）。**听感待人工试听，见下方「未上线 / 已知差距」。**
- **书摘卡三套模板与长图导出 API（quotecard）**：`crates/desktop/src/quotecard.rs` 新增纸签 / 明信片 / 夜色三套模板与 `render_template_png()` / `save_template_png()` / `render_long_png()` / `save_long_png()`（长图 3–8 条硬约束，超出直接报错不静默截断）。证据：门禁 5（quotecard 单测 27 passed + 1 条样张导出用例默认忽略）。**未接线 UI，见下方「未上线 / 已知差距」。**
- **窗口状态记忆、封面工艺、去材质总开关（shell）**：`crates/desktop/src/main.rs` 的 `window-state.json`（version 1：`native` blob + `bounds` + `maximized` + `fullscreen` + `display_uuid`，恢复前校验窗口完整落在某台显示器内，否则回退居中 1280×820）；`crates/desktop/src/app/shelf.rs` 的 `cover_craft()`（封面圆角 6px、装订侧阴影与外侧暖晕各 ≤ 4%、暖晕锚点 `COVER_WARM_ANCHOR`）与 `cover_materials()`（主题「减少动效」/ `App::reduce_motion()` / `GLOW_EINK=1` 任一为真即不生成任何封面材质）。证据：门禁 5（`window_state_tests::*`、`shelf_cover_*`）与门禁 2（clippy `-D warnings`）。
- **手账书写区字体、草稿自动保存、来自划线的提示语（journal）**：`crates/desktop/src/app/mood_journal.rs`（书写区改用正文角色；草稿 800ms 去抖落 `<data>/journal-draft.txt`，不进 `state.json` / 同步 / 备份 / 导出，锁态不读不写）与 `crates/core/src/journal_prompts.rs`（提示语只来自本机最近的真实划线，本地 FTS5、不联网、不调用模型、不预写安慰）。证据：门禁 5（`journal_draft_*` / `prompt_*` 用例）与门禁 3（core）。
- **首启就地隐私便签、空状态三条路径、今晚选书行（shelf-craft）**：`crates/desktop/src/app/modals.rs` 的 `first-run-privacy-note`（书房右上角可关闭的就地便签，取代三步遮罩）；`crates/desktop/src/app/shelf.rs` 的 `open_demo_passage()` / `shelf-demo-read` / `shelf-demo-load-samples`（空库与首启的三条可执行路径：读这一段 / 载入公版示例 / 导入书籍）与 `tonight_pick()`（公版馆「今晚想被怎样对待」四个情绪入口，只过滤不重排、不占书房首屏预算）。证据：门禁 5（shelf 与 modals 用例，219 passed）。
- **阅读旅程回顾页（journey）**：`crates/core/src/journey.rs`（五段数据：一句话开头、书脊墙、时间河流、句子墙、写给明年）与 `crates/desktop/src/app/journey.rs`（`open_journey()` / `return_from_journey()` / `journey_tier_color()`；零绩效数字、锁态不查询不渲染、`Esc` 原路返回并恢复手账滚动位置）；入口为手账「更多 → 阅读旅程」（`mood_journal.rs`）与 `Ctrl+K`「手账 · 阅读旅程」（`modals.rs`）。证据：门禁 3（core journey 用例）与门禁 5（`journey_ui_tests` 5 条）。
- **电台三个新治愈场景与默认舞台改雨窗（radio-scenes）**：`web/src/radio/shaders/{leaf_shadows,tea_steam,candle_screen}.ts`（本项目自研，来源声明已补）、`web/src/radio/scenes.ts` 与 `web/src/radio/index.html` 的三个场景按钮；`auto` 在 `glow-night-talk` 落到 `rain_glass`（原 `dust_particles`）。证据：门禁 8（`--project=radio-webgl` / `radio-fallback` / `radio-scenes.lane.spec.ts`）与门禁 9（`check-shader-origin` 7 文件声明齐全、0 违规）。
- **电台舞台玻璃、词卡可读性、调速器修正（radio-bugs）**：`web/src/radio/engine.ts` 与 `fallback2d.ts` 的 `AMBIENT_IDLE_TIME_SCALE`（Canvas2D 回退与 WebGL2 的暂停语义对齐）、`measureBackdropLuma()`；`web/src/radio/ui.ts` 的 `requiredCardMaskAlpha()` / `applyCardGlassFloor()`（词卡遮罩按实测底景亮度求解到卡上文字 ≥ 4.5:1）与 `applyFrozenState()`（静帧时停止时钟、歌词过渡改瞬时）。证据：门禁 8（`--project=radio-webgl` / `radio-fallback` / `radio-bugs.lane.spec.ts`）。**调速器真机未验证，见下方「未上线 / 已知差距」。**

#### 未上线 / 已知差距

- **书摘卡三模板与长图（quotecard）**：已实现但**未接线 UI**（`app/actions.rs` / `app/features.rs` 仍只调用既有 `save_png` / `save_ticket_png`，界面上不可达）；**样张未产出**（`dump_quotecard_shots` 默认忽略，从未用 `read` 看过任何图片）；**对比度未做人工复算**（只有单测里的实拍像素断言，深色「夜色」模板的合成表面列表未独立核对）。本轮不作为可用能力。
- **旅程导出（journey）**：**已放弃**（R15 §S4-9 与文件所有权）。
- **Mica 材质（shell）**：**未上线**（默认 Opaque；`GLOW_MICA=1` 仅供评估、`GLOW_NO_MICA=1` 强制关闭）。理由：根层不透明 → 无视觉收益；与静态 Backdrop / 对比度基线冲突；且实测与窗口状态恢复互斥。
- **听书 600ms 压低斜坡（tts）**：**未落地**（声景侧只有布尔压低接口）。
- **声景（soundscape）**：全部改动只有统计 / 数值验证，**听感待人工试听**。
- **手账空态（journal）**：删除 3 条静态通用提示后，无划线时不再显示任何情绪引导；已补一句不含情绪引导的说明「还没有划线。读到想留下的一句，选中它，划线。」/「No highlights yet. When a line stays with you, select it and highlight it.」（`crates/desktop/src/app/mood_journal.rs`）。派生提示每进程会话只取一次、跨零点时「昨天」可能偏差数小时，未修。
- **电台调速器（radio-bugs）**：**真机未验证**（只在软件 GL / Playwright 下跑过）。
- **手账锁态通知面（journal）**：仅登记规格（锁态下通知不得显示手账正文、摘要、照片、条数或日期），本轮无通知实现。
- **氛围浮层打开时正文不可见（评审 §10 高，集成阶段部分修复）**：模态期间 EPUB WebView 必须让位给 GPUI 浮层（WebView2 是父窗口上的原生子窗口，浮层画不到它上面），因此**正文本身在浮层打开时不可见**；本轮已消除随之露出的加载骨架与「正在铺开书页…」占位（`reader.rs::reader_stage_backdrop()` 模态期间只给一层素纸，新增 ui-test `a_modal_over_the_reader_stage_shows_no_loading_skeleton`），关闭浮层后正文原样回来（不重载、不闪）。彻底修复需要架构改动（浮层独立顶层窗口 / 分层窗口 / 打开前截屏垫底），留待下一轮。
- **测试环境现象**：电台页在软件 GL（SwiftShader）下加载内嵌字体时主线程会卡 20–25 s（`web/tests/radio.spec.ts` 的 P1-13 `ready` 期限已放到 60s，断言未变）；真机 GPU 未验证。
- **无原生窗口截图**：shelf-craft / journey / journal 三条 lane 均未产出截图，本轮也未补拍。

### Fixed（2026-12-22，评审修复）

三份独立评审（`docs/review/round4-code-review.md`、`round4-visual-audit.md`、`round4-spec-audit.md`）的修复。本节先记**规格裁决类**条目（fix-docs lane，只改 `DESIGN.md` / `AGENTS.md` / `docs/UI_TRIAGE_CONTRACT.md` / `CHANGELOG.md`，不改代码与测试）；native / web lane 的实现修复条目待其报告出来后补入本节。逐条状态见 [`docs/review/round4-fix-report.md`](docs/review/round4-fix-report.md)。

- **听书期间书页预算与「禁止常驻播放条 / 计时胶囊」的冲突（代码评审 P0-1，按「改规格」路线裁决）**：`DESIGN.md` §1.2 就地修订——非听书态书页预算仍为 4；**听书期间书页预算为 5，其中 1 项是「正在读」条**（可关闭、停止朗读或 `Esc` 即退，不进专注工具条，专注态仍 ≤ 2）；**睡眠余量是该条的子项、不另计**，不新增第二处进度；同步改写 §1.2 氛围胶囊段末句的「禁止另挂播放条」、§1.2 的 `Esc` 栈（条在正文面内先于词签 / 墨条 / 注脚卡）与 §8 第 17 项验收指令；`AGENTS.md` §5.1 / §5.2 与契约 §1、§7 N-08 同步。已知代价（听书期间注脚卡 / 微墨条不能一次 `Esc` 关闭）与规格审计 P1-1 的相反建议已登记在 `DESIGN.md` §1.2。
- **示范短篇入库冲突（代码评审 P1-5 / 规格审计 1.12-4）**：`DESIGN.md` §3.1 就地修订——**示范短篇是随程序附带的真实书库条目（可删除），在读者真正翻开它之前不计入阅读史、阅读旅程与任何统计**；「加载真实书时不能拿它占位」保留。契约 §7 N-11 的状态由「已落地 + 规格冲突未决」改为与裁决一致，并把按裁决改实现标为待办（native lane）。
- **时间河流 0 档（代码评审 P1-7）**：`DESIGN.md` §3.6 就地修订——**0 档不填色，只画 1px 的 12% 墨色结构线；1–3 档对纸面 ≥ 3:1**；删掉「若评审判定为必要图形」的留空句。实现由 native lane 落地。
- **玻璃祖先链与顶栏空闲态（规格审计 P1-4）**：`DESIGN.md` §6.2 ③ 补强——玻璃祖先链不得出现 `opacity < 1` / `filter` / `mask` / `will-change: opacity`，适用范围扩到所有玻璃表面（不只舞台壳）；**顶栏空闲态不得给 `#top-bar` 设 `opacity < 1`**，改为不产生 backdrop root 的做法。CSS 由 web lane 落地。
- **`BridgeEvent::TtsControl` 的登记口径（代码评审 P2-8）**：`DESIGN.md` §7.1 首句改为「不新增必需变体 / 必需字段、不改信封、不改 `BRIDGE_PROTOCOL_VERSION`；允许可选变体与可选字段 + 三条件」，`TtsControl` 明确登记为**可选事件变体 + 三条件**（11 命令 / 15 事件的冻结本体计数不变）；`AGENTS.md` §0.2 同步，不再写「不新增变体」。
- **声景采样率措辞（代码评审 P2-4）**：`DESIGN.md` §8 第 19 项改为「**合成器支持任意采样率；当前宿主固定 44.1 kHz 并由 rodio 重采样**」，不再声称产品已按设备采样率合成。
- **规格增量补齐（规格审计 §7）**：quotecard 6 条（新增 `DESIGN.md` §4.4：画布 / 夜色调色板 / 长图 3–8 条硬约束 / 长图页脚无标语 / 单卡 300 字仍省略号截断 / `SAFE_MARGIN_Y` 死常量）、shell 3 条（新增 §6.5 壳层窗口状态记忆 + 平台落差；§2.2 封面暖晕锚点 `0xd8a65a` 登记为 `AGENTS.md` §1.2 的唯一例外；原生侧无强制颜色通道登记为平台落差）、tooling 3 条（`AGENTS.md` §0.6 修订传播、§6 基线机机器指纹、§2.3 命中区口径裁决记录）、soundscape 1 条（§8 第 19 项：琴音间隔取带 0.35 s 下限的指数分布，不采用 R06 的对数均匀）。
- **契约同步（规格审计 P1-2 / P1-3 / P2-18 与视觉评审 §2）**：契约 §7 N-08 写入「条上可访问名称随语言切换、只显示当前语言」「三条听书提示中英成对」「a11y 门禁新增 `tts_bar` 可见状态扫描」；契约 §1 阅读面一行写入**单处进度放行条件**（顶部第二条进度 `#reading-progress` 已删，静止态只有页脚一处）。

### Fixed & Improved (2026-12-22, 搜索命中可连续跳转)

- **点击搜索命中后抽屉保持打开，可连续点下一条**：`crates/desktop/src/app/actions.rs` 的 `locate_with_pulse()` 不再无条件 `self.drawer.clear()`，改为只在「当前不是搜索抽屉」或「窄窗（抽屉会替换正文区域，见 DESIGN §2.2 容量）」时收起抽屉。宽窗下正文与抽屉并排，命中跳转后搜索抽屉保持打开，读者可以在同一批结果里连续点下一条命中——同一 1.5s 淡出窗口内的第二次带脉冲 `locate` 因此在真实窗口可达（此前被「跳转即收起抽屉」的产品契约挡死）。目录 / 划线 / 书签 / 伴读引用等其余跳转与窄窗行为一字未改；Bridge、`pulse` 字段、状态与 schema 版本零改动。`crates/desktop/src/app/tests.rs` 的 `search_results_group_by_chapter_highlight_hits_and_count` 期望同步调整：宽窗点击命中后 `app.drawer == "search"`、第二次点击仍发出带查询词脉冲的 `locate`、窄窗（1024×720）点击命中仍收起抽屉；`cargo test -p glow-reading --features ui-test --locked` 172 passed / 0 failed。

### Added & Improved (2026-12-21, 书海「只看典籍（维基文库）」筛选)

- **书海结果区新增默认关、可逆、仅会话的「只看典籍（维基文库）」筛选**：`crates/core/src/online.rs` 的 `BookSummary` 新增可选字段 `book_like: Option<bool>`（`#[serde(default, skip_serializing_if = "Option::is_none")]`），只有中文维基文库检索命中按既有 `WikisourceHitTier` 写入（`BookLike` → `Some(true)`，`Neutral` / `NonBookDocument` → `Some(false)`）；其它来源、详情与旧缓存 JSON 缺省为 `None`（配套反序列化兼容单测）。`crates/desktop/src/app/shelf.rs` 结果头新增开关：默认关时全部条目与既有行为完全一致；打开后只隐藏 `provider == wikisource && book_like == Some(false)` 的行，其它来源永不隐藏，并显示「已隐藏 N 条非典籍条目 · 显示全部」/「Hidden N non-classic entries · Show all」（N 为当前来源范围实际隐藏条数），点击提示即一键恢复全部；界面不解析摘要里的「（可能非书籍条目）」标记字符串；保留原始行索引与焦点句柄。筛选状态只保存在 `ReadingApp.online_classics_only` 内存会话中（`crates/desktop/src/app/mod.rs` 仅新增该字段与 `false` 初始化），不写入 `state.json`、不升 `CURRENT_STATE_VERSION` / `SCHEMA_VERSION`、不改 Bridge。

### Docs & Compliance (2026-12-21)

- **文档清理**：按用户要求删除已被替代的 M2 交接文档（`docs/` 下随 `128ae68` 误提交的文件）；历史提交与 lane 记录中的既成事实保持不变，仅在 `docs/lanes/handoff-items.md` 标注该文档随后移除。

### Fixed & Improved (2026-12-21, 维基文库检索降噪排序)

- **维基文库检索按可解释三级降噪排序，且不丢弃任何条目**：`zh.wikisource.org` 官方 `list=search` 对「山坡」「灯火」等词会先返回大量大体积「…民事判决书」与公告。`crates/core/src/online.rs` 不再以 `size >= 2000` 单方面视为像书，而是先判显式公文 / 法律 / 公告 / 名录标题特征（繁简并列：判决书 / 判決書、裁定书 / 裁定書、调解书 / 調解書、决定书 / 決定書、通知书 / 通知書、通知、公告、通告、通报 / 通報、公示、批复 / 批復、意见 / 意見、报告 / 報告、方案、办法 / 辦法、规定 / 規定、条例 / 條例、细则 / 細則、标准 / 標準、操作/使用/办事/服务指南等现代复合词、目录 / 目錄、索引、纪要 / 紀要、章程、公约 / 公約、声明 / 聲明等；「函」仅限公文式标题：`…的函` / `公函` / `复函` / `復函` / `函〔` / `函[`）→ 沉底（体积再大也不升为像书）；再判典籍 / 诗词 / 词牌 / 演义章回等正向特征（詩 / 詞 / 曲 / 賦 / 集 / 記 / 傳 / 卷 / 篇、山坡羊 / 浣溪沙 / 蝶恋花 等）、`作者：` 标记或非公文 `size >= 2000` → 排最前；其余中性条目居中。同层稳定保持上游相对顺序，成功响应中每个上游命中恰好返回一次（`items.len() == hits.len()`），上游结构异常（缺 `query.search` 或命中缺整数 `pageid`）返回 `UpstreamChanged`、不重试且不产出空 Ok 页；非书条目仍只在摘要前加「（可能非书籍条目）」/「(may not be a book)」本地化标记；请求仍为单次官方 `list=search`，不抓 HTML、不做镜像发现。

### Fixed & Improved (2026-12-20, 听书续播按 CFI 锚点)

- **换音色续播不再跳句**：`Action::TtsVoice` 原本把旧片段下标（`TtsStatus.segment_index`）直接套到重新分句的结果上，分句方式一变下标就失真（真实书库实测一本 22 章的书：旧分句 3701 段 → 新分句 5478 段，按旧下标续播 3688/3701 = 99.6% 的片段会跳到别的句子）。现在 `book_context::TtsSegment` 携带章节内字符偏移（`char_start` / `char_end`，与 `VerifiedCfiSpan` 同一坐标系），续播先用当前片段生成**可反向解析的 CFI 锚点**（`tts_position_cfi`），再严格解析回新片段表（`tts_segment_index_for_cfi`）；锚点不可生成时退回与分句无关的偏移匹配（`tts_segment_index_at`），最后才钳制旧下标。新增 `extract_tts_segments_in` / `tts_position_cfi_in` / `tts_segment_index_for_cfi_in`，换音色只需 `parse_epub_book` 一次。
- **真实书库验证**：`crates/core/examples/tts_resume_probe.rs`（开发期工具，不参与门禁）在真实书库的一本 22 章 EPUB 上：按 CFI 续播抽样 41 段全部回到同一句，锚点 0 失败，单次续播最慢 29 ms。
- **文档同步**：`docs/lanes/core-tts.md` 里「`plan_segments` 只在启用 `network` 时存在」「`extract_tts_segments` 仍用 `split_into_tts_chunks`」等表述已过期，本次按真实接线状态更新；`docs/lanes/handoff-items.md` 记录本轮改动、验证与风险。

### Added & Improved (2026-12-19, 第三轮：10 个并行 lane 落地)

- **书籍体例**：偏好设置 → 阅读空间新增开关（`reader_book_style` 持久化，旧状态零回归）；开启后正文首行缩进 2em、两端对齐、段距归零，标题 / 居中段 / 块引用 / 列表 / 首段保持齐头，`configure` 可热切换。契约新增可选字段 `BridgeTheme.book_style?: boolean`。
- **跳转命中脉冲（已接线）**：正文消费 `Locate.pulse`——带脉冲的跳转在目标章节用 CSS Custom Highlight 做一次性高亮（1.5s 淡出并清注册表；减少动态下静态 2s 后移除），零 DOM 残留；桌面搜索命中、书签跳转、明信片跳转均已带脉冲（`actions.rs` 的 `act_locate_with_pulse` / `pending_locate_pulse`），普通 `Action::Locate` 与「续读回到上次位置」不带脉冲（`pulse: None`）。（此前写「能力已就绪，尚未接线」已过期。）
- **跳转回退条**补齐：容器与关闭钮 aria-label / title 双语、关闭钮命中区 32×32；翻页 / Esc / 15 秒后消失。
- **选区「摘录」**：微墨条动作组新增「摘录」（仍是三组结构），通过现有 `copy` 事件回传带书名出处的格式化引文；宿主对已格式化引文原样复制，不再二次包装。
- **专注模式「本章约 N 分钟」**：CJK 300 字/分、西文 220 词/分估算，`tabular-nums`，非专注模式隐藏。
- **阅读面可访问性**：`.epub-container` 获得 `tabindex=0` + `role="region"` + 双语可访问名称（方向键翻页 / F6 / Ctrl+F 契约不变）；滚动停稳后主动重读视口，进度不再因 epub.js 的 `relocated` 节流而滞后；`html,body` 与微墨条补齐 UI 字体栈（拉丁不再落到 Times New Roman）；注脚卡关闭钮与调频盘命中区提到 32px。
- **阅读面静帧纪律**：`#ambient-light` 由 54s 无限循环改为**有限呼吸**（交互后 3 个周期即静止，减少动态下始终静态），符合 §6.3「静止态 0 FPS」；blockquote 增加 12% 结构线；选区底色改 12% 墨色（彩色标记只留给四色墨）；页边色标改为贴页边而非窗口边。
- **电台**：睡眠定时到期前 60 秒温和提示 + **「再听 15 分钟」按钮**（新增 `RadioUiAction::ExtendSleepTimer { minutes }`，在剩余时间上累加、绝不关闭定时）；调频盘首次聚焦键盘提示；歌词行 `aria-live` 去抖；`#sr-live` 去重；纯享模式 chrome `inert`；控制分组补 `aria-labelledby`；`<label>` 违规 aria-label 移除；玻璃白色内发光 34%→20%；心形收藏钮换成线性书签图标；落雪密度上限 0.6 并按屏高分层速度（不再像星空）。
- **呼吸室**：默认 6 次/分（吸 4s / 呼 6s），4-7-8 降为可选并标注「证据较弱」；文案只承诺「帮你把呼吸放慢」，删除疗效宣称，新增头晕安全出口与「要不要把屏幕放下？」结束提示。
- **手账**：空白态改为「具体问题或例子」式提示（一次一条、可关闭、不引导创伤）+ 机制参数行（不上交 / 一次 15 分钟 / 至少三次）。
- **AI 共读三道闸（已落地，已接线）**：防剧透三道闸（不向模型发送书名与作者、随机 nonce 包裹正文、输出未读独有词二次校验）+ 引用证据（`[§n]` → 段落 / 章节 href / CFI 锚点）已接入真实共读调用链（`crates/core/src/mood.rs::finalize_companion_reply`；桌面 `crates/desktop/src/app/features.rs` 的 `RefreshCompanion` / `companion_error_text` / `companion_evidence_rows`）。
- **阅读会话**：`words / wpm / start_cfi / end_cfi / start_chapter / end_chapter / source / session_kind` + schema 1→2 幂等迁移 + 7/30 天聚合查询。
- **听书分句（已接线）**：`crates/core/src/segment.rs` 的 `plan_segments(text, max_chars) -> Vec<TtsSegment>` 中英混排分句（引号 / 括号 / 缩写 / 小数 / 省略号安全，过短片段合并，超长句按逗号切），拼接可逐字符还原原文；`book_context::extract_tts_segments` 已按句切分（`max_chars = 200`），听书逐句合成与逐句高亮走的就是它。（此前写「能力已就绪，尚未接线」已过期。）
- **书摘卡与完读票根**：出版级版式（光学边距、垂直节奏、26 全角字/行上限、短摘录垂直居中、长摘录缩字号截断）、中文标点禁则、按合成后真实表面对比度校验（正文 ≥7:1 / 辅助 ≥4.5:1）、零绩效（无编号 / 打卡 / 时长统计）。
- **书房**：搜索结果按章节分组、命中词高亮、顶部「共 N 条」、条目可点击回原文；书签显示章节与百分比；书架进度改为封面旁书脊色标 + 封面下方文字行（封面零覆盖）。
- **质量门禁**：新增 `@axe-core/playwright` 无障碍套件（阅读面 + 电台，critical/serious 零违规）、Playwright 视觉回归基线（8 张）、设计令牌真源 `design/tokens/glow.tokens.json`（DTCG）+ `scripts/tokens-build.mjs` + `scripts/check-contrast.mjs`（218 组前景/背景组合 0 不达标）与 Taskfile 的 `check:contrast` / `test:a11y` / `test:visual`；新增**令牌漂移门禁** `scripts/check-token-drift.mjs`（手写 Rust 颜色常量 vs 令牌真源：70 个槽位逐一比对、0 漂移，65 个颜色令牌 0 未覆盖；退出码 0 一致 / 1 漂移 / 2 解析失败）与 Taskfile 的 `check:tokens`。
- **规格**：`DESIGN.md` 与实现对齐（暂停呼吸、排版体例、回退条、调频盘可访问性契约、§7.1 可选字段裁决）；`docs/UI_TRIAGE_CONTRACT.md` 新增 N-01…N-06 可达路径；新建 `docs/DESIGN_REVIEW.md`（给 agent 的设计评审 rubric）。
- **门禁修复**：`cargo clippy --workspace --all-targets -- -D warnings` 恢复全绿；阅读器「从末行滚回顶部」用例改为可重试（断言不变），消除偶发失败。

### Fixed & Polished (2026-12-18, round-2 research landing)

- **雨窗着色器合规重写（P0）**：`web/src/radio/shaders/rainGlass.ts` 不再包含任何第三方着色器派生代码，改为本项目自研的整数哈希 + 珠粒/细流场（`glowBeads` / `glowRivulets` / `glowDrops`）；原实现自述移植自 Shadertoy「Heartfelt」，其默认许可（CC BY-NC-SA 3.0）与仓库 MIT 冲突。视觉与性能同档（`radio-webgl` 6 项 + `radio-fallback` 1 项全绿）。
- **epub.js DOCTYPE 内部子集守卫**：`web/build.mjs` 增加 esbuild 插件，按上游 PR #1421 在解析前为 `<!DOCTYPE html[]>` 补空格（锚点消失即构建失败）；新增 `/doctype-subset.epub` 夹具与回归用例。本机 Chromium 159 未复现失败，守卫保留以覆盖不同 WebView2 运行时。
- **跳转后 15 秒「回到原处」临时条**：目录 / 搜索 / 书签 / 明信片跳转后，页面底部出现可回到原 CFI 的临时条；Esc、翻页或 15 秒后消失，不进入专注模式工具条，不新增常驻控件（Readest 模式）。
- **阅读面排版纪律**：版心改为 `min(var(--glow-width), 44em)`（clreq 行长上限 48 字）、`text-wrap: pretty`、`overflow-wrap: break-word`（不再腰斩英文单词）。
- **WebView 无障碍**：`#margin-markers` 补 `role="group"`（ARIA 禁止给 generic 元素命名）；`#footnote-btn` 补 `aria-controls="footnote-card"`。
- **电台调频盘可访问性**：PageUp/PageDown 跳到上/下一个电台（无电台时回退 ±1.0 MHz），`aria-valuetext` 带上 0.6 MHz 吸附半径内的台名，换台时通过 `aria-live` 播报「已锁定 …」。
- **第二轮全网研究**：12 份并行增量报告 + 落地总纲见 `docs/research/round2/`；设计 Skills / MCP 的升级与安装结果见 `docs/research/round2/R08-install-report.md`。

### Added & Improved (2026-12-18, online book discovery)

- **书海（在线找书）**：书房 → 找书 → 第 5 个标签「书海」（原 4 个标签的索引与顺序不变，不新增侧栏项、不新增首屏常驻项、不改动移动三底栏，书房首屏预算仍为 ≤ 6）。页面含静态窗景图（`aria-hidden` 装饰，不新增强调色）、搜索表单、常显的范围 / 许可 / 是否联网角标、行式结果（来源 / 许可 / 格式 / 大小常显，每行一个主操作）、覆盖式信笺抽屉（`role="dialog"` + `aria-modal` + 焦点陷阱 + `Esc` 还焦 + 模态内焦点回收，结果区始终单列）、空 / 错 / 加载三态原位静态骨架、来源笺与收书篓底部状态条。
- **下载只在信笺内发起**：进度增量更新不重建按钮；取消清任务且不产文件；失败给中文原因与重试；完成显式「立即阅读 / 已收入书房 / 再次下载」，**不自动跳转、不抢背景焦点**；`RateLimited{retry_after}` 与 `HumanVerificationRequired` 只提示、不重试、不伪装。
- **来源透明与 provenance**：书卡 / 信笺 / DB（`book_json`）/ 备份边界全链路；目录快照登记来源、日期、许可、可重算的 SHA-256 与商标；**未核验来源的书不默认进 E2EE 同步与备份**（`source` 为空的既有书照旧同步）。
- **门禁与加固**：在线搜索 / 下载在网络加固与 `DESIGN.md` v2.4 未同时完成前于命令层硬禁用并返回中文错误（附负向单测）；量化门槛为单文件 ≤ 32MB、解压总量 ≤ 100MB、重定向 ≤ 3 且逐跳重验、仅 HTTPS（dev 回环例外）、连接 ≤ 10s、总 ≤ 45s。Bridge v1 保持零漂移。

### Docs & Compliance (2026-12-18)

- **`DESIGN.md` v2.3 → v2.4**（就地修订，v2.3 条目与编号全部保留）：新增 §1.2「书海入口」、§3.1 标签数量修订与 §3.4「书海 · 在线找书」。
- **`docs/UI_TRIAGE_CONTRACT.md`**：§1 书房预算表补「找书展开后标签为 5 项、书海不占 6 项预算」；新增 §5「书海（M2）非回归项」S-01…S-13。
- **`docs/ONLINE_BOOKS_INTEGRATION.md`**：新增 §0「M2 实施修订」（适配器收窄、同步 trait 签名、`netguard` 加固、`BookSource` / `import_epub_bytes_with_source` / 同步默认排除未核验源、硬禁用门禁函数）。
- **`docs/ONLINE_BOOKS_RESEARCH.md`**：追加「2026-12-18 复核」，记录实测证据并给出「PG OPDS 搜索不可程序化使用」的明确结论与替代方案。
- **`docs/ROADMAP.md`**：新增第 8 节「M2 书海：进行中 · 门禁清单」。**`README.md`**：功能列表补「书海（在线找书）」、合规边界与门禁说明。
- **合规收窄（如实记录，未美化）**：Project Gutenberg `robots.txt` 有 `Disallow: /ebooks/search`，`policy/robot_access.html` 声明站点仅供人类、自动化访问会封 IP，例外只有镜像 / `robot/harvest` / 机器可读目录数据。因此生产**不请求** PG 的搜索 OPDS、`/ebooks/{id}.opds` 与单书文件，只用公共领域机器可读目录 `pg_catalog.csv`（本地缓存 + 本地检索），取书一律 `ExternalBrowser`。Open Library 仅元数据，中文维基文库走官方 MediaWiki API，用户自建 OPDS 照旧。**不接入 Z-Library 及其镜像。**
- **未决项**：Wikimedia 与 Open Library 的 UA 政策要求带联系方式，项目尚无公开仓库地址与联系邮箱，默认 UA 保持诚实且不编造；未核验源同步的 opt-in 粒度待定。

### Fixed & Improved (2026-12-18, M2 open items)

- **进度条 SSOT 收敛（改规格，不改代码）**：`DESIGN.md` §3.4.7 的「进度推进」行改为「下载为单次取数，**不显示进度条、不显示百分比**（禁假进度）；只显示『下载中…』状态文字 + 可取消；完成 / 失败 / 取消各自给出明确文案」；同步删除 §3.4 里其它 `aria-valuenow` 措辞，并收敛 §3.4.6 收书篓与 §3.4.9 的相关表述（实现只有状态文字 + 「先不收了」取消）。
- **唯一主操作**：信笺内**只有一个主操作**「下载到书架」（移除「下载后立即阅读」）；「立即阅读」只在下载完成后出现，且是唯一会打开阅读器的动作。`DESIGN.md` §3.4.4 与 §3.4.7 已按实现收敛。
- **UA 联系方式（可选设置项，默认留空）**：设置里可填联系邮箱或 `https://` URL，非空且合法时拼进 User-Agent（`GlowReading/2.1 (+local desktop client; contact: <…>)`）；留空或非法时保持默认诚实 UA，不编造。项目方尚未提供公开仓库 / 邮箱，因此默认留空。
- **自建 OPDS 的额外下载主机**：目录与 EPUB 文件不在同一主机（反向代理 + NAS 等）时，用户可在「OPDS 书源」里额外登记下载主机；`resolve_download` 的主机白名单 = 书源主机 ∪ 额外下载主机；未登记的主机一律拒绝。
- **代理 DNS 信任开关（默认关）**：环境变量 `GLOW_TRUST_PROXY_DNS=1` 且系统已配置代理时，跳过「解析结果 IP」这道校验；字面量 IP、协议、逐跳重验、主机白名单、自建书源主机钉住全部保留。默认（关）时只放行 fake-IP 段 `198.18.0.0/15`。
- **未核验来源参与同步 / 备份的 opt-in（默认关）**：设置 → 同步与备份新增开关；默认排除 `source.is_some() && !source.verified` 的书，打开后纳入；`source` 为空的既有书行为零变化。
- **维基文库检索降噪**：稳定排序把「像书」的条目排前（判据：`作者：`、典籍特征标题、正文长度）；不像书的条目**不丢弃**，只在摘要前加「（可能非书籍条目）」标记，由用户自行判断。
- **core provenance 双语**：来源名 / 许可等 provenance 展示文案按 locale 双语提供，界面只显示当前语言。
- **文档同步**：`docs/ONLINE_BOOKS_INTEGRATION.md` §0（新增 §0.6 取数纵深防御 `fetch_ready_ticket_in(registry, ctx, ticket)` 与检索降噪；§0.1 / §0.3 / §0.4 同步四个新能力）、`docs/ROADMAP.md` §8.1 / §8.3（未决项清零，仅保留项目方公开仓库 / 邮箱等待决）、`docs/UI_TRIAGE_CONTRACT.md` §5 新增 S-14…S-17。

## [Unreleased]

### Fixed & Polished (2026-12-18, healing reading audit)

- **Paged reading no longer blanks after a page turn**: in-place paged reflow now dispatches `append`/`prepend` to `epub.js`'s default manager, so crossing a chapter boundary keeps the new iframe instead of clearing the stage (`web/src/reader.ts`). Added a Playwright regression covering scrolled→paged→cross-chapter turns.
- **No permanent horizontal scrollbar under prose**: the continuous stage hides `overflow-x` while still allowing programmatic `scrollLeft` for paged columns; highlights, location and mode switches remain anchored (`web/src/reader.css`, `reader.ts`).
- **Chinese PDF import restored**: Type0/Identity-H PDFs often emit two-byte CIDs as literal strings, not hex; literal strings now decode through the full ToUnicode CMap, with a byte-marker collision removed and a regression test (`crates/core/src/formats.rs`). DOCX imports without core title metadata now use their first H1 as the book title.
- **Reading progress semantics & focus mode**: `<progress>` mirrors explicit ARIA numeric values; entering focus mode clears any open drawer and a subsequent Esc exits focus in one step.
- **Accessibility tree**: reading-tool cards, sidebar ambient capsule/radio/settings triggers, shelf book rows/book menus and companion controls expose button roles and localized names; the reading-tools drawer cards are now reachable by screen readers.
- **English layout**: shortcuts cheat-sheet rows wrap without collisions, sidebar brand fits ("Glow"), built-in author/format names and radio/TTS engine labels localize in English, and AI/sync guidance points to the real Settings tab names.
- **Shelf truth & polish**: the resume card shows the real opening of the current chapter when a verified boundary sits at offset 0 (and still refuses conflicting unverified excerpts); scene art reads at 20% light / 13% dark as a soft watercolour window; fallback covers gain a spine and typographic initial.
- **Reading time, soundscape labels, bookmarks**: ordinary foreground reading now records to `reading_sessions` when leaving the reader, losing focus or closing the window (timer-free, 60-second carry, no double count with the focus timer); mix recipes clear the stale single-track preset and display their localized recipe name; new bookmarks are labeled with chapter and percentage.
- **Quote card & ticket PNGs**: geometric quotation marks replace a missing decorative glyph, seal glyphs use real CJK UI fonts at 600 weight, short excerpts are vertically balanced, and the note callout hugs its content (verified by re-rendered PNGs and unit tests).
- **Research & toolchain**: 9 parallel research briefs + synthesis live in `docs/research/`; global Pi skills `frontend-design` and `ui-ux-pro-max` installed; local Playwright MCP and Chrome DevTools MCP configured and verified with `pi-mcp-adapter doctor` (telemetry/CrUX disabled).

### Added & Improved (2026-12-17, healing radio + UI revamp)

- **Eight new WebGL2 healing scenes** (`web/src/radio/shaders/healing.ts`, `web/src/radio/scenes.ts`): `aurora_veil` 极光帷幕 · `firefly_glade` 萤火林间 · `mist_shafts` 晨雾光束 · `snowfall_hush` 落雪无声 (re-uses the rain pane's persistent wipe mask, so a finger wipes the frost) · `sakura_drift` 樱落 · `ink_wash_hills` 水墨远山 · `tide_lull` 潮汐 · `jellyfish_drift` 深海水母. Every scene is a single full-screen fragment program over the mipmapped backdrop (no new texture, framebuffer or uniform block), with a cheap path for software rasterisers (`lowSpecStage()`), a Canvas2D stand-in, reduced-motion stills that look complete on their own, and a 24 px feather around the lyric card so the text always wins.
- **The effect is the hero again**: the "media-first" doctrine that thinned every scene to a veil over a station picture is reversed. A real picture now yields (dimmed, slightly desaturated, softened by the `mist` slider) while rain drops, embers, fluted glass, point clouds and the new healing scenes render at full strength. This restores the look the rain pane had before the performance work and is the single biggest change in this release.
- **A paused radio keeps breathing**: pausing the audio no longer freezes the stage into a still. The window animates at 45 % time scale and repaints at ~20 fps (audio reactivity is off, the video backdrop stays paused); reduced motion, the freeze toggle, a parked stage and a hidden page still stop everything.
- **GPU back-pressure**: the renderer fences every frame (`fenceSync` + `clientWaitSync`) and never queues a new frame while the previous one is still in the pipeline, so a slow or software rasteriser can no longer accumulate a command backlog that stalls the WebView.
- **Console**: the scene list is grouped (治愈窗景 / 粒子与光) and scrolls on its own, so the sliders stay reachable with 24 presets.
- **Reader ambient light**: a slow window light drifts over the paper edges (`#ambient-light`); the reading column stays untouched and the animation is disabled under reduced motion.

### Fixed

- **Flat radio stage**: station artwork no longer suppresses the scene (see above); the rain pane carries its full drop field, fog and water relief again, `hearth_ember` keeps its plume and hearth wash, `moonlit_caustics` keeps its fluted glass, and the point cloud keeps 72 % of its points.
- **Scene ids** are registered in every place that matters (`RadioSceneKind`, `resolveRadioScene`, `valid_radio_scene`, the console, i18n and the Canvas2D fallback), and the renderer's point-cloud guard now routes any registered single-pass scene away from the dust preset.

### Added & Improved
- **Pure Glass Stage + Glass Chrome (Mineradio-inspired design language)**: The Radio stage is now pure by default — new `pure` backdrop (near-black pane, one soft lamp glow, slow diagonal glass sheen, sub-pixel grain) and the whole chrome (lyric card, right toolbar, FM ribbon, top pills, console, hint) shares one glass recipe with a per-surface inline SVG displacement filter that produces real RGB chromatic dispersion at the bevel (`web/src/radio/glass.ts`). Design/interaction analysis and the licence note live in `docs/MINERADIO_VISUAL_ANALYSIS.md`; no Mineradio code or assets were copied.
- **Point Cloud Stage with 11 Built-In Presets** (`web/src/radio/shaders/pointCloud.ts`, 36,864 instanced additive quads): `dust_particles` 星尘 (sparse field + one slow dust current) · `cover_mosaic` 封面粒子 (the backdrop rebuilt from points on a dimmed stage) · `star_river` 星河 (five crisp ribbons) · `eclipse_halo` 月蚀圣环 · `neon_drizzle` 雨幕霓虹 · `prism_flock` 折光蝶群 · `abyssal_bloom` 深海绽放 · `sonic_topography` 音域回响 · `vinyl_orbit` 唱片 · `tunnel_drum` 滚筒 · `planet` 星球, plus `pure_glass` 虚空. Switching presets morphs the same cloud (~0.9 s, wall-clock based), pointer movement adds parallax and a repulsion ripple, and everything is driven by the audio telemetry. The vinyl and planet presets park themselves left of the lyric card so their focal part is never hidden behind it.
- **Station "Auto" Mapping**: `随台自动` now picks `vinyl_orbit` for 本地磁带电台 (`local-tape-fm`) and `planet` for 深空助眠 (`deep-space-sleep`); custom stations hash across all nine non-media presets (Rust `station_default_scene` and the WebView `SCENE_POOL` stay in lock-step).
- **Preset Card Grid, Hotkeys & Density Tiers**: the console opens with a 2-column grid of 16 scene cards (`auto` + 15 presets, name + one-line description); `[` / `]` cycle scenes, `G` toggles glass dispersion, and particle density has three tiers (细腻 / 均衡 / 节能) persisted in `localStorage`.
- **Low-Spec Doctrine for the Glass**: software rasterisers (SwiftShader / llvmpipe), `prefers-reduced-motion`, a struggling render governor (`renderScale < 0.8`) and the user's own choice all fall back to the plain frosted filter; while the doctrine holds the dispersion toggle is disabled and the pressed state always shows the mode that is really on screen. `getDebugSnapshot().softwareGl` reports the detection.
- **Rain Glass Rewritten as a Faithful "Heartfelt" Port** (`web/src/radio/shaders/rainGlass.ts`): The Radio rain scene now reproduces the Shadertoy classic instead of the previous flat bokeh discs. Lingering beads (`40x40` hashed grid), two scrolling layers of drops that linger, gather and slide (`Saw` timing) with tapered wiped trails and leftover beads, a cheap finite-difference refraction normal, and mip-filtered drop interiors (no sawtooth aliasing at the rim). Fog is a continuous mip-LOD blur that drops, trails and finger wipes cut clean through; the milky veil, grey mist tint and micro-bead noise that made the pane look dirty are gone. Slider mapping: `intensity -> rain amount`, `mist -> fog`, `refraction -> distortion`, with audio only nudging the rain amount (WCAG 2.3.1 safe).
- **Dual-Tone Light Field** stays available as a backdrop, now as two low washes of light over the pure stage's near-black floor with a thin specular seam (light behind smoked glass) instead of two opaque fills; uploaded images / MP4 are shown as authored (no colour cast, no dimming veil). "Clear custom backdrop" and backdrop-load failures now fall back to the pure glass stage.
- **Canvas2D Fallback Parity**: The no-WebGL fallback draws the same pure stage / light field and a simplified point cloud for every preset.

### Fixed
- **Dirty Particle Look**: the old `dust_particles` scene painted the backdrop as 19,200 translucent discs plus large bokeh over the photo; `hearth_ember` and `moonlit_caustics` lost their brown haze, bokeh discs and grey flute bands. All three are now fine additive points / thin filaments on a clean stage, and the fluted-glass refraction of `moonlit_caustics` only engages when a real image or video sits behind the pane (on the pure stage it produced dirty vertical bands).
- **Muddy Fluid Backdrop**: the dual-tone fluid painted two opaque fills, so the glass chrome in front of it turned into a flat tinted slab; it is now a dark light field under the same near-black floor as the pure stage.
- **Console Overlap**: the fx console is vertically centred between the top bar and the FM ribbon instead of covering the top-right pills.
- **Slow-Machine Robustness**: the video backdrop readiness probe grew from 3s to 10s (a blocked main thread no longer discards a valid MP4), software rasterisers draw a thinned point cloud without dispersion (frame time on par with the other scenes), and the first-entry hint stays 5s so it can actually be read. The  Playwright project timeout is 300s for software-GL machines.
- **Black Frame After Governor Resize**: Changing the adaptive render scale cleared the WebGL drawing buffer without repainting; the frame is now redrawn immediately. Extremely slow frames (software GL) converge to a lower scale in a few frames instead of twenty.

### Fixed (2026-12-09, radio stage polish)

- **Upside-down backdrops**: every station / custom image backdrop was uploaded upside down. `UNPACK_FLIP_Y_WEBGL` is ignored for `ImageBitmap` sources, so the flip now happens at decode time (`createImageBitmap(blob, { imageOrientation: 'flipY' })`, with a flipped-canvas fallback). Covered by a new Playwright regression (`station artwork is drawn upright`) that renders a half-white / half-black probe and asserts the top of the stage shows the top of the picture.
- **Media-first stage**: when a real picture or video is the backdrop the artwork is now the hero. The stage is no longer dimmed to 20% behind point presets; the point cloud thins into a sparse veil; `hearth_ember` keeps a low, sparse plume and drops its brown wash; `moonlit_caustics` drops the blocky fluted-glass bands; `rain_glass` carries fewer drops and almost no steam. The lyric card is desaturated into smoked glass instead of a colour smear, and the top pills / FM ribbon stay legible on bright daytime artwork.
- **First click on 电台**: the radio WebView is pre-warmed ~0.9s after launch, and while it warms up the app shows a new-version boot stage instead of the legacy GPUI radio page. The WebView is parked off-screen (never hidden) so revealing it no longer flashes a black frame, and the stage assets are served with `Cache-Control: no-store` so an updated binary can never show a stale page.
- **Chrome harmony**: the FM ribbon is now a slim glass pill with a bare ruler dial, the idle top bar keeps its controls readable, and the pills / ribbon carry a smoked tint plus a soft text shadow.

## [2.1.0] - 2026-12-03

### Added & Improved
- **CJK Typography Clarity & WCAG AA Contrast**: Eliminated sub-11px UI text across the desktop GPUI shell, upgraded font weights/contrast on light themes, made custom theme switcher scrollable, and synchronized full ZH-CN / EN-US localization across theme descriptions, reading spaces, and WebView Zen bar `aria-label`s.
- **Native Micro-Interactions & Focus Ergonomics**: Refined GPUI modal backdrop occlusion (`.occlude()`), pointer tracking scope for companions, and WebView Zen mode focus bars (`inert`/`hidden` outside focus mode, button-only `pointer-events`, edge re-entry reset, `F6`/`Alt+Z` keyboard entry, and `reduced_motion` support).
- **Bridge Contract SSOT & Type Safety**: Single-source-of-truth Rust ↔ TypeScript bridge definitions (`ZenAction`, `search_id`, `cancelled`) generated via `ts-rs`.

### Fixed
- **WebView2 & Reflow Reliability**: Deferred reflows and iframe style injection when the reader WebView is hidden (`document.hidden` / `0x0`), remounted `epub.js` renditions cleanly across `paginated` ↔ `scrolled` mode switches, anchored `ContinuousViewManager` scroll positions on remount, and added transient srcdoc stall recovery.
- **Synchronous Search Cancellation**: Propagated whole-book search cancellation (`search_id` + `cancelled`) from both host commands and reader keyboard turns so the desktop search button re-enables immediately without closing the drawer.
- **CI, Packaging & Smoke Hardening**: Added Linux `.deb` + Windows NSIS installer packaging, deterministic `glow-e2e` loopback/restart integration tests, and dual-path (wide + narrow) Windows native smoke verification.

## [2.0.0] - 2026-11-28

Glow Reading 2.0 is a ground-up evolution into a complete **Local-First Healing Reading Sanctuary** across Windows, macOS, and Linux, backed by SQLite + FTS5, Zero-Knowledge E2EE Sync, multi-format eye-care reflow, and a shared mobile companion FFI core.

### Added

#### Architecture & Local-First Storage (Phase 0)
- **SQLite (WAL) + FTS5 Persistence (`glow.db`)**: Seamless automatic migration from legacy `state.json` (preserving `state.json.v1.bak`), storing books, colored highlights, bookmarks, mood/echo journal entries, reading sessions, and full-text memory index (CJK Bigram + BM25).
- **Strict Secret Isolation (`secrets.json`)**: AI API keys, GitHub sync tokens, and E2EE recovery passphrases stay strictly on-device and never enter `glow.db`, sync snapshots, backups, or diagnostic reports.
- **Compliance & Asset Hygiene**: Removed all third-party IP/brand names, unverified TTS endpoints, and third-party radio URLs in favor of 100% original / verified public-domain content and procedural audio synthesis.
- **Modular Desktop Architecture**: Refactored the desktop GPUI app into focused submodules (`crates/desktop/src/app/*`) and added cross-platform release pipelines (Windows ZIP/NSIS + Authenticode, macOS arm64/x86_64 DMG + Developer ID/Notarization, Linux x64 `.tar.gz`, and `latest.json` update manifest).

#### V1.0 Core Experience (Phase 1)
- **3-Axis Calm Information Architecture & 30s Onboarding**: Gentle first-run guide with theme/soundscape sampling and zero account wall.
- **10-Book Built-In Public Classics Shelf (微光公版馆) + OPDS 1.2**: Ready-to-read classical and original works with mood/category filters, plus OPDS 1.2 open catalog support (Calibre / Komga / Kavita).
- **Margin Footnotes & Cross-Book Memory Recall**: Offline literary/philosophical dictionary (expanded to **112 entries**) + local SQLite FTS5 cross-book memory resonance.
- **Anti-Anxiety Journal, Completion Ceremony & Theme Previews**: Monthly quiet reading calendar (no streak guilt), Cross-Time Rediscovery postcards, HD completion ticket PNG export, journal privacy lock, and safe `.glowtheme` pre-import preview with WCAG contrast check.

#### V1.5 Reading Ecosystem (Phase 2)
- **Pure-Rust Multi-Format Reflow Engine**: Native import for **EPUB, TXT (UTF-8 / GB18030), Markdown, HTML, Word (`.docx`), and PDF (`.pdf`)** with `FlateDecode`, `ToUnicode` CMap, UTF-16BE metadata, **academic two-column layout detection & natural reading-order reflow**, repeated running header/footer stripping, and heading-aware chapter splitting.
- **Slow-Read Inbox**: Distraction-free web article clipper, RSS 2.0 / Atom 1.0 subscriptions, offline curated demo feed, and selective **Weekend Slow-Read Digest** EPUB compiler.
- **Knowledge Export & Custom Covers**: One-click export to **Obsidian Vault**, single-book Markdown, and **Notion CSV**, plus custom book cover replacement.
- **Full ZH-CN / EN-US Bilingual UI**: Instant language switching across shelf, reader, drawers, journal, settings, modals, and WebView selection toolbar.

#### V2.0 Deep Privacy, Resilience & Mobile Core (Phase 3)
- **Zero-Knowledge E2EE Multi-Device Sync**: Lossless 3-way merge (with deletion tombstones) over **GitHub Private Repo** or **Local Sync Folder** (iCloud / OneDrive / Jianguoyun / Syncthing), encrypted locally via `PBKDF2-HMAC-SHA256` (150,000 iterations) + `AES-256-GCM` with 24-character recovery key (`GLOW-XXXX-XXXX-XXXX-XXXX`), sanitized commit messages, and downgrade protection.
- **Local Health Diagnostics & Encrypted Full Backup Center**: `PRAGMA quick_check`, FTS5 index rebuild, `VACUUM` + orphan folder cleanup, portable `.glowbackup` full archive export/lossless restore (auto-encrypted when recovery key is set), and zero-PII sanitized diagnostics `.json`.
- **Mobile Companion C-ABI FFI Bridge (`crates/mobile-ffi`)**: Zero-extra-dependency panic-safe C-ABI + JSON-Envelope library (`rlib` / `cdylib` / `staticlib`) with `include/glow_mobile.h` for iOS (Swift), Android (Kotlin/JNI), and Flutter (`dart:ffi`).
- **Pre-Release Polish**: On-demand quiet update checker (`latest.json`, HTTPS-verified, zero startup nag, zero telemetry), bilingual Keyboard Shortcuts Cheat-Sheet (`Ctrl+/` / `⌘+/` / `F1` / sidebar `?`), and strict `cargo clippy --workspace --all-targets -- -D warnings` CI enforcement.

### Upgrade Notes (from v0.1.5)
- Existing v0.1.5 users keep all books, highlights, and journal notes automatically on first launch (`state.json` is migrated into `glow.db` and backed up to `state.json.v1.bak`).
- Recommended: after upgrading, open **Settings → Local Health Diagnostics & Full Backup Center** to export a `.glowbackup` snapshot and optionally generate a Zero-Knowledge E2EE recovery key.

## [0.1.5] - Initial Desktop Preview
- Initial GPUI Kit + `epub.js` desktop reader prototype with local shelf, themes, ambient soundscapes, and JSON state storage.
