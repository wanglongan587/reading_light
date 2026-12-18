# 微光阅读「一窗一页」交互原型

这是**仅用于设计评审的内存原型**，不读取或写入真实书库，不调用 AI，不上传文件。

```bash
cd web
npm run prototype
```

打开 <http://127.0.0.1:4199/prototype/>。

- 默认是最终方向 C「一窗一页」。A「纸上书房」与 B「沉浸夜景」只在评审模式保留为结构档案；B 已被专家否决，不进入最终产品方案。
- 使用 `?review=1&variant=A` 可查看 A「纸上书房」；B 为「沉浸夜景」，C 为「一窗一页」。
- 评审模式底部可切换三种结构，书房内也可用左右方向键切换。
- 雨窗默认只绘制一帧，支持雨势、雾气、折射、本地图片/视频和指针擦雾。播放雨声或显式打开“窗景微动”才启动连续帧；系统减少动态与静帧护眼优先。
- 书页支持选区事件、划线、注脚、可解释回响、排版、专注与章节切换；阅读页只有静态窗光。
- 手账支持随笔、筛选、私密遮罩和 Markdown 导出。
- 桌面左下「深夜电台」或移动端「更多 → 进入深夜电台」可进入全窗电台；支持播放暂停、频道目录、音量、雨窗调光、静帧与返回原页面。原型只播放明确标注的本地合成雨声。
- 最后一章在页内合上书，由读者自选一句划线，可保存完读纸签并下载带真实日期的 PNG。
- 所有业务状态只存内存，刷新即复位。
- 霞鹜文楷以 SIL OFL 许可的本地 WOFF2 子集加载；来源和许可在 `vendor/lxgw/`。原型子集不应直接用于任意用户书籍。

验证：

```bash
cd web
npm run prototype:verify
```

默认输出到 `target/prototype-verify/`。可指定截图目录：

```bash
node prototype/verify.mjs --out=docs/screenshots/one-window
```

验证覆盖默认零 RAF、显式动效、雨窗参数、图片与 H.264 视频、排版 DOM/滚动/焦点、选区事件、匹配与无匹配回响、手账、页内完读、明暗主题、对比度、死控件、电台进入/返回与播放、Canvas2D 回退、390×844 移动视口和 1024×720 最小桌面视口，并保存移动操作录像。当前共 34 项。

**证据边界**：移动端是 Chromium 仿真，不是物理真机；CDP 长按未生成选区，因此不把选区 API 触发冒充真机长按。原型不读取真实数据库，也不调用 AI。

最终设计稿见 `docs/GLOW_ONE_WINDOW_DESIGN.md`，专家对抗记录见 `docs/GLOW_EXPERT_REVIEW.md`。

---

## 在线书海（书海·本地演示）扩展

找书 tablist 第 4 项「书海（本地演示）」：窄条静态水粉窗景 + 纸面搜索工具条（常显「仅检索本地演示书源（8 本 + 古登堡离线快照）· 不联网」）+ 纸签行列表 + 信笺详情 + 后台收书篓。仅本地公版/原创与古登堡离线快照，**零外联**（CSP `connect-src/form-action/frame-src/worker-src/frame-ancestors 'none'`）。下载在本机以 stored-ZIP 生成真实 EPUB（CRC 校验），入库仅本次演示会话内存；完成显式「立即阅读」，不自动跳转。来源笺列替代源（古登堡/维基文库/Open Library/Calibre-Web/本地导入）与快照 provenance，Z-Library 仅纯文本「不提供接入」+ 折叠技术细节，无域名/外链。

```bash
cd web
npm run prototype:verify:online   # 28 项，独立端口/输出 target/prototype-verify-online
```

覆盖：入口/roving、搜索焦点/IME、空态+可复制 OPDS、筛选、来源切换/披露/provenance、负向 DOM/aria/EPUB 无 z-lib、信笺还焦/无嵌套、取消不产文件、演示进度、CRC、收书篓、书架 handoff、翻章、暗色对比、1024/390/200% 视口减半、减动零 RAF、失败重试、强制色、触控≥44、完成不抢焦、零外联/CSP 响应头/非本地拦截。基线 `prototype:verify` 34 项不回归。

设计与评审：`docs/ONLINE_BOOKS_DESIGN.md`、`docs/ONLINE_BOOKS_COUNCIL.md`、`docs/ONLINE_BOOKS_RESEARCH.md`、`docs/ONLINE_BOOKS_INTEGRATION.md`；快照证据 `docs/screenshots/online-booksea/`。
