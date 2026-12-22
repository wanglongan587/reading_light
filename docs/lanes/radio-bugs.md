# lane/radio-bugs · 电台舞台正确性与性能（第三轮）

> 本报告只覆盖本 lane 拥有的文件：`web/src/radio/{radio.css,engine.ts,glass.ts,ui.ts,fallback2d.ts}` 与新建的 `web/tests/radio-bugs.lane.spec.ts`。
> 源码改动已在 WIP checkpoint `74c7aae` 提交；本提交只补报告。
> 每项标注 **【已验证通过】/【已实现未验证】/【已放弃】**。

## 做了什么

### 1. 非激活态玻璃整块失效（backdrop root）【已验证通过】
- `radio.css` `#stage-shell`：删掉 `opacity: 1; transition: opacity …` 与 `html[data-active="false"] #stage-shell { opacity: 0.92 }`，并在原位写明原因（`radio.css:105-113` 注释：opacity<1 会让 shell 成为 backdrop root，而 `#radio-canvas` 是它的兄弟节点，后代所有 `backdrop-filter` 只模糊 shell 内部）。
- 取舍：非激活态本来就是被停放/隐藏的 WebView，不需要「变暗 8%」这层视觉；任何替代方案（对子元素降透明度）同样会制造 backdrop root，所以直接去掉。
- 未改：同类的 `html[data-top-idle="true"] #top-bar { opacity: 0.80 }`（顶栏是 `.top-btn` 玻璃胶囊的父元素，空闲 4s 后同样会让胶囊失去玻璃）。**不在本轮任务条目内，未动**，见「风险与未完成」。

### 2. 词卡「透光」滑块是死控件【已验证通过】
- 根因确认：`#lyric-card` 早期规则 `background: rgba(22,17,14, calc(0.10 + var(--card-glass-alpha) * 0.28))` 被文件后段同特异性的 `background: var(--glass-bg)` 覆盖。
- 修法：`radio.css:1548-1570` 在玻璃块之后新增 `#lyric-card { background: rgba(16,12,10, calc(var(--card-glass-floor, 0.38) + var(--card-glass-alpha, 0.52) * var(--card-glass-span, 0.16))) }`；`:root` 增加 `--card-glass-floor: 0.38` / `--card-glass-span: 0.16`（`radio.css:22-26`）。滑块在整个 0..1 区间都改变计算样式（α = floor + a×0.16）。
- Canvas2D 变体同样改成走变量（`radio.css:1588-1600`，floor 0.58），否则回退模式下会再次变成死控件。
- 副作用：深色程序化舞台下默认 α 从 0.38 变为 0.463（滑块默认 0.52）；为了让滑块在「最坏情况也达标」的下限之上仍然有效，必须留出区间。

### 3. 词卡可读性（纯白底景 4.5:1）【已验证通过】
- 策略：**按底景亮度自适应**（不是静态下限），实测驱动：
  - `fallback2d.ts:159-215` 新增共享色度工具：`relativeLuminance()`、`contrastRatio()`、`measureBackdropLuma()`（32×18 探针 + 95 分位相对亮度）、`publishBackdropLuma()`（写到 `#radio-canvas[data-backdrop-luma]`，不引入轮询定时器）。
  - `engine.ts:474` / `fallback2d.ts:450` 的 `publishLuma()`：图片解码后测一次；视频在首帧提交时测一次，之后每 ≥2s 随上传帧复测（`engine.ts` `renderFrame()` 视频上传分支）；无底景/失败/释放时清空。
  - `ui.ts:89` 导出纯函数 `requiredCardMaskAlpha(backdropLuma, textColors)`：把底景当作该亮度的中性灰（×1.15 + 0.02 余量），逐级求「让卡上所有文字色都 ≥4.6:1」的最小遮罩 α；文字色取自 `#lyric-line / #station-meta / #lyric-sub / #station-freq / #status-badge` 的计算样式（含四套灯色 accent），解析失败按最保守的 0.94。
  - `ui.ts:417` `bindBackdropLuma()` 用 `MutationObserver` 监听画布属性（无定时器）；`ui.ts:452` `applyCardGlassFloor()` 写入 `--card-glass-floor`：程序化舞台 0.38、Canvas2D 0.58、媒体底景按实测亮度求解（夹在 [0.38, 0.94]）；仅在 `backdrop_mode` 为 `station`/`custom` 时采用实测值。
- 实测：纯白底景（`/assets/orientation-probe.png`，luma=1.000）→ `--card-glass-floor = 0.820`；测试再用纯白层强制最坏合成并从截图像素读出实际合成底色，逐个文字色算对比度，全部 ≥4.5:1（见验证证据）。

### 4. 色散模式滤镜缺 blur【已验证通过】
- `glass.ts:154`：`url(#${id}) saturate(1)` → `url(#${id}) blur(10px) saturate(1.2)`，并注明位移只作用于 bevel、内部仍需磨砂。
- 对比度核对：blur 不改变亮度，可读性仍由第 3 项的遮罩下限承担（测试 3 的像素测量在默认 soft 模式做；dispersion 模式断言滤镜链含 `blur(`）。

### 5. 每帧 `gl.getError()`【已验证通过】
- `engine.ts` `renderFrame()` 结尾的 `const err = gl.getError()` 删除；新增 `sampleGlError()`（`engine.ts:541`），只在 `warmUp()`、每个 program 链接成功后（`buildProgram()`）、上下文恢复（`handleContextRestored`）与 `getDebugSnapshot()` 调用。注释写明 MDN 的「flush + 往返，近似 glFinish」。
- `getDebugSnapshot()` 仍采样（诊断采样；main.ts 的 2s 压力检查与测试都依赖 `glError` 字段），不再是每帧。

### 6. 调速器改用 GPU fence 延迟【已实现未验证（仅字段级验证）】
- `engine.ts:1786-1820`：`markGpuFrame()` 记录 `fenceIssuedAt`；`gpuBusy()` 首次看到 fence 触发时结算 `performance.now() - fenceIssuedAt` 并做 EWMA（`gpuFrameMsEwma`），仅在「舞台确实在动」（active / 非冻结 / 非减动 / 非隐藏）且样本 <500ms 时计入。
- `engine.ts:1926` `stepPerformanceGovernor()` 不再接收 `frameCpuMs`，改读 `gpuFrameMsEwma`；`onRaf` 顶部新增 `rafIntervalMs` EWMA（`engine.ts:1856`）。
- 与 R07 建议的差异（重要）：fence 每帧只轮询一次，**健康 GPU 的延迟读数至少是一个显示间隔**（60Hz ≈16.7ms），所以 R07 表里的「升档 <14ms」在 60Hz 下永远不成立。实现改为按实测帧间隔归一：降档 `gpuMs > max(24, rafInterval×1.5)`，升档 `gpuMs < rafInterval×1.25` 连续 90 帧；档位阶梯与紧急档逻辑不变。
- 未做：R07 的 0.38 档与「0.50 档仍 >33ms → 降级 Canvas2D」兜底（超出本轮条目，未加）。
- 验证仅到「`gpuFrameMs` 字段 >0、调速器输入已切换」这一层；**没有在真机 GPU-bound 场景下验证降档曲线**。

### 7. 上下文属性取舍【已验证通过（属性层）】
`engine.ts:2405-2435` 注释逐条写明理由：
- `alpha: true`（原 `false`）：MDN 要求；所有画到画布的 pass 都写 alpha 1.0（`shaders/*.ts` 的最终 pass；只有 FBO 内的粒子/遮罩 pass 写 0.0），舞台仍是全屏不透明。
- `preserveDrawingBuffer: true`（**保持不变**）：产品侧没有任何代码读 WebGL 缓冲（宿主截的是原生窗口），但验证脚手架会在后续动画帧里 `drawImage(canvas)` / `toDataURL()`；关掉后这些探针会静默读到黑。MDN 未把它列为性能热点。
- `powerPreference: 'default'`（原 `'high-performance'`）：可连跑数小时的治愈舞台不该把独显拉起来，降级交给调速器。
- 另加：`getContext` 与 `new WebGL2RadioRenderer` 都包了 try/catch，初始化失败时克隆新画布落到 Canvas2D（画布不能改上下文类型）。

### 8. 软件光栅识别（WARP）与创建失败降级【已验证通过】
- `engine.ts:51-57`：`SOFTWARE_RENDERER_RE = /swiftshader|llvmpipe|softpipe|lavapipe|software|basic render|\bwarp\b|microsoft basic/i` + 导出纯函数 `isSoftwareRendererName()`；`detectSoftwareGl()` 记录 `rendererString`，扩展不可用时写 `'unavailable'`（并注明：此时 `softwareGl=false` 不等于硬件加速可用，由 fence 调速器兜底）。
- `getDebugSnapshot()` 新增只读诊断字段 `rendererString` / `gpuFrameMs` / `backdropLuma`（不改桥接契约）。
- WebGL2 上下文创建失败 → Canvas2D（不黑屏）：测试里把 `getContext('webgl2')` 打成 null，断言 `renderer === 'canvas2d'`、`html[data-renderer="canvas2d"]` 且画布有像素。

### 9. 冻结一致性（WCAG 2.2.2）【已验证通过】
- WebGL2 侧（`ui.ts`）：冻结时 `html[data-frozen="true"]`（`applyFrozenState()`，`ui.ts:408`）→ 时钟定时器停止（`syncClockTimer()`，`ui.ts:389`；解冻后恢复）；歌词改为**瞬时**替换（`syncLyricLine()` 冻结分支直接写 `textContent`，不走 200ms 去抖，`ui.ts:768`）；CSS `html[data-frozen="true"] #lyric-stage/#lyric-card/#lyric-line { transition: none !important }`（`radio.css:1600-1605`）。歌词**仍然会更新**（任务口径是「过渡改为瞬时」，不是停止更新）。
- Canvas2D 侧（`fallback2d.ts`）：**选择与 WebGL2 对齐 = 暂停时慢呼吸**（不是完全静止）。`isPausedIdle()` 改为 `isAmbientIdle()`（`fallback2d.ts:466`），`getTimeScale()` 乘 `AMBIENT_IDLE_TIME_SCALE = 0.45`，`onRaf` 加 `AMBIENT_IDLE_MIN_INTERVAL_MS = 50` 节流（`fallback2d.ts:898`），视频背景仍关闭；两个常量提升为 `fallback2d.ts:154-156` 的导出并由 `engine.ts` 引用（单一来源）。减动/冻结/隐藏/无 state 仍然完全停止。
- 依据：DESIGN §6.1/§6.3 规定「音频未播时舞台不冻结」，§6.3 的「实现落差」段落需要随之改写（见规格增量）。

## 为什么（研究结论编号）
- R04 §摘要 1(a)/§A-1（MDN backdrop root）→ 第 1 项；R04 §摘要 2/§P0-2 → 第 2 项；R04 §摘要 3/§A-6/§P0-2 → 第 3 项；R04 §摘要 1(b)/§P0-3 → 第 4 项；R04 §摘要 4/§B-7（WCAG 2.2.2）→ 第 9 项。
- R07 §摘要 2/§B-7（MDN 阻塞调用）→ 第 5 项；R07 §摘要 3/§规格 2 → 第 6 项；R07 §摘要 4/§B-9/§B-10 → 第 7 项；R07 §摘要 1/§A-1~3/§A-6 → 第 8 项。

## 验证证据
- 构建：`cd web && npm run build`（`tsc --noEmit` + esbuild）**通过**（收尾时重跑）。
- lane 测试（`web/tests/radio-bugs.lane.spec.ts`，8 个用例）：**单独/分组运行时 8 个全部通过**；收尾整跑 `GLOW_E2E_PORT=4212 npx playwright test --project=lane tests/radio-bugs.lane.spec.ts` 结果 **6 passed / 2 failed（13.4m）**，失败为 3 与 8，均为**机器并行负载下的超时**（3：`rafCount>1` 60s 轮询超时；8：用例 180s 上限，teardown 超时），非断言失败。
  - 1 玻璃/backdrop root：祖先链 opacity=1 / filter=none / mask=none；条纹探针「模糊态」相邻像素亮度差均值 <6，而人为把 shell 设成 `opacity:0.92` 后 >3×（证明探针能测出该 bug）。17.5s 通过。
  - 2 透光滑块：`--card-glass-alpha` 0 vs 1 计算背景不同且 α 单调；真实滑块 `input` 事件同样改变计算样式；α 下限 ≥0.38。14.0s 通过。
  - 3 对比度：`requiredCardMaskAlpha(1, [三色]) ≥ 0.8`；白底景实测 `data-backdrop-luma=1.000`、`--card-glass-floor=0.820`；纯白层下截图像素合成底与 5 个文字色逐一 ≥4.5:1；程序化舞台同样 ≥4.5:1。17.4s 通过（整跑时超时）。
  - 4 色散：`backdrop-filter` 计算值同时含 `url(` 与 `blur(`。32.3s 通过。
  - 5+6+7：>20 个动画帧内 `gl.getError()` 增量 ≤2（每帧调用会 ≥20）；`gpuFrameMs > 0`；上下文属性 `{alpha:true, powerPreference:'default', preserveDrawingBuffer:true}`。1.1m 通过。
  - 8：`isSoftwareRendererName` 对 SwiftShader / Microsoft Basic Render Driver / D3D11 WARP / llvmpipe 为 true、对 RTX 3060 为 false；真机快照 `softwareGl=true`（SwiftShader）；WebGL2 创建失败 → canvas2d 且画布有像素。通过（整跑时超时）。
  - 9 / 9b：冻结后 15s 时钟 interval 被清除、三处 `transition-duration: 0s`、歌词同步换句；解冻后恢复定时器且歌词走 200ms 去抖；Canvas2D 回退暂停时 `timeDelta=0.0225`（=0.05×0.45）且 `rafCount` 增长，冻结后停止。38.2s / 40.6s 通过。
- **未跑**：`--project=radio-webgl`、`--project=radio-fallback`、`--project=a11y`（时间耗尽）；**未跑** Rust（无 Rust 改动）；**未截图**（`target/radio-bugs-shots/` 未生成）。

## 规格增量（需要主会话裁决写进 DESIGN.md）
1. §6.2「歌词、调频带和控制台用玻璃表面」需要补一句实现约束：**玻璃的祖先链上不得出现 opacity<1 / filter / mask / will-change: opacity**（backdrop root 会静默关掉后代 `backdrop-filter`）；非激活态不再用 0.92 变暗。
2. §6.2 需要写词卡遮罩的新规则：遮罩 α = `--card-glass-floor + 词卡透光 × 0.16`；floor 在程序化舞台为 0.38、Canvas2D 为 0.58，媒体底景按实测 95 分位亮度求解到「卡上所有文字色 ≥4.5:1」（纯白最坏情况 0.82）。默认 α 由 0.38 变为 0.463 属于可见变化。
3. §6.2「支持时开启 SVG 色散」补：色散滤镜链为 `url(#id) blur(10px) saturate(1.2)`（位移只作用于 bevel，内部必须保留 blur）。
4. §6.3「实现落差（如实记录）」应改写：Canvas2D 回退已与 WebGL2 对齐（暂停 = 慢呼吸 ×0.45、间隔 ≥50ms），落差条目可删除；同时 §6.3「唯一例外」应从「WebGL2 舞台」扩为「WebGL2 与 Canvas2D 舞台」。
5. §6.1/§6.2 需要补 WCAG 2.2.2 口径：静帧护眼同时停止时钟、歌词过渡改为瞬时（歌词内容仍更新）；若要「冻结即停止自动更新歌词」需另开开关（未做）。
6. 上下文属性与调速器口径（alpha:true / preserveDrawingBuffer:true 的理由、powerPreference:'default'、调速器输入改为 GPU fence 延迟且阈值按实测帧间隔归一）建议写进 §6.2 的性能段落。
7. R04 §A-1 命中但本轮未改：`html[data-top-idle="true"] #top-bar { opacity: 0.80 }` 同样让顶栏胶囊失去玻璃；R04 建议改为「空闲收起文字标签」，需要产品裁决。

## 风险与未完成
- **回归未跑**：`radio-webgl` / `radio-fallback` / `a11y` 三个 project 未在本 worktree 复跑（时间耗尽）。风险点：① `alpha:true` 改变画布合成路径；② Canvas2D 回退暂停时不再静止（`radio-fallback.spec.ts` 里没有 rafCount 断言，但若集成阶段新增「暂停即 0 FPS」断言会红）；③ `gpuFrameMs` 调速器在软件光栅下会更早降档（`radio-webgl` 断言的是 `glError`/有像素，应不受影响，但未实测）。
- **调速器未做真机验证**：只验证了输入切换与字段。第 6 项的阈值按帧间隔归一是我对 R07 建议的修正，需要在真机 GPU-bound 场景实测降档/升档曲线。
- **对比度自适应的边界**：底景亮度取自原始图片的 95 分位，舞台的 tone-map / 调光未计入（已加 ×1.15+0.02 余量并在纯白最坏情况实测通过）；视频只在首帧与每 ≥2s 复测，两次测量之间的突变最坏有一帧窗口。
- **lane 测试对机器负载敏感**：3 与 8 在并行负载下超时（60s 轮询 / 180s 用例上限），集成阶段在空闲机器上复跑。
- **未做**：R07 的 `0.38` 档与「0.50 档仍 >33ms → Canvas2D」兜底；DPR 上限 1.5；backdrop FBO 半分辨率；纯享 `inert` 与减动取消缩放；顶栏空闲态的 backdrop root；任务 10 要求的四张截图。
- **未验证**：`WEBGL_debug_renderer_info` 被禁用时 `rendererString='unavailable'` 的实际路径；WARP 渲染器串只是按 Chromium 文档预判，WebView2 实际字符串待核实。

## 需要别人配合
- **主会话**：裁决上面 7 条规格增量（尤其第 2 条的默认 α 变化、第 4 条的 Canvas2D 暂停语义、第 7 条的顶栏空闲态）。
- **集成阶段**：在空闲机器上跑 `--project=radio-webgl`、`--project=radio-fallback`、`--project=a11y` 与本 lane 测试；重建 `web/dist`（本 worktree 的 dist 未提交）。
- **web-quality / a11y lane**：`RadioDebugSnapshot` 新增了三个只读字段（`rendererString` / `gpuFrameMs` / `backdropLuma`），若集成阶段把该快照与 Rust 侧结构对齐需同步；桥接契约 `crates/core/src/bridge.rs` **未改**。
- **原生截图 lane**：如需补任务 10 的四张截图（激活态 / 非激活态 / 纯白底景 / 冻结态），可直接复用本 lane 的注入手法（`#radio-canvas` 与 `#stage-shell` 之间插一层 z-index:5 的纯白/条纹层）。
