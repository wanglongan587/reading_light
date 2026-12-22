# R07 · 电台舞台的 WebGL2 视觉：技法、许可与性能分级（2026-12 增量）

> 专题：电台舞台（`web/src/radio/`）的着色器技法、许可边界与性能分级。
> 基线：`docs/research/round2/R03-radio-ambient-ux.md`（2026-12-18）与 `docs/research/03-radio-audiobook-ux.md`（2026-12-17）。
> 本轮只写**增量**：旧报告未覆盖的事实、更细的数字、可直接落地的规格。
> 证据类型：**[官方文档] [一手源码] [评测] [社区反馈] [推断]**。
>
> **检索限制（如实记录）**：本轮 `web_search` 的 Exa 提供方全程返回 429（免费配额耗尽），未配置 Parallel/其他 key；`source_check` 因此**未能使用**。DuckDuckGo / Mojeek / Bing 抓取分别遇到验证码、403 与地域化结果，均未产出可用来源。**所有结论均来自对已知权威 URL 的直接 `fetch_content`**（Chromium 源码镜像、Chrome Platform Status 官方 API、MDN、W3C WAI、Microsoft Learn、GitHub raw LICENSE）。凡未能取得一手页面的条目一律标「待核实」，不做补白。

---

## 摘要（5 条可执行）

1. **P0 · 软件光栅路线正在被 Chromium 拆掉。** Chrome Platform Status 官方记录「Remove SwiftShader fallback」已定为 desktop milestone **139**、macOS/Linux「as early as Chrome 138」，Windows 侧另有一条记录同时「试验用 Microsoft WARP 取代 SwiftShader」。后果有三：① `engine.ts::detectSoftwareGl()` 的正则 `/swiftshader|llvmpipe|software|basic render/i` 必须在 WARP 落地前补上 WARP 渲染器串；② **WebGL2 上下文创建可能直接失败**，`fallback2d.ts` 从"兜底"变成无 GPU 机器上的**唯一**路径，而它与 WebGL2 在暂停时行为不一致（`DESIGN.md` §6.3 已如实记录）；③ **不要用 `--enable-unsafe-swiftshader` 兜底**——Microsoft Learn 的 WebView2 flag 文档明写「For production apps, do not use these flags」。
2. **P0 · 每帧 `gl.getError()` 是被官方点名的阻塞调用。** MDN「Avoid blocking API calls in production」写明 `getError()` 会 flush 并与 GPU 进程往返，效果近似 `glFinish()`，在主线程会拖慢整页。`engine.ts::renderFrame()` 结尾**每帧**调用一次（`getDebugSnapshot()` 再一次）。改为只在 `warmUp()` / 编译链接 / 诊断采样时调用。
3. **P0 · 性能调速器量错了对象。** `stepPerformanceGovernor(frameCpuMs)` 量的是 JS 提交 GL 命令的 CPU 耗时，**不是 GPU 出帧耗时**。GPU-bound 场景下 CPU 提交可能只有 1–3ms，调速器永远不降档。已有 `gpuFence`（`fenceSync` / `clientWaitSync`）可直接量 GPU 延迟，应把 EWMA 输入换成 fence 信号等待时长。
4. **P1 · 上下文属性有三处与官方建议相悖**：`alpha:false`（MDN「Avoid alpha:false, which can be expensive」，crbug 1045643）、`preserveDrawingBuffer:true`（每帧强制保留后备缓冲）、`powerPreference:'high-performance'`（MDN 定义为「Prioritizes rendering performance over power consumption」，对一个可连跑数小时的治愈电台是明确的耗电取向）。
5. **许可：R03 的 P0 红灯已解除，但新增一条更硬的事实。** `rainGlass.ts` 已重写为自研珠粒/细流场（源码注释 + `DESIGN.md` §1/§6.2 均已改写）。本轮新发现：**The Book of Shaders 仓库 master 的 LICENSE（Copyright (c) 2025）已是「All rights reserved」**，明写「You cannot use this Work in any commercial or non-commercial product」——它长期被当作 CC BY-NC-SA 学习材料，这条必须写进团队的"参考白名单"。可安全复用的是 **ashima/webgl-noise（MIT）**、**stegu/webgl-noise（MIT）**、**three.js（MIT）**。

---

## 关键发现

### A. 软件光栅 / WebGL 可用性（2026 的最大变量）

1. **结论：Chromium 已把「WebGL 自动回退到 SwiftShader」标记为废弃，并计划让 WebGL 上下文创建直接失败。**
   **来源**：[Chrome Platform Status API：`Remove SwiftShader fallback`（id 5166674414927872）](https://chromestatus.com/api/v0/features?q=swiftshader)、[Chromium `docs/gpu/swiftshader.md`](https://raw.githubusercontent.com/chromium/chromium/main/docs/gpu/swiftshader.md)。
   **证据类型**：[官方文档] + [一手源码]。**置信度**：高（记录原文 + Chromium 主干文档原文一致）。
   **原文要点**：「Allowing automatic fallback to WebGL backed by the software renderer SwiftShader is deprecated and WebGL context creation will fail instead of falling back to SwiftShader.」理由两条：① SwiftShader 因在 GPU 进程里跑 JIT 代码而"a high security risk"；② 从高性能 GPU 回退到 CPU 实现体验差且用户不可控。文档末句直接给开发者：「Chromium and other browsers do not guarantee WebGL availability. Please test and handle WebGL context creation failure and fall back to other web APIs such as Canvas2D.」
   **数字**：该记录 `shipping_year: 2025`、`rollout_milestone: 139`、`desktop_first: 139`、`rollout_plan_displayname: "Will ship enabled for all users"`；macOS/Linux 的 `rollout_details` 写「Swiftshader will be disabled on MacOS and Linux as early as Chrome 138.」。记录自身 `accurate_as_of: 2025-07-09`（**注意：这是记录的准确日期，不是本轮检索日期**）。

2. **结论：Windows 侧另有一条独立记录，里程碑同为 139，明确「试验用 Microsoft WARP 取代 SwiftShader」。**
   **来源**：同上 API 返回的第二条 feature（id `6082061477347328`，`created: 2025-04-02`，`rollout_platforms: ["7"]` 即 Windows，`rollout_milestone: 139`）。
   **证据类型**：[官方文档]。**置信度**：高（原文）；**WARP 落地后 `UNMASKED_RENDERER_WEBGL` 的实际字符串 = 待核实**。
   **原文要点**：「The fallback to Swiftshader after three out-of-memory (OOM) errors will be disabled on Windows. Swiftshader usage will be limited to devices without a GPU or those with a GPU on the blocklist. Simultaneously on Windows, we will experiment will replacing SwiftShader with Microsoft WARP.」（原文含两处拼写错误 `will`/`experiment will`，此处照录。）

3. **结论：Chromium 主干确实存在 `--enable-unsafe-swiftshader`，语义是「允许 WebGL 使用 SwiftShader」，且 ANGLE 侧有专门的 `swiftshader-webgl` 与 `d3d11-warp-webgl` 实现名。**
   **来源**：[`ui/gl/gl_switches.cc`（main）](https://raw.githubusercontent.com/chromium/chromium/main/ui/gl/gl_switches.cc)、[`ui/gl/gl_switches.h`（main）](https://raw.githubusercontent.com/chromium/chromium/main/ui/gl/gl_switches.h)、[docs/gpu/swiftshader.md](https://raw.githubusercontent.com/chromium/chromium/main/docs/gpu/swiftshader.md)。
   **证据类型**：[一手源码]。**置信度**：高。
   **原文要点**：`// Allow usage of SwiftShader for WebGL` / `const char kEnableUnsafeSwiftShader[] = "enable-unsafe-swiftshader";`；`const char kDisableD3D11Warp[] = "disable-d3d11-warp";`（注释：「Explicitly disable D3D11 WARP fallback. Some test suites prefer falling back to swiftshader.」）；`kANGLEImplementationSwiftShaderForWebGLName[] = "swiftshader-webgl"`、`kANGLEImplementationD3D11WARPWebGLName[] = "d3d11-warp-webgl"`。文档给出的四条组合：`--use-gl=angle --use-angle=swiftshader`（当 GLES 驱动）、`--use-gl=angle --use-angle=swiftshader-webgl --enable-unsafe-swiftshader`（当 WebGL 回退）、`--use-vulkan=swiftshader`（需 build feature）。
   **推论（研究者推断，非来源陈述）**：`--disable-d3d11-warp` 的存在说明 **WARP 已是 Chromium 主干里 WebGL 的一等软件后端**，而不是实验性分支；因此 `detectSoftwareGl()` 未来要认的字符串很可能是 WARP / Basic Render Driver 而不是 SwiftShader。

4. **结论：WebView2 官方 flag 文档里没有 `enable-unsafe-swiftshader`，并且明确要求生产应用不要用这些 flag。**
   **来源**：[WebView2 browser flags（Microsoft Learn）](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/webview-features-flags)。
   **证据类型**：[官方文档]。**置信度**：高（该页全文检索 `swiftshader` 零命中）。
   **原文要点**：「The following WebView2 browser flags are available for use during development. **For production apps, do not use these flags.**」以及「If you set browser flags programmatically, be sure to remove the flags in code before shipping your app」；入口是 `CoreWebView2EnvironmentOptions.AdditionalBrowserArguments`。文档列出的 GPU 相关 flag 只有 `disable-gpu`（「Disables GPU hardware acceleration. If a software renderer isn't in place, the GPU process doesn't launch.」）、`ignore-gpu-blocklist`、`disable-gpu-driver-bug-workarounds`、`disable-background-timer-throttling`。
   **推论**：把 `--enable-unsafe-swiftshader` 塞进 `AdditionalBrowserArguments` 属于"发布前必须删除"的开发期 flag，**不能作为产品方案**；正确做法是"拿不到 WebGL2 就优雅降级"。

5. **结论：`failIfMajorPerformanceCaveat` 是官方给出的「性能会很差就别给上下文」开关，本项目没用它。**
   **来源**：[MDN `HTMLCanvasElement.getContext()`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLCanvasElement/getContext)。
   **证据类型**：[官方文档]。**置信度**：高。
   **原文要点**：`failIfMajorPerformanceCaveat` —「A boolean value that indicates if a context will be created if the system performance is low or if no hardware GPU is available.」
   **对照**：`web/src/radio/engine.ts::createRadioRenderer()` 先无条件 `getContext('webgl2', {...})`，成功后再用 `WEBGL_debug_renderer_info` 的字符串正则判断软光栅（`detectSoftwareGl()`）。

6. **结论：`WEBGL_debug_renderer_info` 可能因浏览器隐私设置而不可用，此时 `detectSoftwareGl()` 会静默返回 false。**
   **来源**：[MDN `WEBGL_debug_renderer_info`](https://developer.mozilla.org/en-US/docs/Web/API/WEBGL_debug_renderer_info)。
   **证据类型**：[官方文档]。**置信度**：高（MDN 原文）/ 中（WebView2 上的实际可用性）。
   **原文要点**：「Depending on the privacy settings of the browser, this extension might only be available to privileged contexts. Generally, the graphics driver information should only be used in edge cases to optimize your WebGL content or to debug GPU problems.」Firefox 在 `privacy.resistFingerprinting=true` 时禁用该扩展。
   **推论**：`softwareGl=false` **不等于**硬件加速可用。现有逻辑把 `softwareGl` 当作"唯一的低配信号"（`lowSpecStage()` = `max(step(uViewport.w, 0.74), step(0.5, uFluidA.w))`），一旦扩展不可用，低配判定就只剩 renderScale 一条腿。

### B. 渲染成本模型与官方建议

7. **结论：`getError()` / `getParameter()` 是官方点名的阻塞调用，生产代码应避免。**
   **来源**：[MDN「WebGL best practices」](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices)（小节 *Avoid blocking API calls in production*）。
   **证据类型**：[官方文档]。**置信度**：高。
   **原文要点**：「Certain WebGL entry points - including `getError` and `getParameter` - cause synchronous stalls on the calling thread… they can take even longer if they need to wait for all graphics work to be completed (with an effect similar to `glFinish()` in native OpenGL). In production code, avoid such entry points, especially on the browser main thread where they can cause the entire page to jank.」「`getError()`: causes a flush + round-trip to fetch errors from the GPU process.」
   **对照**：`engine.ts::renderFrame()` 结尾 `const err = gl.getError();`（**每帧一次**）；`getDebugSnapshot()` 又一次；`detectSoftwareGl()` 用 `getParameter`（一次性，可接受）。
   **同页另一条**：「Your application should run without generating any WebGL errors… The _only_ errors a well-formed page generates are `OUT_OF_MEMORY` and `CONTEXT_LOST_WEBGL`.」→ 常态下 `getError()` 恒为 `NO_ERROR`，即当前用法是"为恒零结果付出每帧一次同步往返"。

8. **结论：「缩小后备缓冲 + 放大」是官方推荐的降级手法，本项目的 `renderScale` 正是此法，方向正确。**
   **来源**：同上 MDN 页，小节 *Consider rendering to a smaller back buffer*。
   **证据类型**：[官方文档]。**置信度**：高。
   **原文要点**：「A common (and easy) way to trade off quality for speed is rendering into a smaller back buffer, and upscaling the result. Consider reducing canvas.width and height and keeping canvas.style.width and height at a constant size.」
   **对照**：`applyImmediateResize()` 用 `canvas.width = round(logicalWidth * dpr * renderScale)`，CSS 尺寸不变 → 完全符合。

9. **结论：`alpha:false` 被官方列为「可能很贵」，理由是 RGB 后备缓冲要在 RGBA 表面上模拟。**
   **来源**：同上 MDN 页，小节 *Avoid alpha:false, which can be expensive*。
   **证据类型**：[官方文档]。**置信度**：高（原文）/ 中（对具体机型的量化影响）。
   **原文要点**：「The RGB back buffer may have to be emulated on top of an RGBA surface… It has been found（crbug 1045643）that all of these techniques have approximately equal performance impact on affected platforms. Most applications, even those requiring alpha blending, can be structured to produce `1.0` for the alpha channel.」
   **对照**：`createRadioRenderer()` 用 `alpha: false`；而所有着色器输出都是 `fragColor = vec4(..., 1.0)`（`healing.ts` 的 `hzFinish` / `rainGlass.ts` 结尾 / `BACKDROP_FRAG_SHADER` 均写死 alpha=1）→ **完全可以在 `alpha:true` 下输出 1.0**，满足 MDN 给的例外条件。
   **注意**：`fallback2d.ts` 也用 `getContext('2d', { alpha: false })`，但 MDN 这条只覆盖 WebGL；Canvas2D 的 `alpha:false` 代价**待核实**。

10. **结论：`powerPreference:'high-performance'` 的官方语义是「优先渲染性能而非功耗」。**
    **来源**：[MDN `getContext()`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLCanvasElement/getContext)。
    **证据类型**：[官方文档]。**置信度**：高（语义）/ 建议为推断。
    **原文要点**：`"default"` —「Let the user agent decide which GPU configuration is most suitable. This is the default value.」；`"high-performance"` —「Prioritizes rendering performance over power consumption.」；`"low-power"` —「Prioritizes power saving over rendering performance.」
    **推论**：电台舞台是可连续运行数小时、且大部分时间处于「暂停慢呼吸 20fps」的背景性视觉，用 `high-performance` 在双显卡笔记本上可能把独显拉起来。**建议改 `'default'`，把降级交给调速器**（这条是推断，需在目标机型实测确认）。

11. **结论：视频帧上传会造成管线 flush；现有代码已用 `requestVideoFrameCallback` 只在有新帧时上传，做法正确。**
    **来源**：同上 MDN 页，小节 *texImage/texSubImage uploads (esp. videos) can cause pipeline flushes*。
    **证据类型**：[官方文档] + [一手源码]。**置信度**：高。
    **对照**：`engine.ts` 的 `startVideoRvfc()` / `renderFrame()` 里 `shouldUpload` 分支；软件光栅 + 视频加载期还有 `videoStarvationGuard`（`this.softwareGl && this.videoLoading` 时直接不取帧）。

12. **结论：「把工作放到顶点着色器」「合批 draw call」是官方推荐；36,864 点用单次 `drawArraysInstanced`、炉火 3,200 个用半分辨率 FBO，都已符合。**
    **来源**：同上 MDN 页，*Prefer doing work in the vertex shader* / *Batch draw calls*。
    **证据类型**：[官方文档] + [一手源码]。**置信度**：高。
    **对照**：`gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, Math.max(1, Math.floor(this.pointCount / stride)))`；`gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, this.hearthEmberCount)`；两者都明确注释「NO gl.POINTS」（规避点尺寸上限与方形点）。

13. **结论：官方建议「用 mipmap 的纹理在缩小时更快」，但本项目每帧对全分辨率 backdrop 做 `generateMipmap`。**
    **来源**：同上 MDN 页，*Use mipmaps for any texture you'll see in 3d*（「Mipmaps are cheap on memory (about 33% overhead for square textures) while providing often-large performance advantages…」）。
    **证据类型**：[官方文档] + [一手源码]。**置信度**：高（事实）/ 中（优化收益需实测）。
    **对照**：`renderFrame()` 的 Pass 1 结尾 `gl.generateMipmap(gl.TEXTURE_2D)`（backdrop 为 `RGBA8` + `LINEAR_MIPMAP_LINEAR`，尺寸 = 完整 backing）。`pure` / `fluid` 背景每帧都在变，所以 mipmap 每帧都要重建——这是**稳定且可优化**的固定成本（见规格 §3）。

### C. 许可

14. **结论：`rainGlass.ts` 已重写为自研实现，R03 的 P0 许可红灯在代码层面已解除。**
    **来源**：`web/src/radio/shaders/rainGlass.ts` 头部注释：「Pass 3: Rain on glass — Glow Reading's own bead + rivulet field. Technique (written for this project, no third-party shader code)」、`DESIGN.md` §1「雨窗为本项目自研的珠粒/细流场，不含第三方着色器代码」与 §6.2 同款表述。
    **证据类型**：[一手源码] + [官方文档]（项目自身规格）。**置信度**：高。
    **可审计性缺口（研究者推断）**：宏名 `HFS(a,b,t)` 与原作的 `hf*` 前缀同源；建议在文件头补一段「思路来源 / 与参考思路的差异」说明，便于未来法务或社区审计时解释「只参考思路、未复用代码」。

15. **结论：The Book of Shaders 仓库 master 的 LICENSE 是「All rights reserved」，明确禁止用于任何商业或非商业产品。**
    **来源**：[`patriciogonzalezvivo/thebookofshaders` master `LICENSE`（raw）](https://raw.githubusercontent.com/patriciogonzalezvivo/thebookofshaders/master/LICENSE)。
    **证据类型**：[一手源码]。**置信度**：高（文件原文）。
    **原文要点**：「Copyright (c) 2025 Patricio Gonzalez Vivo… All rights reserved. I am the sole copyright owner of this Work. You cannot host, display, distribute or share this Work in any form, including physical and digital. **You cannot use this Work in any commercial or non-commercial product, website or project.** You cannot sell this Work and you cannot mint an NFTs of it. I share this Work for educational purposes, and you can link to it, through an URL, proper attribution and unmodified screenshot, as part of your educational material.」
    **注意**：站点首页（thebookofshaders.com）页脚只写「Copyright (c) Patricio Gonzalez Vivo, 2015 - All rights reserved.」，**不含 CC 条款**；仓库 `LICENSE.md` 路径 404。因此「The Book of Shaders 是 CC BY-NC-SA」这一常见假设**在当前仓库状态下不成立**。
    **推论**：任何"照着 The Book of Shaders 写的" fbm / noise / shaping 代码都应重新自查来源；`common.ts` 的 `fbm3` / `valueNoise` / `hash12` 是自写的（读码可见，未见第三方标注），但**建议在文件头显式声明来源**。

16. **结论：`ashima/webgl-noise` 与 `stegu/webgl-noise` 均为 MIT，可安全复用（须保留版权声明）。**
    **来源**：[`ashima/webgl-noise` LICENSE](https://raw.githubusercontent.com/ashima/webgl-noise/master/LICENSE)（「Copyright (C) 2011 by Ashima Arts (Simplex noise) / Copyright (C) 2011-2016 by Stefan Gustavson (Classic noise and others)」，MIT 全文）。
    **证据类型**：[一手源码]。**置信度**：高。
    **说明**：`stegu/webgl-noise` 的 LICENSE 与 ashima 版**逐字相同**（同一次抓取返回同内容）——这是仓库间的常规共用许可文件，不影响"两者皆 MIT"的结论。

17. **结论：`three.js` 为 MIT（Copyright © 2010-2026 three.js authors），其 `examples/jsm/shaders/` 下的着色器可安全参考/复用。**
    **来源**：[`mrdoob/three.js` dev `LICENSE`](https://raw.githubusercontent.com/mrdoob/three.js/dev/LICENSE)。
    **证据类型**：[一手源码]。**置信度**：高。
    **注意**：MIT 覆盖仓库内容；`examples/` 里个别第三方素材有各自声明，**逐文件仍需核对**（本轮未逐个核对，待核实）。

18. **结论：`glsl-sandbox` 的 MIT 只覆盖平台代码，不等于站上着色器的许可。**
    **来源**：[`mrdoob/glsl-sandbox` LICENSE](https://raw.githubusercontent.com/mrdoob/glsl-sandbox/master/LICENSE)（「The MIT License / Copyright (c) 2011 Mr.doob」）。
    **证据类型**：[一手源码] + [推断]。**置信度**：中。
    **说明**：`glslsandbox.com` 本轮抓取失败（fetch failed），**站内着色器的默认许可条款 = 待核实**。不要因为"平台是 MIT"就假定用户提交的着色器也是 MIT。

19. **结论：Shadertoy 默认 CC BY-NC-SA 3.0 —— 本轮仍未能取得官方条款原文。**
    **来源**：[Shady Headstash「Shadertoy Legal」](https://www.headsta.sh/shadertoy-legal/)（二手镜像，逐条引用 Shadertoy Terms）；`https://www.shadertoy.com/terms` 本轮 403（Cloudflare 人机验证），`web.archive.org` 镜像为 JS 渲染无法提取。
    **证据类型**：[社区反馈]（二手）。**置信度**：条款存在=中；**官方原文=待核实**。
    **结论不变**：Shadertoy 着色器**一律不进入本仓库**（与 R03 一致）；本仓库也没有任何 Shadertoy 派生着色器了（见发现 14）。

20. **结论：Inigo Quilez 个人站文章页未找到许可声明。**
    **来源**：[iquilezles.org](https://iquilezles.org/)、[`articles/distfunctions/`](https://iquilezles.org/articles/distfunctions/)（全文检索 `license` 零命中）。
    **证据类型**：[一手源码]（页面本身）。**置信度**：低；**具体条款 = 待核实**。
    **建议**：IQ 的 SDF / 噪声技巧作为**思路**参考；任何代码片段进入仓库前需逐条确认其页面声明，或直接自写。

### D. 交互与无障碍

21. **结论：WCAG 2.2 SC 2.3.3（AAA）明确点名视差滚动，要求「由交互触发的运动动画可被关闭」。**
    **来源**：[Understanding SC 2.3.3: Animation from Interactions](https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html)。
    **证据类型**：[官方文档]。**置信度**：高。
    **原文要点**：「Motion animation triggered by interaction can be disabled, unless the animation is essential to the functionality or the information being conveyed.」「Another animation that is often non-essential is parallax scrolling.」「Choose any one of the following solutions. Avoid using unnecessary animation. Provide a control for users to turn off non-essential animations from user interaction. Take advantage of the reduce motion feature in the user agent or operating system.」充分技术：**C39**（CSS 媒体查询）、**SCR40**（在 JS 里用 `prefers-reduced-motion`）。
    **对照**：电台的**指针视差、点击涟漪、拖动擦拭**都属于"交互触发的运动动画"。现有实现是"reduced-motion ⇒ 整台停帧"（`getTimeScale()` 返回 0），**满足 SC 2.3.3**，但代价过大：把"擦拭雾气"这种**用户主动发起、且是功能本身**的动作也一并关掉了（SC 2.3.3 对 essential 有豁免）。这是本轮识别出的可改进点（见规格 §5）。

22. **结论：WCAG 2.2 SC 2.2.2 要求自动开始、超过 5 秒、与其他内容并行的运动内容提供暂停/停止/隐藏机制。**
    **来源**：[Understanding SC 2.2.2: Pause, Stop, Hide](https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html)。
    **证据类型**：[官方文档]。**置信度**：高。
    **原文要点**：「For any moving, blinking or scrolling information that (1) starts automatically, (2) lasts more than five seconds, and (3) is presented in parallel with other content, there is a mechanism for the user to pause, stop, or hide it or to control the frequency of the update…」；并建议「consider providing a _single_ mechanism to pause, stop, hide… that affects all these elements at the same time」。
    **对照**：电台舞台满足（显式静帧开关 + `Esc` + 纯享 + 隐藏/停放停帧）。**但**「单一机制」这条建议当前不满足：静帧、纯享、减少动态是三个不同入口（`DESIGN.md` §6.1/§6.2）。

23. **结论：`requestAnimationFrame` 的时间戳语义对「暂停慢呼吸」的积分方式有直接影响。**
    **来源**：[MDN `requestAnimationFrame()`](https://developer.mozilla.org/en-US/docs/Web/API/Window/requestAnimationFrame)。
    **证据类型**：[官方文档]。**置信度**：高。
    **原文要点**：回调收到的 `timestamp` 是**上一帧渲染结束**的时间；「When multiple callbacks queued by `requestAnimationFrame()` begin to fire in a single frame, each receives the same timestamp even though time has passed during the computation of every previous callback's workload.」；`document.timeline.currentTime` 与该时间戳对齐。
    **对照**：`engine.ts::onRaf` 在暂停分支「deliberately not touched `lastRafAt`」，让下一次真正渲染的帧积分整个间隔——与 MDN 语义一致，**实现正确**；但 `dt` 随后被 `Math.min(0.05, …)` 夹到 50ms，意味着暂停呼吸时如果实际间隔是 50ms 边界，时间推进会被**系统性低估**（见规格 §5 的建议值）。

---

## 可直接落地的规格

### 1. WebGL 可用性与软件光栅分级（替换 `createRadioRenderer` + `detectSoftwareGl`）

```ts
// web/src/radio/engine.ts —— 上下文创建与分级
const gl = canvas.getContext('webgl2', {
  alpha: true,                    // 全部着色器输出 alpha = 1.0（MDN「Avoid alpha:false」）
  antialias: false,
  depth: false,
  stencil: false,
  desynchronized: false,
  preserveDrawingBuffer: false,   // 诊断/截图时由 dev 开关打开，不要常开
  powerPreference: 'default',     // 治愈电台以小时计运行；降级交给调速器
  failIfMajorPerformanceCaveat: false, // 见下方决策表
});
```

**决策表：`failIfMajorPerformanceCaveat` 怎么设**

| 场景 | 建议 | 理由 |
|---|---|---|
| 默认（首帧） | `false` | 保留"能画就画"，软件光栅下由调速器 + `softwareGl` 降级 |
| 连续 3 次上下文丢失后 | 已有的 `switchToPermanentFallback2d()`（保持） | 60 秒内 3 次丢失即永久降级，逻辑正确 |
| 调速器已到 `renderScale = 0.50` 且 GPU 帧时间仍 > 33ms | 主动降级 Canvas2D（**新增**） | 软件光栅下继续跑只会发热，不会更好看 |

**渲染器识别（替换正则）**

```ts
// 现在：/swiftshader|llvmpipe|software|basic render/i
// 建议：
const SOFT_RE = /swiftshader|llvmpipe|softpipe|lavapipe|software|basic render|warp|microsoft basic/i;
```

并在 `getDebugSnapshot()` 里**新增**两个字段（只读诊断，不改协议）：
- `rendererString: string`（`UNMASKED_RENDERER_WEBGL` 原文，扩展不可用时写 `"unavailable"`）
- `gpuFrameMs: number`（见 §2）

**为什么必须提前做**：Chrome Platform Status 记录（milestone 139）表明 SwiftShader 自动回退将消失；WebView2 具体落地版本**待核实**，但 WARP 一旦上位，正则漏判会让 `lowSpecStage()` 恒为 0，场景走昂贵路径。

### 2. 调速器：把 CPU 提交时间换成 GPU 帧时间（P0）

现有问题：`stepPerformanceGovernor(frameCpuMs)` 量的是 `renderFrame()` 的 JS 耗时。GPU-bound 时它恒定很小（1–3ms），调速器永不降档。

建议实现（复用已有 `gpuFence`，不新增 GL 对象）：

```ts
// onRaf 中：markGpuFrame() 之后记录提交时刻；下一帧 gpuBusy() 首次返回 false 时结算
private fenceIssuedAt = 0;
private gpuFrameMsEwma = 16.0;

private gpuBusy(): boolean {
  if (!this.gpuFence) return false;
  const gl = this.gl;
  const status = gl.clientWaitSync(this.gpuFence, 0, 0);
  if (status === gl.TIMEOUT_EXPIRED) return true;
  gl.deleteSync(this.gpuFence);
  this.gpuFence = null;
  // 新增：结算 GPU 帧时间
  const ms = performance.now() - this.fenceIssuedAt;
  this.gpuFrameMsEwma = this.gpuFrameMsEwma * (1 - EWMA_ALPHA) + ms * EWMA_ALPHA;
  return false;
}
```

| 参数 | 现值 | 建议值 | 说明 |
|---|---|---|---|
| 调速器输入 | `frameCpuMs`（JS 提交耗时） | `gpuFrameMsEwma`（fence 信号延迟） | 后者才反映真实出帧成本 |
| 降档阈值 | `> 22.0 ms` | `> 24.0 ms`（≈丢 2 帧@60Hz） | 保留 22ms 也可，但必须换输入 |
| 升档阈值 | `frameCpuMs < 13.0` 连续 90 帧 | `gpuFrameMsEwma < 14.0` 连续 120 帧 | GPU 时间比 CPU 时间抖动大，升档更保守 |
| 紧急档 | `> 80ms` 或 `softwareGl` → 3 帧内降 2 档 | 保留 | |
| 阶梯 | `[1.0, 0.85, 0.72, 0.58, 0.50]` | 追加 `0.38` 一档 | 4K@dpr2 下的最后一档逃生口 |
| 兜底 | 无 | `renderScale ≤ 0.50` 且 `gpuFrameMsEwma > 33ms` 持续 60 帧 → `switchToPermanentFallback2d()` | 软件光栅下继续跑只会发热 |

**DPR 上限**：现为 `Math.max(1, Math.min(2, dpr))`。建议舞台专用上限 **1.5**（`dpr = min(dpr, 1.5)`），4K@200% 下 backing 从 3840×2160 降到 2880×1620，像素数 −44%。**这是本轮性价比最高的单点改动**（需在目标机型实测画质可接受度）。

### 3. 去掉每帧同步往返（P0）

| 位置 | 现状 | 建议 |
|---|---|---|
| `renderFrame()` 结尾 `gl.getError()` | 每帧一次 | 删除；改为**每 120 帧**采样一次，或仅在 `warmUp()` / 上下文恢复后采样 |
| `getDebugSnapshot()` 的 `gl.getError()` | 每次调用一次 | 仅当 `window.__GLOW_RADIO_DEBUG__` 打开时调用 |
| `generateMipmap(backdropTex)` | 每帧 | `pure` / `fluid` 背景每帧必做（内容在变），保留；**但可把 backdrop FBO 降到半分辨率**（fog / 光学卡片本来就是高 LOD 采样），全分辨率只留给最终 scene pass。预期把 Pass 1 + mipmap 成本降到 1/4 |
| `preserveDrawingBuffer` | `true` | `false`（截图/诊断走 dev 开关） |

### 4. 技法 + 成本 + 许可可选清单

成本等级（本项目架构下的实测口径）：
**S** = 单 pass 全屏片元，无额外 FBO（现有 8 个 healing 场景）
**A** = + 一个半分辨率辅助 pass（rain / snow 的 mask、ember 的粒子层）
**B** = + 一个全分辨率 FBO（点云 36,864 instanced quads + 合成）
**C** = 多 pass 迭代（stable fluids、反应扩散）
**D** = 光线步进 / 体积光真解（不建议）

| # | 技法 | 关键思路（自研口径） | 成本 | 许可建议 | reduced-motion 静帧成立？ |
|---|---|---|---|---|---|
| 1 | 雨窗玻璃 | 抖动网格水珠 + 两层滑落细流 + 高度场有限差分法线 + mip-LOD 雾 + 半分辨率 RG8 持久擦雾 mask | A | **已自研**（`rainGlass.ts`）；噪声用 `ashima/webgl-noise`（MIT） | ✅ 水珠静帧是完整画面 |
| 2 | 极光 | 4 条幕帘：fbm 扭曲下摆 + 向上指数衰减尾 + 竖向射线条纹（`valueNoise` 沿 x 高频） | S | 自研（已有 `aurora_veil`） | ✅ 幕帘形状静帧成立 |
| 3 | 萤火 / 尘埃 | 顶点着色器里算位置与闪烁，片元只画径向衰减（**官方建议把工作放顶点**） | B（点云）/ S（片元循环 48 个） | 自研（已有 `firefly_glade`、`dust_particles`） | ⚠️ 静帧会失去"闪"的语义，建议静帧时固定为 60% 亮度 |
| 4 | 水墨远山 | 4 层噪声山脊 + 逐层雾化（近层不透明度高） | S | 自研（已有 `ink_wash_hills`） | ✅ 静帧就是一幅画 |
| 5 | 落雪 | 深度分层 + 慢速下落 + 复用雨窗的持久 wipe mask（`usesMask: true`） | A | 自研（已有 `snowfall_hush`） | ✅ |
| 6 | 樱花 | 旋转花瓣四边形（顶点摆动）+ 沿程淡出 | S | 自研（已有 `sakura_drift`） | ✅ |
| 7 | 潮汐 / 焦散 | 多层相位推进的波线 + smoothstep 缓动（`tide_lull`）；焦散用 8 槽涟漪干涉（`moonlit_caustics`） | S | 自研（已有） | ✅ |
| 8 | 水母 | 半透明伞体 + 顶点摆动 + 触须正弦 | S | 自研（已有 `jellyfish_drift`） | ✅ |
| 9 | 星云 | 域扭曲 fbm（2 次 warp）+ 径向衰减 + 双色插值；`mid` 驱动亮度 | S | 自研；fbm 基础可用 `ashima/webgl-noise`（MIT） | ✅ 静帧成立 |
| 10 | 晨雾光束 / 丁达尔 | 6 条扇形光柱（线性渐变）+ 2 个柔光团；**不做真体积光** | S | 自研（已有 `mist_shafts`） | ✅ |
| 11 | 流体（stable fluids） | 速度场平流 + 压力求解，需要 ping-pong 浮点 FBO 与多次迭代 | **C** | 思路公开（Stam 1999），实现自写 | ❌ 静帧是"一坨糊" |
| 12 | 光线步进 | 距离场 + 数十步采样 | **D** | 思路自写；**不要碰 IQ / Shadertoy 代码** | ⚠️ 可静帧但成本不值 |
| 13 | 屏幕空间折射 | 对 backdrop 做偏移采样 + mip-LOD（现有 rain / 光学卡片已是此法） | A | 自研 | ✅ |
| 14 | 点云（36k） | `RGBA32F` 种子纹理 + `drawArraysInstanced(TRIANGLES, 0, 6, N)`，additive `blendFunc(ONE, ONE)`，**不用 `gl.POINTS`** | B | 自研（已有 11 个 preset） | ✅（preset 形变需 `uMorph=0`） |
| 15 | 音频可视化 | Rust 侧 FFT（`FFT_SIZE=1024`、`FFT_HOP=512`、24 带、45Hz–10kHz）→ 35 位遥测 → UBO `uBands[6]` | +0 | 自研；**不要在 Web 侧再建 `AnalyserNode`** | ✅（遥测置零即静帧） |

**干净室自研守则（可直接抄进 CONTRIBUTING）**
1. 只读**思路**（论文 / 博客 / 官方文档 / MIT 仓库），**不打开** NC-SA 源码页面。
2. 写实现前先在 issue / 注释里写下"我要实现的现象 + 我打算用的数学结构"，再写代码。
3. 命名与结构**不要**沿用参考作品的函数名 / 宏名（现有 `HFS` 宏建议改名，例如 `GS`）。
4. 文件头必须写一句来源声明，格式：`// 思路参考：<URL 或论文>；实现为本项目自写，未复用其代码。`
5. 只有 MIT / Apache-2.0 / BSD 仓库的代码可以整段复制，且必须保留版权头并进 `THIRD_PARTY_NOTICES.md`（**当前仓库根目录未见该文件，待核实**）。

### 5. 交互规格（指针 / 点击 / 擦拭 / 滚动 / reduced-motion）

| 交互 | 现状 | 建议规格 |
|---|---|---|
| 指针视差 | `uPointer` 只用于涟漪与擦雾 | 视差幅度 ≤ **4% 视口高**（`0.04`），`camera_motion` 缩放；指针静止 1.2s 后以 `exp(-dt*2.2)` 归中；**reduced-motion 下一律 0**（SC 2.3.3） |
| 点击涟漪 | `setPointer` 的 `justPressed` → `pushRipple(px, py, 0.90)` | 保持；上限 8 槽环形缓冲（现状）；单次涟漪寿命 **1.8s**，最小间隔 180ms（现状 0.18s）；**reduced-motion 下改为"静态亮斑"**：在点击点画一个不扩散的柔光，持续 1.2s 后淡出（满足 SC 2.3.3 的 essential 豁免，同时保留"我点到了"的反馈） |
| 拖动擦拭 | 胶囊笔刷 `brushR = 0.060 + speedBoost(≤0.022)`，愈合 6–14s | 保持；**reduced-motion 下允许擦拭**（这是用户主动发起的功能动作），但笔刷改为"直接到位、无拖尾动画"，愈合时间不变 |
| 滚动联动 | 无（电台不滚动） | 不做 |
| 暂停慢呼吸 | `timeScale × 0.45`，重绘间隔 ≥ 50ms | 保持；但 `dt` 夹到 50ms 会让 50ms 边界上的积分系统性偏低，建议把夹值提到 **0.1s**，或在暂停分支单独用 `now - lastAmbientFrameAt` 积分 |
| reduced-motion | `getTimeScale() → 0`，合成一帧后停 RAF | 保持整台停帧作为默认；**新增"轻动效"中间档**：允许擦拭 / 点击亮斑等用户主动动作，但禁止自走时间（`uTiming.x` 不推进） |
| 帧预算 | 无显式预算 | 舞台每帧 ≤ **2 次全屏 pass + 1 次半分辨率 pass**；`gpuFrameMsEwma ≤ 16.6ms` 为达标线 |

### 6. 八个新场景提案

配色一律走九套主题的 `accent`（HSL 饱和度 < 80%）与电台四灯色（`amber #D9944E` / `ember #E06D53` / `starry #5A96BD` / `rose #E5989B`），最终过 `limitSaturation(col, 0.76)`。

| # | 名字 | 意象 | 技法 | 成本 | 静帧成立 | 主题对应 |
|---|---|---|---|---|---|---|
| 1 | **叶影窗光 · Leaf Shadows** | 午后树影落在纸面上，极缓慢地摇 | 两层 `valueNoise` 阈值化 + 阈值随 `t*0.05` 漂移；无粒子、无 pass | S | ✅ 静帧即"一幅光斑画" | `forest` 晴空旧书房 / `totoro` 夏风樟树下 |
| 2 | **茶烟 · Tea Steam** | 杯口三缕上升的烟，缓慢散开 | 沿 y 的 fbm 位移 + 沿程指数衰减 + 三条相位错开；`breath` 驱动浓度 | S | ✅ 烟形静帧成立 | `paper` 素纸晨光 / `kiki` 海港烘焙屋 |
| 3 | **星云 · Nebula** | 一团缓慢翻卷的深空云 | 域扭曲 fbm（2 次 warp）+ 径向衰减 + 双色插值；`mid` 调亮度、`bass` 调尺度（≤12%） | S | ✅ | `prism` 月夜星砂 / `night` 静夜台灯 |
| 4 | **烛影屏风 · Candle Screen** | 屏风后一盏烛火，光从竖格间漏出 | 单个低频闪烁光晕（≤0.7Hz、幅度 ≤12%）+ 竖格遮罩（`fract`）+ 暖色散射 | S | ✅ 静帧是"亮着的一格" | `lantern` 雨夜灯笼巷 |
| 5 | **星轨 · Star Trails** | 长时间曝光的同心圆弧 | 极坐标 + 角度累积（`theta = seed + t*rate`）+ 弧长随亮度衰减；无纹理 | S | ✅ 图案本身即静帧 | `prism` / `night` |
| 6 | **檐滴 · Eaves Drip** | 屋檐稀疏滴水，落地一圈小水花 | 复用 rain 的 `wipe mask` G 通道思路：稀疏垂直滴落 + 落地涟漪；`onset` 触发落点 | A | ✅ 稀疏静态水珠成立 | `lantern` / `spirited` 浅海晚风号 |
| 7 | **风铃 · Wind Chime** | 几根垂线随风轻摆，音高变化时微微发亮 | 4–6 根竖直细线（`sdSegment`）+ 相位错开的摆动 + `bands[0..3]` 调对应线的亮度 | S | ✅ 静止垂线成立 | `howl` 山谷秘密花园 / `kiki` |
| 8 | **雾页 · Fogged Page** | 整页薄雾，读者用手擦出底图 | 复用现有半分辨率 RG8 持久 mask（`usesMask: true`），雾气 `fogBase` 拉满、愈合 10s；**本质是把雨窗的擦雾交互单独成一个场景** | A | ✅（雾在，擦拭仍可用） | `paper` / `forest` |

**共同约束**（写进每个新场景的着色器头）：① 不得积分 `dt`、不得用音频缩放相位（避免相位跳变产生"pop"）；② 场景光是主角，真实背景图要退让（`mediaStage()`）；③ 歌词卡片区 24px 羽化（`hzCard`）；④ 自发光乘 `uBreathDim.y` 与 `wcagGlobalMod`；⑤ 结尾 `hzFinish`（grain → 光学卡片 → 饱和度上限 → cleanToneMap）。

### 7. 现有场景成本 / 收益重排

现有 **23** 个 `RadioSceneKind`（任务描述里的「24」与代码不符，**以代码为准：23 个 + `auto`**）。

| 场景 | 通道 | 成本 | 收益 | 建议 |
|---|---|---|---|---|
| `rain_glass` | backdrop + mask(½) + glass | A | 最高（招牌 + 唯一可擦拭交互） | **保留为默认** |
| `hearth_ember` | backdrop + ember(½) + composite | A | 高（暖、有人味） | 保留 |
| `moonlit_caustics` | backdrop + caustics | S | 高（8 槽涟漪 + 呼吸灯联动） | 保留 |
| `aurora_veil` / `ink_wash_hills` / `mist_shafts` / `tide_lull` / `jellyfish_drift` / `sakura_drift` / `firefly_glade` | backdrop + scene | S | 中高，且**成本最低** | 保留；**并把其中 3 个加进 `SCENE_POOL`**（见差距表） |
| `snowfall_hush` | backdrop + mask(½) + scene | A | 中 | 保留 |
| `pure_glass` | backdrop + composite | S | 高（默认背景） | 保留 |
| `dust_particles` / `star_river` / `eclipse_halo` / `vinyl_orbit` / `tunnel_drum` / `planet` | backdrop + points(全) + composite | **B** | 中高（音频响应强） | 保留；但 `renderScale < 0.75` 时已 `stride=2`（6,144 点），可再降到 `stride=3` |
| `cover_mosaic` | 同上 + 位图采样 | B | 中（依赖背景图） | 保留，但**不推荐给自定义视频背景**（马赛克重建在视频上会闪） |
| `neon_drizzle` / `prism_flock` / `abyssal_bloom` / `sonic_topography` | 同上 | B | 中（配色偏离"低饱和治愈"） | **降级为"显式选择"**，不进 `auto` 池；`neon_drizzle` 的粉/青配色与 `DESIGN.md` 反 AI-slop 清单（禁霓虹）冲突，建议**改配色或移出** |
| `liquid_vinyl` | — | — | — | 已按 §6.2 不启用，保持 |

---

## 对微光阅读的建议

### P0 · 立刻做

1. **删掉 `renderFrame()` 结尾的每帧 `gl.getError()`**，改为每 120 帧采样或仅诊断开关下调用。落点：`web/src/radio/engine.ts`（`renderFrame()` 末尾 + `getDebugSnapshot()`）。依据：发现 7（MDN）。
2. **调速器改用 GPU 帧时间**（`fenceSync` 信号延迟），并追加 `0.38` 档与"0.50 档仍 >33ms → 降级 Canvas2D"兜底。落点：`engine.ts` 的 `gpuBusy()` / `stepPerformanceGovernor()` / `RENDER_SCALE_STEPS`。依据：发现 7、8 + 一手源码。
3. **扩展软件光栅识别**：正则补 `warp|microsoft basic|lavapipe|softpipe`；`getDebugSnapshot()` 增 `rendererString` 与 `gpuFrameMs`。落点：`engine.ts::detectSoftwareGl()`。依据：发现 1–3。
4. **补一条自动化回归：WebGL2 上下文创建失败必须走 Canvas2D 且不崩**。落点：`web/tests/radio-fallback.spec.ts`（现有文件）。依据：发现 1（Chromium 明确要求"handle WebGL context creation failure"）。

### P1 · 值得做

5. **上下文属性改造**：`alpha: true`（着色器已全部输出 1.0）、`preserveDrawingBuffer: false`、`powerPreference: 'default'`。落点：`engine.ts::createRadioRenderer()`。依据：发现 9、10。
6. **舞台 DPR 上限 1.5**。落点：`engine.ts::applyImmediateResize()` / `resize()`。依据：发现 8 + 一手源码（现为 `min(2, dpr)`）。
7. **backdrop FBO 降到半分辨率**（fog 与光学卡片本来就用高 LOD），把 `generateMipmap` 成本降到 1/4。落点：`engine.ts::rebuildFramebuffers()`。依据：发现 13。**需实测**：低 LOD 采样在半分辨率上是否出现块状。
8. **reduced-motion 拆出"轻动效"档**：允许擦拭与点击亮斑（用户主动动作），禁止自走时间。落点：`engine.ts::getTimeScale()` + `rainGlass.ts` / `moonlitCaustics.ts` 的 mask 与涟漪分支。依据：发现 21（SC 2.3.3 的 essential 豁免）。
9. **补 `THIRD_PARTY_NOTICES.md` 与着色器来源声明**：把 `ashima/webgl-noise`（MIT，若实际复用）与 three.js（MIT）登记进去；给 `common.ts` / `healing.ts` / `rainGlass.ts` 各加一句"实现为本项目自写"；把 `HFS` 宏改名。落点：仓库根 + `web/src/radio/shaders/*`。依据：发现 14–17。
10. **把 3 个 healing 场景加进 `SCENE_POOL`**（建议 `ink_wash_hills` / `aurora_veil` / `mist_shafts`），让 `auto` 也能抽到低成本的治愈场景。落点：`web/src/radio/fallback2d.ts` 的 `SCENE_POOL`，并**同步 `crates/desktop/src/radio.rs::station_default_scene()`**（该文件本轮未读，需先核对）。依据：一手源码 + 收益/成本重排。
11. **实现 §6 的 8 个新场景中的前 3 个**（叶影窗光 / 茶烟 / 烛影屏风）：都是 S 级、单 pass、静帧成立，能以最小成本把"界面更优雅"落到实处。落点：`web/src/radio/shaders/healing.ts` + `scenes.ts` 注册表 + `fallback2d.ts` 的 Canvas2D 等价实现。

### P2 · 观察

12. **跟踪 WARP 在 WebView2 的落地**：一旦 `UNMASKED_RENDERER_WEBGL` 出现 WARP / Basic Render Driver，需要实测其性能曲线（本轮的 GPU 帧时间度量正好能测）。依据：发现 2、3。
13. **跟踪 `WEBGL_debug_renderer_info` 的可用性变化**（隐私收紧方向）。若未来不可用，需引入不依赖渲染器字符串的降级判据（纯 GPU 帧时间 + 上下文丢失次数）。依据：发现 6。
14. **不要引入 stable fluids / 光线步进**（成本 C/D），除非有明确的"这是卖点"的决策。依据：§4 清单。
15. **不要在 Web 侧再建 `AnalyserNode`**：Rust 侧 FFT → 35 位遥测 → UBO 的链路已足够，且省主线程。依据：R03 发现 9（MDN `fftSize` 必须是 2 的幂）。

---

## 与现有实现的差距（对照 `DESIGN.md` 与代码路径）

| 差距 | 证据（路径） | 建议动作 |
|---|---|---|
| **每帧同步往返** | `web/src/radio/engine.ts::renderFrame()` 末尾 `const err = gl.getError();`；`getDebugSnapshot()` 再一次 | P0-1 |
| **调速器量错对象** | `engine.ts::stepPerformanceGovernor(frameCpuMs)`：`frameCpuMs = performance.now() - t0`（包住 `renderFrame` 的 JS 耗时） | P0-2：改用 fence 信号延迟 |
| **软件光栅识别不含 WARP** | `engine.ts::detectSoftwareGl()`：`/swiftshader\|llvmpipe\|software\|basic render/i` | P0-3：按 §1 正则扩展 |
| **未处理 WebGL 上下文创建失败以外的"降级到 Canvas2D"触发** | `switchToPermanentFallback2d()` 只在 60s 内 3 次上下文丢失时触发；调速器触底（0.50）后无兜底 | P0-2 兜底分支 |
| **`alpha:false` 与官方建议相悖** | `engine.ts::createRadioRenderer()`：`alpha: false`；而所有着色器输出 `fragColor = vec4(..., 1.0)` | P1-5 |
| **`preserveDrawingBuffer:true` 常开** | 同上 | P1-5（诊断开关） |
| **`powerPreference:'high-performance'`** | 同上 | P1-5 |
| **舞台 DPR 上限 2** | `applyImmediateResize()`：`Math.max(1, Math.min(2, dpr))` | P1-6 |
| **backdrop 每帧全分辨率 `generateMipmap`** | `renderFrame()` Pass 1 结尾；`rebuildFramebuffers()` 建 `RGBA8 + LINEAR_MIPMAP_LINEAR` 的全尺寸 backdrop | P1-7 |
| **`auto` 池只有 9 个场景，8 个 healing 场景不可达** | `fallback2d.ts::SCENE_POOL` = 9 项，不含任何 `HEALING_SCENE_KINDS`；也不含 `cover_mosaic` / `neon_drizzle` / `prism_flock` / `abyssal_bloom` / `sonic_topography` / `pure_glass` | P1-10 |
| **场景总数文档滞后** | `DESIGN.md` §6.2 仍写「共 15 场景加 `auto`」；`fallback2d.ts` 的 `RadioSceneKind` 实为 **23** 个 | 更新 §6.2 清单与验收用例（与 R03 结论一致，**本轮仍未修复**） |
| **Canvas2D 回退在暂停时与 WebGL2 不一致** | `DESIGN.md` §6.3「实现落差（如实记录）」：`fallback2d.ts::isPausedIdle()` 仍把暂停当完全静止 | 已在文档中如实记录；是否统一由主会话裁决 |
| **reduced-motion 把擦拭一并关掉** | `engine.ts::getTimeScale()` 返回 0 → 整台停帧；`setPointer` 的擦拭写入 mask 但无重绘 | P1-8（SC 2.3.3 essential 豁免） |
| **暂停呼吸的 `dt` 夹值与 50ms 间隔冲突** | `onRaf`：`dt = Math.min(0.05, …)`，而暂停间隔下限是 `AMBIENT_IDLE_MIN_INTERVAL_MS = 50` | §5：夹值提到 0.1s 或单独积分 |
| **无 `THIRD_PARTY_NOTICES.md`** | 仓库根 `LICENSE` 为 MIT；本轮仅读取了 `LICENSE`（未见 NOTICE 文件，**是否存在 = 待核实**） | P1-9 |
| **`HFS` 宏名与 Shadertoy 原作前缀同源** | `rainGlass.ts`：`#define HFS(a, b, t) smoothstep(a, b, t)` | P1-9：改名 + 补来源声明 |
| **`neon_drizzle` 配色与反 AI-slop 清单冲突** | `fallback2d.ts` 里 `neon_drizzle` 用 `255, 66, 161`（粉）/ `51, 224, 255`（青）；`DESIGN.md` §2.1 要求强调色 HSL 饱和度 < 80%，README 反 AI-slop 清单禁霓虹 | §7：改配色或移出可选池 |

---

## 矛盾与缺口

**矛盾**

1. **R03 的许可结论 vs 当前代码**：R03（2026-12-18）判定 `rainGlass.ts` 移植自 Heartfelt、构成 P0 阻塞；当前代码与 `DESIGN.md` 都已改为"自研、无第三方着色器代码"。二者不冲突（R03 描述的是当时的代码），但**审计链条缺一份"何时、由谁、依据什么重写"的记录**——建议在 `docs/` 补一条变更说明。
2. **「The Book of Shaders 是 CC BY-NC-SA」的常见假设 vs 仓库 LICENSE**：仓库 master 的 `LICENSE` 写 All rights reserved（Copyright 2025），首页页脚也只写 All rights reserved。**没有找到任何 CC 条款**。→ 团队内所有"参考 BoS"的说法都要重新核实。
3. **调速器的意图 vs 实际度量**：`RENDER_SCALE_STEPS` 与阈值（22ms/13ms）明显是为"帧时间"设计的，但喂进去的是 JS 提交耗时。
4. **`powerPreference:'high-performance'` vs 产品定位**：一个以"治愈、长时间陪伴"为卖点的电台舞台，把渲染性能置于功耗之上。
5. **任务描述的「现有 24 个场景」vs 代码 23 个**：`RadioSceneKind` 逐项数下来是 23。以代码为准。

**缺口 / 待核实**

- **WebView2 具体在哪个 Runtime 版本落地 SwiftShader 回退移除 / WARP 替换**（Chrome Platform Status 只给了 Chromium milestone 139 与 `accurate_as_of: 2025-07-09`；WebView2 Release Notes 页为 JS 渲染，本轮取不到正文）。
- **WARP 落地后 `UNMASKED_RENDERER_WEBGL` 的实际字符串**（`microsoft basic render driver`？`ANGLE (Microsoft, Microsoft Basic Render Driver ...)`？）。
- **Shadertoy 官方 terms 原文**（403 / Cloudflare；仅有 headsta.sh 二手镜像）。
- **`glslsandbox.com` 站内着色器的默认许可**（站点抓取失败）。
- **Inigo Quilez 站点文章的许可条款**（页面无 license 字样）。
- **`preserveDrawingBuffer:true` 的实际性能代价**（MDN best practices 未把它列为性能项；需实测）。
- **Canvas2D `getContext('2d', { alpha: false })` 的代价**（MDN 该条只覆盖 WebGL）。
- **`three.js` `examples/jsm/shaders/` 内个别文件的第三方声明**（本轮未逐个核对）。
- **仓库根是否存在 `THIRD_PARTY_NOTICES.md` / `NOTICE`**（本轮只读了 `LICENSE`）。
- **`crates/desktop/src/radio.rs::station_default_scene()` 是否与 `SCENE_POOL` 同步**（本轮未读该文件）。
- **本轮 `source_check` 因搜索配额（Exa 429）全程不可用，未做任何独立二次自动校验**；所有结论均为"读原文"级别，不等于第三方交叉验证。
- 8 个新场景提案的**成本等级是按本项目架构推算的**，未做原型实测。

---

## 来源清单

**保留 · 官方文档 / 标准**
- Chrome Platform Status API（`Remove SwiftShader fallback` + Windows WARP 记录）— https://chromestatus.com/api/v0/features?q=swiftshader — 本轮最重要的单一来源
- Chromium `docs/gpu/swiftshader.md`（main）— https://raw.githubusercontent.com/chromium/chromium/main/docs/gpu/swiftshader.md
- Chromium `ui/gl/gl_switches.cc` / `gl_switches.h`（main）— https://raw.githubusercontent.com/chromium/chromium/main/ui/gl/gl_switches.cc · https://raw.githubusercontent.com/chromium/chromium/main/ui/gl/gl_switches.h
- WebView2 browser flags（Microsoft Learn）— https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/webview-features-flags
- MDN WebGL best practices — https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices
- MDN `HTMLCanvasElement.getContext()` — https://developer.mozilla.org/en-US/docs/Web/API/HTMLCanvasElement/getContext
- MDN `WEBGL_debug_renderer_info` — https://developer.mozilla.org/en-US/docs/Web/API/WEBGL_debug_renderer_info
- MDN `WebGL2RenderingContext.fenceSync()` / `clientWaitSync()` — https://developer.mozilla.org/en-US/docs/Web/API/WebGL2RenderingContext/fenceSync · https://developer.mozilla.org/en-US/docs/Web/API/WebGL2RenderingContext/clientWaitSync
- MDN `Window.requestAnimationFrame()` — https://developer.mozilla.org/en-US/docs/Web/API/Window/requestAnimationFrame
- MDN `webglcontextlost` event — https://developer.mozilla.org/en-US/docs/Web/API/HTMLCanvasElement/webglcontextlost_event
- W3C WAI · Understanding SC 2.3.3 Animation from Interactions — https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html
- W3C WAI · Understanding SC 2.2.2 Pause, Stop, Hide — https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html
- W3C WAI · Understanding SC 2.3.1 Three Flashes or Below Threshold — https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html

**保留 · 一手源码 / 许可原文**
- `patriciogonzalezvivo/thebookofshaders` LICENSE（master）— https://raw.githubusercontent.com/patriciogonzalezvivo/thebookofshaders/master/LICENSE
- `ashima/webgl-noise` LICENSE — https://raw.githubusercontent.com/ashima/webgl-noise/master/LICENSE
- `stegu/webgl-noise` LICENSE — https://raw.githubusercontent.com/stegu/webgl-noise/master/LICENSE
- `mrdoob/three.js` LICENSE（dev）— https://raw.githubusercontent.com/mrdoob/three.js/dev/LICENSE
- `mrdoob/glsl-sandbox` LICENSE — https://raw.githubusercontent.com/mrdoob/glsl-sandbox/master/LICENSE
- The Book of Shaders 首页（页脚许可表述）— https://thebookofshaders.com/
- iquilezles.org 首页 / `articles/distfunctions/` — https://iquilezles.org/ · https://iquilezles.org/articles/distfunctions/
- 项目自身：`web/src/radio/engine.ts`、`web/src/radio/scenes.ts`、`web/src/radio/fallback2d.ts`、`web/src/radio/shaders/{common,rainGlass,healing}.ts`、`DESIGN.md` §1/§2.1/§6.1–§6.4、`LICENSE`

**保留 · 二手 / 社区（仅作背景，不作唯一依据）**
- Shady Headstash「Shadertoy Legal」— https://www.headsta.sh/shadertoy-legal/ — Shadertoy 条款的逐条引用（官方页 403）

**弃用 / 未采用**
- `https://www.shadertoy.com/terms`（403 / Cloudflare 人机验证）、`r.jina.ai` 代理（同 403）、`web.archive.org` 镜像（JS 渲染）— 官方条款原文未取得。
- `https://www.khronos.org/webgl/wiki/HandlingContextLost`（403）— 上下文丢失处理改引 MDN `webglcontextlost`。
- `https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/Best_practices`（404，已改用 `WebGL_best_practices`）、`.../EXT_disjoint_timer_query_webgl2`（404）。
- `https://learn.microsoft.com/.../concepts/performance-best-practices` 与 `/concepts/best-practices`（均 404）、`/how-to/set-browser-options`（404）— WebView2 性能/flag 文档改用 `concepts/webview-features-flags`。
- `https://developer.chrome.com/blog/timer-throttling-in-chrome-88`（重定向到无关 Terminology 页）。
- `https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/`（JS 渲染，无正文）。
- DuckDuckGo / Mojeek / Bing / grep.app（验证码 / 403 / 地域化结果 / Vercel checkpoint）— 未产出任何来源。
- Exa `web_search`（全程 429）— 本轮无搜索结果可用。
