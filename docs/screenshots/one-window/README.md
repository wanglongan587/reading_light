# 「一窗一页」最终视觉证据

这些文件来自第三轮 `npm run prototype:verify` 的实际 Chromium 渲染与交互，不是设计工具里的静态摆拍。

| 文件 | 内容 |
| --- | --- |
| `study-light.png` / `study-dark.png` | 最终 C 书房的苔光明色与月夜暗色 |
| `rain-console.png` | 静帧雨窗、三项参数、本地媒体与显式微动开关 |
| `reader-light.png` / `reader-dark.png` | 静态窗光、纸张、阅读工具与明暗正文 |
| `echo-local-memory.png` | 有共同语义时的本地旧记忆；无匹配流程另由验证覆盖 |
| `journal-light.png` | 一张纸与一条时间线 |
| `completion-inline.png` | 正文末尾的页内完读仪式与读者选句 |
| `completion-ticket.png` | 实际下载的 PNG，含真实日期与所选划线 |
| `study-1024.png` / `reader-1024.png` | 1024×720 最小桌面视口 |
| `study-mobile.png` / `reader-mobile.png` / `mobile-selection.png` | 390×844 移动仿真布局与选区工具 |
| `mobile-touch-selection.webm` | 移动仿真中的选区、划线、翻章与导航操作录像 |
| `radio-default.png` / `radio-stations.png` / `radio-mixer.png` / `radio-mobile.png` | 深夜电台舞台、频道目录、雨窗调光与移动仿真 |
| `verification.json` | 34 项检查及证据边界 |

## 证据边界

移动端是 Chromium 仿真，不是物理真机。`selectionchange` 由选区 API 触发，边缘翻章使用 `tap`；CDP 长按在该环境未生成选区，因此物理手机长按仍未验收。

原型不连接真实数据库、AI 或账号。电台只播放明确标注的本地合成雨声，不把频道切换冒充为音乐或主播播放。原生 GPUI、EPUB CFI 重排、真实目标读者试用也不因这些截图而被视为已完成。

重跑命令：

```bash
cd web
npm run prototype:verify
```

默认重新生成到 `target/prototype-verify/`；本目录是最终交付时保存的对应快照。
