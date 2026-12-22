# 第三方与内容说明

应用代码、原创示例短篇与原创「微光空间」场景插图采用项目 MIT 许可。第三方库保留各自许可；发布包中 `licenses/` 收录依赖包提供的许可证与声明文本，网页 bundle 的 legal 注释也单独附带。

主要依赖：GPUI / GPUI Kit / GPUI WebView（Apache-2.0）、SQLite / rusqlite（Public Domain / MIT）、epub.js（BSD-2-Clause）、JSZip（MIT 或 GPL-3.0，使用 MIT 选项）、xmldom（MIT）、Rust 生态依赖详见 `Cargo.lock` 与各包许可。Windows 运行环境 WebView2 由 Microsoft 提供，不包含于本程序 ZIP。

所有内置「微光空间」主题、配色方案、场景插图、程序化自然声景与电台频道均为项目原创内容，未捆绑任何第三方动漫 IP 角色、影视画面、未授权商业曲库或第三方公益电台直链。听书引擎通过可插拔的合规 `TtsProvider` 架构支持本机系统离线语音及用户/服务端自配置的正规 OpenAI 兼容语音接口，不包含非官方逆向接口依赖。

回响包含 45 条古典诗词短片段，作品本身属于公有领域，不包含现代译文、注释或网站的现代赏析。核验链接、篇名、作者和展示规范见 `assets/quotes.json`、`assets/SOURCES.md`。

## 内嵌字体

| 字体 | 版本 | 许可 | 许可文本 |
|---|---|---|---|
| 霞鹜文楷 Lite（LXGW WenKai Lite，Regular / Medium） | v1.530（2026-10-17），上游 https://github.com/lxgw/LxgwWenKai-Lite | SIL Open Font License 1.1 | `assets/fonts/OFL-LXGWWenKai.txt` |
| Newsreader 16pt（Regular / Medium） | 上游 https://github.com/productiontype/Newsreader 仓库 `fonts/static/ttf` | SIL Open Font License 1.1 | `assets/fonts/OFL-Newsreader.txt` |

两款字体均以未修改的原始 TTF 随程序内嵌并再分发，来源、校验和与保留名称说明见 `assets/SOURCES.md`。
