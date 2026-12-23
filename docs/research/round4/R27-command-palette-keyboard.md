# R27 · 命令面板、键盘流与快捷键体系（第四轮增量）

> 轮次：Round 4（增量）｜专题：命令面板 / 键盘流 / 快捷键体系｜口径：**只写旧报告（`round3/R03-reader-interaction-details.md` 等）没覆盖的事实、更细的数字、没被覆盖的角度、可直接落地的规格**；旧结论不重述（R03 已记的 Thorium 快捷键表、Apple Books 翻页、Thorium「我在哪」格式本轮只在冲突分析里引用，不复述）。
> 证据分级：**官方文档** ＞ **一手源码** ＞ **评测** ＞ **社区反馈** ＞ **推断**。凡「建议值」一律显式标注，不冒充行业事实。
> **检索限制（如实记录）**：① 本轮 `web_search`（Exa / Tavily）**全程 429 / 无 key**，一次都没跑成；`source_check` 亦因同一原因返回 `missing-evidence`（confidence 0.20），**本轮未使用 source_check**，所有决策关键结论改为 `fetch_content` 直取原始页面逐条核对；② 因此 **Linear / Raycast / Superhuman / Things 3 / Arc / 微信读书网页版 / Apple Books macOS / Obsidian / Readwise Reader 的面板数值（宽、圆角、阴影、行高、键帽尺寸）本轮一条都没取到**，报告中凡涉及这些产品的地方一律写「待核实」，不编造；③ Apple HIG（`developer.apple.com/design/human-interface-guidelines/keyboards`）为 JS 渲染、Zotero 旧路径 `zotero.org/support/shortcuts` 404（改用 `zotero.org/support/kb/keyboard_shortcuts` 成功）、Obsidian help 页无法抽取、Arc 帮助中心 403、Linear `docs/shortcuts` 与 `docs/keyboard-shortcuts` 均 404、Readwise 帮助中心只返回 JS 壳；④ 本轮**只读代码与文档**，未运行任何构建 / 测试；行号为区间估计（函数名与代码片段为直证）。

---

## 摘要（5 条可执行）

1. **GPUI 自带三件本项目还没用的按键基础设施：`Keystroke::display(os)`（按宿主 OS 渲染键帽）、`KeybindingKeystroke` 的 Windows 显示键（`ctrl-@` 必须显示成 `Ctrl+Shift+2`）、`Keystroke::is_ime_in_progress()`（IME 未完成判定）。** 现状是手写 `"Ctrl"` / `"⌘"`（`cfg!(target_os)`）与整串 `"Ctrl + K"` 键帽。把这三件接上，键帽与「实际生效的键」就不可能再对不上。**成本小、风险低、证据为一手源码。**
2. **`Alt+M` 在本项目内部已经自相矛盾：DESIGN §1.2 与 `bindings()` 里它是「展开侧栏」，DESIGN §4.1 v2.5 里它是「选区成立时把焦点送进微墨条」。** 这是同一键两个语义、且两个入口分居宿主与正文。必须按「正文是否有活动选区」分流并写进规格，否则键盘用户要么打不开侧栏、要么无法用键盘划线。
3. **命令面板的匹配与导航可以一次升级到位，且有一手源码可抄：** cmdk 的 `command-score` 常量表（连续匹配 1.0 / 空格跳词 0.9 / 非空格跳词 0.8 / 跳字 0.17 / 换位 0.1 / 跳过惩罚 0.999 / 大小写 0.9999 / 距首 0.9 / 未写完 0.99）、分组按「组内最高分」排序、未分组项置顶、`Home/End`、`Alt+↑↓` 跳组、`Esc`/空查询 `Backspace` 退子页、指针**移动**才改选中、IME 守卫 `isComposing || keyCode === 229`。现状是 `to_lowercase().contains()` 子串 + 只有 ↑/↓。
4. **阅读器快捷键的「官方共识」可以拿 Zotero 官方表直接对齐**（EPUB/snapshot 阅读器）：`Space`/`Shift+Space` 翻页、`Home/End` 书首书末、`Alt+←/→` 历史后退前进、`Ctrl+=`/`Ctrl+-`/`Ctrl+0` 字号、`Ctrl+G`/`Ctrl+Shift+G` 查找下一处/上一处、`Ctrl+Alt+1/2/3` 从选区建高亮/下划线/笔记、`Shift+←/→`（加 `Alt` 逐词）扩展批注、Read Aloud 用 `R`/`L` 起读、`Space` 播放暂停、`←/→` 上下句、`Alt+←/→` 上下段。微光现在只有其中约 1/5。
5. **中文输入法是本项目最大的未验证风险面。** Microsoft Q&A（learn.microsoft.com 域）记录 Windows 11 默认用 `Ctrl+Shift` 在输入语言间切换、且 `Ctrl+Shift+C` 这类三键组合**也会**触发切换；Notion 官方帮助页也专门提示「Windows 上 `Ctrl+Shift` 可能已被系统占用」。本项目已把「我在哪」放在 `Shift+Ctrl+K`、把目录类操作放在 `Ctrl+Shift+N`（Thorium 方案）——**上线前必须在装了中文输入法的真机上逐键实测**，并为每个 `Ctrl+Shift+X` 准备一个不含 Shift 的备选键。

---

## 关键发现

### A. 平台层：GPUI 的按键模型（本轮最大增量，全部一手源码）

1. **`Keystroke` 只有三个字段，且 `key` 与 `key_char` 语义不同。** `Keystroke { modifiers, key: String, key_char: Option<String> }`；`key` 是「键帽上印的字符」（`option-s` 的 `key` 是 `"s"`；泰文等无 ASCII 键的布局给 ASCII 等价字符 `q`，实际打出的字符在 `key_char`），`key_char` 是「这次按键本可打出的字符」（`s`→`"s"`，`option-s`→`"ß"`，`cmd-s`→`None`）。**来源**：<https://docs.rs/gpui-pre/0.3.11/x86_64-unknown-linux-gnu/src/gpui/platform/keystroke.rs.html>（`gpui-kit =0.9.0` 依赖的 gpui-pre 0.3.11）｜**一手源码**｜**高**。
2. **`should_match()` 在 Windows 上有一条特殊规则：无修饰键的绑定会被「打出的字符」命中。** 源码注释：「On Windows, if key_char is set, then the typed keystroke produced the key_char」，此时若 `target.key == key_char && target.modifiers == Modifiers::none()` 即匹配。**来源**：同上（`should_match`，行 100–110）｜**一手源码**｜**高**。**推断**：这意味着「裸字母键绑定」在 Windows 上会被 IME/布局改写后的字符命中——微光目前没有裸字母绑定（除 `left/right/pageup/pagedown` 等非打印键），但**任何未来新增的单键命令都必须先过这条规则**。
3. **`is_ime_in_progress()` 的判定范围比想象窄。** 实现是 `key_char.is_none() && (is_printable_key(&key) || key.is_empty()) && !(platform || control || function || alt)`。而 `is_printable_key()` 的排除表是 `f1–f35 / backspace / delete / left / right / up / down / pageup / pagedown / insert / home / end / back / forward / escape`——**`tab` / `enter` / `space` 不在排除表里**。**来源**：同上（行 254–263、422–474）｜**一手源码**｜**高**。**推断（重要）**：这个方法**不能**用来守卫面板的 `↑/↓`（`up/down` 被判为非打印键，`is_ime_in_progress()` 恒为 false），它只对「可打印键且无 ctrl/alt/cmd/fn」有效；`enter` 反而在覆盖范围内。
4. **`KeyDownEvent` 带 `prefer_character_input`，文档直指 AltGr。** `KeyDownEvent { keystroke, is_held, prefer_character_input }`；`prefer_character_input`：「Whether to prefer character input over keybindings for this keystroke. In some cases, like AltGr on Windows, modifiers are significant for character input.」**来源**：<https://docs.rs/gpui-kit/0.9.0/gpui_kit/struct.KeyDownEvent.html>｜**官方文档（docs.rs，锁定版本）**｜**高**。**对照微光**：`command_palette_modal` 的 `capture_key_down` 只读 `event.keystroke.key`，**没有**读 `prefer_character_input` 与 `is_held`。
5. **键帽渲染有官方入口，且 Windows 必须走 `KeybindingKeystroke`。** `Keystroke::display(os) -> KeystrokeDisplay`；`display_modifiers` / `display_key` 的映射为：control→`^`(mac)/`ctrl-`，alt→`⌥`/`alt-`，platform→`⌘`/`⊞`(Windows)/`❖`(Linux)，shift→`⇧`/`shift-`；`display_key` 对 mac 把 `backspace/up/down/left/right/tab/escape/shift/control/alt/platform` 映射成 `⌫ ↑ ↓ ← → ⇥ ⎋ ⇧ ⌃ ⌥ ⌘`，单字符键统一大写，其余原样输出。`KeybindingKeystroke` 在 Windows 上另有 `display_modifiers` / `display_key`：文档举例 `ctrl-@` 的 `inner.modifiers = control`、`display_modifiers = control_shift`、`inner.key = "@"`、`display_key = "2"`。**来源**：同发现 1（行 725–784、355–384）｜**一手源码**｜**高**。**结论**：**手写 `"Ctrl"` / `"⌘"` / `"Ctrl + K"` 一定会在非 US 布局或 Windows 显示键场景下与实际生效的键不符**。
6. **GPUI 原生支持多段（chord）绑定与「解绑」。** `PendingInputStatus`（`keystrokes()` 返回已输入的键序列 + 超时状态）说明存在多段键绑定机制；`Unbind` 是「Action with special handling which unbinds later bindings for the same keystrokes when they dispatch the named action, regardless of that action's context」；`KeyBindingContextPredicate` 是上下文判定语言；`InputPreference { CharacterInput, KeyBindings }` 决定「这次按键优先打字还是优先键位」。**来源**：<https://docs.rs/gpui-kit/0.9.0/gpui_kit/>（`PendingInputStatus` / `Unbind` / `KeyBindingContextPredicate` / `InputPreference` 条目）、<https://docs.rs/gpui-kit/0.9.0/gpui_kit/enum.InputPreference.html>｜**官方文档**｜**高**。**推断**：微光若要做「`Ctrl+K` 之后再按一个键」的二级命令（VS Code 式 chord）或「面板打开时屏蔽根绑定」，不需要自己造轮子，但**本轮未核 `KeyBinding::new("secondary-k", ..)` 是否可用**（`Keystroke::parse` 对 `secondary-` 在未给 OS 时直接返回 `InvalidKeystrokeError`，见源码行 158–161）。
7. **`Keystroke::parse` 的语法细节会直接影响绑定写法。** 语法 `[ctrl-][alt-][shift-][cmd-][fn-]key[->key_char]`；单个大写 ASCII 字符会被转成 `shift` + 小写；`cmd`/`super`/`win` 都映射到 `platform`；修饰键本身可以当键（`shift`/`control`/`alt`/`platform`/`function`）。**来源**：同发现 1（行 115–238）｜**一手源码**｜**高**。**对照微光**：`bindings()` 用 `#[cfg(target_os = "macos")]` 复制一份 `cmd-*` 绑定——功能等价，但**键帽渲染必须知道「同一个动作在不同 OS 有不同绑定」**，否则速查表会出现「Windows 显示 Ctrl、macOS 显示 ⌘」之外的第三种错位（见发现 5 的 Windows 显示键问题）。

### B. 命令面板：可抄的一手实现（cmdk）

8. **cmdk 的评分常量表（`command-score`）是可直接移植的数值规格。** `SCORE_CONTINUE_MATCH = 1`、`SCORE_SPACE_WORD_JUMP = 0.9`、`SCORE_NON_SPACE_WORD_JUMP = 0.8`、`SCORE_CHARACTER_JUMP = 0.17`、`SCORE_TRANSPOSITION = 0.1`、`PENALTY_SKIPPED = 0.999`、`PENALTY_CASE_MISMATCH = 0.9999`、`PENALTY_DISTANCE_FROM_START = 0.9`、`PENALTY_NOT_COMPLETE = 0.99`；间隙字符集 `/[\\\/_+.#"@\[\(\{&]/`，空格词集 `/[\s-]/`；输入先 `toLowerCase()` 并把空格类字符统一成空格；`aliases` 以 `value + ' ' + aliases.join(' ')` 参与评分。**来源**：<https://raw.githubusercontent.com/pacocoursey/cmdk/main/cmdk/src/command-score.ts>｜**一手源码**｜**高**。**对照微光**：`filtered_palette_commands` 是 `to_lowercase().contains()` 的五路或运算，**无评分、无排序、无别名参与排序**（`keywords` 只做 `contains`）。
9. **cmdk 的排序规则：条目按分降序、组按「组内最高分」降序、未分组条目被推到最顶。** 源码 `sort()`：先对有效条目按 score 降序，再把有分组的条目插回各自组容器，最后把各组按 max score 降序重排；并注明「Sort items within groups to bottom / Sort groups to bottom (pushes all non-grouped items to the top)」。**来源**：<https://raw.githubusercontent.com/pacocoursey/cmdk/main/cmdk/src/index.tsx>｜**一手源码**｜**高**。
10. **cmdk 的键盘全集（现状微光只有其中 2 项）。** `↓/↑` 逐项（`loop` 属性控制是否环绕）；`Meta+↓/↑` 跳到末/首项；`Alt+↓/↑` 跳到下/上一**组**；`Home`/`End` 首/末项；`Enter` 触发选中项；`vimBindings`（默认 `true`）提供 `Ctrl+N`/`Ctrl+J` 下一项、`Ctrl+P`/`Ctrl+K` 上一项；**没有** `PageUp/PageDown` 处理。**来源**：同上（`onKeyDown` 分支）｜**一手源码**｜**高**。**冲突提醒**：`Ctrl+K` 在微光是面板开关，因此**必须显式关掉 vim 绑定或改键**，不能照抄。
11. **cmdk 的 IME 守卫写法：`const isComposing = e.nativeEvent.isComposing || e.keyCode === 229; if (e.defaultPrevented || isComposing) return;`** 注释直接引用 W3C UI Events 的 keydown keyCode 229 判定与 MDN 的 `CompositionEvent.isComposing`。**来源**：同上｜**一手源码**｜**高**；<https://developer.mozilla.org/en-US/docs/Web/API/KeyboardEvent/isComposing>（规范锚点 `#dom-keyboardevent-iscomposing`）｜**官方文档**｜**高**（MDN 页面本身只给规范链接与兼容性，未展开 229 的语义）。
12. **cmdk 的「子页」约定：`Esc` 退上一页；查询为空时 `Backspace` 也退上一页。** 官方 README 的 nested items 示例：`if (e.key === 'Escape' || (e.key === 'Backspace' && !search)) { setPages(pages.slice(0, -1)) }`。**来源**：<https://raw.githubusercontent.com/pacocoursey/cmdk/main/README.md>｜**一手源码**｜**高**。**对照微光**：面板无子页概念，`Esc` 直接关闭；`run_palette_command` 里已经有「先过锁和权限 → 再切宿主页 → 最后开目标」的跳转逻辑（`Action::ToggleCompanion / ToggleTtsDrawer / Focus` 先 `Page(Reader)`，`ShelfTab(_)` 先 `Page(Shelf)`），**这正是子页语义的雏形，但界面没有面包屑也没有 Esc 分层**。
13. **cmdk 的指针选中用 `onPointerMove`（不是 hover / enter），且列表滚动用 `scroll-padding-block: 8px`。** 条目 `onPointerMove={... select()}`；README 的列表 CSS 建议 `[cmdk-list]{ scroll-padding-block-start: 8px; scroll-padding-block-end: 8px; }`，并说明 `--cmdk-list-height` 变量用于动画高度（`transition: height 100ms ease`）；FAQ 写明无虚拟化、**2,000–3,000 条以内性能良好**。**来源**：README 与 `index.tsx`｜**一手源码**｜**高**。**对照微光**：行 `on_click` 直接执行（没有 hover 改选中），`palette-list` 用 `track_scroll` + `scroll_to_item`，无 `scroll-padding`。
14. **cmdk 的「选中项滚入视口」会连带把组标题滚进来。** `scrollSelectedIntoView()`：若选中项是其父容器首个子元素，先 `group.querySelector('[cmdk-group-heading]').scrollIntoView({block:'nearest'})`，再 `item.scrollIntoView({block:'nearest'})`。**来源**：`index.tsx`｜**一手源码**｜**高**。**推断**：一旦微光给面板加分组，就必须照抄这条，否则选中组内第一项时组标题会被滚出视口。
15. **cmdk 的语义结构（可直接作为原生侧的 ARIA 对照）：** `Input` 是 `role="combobox"` + `aria-autocomplete="list"` + `aria-expanded={true}` + `aria-controls={listId}` + `aria-activedescendant={selectedItemId}`；`List` 是 `role="listbox"` + `aria-activedescendant`；`Item` 是 `role="option"` + `aria-selected`；`Group` 是 `role="presentation"` + 内层 `role="group"` + `aria-labelledby`；`Separator` **在查询非空时自动隐藏**；`Empty` 在 `filtered.count === 0` 时渲染。**来源**：`index.tsx`｜**一手源码**｜**高**。
16. **APG combobox 的键盘约定（与 cmdk 互补，官方）：** 焦点始终留在输入框，用 `aria-activedescendant` 在列表里移动辅助技术焦点；`↓` 进入列表（若已自动选中一项则落在其后一项）、`↑`（可选）到末项；`Esc` 关闭弹层（可选：弹层已隐藏时清空输入）；`Enter` 接受选中项；`Alt+↓`（可选）只展开不移动焦点、`Alt+↑`（可选）关闭并把焦点还给输入框；**弹层及其后代不进 Tab 序**；列表内 `→/←` 在可编辑 combobox 中把焦点还给输入框并移动光标；`Home/End`（可选）在可编辑时优先服务输入框光标。APG 还特别提醒：「IMPORTANT: Ensure JavaScript does not interfere with browser-provided text editing functions by capturing key events for the keys used to perform them.」**来源**：<https://www.w3.org/WAI/ARIA/apg/patterns/combobox/>｜**官方文档**｜**高**。**对照微光**：面板把焦点放在 `Input`、用 `capture_key_down` 拦 `↑/↓`——方向正确；但 `Home/End` 目前会落到输入框（正确），而 `PageUp/PageDown` 会被根绑定接走（见差距表）。

### C. 阅读器快捷键的官方共识（Zotero / VS Code / Notion）

17. **Zotero 官方阅读器（PDF / EPUB / snapshot）快捷键全表——本轮最有价值的一手对照。** 导航：`Space`/`PgDn` 下滚或下一页、`Shift+Space`/`PgUp` 上滚或上一页、EPUB 下 `↓`/`→` 下一页、`↑`/`←` 上一页、`Home`/`End` 到文档首/末、`Ctrl+Alt+G` 聚焦「跳到页」框、`Alt+←`（Linux 另 `Ctrl+[`）后退、`Alt+→` 前进。缩放：`Ctrl++`/`Ctrl+=` 放大、`Ctrl+-` 缩小、`Ctrl+0` 复位。查找：`Ctrl+F`、`Ctrl+G` 下一处、`Ctrl+Shift+G` 上一处。批注工具：`Alt+1` 高亮、`Alt+2` 下划线、`Alt+3` 笔记、`Alt+4`（EPUB/snapshot）循环到下一个批注颜色；`1`–`8` 在工具激活时选颜色。从选区建批注（EPUB/snapshot）：`Ctrl+Alt+1/2/3` = 高亮/下划线/笔记。扩展批注：`Shift+←/→`（加 `Alt` 逐词、`Ctrl+Shift` 调起点）。删除批注 `Del`/`Backspace`、撤销 `Ctrl+Z`、重做 `Ctrl+Shift+Z`、`Esc` 取消选择/关闭弹层。**来源**：<https://www.zotero.org/support/kb/keyboard_shortcuts>｜**官方文档**｜**高**。
18. **Zotero 9 的 Read Aloud 键位（与微光听书直接同构）：`R` 或 `L` 从当前位置/选区开始朗读；`Space` 播放/暂停；`←/→` 上一句/下一句；`Alt+←/→` 上一段/下一段；`H`/`U` 给当前段落加高亮/下划线；批注后 `Enter` 或 `Escape` 关闭、`Del`/`Backspace` 删除、`Ctrl+←/→` 按句扩展、`1`–`8` 设色；并注明「批注立即保存，弹层会在短时间后自行关闭」。**来源**：同上｜**官方文档**｜**高**。**推断**：微光听书期间 `←/→` 已被全局绑定成翻页，**必须像 Zotero 一样在听书激活时改义**，并在速查表里单列「听书期间」一节。
19. **Zotero 的重映射范围是「部分」而非全部，且入口在偏好设置里。** 官方原话：「Note that the Shortcuts pane of the Zotero preferences allows you to change **some** of these keyboard shortcuts.」并指向 Zutilo 插件补齐其余。**来源**：同上｜**官方文档**｜**高**。**推断**：微光若做重映射，应先做「少数高频键可改」而不是全量 keymap 编辑器（与治愈定位和 0 FPS 预算一致）。
20. **Zotero 用 `Alt+F10` 把焦点跳到工具栏。** 笔记编辑器小节：`Focus/jump to toolbar = Alt+F10`（Windows/Linux 与 macOS 同）。**来源**：同上｜**官方文档**｜**高**。**对照微光**：DESIGN §4.1 v2.5 已用 `Alt+M` / `Shift+F10` 把焦点送进微墨条——`Shift+F10` 与 APG 的「上下文菜单」键同键（Windows 上 `Shift+F10` 是系统上下文菜单键），**在 WebView2 里可能被浏览器默认菜单截走，需实测**。
21. **Zotero 自身存在 `Ctrl+Shift+K` = Quick Search、`Ctrl+F` = Quick Search、`Ctrl+Shift+A` = 复制引文。** **来源**：同上｜**官方文档**｜**高**。**冲突价值**：微光把「我在哪」放在 `Shift+Ctrl+K`（DESIGN §3.2 v2.5），与 Zotero 的快速搜索同键——**跨产品肌肉记忆冲突**，读者若同时用 Zotero 会误触。
22. **VS Code 官方：命令面板 = `Ctrl+Shift+P` 或 `F1`（`workbench.action.showCommands`）；`Ctrl+P` 快速打开；`Ctrl+T` 全部符号；`Ctrl+G` 跳行；「Quick Input 里后退」= Windows `Alt+←`（`workbench.action.quickInputBack`）。** **来源**：<https://code.visualstudio.com/docs/reference/default-keybindings>｜**官方文档**｜**高**。**推断**：`Alt+←` 在 quick input 里是「退一层」，与 cmdk 的 `Esc` 退子页同义——**面板子页的退路应同时支持 `Esc` 与 `Alt+←`**（后者在 Windows 上与阅读历史后退同键，必须按上下文分流）。
23. **VS Code 的 chord 机制是官方的：`Ctrl+K` 之后接第二个键（`Ctrl+K Ctrl+S` 打开键盘快捷键编辑器、`Ctrl+K Ctrl+K` 打开「Define Keybinding」录制控件）。** **来源**：<https://code.visualstudio.com/docs/configure/keybindings>｜**官方文档**｜**高**。**推断**：微光已有 `Ctrl+K` 面板，**天然具备做 chord 的位置**（面板关闭后 1.5s 内接第二个键），但要按 0 FPS 要求实现为「按下即定时、到期注销」，不得自调度轮询。
24. **VS Code 的键位匹配模型与显示模型是分离的，且明确支持「布局无关」绑定。** 官方：「The keyboard shortcuts match your current keyboard layout」；「Keys are string representations for virtual keys and do not necessarily relate to the produced character」；界面按当前系统布局渲染键帽；`keybindings.json` 里用**扫描码**写布局无关绑定，例如 `{ "key": "cmd+[Slash]", ... }`，可接受的扫描码含 `[F1]`–`[F19]`、`[KeyA]`–`[KeyZ]`、`[Digit0]`–`[Digit9]`、`[Backquote] [Minus] [Equal] [BracketLeft] [BracketRight] [Backslash] [Semicolon] [Quote] [Comma] [Period] [Slash]`、`[ArrowLeft] [ArrowUp] [ArrowRight] [ArrowDown]` 等；`when` 子句做上下文判定；`"-command"` 移除某条规则、空命令字符串表示禁用。**来源**：同上｜**官方文档**｜**高**。**推断（重要）**：微光的 `bindings()` 用 `"ctrl-k"` 这类**字符键名**，在 Dvorak / AZERTY / 非 US 布局上可能既不触发也不显示正确；GPUI 的 `Keystroke::parse` 不支持 `[Slash]` 扫描码语法（见发现 7），因此**布局无关只能靠 `KeybindingKeystroke::new_with_mapper` / `PlatformKeyboardMapper` 路径**，本轮未核 gpui-kit 0.9.0 是否暴露。
25. **Notion 官方：`cmd/ctrl + K`（或 `cmd/ctrl + P`）打开搜索/跳到最近页面；但「选中文本时 `cmd/ctrl + K` 是加链接」——同一键按上下文两义。** 官方还写明：`cmd/ctrl + /` 是「编辑/更改选中块」的命令菜单（顶部带文本框）；`esc` 用于取消 `@` 菜单与 `/` 菜单（「Handy if you're just trying to use a / in your writing」）；「工作区切换器把每个工作区的快捷键印在名字旁边」；并自陈「These instructions are for English/QWERTY keyboards, but internationalization is on the roadmap!」。**来源**：<https://www.notion.com/help/keyboard-shortcuts>｜**官方文档**｜**高**。**三条可直接用的结论**：① 上下文两义键必须在速查表里按上下文分列；② 「把快捷键印在入口旁边」是可发现性的官方做法；③ 连 Notion 都承认非 QWERTY 未做——微光若做布局无关键帽，是**差异化而非补课**。

### D. 中文输入法与系统占用（本轮新增风险面）

26. **Windows 11 默认用 `Ctrl+Shift` 在输入语言之间切换，且三键组合（`Ctrl+Shift+C`）也会触发切换。** Microsoft Q&A（learn.microsoft.com 域，2024-09-10 提问 + 同日回答，200+ 人标记有用）：用户报告「pressing Ctrl+Shift still switches between these keyboard layouts… The issue is particularly problematic when using WSL and performing actions like copying text (Ctrl+Shift+C), as it causes unintended layout switches」；回答给出关闭路径：设置 → 时间和语言 → 输入 → 高级键盘设置 → 输入语言热键 → 「在输入语言之间」→ 更改按键顺序 → 两项都设为「未分配」。**来源**：<https://answers.microsoft.com/en-us/windows/forum/all/how-to-disable-ctrlshift-shortcut-for-switching/4fa07ac4-afca-492e-9d06-62100042b4b6>｜**社区反馈（微软域）**｜**中**（现象描述具体、可复现路径为官方设置项；但为社区问答，非产品文档）。
27. **Notion 官方帮助页也把 `Ctrl+Shift` 标为「可能已被系统占用」，并外链到同一篇微软问答。** 原文：「Note: Windows machines might have `ctrl` + `shift` bound already by another function - learn more here.」**来源**：同发现 25｜**官方文档（第三方产品对系统的判断）**｜**中高**。
28. **本项目的 `Ctrl+Shift+X` 家族现状：** `Shift+Ctrl+K`（「我在哪」，DESIGN §3.2 v2.5，正文侧实现）与 R03 建议的 `Shift+Ctrl+N`（目录聚焦最近标题）、`Shift+Ctrl+P`（跳页）全部落在这一族。**证据类型**：本仓库 DESIGN.md + `bindings()` 直证｜**高**。**结论**：**每个 `Ctrl+Shift+X` 必须配一个不含 Shift 的备选键，并做中文输入法真机实测**。`Ctrl+Space`（中文输入法常见的中/英切换）**本轮未取到官方出处，标记待核实，但在规格里一律禁用**。

### E. 中文检索的可用积木

29. **`pinyin` crate 0.11.0（MIT，mozillazg）默认开启 `plain / with_tone / with_tone_num / with_tone_num_end / heteronym`，即多音字展开是默认能力。** crates.io 元数据：`default_version 0.11.0`、`license MIT`、`downloads 1,426,585`、`recent_downloads 448,861`、2026-01-01 发布、crate 体积约 350 KB。**来源**：<https://crates.io/api/v1/crates/pinyin>｜**官方数据（crates.io API）**｜**高**。**推断**：面板的「拼音 / 首字母」匹配可以用它生成 `无声调全拼` 与 `首字母串` 两条别名，再交给 command-score 评分；`heteronym` 解决「银行 / 行走」这类多音字。**注意**：`AGENTS.md` §6.2 只禁止 `npm install`；新增 Rust 依赖仍需单独立项，且要过 `cargo clippy --locked` 门禁（`--locked` 意味着必须同步改 `Cargo.lock`，属「改配置」，需主会话批准）。
30. **模糊匹配有两条成熟路径：`nucleo-matcher` 0.3.1（MPL-2.0，helix-editor，12,776,958 下载，默认开 `unicode-normalization / unicode-casefold / unicode-segmentation`）与 `fuzzy-matcher` 0.3.7（MIT，42,838,279 下载，最后更新 2020-10-04）。** **来源**：<https://crates.io/api/v1/crates/nucleo-matcher>、<https://crates.io/api/v1/crates/fuzzy-matcher>｜**官方数据**｜**高**。**建议**：面板只有 40–60 条命令，**直接照抄 cmdk 的 `command-score` 常量表自实现 60 行即可**，不必引依赖（避免 MPL-2.0 的文件级 copyleft 与新增依赖审批）；`fuzzy-matcher` 已 6 年未更新，不建议新引入。

---

## 可直接落地的规格

> 表中「建议值」= 本项目建议（非行业事实）；「官方」= 有上表来源支撑；「现状」= 本轮只读核对所得。

### S1 命令面板规格 v2（数值级）

| 项 | 规格 | 依据 / 现状 |
|---|---|---|
| 面板宽 | `min(560px, 100vw − 32px)`（现状固定 `w(560.)` + `max_w_full`） | 现状 + 建议值 |
| 面板顶距 | `clamp(48px, 12vh, 96px)`（现状 `pt(64.)`） | 建议值 |
| 面板圆角 | **8px**（现状 `rounded_2xl`，实际像素值待核） | DESIGN §2.2「纸面圆角 6–8px」为**硬约束**；若 `rounded_2xl` > 8px 则属**需修订规格或改实现** |
| 面板边框 / 阴影 | 1px `border_strong` + 一层低强度投影（外侧纸角暖晕 ≤ 4% 属 §2.2 既有材质）；**禁止发光投影、渐变堆叠** | DESIGN §2.2 / AGENTS §1.3 |
| 遮罩 | `modal_scrim` 的 α 降到 0.30（现状已改），点击遮罩关闭、滚轮与右键被 `stop_propagation` 阻断（现状已具备） | 现状直证 |
| 内边距 / 区块间距 | 16px / 12px（现状 `p_4` + `gap_3`） | 现状 |
| 输入行 | 高 40px；左侧**不再放 "Ctrl" 键帽**（现状放），改为 16px 搜索图标 + 占位符；右侧关闭钮 32×32（现状 `Button ghost` + `accessibility_label`） | 建议值；关闭钮已有可访问名称，保留 |
| 输入框字号 / 占位符 | 14px / ≤ 28 字，只显示当前语言 | DESIGN §2.3 |
| 行高 | **52px 固定**（标题 14/500 + 描述 12.5/400 + 行内间距 2px + 上下内边距各 8px + 1px 边框），`flex_shrink_0` 不压缩 | 现状 `min_h(36.)` + `py_2`；`modals.rs` 末尾 ui-test 断言 `row_h >= 52.0` 并要求「列表高度 < 内容总高」 |
| 行圆角 | **6px**（现状 `rounded_xl`） | DESIGN §2.2 |
| 行内边距 | 左右 12px（现状 `px_3`），图标 16px、图标与文字间距 12px（现状 `gap_3`） | 建议值 |
| 选中态 | 底 = `accent` 12% + **左侧 2px `accent` 竖线**（形状提示，不只靠颜色）；**hover 改用 `text` 6% 底**，不再用 accent | 建议值；现状选中 0.16 / hover 0.18 **几乎同色**，鼠标经过时无法分辨「选中」与「悬停」 |
| 右侧键帽 | **每行常显该命令的全局快捷键键帽**（无则不显示）；`Enter` 键帽移到页脚 | 建议值；现状仅选中行显示一个 `Enter` chip |
| 分组 | 6 组：阅读 / 主题空间 / 声景与听书 / 电台 / 手账与仪式 / 系统与同步；组标题 12px `muted`、组间距 8px、组间 1px `text` 12% 结构线；**查询非空时只显示有命中的组** | 建议值 + cmdk 官方语义（发现 9、15） |
| 列表最大高 | `min(360px, 50vh)`（现状 `max_h(360.)`）；`scroll-padding-block: 8px` | 建议值 + cmdk 官方 CSS（发现 13） |
| 选中项滚入视口 | `scroll_to_item`；**若选中项是组内首项，先把组标题滚入视口** | cmdk 官方（发现 14） |
| 空态 | 一行文案 + 3 个可执行建议词（「主题」「声景」「静读」） | 现状已有一行文案；建议词为建议值 |
| 页脚提示 | 键帽 chips：`↑` `↓` 选择 · `Enter` 执行 · `Esc` 关闭 / 退子页 · `Tab` 不移动焦点 | 现状是一行纯文本「↑ / ↓ 选择 · Enter 执行 · Esc 或点击空白处关闭」 |
| 匹配归一 | 查询与候选都做 `NFKC` + `trim` + 小写 + 连续空白折叠；全角字母数字归一为半角 | 建议值；现状只有 `trim().to_lowercase()` |
| 匹配三级 | ① 精确子串（分 1.0）② command-score 常量表（发现 8）③ ASCII 查询时额外匹配**无声调全拼**与**首字母串**（多音字全展开） | 建议值；依据 cmdk 源码 + `pinyin` crate |
| 别名 | 现有 `keywords` 字段保留，**补中文同义词**：护眼→暖光、夜读→夜间主题、朗读→听书、目录→toc、备份→导出、锁→私密 | 建议值 |
| 排序 | 分数降序 → 同分按「最近使用」→ 再按固定顺序；未分组项置顶、组按组内最高分排序 | cmdk 官方（发现 9） |
| 最近使用 | 内存会话内 `Vec<命令 id>`，上限 **8**，不进 `state.json`、不升状态版本、不参与同步 | 建议值（与 §5「不新增持久化面」一致） |
| 键盘 | `↑/↓` 逐项（环绕，现状已有）；`Home/End` 首末；`PageUp/PageDown` 跳 5 项；`Alt+↑/↓` 跳组；`Enter` 执行；`Esc` 关闭（**有子页时退子页**）；`Tab/Shift+Tab` **不移动焦点**（焦点留在输入框）；**禁用 `Ctrl+K` 作为 vim 上移**（它是面板开关） | cmdk 官方（发现 10）+ APG（发现 16） |
| 指针 | 只在**指针移动**时改选中（不是 hover/enter）；点击执行；指针离开列表不清选中 | cmdk 官方（发现 13） |
| IME 守卫 | `capture_key_down` 首行：`if event.keystroke.is_ime_in_progress() || event.prefer_character_input { return; }`；`Enter` 只认 `InputState` 的 `InputEvent::PressEnter`（现状已是） | GPUI 源码（发现 3、4）+ 现状 |
| 面板打开时的根绑定 | 面板打开期间**必须屏蔽** `pageup/pagedown/left/right/ctrl-f/ctrl-o/alt-m`（现状只 `stop_propagation` 了 `↑/↓`） | 见差距表 G-2 |
| 预览区 | **不做常驻预览区**；保留每行描述行作为「后果提示」 | 与 §1.2「零常驻 chrome」一致 |
| 动效 | 打开 140ms 淡入（`--ease-out`）、关闭 100ms 淡出（`--ease-exit`）；只动 `opacity` / `transform`；减动时 ≤ 100ms 淡入或立即呈现；列表高度**不做**动画（避免 `height` 逐帧） | DESIGN §6.3 v2.5 令牌表；cmdk 的 `transition: height` **不采用** |

### S2 阅读器快捷键全集（建议键位 · 冲突分析 · 中英键帽）

> 「现状」列中 ✅ = `bindings()` 或 DESIGN 已登记；⬜ = 未实现；⚠ = 已登记但存在冲突。
> 键帽写法按 GPUI `KeystrokeDisplay`：Windows/Linux 写 `Ctrl` `Alt` `Shift`，macOS 写 `⌃` `⌥` `⇧` `⌘`，方向键 macOS 写 `↑ ↓ ← →`。

**A. 全局（宿主页，任何页面）**

| 动作 | Windows / Linux | macOS | 现状 | 冲突与依据 |
|---|---|---|---|---|
| 打开/关闭命令面板 | `Ctrl` `K` | `⌘` `K` | ✅ | 与 cmdk vim 绑定冲突 → 面板内禁用 vim |
| 快捷键速查 | `Ctrl` `/` 或 `F1` | `⌘` `/` 或 `F1` | ✅ | `Ctrl+/` 在 Notion 是块命令菜单、在 VS Code 是行注释；阅读器无编辑语境，可接受 |
| 导入本地书 | `Ctrl` `O` | `⌘` `O` | ✅ | 无 |
| 全书搜索 | `Ctrl` `F` | `⌘` `F` | ✅ | 与 Zotero / VS Code / Notion 一致 |
| 展开/收起侧栏 | `Alt` `M` | `⌥` `M` | ⚠ | **与 DESIGN §4.1 v2.5 的「`Alt+M` 把焦点送进微墨条」直接冲突**（发现 28、差距 G-1） |
| 退出当前层 | `Esc` | `⎋` | ✅ | 单次只退一层（§1.2）；`Escape` 与 `InputEscape` 双 action 需实测是否重复触发 |

**B. 书页（正文有焦点、无弹层）**

| 动作 | Windows / Linux | macOS | 现状 | 冲突与依据 |
|---|---|---|---|---|
| 上一页 / 下一页 | `PageUp` `PageDown`；`←` `→` | `Fn` `↑` `Fn` `↓`；`←` `→` | ✅ | ⚠ 根绑定全局生效，**文本框内必须实测**（差距 G-3） |
| 上一页 / 下一页（空格） | `Space` / `Shift` `Space` | `Space` / `⇧` `Space` | ⬜ | Zotero 官方（发现 17） |
| 书首 / 书末 | `Home` / `End` | `Home` / `End` | ⬜ | Zotero 官方 |
| 上一章 / 下一章 | `Ctrl` `PageUp` / `Ctrl` `PageDown` | `⌃` `Fn` `↑` / `⌃` `Fn` `↓` | ⬜ | Thorium 官方（R03 已记）；Zotero 用 `Ctrl+PageUp/Down` 切标签 |
| 目录（聚焦最近标题） | **建议 `Alt` `T`**（备选 `Ctrl` `Shift` `N`） | `⌥` `T` | ⬜ | Thorium 用 `Shift+Ctrl+N`；**`Ctrl+Shift` 族有输入法风险**（发现 26、27） |
| 跳到页 / 章节 | **建议 `Ctrl` `G`** | `⌘` `G` | ⬜ | VS Code `Ctrl+G` 跳行、Zotero `Ctrl+Alt+G` 聚焦跳页框 |
| 搜索下一处 / 上一处 | `F3` / `Shift` `F3` | `F3` / `⇧` `F3` | ⬜ | Thorium 官方；Zotero 用 `Ctrl+G` / `Ctrl+Shift+G`（含 Shift，规避） |
| 阅读历史后退 / 前进 | `Alt` `←` / `Alt` `→` | `⌥` `←` / `⌥` `→` | ⬜ | Zotero 官方；⚠ 与裸 `←/→` 翻页相邻，**必须带修饰键**；面板子页内同键应改为「退子页」（发现 22） |
| 书签 | `Ctrl` `B` | `⌘` `B` | ⬜ | Thorium 官方；Zotero 笔记编辑器里 `Ctrl+B` 是加粗（语境不同） |
| 字号放大 / 缩小 / 复位 | `Ctrl` `=` / `Ctrl` `-` / `Ctrl` `0` | `⌘` `=` / `⌘` `-` / `⌘` `0` | ⬜ | Zotero 官方 |
| 禅意专注 | **建议 `F9`** | `F9` | ⬜ | 建议值；避开 `Ctrl+Shift` 族与 `Alt+Z`（已用于聚焦上栏） |
| 「我在哪」播报 | `Ctrl` `Shift` `K`（**备选 `Alt` `I`**） | `⌃` `⇧` `K`（备选 `⌥` `I`） | ✅（正文侧） | ⚠ 三重冲突：Zotero `Ctrl+Shift+K` 快速搜索（发现 21）、Windows `Ctrl+Shift` 输入法切换（发现 26）、与 `Ctrl+K` 面板相邻易误触 |
| 排版调音台 | **建议 `Ctrl` `T`** | `⌘` `T` | ⬜ | Thorium 用 `Ctrl+T` 聚焦工具栏；阅读器是独立窗口，无浏览器新标签冲突 |
| 微墨条焦点 | `Alt` `M`（选区成立时）/ `Shift` `F10` | `⌥` `M` / `⇧` `F10` | ✅（§4.1 v2.5） | ⚠ `Alt+M` 与侧栏冲突；`Shift+F10` 是 Windows 系统上下文菜单键，**WebView2 内需实测** |
| 激活回响 | `Ctrl` `Enter` | `⌘` `Enter` | ✅ | 无 |
| 键盘选文 | `Alt` `Shift` `←/→` 逐词、`Alt` `Shift` `↑/↓` 逐行 | `⌥` `⇧` `←/→`、`⌥` `⇧` `↑/↓` | ✅（§4.1 v2.5） | Zotero 用 `Shift+←/→`（加 `Alt` 逐词）——**两套并存会混淆，建议在速查表里只写一套** |
| 四色划线（选区成立） | **建议 `Ctrl` `Alt` `1`–`4`** | `⌃` `⌥` `1`–`4` | ⬜ | Zotero 官方 `Ctrl+Alt+1/2/3` = 高亮/下划线/笔记（发现 17）；⚠ `Ctrl+Alt+数字` 在 Windows 上可能被显卡 / 输入法占用，**待实测** |
| 听书：起读 | `R` 或 `L` | `R` 或 `L` | ⬜ | Zotero 9 官方（发现 18）；⚠ 裸字母键必须只在「正文有焦点且无选区编辑」时生效（发现 2 的 Windows `key_char` 规则） |
| 听书：播放 / 暂停 | `Space` | `Space` | ⬜ | Zotero 官方；⚠ 与空格翻页冲突 → 听书激活时改义 |
| 听书：上一句 / 下一句 | `←` / `→` | `←` / `→` | ⬜ | Zotero 官方；⚠ 与翻页冲突 → 听书激活时改义 |
| 听书：上一段 / 下一段 | `Alt` `←` / `Alt` `→` | `⌥` `←` / `⌥` `→` | ⬜ | Zotero 官方；⚠ 与历史后退前进冲突 → 听书激活时改义 |
| 截图 | **不做** | **不做** | — | 系统 `Win` `Shift` `S` 已覆盖；自建会与系统冲突且违反「不新增常驻控件」 |
| 主题切换 | **不加键位**（走面板） | — | — | 避免与系统 / 输入法冲突；§1.2 已允许 `Ctrl+K` 搜主题名 |

**C. 面板内**：见 S1「键盘」行。
**D. 电台**：`[` `]` 换场、`G` 切色散（§6.2 已有）；`←/↓` `→/↑` ±0.1 MHz、`Home/End` 88.0/108.0、`PageUp/PageDown` 跳台、`keyup` 才提交（§6.4 已有）——**本轮未发现缺口**。

**冲突矩阵（必须逐条在真机验证）**

| # | 键 | 冲突双方 | 建议裁决 |
|---|---|---|---|
| C1 | `Alt+M` | 侧栏 vs 微墨条焦点 | 按「正文是否有活动选区」分流：选区成立 → 微墨条；否则 → 侧栏。宿主侧用最近一次 `BridgeEvent::Selection` 判定 |
| C2 | `Ctrl+K` | 面板开关 vs cmdk vim 上移 | 面板内**禁用** vim 绑定 |
| C3 | `←/→` | 翻页 vs 文本框光标 vs 听书上下句 vs 面板列表 | 四分流：焦点在文本框 → 光标；面板打开 → 列表；听书激活 → 上下句；否则 → 翻页 |
| C4 | `Ctrl+Shift+X` 族 | 应用 vs Windows 输入法切换 | 每个键配不含 Shift 的备选；真机实测 |
| C5 | `Ctrl+Space` | 应用 vs 中文输入法中英切换（**待核实**） | 规格里一律禁用 |
| C6 | `PageUp/PageDown` | 翻页 vs 面板列表翻页 vs 电台跳台 | 按上下文；面板打开时必须被面板吃掉 |
| C7 | `Shift+F10` | 微墨条焦点 vs Windows 系统上下文菜单 | WebView2 内实测；必要时改 `Alt+F10`（Zotero 官方用 `Alt+F10` 跳工具栏） |
| C8 | `Win+Space` / `Ctrl+Shift` / `Ctrl+Alt+Del` | 系统 | 全集禁用 |
| C9 | `F1` | 速查表 vs 系统帮助 | 无冲突（与 VS Code 一致） |
| C10 | `Alt+←/→` | 阅读历史 vs 面板退子页 | 面板打开时归面板（发现 22） |

### S3 键帽渲染与 IME 守卫（可直接粘的代码骨架）

```rust
// ① 键帽：不要手写 "Ctrl"/"⌘"/"Ctrl + K"，用 GPUI 的按 OS 渲染
fn keycaps(binding: &KeyBinding, os: OperatingSystem) -> Vec<String> {
    // KeybindingKeystroke 在 Windows 上带 display_modifiers / display_key（ctrl-@ → Ctrl+Shift+2）
    binding.keystrokes().iter()
        .map(|k| k.display(os).to_string())   // mac: ⌘⌥⇧⌃ ↑↓←→ ⇥ ⎋；win/linux: ctrl- alt- shift-
        .collect()
}
// 每个修饰键 / 键渲染成独立 chip：高 20px、圆角 6px、1px border = text 12% 不透明度、
// 底 = paper、字 12px muted；chip 间距 4px；组合键之间不写 "+"（用间距表达）

// ② 面板 capture_key_down 的 IME / AltGr 守卫（modals.rs::command_palette_modal）
.capture_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
    // GPUI：is_ime_in_progress() 只覆盖「可打印键 + 无 ctrl/alt/cmd/fn」，
    // 不覆盖 ↑/↓（up/down 在 is_printable_key 排除表里）→ 方向键仍需真机 IME 测试
    if event.keystroke.is_ime_in_progress() || event.prefer_character_input { return; }
    match event.keystroke.key.as_str() {
        "down" | "up" => { /* 现状已有 */ }
        "home" | "end" => { /* 新增：首/末项 */ }
        "pageup" | "pagedown" => { /* 新增：跳 5 项 */ }
        _ => {}
    }
    // Alt+↑/↓ 跳组：需先读 event.keystroke.modifiers.alt
}))
```

```rust
// ③ 面板打开时屏蔽根绑定（现状只 stop_propagation 了 ↑/↓）
// 方案 A（推荐）：给面板层加自己的 key_context，并让根 bindings() 里的
//   pageup/pagedown/left/right/ctrl-f/ctrl-o/alt-m 在该 context 下不注册；
// 方案 B：capture_key_down 里对未处理的键统一 cx.stop_propagation()（会连带屏蔽 Esc，需单列 escape）
```

```rust
// ④ 匹配：command-score 常量（照抄 cmdk，60 行即可，不必引依赖）
const SCORE_CONTINUE_MATCH: f32 = 1.0;
const SCORE_SPACE_WORD_JUMP: f32 = 0.9;
const SCORE_NON_SPACE_WORD_JUMP: f32 = 0.8;
const SCORE_CHARACTER_JUMP: f32 = 0.17;
const SCORE_TRANSPOSITION: f32 = 0.1;
const PENALTY_SKIPPED: f32 = 0.999;
const PENALTY_CASE_MISMATCH: f32 = 0.9999;
const PENALTY_DISTANCE_FROM_START: f32 = 0.9;
const PENALTY_NOT_COMPLETE: f32 = 0.99;
// 候选串 = 标题 + 描述 + keywords + 拼音全拼 + 拼音首字母；查询与候选都先 NFKC + 小写 + 空白折叠
// 排序：分数降序 → 最近使用（上限 8）→ 固定顺序；组按组内最高分；未分组项置顶
```

### S4 速查表 v2 组件清单

- 上下文分组（全局 / 书页 / 专注 / 听书期间 / 手账 / 电台 / 面板内），每组一张卡（现状是 3 张卡、12 行）。
- 每行：动作名（当前语言）+ 作用域小字 + **多 chip 键帽**（现状是整串 `"Ctrl + K"` 一个 chip）。
- **可搜索**：复用面板匹配器（同一个 score + 拼音），输入框在标题行下方。
- 去掉「`Ctrl + K → 声景`」这类**面板路径**（现状 4 行都是），或用不同样式并标注「面板路径」。
- 面板内也可打开速查表（面板页脚放一个「查看全部快捷键」项）。
- 「按住修饰键显示提示」：按住 `Alt` 满 800ms 时，在当前页可聚焦入口旁浮出键帽；**按住期间才渲染、松开即注销，不做自调度轮询**（0 FPS 约束）；建议值，本轮无官方出处。
- 键位重映射：**先只做「高频 6 键可改」**（面板、搜索、导入、侧栏、专注、书签），入口在 设置 → 通用与快捷键；不做全量 keymap 编辑器（对齐 Zotero「部分可改」的口径）。

---

## 落地候选 Top 5

| # | 名称 | 一句话 | 落在哪 | 成本 | 风险 | 是否需修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | **键帽统一渲染（`KeystrokeDisplay` + 多 chip）** | 用 GPUI 的按 OS 键帽渲染替换手写 `"Ctrl"` / `"⌘"` / `"Ctrl + K"`，并把速查表与面板的键帽改成每键一个 chip | `crates/desktop/src/app/modals.rs` 的 `shortcuts_modal` / `command_palette_modal`（+ 侧栏与工具按钮提示） | 小 | 低（纯渲染；需确认 `KeyBinding` 能取到 `KeybindingKeystroke`） | **否**；若 chip 圆角要 < 6px，需在 §2.2 补一句「键帽 chip 例外」 | 强（GPUI 一手源码，发现 5） |
| 2 | **`Alt+M` 分流 + 面板打开时的根绑定门禁** | 选区成立时 `Alt+M` 归微墨条、否则归侧栏；面板打开期间屏蔽 `pageup/pagedown/left/right/ctrl-f/ctrl-o/alt-m` | `crates/desktop/src/app/mod.rs` 的 `bindings()`、`crates/desktop/src/app/modals.rs` 的 `capture_key_down`、`actions.rs` 的 `act()` | 中 | 中（改按键路由，必须配 ui-test） | **是**：§1.2「命令与返回」与 §4.1 v2.5「键盘契约」需写明 `Alt+M` 的上下文分流与面板期间的屏蔽清单 | 强（DESIGN 自相矛盾 + 源码直证） |
| 3 | **面板匹配升级（score + 拼音/首字母 + 同义词 + 最近使用 + 分组）** | 把 `contains` 换成 command-score 常量表，加无声调全拼与首字母别名、中文同义词、6 个分组与「最近使用 8 条」 | `crates/desktop/src/app/modals.rs` 的 `filtered_palette_commands`（+ 可选 `pinyin` 依赖，需单独立项） | 中 | 中（新增 Rust 依赖需审批；`--locked` 门禁） | **否**（§1.2 已写「输入筛选」，本条只是把口径数值化；建议在 §1.2 补一句「分组与最近使用不新增常驻项」） | 强（cmdk 一手源码 + crates.io 元数据） |
| 4 | **面板键盘导航补齐** | 补 `Home/End`、`PageUp/PageDown`、`Alt+↑/↓` 跳组、`Esc` 退子页、指针**移动**才改选中、选中组首项时连带滚入组标题、`scroll-padding-block: 8px` | `crates/desktop/src/app/modals.rs` 的 `command_palette_modal` | 小 | 低 | **否** | 强（cmdk 一手源码 + APG） |
| 5 | **阅读器快捷键族补齐（Zotero 对齐版）** | 补 `Space`/`Shift+Space`、`Home/End`、`Alt+←/→` 历史、`Ctrl+=`/`-`/`0`、`F3`/`Shift+F3`、`Ctrl+PageUp/Down`、`Ctrl+B` 书签、`Ctrl+G` 跳页、听书 `R`/`L` + `Space` + `←/→` + `Alt+←/→` | `bindings()`（宿主）+ `web/src/reader.ts`（正文侧）+ 速查表 | 中 | 中（`←/→` 与听书、文本框的三分流必须一次做对） | **是**：§8 第 33 项的验收指令需扩写，§1.2 需登记「听书期间 `←/→` 改义」 | 强（Zotero 官方全表 + Thorium via R03） |

---

## 与现有实现的差距

> 「现状」均为本轮**只读核对**所得；行号为区间估计（函数名与代码片段为直证），未逐行定位处标注「约」。

| # | 现状（文件 / 函数） | 证据指向 | 差距与动作 |
|---|---|---|---|
| G-1 | `DESIGN.md` §1.2「命令与返回」+ `mod.rs` 末尾 `pub fn bindings()`：`KeyBinding::new("alt-m", ToggleSidebar, Some("GlowReading"))` | `DESIGN.md` §4.1 v2.5：「选区成立时 `Alt+M` / `Shift+F10` 把焦点送进微墨条第一个墨点」 | **同一键两个语义、且分居宿主与正文**。必须按「正文是否有活动选区」分流并写进规格（Top 5 #2） |
| G-2 | `modals.rs::command_palette_modal`（约 1500–1795 行）的 `capture_key_down` 只匹配 `"down"` / `"up"`，其余键**不** `stop_propagation` | 根 `bindings()` 里 `pageup/pagedown/left/right/ctrl-f/ctrl-o/alt-m/ctrl-k/ctrl-/` 都在 `"GlowReading"` context 生效 | 面板打开时按 `PageDown` / `Ctrl+F` / `Alt+M` **可能**直接触发翻页 / 搜索 / 侧栏。**必测**：写一条 ui-test（打开面板 → 派发 `PageDown` → 断言页码未变）。`act()` 是否已对 `active_modal` 做门禁**未核** |
| G-3 | `bindings()`：`left` / `right` / `pageup` / `pagedown` → `Previous` / `Next`，注册在根 context | DESIGN §1.2：「文本框保留选字、方向键、复制和撤销」；GPUI `should_match()` 的 Windows `key_char` 规则 | **必测**：手账书写区（`Textarea`）、搜索框、命令面板输入框里按 `←/→` 是移动光标还是翻页。若 gpui-kit 的 Input 未自带方向键绑定，根绑定会抢走方向键 |
| G-4 | `bindings()` 无 `Shift+Ctrl+K`、`F6`、`Alt+Z` | DESIGN §3.2 / §3.2 v2.5 写明这三个键 | 三者都在**正文侧**实现（`web/src/reader.ts`），宿主不注册——**方向正确**（避免同一键执行两次，§7.1），但速查表里**一个字都没提**（见 G-6） |
| G-5 | `modals.rs::filtered_palette_commands`：`query.trim().to_lowercase()` + 五路 `contains`，无评分 / 排序 / 分组 / 别名排序 / 拼音 | cmdk `command-score` 常量表、`pinyin` 0.11.0 | 搜「hx」「huxi」不命中；搜「主题 晴空」（带空格）不命中；全角字母不命中；同分顺序由 `entries` 声明顺序决定（可预测但不按相关度）。→ Top 5 #3 |
| G-6 | `modals.rs::shortcuts_modal`：3 组 12 行，键帽是整串字符串（`format!("{mod_key} + K")`），其中 4 行是「`Ctrl + K → 声景`」这类**面板路径** | Notion「把快捷键印在入口旁边」；Zotero 全表；VS Code 官方表 | ① 缺 `F6`/`Alt+Z`/`Alt+M`/`Shift+Ctrl+K`/`Esc` 栈说明；② 把面板路径与真实快捷键混排，读者会以为存在 `Ctrl+K → 声景` 组合键；③ 键帽整串不利于扫读；④ 无搜索、无法按上下文查（听书期间 / 面板内） |
| G-7 | 面板行：选中 = `accent` 0.16 底 + `accent` 0.45 边框；hover = `accent` 0.18 底 | §2.2「颜色不得作为唯一提示」 | 悬停与选中几乎同色，且都只靠颜色区分；建议 hover 改 `text` 6% + 选中加 2px 竖线 |
| G-8 | 面板行 `min_h(36.)` + `py_2`；`modals.rs` 末尾 ui-test 断言 `row_h >= 52.0` | — | 行高实际由内容撑到 ≥52px，**规格里没有这个数字**（DESIGN.md 未规定面板行高）→ 建议把 52px 写进 §1.2 或新增「命令面板」小节 |
| G-9 | 面板 `rounded_2xl`、行 `rounded_xl`、确认框 `rounded_2xl` | §2.2「纸面圆角 6–8px」 | **待核**：`rounded_2xl` / `rounded_xl` 在 gpui-kit 0.9.0 的实际像素值。若 > 8px，属**需修订规格或改实现**（本轮无法判定，因为不能读 gpui-kit 源码树） |
| G-10 | `capture_key_down` 未读 `event.prefer_character_input` / `event.is_held`，也未判 `is_ime_in_progress()` | GPUI `KeyDownEvent` / `Keystroke` 文档与源码 | AltGr（Windows）与 IME 未完成态可能误触发列表导航 → Top 5 #4 的守卫行 |
| G-11 | `run_palette_command` 直接 `self.act(action, ...)`，仅对 `ToggleBreathing` / `ToggleCompanion` / `ToggleTtsDrawer` / `Focus` / `ShelfTab(_)` 做前置跳页 | DESIGN §5：「不论入口来自页面、命令面板、电台、快捷键还是已打开的抽屉，都在取数、显示、异步返回与写出前复查当前锁」 | **必测**：手账上锁后从面板执行「导出 Markdown 手账」「手账 · 切换手账私密遮罩」「备份 · 导出完整备份包」是否被阻断。面板是 §5 明文列举的入口，实现里看不到显式锁检查（可能在 `act()` 内部，**未核**） |
| G-12 | 面板无子页 / 面包屑；`Esc` 直接关闭 | cmdk 子页约定；VS Code quick input 的 `Alt+←` 后退 | `run_palette_command` 已有「先切宿主页再开目标」的多步语义，但界面一次性跳走，**读者看不到中间态也退不回来**。建议至少在面板标题行显示「→ 书页」这类目标提示 |
| G-13 | 面板无「最近使用」 | cmdk / 通用做法 | 40+ 条命令里，常用只有 3–5 条；建议加内存态最近使用（上限 8） |
| G-14 | 面板 `on_click` 直接执行，无 hover 选中 | cmdk 用 `onPointerMove` 选中 | 鼠标用户无法「悬停预览 + 键盘确认」，也容易在移动鼠标时误改选中（现状不会，因为没有 hover 选中）→ 建议加**指针移动选中**，同时保持点击即执行 |
| G-15 | 面板列表无 `scroll-padding` | cmdk 官方 CSS | 选中项可能贴边被裁 → `scroll-padding-block: 8px` |

---

## 矛盾与缺口

**矛盾 / 分歧**

1. **`Alt+M` 在 DESIGN.md 内部自相矛盾**（§1.2 侧栏 vs §4.1 v2.5 微墨条）。本报告不替主会话裁决语义，只要求「必须分流并写进规格」，否则两个入口互相抢键。
2. **`Ctrl+Shift` 族：产品共识 vs 系统现实。** Thorium / Zotero 官方都大量使用 `Ctrl+Shift+X`；Windows 中文环境默认 `Ctrl+Shift` 切输入法（社区证据，且三键组合也会触发）。**两种取向都有依据**，本报告的处理是「保留官方键位 + 每个键配一个不含 Shift 的备选 + 真机实测」。
3. **键盘选文两套约定并存**：DESIGN §4.1 v2.5 用 `Alt+Shift+←/→` 逐词，Zotero 官方用 `Shift+←/→`（加 `Alt` 逐词）。建议速查表只写一套，避免读者看到两种说法。
4. **面板是否需要预览区**：本报告建议**不做**（与 §1.2 零常驻 chrome 冲突）；若主会话要做，仅限「切换主题」类的静态色块，且不新增强调色、不加动效。
5. **cmdk 的列表高度动画**（`transition: height 100ms ease`）与本项目「只动 transform/opacity/clip-path、几何一次提交」冲突 → **明确不采用**。

**缺口（本轮未取到证据）**

- **未取到任何面板数值的一手出处**：Linear、Raycast、Superhuman、Things 3、Arc、微信读书网页版、Apple Books macOS、Obsidian、Readwise Reader 的面板宽 / 圆角 / 阴影 / 行高 / 键帽尺寸 / 快捷键表——**全部待核实**。S1 的所有尺寸因此是「现状 + 本项目建议值」，不是行业事实。
- **`source_check` 本轮不可用**（Exa 429，返回 `missing-evidence`），所有决策关键结论改为直取原始页面；请在后续轮次对「Windows `Ctrl+Shift` 三键组合触发输入法切换」这一条补一次独立核验。
- **待核（本仓库）**：① `act()` 是否对 `active_modal` 与手账锁做门禁（G-2、G-11）；② gpui-kit `Input` / `Textarea` 是否自带方向键绑定（G-3）；③ `Escape` 与 `InputEscape` 两个 action 是否会对一次按键重复触发（违反「Esc 每次只退一层」）；④ `rounded_xl` / `rounded_2xl` 的实际像素值（G-9）；⑤ `KeyBinding` 是否能取到 `KeybindingKeystroke`（Top 5 #1 的前提）；⑥ gpui-kit 0.9.0 是否暴露 `PlatformKeyboardMapper`（布局无关绑定的唯一路径）；⑦ `KeyBinding::new("secondary-k", ..)` 是否可用（`Keystroke::parse` 对 `secondary-` 无 OS 时报错）。
- **待实测（真机 / 中文输入法）**：`Ctrl+Shift+K`、`Ctrl+Shift+N`、`Ctrl+Shift+P`、`Ctrl+Alt+1..4`、`Shift+F10`（WebView2 内是否被系统上下文菜单截走）、`Ctrl+Space`（IME 中英切换，本轮无官方出处）、面板打开时按 `PageDown` / `Ctrl+F` / `Alt+M`。
- **未做**：任何真机走查、截图比对、ui-test 运行或性能测量；本报告全部为文档 / 源码层面结论 + 本项目建议值。

---

## 来源清单

**保留（官方文档 / 一手源码 / 官方数据）**

- [gpui-pre 0.3.11 · `keystroke.rs` 源码（docs.rs）](https://docs.rs/gpui-pre/0.3.11/x86_64-unknown-linux-gnu/src/gpui/platform/keystroke.rs.html) — `Keystroke` 三字段、`should_match()` 的 Windows `key_char` 规则、`is_ime_in_progress()` 与 `is_printable_key()` 排除表、`display_modifiers` / `display_key` 映射、`KeybindingKeystroke` 的 Windows 显示键、`parse` 语法。
- [gpui-kit 0.9.0 · crate 根（docs.rs）](https://docs.rs/gpui-kit/0.9.0/gpui_kit/) — `PendingInputStatus`（多段绑定）、`Unbind`、`KeyBindingContextPredicate`、`InputPreference`、`KeybindingKeystroke`、`KeystrokeDisplay`。
- [gpui-kit 0.9.0 · `KeyDownEvent`](https://docs.rs/gpui-kit/0.9.0/gpui_kit/struct.KeyDownEvent.html) — `is_held`、`prefer_character_input`（AltGr）。
- [gpui-kit 0.9.0 · `InputPreference`](https://docs.rs/gpui-kit/0.9.0/gpui_kit/enum.InputPreference.html) — 打字优先 vs 键位优先。
- [cmdk · `command-score.ts`](https://raw.githubusercontent.com/pacocoursey/cmdk/main/cmdk/src/command-score.ts) — 评分常量表、间隙 / 空格正则、别名拼接。
- [cmdk · `index.tsx`](https://raw.githubusercontent.com/pacocoursey/cmdk/main/cmdk/src/index.tsx) — 键盘全集、IME 守卫、排序与分组、选中滚入视口、ARIA 结构、指针移动选中。
- [cmdk · README](https://raw.githubusercontent.com/pacocoursey/cmdk/main/README.md) — 子页 `Esc` / 空查询 `Backspace` 退层、`scroll-padding-block: 8px`、`--cmdk-list-height`、2,000–3,000 条性能口径、`loop` / `shouldFilter` / `keywords`。
- [Zotero Documentation · Keyboard shortcuts](https://www.zotero.org/support/kb/keyboard_shortcuts) — 阅读器导航 / 缩放 / 查找 / 批注 / Read Aloud 全表、`Alt+F10` 跳工具栏、`Ctrl+Shift+K` 快速搜索、「部分快捷键可改」。
- [VS Code · Default keyboard shortcuts reference](https://code.visualstudio.com/docs/reference/default-keybindings) — 命令面板 `Ctrl+Shift+P` / `F1`、quick input 的 `Alt+←` 后退、chord 记法。
- [VS Code · Keyboard shortcuts（配置文档）](https://code.visualstudio.com/docs/configure/keybindings) — 虚拟键匹配与按布局渲染、扫描码布局无关绑定、`when` / `-command` / 空命令、`Ctrl+K Ctrl+K` 录制控件。
- [Notion · Keyboard shortcuts](https://www.notion.com/help/keyboard-shortcuts) — `cmd/ctrl+K` 的上下文两义、`cmd/ctrl+/` 块命令菜单、`esc` 取消 `/` 与 `@` 菜单、入口旁印快捷键、非 QWERTY 未做的自陈、`Ctrl+Shift` 系统占用提示。
- [WAI-ARIA APG · Combobox Pattern](https://www.w3.org/WAI/ARIA/apg/patterns/combobox/) — 焦点留在输入框 + `aria-activedescendant`、键盘约定、弹层不进 Tab 序、不得干扰浏览器文本编辑键。
- [MDN · `KeyboardEvent.code`](https://developer.mozilla.org/en-US/docs/Web/API/KeyboardEvent/code) ｜ [MDN · `KeyboardEvent.isComposing`](https://developer.mozilla.org/en-US/docs/Web/API/KeyboardEvent/isComposing) — 物理键 vs 字符、IME 组合态的规范锚点。
- [crates.io API · `pinyin`](https://crates.io/api/v1/crates/pinyin) ｜ [`nucleo-matcher`](https://crates.io/api/v1/crates/nucleo-matcher) ｜ [`fuzzy-matcher`](https://crates.io/api/v1/crates/fuzzy-matcher) — 版本、许可、下载量、默认 feature（含 `heteronym`）。
- [Microsoft Q&A · 关闭 Windows 11 的 `Ctrl+Shift` 输入语言切换](https://answers.microsoft.com/en-us/windows/forum/all/how-to-disable-ctrlshift-shortcut-for-switching/4fa07ac4-afca-492e-9d06-62100042b4b6) — `Ctrl+Shift`（含三键组合）触发布局切换、关闭路径。**社区反馈**。

**本仓库（只读核对）**

- `DESIGN.md`（v2.4 首行 + v2.5 就地修订）§1.2 命令与返回 / Esc 栈 / 首屏预算、§2.2 圆角与结构线、§2.3 排版与命中区、§3.2 v2.5「我在哪」、§4.1 v2.5 键盘契约、§6.4 调频盘键盘契约、§7.1「同一按键只执行一次」、§8 第 33 项。
- `crates/desktop/src/app/mod.rs` — `actions!` 列表、`ReadingApp` 字段（`palette_selected` / `palette_scroll` / `palette_input` / `modal_return_focus`）、`palette_input` 的 `InputEvent::Change → palette_selected = 0` 与 `PressEnter → defer_selected_palette_command` 订阅、`impl Render` 的根 `on_action` 列表、末尾 `pub fn bindings()`。
- `crates/desktop/src/app/modals.rs` — `filtered_palette_commands`（五路 `contains` + `keywords`）、`run_palette_command` / `defer_palette_command` / `defer_selected_palette_command`、`command_palette_modal`（几何、选中态、`capture_key_down`、页脚提示、遮罩 0.30）、`shortcuts_modal`（3 组 12 行、整串键帽）、末尾两条 ui-test（行高 ≥ 52、隐私便签不阻塞）。
- `crates/desktop/Cargo.toml` — `gpui-kit = "=0.9.0"`、`gpui-webview = "=0.9.0"`、`wry = { package = "lb-wry", version = "=0.53.3" }`。
- `docs/research/round3/R03-reader-interaction-details.md` — Thorium 快捷键表、「我在哪」格式、微墨条几何缺口（作为前置结论引用，未复述）。

**拒绝 / 降权**

- `developer.apple.com/design/human-interface-guidelines/keyboards` — JS 渲染，无法抽取正文，本轮不引用其数值。
- `help.obsidian.md/Editing+and+formatting/Command+palette` — 无法抽取正文。
- `resources.arc.net/hc/en-us` — 403。
- `linear.app/docs/shortcuts`、`linear.app/docs/keyboard-shortcuts` — 均 404。
- `zotero.org/support/shortcuts` — 404（已改用 `kb/keyboard_shortcuts`）。
- `learn.microsoft.com/.../immgethotkey`、`.../immsethotkey`、`.../ime-hot-keys` — 均 404，未能取到 IME 热键的官方 API 说明。
- `help.readwise.io` — 只返回 JS 壳。
- `fuzzy-matcher` crate — 虽下载量高，但最后更新 2020-10-04，本轮不建议新引入。
