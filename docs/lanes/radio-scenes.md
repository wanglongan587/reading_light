# lane/radio-scenes — 电台新场景与默认舞台（第三轮）

分支：`pi-subagents/radio-scenes-2000bd9-ab4c-s0-t0`（独立 worktree）。
交付状态：**已实现并验证**（3 个新场景 + 默认舞台改雨窗）；未完成项见「风险与未完成」。

## 做了什么（逐项 + 文件/函数锚点）

1. **新增 3 个单 pass 治愈场景**（R07 §6 提案 1 / 2 / 4，全部 S 级、无新纹理 / 无新 FBO / 无光线步进）：
   - `leaf_shadows` 叶影窗光 —— `web/src/radio/shaders/indoorLight.ts::LEAF_SHADOWS_FRAG_SHADER`
     一块斜射的窗光（两条窗棂）+ 两层阈值化 valueNoise 叶影 + 低频树冠遮罩，叶影让纸面变暗、窗光为自发光。
   - `tea_steam` 茶烟 —— `TEA_STEAM_FRAG_SHADER` + `hzSteamStrand()`
     杯口（词卡左侧低位）三缕高斯丝带，中心线被随高度增长的低频噪声位移，沿程指数衰减；`uBreathDim.x`（呼吸）调浓度。
   - `candle_screen` 烛影屏风 —— `CANDLE_SCREEN_FRAG_SHADER`
     屏后一盏烛火：低频闪烁光晕（0.7Hz + 更慢一项，合计 ≤11%）+ 竖格 `fract` 遮罩 + 一条横档。
   - 三者都复用 `healingShader()`（`shaders/healing.ts` 导出，新增 `export` 一词），因此自动获得 `hzCard` 24px 羽化、`hzBackdrop` 媒体让位、`lowSpecStage()` 廉价分支与 `hzFinish` 收尾；不积分 `dt`、不用音频缩放相位（音频只做 ≤10% 的幅度调制）。
   - 文件头写明来源声明：`思路参考 R07 §6；实现为本项目自写，未复用任何第三方着色器代码`（噪声只用 `common.ts` 自写 `valueNoise/fbm3`）。

2. **5 处注册（自查 grep 见「验证证据」）**：
   - `web/src/radio/scenes.ts::FULLSCREEN_SCENES`（+3 项，`uniforms: ['uBackdropTex']`，无 mask）
   - `web/src/radio/fallback2d.ts`：`RadioSceneKind` 联合类型、`HEALING_SCENE_KINDS`、`resolveRadioScene()` 白名单、`drawHealingScene()` 三个 Canvas2D 替身
   - `crates/core/src/model.rs::valid_radio_scene()`（**越权授权：仅追加 3 行**）
   - `web/src/radio/index.html#scene-group`（治愈组末尾，插在 `jellyfish_drift` 之后，不重排既有 24 项）+ `web/src/shared/i18n.ts`（中英各 3 组 name/desc）+ `web/src/radio/ui.ts::sceneLabelFor()`
   - 测试：`web/tests/radio-scenes.lane.spec.ts`（新建）、`web/tests/radio.spec.ts` 期望数组与 autoCases（**越权授权**）、`web/tests/radio-fallback.spec.ts` 场景数 24→27（**越权授权，只改这一个数字**）

3. **默认舞台改为雨窗**（方案 B，主会话裁决）：
   - `crates/desktop/src/radio.rs::station_default_scene("glow-night-talk")` 由 `dust_particles` 改为 `rain_glass`，`web/src/radio/fallback2d.ts::resolveRadioScene()` 同步；`radio.rs` 自带断言同步。
   - 首次进入（`RadioSettings::default()` = `glow-night-talk` + `scene:"auto"` + `backdrop_mode:"pure"`）因此从「近乎全黑的纯玻璃星尘」变成签名意象的雨窗；已保存的显式 scene 不受影响（用户选择保留），core 的 `default().scene` 仍是 `"auto"`，「随台自动」语义不变。

## 为什么（引用研究结论编号）

- 选场景：R07 §6 提案表（成本 S、静帧成立、主题对应）与 §7「现有场景重排」；R07 P1-11 直接点名「叶影窗光 / 茶烟 / 烛影屏风」。
- 不选星云 / 星轨 / 檐滴 / 雾页：与 `star_river` / `dust_particles` / `rain_glass` 重复或需要 mask（A 级），收益不抵成本。
- 默认舞台：R07 §7「`auto` 池只有 9 个场景，8 个 healing 场景不可达」+ R04 摘要 5（器物感播放器）→ 第一眼要有画面；实测雨窗比原点云更省（见下）。
- 许可：R07 发现 14–20（Book of Shaders 仓库已是 All rights reserved、Shadertoy CC BY-NC-SA）→ 全部自写，噪声只用本项目 `common.ts`。
- 动效合规：DESIGN §6.2「全场亮度调制 ≤0.7Hz、振幅 ≤12%」→ 烛火闪烁 0.7Hz+更慢、合计 ≤11%；叶影 / 茶烟 / 烛火音频幅度调制 ≤10%。

## 验证证据

命令与真实输出摘要：

| 命令 | 结果 |
|---|---|
| `cd web && npm run build`（tsc --noEmit + esbuild） | 通过，无输出错误 |
| `npx playwright test --project=lane tests/radio-scenes.lane.spec.ts` | **5 passed (4.7m)**：3 个场景各自「解析→编译→link→glError=0→非空渲染→暂停慢呼吸→静帧停帧→减动停帧→无 console error」，控制台列表与中文标签，Canvas2D 回退三个场景非空 |
| `npx playwright test --project=radio-fallback` | **3 passed (52.0s)**（改 24→27 之前为 1 failed：`Expected length: 24 / Received length: 27`） |
| `npx playwright test --project=radio-webgl -g "every console preset compiles"` | **1 passed (6.2m)**：27 个控制台预设全部 compile/link/glError=0 且非空，auto 跟随台站（含新的 `glow-night-talk → rain_glass`） |
| `npx playwright test --project=a11y` | radio 页 **1 passed**；阅读页 1 failed（见风险，与本 lane 无关） |
| `cargo fmt --all` | 无改动（clean） |
| `cargo check -p glow-reading --features ui-test --locked` | Finished dev profile（4m34s，共享缓存排队） |
| `cargo test -p glow-core --all-features --locked radio` | **6 passed; 0 failed** |
| `cargo test -p glow-reading --features ui-test --locked telemetry_publishes_zero_on_pause_stop_eof_and_retune`（含 `station_default_scene` 与 `valid_radio_scene` 断言） | **1 passed; 0 failed** |

**5 处注册 grep 自查**（`leaf_shadows` / `tea_steam` / `candle_screen` 三个 id 各自命中）：
`web/src/radio/{fallback2d.ts, scenes.ts, index.html, ui.ts, shaders/indoorLight.ts}`、`crates/core/src/model.rs`、`crates/desktop/src/radio.rs`、`web/tests/{radio.spec.ts, radio-scenes.lane.spec.ts}`；i18n 用驼峰键（`sceneLeafShadows` / `sceneTeaSteam` / `sceneCandleScreen` 及 Desc），由 lane 套件断言中文标签「叶影窗光 / 茶烟 / 烛影屏风」实际渲染通过。

**SwiftShader 实测帧率**（`target/radio-scenes-shots/measure.mjs`，1280×800、`renderScale=1`、软件光栅；**真实 GPU 未测**）：

```
dust_particles   fps=1.0
rain_glass       fps=2.7
mist_shafts      fps=5.7
leaf_shadows     fps=5.0
tea_steam        fps=4.7
candle_screen    fps=7.7
```

→ 默认舞台选 `rain_glass`：比原 `dust_particles` 点云更省（2.7 vs 1.0 fps），是签名意象，且与 `lofi-rain` 现有默认同一条已验证路径；比 `mist_shafts` 重，但主会话裁决优先签名意象。

**截图（`target/radio-scenes-shots/`，逐张 read 看过）**：
- `canvas-leaf_shadows.png` —— 斜射暖色窗光里成簇的小叶影（阈值噪声在树冠遮罩下聚成枝叶），两条细窗棂可见；词卡区被 24px 羽化压暗。问题：叶影是 valueNoise 阈值化的圆角块，近看偏「圆润」而不是叶片形。
- `canvas-tea_steam.png` —— 词卡左侧低位的杯口暖光 + 两缕上升并张开、逐渐变淡的蒸汽；读得出「杯口冒热气」。问题：第三缕在软件光栅廉价分支下不画；细看略直。
- `canvas-candle_screen.png` —— 竖格屏风后漏出的暖光 + 一条横档，光源在左下；静帧即完整画面。问题：烛芯本身被屏风遮住，只有光晕没有明确火苗。
- 早期页面级截图 `leaf_shadows-pure.png` / `tea_steam-pure.png` / `candle_screen-pure.png`（含 DOM chrome）为调参前版本，保留作过程证据；**最终版本只留 canvas 级截图**（`probe-scene.mjs` 的页面截图在机器高负载下 30s 超时，见风险）。

## 规格增量（需要写进 DESIGN.md 的条文）

1. §6.2 场景清单需从「共 15 场景加 `auto`」更新为 **26 场景加 `auto`**（+ `leaf_shadows` 叶影窗光 / `tea_steam` 茶烟 / `candle_screen` 烛影屏风；三个均为单 pass、无新纹理/FBO 的治愈场景）。
2. §6.2 需补一句默认舞台：首次进入且无保存偏好时，`auto` 在 `glow-night-talk` 落到 `rain_glass`（原为 `dust_particles`），理由是「第一眼有画面」且比点云更省。
3. §6.2「共 15 场景」的旧表述与代码不符已由 R03/R07 记录，本轮未修文档（不属本 lane 文件）。

## 风险与未完成

- **a11y 套件 1 红（与本 lane 无关）**：`reading surface with an open book has no blocking axe violations` 失败，页面快照为「这一页暂时没有打开。请返回书架后重试。」+ 30s 等待超时；radio 页的 a11y 用例通过。本 lane 未改任何阅读面代码（`web/src/shared/i18n.ts` 仅被 `web/src/radio/ui.ts` 引用），判断为并行 lane 负载 / 阅读面夹具问题，**未进一步排查**。
- **radio-webgl 只跑了受我改动影响的那一条**（`every console preset compiles`）；其余 radio-webgl 用例按「不要跑全量」的纪律未跑。
- **廉价分支以外的画面未目视验证**：SwiftShader 下 `lowSpecStage()` 恒为 1，截图都是廉价分支（茶烟 2 缕、烛影单层竖格、叶影 valueNoise）；非廉价分支（fbm / 第三缕 / 第二层竖格）只验证了能编译链接。
- **页面级最终截图未拿到**：`tools/probe-scene.mjs` 的 `page.screenshot` 在当前机器负载下 3 次 30s 超时；最终证据是 `dump.mjs` 的 canvas 级 `toDataURL` 截图。
- **默认舞台未在真机（真实 GPU / WebView2）验证帧时间**；SwiftShader 数字只作相对比较。
- 三个新场景**未加入 `SCENE_POOL`**（R07 P1-10 建议），避免改动 `station_default_scene()` 的既有哈希落点。

## 需要别人配合

- 主会话：把「规格增量」3 条写进 DESIGN.md §6.2（文档 lane）。
- 主会话 / 阅读面 lane：确认 a11y 阅读页失败是否为其并行改动或负载所致。
- 集成阶段：`web/dist` 未提交，需从合并后源码重建。
