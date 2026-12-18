# 在线书海 · 多 Subagent 对抗评审记录

**日期**：2026-12-17　**方法**：三波 subagent（侦察 → 对抗辩论 → 主席裁决 + 逐轮表决 → 终局批准），直到三方（产品/设计/工程）一致。
**产物**：本记录 + `ONLINE_BOOKS_RESEARCH.md` + `ONLINE_BOOKS_DESIGN.md` + `ONLINE_BOOKS_INTEGRATION.md` + 可运行原型 `web/prototype/`（`npm run prototype` / `prototype:verify:online`）。

## 第一波 · 8 路侦察（并行）

| # | 角色 | 关键结论 |
|---|---|---|
| 1 | researcher·站点事实 | 无登录 GET 503「Checking your browser」；Cloudflare+滑块；无官方 API/OPDS；robots Disallow；ToS 禁自动化；版权/钓鱼/域名轮换高风险；合规替代 Gutenberg/Open Library/维基文库/Calibre-Web |
| 2 | scout·接入地图 | 生产找书在 `shelf.rs`（ShelfTab 四标签）；OPDS 的 mpsc+`tick_features` 可复用；入库复用 `import_epub_bytes_tagged`→`open()`；无需改冻结 Bridge v1 |
| 3 | scout·视觉约束 | DESIGN v2.3：书房纯 GPUI、首屏≤6、找书收起续读、单 accent、暖灯仅光源、圆角6–8、0FPS、≤200ms、对比7:1/4.5:1；现有 study_tabs 不可聚焦是缺口 |
| 4 | researcher·同类心流 | 结果直接回答"能做什么"、每行一主操作；详情显来源/许可/格式/大小；下载后台队列+取消/重试；完成显式"立即阅读"不强制跳转；禁社交/排行/假进度/登录墙 |
| 5 | researcher·吉卜力视觉 | 原创水粉平涂/远山/积云/海平线/暖灯；不复制角色/影片；静态、无漂浮云/呼吸光/闪烁骨架；令牌化、强制色/减动降级 |
| 6 | reviewer·红队 | **BLOCK 直连 z-lib**；来源透明 provenance；不存 Cookie/不绕验证/不破 DRM；下载走 unpack+normalize_epub；URL/重定向/SSRF/流式上限；现有 opds/clipper 全量缓冲与 URL 校验为 P1 前置 |
| 7 | researcher·技术路径 | 拒绝 z-lib 专属 Provider；Provider 契约 search/detail/resolve_download/health + auth/rate-limit/expired；仅文档化接口；无 API 走外部浏览器+导入 |
| 8 | scout·原型验证 | 静态 CSP connect-src none；现有 verify.mjs 34 项硬编码基线；新验证独立端口/输出；所有可见按钮须注册 actions |

## 第二波 · 5 路对抗辩论

- **产品代言人**：要"打开即找书→下载→读"的确定感；承认直连不可行；主张克制场景感+后台收书篓+显式打开+真实 EPUB；Z-Library 明示未接入。
- **SSOT 守门人**：否决满幅 hero/封面墙/毛玻璃/常驻右详情/新强调色；主张并入 OPDS（后被主席否决）；行式结果+行内详情；0FPS/单 accent。
- **安全工程师**：BLOCK 直连；CSP 零网络；行式结果优先、来源常显；真实 EPUB 同意但须标演示；Provider+加固前置。
- **吉卜力导演**：拒"大 hero 运营页"与"寡淡列表"两极端；提"窗景书页"折中（窄窗景+纸签行+信笺）；微交互 140–180ms。
- **落地工程师**：CSP 零外联下只能本地演示；独立 verify-online；真实 stored-ZIP EPUB；标模拟/演示进度；补来源说明与负向断言。

## 第三波 · 三人评审 + 主席 + 逐轮表决

- 评审（设计主席/用户代言/交付审阅）统一为「窗景书页」+ 找书内标签 + 后台收书篓 + 显式打开 + 来源笺披露。
- **Round 1**：产品 DISAGREE（核心在线诉求未满足/命名矛盾/空态死路/术语难懂）→ 主席 rev-0 吸收：内置古登堡离线快照作第二合法源、常显不联网角标、空态给可复制 OPDS+导入指引、白话+折叠技术细节、M2 明确节点与门禁。
- **Round 2**：设计 AGREE、工程 DISAGREE（M2 方式未限定/门禁不可量化/缺强制色·触控·200%·失败重试断言）、产品 DISAGREE（彩色封面卡级联重叠/「模拟进度」措辞/眉题/替代源不全/空态缺复制/缺 CRC）→ 主席 rev-1 吸收：全量 CSP 响应头+非本地拦截、删除全部彩色封面卡与缩略图、统一「演示进度」、去眉题、补 Open Library/本地导入条目与空态复制、CRC 校验、200%=CSS 视口减半、量化门禁（单文件≤32MB/解压≤100MB/重定向≤3 逐跳/仅 HTTPS）、快照 provenance 登记。
- **实现对齐**：按 rev-1 落地中性纸墨书脊签（无彩色封面）、演示进度、去眉题、完整替代源、空态复制行、`checkCRC32:true`、serve.mjs 全量 CSP、`page.route` 非本地拦截、快照 SHA-256 登记、200% 视口减半断言、焦点/强制色/触控断言。verify-online 26 项全绿、verify.mjs 34/34 不回归。
- **终局批准**：三方对 rev-1 + 已落地证据表决（见下）。

## 最终共识（摘要，全文见主席 rev-1 工件）

1. **Q1 不直连**：原型零外联+全量 CSP；生产不接 z-lib/镜像、不抓 HTML/不绕验证/不存 Cookie/不破 DRM/无入口；M2 仅官方 API/OPDS/XML 导出；下载限额流式校验后入库；快照登记 provenance。
2. **Q2 入口**：原型找书第 4 标签「书海（本地演示）」；生产 `ShelfTab::Online` 第 5 位旧索引不变；不增侧栏/首屏≤6/移动三底栏；OPDS 独立。
3. **Q3 视觉/交互**：窄条静态水粉窗景常驻 aria-hidden；纸签行+信笺；无 hero/眉题/封面墙/彩色封面；纸/墨/单 accent、圆角6–8、0FPS、≤200ms、减动即时、对比7:1/4.5:1、强制色、390 无溢出、200% 单列；每行一焦点≤1 主操作；下载只在信笺；Esc 还焦、完成不抢焦。
4. **Q4 收书篓**：可离开/空篓隐藏/不压底栏/不夺焦；演示进度+取消+失败中文重试；完成显式立即阅读/已收入（本次演示会话）/再次下载；只写内存；真实 EPUB+CRC；`ReadingApp.open` 仅点击时。
5. **Q5 来源呈现**：古登堡离线快照为第二源；替代源完整折叠列出；Z-Library 仅二级来源笺纯文本「不提供接入」+折叠技术细节，无域名/外链/入口；空态给可复制 OPDS+导入指引。
6. **门禁**：M2（验收后 2 周）接合法源；启用前完成 SSRF/重定向/流式加固+SSOT v2.4，否则命令层硬禁用+负向单测；量化门槛见上；未核验源不默认同步/备份。

## 工件索引

- 侦察/辩论/表决原始输出：`~/.pi/agent/sessions/--E--reading_light--/subagent-artifacts/*_delegate_output.md` 与 `outputs/32c9e8c8-*/task-*.md`。
- workflow 运行：`32c9e8c8`（8 侦察）、`654bfb28`（辩论+Round1）、`d77f8b4a`（Round2+rev-1）、`ac119597`（终局批准）。
- 自动验证：`target/prototype-verify-online/verification.json`（26 项）、`target/prototype-verify/verification.json`（34 项）。

## 终局批准

**第一轮（`ac119597`）**：三方均 DISAGREE，意见集中且可执行：
- 产品：信笺仍写「模拟进度」→ 已统一「演示进度」并加负向 DOM 断言。
- 设计：Z-Library 用可聚焦 details/summary 与「仅纯文本不可聚焦」冲突 → 改为不可聚焦纯文本核查记录（断言 details/summary count=0）；触控≥44 仅≤700 生效、漏平板 → 全宽度生效并加 820 平板断言；>1100 右栏与「无第二栏」冲突 → 信笺改为覆盖式抽屉（结果区始终单列）。
- 工程：verify-online 因信笺遮罩拦截行点击而未全绿 → 修正流程（取消/换书前先 Esc 关信笺）并复跑全绿；EPUB 负向仅读单文件 → 解包 OPF/章节/nav 逐一匹配；aria/title 仅域名 → 扩展路径与按钮可访问名称；快照 SHA-256 截断且未核验 → 全量展示 + node crypto 重算比对；空篓隐藏/不压底栏/不抢焦/强制色真实边框缺断言 → 补齐。

**第二轮（`36ce6a94`）**：产品 AGREE；设计/工程 DISAGREE：
- 设计：结果列表/收书篓挂 aria-live 且含按钮、每140ms重写；信笺无 dialog/aria-modal/焦点陷阱；平板收书篓关闭钮 38×44（只测高）；信笺圆角12超6–8；窗景 slice 裁掉暖灯小屋；搜索图标黑点、强制色「寻找」白块。
- 工程：收书篓每140ms innerHTML 重建卸载按钮/丢焦，复跑不稳定；负向未覆盖 /dl//papi//eapi/ 路径；「折叠」措辞与 details=0 矛盾；verify.mjs 缺就绪等待。

**第二轮异议修订（已落地）**：移除按钮容器 aria-live、改独立 sr-only live region；信笺 role=dialog+aria-modal+Tab 焦点陷阱；收书篓/信笺进度改增量更新（probe 断言节点不卸载）；触控宽高均≥44 全宽度（390+820）；信笺圆角8；窗景 xMidYMax slice 保留暖灯小屋；图标统一线性描边+强制色主键/图标修正；负向扩展路径与可访问名称；goto 就绪重试；连续3次复跑 26/26 + 基线 34/34 全绿；措辞改「纯文本核查记录」。

**第三轮（`a4885822`）**：三方均 DISAGREE（小而具体）：
- 产品/工程：来源笺关闭钮 42×44（漏 .source-sheet .icon-button），且触控用例未打开来源笺；信内完成仍主动聚焦「立即阅读」违「完成不抢焦」。
- 设计：信笺进度百分比文字不随 tick 更新（与进度条矛盾）；.online-detail-status 仍挂 aria-live 与 live-region 重复播报。

**第三轮异议修订（已落地）**：source-sheet icon-button 宽44 + 触摸环境先开来源笺再断言；finishOnlineDownload 移除主动聚焦（信笺内完成亦断言不抢焦）；进度文字 data-download-percent-row 增量同步（文字/aria-valuenow/按钮三者断言）；移除 online-detail-status aria-live（错误行保留 role=alert）；verify-online 增至27项，连续3次复跑27/27 + 基线34/34全绿。

**第四轮（`e2e9b402`）**：产品/工程 AGREE；设计 DISAGREE：
- toast（z150、pointer-events:auto）在 1024/390 盖住信笺「立即阅读」与来源笺「明白了」约3.2s；收书篓 fixed 右下遮 2 行书目；online-empty role=status 含按钮且每次输入重插，与 live-region/alert 重复播报。
- 非阻断：书笺标称 0.7MB 与实际精简 EPUB 不符；端口被占用时误连同端口服务。

**第四轮异议修订（已落地）**：toast 改左上信息条 + pointer-events:none + 信笺内完成不弹 toast（elementFromPoint 断言不遮按钮）；收书篓改底部状态条 + body[data-dock] 预留 padding（滚动到底末行在状态条之上，断言 lastRow.bottom<=dock.top；移动不压底栏）；移除 online-empty role=status；大小改诚实「精简演示本」（断言无 MB）；两验证脚本启动前探测空闲端口自动顺延。连续3次复跑27/27 + 基线34/34全绿。

**第五轮（`31ac7a89`）**：工程 AGREE；产品/设计 DISAGREE：
- 产品：输入法合成提交不触发 input，submittedQuery 未更新（需再按 Enter）；强制色下主按钮/来源标签文字成纯色块不可读；1024 证据措辞与截图不符。
- 设计：强制色 Highlight/HighlightText 实心块不可读（建议 Canvas/CanvasText+实边框）；≥1024 窗景裁掉屋顶/烟囱。

**第五轮异议修订（已落地）**：compositionend 同步增量刷新（CompositionEvent 断言）；强制色改 Canvas/CanvasText+2px 实边框（color!=backgroundColor 断言）；窗景高度 180/140/84 保留小屋全貌；1024 措辞改「覆盖式抽屉、结果区单列」。连续3次复跑27/27 + 基线34/34全绿。

**第六轮（`10b883e1`）**：产品 AGREE；设计/工程 DISAGREE：
- 设计：信笺内完成后焦点落 BODY（aria-modal 仍开）；取消/完成 announce+showToast 重复播报；primary/icon 圆角 9 超 6–8。
- 工程：负向审计未打开来源笺（漏唯一含 Z-Library 区块）、选择器漏 [title]/<title>；serve.mjs 目录穿越（..%2f 可读仓库根文件）。

**第六轮异议修订（已落地）**：信笺内完成聚焦标题（焦点留在 dialog 内，断言 closest）；在线流程仅 live-region 播报、复制改按钮内联反馈、取消/完成不弹 toast（断言隐藏）；圆角收敛 8；负向审计开来源笺后扫 outerHTML+[title]+document.title；serve.mjs 白名单 containment+拒 '..'（断言穿越非200）；服务启动 listen 重试。verify-online 增至28项，连续3次28/28 + 基线34/34全绿。

**第七轮（`557741cf`）**：产品 AGREE；设计/工程 DISAGREE：
- 设计：≤700 搜索主按钮文字隐藏+图标 aria-hidden → 可访问名称为空；书源 chip 999 胶囊圆角超 6–8。
- 工程：收书篓 resume 时序竞态（1.4s 完成早于用例点击，9 次复跑失败 2 次，与基线并发时）。

**第七轮异议修订（已落地）**：搜索主按钮 aria-label="寻找"（移动可访问名称断言）；书源 chip 圆角 8；演示节奏 250ms（≈2.2s）+ 用例尽快 resume + 兼容 done 态；online+基线并发复跑双绿证明无竞态。连续3次28/28 + 基线34/34。

**第八轮（`a9fa004d`）**：产品 AGREE；设计/工程 DISAGREE：
- 设计：fallback 分支必败——done 态点篓内 open 后 onlineDownloadDock=false，后续再等收书篓永不出现。
- 工程：收书篓 done/error 重建夺焦（焦点落 BODY）；信笺内完成聚焦标题与「完成不抢焦」措辞需澄清为模态内回收。

**第八轮异议修订（已落地）**：用例改状态分支（resume 可见走 resume→完成→Esc→篓内焦点断言→点开；done 直接点 open，不二次等篓）；收书篓重建后 hadFocus 恢复篓主按钮（断言 closest 真）；信笺内完成明确为模态内焦点回收（文档/措辞同步）。顺序3次28/28 + 基线34/34 + 两轮并发双绿。

**第九轮（`89eb353b`）**：**三方一致 AGREE（unanimous=true）**——产品/设计/工程均实际复跑 28/28 + 34/34（含并发）并抽查代码后同意。共识达成。
- 非阻塞瑕疵（已顺手修订）：来源笺「当前/切换」标签圆角 999→8；精简演示本时长改诚实「约 2 分钟」；EPUB saveAs→readFile 加短重试。
- 遗留建议（非阻断，归 M2/后续）：验证服务改独占随机端口或校验子进程存活以彻底消除错峰并发误连；真实合法源接入与 SSRF/重定向/流式加固、SSOT v2.4 属 M2 门禁。

## 最终共识（三方一致，第九轮）

1. **不直连 Z-Library**：无公开 API/OPDS、Cloudflare+滑块、robots/ToS 禁自动化、版权与钓鱼风险；原型零外联（全量 CSP + 非本地拦截），生产不接 z-lib/镜像、不抓 HTML/不绕验证/不存 Cookie/不破 DRM/无入口。
2. **入口**：原型找书第 4 标签「书海（本地演示）」；生产 `ShelfTab::Online` 第 5 位（旧索引不变）；不增侧栏/首屏≤6/移动三底栏；OPDS 独立。
3. **视觉/交互**：静态水粉窗景（aria-hidden、暖灯小屋可见）+ 纸面工具条（常显不联网角标）+ 纸签行（纸墨书脊签、来源/许可/格式/精简本/时长常显、每行一焦点）+ 覆盖式信笺 dialog（焦点陷阱、Esc 还焦、模态内焦点回收）；纸/墨/单 accent、圆角 6–8、0 FPS、≤200ms、减动即时、对比 7:1/4.5:1、强制色真实边框、触控宽高≥44、390/200% 单列无溢出。
4. **下载/阅读**：仅信笺内主操作；演示进度增量更新不夺焦；取消清定时器不产文件；失败中文原因+重试；收书篓底部状态条预留空间不遮内容/不压底栏、重建后焦点恢复篓内；完成显式「立即阅读/已收入书房（本次演示会话）/再次下载 EPUB」，不自动跳转；真实 stored-ZIP EPUB + CRC；仅写内存会话书架；`ReadingApp.open` 仅点击时。
5. **来源透明**：古登堡离线快照为第二演示源（provenance 全量 SHA-256 可重算）；替代源完整列出（古登堡/维基文库/Open Library 元数据/Calibre-Web OPDS/本地导入）+ 可复制 OPDS 纯文本 + 浏览器找书后导入指引；Z-Library 仅二级来源笺不可聚焦纯文本「不提供接入」+ 纯文本核查记录，无域名/路径/外链。
6. **验收**：`verify-online` 28 项 + 基线 `verify` 34 项全绿（顺序+并发）；负向覆盖 DOM/aria/title/可访问名称/EPUB 解包；目录穿越拒绝；服务就绪/端口重试。
7. **M2 门禁**：验收后 2 周接合法官方 API/OPDS/XML 导出；启用前完成 SSRF/重定向≤3 逐跳/流式（单文件≤32MB、解压≤100MB）/仅 HTTPS 加固 + SSOT v2.4，否则命令层硬禁用+负向单测；未核验源不默认同步/备份。

**运行与证据**：`cd web && npm run prototype`（http://127.0.0.1:4199/prototype/ → 找书 → 书海）；`npm run prototype:verify:online`（28 项）、`npm run prototype:verify`（34 项）；快照 `docs/screenshots/online-booksea/`；工件 `~/.pi/agent/sessions/--E--reading_light--/subagent-artifacts/`。
