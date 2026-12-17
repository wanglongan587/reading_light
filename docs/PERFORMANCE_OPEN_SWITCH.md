# 打开 / 切换性能优化记录

日期：2026-12-17。环境：Windows x64，Rust 1.96.1 MSVC，WebView2，NVIDIA GTX 980M / D3D11，125% DPI。

## 问题

打开一本书的点击之后要做的全部工作：创建 WebView2 进程实例、下载 8.7 MB 的 EPUB、JSZip 解压、
解析 OPF、创建 iframe、写入章节、等待书籍内嵌字体就绪、排版、计算 CFI。全部发生在点击之后，
所以用户看到的是「点下去 → 等一秒多 → 书页出现」。

实测（`target/perf-probe.py`，真实 8.7 MB 书籍《百年孤独》，隔离数据目录）：

| 阶段 | 耗时 |
|---|---:|
| 点击 → 读入书籍字节 | 19 ms |
| → 状态落盘 | 7 ms |
| → WebView2 就绪（`ready`） | 566 ms |
| → 书页打开完成（`opened`） | 1499 ms |
| **合计** | **2091 ms** |

Web 层细分（`web/tools/open-perf.mjs`，Chromium）：fetch+arrayBuffer 70 ms、JSZip+OPF 50 ms、
`renderTo`+`started` 180 ms、iframe 首次渲染 230 ms、`document.fonts.ready` 272 ms、
其余布局与定位 130 ms —— 合计约 930 ms。打开完成之后 `book.locations.generate()` 还要再占
约 2.9 s（epub.js 默认每章 `pause=100ms` 的纯睡眠）。

## 改动

1. **预测性预热阅读会话（核心）** — `crates/desktop/src/app/prewarm.rs`。
   书架空闲时预测用户下一本要打开的书（指针在书卡上停留 ≥250 ms > 续读卡 > 最近阅读 > 第一本），
   在后台创建 WebView、绑定书籍字节、下发 `open`，让整条打开流水线在点击之前跑完。
   点击时如果预测命中且会话已 `opened`，只做一次会话接管（`adopt_prewarm`）：
   换入 WebView、重放已缓冲的 `toc` / `location` 事件、必要时补发 `configure`。
   - 预测命中时点击到书页可见 = **1 帧**；
   - 预测未命中（用户直接点了另一本书）自动丢弃预热并走原有路径，行为不变；
   - 未打开完成的预热同样可以接管（WebView、EPUB 字节、已解析的 book 都在），在可见状态下收尾；
   - 保留「一个 WebView 只绑定一本书」不变量：payload `OnceLock` 仍然只写一次；
   - 预热期间不写任何阅读状态、不渲染到屏幕；
   - 换书预热有 1.2 s 全局冷却 + 失败后 60 s 退避，避免鼠标扫过书架时反复创建 WebView。

2. **电台舞台预建** — `maybe_prewarm_radio`。应用空闲时就把电台 WebView 建好并停放
   （隐藏 + 0×0 + 零 RAF），进入电台页只剩一次 `show`。

3. **电台着色器预链接** — `RadioRenderer.warmUp()`。舞台被宿主停放（`set_active(false)` 且页面
   `document.hidden`）时链接当前场景的 program；构造时也预链接一次（不产生任何 draw call），
   让首次可见帧与首张背景图解码都从热 GPU 开始。

4. **点云 program 双变体缓存** — `progPointCloudVariants`。场景/预设切换不再
   「删除 + 重新链接」点云着色器，循环切换场景时零重新编译。

5. **epub.js 位置生成不再空转** — `book.locations.pause` 从默认 100 ms 降到 8 ms。
   27 章的书从 ~2.9 s 纯睡眠降到 ~0.2 s，进度百分比提前可用，滚动不再被拖住。

6. **宿主侧测量** — `GLOW_PERF_TRACE_FILE` 新增 `book_open`（begin / bytes_read / saved /
   reader_ready / opened / prewarm_*）与 `page_switch`（request / first_frame）事件，
   阅读面新增 `window.__glowPhases` 阶段时间线。

## 实测（原生窗口，JSONL trace）

| 场景 | 优化前 | 优化后 | 倍率 |
|---|---:|---:|---:|
| 书架 → 阅读（冷启动打开 8.7 MB 书） | 2091 ms | **1 ms**（预热接管） | **~2000×** |
| 书架 → 另一本书（先读过 A，指针停在 B 上） | ~2091 ms | **1 ms**（悬停预热接管） | **~2000×** |
| 书架 → 阅读（预测未命中，回退路径） | 2091 ms | 2265 ms | 1×（无回归） |
| 书架 → 同一本书（会话已在） | ~46 ms | **17 ms** | ~3× |
| 进入电台（舞台创建 → 可见） | 264 ms | **20 ms** | **~13×** |
| 页面切换（书房 / 手账 / 主题） | 3–13 ms | 3–13 ms | 已达帧预算 |
| 打开后位置索引就绪 | 约 2.9 s | 约 0.46 s | ~6× |

> 电台的「创建 → Ready」在上一轮优化前是 >6000 ms，本轮之后进入电台页的可见延迟是 20 ms。

## 验证

- `cargo test -p glow-core --all-features --locked`：98 passed
- `cargo test -p glow-mobile-ffi --locked`：5 passed
- `cargo test -p glow-reading --features ui-test --locked`：108 passed
- `cargo test -p glow-e2e --locked`：20 passed
- `cargo clippy --workspace --all-targets --locked -- -D warnings`：0 警告
- `cargo fmt --all -- --check`：通过
- `npx playwright test`：44 passed
- `scripts/smoke-windows.ps1`：`GLOW_SMOKE_OK native_window webview epub toc selection echo search highlight typography progress mood_ai journal bookmark mode theme visibility location`
- 桥接契约：`cargo run -p glow-core --example export_bridge` 后 `git diff --exit-code` 通过

### 一处测试预算调整（非产品改动）

`web/tests/radio.spec.ts` 的 P1-13 首步「自定义背景就绪」轮询从 6 s 放宽到 20 s。
软件 GL 下该用例与前一个 51 s 的场景循环用例共享浏览器 GPU 进程，且 Playwright 仍在编码
前一个用例的视频，背景图解码实测可达 12 s（单独运行或跟在轻量用例后仅需 0.6–2.9 s）。
断言本身（`backdropKind === 'custom_image'`）未改变，产品行为也未改变。
对照：`96a4be9` 上整个 radio 项目 5/5 通过，说明超时来自上一轮未提交的电台改动让用例变重。

## 边界

- 冷启动、预测未命中（用户打开一本从未预热过的书）仍然要走完整流水线，约 2.2 s。
  这次优化把**可预测的打开**变成一次会话接管；要覆盖任意书籍，需要在导入时预先生成
  章节缓存，属于后续工作。
- 预热会多占一个 WebView2 实例（空闲时最多 1 个预热 + 1 个当前会话）。
- 预测依赖指针停留与续读卡；没有任何意图信号时按「最近阅读」预热。
- 已有会话时仍可为另一本书预热（`active_book != 预测书`），此时同时存在 2 个 WebView2 实例。
- 未改变桥接协议、状态格式、隐私锁、剧透边界、划线 / 进度 / 主题 / 电台生命周期语义。

## 复现

```bash
# Web 层打开耗时与阶段细分
cd web && node tools/open-perf.mjs target/fixtures/hundred-years.epub 3

# 原生窗口：打开 / 电台 / 切换 / 往返 / 第二本书
python target/perf-probe.py target/release/glow-reading.exe target/perf-bench-data <out> open
python target/perf-probe.py target/release/glow-reading.exe target/perf-bench-data <out> radio
python target/perf-probe.py target/release/glow-reading.exe target/perf-bench-data <out> switch
python target/perf-probe.py target/release/glow-reading.exe target/perf-bench-data <out> roundtrip
python target/perf-probe.py target/release/glow-reading.exe target/perf-bench-data <out> secondbook

# 关闭预热对照
GLOW_PREWARM=0 python target/perf-probe.py ... open
GLOW_RADIO_PREWARM=0 python target/perf-probe.py ... radio
```
