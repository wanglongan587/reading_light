# 在线书海 · 原型设计规格（M1）

**载体**：`web/prototype/`（静态 ES module，非生产）。运行 `cd web && npm run prototype` → `http://127.0.0.1:4199/prototype/`；验证 `npm run prototype:verify:online`（28 项）与 `npm run prototype:verify`（基线 34 项）。
**定位**：书房 → 找书 的第 4 个标签「书海（本地演示）」（代码 `studyTab='online'`；生产对应 `ShelfTab::Online` 第 5 位）。不新增侧栏/首屏预算/移动底栏项。
**原则**：零外联（CSP `connect-src 'none'` 等）、仅本地公版/原创 + 古登堡离线快照、来源透明、克制吉卜力（纸墨+静态水粉窗景）、与微光现有纸木语言融合。

## 1. 信息架构

```
书房（找书展开）
└─ tablist: 我的书架 | 今晚读得完 | 慢读箱 | 书海（本地演示）   ← roving tabindex, ←→/Home/End
   └─ 书海页
      ├─ 页题 h1 24/600 无衬线 + 一句说明（≤65ch）
      ├─ 静态水粉窗景带（120px / 移动 64px, aria-hidden, 不进 Tab/AX 树）
      ├─ 纸面工具条
      │   ├─ search: 输入框 + 清空 + 寻找（Enter 提交, IME 不截键, 即时过滤保持焦点）
      │   └─ 常显角标「仅检索本地演示书源（8 本 + 古登堡离线快照）· 不联网」 + 书源 chip（开来源笺）
      ├─ 结果头：计数标题 + 分类 segmented（全部/古典诗文/原创治愈/英文与双语）
      ├─ 纸签行列表（唯一结果集、始终单列；每行一个可聚焦 button）
      │   └─ 行：纸墨书脊签(44×62) | 书名/作者·年代/一句简介/来源·许可·格式·精简演示本·时长 | 状态+箭头
      ├─ 信笺详情（覆盖式抽屉：全宽度 fixed 右抽屉 + 遮罩，结果区不被挤成第二栏；≤700 底部单列）
      │   └─ 书脊签+书名+作者·年代 / 简介 / 开头摘录 / 事实表(格式/阅读/版权/来源) / 演示进度或完成态 / 主操作 / 来源链接
      └─ 空态：重置 + 连接书源/导入 + 可复制 OPDS 纯文本地址
收书篓（底部状态条：desktop left:180/right:0/bottom:0，移动 bottom:68 不压底栏；body[data-dock] 给 main 预留 padding 不遮内容；空篓隐藏）：下载中/失败/完成 三态，可恢复/重试/打开/收起
来源笺（modal）：两演示源切换 + 替代源列表(古登堡/维基文库/Open Library/Calibre-Web/本地导入) + 快照 provenance(全量 SHA-256) + Z-Library 纯文本「不提供接入」+ 不可聚焦纯文本核查记录
```

## 2. 视觉令牌（复用 prototype.css，不新增强调色）

| 令牌 | 值/来源 | 用途 |
|---|---|---|
| `--paper / --ink / --muted / --accent / --line / --soft-line` | 现有 | 纸面/主墨/淡墨/唯一强调/结构线 |
| `--lamp #D8A65A` | 现有 | 仅窗景光源与摘录括线，**不作文字/焦点/按钮** |
| 窗景 | 原创静态 SVG 水粉（远山/积云/海平线/暖灯小屋/飞鸟/纸船意象） | 装饰，aria-hidden |
| 书脊签 | `color-mix(ink 5%, paper)` + inset accent 书脊线 + 竖排书名（ink） | 行/信笺识别，**无彩色封面** |
| 圆角 | 6–8px（纸面/行/信笺/工具条） | 对齐 SSOT |
| 语义色 | danger `#B43D2C`/暗 `#E68A82`；success 用 accent | 失败左边线/图标 |
| 对比 | 正文≥7:1、辅助/强调≥4.5:1、焦点/边界≥3:1 | 自动断言 |
| 动效 | 仅 opacity/transform 140–200ms `cubic-bezier(.22,1,.36,1)`；进度条 width 为演示进度状态变化（增量更新不重建按钮） | 静止 0 FPS；减动即时 |
| 强制色 | 窗景/装饰 display:none；表面 Canvas/CanvasText、主键 Highlight、真实边框 | 自动断言 |
| 触控 | 书海/收书篓/来源笺/信笺所有可用按钮 ≥44px（全宽度，含 390 与 820 平板） | 自动断言 |

## 3. 交互与状态机

- **搜索**：input 即时过滤（`isComposing` 护栏），保持输入焦点/滚动；Enter/寻找 提交；清空恢复；分类叠加交集；空态给重置+书源/导入+可复制 OPDS。
- **选书**：行 click → 信笺；焦点移到信笺标题；Esc 关闭并还焦原行；遮罩 click 同。
- **下载**（仅信笺内主操作）：`下载到书架` → 演示进度（全文统一「演示进度」，禁用「模拟进度」）+ `先不收了`；可 Esc 离开 → 收书篓续跑；取消清定时器、不产文件；失败（`?fail=1` 注入）中文原因 + `重试`；完成 → `立即阅读` + `已收入书房（本次演示会话）` + `再次下载 EPUB`（仅重存本地文件）；**不自动跳转、不抢后台焦点**；移动收书篓不压底栏。
- **入库**：仅写内存会话书架（`state.shelfBooks` 追加），书架行可再次打开；真实 EPUB 由 stored-ZIP 在本机生成并触发浏览器下载（mimetype 首项未压缩 + container/OPF/spine/章节；CRC 校验）。
- **阅读**：`立即阅读` → 现有阅读器（排版/划线/手账/翻章/完读复用）；返回回到书海。
- **来源笺**：切换演示源（微光 8 / 古登堡快照 4）；复制 OPDS 地址（clipboard，纯文本非链接）；快照 provenance 全量 SHA-256（verify 重算比对）；Z-Library 仅纯文本披露 + 不可聚焦纯文本核查记录（无 details/summary）；无域名/外链/可聚焦入口。
- **键盘**：tablist ←→/Home/End roving；信笺为 aria-modal dialog，Tab/Shift+Tab 陷阱循环；Esc 逐层（modal → 信笺 → 搜索清空 → …）并还焦原行。
- **焦点回收**：信笺内下载完成＝模态内焦点回收（聚焦标题，焦点留在对话框内、不夺背景焦点）；收书篓 done/error 重建后若重建前焦点在篓内则恢复篓主按钮；后台完成不移动焦点。
- **读屏**：状态仅经独立 `#live-region` sr-only 播报（结果数/开始/完成/失败/取消）；按钮容器不挂 aria-live；失败行 `role=alert`；空态无 role=status；装饰 aria-hidden；图标按钮有 aria-label。
- **toast**：左上信息条、`pointer-events:none` 不拦点击；信笺内完成不弹 toast（仅播报）。

## 4. 与当前软件的融合

- 复用现有侧栏三轴、找书 tablist 语法、纸面/书列/信笺/弹窗/Toast/减动/强制色机制；不新增导航位、不挂 WebView/雨窗到书海。
- 生产映射（M2，见 INTEGRATION）：`ShelfTab::Online` + `shelf_online_view()`（GPUI 行式列表+信笺抽屉），core `online.rs` Provider + 复用 `opds` 异步范式与 `import_epub_bytes_tagged`→`open()`；不改 Bridge v1。
- 原型为评审样张：表现上限（水粉窗景/信笺）不回灌生产 SSOT；生产须按 v2.3 行式克制版并在 v2.4 修订后启用在线能力。

## 5. 验收（M1）

`verify-online.mjs` 28 项：入口/roving、空篓隐藏、CSP 响应头+非本地拦截、搜索焦点/IME、空态+复制、筛选、来源切换/复制/披露/provenance 全哈希重算、负向 DOM/aria-label/title/按钮可访问名称/EPUB 解包(OPF/章节/nav) 无 z-lib 与路径、信笺还焦/单列/无嵌套/无「模拟进度」、取消不产文件、演示进度、CRC、收书篓、书架 handoff、翻章、暗色对比、1024、390 移动+收书篓不压底栏、减动零 RAF、失败重试、强制色窗景留白+真实边框、触控≥44(390/820)、200% 视口减半单列、完成不抢焦、零外联/零 fetch/零 console error。基线 `verify.mjs` 34/34 不回归。

**证据边界**：Chromium 真实渲染/交互；移动为 390×844 仿真非物理真机；CUA 浏览器走查被 harness 策略阻断（无法置信判定 Windows 浏览器 URL），改以 Playwright 真实渲染+截图为证据；原型不联网、入库仅会话内存。
