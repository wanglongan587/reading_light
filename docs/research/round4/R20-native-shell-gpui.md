# R20 · 原生壳层与 GPUI：把桌面端做出「高级感」（第四轮增量）

> 相对 `docs/research/round3/R16-desktop-shell-native-feel.md` 的增量。R16 已覆盖：Mica/DWM 属性与降级条件、自定义标题栏规范、`WindowBackgroundAppearance` 与亚像素文字的绑定、`native_window_state`、帧预算三旋钮、托盘/热键/SMTC/更新的外部依赖、`main.rs` 的 `WindowOptions` 现状。
> **本轮只写 R16 之后的新事实**：① gpui-kit / gpui 的版本线与血缘在 2026-11→12 发生了结构性变化；② 官方 `gpui 0.3.0` 到底带没带 R16 引用的那些 Windows 修复；③ gpui-kit 官方文档里可直接落地的动效令牌、0 FPS 度量、无障碍契约、打包签名与包身份；④ 2026 年 Windows 签名与 DWM 的新数字。
> **检索限制（如实记录）**：`web_search` 全程不可用（Exa 免费配额 429；Tavily 无 API Key），**所有结论均通过 `fetch_content` 直接抓取原始页面**（crates.io API、docs.rs、gpui.rs、gpui-kit.com、Microsoft Learn）。未使用 `source_check`。仓库侧只读 `crates/desktop/src/main.rs`、`Cargo.toml`、`src/platform.rs`、`src/prism.rs`、`src/app/mod.rs`（前 440 行）、`src/app/actions.rs`（前 120 行），**未运行任何命令**。

## 摘要（可执行）

1. **版本线已经翻篇，但「高级感」最关键的几项还没进任何已发布版本。** `gpui-kit` 最新 **1.1.0（2026-12-21）**，其依赖已从 longbridge 的 `gpui-pre*` 快照换成 **官方 `gpui =0.3.0` + `gpui_platform =0.3.0`**（zed 官方 crate，2026-12-09 发布）。但官方 0.3.0 的 `Window::start_window_move` 文档仍写「Handle window movement for **Linux and macOS**」——**Windows 自绘标题栏的原生拖动/缩放、Mica→不透明切换时清除残留、右键标题栏出系统菜单、隐藏标题栏的顶边 resize 区**等全部仍在 `main` 的 **Unreleased**。结论：**先做不依赖升级的壳层项（身份、帧预算、0 FPS 度量、a11y、动效令牌），把「自绘标题栏」排到 gpui 0.4 之后**。
2. **0 FPS 可以从「理念」变成「可验收的数字」。** 官方 `gpui-fps` HUD + `gpui::profiler::FrameTimingCollector`（`FrameEvent::Draw` / `FrameEvent::Present`、`dirty_at`、`present_end`）能直接统计「静止 10 秒内 Draw 事件数」。注意 HUD 自带 500 ms 时钟、会产生冷帧，**验收时必须关 HUD 只留 collector**。
3. **动效应从手写改为「令牌 + 可重定向通道」。** gpui-kit 的 `MotionTokens`（`duration_instant/fast/normal/slow`、`easing_enter/exit/move`、`spring_control/spring_move`、`distance_short/medium`）与 DESIGN §6.3 的三档曲线一一对应；Base Motion 的 `transition` / `spring` / `Presence` **只在 delayed/running 期间请求帧**，静止即 0 帧；`gpui_kit::init(cx)` 会自动读取系统减动偏好（macOS/Windows 初始化时读，Linux 走 portal）。**需修订规格**：这些 API 属于 gpui-kit 1.x，项目锁的是 0.9.0，落地前必须先核实 `gpui-base 0.9` 是否已有。
4. **Windows 材质有两个新可用/待用属性，且与亚像素文字的互斥依旧。** `DWMWA_REDIRECTIONBITMAP_ALPHA`（**26100 起**，预乘 alpha 才能透出）与 `DWMWA_BORDER_MARGINS`（文档仍写「**will be supported in an upcoming update to Windows 11 build 26100**」）。材质分档（书房/手账 Mica、书页/专注/电台 Opaque）仍是唯一合规方案。
5. **签名与打包的 2026 现实（对中文个人开发者尤其关键）**：SmartScreen 走信誉积累，**EV 自 2024 起不再即时放行**；**Azure Artifact Signing（原 Trusted Signing）约 $9.99/月，但个人开发者仅限美国/加拿大**——本项目只能走 **OV（$150–300/年，2023-06 起私钥必须存 HSM/硬件令牌）**。Inno Setup 必须「先签 exe → 再打包 → 再签 setup」，且**卸载器需要两遍签名**（Inno 的 signed uninstaller 流程）。

## 关键发现

### A. GPUI / gpui-kit 的版本线与血缘（2026-11 → 2026-12）

1. **结论：`gpui-kit` 已发布 1.1.0（2026-12-21）、1.0.0（2026-12-14）、0.13.0（2026-12-07）；项目锁定的 0.9.0 是 2026-11-02 的一版。** 0.9.0 的依赖是 `gpui-pre =0.3.11` + `gpui-pre-macros =0.3.11` + `gpui-pre-platform =0.3.11`（带 `font-kit`/`x11`/`wayland`/`runtime_shaders`）+ `gpui-base ^0.9.0` + 可选 `gpui-component ^0.9.0`；1.1.0 的依赖变成 `gpui =0.3.0` + `gpui_platform =0.3.0`（`font-kit`/`wayland`/`runtime_shaders`）+ `gpui-pre-macros =0.3.16` + `gpui-base ^1.1.0` + `gpui-component ^1.1.0`，并新增 **`driver`** 特性（`test-support` + `anyhow`/`image`/`serde_json`/`smol`/`objc2*`，Windows 侧拉 `windows ^0.62` 的 `Wdk`/`Wdk_System`/`Win32_Security_Authorization` 等）与可选的 **`gpui-fast`** 后端（`gpui-fast ^0.1.24`）。
   **来源**：[crates.io API · gpui-kit](https://crates.io/api/v1/crates/gpui-kit)、[gpui-kit 1.1.0 dependencies](https://crates.io/api/v1/crates/gpui-kit/1.1.0/dependencies)、[gpui-kit 0.9.0 dependencies](https://crates.io/api/v1/crates/gpui-kit/0.9.0/dependencies)。**证据类型**：官方文档（crates.io 注册元数据）。**置信度**：高。

2. **结论：官方 `gpui 0.3.0` 于 2026-12-09 由 zed-industries/zed 通过 Trusted Publishing 发布（run 48360144821，sha `d68056de…`），crate 体积 5.5 MB，默认特性 `font-kit`/`wayland`/`x11`/`windows-manifest`，仍带 `screen-capture`（`scap` + `windows-capture`）、`inspector`、`profiler`、`leak-detection`、`stacker`。** 上一版是 2025-10-22 的 0.2.2。
   **来源**：[crates.io API · gpui versions](https://crates.io/api/v1/crates/gpui/versions)。**证据类型**：官方文档。**置信度**：高。**推断**：R16 列的「0.4 线破坏性变更」（`links = "gpui"`、平台 crate 改名、移除 `screen-capture`、`timer` 返回 `Timer`）**尚未进入任何已发布版本**，仍是 `main` 的 Unreleased。

3. **结论：`gpui-pre-platform` 每个版本都在 description 里记录了对应的 zed commit**，因此可以精确判断某个上游修复有没有进：0.3.11 = `zed@f816e1f`（2026-11-02，项目当前）、0.3.12 = `zed@d2a4fb6`（11-09）、0.3.13 = `zed@125ca86`（11-16）、0.3.14 = `zed@f126950`（11-23）、0.3.15 = `zed@a36d485`（11-30）、**0.3.16 = `zed@344bcda`（2026-12-07，最新）**。
   **来源**：[crates.io API · gpui-pre-platform](https://crates.io/api/v1/crates/gpui-pre-platform)。**证据类型**：官方文档。**置信度**：高。**用途**：R16 标注的「`gpui-pre 0.3.11` 是否含某上游修复」现在可以用 commit 对照 `zed-industries/gpui` 的 PR 编号逐条核实（本轮未做逐条比对，标为待核实）。

4. **结论：官方 `gpui 0.3.0` 的 `Window` 已具备的壳层能力（docs.rs 0.3.0 页面逐条确认）**：`native_window_state` / `restore_native_window_state`（不透明 blob）、`set_background_appearance`、`set_app_id`、`set_corner_radii`（让平台效果匹配自绘圆角）、`set_client_inset`、`window_controls` / `window_decorations`、`toggle_zoom`、`window_bounds` / `inner_window_bounds`、`set_input_region`（仅 Wayland）、`paint_drop_shadows` / `paint_inset_shadows`（**inset 阴影要在背景之后画**）、`pixel_snap` / `pixel_snap_bounds`（把逻辑值对齐设备像素）、`with_element_state` / `use_keyed_state`、`deferred`（带 priority 与 content_mask）、`with_layer`、`insert_hitbox` / `capture_pointer`、`set_cursor_style`（含整窗 `set_window_cursor_style`）、`set_tooltip`、`request_animation_frame`（文档明确要求装饰动效改用 `AnimationExt::with_animation` 以自动遵守 `App::reduce_motion`）、`on_next_frame`、`visual_viewport_bounds` / `fully_visible_bounds`（保守的可见矩形）、`refresh_interval` / `on_display_change`、`set_document_path`（macOS AXDocument）、`preview_file`。
   **来源**：[docs.rs · gpui 0.3.0 Window](https://docs.rs/gpui/0.3.0/gpui/struct.Window.html)。**证据类型**：官方文档。**置信度**：高。

5. **结论：`gpui 0.3.0` 里 `start_window_move` 的文档是「Handle window movement for Linux and macOS」，即 Windows 自绘框架的原生移动尚未包含。** 与之配套的一批 Windows 修复都还在 **Unreleased**：`gpui_platform_windows: Custom window frames can now start a native move or resize during a mouse press with Window::start_window_move / start_window_resize`；「Switching a window from Mica or Mica Alt to an opaque, transparent or blurred background now clears the Mica backdrop」；「Right-clicking a custom title bar's drag area or calling `Window::show_window_menu` now opens the native system menu」；「Windows with a hidden title bar now have the same resize areas along the top edge and corners」；「Omit the hidden native TitleBar from the Windows UI Automation tree」；「Stop sending a minimized, hidden or DWM-cloaked window a paint on every vsync（原先约 3% 单核）」；「Showing and dismissing system notifications no longer blocks the UI thread」；「App::text_scale_factor 报告 Windows 无障碍文字大小」；「Windows 上做 kerning 与 curs/abvm/blwm 定位」「fallback 字体也在 add_fonts 的字体里找」。
   **来源**：[GPUI Release Notes（Unreleased）](https://gpui.rs/docs/reference/release-notes/)、[docs.rs gpui 0.3.0 Window](https://docs.rs/gpui/0.3.0/gpui/struct.Window.html)。**证据类型**：官方文档 + 一手源码文档。**置信度**：高（对「未发布」这一判断）；**中**（对「0.3.0 一定不含」的推断——依据是 0.3.0 文档措辞与 Unreleased 条目并存，未逐行读 0.3.0 源码）。

6. **结论：`gpui-webview` 也已到 1.1.0（2026-12-21），默认特性 `gpui-pre`；项目锁的 0.9.0 是 2026-11-02 的第一版。** 1.1.0 依赖 `wry` 且带 `inspector`（`wry/devtools`）。
   **来源**：[crates.io API · gpui-webview](https://crates.io/api/v1/crates/gpui-webview)。**证据类型**：官方文档。**置信度**：高。

### B. 0 FPS、动效与无障碍（gpui-kit 官方文档）

7. **结论：`gpui-fps` 提供一个只依赖 `gpui` 的 HUD：`fps_monitor(window, cx)`，显示 `MAX FPS`（`1/mean FRAME`，按平台刷新率封顶）/ `FPS`（present 节奏）、`INTERVAL`、`FRAME`（`Window::draw` 均值）、`P95`、`DROP`（超出预算的帧占比）、`INV`（合并进一帧的失效次数）、`GPU`/`CPU`/`MEM`；数值每 500 ms 重新发布，资源采样取最近 3 秒均值；采样器丢弃挂载前的历史与挂载后最初几帧。** 关键副作用：**HUD 自己每 500 ms 触发一次整窗重绘**（且该帧被采样器排除），所以「开着 HUD 测 0 FPS」一定失败；隐藏两 tick（1 秒）后时钟与资源探针自动停止。
   **来源**：[gpui-kit · 120 FPS and Rendering Models](https://gpui-kit.com/docs/fps)。**证据类型**：官方文档。**置信度**：高。

8. **结论：更底层的验收通道是 `gpui::profiler`：`FrameTimingCollector::new()` + `collect_unseen()` 产出 `FrameEvent::Draw` / `FrameEvent::Present`（可按 `window_id` 过滤），`FrameTiming` 提供 `draw_start`/`draw_end`/`present_end`/`dirty_to_draw_duration()` 与 `PresentTiming`；`gpui::profiler::set_trace_enabled(true)` 开启（关闭会清空缓冲）。** 文档明确区分：`FRAME = draw_end - draw_start` 只代表 CPU 侧绘制完成，**不代表平台提交、GPU 或上屏时间**。
   **来源**：同上。**证据类型**：官方文档。**置信度**：高。

9. **结论：gpui-kit 的动效分三层，且每层的「谁拥有变化的值」不同。** ① GPUI `Animation` / `AnimationExt::with_animation(id, animation, animator)`：一次播放的固定序列，**ID 稳定=续播、改 ID=重播、移除包装=终止**，不会自动从当前渲染值接续；② **Base Motion**（`gpui_kit::base`）：`transition(id, target, Transition::new(Duration).easing(..), window, cx)` / `transition_with_status`（返回 `Idle|Delayed|Running|Finished`）、`spring(id, target, Spring::new(Duration).with_damping(..))`（**保留位置与速度**，可重定向）、`Presence::new(id, present).transition(..).sample(window, cx)`（`should_render()` / `progress`，**退出期保持挂载**）、`Keyframes`/`Timing`/`animate_keyframes`、`Sequence`、`Stagger`、`MotionReveal`（测量子元素高度并按 progress 裁剪）、`TransitionState`（跨虚拟行持有）；**只在 delayed/running 时请求帧**；③ Component 层用 `cx.theme().motion_tokens()`。
   **来源**：[gpui-kit · Animation](https://gpui-kit.com/docs/animation)。**证据类型**：官方文档。**置信度**：高。

10. **结论：`MotionTokens` 的字段是 `duration_instant` / `duration_fast` / `duration_normal` / `duration_slow`、`easing_enter` / `easing_exit` / `easing_move`、`spring_control` / `spring_move`、`distance_short` / `distance_medium`。** 组件示例：`switch.rs` 用 `spring_move` 采样 `(id, "thumb")` 通道（默认 280 ms），`resizable.rs` 用 `duration_fast` + `easing_move` 采样长度与不透明度两条通道，`collapsible.rs` 需要 `.motion_id(id)` 才有可逆展开。
    **来源**：同上。**证据类型**：官方文档。**置信度**：高。**待核实**：`easing_*` 是否能表达 `cubic-bezier(.22,1,.36,1)` 这类自定义曲线（文档只提到 `Easing::EaseOut`/`EaseInOut` 与 `with_easing(f)` 自定义函数）。

11. **结论：减动是框架级保证。** `cx.reduce_motion()` 读、`cx.set_reduce_motion(..)` 写；`gpui_kit::init(cx)` 会初始化 Base 的系统偏好处理（**macOS/Windows 在初始化时读取**，Linux 跟随桌面 portal 变化）；可用 `gpui_kit::base::apply_system_reduce_motion(cx)` 重新读取。开启减动后：GPUI 一次性动画直接渲染终点、循环动画渲染起点、**两者都不再请求动画帧**；Base 的 transition/spring/keyframes/presence/sequence 全部吸附到目标或终态并停止请求帧（`Transition::reduced_motion(ReducedMotion::Continue)` 可保留时序，**只应用于非空间效果如淡入**）。
    **来源**：同上。**证据类型**：官方文档。**置信度**：高。

12. **结论：帧请求有三个容易踩的坑（与「静止态 0 FPS」直接相关）。** ① `window.on_next_frame(cb)` **只产生帧需求、不 dirty 窗口**，在回调里改外部窗口状态要自己 `window.refresh()`；② `window.request_animation_frame()` 在 gpui-pre 0.3.16 实现里会立即调用 `current_view()`，**只能在渲染路径内用**；③ 在 `render` 里无条件 `cx.notify()` / `window.refresh()` / `request_animation_frame()` 会制造常驻工作。GPUI 的模型是「按需失效 → 合并 → 绘制」，**不需要因为显示器是 120 Hz 就每秒重建 120 次元素树**。
    **来源**：[gpui-kit · Window](https://gpui-kit.com/docs/window)、[gpui-kit · FPS](https://gpui-kit.com/docs/fps)。**证据类型**：官方文档。**置信度**：高。

13. **结论：无障碍契约（AccessKit）有明确的「最小可用集」与两个常见误区。** ① 元素必须**同时**有稳定 `ElementId` 和非空 role 才会进无障碍树（`Role::GenericContainer` 会被过滤）；② 可用构建器：`.role(..)`、`.aria_label(..)`、`.aria_description(..)`、`.aria_selected`、`.aria_expanded`、`.aria_toggled`、`.aria_value`、`.aria_numeric_value`、范围/集合属性、`.aria_keyshortcuts`（**只播报不绑键**）、`.aria_active_descendant`；③ **当前 `div` API 没有通用 `.aria_disabled(..)`**（Unreleased 才加 `StatefulInteractiveElement::aria_disabled`），disabled 行为要靠「尝试激活后状态未变」来验证；④ 不存在 `aria-labelledby` / `aria-describedby` / `aria-controls`，**相邻的可见标签不会自动命名控件**，必须显式 `Input::aria_label(..)` / `Button::accessibility_label(..)`；⑤ 状态播报要用 `LiveRegion::new(id, text)`（写 AccessKit `live` 属性，**ID 必须稳定**，否则会被当成新节点重播；`.assertive()` 打断当前语音）；⑥ 焦点环只在「键盘到达」时画：`focus.is_focused(window) && window.last_input_was_keyboard()`；⑦ `test-support` 的 `ElementSnapshot`（`role/label/description/placeholder/value/focused/checked/indeterminate/selected/expanded`）**只证明 GPUI 树，不证明读屏播报**；`None` 表示「属性不可用」而不是 `false`。
    **来源**：[gpui-kit · Accessibility](https://gpui-kit.com/docs/accessibility)。**证据类型**：官方文档。**置信度**：高。

14. **结论：原生边界（WebView）的官方结论与本项目现状一致。** GPUI **不绘制** WebView 像素，OS 拥有该子视图；`ContentMask`/hitbox **不能改变其合成顺序**；当前 `gpui-webview` **没有把 GPUI overlay 放到原生子视图之上的 API**（popover/dialog/tooltip 不能可靠覆盖它）；Windows 示例要求在 `gpui_kit::application()` **之前**设 `GPUI_DISABLE_DIRECT_COMPOSITION=true`；Linux 只能 X11/XWayland（Wayland 无等价嵌入路径）；WebView 的 bounds 在 macOS/Windows 用逻辑像素、Linux 用设备像素。
    **来源**：[gpui-kit · Native Extensions](https://gpui-kit.com/docs/native-extension)。**证据类型**：官方文档。**置信度**：高。**对照**：与 `AGENTS.md §4.2`「原生纸签与抽屉在 WebView 外分配互不相交的矩形」完全一致——本项目的做法是对的，且这是**框架限制**而非保守选择。

15. **结论：原生菜单有现成组件 `gpui_kit::component::native_menu::NativeMenu`。** Windows 走 Win32 `CreatePopupMenu` + `TrackPopupMenuEx` + `DestroyMenu`（需把逻辑像素转物理像素再 `ClientToScreen`），macOS 走 AppKit `NSMenu`，Linux 回退为 GPUI 绘制的 `PopupMenu`（受窗口边界裁剪）。用法：`NativeMenu::new().menu("Copy", Box::new(Copy)).show(position, window, cx)`，`position` 是窗口内逻辑坐标；支持分隔符/子菜单/禁用/勾选/图标，可 `NativeMenu::from(gpui_kit::Menu)` 复用已有菜单定义；**必须先聚焦目标 action handler**，选中项通过 `Window::dispatch_action` 派发。
    **来源**：同上。**证据类型**：官方文档。**置信度**：高。

### C. Windows 材质、任务栏与包身份

16. **结论：`DWMWINDOWATTRIBUTE`（文档更新 2026-03-09）里与本项目相关的最低版本：** `DWMWA_USE_IMMERSIVE_DARK_MODE` / `DWMWA_WINDOW_CORNER_PREFERENCE` / `DWMWA_BORDER_COLOR`（`DWMWA_COLOR_NONE = 0xFFFFFFFE` 可做「圆角无边框」，`DWMWA_COLOR_DEFAULT = 0xFFFFFFFF` 复位）/ `DWMWA_CAPTION_COLOR` / `DWMWA_TEXT_COLOR` / `DWMWA_VISIBLE_FRAME_BORDER_THICKNESS` = **Windows 11 22000**；`DWMWA_SYSTEMBACKDROP_TYPE` = **22621**；**`DWMWA_REDIRECTIONBITMAP_ALPHA` = 26100**（开启后窗口重定向位图必须含**预乘 alpha**，否则按不透明处理；默认 false）；**`DWMWA_BORDER_MARGINS`**（`FRAME_MARGIN`，四边向内距离，全 0 关闭覆盖，非零值必须 ≥ 1，会强制窗口有边框并裁掉边框覆盖/之外的内容）文档仍写「**This value will be supported in an upcoming update to Windows 11 build 26100**」。
    **来源**：[DWMWINDOWATTRIBUTE](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute)。**证据类型**：官方文档。**置信度**：高。

17. **结论：任务栏进度/叠加图标/缩略图工具栏走 `ITaskbarList3`（CLSID_TaskbarList，Windows 7 起）：`SetProgressState`、`SetProgressValue`、`SetOverlayIcon`、`SetThumbnailTooltip`、`SetThumbnailClip`、`ThumbBarAddButtons`/`ThumbBarSetImageList`/`ThumbBarUpdateButtons`、`RegisterTab`/`SetTabOrder`/`SetTabActive`/`UnregisterTab`。** 硬前置：应用必须先 `RegisterWindowMessage(L"TaskbarButtonCreated")` 并在 wndproc 里收到该消息，**之后**才能调用任何 `ITaskbarList3` 方法；应用不能自行固定到任务栏。
    **来源**：[ITaskbarList3](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-itaskbarlist3)（更新 2024-02-22）。**证据类型**：官方文档。**置信度**：高。**与规格冲突**：`DESIGN.md` 规定「全书进度只有正文页脚一处」。任务栏进度是**系统外壳**而非应用内第二处进度，但把它算作「进度」需要主会话裁定；本报告按「需修订规格」标注。

18. **结论：未打包（unpackaged）应用没有 package identity，因此拿不到后台任务、推送通知、共享目标、自定义上下文菜单扩展、基于清单的文件类型/协议关联等能力；`E_ILLEGAL_METHOD_CALL` / `APPMODEL_ERROR_NO_PACKAGE` 就是身份缺失的信号。** 最低摩擦的补救是 **packaging with external location（稀疏包，Windows 10 2004 / build 19041 起）**：注册一个轻量身份包，**二进制仍由自有安装器管理、不进包**，同时解锁身份门控能力。分发模型对照：MSIX（Store 签名免费、Store 托管更新、差分下载、干净卸载）/ 外部位置（保留自有安装器，可提交 MSI/EXE 到 Store）/ 未打包（API 与文件系统完全不受限）。
    **来源**：[Packaging overview（更新 2026-08-29）](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/packaging/)。**证据类型**：官方文档。**置信度**：高。**对 R16 的补正**：R16 把「未打包 Win32 如何拿 SMTC / 发 toast」标为待核实；本轮给出的可行路径是**稀疏包身份**（GPUI 侧仍需 `set_app_identity` 提供 AUMID）。

19. **结论：2026 年的 Windows 代码签名选项与价格（文档更新 2026-11-10）。** Microsoft Store（MSIX）**免费且由 Store 重签，用户看不到 SmartScreen 警告**；Store 的 MSI/EXE 路径**不重签**，必须用链到 Microsoft Trusted Root Program CA 的证书（自签不接受）；**Azure Artifact Signing（原 Trusted Signing）约 $9.99/月**，无需硬件令牌、可直接接 CI/CD，**组织限美国/加拿大/欧盟/英国，个人开发者仅限美国与加拿大**，SmartScreen **仍需信誉积累**（连续发布用同一签名身份可继承信誉）；**OV 证书 $150–300/年**，**自 2023 年 6 月起 CA/B Forum 要求私钥存 HSM 或硬件令牌**；**EV 证书 $400+/年，自 2024 年起不再即时绕过 SmartScreen**，官方明确「不再推荐为绕过 SmartScreen 而买 EV」；自签只适合开发/企业内网；开源项目可申请 **SignPath Foundation 免费 OV 级签名**。
    **来源**：[Code signing options for Windows app developers](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options)、[What is Artifact Signing?（更新 2026-08-03）](https://learn.microsoft.com/en-us/azure/artifact-signing/overview)。**证据类型**：官方文档。**置信度**：高。**推断**：本项目若以中文个人开发者身份直接分发，**Artifact Signing 不可用**，现实选项是 OV（HSM）或先上 Store（MSIX 免费签名）。

20. **结论：gpui-kit 官方打包规范（可直接照抄的顺序与坑）。** Windows：推荐 **Inno Setup**，`AppId` 必须稳定（升级靠它）；**先签应用 exe，再放进 ZIP/安装器，最后签 setup `.exe`**；**Inno 的卸载器内嵌在 setup 里，签 setup 不会签到卸载器**，必须配置 Inno 的 signed uninstaller 两遍构建流程。macOS：Developer ID + hardened runtime（`codesign --force --timestamp --options runtime`），**从内向外逐个签嵌套代码，不要用 `codesign --deep` 代替顺序**，`notarytool submit --wait` 后必须确认 **Accepted**（`--wait` 本身不是成功判据），再 `stapler staple` + `stapler validate`；ad-hoc 签名（`--sign -`）不能替代公证。Linux：`.deb` 需 `dpkg-deb --root-owner-group --build`，桌面项用绝对 `Exec` 路径。通用：**在下载到的产物上做最终校验**（版本、架构、包身份、校验和、签名），并做 N → N+1 覆盖安装与卸载残留检查。
    **来源**：[gpui-kit · Packaging Desktop Apps](https://gpui-kit.com/docs/packaging)。**证据类型**：官方文档。**置信度**：高。

21. **结论：更新链路的官方建议是「谁拥有安装，就由谁更新」。** 可写目录的单二进制便携版可用 `self_update 1.3`（`default-features = false`，特性 `ureq`/`rustls`/`github`/`archive-tar`/`compression-tar-gz`/`archive-zip`/`compression-zip-deflate`/`checksums`，用 `checksum_from_asset("SHA256SUMS")`）；**Inno Setup 安装的 Windows 应用应由安装器负责更新**（运行中的进程会锁 exe）；macOS `.app` 必须整包替换并重新验签（只换 `Contents/MacOS/<binary>` 会破坏签名）；DEB/RPM 交给包管理器。UI 侧建议状态机 `Idle / Checking / Available / Downloading / Verifying / ReadyToRestart / Failed`，阻塞下载/哈希/解压放后台线程，**不要在 `render` 或点击回调里跑**；`SHA256SUMS` 只防损坏，**不证明发布者**；不要在分发出去的 exe 里嵌私有发布令牌。
    **来源**：[gpui-kit · Auto Update](https://gpui-kit.com/docs/auto-update)。**证据类型**：官方文档。**置信度**：高。

## 可直接落地的规格

### 规格 1 · GPUI 高级感清单（15 项，含 API 与代码骨架）

> 标注 **[0.9.0 可用]** = 只用 `gpui-pre 0.3.11` 已确认存在的 API（R16 已核对 docs.rs 0.3.11）；**[需 1.x]** = 依赖 gpui-kit 1.x / Base Motion / `gpui-fps`，落地前必须核实 `gpui-base 0.9`；**[需 0.4]** = 依赖尚未发布的 GPUI 修复。

| # | 项 | 关键 API | 成本 | 风险 |
|---|---|---|---|---|
| 1 | 窗口状态记忆（**已实现**，保留） | `native_window_state()` / `restore_native_window_state()` / `window_bounds()` / `display().uuid()` | — | 多显示器/DPI 变化越界（现有 `resolve_window_bounds` 已做显示器内校验） |
| 2 | 系统身份 + 窗口 app_id **[0.9.0 可用]** | `cx.set_app_identity(id, name)`（**开窗前**）、`WindowOptions.app_id` | 小 | 与包身份（AUMID）重复或不一致 |
| 3 | 帧预算三旋钮 **[0.9.0 可用]** | `inactive_frame_interval` / `low_power_frame_interval` / `thermal_frame_interval` | 小 | 失活窗口里的计时刷新变慢 |
| 4 | 材质分档（书房/手账 Mica，书页/专注/电台 Opaque）**[0.9.0 可用]** | `WindowOptions.window_background` / `Window::set_background_appearance` | 小 | 只有 Opaque 才有亚像素文字；`GPUI_DISABLE_DIRECT_COMPOSITION=true` 下 Mica 是否生效未验证 |
| 5 | 文字渲染质量闭环 **[0.9.0 可用]** | `cx.text_system().add_fonts(..)`、`App::on_missing_glyphs` | 小 | 缺字报告有界队列会丢 |
| 6 | 像素对齐与圆角/阴影 **[0.9.0 可用]** | `Window::pixel_snap` / `pixel_snap_bounds`、`paint_drop_shadows` / `paint_inset_shadows`、`Window::set_corner_radii` | 小 | inset 阴影必须画在背景之后；圆角 6–8px 走令牌 |
| 7 | 0 FPS 度量（collector 而非 HUD）**[需 1.x / profiler]** | `gpui::profiler::set_trace_enabled(true)`、`FrameTimingCollector` | 小 | 采样本身要在 release 构建下跑 |
| 8 | 动效令牌对齐 DESIGN §6.3 **[需 1.x]** | `cx.theme().motion_tokens()`（`duration_fast`/`easing_enter`/`easing_exit`/`easing_move`） | 中 | 需核实能否表达自定义 cubic-bezier |
| 9 | 抽屉/纸签的进出场改用可重定向通道 **[需 1.x]** | `transition(id, target, Transition::new(..), window, cx)`、`Presence` | 中 | 通道 ID 必须稳定；退出期要保持挂载 |
| 10 | 装饰动效统一 `with_animation` + 框架减动 **[0.9.0 可用]** | `AnimationExt::with_animation(id, Animation::new(d), f)`、`cx.reduce_motion()` | 中 | 一次性动画不会从当前值接续，反向要用 spring |
| 11 | 无障碍最小集 **[0.9.0 可用]** | `.id()` + `.role()` + `.aria_label()`、`LiveRegion`、焦点环 `is_focused && last_input_was_keyboard` | 中 | 无 `aria_disabled`；相邻文本不会自动命名控件 |
| 12 | 自绘标题栏 + Snap Layout **[需 0.4]** | `TitlebarOptions.appears_transparent`、`insert_window_control_hitbox`、`show_window_menu`、`start_window_move` | 大 | 0.3.0 上 Windows 拖动/系统菜单/顶边 resize 都不可靠 |
| 13 | 原生右键菜单（书海/书架）**[需 1.x 组件层]** | `NativeMenu::new().menu(..).show(pos, window, cx)` | 小 | Linux 回退为窗口内 GPUI 菜单；必须先聚焦 handler |
| 14 | 任务栏进度 / 叠加图标 **[需修订规格]** | `ITaskbarList3::SetProgressValue/SetProgressState/SetOverlayIcon` + `TaskbarButtonCreated` | 中 | 与「全书进度只有正文页脚一处」冲突 |
| 15 | 托盘常驻 + 显式退出 **[0.9.0 可用 + 外部 crate]** | `with_quit_mode(QuitMode::Explicit)`、`tray-icon` | 中 | 改变「关窗即退出」的既有行为；托盘菜单不得含书名/摘录 |

代码骨架（可直接抄，标注了阶段约束）：

```rust
// ① 启动早期：身份必须早于开窗与任何通知
cx.set_app_identity("com.glowreading.app", "微光阅读");

// ② 帧预算：默认失活 30fps 与「静止态 0 FPS」冲突，显式放慢
let options = WindowOptions {
    window_bounds: Some(restored_bounds.unwrap_or_else(|| {
        WindowBounds::Windowed(Bounds::centered(None, initial_size, cx))
    })),
    window_min_size: Some(size(px(1024.), px(720.))),
    app_id: Some("com.glowreading.app".into()),
    window_background: WindowBackgroundAppearance::Opaque, // 书页必须 Opaque（亚像素文字）
    inactive_frame_interval: Some(Duration::from_millis(250)),
    low_power_frame_interval: Some(Duration::from_millis(500)),
    thermal_frame_interval: Some(Duration::from_millis(500)),
    titlebar: Some(TitlebarOptions { title: Some("微光阅读".into()), ..Default::default() }),
    ..Default::default()
};

// ③ 页面切换时换材质（绘制中的修改从下一帧起对文字生效 → 在切换帧开头调用）
window.set_background_appearance(match page {
    Page::Shelf | Page::Journal | Page::Themes | Page::Journey => WindowBackgroundAppearance::MicaBackdrop,
    Page::Reader | Page::Radio => WindowBackgroundAppearance::Opaque,
});

// ④ 装饰动效：一律 with_animation（自动遵守 reduce_motion），ID 稳定=续播 / 改 ID=重播
div().child("已保存")
    .with_animation(("save-notice", generation), Animation::new(Duration::from_millis(140)),
                    |el, p| el.opacity(p));

// ⑤ 可重定向的进出场（需 1.x）：退出期保持挂载，静止后不再请求帧
let sample = Presence::new("paper-drawer", self.drawer_open)
    .transition(Transition::new(Duration::from_millis(100)).easing(Easing::EaseOut))
    .sample(window, cx);
if sample.should_render() { drawer().opacity(sample.progress) } else { div() }

// ⑥ 无障碍最小集：id + role + 显式名称；相邻文本不会自动命名控件
div().id("shelf-status").role(Role::Status).aria_label(status.clone()).child(status)
Input::new(&self.query).id("query").aria_label("搜索书名或作者")

// ⑦ 焦点环只在键盘到达时出现
let focus_visible = self.focus.is_focused(window) && window.last_input_was_keyboard();
div().id("card").role(Role::Button).track_focus(&self.focus)
    .when(focus_visible, |c| c.focus_ring_style(window, cx))

// ⑧ 0 FPS 验收（release 构建；不要同时开 gpui-fps HUD）
gpui::profiler::set_trace_enabled(true);
let collector = gpui::profiler::FrameTimingCollector::new();   // 保活
// 静止 10 s 后：
let events = collector.collect_unseen();
let draws = events.iter().filter(|e| matches!(e, FrameEvent::Draw { .. })).count();
assert_eq!(draws, 0, "静止态必须 0 次 draw");
```

### 规格 2 · Windows 材质接入方案（含风险）

| 页面 | 外观 | 理由 |
|---|---|---|
| 书房 / 手账 / 主题 / 旅程 | `MicaBackdrop`（Win11 22621+）/ `Blurred`（macOS）/ `Opaque`（Linux） | 外壳层允许环境光透出；Mica 只做最底层、整个应用只应用一次 |
| 书页 / 专注 / 电台 | **`Opaque`** | 正文区必须不透明；**只有 `Opaque` 才启用亚像素（LCD）文字抗锯齿** |

风险与前置（每条都要真机验证）：

1. **`GPUI_DISABLE_DIRECT_COMPOSITION=true` 与 Mica 的交互未知**：微软的 Mica 有两条路（WinAppSDK `MicaController` 与 DWM `DWMWA_SYSTEMBACKDROP_TYPE`），GPUI 走后者；DirectComposition 关闭时是否仍生效**未验证**。不生效就退到「自绘纸纹 + 不透明」，**不要为了 Mica 去掉该环境变量**（它是 WebView 子视图渲染的前提）。
2. **Mica→Opaque 的残留清除是 Unreleased 修复**：当前版本切回 Opaque 可能残留 Mica 底色。规避：切页时先 `set_background_appearance(Opaque)` 再在同一帧铺满不透明 Backdrop，或干脆全程 Opaque。
3. **对比度必须对最终合成色重算**：`DESIGN.md §2.1` 的九套空间 Backdrop 是纯色值，Mica 会叠加用户壁纸采样；落地前出一版「Mica + 纸卡」对比度复算表（`scripts/check-contrast.mjs` 的判定对象要改成合成色）。
4. **系统降级**：关透明效果 / 电池节能 / 低配硬件 / 窗口失活 / Windows < 22000 时 Mica 退化为纯色；高对比度模式下用户看到自己的背景色——降级后对比度仍须达标。
5. **亚像素文字的取舍**：书房/手账的界面字在 Mica 下退化为灰度抗锯齿；这是必须显式接受的代价（长文正文在书页，不受影响）。
6. **自绘标题栏不要现在做**：0.3.0 上 Windows 缺原生移动/缩放、系统菜单、顶边 resize 区一致性、UIA 树去重；且 `DWMWA_BORDER_MARGINS` 仍未发布，「圆角无边框」只能靠 `DWMWA_BORDER_COLOR = DWMWA_COLOR_NONE`（22000+）。
7. **透明窗口的新选项（26100+）**：`DWMWA_REDIRECTIONBITMAP_ALPHA` 要求重定向位图含预乘 alpha，否则按不透明处理——在 GPUI 的 D3D11 路径上是否满足**未验证**，不要据此设计半透明窗口。

### 规格 3 · 0 FPS / 动效验收表（补齐 DESIGN §6.3）

| 场景 | 期望 | 度量方式 |
|---|---|---|
| 书房静止 10 s | `FrameEvent::Draw` 计数 = 0 | profiler collector（**关 HUD**） |
| 窗口失活（可见、无输入） | 帧间隔 ≥ `inactive_frame_interval`（建议 250 ms，不用默认 30 fps） | collector 的 present 间隔 |
| 最小化 / 隐藏 / 其它虚拟桌面 | 0 帧（含 `on_next_frame` 与动画） | 上游修复在 Unreleased；当前版本需实测 |
| **被其它窗口完全遮挡** | **Windows 上无法保证**（无遮挡通知） | 需降级为「最小化/隐藏/锁屏」或自建前台判断（项目已有 `is_window_foreground_visible()`） |
| 抽屉进入 / 退出 | 进入 140 ms、退出 100 ms；只动 transform/opacity/clip-path | 令牌 + `transition`/`Presence` 通道 |
| 减动开启 | 一次性动画直接到终点、循环动画停在起点、**不请求动画帧** | `cx.set_reduce_motion(true)` 冒烟 |
| 低电量 / 热压力 | 帧间隔 ≥ `low_power_frame_interval` / `thermal_frame_interval` | `App::power_mode()` / `thermal_state()` |

### 规格 4 · 打包与签名最小可行链路（Windows 优先）

1. 产物：`cargo build --release --locked` → **先 Authenticode 签 `glow-reading.exe`**。
2. 安装器：Inno Setup，`AppId` 固定（如 `GlowReading.App`）、`ArchitecturesAllowed=x64compatible`、用户级安装（避免提权）；**再签 setup `.exe`**；**卸载器走 Inno 的 signed uninstaller 两遍构建**。
3. 证书：中文个人开发者 → **OV（$150–300/年，私钥必须在 HSM/硬件令牌）**；若项目开源可评估 **SignPath Foundation**（免费 OV 级）。**不要为绕过 SmartScreen 买 EV**（2024 起无效）。用同一签名身份连续发布以积累 SmartScreen 信誉。
4. 更新：由**安装器**负责（不要用 `self_update` 覆盖 Inno 管理的目录）；UI 状态机 `Idle/Checking/Available/Downloading/Verifying/ReadyToRestart/Failed`，下载与哈希在后台线程，**安装前落盘状态并退出**。
5. 可选：若需要通知/后台任务等身份门控能力，用**稀疏包（packaging with external location，Win10 2004+）**拿 package identity，二进制仍由 Inno 管理。
6. 发布校验：在**下载到的产物**上核对版本/架构/包身份/SHA-256/签名，并在干净 VM 上做 N → N+1 覆盖安装与卸载残留检查。

## 落地候选 Top 5

1. **系统身份 + 帧预算三旋钮 + 材质分档（Opaque 默认）** — 一句话：把「书房/手账吃 Mica、书页强制 Opaque、失活窗口降到 250 ms」写进开窗与页面切换。落在 `crates/desktop/src/main.rs`（`WindowOptions`，约 136–153 行）与 `crates/desktop/src/app/mod.rs` 的页面切换处。成本：小。风险：Mica 与 `GPUI_DISABLE_DIRECT_COMPOSITION` 的交互、Mica→Opaque 残留、对比度需对合成色重算。**是否需修订 DESIGN.md**：需要——§2.1 补「材质分档与降级」、§2.2 补「对比度按最终合成色判定」、§6.3 补「失活帧间隔」。证据强度：强（DWM 官方 + GPUI 源码 + docs.rs）。
2. **0 FPS 硬验收（profiler collector 采样脚本）** — 一句话：用 `FrameTimingCollector` 在 release 构建下断言「静止 10 s 内 Draw 事件 = 0」，并把「遮挡」一格降级为「最小化/隐藏/锁屏」。落在 `crates/desktop`（新增诊断入口，`--check-idle` 之类的只读采样）与 `docs/DESIGN_REVIEW.md` §7 门禁表。成本：小。风险：采样代码本身不能引入常驻帧；`profiler` 特性要开。**是否需修订 DESIGN.md**：需要——§6.1/§6.3 的「遮挡即停帧」在 Windows 上不可验收。证据强度：强（gpui-kit FPS 文档 + GPUI profiler API）。
3. **动效令牌化：DESIGN §6.3 的 140/100 ms 与三条曲线进 `MotionTokens`，抽屉/纸签改 `transition`/`Presence`** — 一句话：把「手写动画 + 应用自管减动」换成「主题令牌 + 可重定向通道」，静止即 0 帧、减动由框架保证。落在 `crates/desktop/src/app/*`（抽屉/纸签/弹层）与主题初始化处。成本：中。风险：**依赖 gpui-kit 1.x**（`gpui-base 0.9` 是否有 Base Motion 未核实）；`easing_*` 能否表达自定义 cubic-bezier 未核实；一次性 `with_animation` 不能从当前值接续反向。**是否需修订 DESIGN.md**：不需要改数值，但需要在 §6.3 补「实现通道与 ID 稳定性约定」。证据强度：中（官方文档 + 待核实的版本可用性）。
4. **无障碍最小集（id + role + 显式名称 + LiveRegion + 键盘焦点环）** — 一句话：给书页工具条、书架卡片、设置项补上稳定 ID、role 与 `aria_label`，状态变化用 `LiveRegion`，焦点环只在键盘到达时出现。落在 `crates/desktop/src/app/*` 的可交互元素与 `crates/desktop/src/app/tests`。成本：中。风险：无 `aria_disabled`（disabled 只能靠行为验证）；相邻文本不会自动命名控件；headless 快照不证明读屏播报，必须真机用读屏复核。**是否需修订 DESIGN.md**：不需要（属实现契约），建议在 §1.2 或 UI_TRIAGE_CONTRACT 补一条「可交互元素必须有 id+role+名称」。证据强度：强（gpui-kit Accessibility 文档）。
5. **打包与签名链路（Inno + OV/HSM + 安装器负责更新）** — 一句话：定下「先签 exe → 打包 → 再签 setup → 卸载器两遍签名」的固定顺序，并明确不用 EV、不用 `self_update` 覆盖 Inno 目录。落在仓库的打包脚本/`packaging.iss` 与发布文档。成本：中。风险：个人开发者无法用 Artifact Signing（仅美/加）；OV 私钥必须 HSM；SmartScreen 信誉需时间积累。**是否需修订 DESIGN.md**：不需要。证据强度：强（Microsoft Learn 2026-11-10 + gpui-kit Packaging）。

## 与现有实现的差距

| 现状（只读核对） | 本轮证据指向的差距 | 建议 |
|---|---|---|
| `crates/desktop/src/main.rs:136–153`：`WindowOptions` 只设 `window_bounds` / `window_min_size` / `window_background`（Mica 仅 `GLOW_MICA=1` 评估用）/ `titlebar.title` | 无 `app_id`、无 `icon`、无三个帧间隔、无 `appears_transparent`、无 `window_decorations` | 规格 1 第 2/3/4 项 |
| `main.rs` 全文（只读）**未见** `set_app_identity` 调用 | Windows AUMID 缺失 → toast 归属 / 任务栏分组 / 跳转列表身份不正确 | 开窗前调用 |
| `main.rs`（约 156–166 行）：`on_window_should_close` 里 `capture_window_state` + 落盘 `window-state.json`（含 native blob、bounds、maximized、fullscreen、display_uuid、版本校验、多显示器内校验、单元测试） | **窗口状态记忆已实现**（R16 的 P0 已完成），本轮无需重复建议 | 保留；仅需在 Mica/标题栏变更后复测 |
| `main.rs`（约 172–177 行）：`cx.on_window_closed` → `cx.windows().is_empty()` → `cx.quit()` | 无法后台驻留；`QuitMode` 未显式设置；无托盘 | 规格 1 第 15 项（需产品决策） |
| `main.rs`：`std::env::set_var("GPUI_DISABLE_DIRECT_COMPOSITION", "true")`（Windows，启动前） | 与 gpui-kit 官方 WebView 文档要求一致；与 Mica 的交互未验证 | 真机验证，不轻易移除 |
| `crates/desktop/Cargo.toml`：`gpui-kit = "=0.9.0"`、`gpui-webview = "=0.9.0"`、`wry = lb-wry "=0.53.3"` | 上游已到 1.1.0 / 1.1.0；1.1.0 换用官方 `gpui 0.3.0` 并新增 `driver` 特性 | 四者作为一组升级；升级前对「材质 / 标题栏 / 帧间隔 / 可见性 / WebView」做基线截图与 CPU 采样 |
| `crates/desktop/src/app/actions.rs:4+`：`tick()` + `is_window_foreground_visible()` 自建前台判断；`Action::ReducedMotion` 存在（`app/mod.rs` 约 330 行） | 减动与「是否可见」目前由应用自管，未使用框架的 `with_animation` / `reduce_motion` / `Presence`（**未全量核实**） | 规格 1 第 9/10 项 + 规格 3 |
| `crates/desktop/src/prism.rs`：`paint_glow_orb` 用 `window.paint_drop_shadows` 画**发光投影**（电台环境光、呼吸球、光瓶），`prism_companion_canvas` 等已标 `#[allow(dead_code)]` 退役 | 与 `AGENTS.md §1.3`「禁止发光投影」存在张力；**这些画布当前是否被调用未核实** | 先核实调用点；若仍在用，按规格处置（属设计合规，非本专题结论） |
| `crates/desktop/src/platform.rs`：内嵌字体经 `cx.text_system().add_fonts` 注入，`/fonts/<file>` 同时服务两个 WebView；字体响应已改 `no-cache` + ETag | 未接入 `on_missing_glyphs` 诊断 | 规格 1 第 5 项 |
| 未见托盘 / 全局热键 / SMTC / 通知 / 更新相关依赖 | 壳层系统集成整体缺失；稀疏包身份可解锁通知等能力 | Top 5 第 5 项 + 规格 4 第 5 条 |

## 矛盾与缺口

**矛盾 / 分歧**

1. **想要的高级感修复「还没发布」。** R16 引用的一批 Windows 行为修复（原生拖动/缩放、Mica→Opaque 清除、标题栏系统菜单、隐藏标题栏 resize 区、UIA 去重、最小化 0 帧、通知不阻塞 UI 线程、文字缩放、kerning/fallback）全部位于 `main` 的 **Unreleased**，而 gpui-kit 1.1.0 依赖的官方 `gpui 0.3.0` 发布于 2026-12-09、其 `start_window_move` 文档仍写「Linux and macOS」。**现在升级到 1.1.0 拿不到这些修复**；要么等 0.4，要么在 gpui-pre 0.3.16（`zed@344bcda`）上逐条用 commit 核实。
2. **gpui-kit 文档与 crates.io 依赖不完全一致。** `gpui-kit.com/docs/native-extension` 写「workspace pins `gpui-pre` to `=0.3.16`」，而 crates.io 显示 1.1.0 依赖 `gpui =0.3.0` / `gpui_platform =0.3.0`（`gpui-pre` 特性名保留、`gpui-pre-macros =0.3.16` 仍在）。文档站点可能滞后于发布，**以 crates.io 元数据为准**（本报告按 crates.io 叙述）。
3. **任务栏进度 vs「全书进度只有正文页脚一处」。** `ITaskbarList3::SetProgressValue` 是系统外壳反馈，但仍是「第二处进度」的语义变体；**需修订规格**或明确不做。
4. **Mica 与亚像素文字互斥**（R16 已记录，本轮无新证据推翻）：书页必须 Opaque，书房/手账界面字在 Mica 下退化为灰度抗锯齿。
5. **签名路径与地域冲突**：官方推荐的 Artifact Signing 对**个人开发者仅限美国/加拿大**，本项目（中文个人产品）只能走 OV/HSM 或 Store；这与「官方推荐」形成实际冲突。

**缺口 / 未核实**

- `gpui-base 0.9.0`（项目当前依赖）是否已包含 Base Motion（`transition`/`spring`/`Presence`）与 `MotionTokens`——**未核实**，Top 5 第 3 项的前置。
- `MotionTokens.easing_*` 能否表达 `cubic-bezier(.22,1,.36,1)` / `(.2,0,.38,.9)` / `(.2,0,1,.9)`——**未核实**（文档只列 `Easing::EaseOut`/`EaseInOut` 与 `with_easing(f)` 自定义函数）。
- `GPUI_DISABLE_DIRECT_COMPOSITION=true` 下 Mica / `DWMWA_SYSTEMBACKDROP_TYPE` 是否生效；`DWMWA_REDIRECTIONBITMAP_ALPHA` 在 GPUI D3D11 路径上是否满足预乘 alpha。
- 官方 `gpui 0.3.0` 是否含 `App::on_missing_glyphs` / `set_app_identity` / `text_scale_factor`（本轮只逐条核对了 `Window` 页面；`App` 页面未核对；`set_app_identity` 由 gpui-kit 打包文档间接确认）。
- 稀疏包（external location）对「GPUI 窗口 + WebView2 子窗口 + Inno 安装器 + 文件锁」的实际影响未验证。
- 冷启动 / 内存 / GPU 占用的实测基线（三轮研究均缺，本轮只读未运行）。
- 本轮 `web_search` 与 `source_check` 全程不可用（Exa 429 / Tavily 无 Key），所有结论来自直接抓取的原始页面，**未做交叉检索**；`crates.io` 之外未核对 GitHub Release 正文。

## 来源清单

**保留（一手 / 官方）**

- [crates.io API · gpui-kit](https://crates.io/api/v1/crates/gpui-kit) — 版本序列与日期（1.1.0 / 1.0.0 / 0.13.0 / 0.9.0）、特性表（含 `driver`、`gpui-fast`）
- [gpui-kit 1.1.0 dependencies](https://crates.io/api/v1/crates/gpui-kit/1.1.0/dependencies) / [0.9.0 dependencies](https://crates.io/api/v1/crates/gpui-kit/0.9.0/dependencies) — 血缘从 `gpui-pre*` 换成官方 `gpui 0.3.0`
- [crates.io API · gpui versions](https://crates.io/api/v1/crates/gpui/versions) — 官方 0.3.0 发布日期、Trusted Publishing、特性与体积
- [crates.io API · gpui-pre-platform](https://crates.io/api/v1/crates/gpui-pre-platform) — 每版对应的 zed commit（0.3.11=`f816e1f` … 0.3.16=`344bcda`）
- [crates.io API · gpui-webview](https://crates.io/api/v1/crates/gpui-webview) — 1.1.0 / 0.9.0
- [docs.rs · gpui 0.3.0 Window](https://docs.rs/gpui/0.3.0/gpui/struct.Window.html) — 壳层 API 清单；`start_window_move` 的平台限制
- [GPUI Release Notes](https://gpui.rs/docs/reference/release-notes/) — Unreleased 的 Windows 修复与 0.4 线破坏性变更
- [gpui-kit · Window](https://gpui-kit.com/docs/window) — 帧生命周期、`on_next_frame` / `request_animation_frame` 陷阱、几何与缩放
- [gpui-kit · 120 FPS and Rendering Models](https://gpui-kit.com/docs/fps) — `gpui-fps` HUD 各行含义、profiler `FrameTimingCollector`、HUD 自身 500 ms 成本
- [gpui-kit · Animation](https://gpui-kit.com/docs/animation) — 三层动效、`MotionTokens` 字段、Base Motion API、减动语义
- [gpui-kit · Accessibility](https://gpui-kit.com/docs/accessibility) — id+role 规则、aria 构建器清单、`LiveRegion`、快照与读屏的边界
- [gpui-kit · Native Extensions](https://gpui-kit.com/docs/native-extension) — WebView 组合边界、`GPUI_DISABLE_DIRECT_COMPOSITION`、`NativeMenu`
- [gpui-kit · Packaging Desktop Apps](https://gpui-kit.com/docs/packaging) — Inno/macOS/Linux 打包与签名顺序、卸载器两遍签名
- [gpui-kit · Auto Update](https://gpui-kit.com/docs/auto-update) — 更新归属表、`self_update 1.3`、状态机与恢复策略
- [DWMWINDOWATTRIBUTE（更新 2026-03-09）](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute) — 各属性最低版本、`REDIRECTIONBITMAP_ALPHA`、`BORDER_MARGINS`
- [ITaskbarList3（更新 2024-02-22）](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-itaskbarlist3) — 任务栏进度/叠加/缩略图工具栏与 `TaskbarButtonCreated` 前置
- [Packaging overview（更新 2026-08-29）](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/packaging/) — 包身份门控能力、稀疏包、三种分发模型
- [Code signing options for Windows app developers（更新 2026-11-10）](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options) — 2026 签名价格、EV 失效、Artifact Signing 地域限制、OV HSM、SignPath
- [What is Artifact Signing?（更新 2026-08-03）](https://learn.microsoft.com/en-us/azure/artifact-signing/overview) — 服务定位与 SKU
- 仓库只读：`crates/desktop/src/main.rs`、`crates/desktop/Cargo.toml`、`crates/desktop/src/platform.rs`、`crates/desktop/src/prism.rs`、`crates/desktop/src/app/mod.rs`（前 440 行）、`crates/desktop/src/app/actions.rs`（前 120 行）、`docs/research/round3/R16-desktop-shell-native-feel.md`

**拒绝 / 降权**

- `raw.githubusercontent.com/longbridge/gpui-kit/main/CHANGELOG.md` — 404（仓库根无 CHANGELOG），因此 gpui-kit 0.9 → 1.1 的逐条变更只能从 crates.io 特性表与官方文档推断，标为待核实。
- `learn.microsoft.com/en-us/windows/apps/code-signing-options` — 404（正确路径是 `/windows/apps/package-and-deploy/code-signing-options`），已改用正确 URL。
- Exa / Tavily 搜索结果 — 全程不可用（429 / 无 Key），本报告不引用任何搜索摘要。
