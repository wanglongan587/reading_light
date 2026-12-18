# 在线书海 · 验证快照

来源：`web/prototype/verify-online.mjs`（28 项全绿）于 2026-12-17 生成；`verification.json` 为机器可读结果。

| 文件 | 内容 |
|---|---|
| 01-online-desktop-1440 | 桌面默认：窗景+工具条+纸签行 |
| 02-online-search / 03-online-empty | 即时搜索 / 空态+可复制 OPDS |
| 04-gutenberg-source / 05-source-sheet | 古登堡离线快照 / 来源笺（替代源+provenance+Z-Library 披露） |
| 06-online-downloaded / 07-download-dock | 下载完成信笺 / 后台收书篓 |
| 08-online-reader | 入库后阅读器 |
| 09/10-dark | 月夜暗色书海/信笺 |
| 11-online-1024 / 17-zoom-200 | 1024×720 / 200% 视口减半单列 |
| 12/13/14-mobile | 390×844 书海/信笺/阅读 |
| 15-failure-retry / 16-forced-colors | 失败重试 / 强制颜色 |

**证据边界**：Chromium 真实渲染与交互；移动为 390×844 仿真而非物理真机；原型零外联、入库仅会话内存；CUA 浏览器走查被 harness 策略阻断，改以本目录 Playwright 真实渲染快照为证据。
