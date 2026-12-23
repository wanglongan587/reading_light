# R04 · 高级桌面应用「外壳」的视觉与交互：数值级拆解（第四轮）

> 轮次：Round 4｜专题：桌面外壳（标题栏 / 侧栏 / 命令面板 / 设置 / 抽屉浮层 / 控件 / 焦点环 / 图标 / 滚动条 / 材质可读性）的**数值级**规则
> 口径：只写本轮**新取到的一手数值**与**新角度**。不重复 `round3/R16-desktop-shell-native-feel.md`（窗口材质 / 标题栏 API / 帧预算 / 托盘 / 更新）与 `round3/R01-premium-reading-visual-teardown.md`（阅读页几何 / Readest 令牌 / 封面阴影）。
> **本轮最重要的方法论发现**：本项目锁定的 `gpui-kit =0.9.0` 的 `component` 层就是 longbridge 的 `gpui-component`，而它**已经自带一整套有数值的外壳组件**（TitleBar / Sidebar / Sheet / Dialog / Command / Setting / Switch / 焦点环 / 阴影 / 滚动条 / 动效令牌）。因此「抄谁的数字」这件事在本项目有了一个**同框架、可逐字核对的答案**，而不是去猜 Linear / Arc 的像素。
> **检索限制（如实记录）**：本轮 `web_search` 4 次多角度查询中 3 次 Exa 429（免费配额耗尽），**没有任何「搜索发现」型证据**；全部结论来自对已知权威 URL 的 `fetch_content` 直取（GitHub raw 一手源码、Microsoft Learn / WinUI 仓库、Apple 文档 JSON 端点）。**Linear / Arc / Things 3 / Craft / Bear / iA Writer / Raycast / Superhuman / Ulysses / Scrivener / Notion / Obsidian / Slack / Discord 的界面数值本轮一条都没取到一手来源**，全部标「未核实」，不做补全。Apple HIG 的 JSON 端点 404。
> **版本落差警告（必须先读）**：下列所有 `gpui-kit / gpui-component` 数值取自 `longbridge/gpui-kit` 的 **main 分支（workspace 版本 1.1.0，依赖 `gpui = "=0.3.0"`）**，而本项目 `crates/desktop/Cargo.toml` 钉的是 `gpui-kit = "=0.9.0"`（R16 记录其走 `gpui-pre* 0.3.11`）。**落地前必须逐项在 0.9.0 的源码里复核**（`~/.cargo/registry/src/*/gpui-component-*/src/…`），不要直接照抄。

## 摘要（≤5 条，可执行）

1. **外壳高度有一个三方一致的收敛值：Windows 标题栏 32px。** WinUI `TitleBarCompactHeight = 32`、Zed 在 Windows 上写死 `px(32.)`（其它平台 `max(1.75 × rem, 34)`）、`gpui-component` 的 `TITLE_BAR_HEIGHT = px(34.)`（它同时是 Sheet 的 `margin_top` 默认值与窗口控制键宽度）。R16 已给出「自绘标题栏 + Snap Layout」的完整做法，本轮补上**高度与左右留白的具体数字**：32–34px、左内边距 12px（macOS 为红绿灯留 80px / Zed 为 71–78px）、底边 1px 分隔线、窗口控制键每颗 34–35px 宽、失活态不透明度 0.5。
2. **侧栏三项数字可直接定稿：展开 255px（微光现状 184px）/ 折叠 48px / 行高 36px。** `gpui-component` 侧栏 `DEFAULT_WIDTH = 255`、`COLLAPSED_WIDTH = 48`、内容内边距 12px、组间距 12px；WinUI 导航项 `NavigationViewItemOnLeftMinHeight = 36`、图标槽 40×40、选中指示条 3×16 圆角 2、分隔线 1px。微光 184px 宽 + 34px 行高 + 28px 折叠键在「窄而克制」上是对的，但**行高 34 与 36 的 2px 差、图标槽不固定**会在中文与英文混排时让文字基线漂移。
3. **焦点环不要再用「2px 内描边」这一条模糊规定：现行组件库是「3px 外扩 + 50% 透明度 + 只在键盘输入后出现」。** `FOCUS_RING_WIDTH = px(3.)`、`FOCUS_RING_OPACITY = 0.5`、圆角 = 元素圆角 + 3、画在边框**外侧**（会被裁切祖先切掉）、`is_focus_visible()` 要求 `last_input_was_keyboard()`（文本框例外）。微光 DESIGN §2.3 的「2px 焦点环不改变布局」与它冲突：外扩环**不占布局**（绝对定位）但**会被 clip 掉**，需要给 3px 余量或改用 `focus_ring_inside`。
4. **GPUI 的 `blur_radius` 是标准差 σ，CSS 的 blur 是 2σ——把 CSS 阴影搬进 GPUI 必须减半。** 这是 `gpui-component` 源码注释里写明的换算（它们照抄 Tailwind 的 6px/4px 会「糊成一片灰雾」，于是全部减半）。微光 `web/src/reader.css` 的 `0 8px 24px` / `0 10px 28px` 若要搬到原生面，**必须写成 blur 4 / 5 并按 1px 结构线补边**，否则原生浮层会比 WebView 里的同名浮层「更脏」。
5. **两处「组件库默认动效」直接违反本项目硬约束，采纳组件时必须先关掉：** `Switch` 的滑块用 `spring_move`（280ms、阻尼 0.85）驱动 `inset_s`（**改布局属性**）；`Sidebar` 折叠用 200ms `ease_in_out_cubic` 驱动 **width**；`Sheet` 用 150ms 驱动 `right/left/top/bottom` 偏移。三者都不是 `transform/opacity/clip-path`，与 `AGENTS.md §2.1` 冲突。**开关可以照抄几何，但动效必须换成我们自己的 transform 实现或直接关掉（`disabled` 态的 Switch 本来就不动）。**

## 关键发现

### A. 标题栏 / 窗口装饰

1. **结论：`gpui-component` 的自绘标题栏是 34px 固定高、左内边距 12px（macOS 80px）、底边 1px、右侧三颗窗口控制键各宽 = 标题栏高度（注释写明 Windows 控制键固定宽 35px），并自带 `TitleBar::window_options()`（`appears_transparent: true` + `traffic_light_position: (9, 9)` + `app_owns_titlebar_drag: true`）。** 拖拽逻辑是「按下 → 移动 → `window.start_window_move()`」，且**只有当子控件没有 `prevent_default` 时才开始拖**；标题栏按下还会 `suppress_text_selection`，避免 Windows 上「caption 命中测试吞掉 release 导致选区跟着指针跑」。**来源**：[title_bar.rs](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/title_bar.rs)。**证据类型**：一手源码。**置信度**：高（main/1.1.0；0.9.0 待核）。
2. **结论：Zed 的标题栏高度是平台分档的——Windows 写死 32px，其它平台 `max(1.75 × rem, 34)`；macOS 红绿灯左侧留白 71px（macOS SDK 26+ 为 78px），注释说明「用像素而不是 rem，因为红绿灯尺寸固定、不随 UI 缩放」。** **来源**：[zed `crates/ui/src/utils/constants.rs`](https://raw.githubusercontent.com/zed-industries/zed/main/crates/ui/src/utils/constants.rs)。**证据类型**：一手源码。**置信度**：高。
3. **结论：WinUI 的标题栏主题值：`TitleBarCompactHeight 32` / `TitleBarExpandedHeight 48` / `TitleBarLeftPaddingWidth 2` / `TitleBarIconMaxHeight 16` / `TitleBarIconMargin 0,0,16,0` / `TitleBarTitleMargin 0,0,8,0` / `TitleBarMinDragRegionWidth 48` / `TitleBarDeactivatedOpacity 0.5` / `WindowCaptionButtonStrokeWidth 0.5`。** **来源**：[Impossible SDK · Theme values（自述取自 WinUI 提交 5417e89b，MIT）](https://sdk.impossibleos.co/docs/values.html)。**证据类型**：第三方汇编（源自官方仓库）。**置信度**：中（**未在 main 分支逐项复核**；该表与 main 至少有两处不一致，见「矛盾与缺口」）。
4. **结论：`gpui-component` 标题栏默认背景是一条 180° 线性渐变**（顶部 = `title_bar` 与 `background` 按 55/45 混合，底部 = `title_bar`）。**来源**：同 1。**证据类型**：一手源码。**置信度**：高。**对本项目**：`AGENTS.md §1.3` 禁「渐变堆叠」，单条 2 色标线性渐变不在字面禁止之列，但**与「纸墨」语言无关，建议不采用**（用纯色 `title_bar` + 1px 底线即可）。

### B. 侧栏 / 导航

5. **结论：`gpui-component` 侧栏：展开 255px、图标态 48px、折叠动画 200ms `ease_in_out_cubic`（动的是**宽度**，内容按目标宽度立刻布局、外层 wrapper 做 clip-width 过渡）、内容 `px_3(12px)` / `gap_y_3(12px)`、header `pt_3 px_3`、首项 `pt_3` 末项 `pb_3`、折叠态 `p_2 gap_2`、内缘 1px 边框、列表自带纵向滚动条。** 另有三种折叠模式：`Icon`（255→48）/ `Offcanvas`（→0，动画结束后卸载内容以便隐藏控件退出 Tab 序）/ `None`。**来源**：[sidebar/mod.rs](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/sidebar/mod.rs)。**证据类型**：一手源码。**置信度**：高。
6. **结论：WinUI 导航面板（main 分支实测）：`NavigationViewCompactPaneLength 48`、`NavigationViewItemOnLeftMinHeight 36`、`NavigationViewPaneHeaderRowMinHeight 40`、`NavigationViewIconBoxWidth 40`、`NavigationViewItemOnLeftIconBoxHeight 16`、`PaneToggleButtonHeight 36 / Width 40`、`NavigationViewTopPaneHeight 48`、`NavigationViewAutoSuggestAreaHeight 40`、`NavigationViewSelectionIndicatorWidth 3 / Height 16 / Radius 2`、`NavigationViewItemSeparatorHeight 1`、`NavigationViewItemButtonMargin 4,2`、`NavigationViewItemContentPresenterMargin 4,-1,8,-1`、`NavigationViewContentGridCornerRadius 8,0,0,0`、`NavigationViewPaneOverlayShadowDepth 16`、面板切换键字号 16。** **来源**：[NavigationView_themeresources.xaml（main）](https://raw.githubusercontent.com/microsoft/microsoft-ui-xaml/main/controls/dev/NavigationView/NavigationView_themeresources.xaml)。**证据类型**：官方源码。**置信度**：高。
7. **结论：设计规范层面有一条与微光现状直接冲突的规则——「选中态必须用条目自身的表面（选中底色 / 更强前景 / 更重字重）表达，不要加前缘竖条或单侧边框」。** 原文：*“Do not add a leading-edge bar or one-sided border as the selection marker. It is a web template habit, not a desktop convention; it breaks the item's rounded silhouette.”* **来源**：[GPUI Kit Design Guides](https://gpui-kit.com/docs/design-guides.md)。**证据类型**：官方设计规范。**置信度**：高。**对本项目**：`crates/desktop/src/app/sidebar.rs` 的「偏好设置」行在选中时正是 `border_l_1().border_color(accent)`，属该规则点名的反例（且 WinUI 的 3×16 指示条是**独立元素**、不是条目边框，两者不是一回事）。

### C. 抽屉 / 浮层 / 遮罩 / 阴影

8. **结论：`Sheet`（侧滑抽屉）默认宽 350px、`margin_top = 标题栏高度(34)`、四边内边距 16px、头部 `ps 1rem(16) / pe 0.75rem(12) / py_2(8)`、底部 `px_4(16) / py_3(12)`、1px 边框、`shadow_xl`、150ms 滑入（动的是 `right/left/top/bottom` 偏移）。** 遮罩**覆盖标题栏但把标题栏那一条标成窗口拖拽区**，只有标题栏以下的遮罩点击才关闭抽屉（`dismiss_before_y = frame_insets.top + 34`）。关闭后焦点还给触发器；触发器若已卸载则**不恢复焦点**（避免焦点落到已消失的句柄上）。**来源**：[sheet.rs](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/sheet.rs)。**证据类型**：一手源码。**置信度**：高。**对照**：DESIGN §3.2 的资料抽屉是 **356px**、间距 16px——与 350/16 几乎一致，可直接统一为 356 或 350 其中一个。
9. **结论：`Dialog` 默认宽 448px、视口四周留 `spacing.lg(16px)`、最大高 = 视口高 − 32 − 层叠偏移、默认 `margin_top = 视口高 / 10`、每层叠放偏移 16px、四边内边距 16px；默认入场 `SlideDown` 250ms + `cubic_bezier(1/3, 0.72, 2/3, 1)`，其它入场用 `duration_normal(180ms) + easing_enter`，**减动时时长为 0**（一帧到位）。** **来源**：[dialog/dialog.rs](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/dialog/dialog.rs)。**证据类型**：一手源码。**置信度**：高。
10. **结论：命令面板本身没有宽度，只有 `max_h = 18.75rem = 300px`、`bordered = true`、搜索框尺寸 = `Input` 的 `Size::Medium`；它的宽度来自宿主（通常放进 448px 的 Dialog）。** **来源**：[command/command.rs](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/command/command.rs)。**证据类型**：一手源码。**置信度**：高。
11. **结论：默认主题的遮罩极淡——亮色 `#0000000d`（黑 5%）、暗色 `#00000033`（黑 20%）；焦点环色 `neutral-400 / neutral-500`；边框 `neutral-200(#e5e5e5) / neutral-800(#262626)`；侧栏底 `#fafafa / #0a0a0a`；标题栏底 `#F8F8F8 / #171717`；滚动条滑块 `#a3a3a3e6 / #525252e6`（90% 不透明）、悬停 `#a3a3a3 / #525252`、轨道全透明；开关轨道 `#d4d4d4 / #404040`；选区 `#55a0fc4d / #1d4ed84d`；列表悬停 `#f5f5f5`、激活 `#bfdbfe33` + 边 `#60a5fa`。** **来源**：[default-theme.json](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/theme/default-theme.json)。**证据类型**：一手源码。**置信度**：高。**对本项目**：微光的抽屉/弹层遮罩目前没有在 DESIGN 里给出数值，**5% / 20% 是一个可以直接写进规格的「克制」基准**（比常见的 40–60% 黑幕安静得多）。
12. **结论：三套浮层阴影的精确数值（GPUI 口径，blur 已按 CSS 值减半）：**
    - **弹出面（Popover / Menu / Select / Combobox / DatePicker 共用同一套）**：1px 外扩环（前景色 10%，blur 0）+ `(0, 4)` blur 3 spread −1 @ 黑 10% + `(0, 2)` blur 2 spread −2 @ 黑 10%；**不画边框**，边缘就是那条半透明环（这样阴影能透过环显出来，边界与阴影读作同一个面）。
    - **Toast**：`(0, 10)` blur 7.5 spread −3 + `(0, 4)` blur 3 spread −4 @ 黑 10%，**有真实 1px 边框**。
    - **分段控件的激活胶囊**（不是浮层，只是从槽里抬起）：`(0, 1)` blur 1.5 + `(0, 1)` blur 1 spread −1 @ 黑 10%。
    - **Dialog**：`(0, 20)` blur 25 spread −5 @ 10% + `(0, 8)` blur 10 spread −6 @ 10%（随入场进度乘 `delta`）。
    **来源**：[styled.rs](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/styled.rs)、[dialog/dialog.rs](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/dialog/dialog.rs)。**证据类型**：一手源码。**置信度**：高。
13. **结论：换算规则是硬事实——GPUI 着色器把 `blur_radius` 当高斯标准差 σ，CSS 的 blur 是 2σ；直接照抄 Tailwind 的 6px/4px 会「糊成两倍距离的灰雾」。** 源码注释同时给出两种可行的落地方式：减半（现采用），或改用不依赖 blur 的 1px 环 + 极小 blur。**来源**：同 12。**证据类型**：一手源码。**置信度**：高。

### D. 控件尺寸 / 状态 / 焦点

14. **结论：`Button` 的尺寸档（16px rem 基准）：图标按钮 `XSmall 20 / Small 24 / Medium·Large 32`；带文字按钮 `XSmall h20 px4`、`Small h24 px8`、`Medium h32 px10`、`Large h32 px12`；内容间距 `XSmall·Small 4px`、其余 `8px`；`line_height = relative(1.25)`；圆角 `Small = r×0.5 / Medium = r / Large = r×2`。** 填充型按钮的焦点线画在**内部**、用自身前景色 60% 不透明度；ghost 画在**边上**；link/text 画在**外侧**。**来源**：[button.rs](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/button/button.rs)。**证据类型**：一手源码。**置信度**：高。**对照**：DESIGN §2.3「主按钮高 36px」与 `Medium 32` 差 4px；`36` 更接近 `h_9`（36px），微光若要保持 36 就必须自定尺寸而不是用 `Size::Medium`。
15. **结论：`Switch`（16px rem）：轨道 `28×16 / 36×20 / 44×24`、滑块 `12 / 16 / 20`、内缩 2px（实现为 1px 透明边框 + 1px 内边距，注释解释「焦点环会把边框染色，这 1px 让环在未选中轨道上仍可见」）；当主题 `radius ≥ 4px` 时轨道圆角 = 轨道高度（胶囊）。** **来源**：[switch.rs](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/switch.rs)。**证据类型**：一手源码。**置信度**：高。
16. **结论：焦点环规格：3px、环色 50% 不透明度、圆角 = 元素圆角 + 3、画在边框外侧（绝对定位，不占布局），`Theme::focus_ring = false` 时退化为「边框染成环色」或「1px 线 + 2px 间隙」；另有 `focus_ring_inside()` 供无法留白的地方把环画在内侧。只有「最后一次输入是键盘」才画环（文本框例外）。** **来源**：同 12。**证据类型**：一手源码。**置信度**：高。
17. **结论：WinUI 控件默认尺寸（第三方汇编表，16px 基准）：`ControlCornerRadius 4`、`OverlayCornerRadius 8`、`TextControlThemeMinHeight 32 / MinWidth 64 / Padding 10,5,6,6`、`ButtonPadding 11,5,11,6`（→ 32px 高）、`CheckBoxSize 20 / CheckBoxHeight 32 / CheckBoxMinWidth 120`、`ToggleSwitchThemeMinWidth 154`、`SliderHorizontalHeight 32 / 滑块 18×18 / 内滑块 12×12 / 轨道高 4 / 轨道圆角 2 / 滑块圆角 10`、`ScrollBarSize 12 / 滑块最小 8×30 / 圆角 3 / 滑块描边 6`、`ListViewItemMinHeight 40 / MinWidth 88 / CornerRadius 4`、`MenuFlyoutItemThemePadding 11,8,11,9 / Margin 4,2,4,2 / MinHeight 32 / SeparatorHeight 1`、`MenuBarHeight 40`、`ContentDialog MaxWidth 548 / MinWidth 320 / MaxHeight 756 / MinHeight 184 / Padding 24 / ButtonMinWidth 130 / ButtonHeight 32 / ButtonSpacing 8 / TitleMargin 0,0,0,12`、`Flyout MaxWidth 456 / MinWidth 96 / MaxHeight 758 / ContentThemePadding 12,11,12,12`、`ToolTip MaxWidth 320 / Padding 8,5,8,7 / FontSize 12`、`AutoSuggestListMaxHeight 374`、`ComboBoxPopupMaxNumberOfItems 15 / PopupThemeMinWidth 80`、`CommandBarOverflow MaxWidth 480 / MinWidth 160 / MaxHeight 198`、`AppBarThemeCompactHeight 48 / MinHeight 64`、`SplitViewOpenPaneThemeLength 320 / CompactPaneThemeLength 48`、字号阶梯 `Caption 12 / Body 14 / BodyLarge 18 / Subtitle 20 / Title 28 / TitleLarge 40 / Display 68`。** **来源**：同 3。**证据类型**：第三方汇编。**置信度**：中（其中 `TextControlThemePadding 10,5,6,6`、`TextControlBorderThemeThickness 1`、聚焦 `1,1,1,2`、高对比 `2` 已在 [Common_themeresources.xaml（main）](https://raw.githubusercontent.com/microsoft/microsoft-ui-xaml/main/controls/dev/CommonStyles/Common_themeresources.xaml) 复核为高）。
18. **结论：媒体控件（与微光「正在读」条直接相关）：WinUI `MediaTransportControls` 最大宽 720 / 最小宽 296 / 滑块高 32 / 按钮 40×40 / 外边距 12；`MTC`（旧媒体传输控件）控制面板高 42、侧边距 16、媒体键 48×48、时间键 62×21、横向音量滑块宽 180、字号 12。** **来源**：同 3。**证据类型**：第三方汇编。**置信度**：中。**对本项目**：听书「正在读」条若要「看起来像系统级媒体条而不是播放器」，**高度 40–42px、按钮 40–48px、宽度上限 720px** 是有官方出处的档位。

### E. 滚动条 / 密度 / 尺度系统

19. **结论：滚动条行为是「平台惯例 + 动效令牌」两条线：Windows 在系统开启自动隐藏时用 `Hover` 模式、否则 `Always`；macOS 开启自动隐藏时 `Scrolling`、否则 `Always`；静止 2 秒后淡出（`SCROLLBAR_IDLE = 2s`），出现用 `duration_fast(120ms)`、消失与加宽用 `duration_normal(180ms)`；桌面端滑块悬停宽 6px、拖拽宽 8px、内缩 4px，移动端静止 3px / 内缩 2px；滑块圆角 = 主题 radius。** **来源**：[theme/mod.rs](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/theme/mod.rs)。**证据类型**：一手源码。**置信度**：高。
20. **结论：尺度系统是「小而有限」的两条阶梯：间距 `2 / 4 / 8 / 12 / 16 / 24 / 32`，字号 `12 / 14 / 16 / 18 / 20`；语义映射为 `xxs 2`（光学修正）/`xs 4`（同一控件的部件）/`sm 8`（紧密相关的控件）/`md 12`（一个内容组）/`lg 16`（面板内边距、表单分组）/`xl 24`（页面主块）/`xxl 32`（空态呼吸、页面带）。** 密度分四档：`comfortable/large`（引导、稀疏表单）、`standard/medium`（默认）、`compact/small`（工具栏、菜单、表格）、`xsmall`（例外，不做默认）；当前控件的实际档位是「按钮约 20/24/32，输入与数据控件大号约 44，表格行约 26/30/32/40」。**来源**：[Design Guides](https://gpui-kit.com/docs/design-guides.md)。**证据类型**：官方设计规范。**置信度**：高。**注意**：该文明确写「这些是**当前默认刻度**的描述，不是可以到处复制的字面量」，且 `Theme::apply_semantic_tokens` **不持久化自定义间距刻度**——要用自己的间距体系必须整套自持。
21. **结论：常用组合的内部间距（同一来源）：按钮内容小号 4px / 常规 8px；对话框头尾内部 8px；紧凑列表与菜单行纵向 4px、横向 8–12px；Sheet 头部前 16 / 后 12（给关闭键留位）、底部横 16 纵 12；通知横向内边距 16、列间距 12。** 另有三条硬规则：**不要双重内边距**（已在有内边距的面板里不要再加一层面板内边距）；**分隔线归边界所有者**（相邻两块不能各画一条）；**滚动条归滚动区域**并贴其尾缘，内容内边距不得把滚动条拉到表面中间，必要时预留 gutter。**来源**：同 20。**证据类型**：官方设计规范。**置信度**：高。
22. **结论：圆角是「同心」体系：`inner radius ≈ max(0, outer radius − gap)`；主题档位 `sm = r/2、md = r、lg = radius_lg、xl = 2r、2xl = 2.5r、3xl = 3r、4xl = 3.5r、full = 9999（r = 0 时全为 0）`；分段控件是一个轮廓（两端跟随容器内角、中段方角、每条边界一条等宽分隔）。** 主题还有 `window_radius`（客户端装饰窗口圆角，**默认 0**）与 `radius_full()`（一个设置管住所有圆形元素）。**来源**：[theme/mod.rs](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/theme/mod.rs)、[styled.rs](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/styled.rs)。**证据类型**：一手源码。**置信度**：高。**待核实**：主题 `radius` 的**默认值**在 `default-theme.json` 里没有出现（该 JSON 只有颜色），需读 `theme_color.rs` 的 `Default` 才能确定。
23. **结论：动效令牌：`instant 0 / fast 120ms / normal 180ms / slow 280ms`；进入 `cubic-bezier(0.16, 1, 0.3, 1)`、退出 `cubic-bezier(0.4, 0, 1, 1)`、位移 `cubic-bezier(0.2, 0, 0, 1)`；`spring_control 180ms`、`spring_move 280ms（阻尼 0.85，ε 0.1px）`；位移距离 `short 0.25rem(4px) / medium 0.5rem(8px)`。** 源码注释解释进入曲线是「为弹出面设计的指数 ease-out，前四分之一完成九成」——所以**一秒钟的图表绘制不能用它**（会读成一次闪光），它们为此单开了一条 `easeOutQuart` + 1000ms。**来源**：[theme/motion.rs](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/theme/motion.rs)。**证据类型**：一手源码。**置信度**：高。**对照**：微光 DESIGN §6.3 是「进入 140ms / 退出 100ms + `.22,1,.36,1` / `.2,0,.38,.9` / `.2,0,1,.9`」，与这套**方向一致、数值不同**——采纳组件库时必须用 `Theme::update(|t| t.motion = …)` 覆盖，否则组件会带着 120/180/280ms 与另一套曲线跑。
24. **结论：界面缩放走 rem：主题 `font_size`（默认 16px）成为窗口 `rem`，`text_sm()` / `gap_2()` / `p_4()` / `h_8()` / `size_4()` 都按它解析；规范要求「应用布局不要直接调用 `px(...)`」，只有**物理边界**（1 设备像素发丝线、平台窗口内缩、位图尺寸、最小命中容差、必须与外部表面对齐的几何）才允许。** 缩放验收要同时看层级、换行、截断、最小窗口、面板可调、焦点环余量、弹层定位与虚拟列表行高。**来源**：同 20。**证据类型**：官方设计规范。**置信度**：高。**对本项目**：微光目前大量使用 `px(...)`（`sidebar.rs` 里 `px(184.)` / `px(34.)` / `px(8.)`），与该规范相反；**这是刻意的选择还是技术债，需要主会话裁决**——因为微光的纸墨规格本身就是以 px 写的。
25. **结论：设置页的规范形态是「无边框的行」：`SettingItem` 横向布局 = `justify_between + items_center + gap_3(12px)`，标题 `text_sm`、描述 `text_sm + muted_foreground`，控件在右侧；`disabled` 时整行 50% 不透明度；自定义元素行原样渲染；搜索按标题 / 描述 / 关键词匹配；「脏」项可显示重置。** **来源**：[setting/item.rs](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/setting/item.rs)。**证据类型**：一手源码。**置信度**：高。**对本项目**：`themes_view.rs` 的设置行是**每行一张带 1px 边框的卡片**（`Button` + `min_h(44)` + `p_3` + `rounded_xl()` + `border_1`），与「避免卡片套卡片、层级优先用间距与分隔线」的规范相反；44px 行高本身没问题（等于大号密度），**边框卡片是问题**。

### F. Windows 11 材质的可读性（R16 的增量）

26. **结论：Mica / Acrylic 的「正确用法」在 R16 已覆盖（只作最底层、全应用一次、不要贴到 UI 元素上、书页必须 `Opaque`）。本轮只补一条可读性相关的实现事实：WinUI 导航面板的默认面板背景就是 `AcrylicInAppFillColorDefaultBrush`，而展开态与顶栏态用的是 `SolidBackgroundFillColorTransparent`——即「材质只在默认面板上，展开/顶栏态退回透明纯色」，内容区用 `LayerFillColorDefaultBrush`。** **来源**：同 6（`NavigationView_themeresources.xaml` 的 Default / Light / HighContrast 三个字典）。**证据类型**：官方源码。**置信度**：高。**推断**：这与 R16 的「Mica 只做 backdrop、纸卡不透明」是同一套分层，微光若做 Mica 书房，应当**只让侧栏吃材质、内容区与纸卡保持不透明**，而不是整窗材质。

## 可直接落地的规格

### 规格 1 · 【桌面外壳 25 条数值规则】（可直接抄进 DESIGN §2.3 / §2.2 的「外壳」小节）

| # | 部位 | 数值 | 出处 |
|---|---|---|---|
| 1 | 标题栏高（Windows） | 32px（Zed 写死；WinUI `TitleBarCompactHeight`）；组件库 34px | Zed constants.rs / WinUI 表 / title_bar.rs |
| 2 | 标题栏高（含交互内容） | 48px（WinUI `TitleBarExpandedHeight`） | WinUI 表 |
| 3 | 标题栏左内边距 | 12px（macOS 为红绿灯留 80px；Zed 71 / SDK26+ 78px） | title_bar.rs / Zed |
| 4 | 标题栏底边 | 1px 结构线（`title_bar_border`） | title_bar.rs |
| 5 | 窗口控制键 | 每颗宽 = 标题栏高（34–35px），高 = 标题栏高；关闭键 hover 用 `danger` | title_bar.rs |
| 6 | 窗口失活态 | 前景 0.5 不透明度（`TitleBarDeactivatedOpacity`） | WinUI 表 |
| 7 | 最小拖拽区宽度 | 48px（`TitleBarMinDragRegionWidth`） | WinUI 表 |
| 8 | 侧栏展开宽 | 255px（组件库默认）/ 320px（WinUI `SplitViewOpenPaneThemeLength`）；微光现状 184px | sidebar/mod.rs / WinUI 表 |
| 9 | 侧栏图标态宽 | 48px（组件库 `COLLAPSED_WIDTH` 与 WinUI `CompactPaneLength` 一致） | 两者一致 |
| 10 | 导航行高 | 36px（WinUI `ItemOnLeftMinHeight`；组件库侧栏行由内容撑）；微光现状 34px | WinUI main |
| 11 | 导航图标槽 | 40×40，图标盒高 16px | WinUI main |
| 12 | 侧栏内边距 / 组间距 | 12px / 12px；首项上、末项下各 12px | sidebar/mod.rs |
| 13 | 选中指示 | 3×16、圆角 2（WinUI）；**不要用条目单侧边框**（组件库规范明文反对） | WinUI main / Design Guides |
| 14 | 分隔线 | 1px；归边界所有者，相邻两块不各画一条 | WinUI main / Design Guides |
| 15 | 抽屉宽 | 350px（组件库）/ 356px（微光 DESIGN §3.2）——二选一统一 | sheet.rs / DESIGN |
| 16 | 抽屉头部 / 底部内边距 | 头：前 16 / 后 12 / 纵 8；底：横 16 / 纵 12；正文四边 16 | sheet.rs |
| 17 | 抽屉上边距 | = 标题栏高（34px），遮罩不覆盖标题栏的关闭判定 | sheet.rs |
| 18 | 对话框宽 | 448px（组件库）/ 548px（WinUI `ContentDialogMaxWidth`）/ 最小 320px | dialog.rs / WinUI 表 |
| 19 | 对话框留白与内边距 | 视口四周 16px；内边距 16px（WinUI 24px）；按钮最小宽 130px、间距 8px | dialog.rs / WinUI 表 |
| 20 | 命令面板 | 列表最大高 300px（18.75rem）；宽度跟随宿主（448px） | command.rs |
| 21 | 遮罩 | 亮色黑 5%（`#0000000d`）/ 暗色黑 20%（`#00000033`） | default-theme.json |
| 22 | 弹出面阴影 | 1px 外扩环（前景 10%，blur 0）+ `(0,4)` blur 3 spread −1 + `(0,2)` blur 2 spread −2 @ 黑 10%；**不画边框** | styled.rs |
| 23 | 对话框阴影 | `(0,20)` blur 25 spread −5 + `(0,8)` blur 10 spread −6 @ 黑 10% | dialog.rs |
| 24 | 滚动条 | 轨道全透明；滑块 90% 不透明 `#a3a3a3`（暗 `#525252`）；悬停宽 6 / 拖拽宽 8 / 内缩 4；静止 2s 后淡出 | theme/mod.rs + default-theme.json |
| 25 | 焦点环 | 3px、环色 50%、圆角 = 元素圆角 + 3、画在外侧、仅键盘输入后出现 | styled.rs |

### 规格 2 · 【微光原生面可直接抄的 10 条】

1. **遮罩 5% / 20%**：把「抽屉与弹层的遮罩不透明度」写进 DESIGN §2.2，亮色 5%、暗色 20%（比常见 40–60% 安静得多，也更符合「纸面只是稍微退后」）。
2. **弹出面「无边框 + 1px 半透明环」**：菜单 / 命令面板 / 下拉统一用「不画边框，边缘是 1px 前景 10% 的环」，让边界与阴影读作同一个面；这与微光「分隔线是 text 12% 1px」是同一语言，只是从 `border` 换成 `spread 1px` 的阴影层。
3. **GPUI 阴影 blur 减半**：任何从 `web/src/reader.css` 搬到原生面的阴影，`blur` 除以 2（`0 8px 24px` → offset 8 / blur 12）；否则原生浮层比 WebView 同名浮层更脏。
4. **焦点环统一为「3px 外扩 + 50% + 仅键盘」**，并给每个可聚焦容器留 3px 外侧余量（否则被 `overflow_hidden` 切掉）；空间不够的地方用「内侧 1px 线」变体。**需修订 DESIGN §2.3 的「2px 焦点环」条文**。
5. **导航行高 34 → 36、图标槽固定 40×40**：与 WinUI 官方值对齐，同时消除中英混排时文字基线漂移（微光现状：行 `min_h(34)`、图标直接 `size(14)` 无固定槽）。
6. **侧栏内边距 10 → 12、组间距 6 → 12**：`px_2p5(10)` / `gap_1p5(6)` 改为 12 / 12（组件库与 WinUI 的 `4,2` 行边距叠加后等效），让「三轴」与「底部两行」之间的分组关系读得出来。
7. **抽屉上边距 = 标题栏高，遮罩不关标题栏**：即使暂时不做自绘标题栏，也应让抽屉从内容区顶端开始、遮罩点击不误关（组件库把标题栏那一条标为窗口拖拽区）。
8. **设置页从「每行一张边框卡」改为「无边框行 + 12px 行内间距」**：标题 14px、描述 12.5–13px muted、控件右对齐；行与行之间用 1px 结构线或 16px 间距分组。微光现状 `min_h(44) + p_3 + border_1 + rounded_xl()`。
9. **命令面板列表上限 300px**，宽度固定 448px，搜索框用 `Size::Medium`（32px）；当前微光面板尺寸未在 DESIGN 里定值。
10. **滚动条规格**：轨道透明、滑块 90% 不透明、悬停 6px / 拖拽 8px / 内缩 4px、静止 2 秒淡出、圆角取主题 radius——原生面目前没有对应规格（`crates/**` 未见滚动条样式常量，本轮未逐文件确认）。

### 规格 3 · 【GPUI 落地点（文件与函数）】

**依赖侧（`gpui-component`，main/1.1.0；0.9.0 需复核）**

| 想改什么 | 文件 | 函数 / 常量 |
|---|---|---|
| 标题栏高度与控制键 | `crates/component/src/title_bar.rs` | `TITLE_BAR_HEIGHT`、`TITLE_BAR_LEFT_PADDING`、`TitleBar::window_options()`、`WindowControl` |
| 侧栏宽与折叠 | `crates/component/src/sidebar/mod.rs` | `DEFAULT_WIDTH`、`COLLAPSED_WIDTH`、`SIDEBAR_TRANSITION_DURATION`、`SidebarCollapsible` |
| 抽屉宽 / 上边距 / 滑入 | `crates/component/src/sheet.rs` | `Sheet::new()`（`size: px(350.)`）、`SheetSettings.margin_top`、`RenderOnce::render` 里的 `with_animation("slide", 0.15s)` |
| 对话框宽 / 入场 / 阴影 | `crates/component/src/dialog/dialog.rs` | `DialogProps::default()`（`width: px(448.)`）、`ANIMATION_DURATION`、`dialog_shadow()`、`overlay_color()` |
| 命令面板高度 | `crates/component/src/command/command.rs` | `CommandOptions::default()`（`max_h: rems(18.75)`） |
| 设置行 | `crates/component/src/setting/item.rs` | `SettingItem::render_item()` |
| 开关几何与动效 | `crates/component/src/switch.rs` | `RenderOnce::render`（`bg_width/bg_height/bar_width`、`spring_move`） |
| 按钮尺寸档 | `crates/component/src/button/button.rs` | `RenderOnce::render`（`h_5/h_6/h_8`、`px_1/px_2/px_2p5/px_3`）、`ButtonRounded`、`FOCUS_LINE_OPACITY` |
| 焦点环 / 阴影 | `crates/component/src/styled.rs` | `FOCUS_RING_WIDTH`、`FOCUS_RING_OPACITY`、`focus_ring_inside()`、`popover_shadow()`、`toast_shadow()`、`raised_shadow()`、`concentric_radius()` |
| 主题字段 / 滚动条 / 间距 | `crates/component/src/theme/mod.rs` | `Theme { radius, radius_lg, window_radius, focus_ring, scrollbar_mode, sheet, motion, font_size }`、`Theme::update()`、`sync_scrollbar_appearance()`、`radius_tokens()`、`spacing_tokens()` |
| 动效令牌 | `crates/component/src/theme/motion.rs` | `MotionTokens::default()` |
| 颜色令牌 | `crates/component/src/theme/default-theme.json` | `overlay` / `ring` / `border` / `sidebar.*` / `title_bar.*` / `scrollbar.*` / `switch.background` / `selection.background` |

**项目侧（本轮只读核对到两处）**

| 现状 | 文件 / 符号 | 本轮建议 |
|---|---|---|
| 侧栏 `w(px(184.))`、`px_2p5`、`py_4`、`gap_1p5`、行 `min_h(px(34.))`、品牌行 `min_h(px(36.))`、折叠键 `size(px(28.))`、边缘轨 `w(px(36.))` + 触发键 `size(px(32.))`、圆角 8、右侧 1px 边框 | `crates/desktop/src/app/sidebar.rs` → `render_sidebar()` / `render_sidebar_edge_trigger()` | 规格 2 第 5、6 条；选中态改「底色 + 更强前景」而不是 `border_l_1` |
| 设置行 = 带 1px 边框的卡片（`min_h(px(44.))` + `p_3()` + `rounded_xl()` + `border_1()`），且用 `Button` 承载整行 | `crates/desktop/src/app/themes_view.rs` → `comfort_switch_row()` | 规格 2 第 8 条；**同时需核实 `rounded_xl()` 在 GPUI 里解析成多少像素**（GPUI 的 `rounded_*` 由 `gpui_macros::style_helpers!` 生成，本轮未取到定义，标「待核实」） |
| 字号常量 `TEXT_DISPLAY 24 / TEXT_HEADING 17 / TEXT_BODY 14 / TEXT_SM 12.5` | `crates/desktop/src/app/mod.rs`（文件头常量区） | 与组件库的 12/14/16/18/20 阶梯不一致；`12.5` 不是整数像素刻度，建议并入 12 或 13 |
| 窗口 `WindowOptions` 只设 5 个字段（系统标题栏、无材质、无 app_id、无帧间隔） | `crates/desktop/src/main.rs` | 见 R16；本轮只补「若自绘标题栏，高度取 32–34、左内边距 12」 |
| 原生抽屉 356px / 间距 16px | DESIGN §3.2（**本轮未读 `reader.rs` 代码，尺寸取自规格而非实现**） | 与组件库 350px 统一 |

## 落地候选 Top 5

| # | 名称 | 一句话 | 落在哪 | 成本 | 风险 | 是否需修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | **外壳遮罩与焦点环规格化** | 遮罩亮 5% / 暗 20%；焦点环改 3px 外扩 + 50% + 仅键盘，并为容器留 3px 余量 | `crates/desktop/src/app/**` 的浮层与可聚焦容器；DESIGN §2.2 / §2.3 | 小 | 外扩环被 `overflow_hidden` 切掉；与「2px 不改布局」条文冲突 | **需修订 §2.3**（「2px 焦点环」改为「3px 外扩 / 1px 内侧二选一」）与 §2.2（新增遮罩数值） | 强（一手源码 + 官方主题 JSON） |
| 2 | **GPUI 阴影 blur 减半 + 弹出面改「无边框 + 1px 环」** | 原生浮层阴影与 WebView 同名浮层视觉对齐，去掉「远而重」的脏感 | 原生抽屉 / 菜单 / 命令面板 | 小 | 减半后可能显得过薄，需在真实窗口上与 WebView 侧截图对比 | 需在 §2.2 写明「GPUI blur = CSS blur / 2」这条换算 | 强（源码注释直述换算） |
| 3 | **设置页去卡片化** | 设置行从「44px 边框卡」改为「无边框行 + 12px 行内间距 + 1px 分隔」，控件右对齐 | `themes_view.rs`（`comfort_switch_row` 等） | 中 | 触达行高从 44 降到 36–40 时要复核触控 44×44 的例外口径 | 需在 §2.3 增补「设置页行形态」；不改首屏预算 | 强（组件库 `SettingItem` + 设计规范） |
| 4 | **侧栏几何对齐 WinUI / 组件库** | 行高 34→36、图标槽 40×40、内边距 10→12、组间距 6→12、选中态去掉 `border_l_1` | `crates/desktop/src/app/sidebar.rs` | 小 | 184px 宽下 40px 图标槽会挤压文字，需要复核中文标签是否截断 | **需修订 §1.2「侧栏 184px」条文中的行高/内边距**（宽度本身不变） | 强（WinUI main + 组件库源码） |
| 5 | **动效令牌覆盖 + 关掉组件库默认布局动画** | 用 `Theme::update(|t| t.motion = …)` 把 120/180/280ms 与三条曲线换成 DESIGN §6.3 的 140/100ms 与既定曲线；`Switch` 滑块与 `Sidebar` 折叠的布局动画改为 transform 或关闭 | 主题初始化处（`gpui_kit::init` 之后）；`switch.rs` / `sidebar/mod.rs` 的使用点 | 中 | 组件库把动效写死在组件里，覆盖令牌只能改时长与曲线，**改不了「动的是布局属性」这一事实**——开关与侧栏可能仍需自绘 | 不需修订（是执行 §6.3 的必要条件） | 强（motion.rs + 三处组件源码） |

## 与现有实现的差距

| # | 现状（本轮只读核对） | 本轮证据 | 差距 / 建议 |
|---|---|---|---|
| 1 | `sidebar.rs`：行 `min_h(34)`、图标 `size(14)` 无固定槽、圆角 8 | WinUI 行 36 / 图标槽 40×40 / 指示条 3×16 r2 | 2px 行高差 + 无图标槽 → 中英混排基线漂移；建议 Top 5-4 |
| 2 | `sidebar.rs`：「偏好设置」选中态用 `.border_l_1().border_color(accent)` | Design Guides 明文反对「前缘竖条 / 单侧边框作选中标记」 | 改「选中底色 + 更强前景」；Top 5-4 |
| 3 | `sidebar.rs`：导航行与折叠键全部 `.cursor_pointer()` | 组件库按钮默认 `cursor_default()`（箭头），只有 link/text 用手型；Design Guides 同 | 桌面惯例是箭头；微光用手型属 web 习惯（**是否改由主会话裁决**，涉及全局手感） |
| 4 | `themes_view.rs`：设置行 `min_h(44) + p_3 + rounded_xl() + border_1` | `SettingItem` 无边框、gap 12、标题/描述 `text_sm` | 卡片套卡片、层级靠边框而非间距；Top 5-3 |
| 5 | `mod.rs`：`TEXT_SM = 12.5`、`TEXT_HEADING = 17` | 组件库字号阶梯 12/14/16/18/20 | 12.5 与 17 不在整数刻度上，跨 DPI 时更容易落到半像素 |
| 6 | 原生面无滚动条规格（未在 `crates/**` 找到滚动条常量，**本轮未逐文件确认**） | 轨道透明 / 滑块 90% / 悬停 6px / 拖拽 8px / 内缩 4 / 静止 2s 淡出 | 补一条原生滚动条规格；否则原生与 WebView 的滚动条是两种语言 |
| 7 | 焦点环：DESIGN §2.3 只写「2px 焦点环不改变布局」 | 组件库 3px 外扩 + 50% + 仅键盘；外扩环会被裁切 | 需明确「外扩 vs 内侧」与余量；Top 5-1 |
| 8 | 阴影：原生面未见统一阴影函数（**未逐文件确认**） | 三套阴影数值 + CSS/GPUI blur 换算 | 建议新增 `shell_shadow(kind)` 三个档位（弹出面 / 对话框 / 抬起胶囊）；Top 5-2 |
| 9 | 标题栏：系统标题栏（R16 已核） | 32–34px、左 12px、底 1px、控制键 34–35px | R16 的自绘方案 + 本轮的高度数值即可落地 |
| 10 | 抽屉：DESIGN §3.2 写 356px | 组件库 350px + `margin_top = 34` + 150ms 滑入 | 统一宽度；补「遮罩不关标题栏」这条交互 |

## 矛盾与缺口

**矛盾 / 分歧**

1. **同一套 WinUI 的两组数值不一致。** main 分支 `NavigationView_themeresources.xaml` 给出 `CompactPaneLength 48 / PaneToggleButtonHeight 36 / PaneToggleButtonWidth 40`；第三方汇编表（自述取自 WinUI 提交 `5417e89b`）给出 `40 / 40 / 40`。**两者不能混用**：本报告的「25 条」里凡标 WinUI main 的一律以 main 为准，汇编表只用于 main 未覆盖的控件（按钮 / 输入 / 滑块 / 菜单 / 对话框 / 滚动条 / 字号）。**未解决**：汇编表所依据的提交与 main 的差异是「版本演进」还是「WinUI 2 vs WinUI 3」，本轮未核实。
2. **焦点环：DESIGN §2.3 的「2px」vs 组件库的「3px 外扩 50%」。** 两者都能满足「不改变布局」（外扩环是绝对定位），但 3px@50% 在纸面上更接近「一圈淡墨」，2px 实色更硬。**需裁决**，不要两套并存。
3. **动效：DESIGN §6.3（140/100ms + 三条既定曲线）vs 组件库 MotionTokens（120/180/280ms + 另一组曲线）。** 采纳组件库时必须覆盖令牌；但 `Switch` / `Sidebar` / `Sheet` 动的是**布局属性**（`inset_s` / `width` / `right`），覆盖令牌也不能把它们变成 `transform`——这是 `AGENTS.md §2.1` 的硬冲突，**只能自绘或关掉**。
4. **px vs rem。** 组件库规范要求应用布局不要直接用 `px(...)`、统一走 rem；微光全站用 `px(...)` 且 DESIGN 的纸墨规格以 px 书写。**这不是本轮能裁决的事**，但会影响「要不要深度采用 gpui-component」这一战略选择。
5. **标题栏渐变。** 组件库标题栏默认带一条 2 色标线性渐变；微光禁「渐变堆叠」。单条渐变不在字面禁止之列，但与纸墨语言无关，建议不采用。

**缺口（本轮明确未取到证据）**

- **全部「精品应用」的界面数值**：Linear、Arc、Things 3、Craft、Bear、iA Writer、Zotero 7、Foliate、Audiobookshelf、Kavita、Komga、Calibre 8、Raycast、Superhuman、Fantastical、Ulysses、Scrivener、Notion 桌面、Obsidian、Slack / Discord、VS Code —— **本轮一条一手数值都没取到**（搜索 429，只能直取已知 URL，而这些产品的尺寸不在可直取的公开源码里）。**不要把本报告当作「行业共识」，它只是「WinUI 官方 + 同框架组件库 + 一个同框架真实应用（Zed）」三方的交集。**
- Apple HIG：文档 JSON 端点 404，未取得 macOS 侧栏 / 工具栏 / 材质数值。
- 主题 `radius` 的默认值（`default-theme.json` 只有颜色）；`rounded_xl()` 在 GPUI 里的像素值（由 `gpui_macros::style_helpers!` 生成，未取到定义）。
- `crates/component/src/window_border.rs`（`window_paddings` / `window_corner_radii` / `window_content_insets`）本轮未读，窗口圆角与内缩数值未知。
- 0.9.0 与 main（1.1.0）的差异清单未做；**所有组件库数值在落地前必须在 0.9.0 源码上复核**。
- 微光侧：`reader.rs`（原生抽屉实现）、`features.rs`（设置分区）、`modals.rs`（弹层）本轮未读，差距表第 6、8、10 项的「现状」列因此只到规格层面。

## 来源清单

**一手源码（本轮主力，逐字核对）**

- [gpui-kit · `crates/component/src/title_bar.rs`](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/title_bar.rs) — 标题栏 34px、左内边距 12/80、控制键宽度、拖拽与文本选择抑制。
- [gpui-kit · `crates/component/src/sidebar/mod.rs`](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/sidebar/mod.rs) — 255/48、12px 内边距、200ms 宽度动画、三种折叠模式。
- [gpui-kit · `crates/component/src/sheet.rs`](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/sheet.rs) — 350px、`margin_top = TITLE_BAR_HEIGHT`、头尾内边距、150ms 滑入、遮罩与标题栏的关闭边界。
- [gpui-kit · `crates/component/src/dialog/dialog.rs`](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/dialog/dialog.rs) — 448px、16px 留白与内边距、层叠 16px、250ms SlideDown、对话框阴影。
- [gpui-kit · `crates/component/src/command/command.rs`](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/command/command.rs) — 命令面板 `max_h 18.75rem`、尺寸与宿主关系。
- [gpui-kit · `crates/component/src/setting/item.rs`](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/setting/item.rs) — 设置行结构与 12px 行内间距。
- [gpui-kit · `crates/component/src/button/button.rs`](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/button/button.rs) — 按钮 20/24/32 与内边距、圆角档、焦点线位置。
- [gpui-kit · `crates/component/src/switch.rs`](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/switch.rs) — 轨道 28×16/36×20/44×24、滑块 12/16/20、内缩 2px、弹簧位移。
- [gpui-kit · `crates/component/src/styled.rs`](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/styled.rs) — 焦点环 3px/50%/外扩、三套阴影、CSS↔GPUI blur 换算、同心圆角。
- [gpui-kit · `crates/component/src/theme/mod.rs`](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/theme/mod.rs) — 主题字段、圆角档位、滚动条行为与动效、`font_size = rem`。
- [gpui-kit · `crates/component/src/theme/motion.rs`](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/theme/motion.rs) — 0/120/180/280ms、三条曲线、两个弹簧、位移 4/8px。
- [gpui-kit · `crates/component/src/theme/default-theme.json`](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/theme/default-theme.json) — 遮罩 / 环 / 边框 / 侧栏 / 标题栏 / 滚动条 / 开关 / 选区的具体色值。
- [gpui-kit · `crates/component/src/lib.rs`](https://raw.githubusercontent.com/longbridge/gpui-kit/main/crates/component/src/lib.rs) — 组件清单（确认存在 title_bar / sidebar / sheet / dialog / command / setting / status_bar / toolbar / window_border）。
- [gpui-kit · workspace `Cargo.toml`](https://raw.githubusercontent.com/longbridge/gpui-kit/main/Cargo.toml) — 版本 1.1.0、`gpui = "=0.3.0"`（与本项目 0.9.0 的落差依据）。
- [Zed · `crates/ui/src/utils/constants.rs`](https://raw.githubusercontent.com/zed-industries/zed/main/crates/ui/src/utils/constants.rs) — Windows 标题栏 32px、其它平台 `max(1.75rem, 34)`、红绿灯留白 71/78。
- [Zed · `crates/workspace/src/status_bar.rs`](https://raw.githubusercontent.com/zed-industries/zed/main/crates/workspace/src/status_bar.rs) — 状态栏不设固定高度，靠 4px 内边距 + 8px 间距；工具栏语义的键盘模型。
- [Zed · `crates/title_bar/src/title_bar.rs`](https://raw.githubusercontent.com/zed-industries/zed/main/crates/title_bar/src/title_bar.rs) — 标题栏高度走 `platform_title_bar_height(window)`；内容分组与菜单展开时的取舍。

**官方源码 / 官方规范**

- [microsoft-ui-xaml · `controls/dev/NavigationView/NavigationView_themeresources.xaml`（main）](https://raw.githubusercontent.com/microsoft/microsoft-ui-xaml/main/controls/dev/NavigationView/NavigationView_themeresources.xaml) — 导航面板全部尺寸、指示条、分隔线、材质分层。
- [microsoft-ui-xaml · `controls/dev/CommonStyles/Common_themeresources.xaml`（main）](https://raw.githubusercontent.com/microsoft/microsoft-ui-xaml/main/controls/dev/CommonStyles/Common_themeresources.xaml) — 输入控件内边距与边框厚度（含聚焦与高对比）。
- [GPUI Kit Design Guides](https://gpui-kit.com/docs/design-guides.md) — 间距与字号阶梯、密度档、组件组合间距、选中态规则、rem 与 px 的边界、浮层与动效原则、无障碍与评审清单。
- [GPUI Kit README](https://github.com/longbridge/gpui-kit) — 组件数量、定位、与 shadcn 的关系、许可（Apache-2.0 / 文档 CC BY 4.0）。

**第三方汇编（源自官方仓库，需复核）**

- [Impossible SDK · Theme values](https://sdk.impossibleos.co/docs/values.html) — 444 个 WinUI 主题值（自述取自 WinUI 提交 `5417e89b`）；本报告只采用 main 未覆盖的控件数值，并在「矛盾」里标注了与 main 的两处冲突。

**弃用 / 未能取到**

- `developer.apple.com/tutorials/data/documentation/design/human-interface-guidelines/sidebars.json` — 404。
- `learn.microsoft.com/.../design/input/focus-visuals`（含 `?view=windows-11`）— 404；WinUI 焦点视觉的官方文档页未取到，焦点环数值改用组件库源码。
- `longbridge/gpui-component` 独立仓库路径（`crates/ui/src/button/button.rs`）— 404，组件已并入 `gpui-kit` 的 `crates/component`。
- `docs.rs/gpui-kit/0.9.0/source/src/lib.rs.html`、`crates/component/src/scroll.rs`、`crates/component/src/theme.rs` — 404（实际路径为 `theme/mod.rs`、`scroll/mod.rs` 一类）。
