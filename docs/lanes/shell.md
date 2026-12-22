# lane/shell — 壳层高级感：窗口记忆、材质、封面

> worktree：`pi-worktree-76f534c0-0d4d-44ff-9312-3c11139986f8-s0-0`（分支 `pi-subagents/shell-76f534c-97bd-s0-t0`）
> 代码已在 WIP checkpoint `fea9feb`；本文件是收尾报告。**本轮只改自己拥有的文件**：`crates/desktop/src/main.rs`、`crates/desktop/src/app/shelf.rs`、`scripts/dev/resize-window.ps1`（新增）。

## 做了什么

### 1. 窗口状态记忆（`crates/desktop/src/main.rs`）【已验证通过（运行期）】

- **核实结论（与 R16 不同，必须记录）**：`gpui-pre 0.3.11` 的 `Window::native_window_state()` / `restore_native_window_state()` **存在**，但只有 `gpui-pre-macos-0.3.11` 实现了它；`gpui-pre-windows-0.3.11` / linux **没有 override，走 trait 默认实现 `fn native_window_state(&self) -> Option<Vec<u8>> { None }`**（`~/.cargo/registry/src/*/gpui-pre-0.3.11/src/platform.rs:1364`）。也就是说 **Windows（主平台）上原生 blob 永远是 `None`**，R16「规格 3」的原生路径在本项目主平台不可用，回退路径才是真实路径。
- 新增（`main.rs:192-310`）：
  - `struct WindowState { version, native: Option<String>(base64), bounds: Option<StoredBounds>, maximized, fullscreen, display_uuid }`；`StoredBounds { x, y, width, height }`（逻辑像素）。
  - `window_state_path(root)` → `<store root>/window-state.json`。
  - `load_window_state(path)`：文件缺失 / JSON 损坏 / `version != 1` 一律返回 `None`。
  - `save_window_state(path, state)`：写 `window-state.json.tmp` 再 `rename`（原子落盘）。
  - `resolve_window_bounds(state, displays)`：**窗口必须完整落在某台显示器内**且宽高为正且有限，否则返回 `None` → 回退到 `Bounds::centered(None, 1280×820)`；通过时按 `fullscreen / maximized / windowed` 还原 `WindowBounds`。
  - `capture_window_state(window, cx)`：`window.native_window_state()`（有则 base64）+ `window.window_bounds()` + `window.display(cx).uuid()`。
  - 启动：`load_window_state` → `resolve_window_bounds` → `WindowOptions.window_bounds`；若保存了原生 blob 且 bounds 校验通过，再 `window.restore_native_window_state(blob)`。
  - 落盘：`window.on_window_should_close(cx, …)` 捕获并写盘（返回 `true` 不阻断关闭）。
- **smoke-test 兼容**：`#[cfg(feature = "smoke-test")]` 下 `restored_state = None` 且**不注册** `on_window_should_close`，`GLOW_SMOKE_START_SIZE` 仍然决定初始尺寸，行为与改动前一致。
- 顺带把 `should_suppress_dialog` 里的环境变量判断抽成 `env_flag_value` / `env_flag`（行为不变），供 `GLOW_EINK` / `GLOW_MICA` / `GLOW_NO_MICA` 复用。

### 2. 封面工艺（`crates/desktop/src/app/shelf.rs`）【已实现，视觉已截图；效果按 DESIGN 刻意极弱】

- 抽出 `ReadingApp::cover_craft(cover, materials, selector)`（`shelf.rs` 末尾新增 `impl` 块），书房两处封面（`接着读` 40×56、书列 38×52）统一走它：
  - 圆角：外层容器 `rounded(px(6.))` + `overflow_hidden`（原内层 `rounded(px(4.))` 去掉），落在 DESIGN §2.2「纸面圆角 6–8px」内；
  - 装订侧浅阴影：左侧 3px 竖条，`text` 色 `opacity(0.04)`（**≤ 4%**）；
  - 外侧页角静态暖晕：右下 14×14 `linear_gradient(315°, 暖色 4% → 0%)`（**≤ 4%**，静态、无动画）；
  - 悬停：`.hover(|style| style.opacity(0.92))` —— **只改 opacity，不发光、不霓虹、不加阴影**。
  - 暖色锚点 `COVER_WARM_ANCHOR = 0xd8a65a`（复用本文件书房插画已有的灯色，不随主题换色）。
- 兜底封面（无 `cover` 的书）**已有**书脊（5px 压暗带 + 1px 高光缝）与排版首字（`editorial_font`），本轮核对质量后**未改**；真实封面与兜底封面现在都套同一层工艺。
- 「接着读」纸卡原有的装订侧 4% 折痕保持不动。

### 3. 去材质总开关（`shelf.rs`）【已实现；纯函数已单测覆盖但未执行，见「验证证据」】

- 一条判断控制全部封面材质：
  ```rust
  fn cover_materials(theme_reduced_motion: bool, system_reduced_motion: bool, eink: bool) -> bool {
      !(theme_reduced_motion || system_reduced_motion || eink)
  }
  pub(super) fn cover_materials_enabled(&self, cx: &App) -> bool {
      cover_materials(self.theme().reduced_motion, cx.reduce_motion(), crate::env_flag("GLOW_EINK"))
  }
  ```
  `shelf()` 开头算一次 `materials`，传给两处 `cover_craft`；为假时**不生成**阴影条与暖晕（不是把透明度调 0，是不建元素）。
- 三条来源：主题「减少动效」(`store.state.theme.reduced_motion`)、系统 `App::reduce_motion()`、`GLOW_EINK=1`。
- **手动验证方法**：① `GLOW_EINK=1` 启动 → 封面无左侧阴影条、右下无暖晕（`target/shell-shots/after-eink-1024x720.png`）；② 设置里切「减少动效」→ 同上；③ 恢复默认 → 材质回来。代码层面 `cover_craft` 在 `materials == false` 时不 `child()` 任何装饰层。

### 4. Mica 评估【未上线（默认不启用），仅保留评估开关】

- 结论：**不上线**。三条理由：
  1. 根层铺满不透明静态 Backdrop（`app/mod.rs:4607` `.bg(rgb(hex(&t.background)))`），窗口内没有任何透明像素 → Mica 被完全遮住，**视觉收益为零**；
  2. 与 DESIGN §2.1「Backdrop 是每套空间的静态填色」+ §2.2「对比度按最终合成色重算」冲突（Mica 会叠加用户壁纸采样，破坏一空间一强调色与对比度基线，R16 差距表已预警）；
  3. R16 发现 8：非 `Opaque` 背景会关掉亚像素文字抗锯齿。
- **实测副作用（重要）**：开 `GLOW_MICA=1` 启动两次，**保存的窗口 bounds 都没有被恢复**（窗口回到默认 1280×820，`after-mica-1024x720.png` 为 1618×1072），而同一条 `window-state.json` 在默认（Opaque）下能正常恢复 —— Mica 与本轮窗口状态记忆在 Windows 上互斥。
- 开关：`window_background = if env_flag("GLOW_MICA") && !env_flag("GLOW_NO_MICA") { MicaBackdrop } else { Opaque }`。**默认 Opaque**；`GLOW_NO_MICA=1` 永远强制不透明。书页保持 `Opaque` 的要求因此天然满足（本轮没有做按页面切换，因为切换点在 `app/mod.rs`，不属于本 lane）。
- 未做的 Mica 对比图：只截了 `GLOW_MICA=1` 一张（因根层不透明，肉眼与默认无差别），未做「透明根层 + Mica」的极端对照（需要改 `app/mod.rs`，不属于本 lane）。

### 5. 辅助脚本（`scripts/dev/resize-window.ps1`，新增）【已验证通过】

按标题把窗口改成指定客户区尺寸（`SetWindowPos`），用于截 1024×720 档；`capture-window.ps1` 未改。

## 为什么（引用研究结论）

- 窗口零记忆（每次 `Bounds::centered(None, 1280×820)`）是 R16「最明显的 5 个不像精品」第 2 条；R16 规格 3 给了 `native_window_state` 路径，本轮核实后按实际 API 落到「bounds + 显示器 uuid」回退（**规格增量 1**）。
- 封面静止阴影 / 书脊：R01 发现 17、18、20 与「可直接落地的规格 16–20」；但 DESIGN §2.2 的「仅装订侧一条浅阴影、外侧页角静态暖晕、均 ≤ 4%、纸面圆角 6–8px」**严于** R01 的 `0 1px 3px rgb(0 0 0 / .12)`，本轮按 DESIGN 执行（**规格增量 2**）。
- 去材质总开关：R01 发现 21 / 建议 P1-10（`data-eink` 一条属性关阴影与过渡）。
- Mica：R16 发现 1、2、8 与「与现有实现的差距」表（`DESIGN §2.1` 纯色 Backdrop vs Mica 壁纸采样）。

## 验证证据

**编译 / 自检**

- `export CARGO_TARGET_DIR=E:/reading_light/target && cargo check -p glow-reading --features ui-test --locked` → `Finished dev profile … in 7m 28s`（共享缓存排队），**通过**，仅有改动前就存在的 dead_code 警告。
- 测试 profile 编译（`cargo test -p glow-reading --features ui-test --locked --no-run`）**通过**（期间修掉一个真实问题：本 crate `use gpui_kit::*` 会把 gpui 的 `test` 属性宏带进作用域，必须在测试模块里 `use core::prelude::v1::test;`，否则 `#[test]` 递归展开失败）。

**运行期（真实二进制 + 沙箱数据目录 `target/sandbox`）**

- 关窗落盘：窗口缩到 1024×720 后 `CloseMainWindow()` → `target/sandbox/window-state.json`：
  ```json
  { "version": 1, "bounds": { "x": 384.0, "y": 142.4, "width": 1024.0, "height": 720.0 },
    "maximized": false, "fullscreen": false, "display_uuid": "78692035-3a04-52f3-a2bf-1133155ae828" }
  ```
  `native` 字段缺席 —— 与「Windows 上 `native_window_state()` 恒为 `None`」的核实结论一致。
- 重启恢复：同一条记录重启后窗口为 1298×947 外框（= 125% DPI 下 1024×720 客户区），`after-restored-1024x720.png` 与 `after-1024x720.png` 尺寸一致 → **读写 + 恢复路径成立**。

**截图（`target/shell-shots/`，`target/` 被 gitignore，不随提交）**

| 文件 | 说明 |
|---|---|
| `before-1280x820.png` / `before-1024x720.png` | 改动前书房（1280×820 / 1024×720） |
| `after-1280x820.png` / `after-1024x720.png` | 改动后同档 |
| `after-restored-1024x720.png` | 重启后按 `window-state.json` 恢复的窗口 |
| `after-eink-1024x720.png` | `GLOW_EINK=1`（去材质） |
| `after-mica-1024x720.png` | `GLOW_MICA=1`（评估用，未上线；窗口未恢复保存的 bounds） |

用 `read` 工具实际看过的：`before-1280x820.png`、`after-1280x820.png`（两者视觉几乎一致，符合 ≤4% 的预期；封面圆角 4→6px）。其余四张**只截未看**（【已实现未验证】的视觉部分）。

**测试：已实现但未执行**（如实记录）

- `main.rs` 底部 `mod window_state_tests`：5 个 `#[test]`（落盘往返、缺失/损坏/版本不符回退、native blob base64 往返、显示器内恢复为 Maximized、屏幕外/部分出屏/退化尺寸回退、`env_flag_value` 解析）。
- `shelf.rs` 底部 `mod shelf_cover_craft_tests`（2 个纯函数 `#[test]`）+ `#[cfg(all(test, feature = "ui-test"))] mod shelf_cover_ui_tests`（1 个 `#[gpui::test]`：默认开启材质 → 主题 `reduced_motion` 关闭 → 系统 `App::set_reduce_motion(true)` 关闭）。
- **未执行原因**：① 共享 `CARGO_TARGET_DIR` 下 `glow-reading` 的 test 二进制被并行 lane 覆盖（`cargo` 认为产物 fresh，但 `glow_reading-99c2e97cd5666494.exe` 里搜不到本 lane 的字符串 `window-state.json` / `cover_materials_enabled`，`--list` 只有 180 个测试且无本 lane 条目）；② 改用私有 `CARGO_TARGET_DIR=<worktree>/target/private` 后，链接阶段 `rustc-LLVM ERROR: IO failure on output stream: no space on device`（E: 盘 96% 满），**测试从未真正跑起来**。收尾时已删除 `target/private`（释放 2.9G）。
- 因此本报告把窗口记忆标为「运行期已验证」、单测标为「已实现未验证」。

## 规格增量（需要主会话裁决是否写进 DESIGN.md）

1. **§6 / 壳层**：窗口状态记忆落盘为 `<store root>/window-state.json`（version 1；`native` base64 blob + `bounds` + `maximized` + `fullscreen` + `display_uuid`）。**注意 R16「规格 3」在 Windows 上不可用**：`native_window_state()` 仅 macOS 实现，Windows/Linux 走 bounds + 显示器 uuid 回退；恢复前必须校验窗口完整落在某台显示器内，否则回退居中 1280×820。建议把这条写成 §6 的平台落差。
2. **§2.2 封面工艺**：封面外层圆角统一 6px（原 4px），装订侧阴影与外侧暖晕各 ≤ 4%，暖晕色锚点 `0xd8a65a`（不随主题）。R01 的 `0 1px 3px rgb(0 0 0/.12)` **强于** DESIGN 的 ≤4%，本轮按 DESIGN 执行；请确认「封面阴影 ≤4%」是否也要覆盖兜底封面上那条 24%/34% 的**书脊压暗带**（本轮按「书脊是封面图形、阴影是纸面材质」处理，未改）。
3. **§2.2 / §6.3 去材质总开关**：主题「减少动效」、系统 `App::reduce_motion()`、`GLOW_EINK=1` 三者任一为真时，封面阴影 / 暖晕全部不生成；建议 DESIGN 写明「一条判断控制全部材质」及其三个来源。
4. **§2.1 材质**：Mica **未上线**（默认 Opaque；`GLOW_MICA=1` 仅供评估，`GLOW_NO_MICA=1` 强制关闭）。理由：根层不透明 → 无视觉收益；与静态 Backdrop / 对比度基线冲突；且实测与窗口状态恢复互斥。

## 风险与未完成

- **【已放弃】悬停 200ms `cubic-bezier(.2,0,0,1)` 过渡**：`gpui-pre 0.3.11` 的 `Style` **没有 transform / transition**（只有 `opacity`）；`gpui_base::motion::transition()` 需要 `&mut Window` + `&mut App`，而 `shelf(&self, window: &Window, cx: &Context<Self>)` 拿不到（调用点在 `app/mod.rs:4570`，不属于本 lane）。当前只做**静态 opacity 悬停**（0.92），无缓动、无 transform。
- **【未完成】单测未执行**（磁盘满 + 共享缓存产物互相覆盖，见上）。测试代码已编译通过。
- **【未验证】** `after-1024x720.png` / `after-restored-*` / `after-eink-*` / `after-mica-*` 四张截图未用 `read` 看过；`GLOW_EINK=1` 的「材质确实消失」只由代码路径保证，未做像素比对。
- **【未验证】** 最大化 / 全屏 / 多显示器 / DPI 切换后的恢复；`native` blob 路径（macOS）在本机无法验证。
- **【风险】** 落盘只在 `on_window_should_close` 触发；进程被强杀 / 崩溃时不写盘（此时沿用上一次记录）。
- **【风险】** `window-state.json` 是 store root 下的新文件；未升 `state.json` 版本、未改 `crates/core`（不属于本 lane），如需纳入备份/迁移需主会话决定。
- **【风险】** 共享 `CARGO_TARGET_DIR` 下同名 package 的产物会被并行 lane 覆盖，**验证结论可能来自别人的二进制**（本轮已实测到）。集成阶段请用私有 target dir 或串行验证。

## 需要别人配合

1. **`app/mod.rs`（app lane）**：
   - 悬停缓动需要 `shelf()` 能拿到 `&mut Window` + `&mut App`（或把封面包进一个自定义 `Element`），才能用 `gpui_kit::base::motion::{transition, Transition, Easing::cubic_bezier(0.2,0.0,0.0,1.0)}`（`gpui-base 0.9.0` 已有，且自动遵守 `App::reduce_motion`）。
   - 若将来真要上 Mica，页面切换时需要在这里调 `window.set_background_appearance()`（书页 / 专注 / 电台必须 `Opaque`）。
2. **tooling / 集成**：磁盘已 96% 满；`glow-reading` 的 test 二进制在共享 target dir 下会被并行 lane 覆盖 —— 集成跑测试请串行或用私有 target dir。
3. **DESIGN.md / CHANGELOG（主会话）**：上面「规格增量」四条。
4. **测试执行**：单测需要在有磁盘空间的环境里跑一次 `cargo test -p glow-reading --features ui-test --locked window_state` 与 `cover_materials`。
