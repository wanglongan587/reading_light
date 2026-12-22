# R16 · 桌面壳层的「高级感」：窗口、标题栏、材质、托盘、快捷键、更新（2026 增量）

> 相对 `docs/research/round2/R06-reader-engineering.md` 的增量：R06 已覆盖 epub.js/WebView2/GPUI 版本与浮层约束；本报告只写 **壳层（窗口/标题栏/材质/系统集成/帧预算/更新）** 的新事实、更细的数字与可直接落地的规格，不复述 R06 结论。
> 检索时间：2026-12（本机）。**检索限制（如实记录）**：`web_search` 全程 429（Exa 免费配额耗尽，4 次多角度查询全部失败），因此**全部结论均通过 `fetch_content` 直接抓取原始页面核对**（Microsoft Learn、docs.rs、crates.io、GitHub raw 源码、Tauri 官方文档）。未能核实的项一律标注「待核实」，未使用 `source_check`。
> 关键代码事实来自 `crates/desktop/src/main.rs`（只读）与 `crates/desktop/Cargo.toml`（只读）。

## 摘要（可执行）

1. **Mica 不用自己写 DWM 代码：项目锁定的 `gpui-pre 0.3.11` 已内建 `WindowBackgroundAppearance::{MicaBackdrop, MicaAltBackdrop, Blurred, Transparent, Opaque}`，且可在运行期用 `Window::set_background_appearance()` 切换。** 但 GPUI 源码里有一条硬约束：**只有 `Opaque` 背景才启用亚像素（LCD）文字抗锯齿**（`can_use_subpixel_rendering = is_subpixel_rendering_supported() && background_appearance() == Opaque`）。因此「书房用 Mica、书页用不透明纸」不是审美选择而是**技术必需**：书页/正文窗口必须回 `Opaque`，只有书房/手账外壳吃 Mica。
2. **自定义标题栏要做就必须连同 Snap Layout 一起做。** 微软官方路径是 `ExtendsContentIntoTitleBar = true` + 保留**系统绘制的 caption buttons**（系统保留该区域、不可交互、关闭键 hover/pressed 不可改色），并用 `InputNonClientPointerSource.SetRegionRects(NonClientRegionKind::Passthrough, rects)` 声明可交互区；标题栏高度用 `PreferredHeightOption = Tall`（**必须先设 `ExtendsContentIntoTitleBar`，否则抛异常**）。GPUI 侧对应 `Window::insert_window_control_hitbox(WindowControlArea::{Drag,Min,Max,Close}, hitbox_id)`（**只能在 paint 阶段调用**）+ `Window::show_window_menu(Point)`（右键出系统菜单）+ `Window::start_window_move()`。
3. **窗口状态记忆有一条现成的、不需要自己算坐标的路径：`Window::native_window_state() -> Option<Vec<u8>>` / `restore_native_window_state(&[u8])`**（不透明 blob，无原生恢复的平台返回 `None`）。本项目当前**完全没有窗口状态记忆**（每次 `Bounds::centered(None, 1280×820)`），这是最便宜也最明显的「不像精品」。
4. **「被遮挡就停帧」在 Windows 上做不到，最小化/隐藏可以。** GPUI 的 `WindowVisibility` 文档明确：Windows 只看 `WS_VISIBLE` 与最小化状态，**没有遮挡通知**，被完全盖住的窗口仍是 `Visible`（因为 DWM 要为缩略图/Alt-Tab 继续合成）。上游已修「最小化/隐藏/DWM-cloaked 窗口不再每 vsync 上屏」（原先空转约 **3% 单核**）。→ `DESIGN.md §6.1` 的「遮挡」一栏在 Windows 上只能降级为「最小化/隐藏/锁屏」，遮挡需靠 `App::on_system_sleep` 之外的额外前台窗口判断（待设计）。
5. **托盘 / 全局热键 / SMTC / 自动更新在 GPUI 里都没有，必须引外部能力**：`tray-icon`（Windows/macOS/Linux AppIndicator 或 KSNI）、`global-hotkey`（**Linux 仅 X11**——正好与本项目 Linux 强制 X11 一致）、Windows SMTC（`Windows.Media.SystemMediaTransportControls`）、自建或参考 Tauri updater（签名强制、无差分、Windows 安装前会先退出应用）。要常驻托盘必须把 `QuitMode` 从默认改成 `QuitMode::Explicit`（本项目现在是「最后一个窗口关闭即退出」）。

## 关键发现

### A. 窗口材质与标题栏（Windows）

1. **结论：`DwmSetWindowAttribute` 的材质枚举需要 Windows 11 Build 22621；圆角/边框/标题色/深色标题栏需要 22000；`DWMWA_BORDER_MARGINS` 官方标注「将在 26100 的后续更新中支持」。** `DWM_SYSTEMBACKDROP_TYPE` 五个值：`DWMSBT_AUTO`（默认，DWM 自行决定、可能完全不画）、`NONE`、`MAINWINDOW`（= Mica 默认变体）、`TRANSIENTWINDOW`（= Desktop Acrylic 最亮变体）、`TABBEDWINDOW`（= Mica Alt）。`DWMWA_BORDER_COLOR` 支持 `DWMWA_COLOR_NONE`(0xFFFFFFFE) 做出「圆角无边框」、`DWMWA_COLOR_DEFAULT`(0xFFFFFFFF) 复位；`DWMWA_USE_IMMERSIVE_DARK_MODE = 20`、`DWMWA_WINDOW_CORNER_PREFERENCE = 33`。
   **来源**：[DWM_SYSTEMBACKDROP_TYPE](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type)、[DWMWINDOWATTRIBUTE](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute)。**证据类型**：官方文档。**置信度**：高。

2. **结论：Mica 的官方降级条件是硬性的五项——关透明效果、电池节能模式、低配硬件、窗口失活、Windows < 22000；降级后是纯色（`SolidBackgroundFillColorBase` / `...Alt`），高对比度模式下用户看到自己的背景色。** 官方同时规定：Mica 只作为**最底层**、整个应用**只应用一次**、**不要**把 backdrop material 应用到 UI 元素上（元素本身不会显示材质，只有它到窗口之间的所有层都透明才会透出）；内容层用低不透明度纯色（`LayerFillColorDefaultBrush`）叠在 Mica 上。
   **来源**：[Mica material](https://learn.microsoft.com/en-us/windows/apps/design/style/mica)（更新 2026-07-17）。**证据类型**：官方文档。**置信度**：高。**推断**：这与 `DESIGN.md §2.1` 的三层材质（backdrop / paper / ink）天然同构——Mica 当 `backdrop`，纸卡保持不透明当 `paper`，正文区完全不透明当 `ink`。

3. **结论：Acrylic 在 Windows 上拖动/缩放时性能差是官方承认的。** Tauri 的 `WindowEffects` 文档逐项标注：`acrylic`「在 Windows 10 v1903+ 与 Windows 11 build 22000 上拖动/缩放窗口时性能差」；`blur`「在 Windows 11 build 22621 上拖动/缩放时性能差」；`mica` / `tabbed` / `tabbedDark` / `tabbedLight` 为 **Windows 11 Only**。macOS 侧语义材质（`sidebar` / `underWindowBackground` / `headerView` / `hudWindow` / `popover` / `sheet` / `tooltip` / `fullScreenUI` / `contentBackground` / `windowBackground` / `selection` / `menu` / `underPageBackground`）与 `liquidGlassClear` / `liquidGlassRegular`（**macOS 26.0+**）并列。
   **来源**：[Tauri Window API（WindowEffects 枚举）](https://v2.tauri.app/reference/javascript/api/namespacewindow/)。**证据类型**：官方文档。**置信度**：高（措辞为文档直述）。**对本项目**：听书/电台若想「毛玻璃」，在 Windows 上应选 Mica 而不是 Acrylic。

4. **结论：自定义标题栏的完整规范（数值与坑）。** ① 系统保留 caption 按钮区，宽度由 `AppWindowTitleBar.LeftInset / RightInset`、高度由 `.Height` 给出，**这些值是物理像素**，需除以 `RasterizationScale`（WinUI）或按 `DpiChanged.NewDpi` 换算（WPF）；② 颜色属性**忽略 alpha 通道**（不能设透明色），例外是 `ButtonBackgroundColor` / `ButtonHoverBackgroundColor` / `ButtonPressedBackgroundColor` / `ButtonInactiveBackgroundColor` 这四个在 `ExtendsContentIntoTitleBar = true` 时可透明；③ **关闭键的 hover/pressed 永远是系统色**，自定义色不生效；④ 颜色定制在 **Windows 10 上被完全忽略**；⑤ 一旦设了任何标题栏颜色，微软建议**把全部颜色显式设齐**（否则会与用户强调色组合出意外配色）；⑥ `PreferredHeightOption = Tall` 只能在 `ExtendsContentIntoTitleBar == true` 之后设，否则抛异常；⑦ 交互区用 `InputNonClientPointerSource.SetRegionRects(NonClientRegionKind.Passthrough, rects)`，**必须在标题栏元素 Loaded 之后、以及标题栏 SizeChanged 时重算**（不要挂在窗口 `Changed` 上，最大化/最小化时事件会早于标题栏重排）；⑧ 官方建议的带交互内容标题栏高度是 **48**，无交互内容是 **32**；⑨ 全屏时系统隐藏标题栏与 caption 按钮，要靠 `AppWindow.Changed` + `DidPresenterChange` 切换 `ExtendsContentIntoTitleBar`。
   **来源**：[Title bar customization（更新 2026-10-14）](https://learn.microsoft.com/en-us/windows/apps/develop/title-bar)。**证据类型**：官方文档。**置信度**：高。

5. **结论：Win32 + WebView2 + Mica 的官方示例要求 `winrt::init_apartment(winrt::apartment_type::single_threaded)`**（WebView2 本质单线程），并需要 `DispatcherQueueController` + `Compositor` + `CreateWindowTarget` + `MicaController.SetTarget(WindowId, target)`，且必须先 `target.Root(compositor.CreateContainerVisual())` 才能启用。
   **来源**：[Use Mica material in Win32 apps（更新 2026-11-20）](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-mica-win32)。**证据类型**：官方文档（含 GitHub 示例链接）。**置信度**：高。**对本项目**：本项目走 GPUI 而非 WinAppSDK，**不需要**这条链；但「单线程 apartment」这一约束与本项目 `GPUI_DISABLE_DIRECT_COMPOSITION=true` 属同类问题，见「矛盾与缺口」。

### B. GPUI / gpui-pre 的壳层能力（项目实际锁定的版本）

6. **结论：`gpui-kit 0.9.0` 依赖的是 longbridge 的 `gpui-pre*` 家族（`gpui-pre-platform 0.3.11`），不是 crates.io 上的 `gpui 0.3.0`（zed-industries 独立仓）。** docs.rs 显示 `gpui-pre-platform` 最新为 **0.3.16（2026-12-07）**，0.3.11 的 docs.rs 构建失败（因此本轮核对的是 `gpui-pre 0.3.11` 本体的 docs.rs 页面）。两套血缘的 `WindowOptions` **20 个字段逐项一致**（含 `app_owns_titlebar_drag`、`inactive_frame_interval`、`low_power_frame_interval`、`thermal_frame_interval`、`window_background`、`app_id`、`window_decorations`、`use_display_p3`）。
   **来源**：[gpui-kit 0.9.0 Cargo.toml.orig](https://docs.rs/crate/gpui-kit/0.9.0/source/Cargo.toml.orig)、[gpui-pre-platform 0.3.11（deps/versions）](https://docs.rs/gpui-pre-platform/0.3.11/gpui_platform/struct.WindowOptions.html)、[gpui-pre 0.3.11 WindowOptions](https://docs.rs/gpui-pre/0.3.11/gpui/struct.WindowOptions.html)、[gpui 0.3.0 WindowOptions](https://docs.rs/gpui/latest/gpui/struct.WindowOptions.html)。**证据类型**：官方文档（docs.rs）。**置信度**：高（字段一致）；**待核实**：上游 `main` 的行为修复是否已进 `gpui-pre 0.3.11`（需本地 `cargo doc -p gpui --no-deps` 或读 `~/.cargo/registry` 源码）。

7. **结论：GPUI 提供三个「帧预算」旋钮，默认值与优先级明确。** `inactive_frame_interval`（窗口失活且无持续高频输入时的最小帧间隔，**默认约 30 fps**）、`low_power_frame_interval`（平台报告低电量模式时，**默认约 30 fps**）、`thermal_frame_interval`（严重/临界热压力下，**默认约 60 fps**）。三者**取最长者生效**，且「平台强制的呈现会绕过所有限制」，设为 `None` 即关闭该限制。
   **来源**：[gpui WindowOptions](https://docs.rs/gpui/latest/gpui/struct.WindowOptions.html)（`gpui-pre 0.3.11` 同字段同文案）。**证据类型**：官方文档。**置信度**：高。**推断**：本项目应显式把 `inactive_frame_interval` 调到更慢（如 250ms）而不是用默认 30 fps，因为「失活窗口仍 30 fps」与 `DESIGN.md §6.3` 的静止态 0 FPS 目标直接冲突。

8. **结论：GPUI 的亚像素文字渲染与不透明背景绑定。** 源码：`fn can_use_subpixel_rendering(platform_window) -> bool { platform_window.is_subpixel_rendering_supported() && platform_window.background_appearance() == WindowBackgroundAppearance::Opaque }`。`Window::set_background_appearance()` 文档还提示：「文字使用帧开始时为该外观选定的渲染模式，绘制过程中做的修改从下一帧起对文字生效」。
   **来源**：[zed-industries/gpui `crates/gpui/src/window.rs`（raw）](https://raw.githubusercontent.com/zed-industries/gpui/main/crates/gpui/src/window.rs)。**证据类型**：一手源码。**置信度**：高（上游 main）；`gpui-pre 0.3.11` 是否逐字相同**待核实**。

9. **结论：窗口可见性语义按平台差异很大，Windows 拿不到遮挡信息。** `WindowVisibility::{Visible, Hidden}` 文档逐平台说明：macOS 用 `NSWindow.occlusionState`（覆盖全部情况）；**Windows 只用 `WS_VISIBLE` 与最小化状态**，Windows 会为缩略图/Alt-Tab 继续合成被覆盖的窗口且**不提供遮挡通知**，所以被完全盖住的窗口仍是 `Visible`，显示器休眠也不上报；Wayland 用 `xdg_toplevel` 的 `suspended`（xdg-shell v6），不支持的合成器永不报 `Hidden`；X11 用 mapped 状态 + `_NET_WM_STATE_HIDDEN` + `VisibilityNotify`，合成型 WM 一般永不报完全遮挡。
   **来源**：同上 `crates/gpui/src/platform.rs`（raw）。**证据类型**：一手源码文档注释。**置信度**：高。

10. **结论：窗口状态恢复有原生 blob 通道。** `Window::native_window_state(&self) -> Option<Vec<u8>>`（把窗口原生可恢复状态编码成不透明 blob；无原生恢复的平台或编码失败返回 `None`）与 `Window::restore_native_window_state(&self, state: &[u8])`（无原生恢复的平台是 no-op）。另有 `Window::window_bounds() -> WindowBounds`（指示窗口关闭后应如何重开）与 `Window::inner_window_bounds()`（去掉 CSD inset，Wayland/X11）。上游修复记录还说明：Windows 的 `bounds`/`set_bounds`/`WindowOptions::window_bounds` 已改用**可见边框**（与 macOS 一致），保存/恢复会考虑**任务栏在显示器顶部或左侧**的情形，跨两台显示器的保存 bounds 按原样恢复。
    **来源**：[gpui window.rs（raw）](https://raw.githubusercontent.com/zed-industries/gpui/main/crates/gpui/src/window.rs)、[GPUI Release Notes](https://gpui.rs/docs/reference/release-notes/)。**证据类型**：一手源码 + 官方发布说明。**置信度**：高（上游）；`gpui-pre 0.3.11` 是否已有 `native_window_state` **待核实**（docs.rs 的 `gpui-pre 0.3.11 Window` 页面在 2747–2755 行确实列出了这两条，说明**已存在**）。

11. **结论：CSD（自绘标题栏）相关 API 在 GPUI 里是齐的，但有阶段约束。** `Window::insert_window_control_hitbox(area: WindowControlArea, hitbox_id: HitboxId)`——「**只能在元素绘制的 paint 阶段调用**」；`WindowControlArea::{Drag, Close, Max, Min}`；`Window::show_window_menu(position: Point<Pixels>)`（Windows/Wayland/X11 打开原生窗口菜单）；`Window::start_window_move()`（把当前指针按下交给窗口系统移动窗口，移动期间可能收不到事件）；`Window::start_window_resize()`；`Window::set_client_inset(Pixels)`（CSD 隐形装饰宽度）；`Window::set_corner_radii(...)`（让平台效果匹配自绘圆角）；`Window::window_controls() -> WindowControls` / `window_decorations() -> Decorations`（Wayland/X11 是否需要应用自绘窗口控制）；`Window::set_input_region(Option<&[Rect]>)`（**仅 Wayland**）。上游修复记录还说明 Windows 上「隐藏标题栏的窗口现在与系统标题栏窗口有相同的顶边/四角 resize 区」（原先顶角过宽、侧边拖不到顶）。
    **来源**：同上 window.rs（raw）+ Release Notes。**证据类型**：一手源码 + 官方发布说明。**置信度**：高（上游）；`gpui-pre 0.3.11` 的 `Window` 文档页同样列出了 `set_client_inset` / `set_corner_radii` / `window_controls` / `show_window_menu`（**已存在**）。

12. **结论：`app_owns_titlebar_drag` 是为 macOS 27 的标题栏点击延迟加的。** 设为 `true` 表示应用自己用 `Window::start_window_move` 拖窗口：它把整个内容视图标记为 app-owned titlebar 内容，于是 AppKit 既不会从标题栏拖窗口，也不会「为了消歧双击而延迟标题栏点击」（该延迟首次出现在 macOS 27）。它与 `is_movable` 独立（`is_movable = false` 在 macOS 会设 `NSWindow.isMovable`，连带禁用窗口菜单里的平铺项）。
    **来源**：[gpui WindowOptions](https://docs.rs/gpui/latest/gpui/struct.WindowOptions.html)。**证据类型**：官方文档。**置信度**：高。

13. **结论：GPUI 已内建系统通知、应用身份、最近文档与跳转列表。** `App::set_app_identity(identifier, name)`——identifier 用于 **Windows AppUserModelID** 等平台身份机制，name 用于系统呈现给用户的地方，**必须在启动早期、开窗与发通知之前调用一次**；`App::show_system_notification(SystemNotification)` / `App::dismiss_system_notification(tag) -> Task<()>` / `App::on_system_notification_response(...)`；`SystemNotification { tag, title, body, actions }`（同 tag 覆盖旧通知；不支持按钮的平台只显示无按钮的通知）；`App::add_recent_document(path)`；Windows 专属 `App::update_jump_list(menus, entries)`（同时设置 dock menu）。上游修复记录：Windows 上「显示与关闭系统通知不再阻塞 UI 线程，toast 改由工作线程发送」。
    **来源**：[gpui app.rs（raw）](https://raw.githubusercontent.com/zed-industries/gpui/main/crates/gpui/src/app.rs)、[SystemNotification](https://docs.rs/gpui/latest/gpui/struct.SystemNotification.html)、Release Notes。**证据类型**：一手源码 + 官方文档。**置信度**：高。**待核实**：`gpui-pre 0.3.11` 的 `App` 是否有同名方法（本轮只核对了 docs.rs 0.3.11 的 `App` 页面结构，未逐方法比对）。

14. **结论：电源/热/休眠唤醒/显示器/DPI 文本缩放全部有 API。** `App::thermal_state()` + `on_thermal_state_change`；`App::power_mode()` + `on_power_mode_change`（Windows 上游已「上报 Windows 有效电源模式及其变化」）；`App::prevent_app_nap(reason) -> Task<Result<ActivityGuard>>`（阻止 App Nap 式节流但**不阻止空闲休眠**）与 `App::prevent_idle_sleep(reason)`；`App::on_system_sleep`（平台只给进程很短时间，处理函数应记录状态或取消工作，**不要启动新工作**）/ `App::on_system_wake`；`App::observe_displays(DisplayEvent)`（`Added` / `Removed` / `Changed{BOUNDS, REFRESH_INTERVAL}`）；`App::text_scale_factor() -> f32`（**独立于窗口缩放系数的额外文字缩放**，Windows 上即无障碍文字大小）+ `App::on_text_scale_factor_change`；`Window::scale_factor()` / `Window::refresh_interval()` / `Window::on_display_change`。
    **来源**：同上 app.rs（raw）+ Release Notes + `gpui-pre 0.3.11` `Window` 文档页。**证据类型**：一手源码 + 官方文档。**置信度**：高。

15. **结论：减动是框架级能力，装饰动画必须走 `with_animation`。** `Window::request_frame` 的文档明确：「驱动纯装饰动画（spinner、脉冲等）的调用方应优先使用 `AnimationExt::with_animation`，它会**自动遵守 `App::reduce_motion`**；直接用本方法做装饰动效时，必须自行检查 `App::reduce_motion` 并在开启时跳过帧请求。」`App::reduce_motion()` / `App::set_reduce_motion(bool)` 存在。
    **来源**：`gpui-pre 0.3.11 Window` 文档页（`request_frame` 条目）+ app.rs。**证据类型**：官方文档。**置信度**：高。**推断**：这正好可以把 `DESIGN.md §6.3` 的「减动」从「我们自己判断」升级为「框架保证」，前提是全项目装饰动效改用 `with_animation`。

16. **结论：CJK 缺字有官方诊断通道。** `App::on_missing_glyphs(|&[MissingGlyph], &mut App|)`——注册即启用缺字检测，报告在 shaping 释放内部锁之后于前台执行器运行，**有界队列溢出时会丢报告**、重新 shape 时可能重报、不自动重试；另有 `MissingGlyph::for_text_indices`。上游修复：Windows/macOS 的 fallback 字体也会在 `add_fonts` 加入的字体里查找（#312）、Windows fallback 字体的粗/斜体不再画成无关字符（#341）、打字/删除 fallback 字体字符不再让行上下跳（#319）、Windows 现在做 kerning 与 `curs`/`abvm`/`blwm` 定位（#377）、`all_font_names` 会列出排版家族名（如 `Segoe UI Variable`）。
    **来源**：app.rs（raw）+ Release Notes。**证据类型**：一手源码 + 官方发布说明。**置信度**：高（上游）。**对本项目**：`DESIGN.md §2.3` 要求「霞鹜文楷 / 思源宋体 + 拉丁 Newsreader + 回退 Songti SC / STZhongsong / Noto Serif CJK SC」，应把 `on_missing_glyphs` 接进诊断页（设置 → 诊断），用于验证中文书封面/书摘卡的缺字（README 已记录过「CJK 粗体回退导致三点缺字」的历史问题）。

17. **结论：GPUI 0.4 线的破坏性变更清单（升级前必读）。** 平台 crate 全面改名（`gpui_windows` → `gpui_platform_windows`、`gpui_wgpu` → `gpui_renderer_wgpu`、`scheduler` → `gpui_scheduler`）；`gpui` 声明 `links = "gpui"`（依赖图出现多份 gpui 会被 Cargo 拒绝）；`BackgroundExecutor::timer` 返回 `gpui::Timer` 且不再排队后台任务；移除 `BackgroundExecutor::scoped` / `Scope`；移除 `screen-capture` 特性与 API；`WindowParams::bounds` → `window_bounds`；`Interactivity::base_style` 改为 `StyleRefinement`；`GroupStyle` 弃用（改 `group_hover` / `group_active` / `group_drag_over`）；`percentage` / `Percentage` 弃用（改 `turns`）；截图与 headless 渲染返回 `BgraImage`；`SystemWindowTab` 在非 macOS 平台弃用；`accesskit` 0.24 → 0.25；`App` 接管菜单栏与键盘布局的 key mapper；`Platform`/`PlatformWindow` 的后端专有方法只在支持的目标上暴露。
    **来源**：[GPUI Release Notes（Unreleased / Breaking changes）](https://gpui.rs/docs/reference/release-notes/)、[Versioning and Releases](https://github.com/zed-industries/gpui/blob/main/docs/reference/versioning.md)。**证据类型**：官方文档。**置信度**：高。**注**：这些属于 zed-industries 血缘；本项目若走 `gpui-kit`/`gpui-pre` 路线，需分别核对其变更日志。

### C. 系统集成：托盘、热键、媒体键、更新、通知

18. **结论：托盘要引 `tray-icon`，且线程约束必须先满足。** 支持 Windows / macOS / Linux+BSD（AppIndicator 或 KSNI）。约束：**Windows 与 Linux/BSD 的 AppIndicator 后端要求该线程上正运行事件循环**；KSNI 后端把 D-Bus 服务放在工作线程、不需要 GTK 事件循环；**macOS 必须在主线程创建托盘图标，且事件循环必须已经在运行**（不能只是创建好——否则全屏应用会出问题，winit 里最早只能在 `StartCause::Init`）。同时启用 `libappindicator` 与 `ksni` 时会用 KSNI 并发出 Cargo warning。
    **来源**：[tray-icon docs.rs](https://docs.rs/tray-icon/latest/tray_icon/)。**证据类型**：官方文档。**置信度**：高。**推断**：本项目 GPUI 的事件循环由平台自己跑，`tray-icon` 的 Windows「同线程事件循环」要求需要实测（GPUI Windows 窗口过程在 UI 线程，可能直接可用）；**待核实**。

19. **结论：全局热键用 `global-hotkey`，Linux 只支持 X11——与本项目一致。** 支持 Windows / macOS / **Linux（仅 X11）**。约束：Windows 上必须在运行 win32 事件循环的线程上创建 `GlobalHotKeyManager`（不必是主线程，但要与事件循环同线程）；macOS 必须在主线程。
    **来源**：[global-hotkey docs.rs](https://docs.rs/global-hotkey/latest/global_hotkey/)。**证据类型**：官方文档。**置信度**：高。**注**：`main.rs` 里 `gpui_kit::platform::linux(WindowingModes::X11)` 已经把 Linux 钉在 X11，因此这条限制不构成额外代价。

20. **结论：Windows SMTC 的官方类与能力清单。** `Windows.Media.SystemMediaTransportControls` 取代了 `MediaControl`（Windows 8.1 起）；属性含 `IsEnabled`、`PlaybackStatus`、`DisplayUpdater`（更新当前播放的曲目信息）、`IsPlayEnabled` / `IsPauseEnabled` / `IsNextEnabled` / `IsPreviousEnabled` / `IsFastForwardEnabled` / `IsRewindEnabled` / `IsStopEnabled` / `IsRecordEnabled` / `IsChannelUpEnabled` / `IsChannelDownEnabled`、`PlaybackRate`、`ShuffleEnabled`、`AutoRepeatMode`、`SoundLevel`；方法 `GetForCurrentView()`、`UpdateTimelineProperties(...)`；事件 `ButtonPressed`、`PlaybackPositionChangeRequested`、`PlaybackRateChangeRequested`、`ShuffleEnabledChangeRequested`、`AutoRepeatModeChangeRequested`、`PropertyChanged`。从 Windows 10 1607 起，用 `MediaPlayer` / `AudioGraph` 播放的 UWP 应用**默认自动接入 SMTC**；要手动控制则把 `MediaPlayer.CommandManager.IsEnabled` 设为 `false` 再用 `GetForCurrentView()`。
    **来源**：[SystemMediaTransportControls Class（更新 2025-11-21）](https://learn.microsoft.com/en-us/uwp/api/windows.media.systemmediatransportcontrols?view=winrt-26100)。**证据类型**：官方文档。**置信度**：高（API 清单）。**待核实**：**未打包 Win32 桌面应用**（本项目形态）如何拿到 SMTC 实例——该页只给了 `GetForCurrentView()`（视图作用域）与 `MediaPlayer` 自动集成两条路径；本项目用 `rodio` 播放，是否需要换成 `MediaPlayer` 或走 `GlobalSystemMediaTransportControls` 需另行核实。

21. **结论：Windows App SDK 的 App Notification 有一条硬限制——以管理员权限（elevated）运行的应用无法发送或接收 app notifications。** 通知能力还包括进度条、自定义音频、分组/集合、header、pending update、自定义时间戳、通知监听器；框架支持 WPF / WinForms / Console / UWP。
    **来源**：[App Notifications Overview（更新 2026-10-14）](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/)。**证据类型**：官方文档。**置信度**：高。**待核实**：未打包应用发 toast 所需的开始菜单快捷方式 / AUMID 细节（本轮该 quickstart 页面 404，未取得原文）；但 GPUI 的 `set_app_identity` 已覆盖 AUMID。

22. **结论：Tauri updater 的可复用规格（可直接作为自建更新的对照基线）。** ① **签名校验强制，不可关闭**；公钥内嵌在配置里（`pubkey` 必须是内容，不能是路径），私钥丢失将**无法给已安装用户发布更新**；② 生产模式强制 TLS，只有 `dangerousInsecureTransportProtocol` 才允许非 HTTPS；③ 端点非 2XX 才继续尝试下一个 URL，无更新应返回 `204 No Content`；④ Windows `installMode` 三档：`passive`（小进度窗、无需交互、**官方推荐且为默认**）、`basicUi`（需要交互）、`quiet`（无进度反馈，**安装器不能自行请求管理员权限**，只适用于用户级安装或应用本身已提权，官方不推荐）；⑤ **Windows 上安装前会先自动退出应用**，可用 `on_before_exit` 做收尾；⑥ `createUpdaterArtifacts: "v1Compatible"` 将在 v3 移除；⑦ 静态 JSON 必需字段 `version` / `platforms.[target].url` / `platforms.[target].signature`，`pub_date` 需 RFC 3339；⑧ 平台键格式 `OS-ARCH`；⑨ 下载默认无超时；⑩ **没有差分/增量更新**（全量包 + 签名）。
    **来源**：[Tauri Updater Plugin](https://v2.tauri.app/plugin/updater/)。**证据类型**：官方文档。**置信度**：高。**推断**：本项目若自建更新，「签名 + 全量包 + passive 安装 + 安装前退出并落盘状态」是最小可行组合；差分更新需另找方案（Windows MSIX 差分更新或自建二进制 diff）。

23. **结论：Tauri 的全局热键插件默认零权限。** `global-shortcut` 插件「默认不启用任何特性，因为我们认为快捷键本身可能危险、是否注册/注销是应用特定的」，必须显式在 capability 里列 `global-shortcut:allow-register` / `allow-unregister` / `allow-is-registered`。
    **来源**：[Tauri global-shortcut plugin](https://v2.tauri.app/plugin/global-shortcut/)。**证据类型**：官方文档。**置信度**：高。**推断**：本项目自建全局热键时应有同等克制——默认全部不注册，只在用户显式开启「全局唤起」时注册，并允许随时一键注销。

### D. 现有实现的只读核对（`crates/desktop`）

24. **结论：当前窗口创建只用了 `WindowOptions` 的 5 个字段，其余全部走默认。** `crates/desktop/src/main.rs` 的 `WindowOptions { window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(1280.), px(820.)), cx))), window_min_size: Some(size(px(1024.), px(720.))), titlebar: Some(TitlebarOptions { title: Some("微光阅读".into()), ..Default::default() }), ..Default::default() }`——即：**系统标题栏**（`appears_transparent` 未设）、**不透明背景**（`window_background` 未设）、**无 `app_id`**、**无 `icon`**、**无 `window_decorations`**、**未设任何帧间隔**、**未调用 `set_app_identity`**。
    **来源**：`E:/reading_light/crates/desktop/src/main.rs`（只读，本轮核对）。**证据类型**：一手源码（项目内）。**置信度**：高。

25. **结论：崩溃处理只有 panic hook 落本地文件，启动失败用 `rfd::MessageDialog`；无托盘、无后台驻留。** `main.rs` 里 `std::panic::set_hook` 把 `info` 写到 `<root>/last-crash.log`；`run()` 失败时弹 `rfd::MessageDialog`（标题「微光阅读」）并 `exit(1)`；单实例用 `<root>/instance.lock` 的 `try_lock`；`cx.on_window_closed` 里 `if cx.windows().is_empty() { cx.quit(); }`（即**关窗即退出**）；Windows 上启动前 `std::env::set_var("GPUI_DISABLE_DIRECT_COMPOSITION", "true")`；Linux 上 `gpui_kit::platform::linux(WindowingModes::X11)`。
    **来源**：同上。**证据类型**：一手源码（项目内）。**置信度**：高。

## 可直接落地的规格

### 规格 1 · 窗口材质按页面分档（P0）

```rust
// crates/desktop/src/main.rs（建议形态；未改动，仅规格）
use gpui_kit::{WindowBackgroundAppearance as Bg, WindowOptions, TitlebarOptions, size, px};

let options = WindowOptions {
    window_bounds: Some(restored_or_centered_bounds(&state, cx)), // 见规格 3
    window_min_size: Some(size(px(1024.), px(720.))),
    titlebar: Some(TitlebarOptions {
        title: Some("微光阅读".into()),
        appears_transparent: true,          // 自绘标题栏；Windows/macOS 生效
        traffic_light_position: Some(point(px(16.), px(14.))), // macOS
    }),
    app_id: Some("com.glowreading.app".into()),  // Linux 桌面环境分组 / Windows 身份
    window_background: Bg::MicaBackdrop,        // 书房/手账外壳
    inactive_frame_interval: Some(Duration::from_millis(250)), // 默认 ~30fps 与 0 FPS 目标冲突
    low_power_frame_interval: Some(Duration::from_millis(500)),
    thermal_frame_interval: Some(Duration::from_millis(500)),
    ..Default::default()
};
```

页面切换时的材质规则（**必须写进 DESIGN.md §1.1/§2.1**，因为它同时决定文字渲染模式）：

| 页面 | `WindowBackgroundAppearance` | 理由 |
|---|---|---|
| 书房 `Study` | `MicaBackdrop`（Win11）/ `Blurred`（macOS vibrancy）/ `Opaque`（Linux） | 外壳层，允许环境光透出 |
| 手账 `Journal` | 同书房 | 同上 |
| 书页 `Reader` | **`Opaque`** | 正文区必须不透明；且只有 `Opaque` 才启用亚像素文字抗锯齿（发现 8） |
| 专注 `Zen` | `Opaque` + 隐藏标题栏 | 沉浸；纸面即背景 |
| 电台 `Radio` | `Opaque`（电台自带胡桃底 `#16110E`） | WebGL2 舞台需要确定底色 |

切换实现：`window.set_background_appearance(bg)`（发现 8 提示：绘制中做的修改从下一帧起对文字生效，所以**在页面切换的同一帧开始时切换**）。

### 规格 2 · 自绘标题栏命中区（GPUI）

```rust
// 在标题栏元素的 paint 阶段注册；不可在 prepaint / 事件回调里调用
impl Element for TitleBar {
    fn paint(&mut self, id, bounds, cx) {
        // 1) 拖拽区：整条标题栏减去交互控件
        let drag = cx.insert_hitbox(bounds, HitboxBehavior::Normal);
        cx.insert_window_control_hitbox(WindowControlArea::Drag, drag.id);
        // 2) 关闭键命中区（Snap Layout 依赖系统识别 Max 区域）
        let close = cx.insert_hitbox(close_bounds, HitboxBehavior::Normal);
        cx.insert_window_control_hitbox(WindowControlArea::Close, close.id);
        // ... Max / Min 同理
    }
}
// 右键标题栏拖拽区 → 系统菜单
cx.on_mouse_down(MouseButton::Right, |_, _, window, _| window.show_window_menu(mouse_pos));
// 拖拽：把指针按下交给窗口系统（避免自己算坐标；移动期间可能收不到事件）
cx.on_mouse_down(MouseButton::Left, |_, _, window, _| window.start_window_move());
```

数值约束（对齐微软官方）：标题栏高 **32**（无交互内容）或 **48**（有交互内容，如把「接着读」搜索放进标题栏）；右侧为 caption 按钮预留的宽度取 `AppWindowTitleBar.RightInset`（**物理像素**，需除以 `RasterizationScale`）；关闭键 hover/pressed 保持系统色，不要试图改；标题栏文字/图标在窗口失活时必须换色（`WindowCaptionForegroundDisabled`）。

### 规格 3 · 窗口状态记忆（不自己算坐标）

```rust
// 保存：关窗前 / on_app_quit
if let Some(blob) = window.native_window_state() { state.window_state = Some(blob); }
// 恢复：开窗后（晚于 open_window，且在 show 之前）
if let Some(blob) = state.window_state.as_deref() { window.restore_native_window_state(blob); }
```
回退路径（`native_window_state()` 返回 `None` 时）：自己存 `window.window_bounds()`（`WindowBounds::{Windowed, Maximized, Fullscreen}`）+ `window.display()` 的稳定 `uuid()`（`PlatformDisplay::uuid()` 明确「可持久化、跨重启可用」）。校验规则：恢复前把 bounds 与当前 `cx.displays()` 求交，完全落在某台显示器内才用；否则夹到主显示器工作区。**已知上游行为**：Windows 的 bounds 现在是「可见边框」，保存/恢复会考虑任务栏在顶部或左侧（发现 10）。

### 规格 4 · 系统身份、通知、退出策略

```rust
// 启动早期，早于 open_window 与任何通知（发现 13）
cx.set_app_identity("com.glowreading.app", "微光阅读");

// 托盘常驻：必须把退出策略从默认改为 Explicit
gpui_kit::application().with_quit_mode(QuitMode::Explicit);

// 通知（同 tag 覆盖旧通知）
cx.show_system_notification(SystemNotification {
    tag: "sleep-timer".into(),
    title: "还有 2 分钟入睡".into(),
    body: "声音会慢慢淡出".into(),
    actions: vec![SystemNotificationAction { /* 延后 10 分钟 */ }],
});
cx.on_system_notification_response(|resp, cx| { /* 按 resp.tag 分发 */ });
```

规则：**不使用**系统通知承载任何书名、摘录、批注（`DESIGN.md §5` 的锁与隐私边界）；tag 只能用功能名（`sleep-timer` / `update-ready` / `sync-failed`）。管理员权限下 Windows 收不到通知（发现 21），所以「通知不可用」必须是可接受的降级路径。

### 规格 5 · 0 FPS 与帧预算验收（补齐 DESIGN.md §6.3）

| 场景 | 期望 | 依据 |
|---|---|---|
| 书房静止 10 s | `Window::request_frame` 调用数 = 0；`motion_frame_requests` 增量 = 0 | 窗口只在 GPUI 想画时才被请求帧（上游「只在 GPUI 想要帧时才按 vsync 请求」） |
| 窗口失活（可见但无输入） | 帧间隔 ≥ `inactive_frame_interval`（建议 250ms，不是默认 30fps） | 发现 7 |
| 最小化 / 隐藏 / 其它虚拟桌面（DWM cloaked） | 完全 0 帧（含 `on_next_frame` 与动画） | 上游修复：原先每 vsync 上屏约 3% 单核（发现 9 上下文） |
| **被其它窗口完全遮挡** | **Windows 上无法保证 0 帧**（无遮挡通知） | 发现 9；需降级为「最小化/隐藏/锁屏」或另做前台窗口判断 |
| 低电量 / 热压力 | 帧间隔 ≥ `low_power_frame_interval` / `thermal_frame_interval` | 发现 7 |
| 系统将休眠 | `on_system_sleep` 里只落盘状态、取消工作，**不启动新任务** | 发现 14 |

量化脚本建议（原生侧）：用 `App::debug_state()` 采样 + 自建「帧请求计数器」（包一层 `request_frame`）与 R06 的 CDP `Performance.getMetrics` 双轨；10 s 窗口内两者增量都必须为 0。

### 规格 6 · 启动与资源（对齐 MS Learn 性能实践 + GPUI）

| 项 | 规格 | 依据 |
|---|---|---|
| 启动屏 | 用 GPUI 原生纸面，不创建 WebView2 | R06 已引 MS Learn「不要用 WebView2 画启动屏」 |
| 电台 WebView | 首次进入才创建（`DESIGN.md §6.1` 已有）；冷启动 > 900ms 时不得存在电台实例 | DESIGN.md §6.1 |
| 窗口首帧 | 窗口在首帧呈现之后才首次显示（上游已修「不再空窗/全透明一帧」） | Release Notes |
| 最大化打开 | 直接以最终尺寸出首帧（上游已修「不再先以 restore 尺寸出现」） | Release Notes |
| 字体查找 | 找不到已安装字体时不再阻塞 UI 线程做强制刷新（上游已修）；运行中安装的字体仍可被找到 | Release Notes |
| 装饰动画 | 一律 `AnimationExt::with_animation`（自动遵守 `App::reduce_motion`），禁止裸 `request_frame` 做装饰 | 发现 15 |
| 缺字 | `App::on_missing_glyphs` 接入「设置 → 诊断」，只统计 grapheme 数量与字体族，不记录正文 | 发现 16 + DESIGN.md §5 |

### 壳层高级感清单（按平台）

**Windows 11**

| 做什么 | 难度 | 风险 | 验证方式 |
|---|---|---|---|
| `window_background = MicaBackdrop`（书房/手账），书页切 `Opaque` | 低（一个字段 + 页面切换钩子） | 与 `GPUI_DISABLE_DIRECT_COMPOSITION=true` 的交互未知；Mica 降级时变纯色 | 真机 Win11：书房截图看壁纸采样；切到书页看是否仍为不透明；系统关「透明效果」后是否回退纯色且对比度仍达标 |
| 自绘标题栏（`appears_transparent: true`）+ `insert_window_control_hitbox` | 中 | 失去 Snap Layout / 系统菜单；WebView2 子窗口不能进入标题栏区（内容需下移） | 悬停最大化键是否出 Snap Layout 布局；右键拖拽区是否出系统菜单；拖拽区四周 8 个 resize 边是否等宽 |
| 标题栏内放「接着读」搜索（48px 标题栏） | 中高 | 与 WebView2 矩形分配冲突（R06 约束） | 输入法组合在标题栏输入框是否正常；窗口缩放时 inset 是否重算 |
| `set_app_identity` + 托盘 + `QuitMode::Explicit` | 中 | 关窗即退出的现有习惯被改变；单实例锁与托盘共存 | 关窗后进程仍在、托盘可恢复；再次启动 exe 提示「已由另一个窗口打开」 |
| 全局热键（`global-hotkey`） | 低 | 与其它软件抢键；输入法组合时误触 | 注册/注销各一次；切到中文输入法按热键不误触 |
| SMTC 媒体键 | 中高（接入路径待核实） | 未打包 Win32 取 SMTC 实例的方式未核实 | 锁屏/任务栏媒体面板显示书名与章节；播放/暂停/上一句/下一句可用 |
| 窗口状态记忆（`native_window_state`） | 低 | 多显示器/DPI 变化后恢复越界 | 拔掉副屏后重启；150%↔200% 切换后重启；最大化→关窗→重开仍最大化 |
| 帧预算三旋钮 + 最小化 0 帧 | 低 | 失活 250ms 会让「后台仍在播放的进度条」变卡 | 最小化后任务管理器 CPU；失活窗口的计时器刷新间隔 |

**macOS**

| 做什么 | 难度 | 风险 | 验证方式 |
|---|---|---|---|
| `appears_transparent: true` + `traffic_light_position` + 侧栏/标题栏融为一体 | 中 | 上游已修「设了 `traffic_light_position` 后 hover 字形只在旧位置显示并闪烁」；`gpui-pre 0.3.11` 是否含该修复待核实 | 悬停红绿灯是否出现字形且不闪 |
| `app_owns_titlebar_drag = true` | 低 | 只对 macOS 生效；设错会让窗口不可拖 | 双击标题栏是否正常最大化（不被延迟）；窗口菜单平铺项是否仍在 |
| 语义材质（`sidebar` / `underWindowBackground`）而非 `blur` | 中 | GPUI 只暴露 `Blurred`，具体语义材质需平台层支持（待核实） | 浅色/深色下纸卡与背景层级是否清楚 |
| `Window::set_document_path`（AXDocument） | 低 | 仅 macOS | 读屏是否播报当前书文件 |
| `use_display_p3` | 低 | 颜色与 Windows 不一致（Windows 无 P3 路径） | 与 Windows 同主题截图比对纸色 |

**Linux**

| 做什么 | 难度 | 风险 | 验证方式 |
|---|---|---|---|
| 保持 X11（现状）+ `window_decorations` 显式声明 | 低 | Wayland 上 `set_bounds` 只能改尺寸、不能定位；`WindowVisibility` 依赖 xdg-shell v6 | X11 与 Wayland 各跑一次 smoke |
| CSD（`WindowDecorations::Client`）+ `set_client_inset` + `window_controls()` | 中高 | GNOME 按钮布局解析（上游已修 `WindowButtonLayout::parse` 接受只列 GPUI 不画的按钮的布局） | GNOME / KDE 各看一次标题栏按钮；`window_min_size` 在缩放 >1 时不再被缩到更小（上游已修） |
| `set_input_region`（仅 Wayland）做异形命中 | 高 | X11 需 SHAPE 1.1（上游已支持） | 圆角外点击是否穿透 |
| 托盘 | 中 | `tray-icon` 的 AppIndicator 依赖 GTK3 + `libappindicator`；KSNI 无依赖 | 两种后端各装一次 |

### 本项目当前最明显的 5 个「不像精品」的壳层问题

1. **系统标题栏 + 全程不透明背景**：窗口外观由 Windows 默认 caption bar 决定，与 `DESIGN.md` 的纸墨语言完全脱节；且书页的 WebView2 是子窗口，标题栏区永远是一条系统色带。**修复**：`appears_transparent` + Mica/Opaque 分档（规格 1、2）。
2. **窗口状态零记忆**：每次启动都 `Bounds::centered(None, 1280×820)`，最大化、多显示器、150% 缩放全部丢失。**修复**：`native_window_state()` / `restore_native_window_state()`（规格 3）。
3. **关窗即退出、无托盘、无媒体键**：听书/电台无法后台继续；合上窗口就中断正在听的段落。**修复**：`QuitMode::Explicit` + `tray-icon` + SMTC（规格 4）。
4. **没有系统身份与通知身份**：未调 `set_app_identity`，也没有 `app_id`——toast 归属、任务栏分组、跳转列表/最近文档都拿不到正确身份。**修复**：启动早期 `set_app_identity`（规格 4）。
5. **启动失败是原生 `rfd::MessageDialog`、崩溃只有一个 `last-crash.log`**：没有品牌化的错误面、没有崩溃摘要、没有「下次启动时询问是否上报」的隐私友好通道；同时 `GPUI_DISABLE_DIRECT_COMPOSITION=true` 是全局副作用，代价与必要性从未被量化。**修复**：自绘启动失败纸页 + 崩溃摘要（只含 panic message、版本、OS，不含书名/正文）+ 显式 opt-in 上报。

## 对微光阅读的建议

**P0 立刻做**

- `crates/desktop/src/main.rs`：加 `set_app_identity("com.glowreading.app", "微光阅读")`（开窗前）、`app_id`、三个帧间隔旋钮（`inactive_frame_interval = 250ms` 起）；把 `window_background` 按页面分档（书房/手账 `MicaBackdrop`，书页/专注/电台 `Opaque`），切换点放在 `crates/desktop/src/app/mod.rs` 的页面切换处。**先在真机 Win11 验证 `GPUI_DISABLE_DIRECT_COMPOSITION=true` 下 Mica 是否仍然生效**，不生效就退到「自绘纸纹 + 不透明」的纯 GPUI 方案，不要为了 Mica 去掉该环境变量（R06 已记录它是 WebView 子视图渲染的前提）。
- `crates/desktop/src/main.rs` + `state.json`：用 `native_window_state()` / `restore_native_window_state()` 做窗口状态记忆；回退路径存 `window_bounds()` + 显示器 `uuid()`。**注意**：`state.json` 已有版本契约，新增键必须带默认值且不升状态版本（对齐 README 的「不改表、不升状态版本」原则）——**待与主会话确认是否允许新增键**。
- `DESIGN.md §6.3` 补一条平台落差：Windows 无遮挡通知，「遮挡即 0 FPS」不可保证，只能保证最小化/隐藏/cloaked 0 帧（发现 9）。同时把 `DESIGN.md §6.1` 表格里「遮挡」一格的验收观察点改为「最小化 / 隐藏 / 锁屏」。

**P1 值得做**

- 自绘标题栏（规格 2）：`appears_transparent: true` + `insert_window_control_hitbox` + `show_window_menu` + `start_window_move`。**必须与 Snap Layout 一起验收**；WebView2 矩形不得进入标题栏区（R06 约束）。
- 托盘 + `QuitMode::Explicit`（`tray-icon`），托盘菜单只放「继续阅读 / 打开电台 / 退出」，不放任何书名或摘录（隐私锁）。
- `App::on_missing_glyphs` 接入「设置 → 诊断」，用来回归中文书封面/书摘卡缺字（README 记过 CJK 粗体回退缺字）。
- 全局热键（`global-hotkey`）：默认全部不注册，设置里逐条开启；`DESIGN.md §1.2` 已要求「输入法组合中不截键」，全局热键需同样规避。
- 装饰动效统一改 `AnimationExt::with_animation`，把「减动」交给框架保证（发现 15）。

**P2 观察**

- SMTC 接入路径（未打包 Win32 如何取实例）先做可行性 spike，再决定是否替换 `rodio` 的播放层。
- 自动更新：先定「签名 + 全量包 + passive 安装 + 安装前退出并落盘」的最小形态（对照发现 22），差分更新另议。
- `gpui-kit 0.9.0` → 更高版本 / 上游 `gpui 0.4` 线的迁移预算：`links = "gpui"`、平台 crate 改名、`timer` 返回 `Timer`、`screen-capture` 移除（发现 17）。升级前先把「Mica / 标题栏 / 帧间隔 / 可见性」四类行为在当前版本上跑一遍基线截图与 CPU 采样。
- macOS `use_display_p3`：与 Windows 色彩一致性未评估，先观察。

## 与现有实现的差距

| 现状（只读核对） | 本轮证据指向的差距 | 建议动作 |
|---|---|---|
| `main.rs`：`WindowOptions` 只设 `window_bounds` / `window_min_size` / `titlebar.title` | `window_background`、`app_id`、`icon`、`window_decorations`、`appears_transparent`、三个帧间隔全为默认；`TitlebarOptions` 未设 `appears_transparent` | 规格 1 + 规格 2 |
| `main.rs`：`Bounds::centered(None, size(px(1280.), px(820.)), cx)` | 无任何窗口状态持久化 | 规格 3 |
| `main.rs`：`cx.on_window_closed` → `cx.windows().is_empty()` → `cx.quit()` | 无法后台驻留；`QuitMode` 未显式设置（默认 = macOS Explicit / 其它 LastWindowClosed） | 规格 4（`with_quit_mode(QuitMode::Explicit)`） |
| `main.rs`：无 `set_app_identity` 调用 | Windows AUMID 缺失 → toast 归属/任务栏分组/跳转列表身份不正确 | 规格 4 |
| `main.rs`：`std::panic::set_hook` 写 `last-crash.log`；启动失败用 `rfd::MessageDialog` | 无品牌化错误面、无崩溃摘要、无 opt-in 上报；`rfd` 原生弹窗与纸墨语言不一致 | P0 第 5 项 |
| `main.rs`：`GPUI_DISABLE_DIRECT_COMPOSITION=true`（Windows） | 与 Mica/透明窗口的交互从未验证；R06 记录它是 gpui-webview 示例的「示例特定要求」 | 真机验证后再决定材质方案 |
| `main.rs`：`gpui_kit::platform::linux(WindowingModes::X11)` | 与 `global-hotkey`（Linux 仅 X11）一致；但 Wayland 上的 CSD、`set_bounds` 只改尺寸、`WindowVisibility` 依赖 xdg-shell v6 全部未覆盖 | P2 观察，Linux 先只保 X11 |
| `DESIGN.md §6.1/§6.3`：要求「遮挡 → 停帧」「静止态严格 0 FPS」 | Windows 无遮挡通知，遮挡不可停帧；失活窗口默认 30 fps | 修订 §6.1 表格 + 显式设 `inactive_frame_interval` |
| `DESIGN.md §2.1`：九套空间的 `Backdrop` 是纯色值（`#DCEBF8` 等） | Mica 会在这些纯色之外叠加用户壁纸采样，可能破坏「一空间一强调色」与对比度基线 | 落地 Mica 前先出一版「Mica + 纸卡」的对比度复算表；`DESIGN.md §2.2` 的对比度判定必须对**最终合成色**重算 |
| `DESIGN.md §2.3`：正文用霞鹜文楷/思源宋体 + 拉丁 Newsreader + CJK 回退链 | 未接入 `on_missing_glyphs`，缺字只能靠人眼看 PNG | P1 |
| `crates/desktop/Cargo.toml`：`gpui-kit = "=0.9.0"`、`gpui-webview = "=0.9.0"`、`wry = lb-wry "=0.53.3"` | gpui-kit 0.9.0 → `gpui-pre-platform 0.3.11`（docs.rs 最新 0.3.16 / 2026-12-07）；上游 `gpui` 已是 0.3.0 且 0.4 线在改 | 四者作为一组钉死；升级前做基线 |
| 未见托盘 / 全局热键 / SMTC / 更新相关依赖 | 壳层系统集成整体缺失 | P1/P2 |

## 矛盾与缺口

**矛盾 / 分歧**

1. **Mica 与文字渲染质量互斥。** GPUI 源码把亚像素（LCD）抗锯齿绑定在 `Opaque` 背景上（发现 8），而 Mica/Blurred/Transparent 都会关掉它。对一个以中文长文为主轴、强调「纸墨」的产品，这是必须显式决策的取舍：**书页必须 `Opaque`**；书房/手账的界面字会退化为灰度抗锯齿（macOS/Linux 上游另有「跟随桌面 `font-antialiasing` 设置」的变更，Windows 未提）。**待核实**：`gpui-pre 0.3.11` 是否与上游 `main` 同一实现。
2. **`DESIGN.md §6.1` 的「遮挡即停帧」在 Windows 上不可实现。** `WindowVisibility` 文档直述 Windows 无遮挡通知（发现 9）。规格必须降级，而不是继续写一个无法验收的条目。
3. **两套 GPUI 血缘的 API 同名但行为未知。** `gpui-kit 0.9.0` 走 `gpui-pre*`（longbridge），而本轮引用的多数行为修复来自 zed-industries/gpui 的 `main` 与 Release Notes。字段层面已核对一致（发现 6），但**行为修复是否 cherry-pick 进 0.3.11 未核实**，落地前必须本地验证（`cargo doc -p gpui --no-deps` 后查 `set_background_appearance` / `native_window_state` / `insert_window_control_hitbox`；或直接读 `~/.cargo/registry/src/*/gpui-pre-0.3.11/src/window.rs`）。
4. **R06 记录的 `GPUI_DISABLE_DIRECT_COMPOSITION` 与 Mica 的关系未定。** DirectComposition 关闭时 DWM 的 `DWMWA_SYSTEMBACKDROP_TYPE` 是否仍对 GPUI 的 D3D11 窗口生效，官方文档未覆盖（微软的 Mica 路径走 WinAppSDK 的 `MicaController`，与 DWM 属性是两条路）。**待核实**。
5. **Tauri 的 Acrylic/Blur 性能告警是否适用于 GPUI 自绘窗口**：Tauri 文档的措辞针对其窗口实现，本项目 GPUI 走 D3D11 + DWM，结论方向可信但绝对值不可直接套用。

**缺口 / 未核实**

- 未打包 Win32 桌面应用接入 SMTC 的具体路径（`GetForCurrentView` 是视图作用域；`MediaPlayer` 自动集成需要换播放栈）。本轮该 how-to 页面 404。
- Windows 未打包应用发 toast 所需的开始菜单快捷方式 / AUMID 细节（quickstart 页面 404）；GPUI `set_app_identity` 只覆盖 AUMID。
- `tray-icon` 在 GPUI 事件循环下的线程约束是否满足（Windows 要求「该线程上正运行事件循环」）。
- `gpui-pre 0.3.11` 是否包含：`on_missing_glyphs`、`show_system_notification` / `dismiss_system_notification` / `on_system_notification_response`、`update_jump_list`、`text_scale_factor` / `on_text_scale_factor_change`、`on_system_sleep` / `on_system_wake`、`power_mode`、`reduce_motion`、以及上游 Release Notes 里列的 Windows 行为修复。
- 冷启动 < 1.5 s 的当前实测值（本轮只读代码与文档，未运行）；内存预算与 GPU 占用的实测基线同样缺失。
- macOS vibrancy 在 GPUI 里只暴露 `Blurred`，是否支持 `sidebar` / `underWindowBackground` 等语义材质。
- Linux CSD 的实际表现（`window_decorations` 未设置，上游默认请求 `WindowDecorations::Server`）。
- 自动化 `web_search` 与 `source_check` 全程不可用（Exa 429）；本报告所有结论均以直接抓取的原始页面为准，未做交叉检索。

## 来源清单

**保留（一手 / 官方）**

- [Title bar customization（Windows apps，更新 2026-10-14）](https://learn.microsoft.com/en-us/windows/apps/develop/title-bar) — 自定义标题栏的完整规范、inset/物理像素、Tall、Passthrough、颜色限制
- [Mica material（更新 2026-07-17）](https://learn.microsoft.com/en-us/windows/apps/design/style/mica) — 分层规则、只应用一次、降级条件
- [DWMWINDOWATTRIBUTE](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute) / [DWM_SYSTEMBACKDROP_TYPE](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type) — 各属性的最低 Windows 版本与取值
- [Use Mica material in Win32 apps（更新 2026-11-20）](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-mica-win32) — Win32 + WebView2 的 Mica 前置条件与单线程 apartment
- [App Notifications Overview（更新 2026-10-14）](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/) — 通知能力与「提权应用无法收发通知」
- [SystemMediaTransportControls Class（更新 2025-11-21）](https://learn.microsoft.com/en-us/uwp/api/windows.media.systemmediatransportcontrols?view=winrt-26100) — SMTC 属性/方法/事件清单与自动集成条件
- [zed-industries/gpui `crates/gpui/src/window.rs`（raw）](https://raw.githubusercontent.com/zed-industries/gpui/main/crates/gpui/src/window.rs) — 亚像素渲染与 Opaque 的绑定、`native_window_state`、`insert_window_control_hitbox`、`show_window_menu`、`start_window_move`、`set_background_appearance`、`set_client_inset`、`set_corner_radii`、`window_controls`
- [zed-industries/gpui `crates/gpui/src/platform.rs`（raw）](https://raw.githubusercontent.com/zed-industries/gpui/main/crates/gpui/src/platform.rs) — `WindowVisibility` 的逐平台语义、`Platform` trait 的通知/身份/休眠/热/电源接口
- [zed-industries/gpui `crates/gpui/src/app.rs`（raw）](https://raw.githubusercontent.com/zed-industries/gpui/main/crates/gpui/src/app.rs) — `set_app_identity`、`show_system_notification`、`update_jump_list`、`on_text_scale_factor_change`、`on_missing_glyphs`、`QuitMode`
- [GPUI Release Notes](https://gpui.rs/docs/reference/release-notes/) — 0.4 线破坏性变更与 Windows 行为修复（最小化 0 帧、可见边框 bounds、fallback 字体、kerning、波浪下划线缩放）
- [gpui WindowOptions（0.3.0）](https://docs.rs/gpui/latest/gpui/struct.WindowOptions.html) / [gpui-pre 0.3.11 WindowOptions](https://docs.rs/gpui-pre/0.3.11/gpui/struct.WindowOptions.html) — 20 字段一致；帧间隔默认值与优先级；`app_owns_titlebar_drag` 的 macOS 27 说明
- [gpui-pre 0.3.11 WindowBackgroundAppearance](https://docs.rs/gpui-pre/0.3.11/gpui/enum.WindowBackgroundAppearance.html) — Mica/Mica Alt/Blurred/Transparent/Opaque
- [gpui-pre 0.3.11 Window](https://docs.rs/gpui-pre/0.3.11/gpui/struct.Window.html) — 项目锁定版本确有 `native_window_state` / `set_client_inset` / `window_controls` / `request_frame` 减动提示
- [gpui-kit 0.9.0 Cargo.toml.orig](https://docs.rs/crate/gpui-kit/0.9.0/source/Cargo.toml.orig) / [gpui-kit 0.9.0 features](https://docs.rs/crate/gpui-kit/0.9.0/features) / [gpui-pre-platform 0.3.11 元数据](https://docs.rs/gpui-pre-platform/0.3.11/gpui_platform/struct.WindowOptions.html) — 依赖血缘与版本序列（最新 0.3.16 / 2026-12-07）
- [gpui SystemNotification](https://docs.rs/gpui/latest/gpui/struct.SystemNotification.html) — tag/title/body/actions 语义
- [Tauri Window API（WindowEffects）](https://v2.tauri.app/reference/javascript/api/namespacewindow/) — Acrylic/Blur 的 Windows 性能告警、macOS 语义材质与 Liquid Glass
- [Tauri Updater Plugin](https://v2.tauri.app/plugin/updater/) — 签名强制、installMode 三档、安装前退出、无差分
- [Tauri global-shortcut plugin](https://v2.tauri.app/plugin/global-shortcut/) — 默认零权限
- [Tauri System Tray](https://v2.tauri.app/learn/system-tray/) — 托盘事件模型（对照参考）
- [tray-icon docs.rs](https://docs.rs/tray-icon/latest/tray_icon/) — 平台与线程约束
- [global-hotkey docs.rs](https://docs.rs/global_hotkey/latest/global_hotkey/) — 平台与线程约束（Linux 仅 X11）
- `E:/reading_light/crates/desktop/src/main.rs`、`crates/desktop/Cargo.toml`、`DESIGN.md`（v2.4）、`docs/research/round2/R06-reader-engineering.md`（均只读）

**拒绝 / 降权**

- `learn.microsoft.com/.../integrate-with-system-media-transport-controls`、`.../system-media-transport-controls`、`.../app-notifications-quickstart`、`.../app-notifications-other-frameworks`、`docs.rs/gpui/.../WindowDecorations`、`docs.rs/crate/gpui-kit/0.9.0/dependencies` — 本轮均返回 404，未能取得原文，故相关内容标为「待核实」而非采信记忆。
- Exa 搜索结果（`web_search` 4 次多角度查询全部 429）— 未产生任何可用证据，本报告不引用任何搜索摘要。
