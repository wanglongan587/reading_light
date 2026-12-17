# 电台治愈动效 + 界面改造（2026-12-17）

## 一句话

电台的动效被性能优化改平了；这一轮把「效果是主角」还回来，并新增 8 个 WebGL 治愈窗景。

## 1. 之前为什么变平庸

`24d21f5` 引入的 **media-first 教条**：只要电台封面图在后面，雨滴数量 ×0.40、雾气 ×0.30、水滴浮雕 ×0.45，
余烬只剩 30%，长虹玻璃 ×0.07，点云只留 24%。电台永远有封面图，所以实际观感就是「一张照片 + 几个小点」。
再叠加「暂停即冻结」的零空闲策略，暂停时整扇窗变成一张静帧。

对比证据：`web/shots/now-before/*.png`（改造前）与 `web/shots/final/*.png`（改造后）。

## 2. 现在

| 方面 | 行为 |
| --- | --- |
| 舞台 | 封面图让位：变暗（0.58）、轻微去饱和、按「雾气」滑杆柔化；效果全强度渲染 |
| 雨窗 | 恢复完整雨滴场、雾气与水痕折射 |
| 余烬 / 焦散 / 点云 | 余烬保留 78% 粒子与炉火暖光；长虹玻璃恢复到 55%；点云保留 72% |
| 暂停 | 窗继续呼吸：时间流速 45%，约 20 fps 重绘；音频驱动关闭、视频背景保持暂停 |
| 静帧护眼 / 减少动态 / 停放 / 页面隐藏 | 仍然完全停止 |
| GPU 背压 | 每帧 `fenceSync`，上一帧没画完就不再排队 |

## 3. 新增的 8 个治愈窗景

`aurora_veil` 极光帷幕 · `firefly_glade` 萤火林间 · `mist_shafts` 晨雾光束 · `snowfall_hush` 落雪无声 ·
`sakura_drift` 樱落 · `ink_wash_hills` 水墨远山 · `tide_lull` 潮汐 · `jellyfish_drift` 深海水母

实现约束（全部满足）：

- 每个场景 = **一个全屏片元程序**，画在带 mip 的背景纹理上；不新增纹理、不新增 FBO、不新增 UBO 字段
  （`snowfall_hush` 复用雨窗的 RG8 擦除遮罩，所以手指可以擦掉窗角的霜）。
- 软件光栅器走廉价分支（`lowSpecStage()` = `uFluidA.w` 或 `renderScale < 0.75`）。
- 歌词卡片周围 24 px 羽化（`hzCard`），光效永不压字。
- 不对 `dt` 积分、不用音频缩放相位（相位跳变 = 闪烁）；减少动态时是一张完整的静帧。
- 结尾统一：颗粒 → 光学玻璃卡片 → 饱和度上限 → `cleanToneMap`（永不纯黑）。
- Canvas2D 回退里每个场景都有对应画法（`drawHealingScene`）。

## 4. 界面

- 电台控制台：场景列表分成「治愈窗景 / 粒子与光」两组，列表自身滚动，滑杆始终可达（24 个预设）。
- 阅读页：纸张边缘新增缓慢流动的窗光 `#ambient-light`，阅读栏不受影响，减少动态时关闭。

## 5. 注册点（新增场景必须同步的 5 处）

1. `web/src/radio/fallback2d.ts`：`RadioSceneKind` + `resolveRadioScene` + `HEALING_SCENE_KINDS` + Canvas2D 画法
2. `crates/core/src/model.rs`：`valid_radio_scene`（漏了会被 Rust 端静默改回默认场景）
3. `web/src/radio/scenes.ts`：场景注册表（片元着色器 + uniform + 是否用遮罩）
4. `web/src/radio/index.html` + `web/src/shared/i18n.ts` + `web/src/radio/ui.ts`：卡片、中英文文案、标签
5. `web/tests/radio.spec.ts` / `radio-fallback.spec.ts`：场景清单断言

## 6. 验证

```bash
cd web && npm run build && npx playwright test        # 44 passed（WebGL2 + Canvas2D + 阅读器）
cargo fmt --all -- --check                            # clean
cargo clippy --workspace --all-targets --locked -- -D warnings   # clean
cargo test -p glow-core --all-features --locked       # 98 passed
cargo test -p glow-reading --features ui-test --locked # 108 passed
cargo test -p glow-e2e --locked                        # ok
cargo build -p glow-reading --locked                   # ok
```

视觉取证（开发工具）：

```bash
cd web
node tools/probe-many.mjs shots/final <scene,scene,...> station 4000   # WebGL2 截图 + 调试快照
PROBE_FALLBACK=1 node tools/probe-many.mjs shots/fallback <scene,...> # Canvas2D 回退截图
node tools/shot-popover.mjs shots/popover.png                          # 控制台场景列表
```

设计规格（8 个场景的着色方案、代价模型、陷阱）见 `docs/revamp/wave1/02-healing-effects.md`。
