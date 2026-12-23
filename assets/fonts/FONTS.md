# 内嵌字体登记（`assets/fonts/`）

本文件是 `assets/fonts/` 下每一份字体文件的**逐文件登记**：来源、许可、保留名称、再分发义务。

**真源**　来源 / 版本 / sha256 以 [`../SOURCES.md`](../SOURCES.md) 的「内嵌字体来源」表为准；许可与保留名称以随字体存放的许可全文 [`OFL-LXGWWenKai.txt`](OFL-LXGWWenKai.txt) / [`OFL-Newsreader.txt`](OFL-Newsreader.txt) 为准；对外声明见仓库根的 [`THIRD_PARTY_NOTICES.md`](../../THIRD_PARTY_NOTICES.md)。**本文件不得凭记忆填写**：新增或更换字体前必须先取到许可原文，再逐文件登记（`AGENTS.md` §1.7）。

**校验日期**　2026-12-23（`sha256` 与字节数按仓库内实际文件重算，与 `assets/SOURCES.md` 登记值一致）。

## 1　逐文件登记

| 文件 | 字体 / 版本 | 字节数 | sha256 | 来源地址 | 许可 |
|---|---|---:|---|---|---|
| `LXGWWenKaiLite-Regular.ttf` | 霞鹜文楷 Lite Regular（v1.530，2026-10-17） | 13,949,472 | `f799a538a3355877e597a0ae04050e897932c9ae7689eb9227c2953c5dd549ea` | https://github.com/lxgw/LxgwWenKai-Lite/releases/download/v1.530/LXGWWenKaiLite-Regular.ttf | SIL OFL 1.1（`OFL-LXGWWenKai.txt`） |
| `LXGWWenKaiLite-Medium.ttf` | 霞鹜文楷 Lite Medium（v1.530，2026-10-17） | 13,801,408 | `9282063131640c9558a102560cf6d6f8ecc4bb441e74f2bcff032ce4786238d0` | https://github.com/lxgw/LxgwWenKai-Lite/releases/download/v1.530/LXGWWenKaiLite-Medium.ttf | SIL OFL 1.1（`OFL-LXGWWenKai.txt`） |
| `Newsreader16pt-Regular.ttf` | Newsreader 16pt Regular（上游仓库 `fonts/static/ttf`，master） | 121,824 | `0636887c9f72f77ce188f0b31029be58e65adae5a47e6d2887ad5020c2c75036` | https://raw.githubusercontent.com/productiontype/Newsreader/master/fonts/static/ttf/Newsreader16pt-Regular.ttf | SIL OFL 1.1（`OFL-Newsreader.txt`） |
| `Newsreader16pt-Medium.ttf` | Newsreader 16pt Medium（上游仓库 `fonts/static/ttf`，master） | 136,428 | `ee2f66ee4c6c313acf211c952211f8c6c0c0d9fa6a17cd0ec0ceba13418b1aed` | https://raw.githubusercontent.com/productiontype/Newsreader/master/fonts/static/ttf/Newsreader16pt-Medium.ttf | SIL OFL 1.1（`OFL-Newsreader.txt`） |

四个 TTF 合计 28,009,132 字节（≈ 28.0 MB / 26.7 MiB）；其中霞鹜文楷 Lite 两个字重合计 27,750,880 字节。全部为 `glyf` 轮廓的静态 TTF，不含 CFF2 表，未使用可变字体。

**选型说明（来自 `assets/SOURCES.md`，未改动）**　选 Lite 版而非完整版：完整版 Regular + Medium 合计 51.7 MB，超出 50 MB 预算；Lite 是上游为「嵌入软件」准备的官方版本（剔除谚文与较不常用汉字）。

## 2　版权行与保留名称（逐字体，按许可原文）

### 2.1　霞鹜文楷 Lite（`OFL-LXGWWenKai.txt`）

许可文本的版权行原文：

> Copyright 2021-2026 LXGW (https://github.com/lxgw/LxgwWenKai-Lite), with Reserved Font Name '霞鹜', '霞鶩', '落霞孤鹜', '落霞孤鶩' and 'LXGW'. [ADDITIONAL PERMISSION] The Reserved Font Names '霞鹜', '霞鶩', '落霞孤鹜', '落霞孤鶩' and 'LXGW' may continue to be used in Modified Versions recompiled from the Original Version, without modifications to the font source code; or in Modified Versions subsetted or converted to other formats (e.g., WOFF/WOFF2) solely for web font delivery, provided such Modified Versions are not made available as installable desktop fonts (e.g., on mainstream platforms like Google Fonts, or third-party non-commercial platforms recognized by the author @lxgw; other web font platforms please contact the author @lxgw for confirmation).
>
> Copyright 2020 The Klee Project Authors (https://github.com/fontworks-fonts/Klee)

- **保留名称（Reserved Font Name）**：`霞鹜`、`霞鶩`、`落霞孤鹜`、`落霞孤鶩`、`LXGW`。
- **上游附加许可（ADDITIONAL PERMISSION）**：保留名称可以继续用于 ① 由原版重编译、且未修改字体源码的修改版；② **仅用于 web font 投递**的子集或换格式（如 WOFF / WOFF2）修改版，前提是这些修改版**不作为可安装的桌面字体提供**（例如 Google Fonts 等主流平台，或作者 @lxgw 认可的第三方非商业平台；其它 web font 平台需联系作者 @lxgw 确认）。
- **本项目现状**：分发的是**未修改的原始文件**（未子集化、未改字形、未改家族名），因此沿用原家族名；原生侧以 `EMBEDDED_EDITORIAL_FAMILY = "LXGW WenKai Lite"` 报告给文本系统（`crates/desktop/src/platform.rs`）。**一旦改为子集或换格式**，`assets/SOURCES.md` 登记的项目口径是「必须按 OFL 改用其他家族名」——比上游附加许可更保守，按项目口径执行。

### 2.2　Newsreader 16pt（`OFL-Newsreader.txt`）

许可文本的版权行原文：

> Copyright 2020 The Newsreader Project Authors (http://github.com/productiontype/Newsreader)

- **保留名称**：许可文本的版权行**没有声明** Reserved Font Name（全文只在定义条款里解释「Reserved Font Name 指版权声明之后列出的名称」）。因此本项目对 Newsreader **没有需要回避的保留名称**；这是按许可原文得出的结论，不是推测。

## 3　再分发义务（SIL OFL 1.1 条件，逐条摘自许可全文）

以下五条是两份许可文本共有的 PERMISSION & CONDITIONS，编号与原文一致：

1. 字体软件本身及其任何单个组件（原始版或修改版）**不得单独出售**。
2. 原始版或修改版可以与任何软件一起捆绑、再分发和 / 或出售，**前提是每一份拷贝都包含上述版权声明与本许可**；它们可以放在独立文本文件、可读的文件头，或文本 / 二进制文件里易于被用户查看的机器可读元数据字段中。
3. **修改版不得使用保留字体名**，除非得到相应版权持有者的明确书面许可；该限制只适用于呈现给用户的主字体名。
4. 不得使用版权持有者或作者的名字为任何修改版宣传、背书或做广告（致谢其贡献除外）。
5. 字体软件（无论修改与否、整体或部分）**必须完全按本许可分发，不得按任何其他许可分发**；「字体必须留在本许可下」的要求**不适用于**用这些字体创作的文档。

另：许可在任一条件不被满足时自动终止（TERMINATION）；字体按「AS IS」提供，无任何担保（DISCLAIMER）。

**本项目对应的做法**

- 许可全文随字体存放：`assets/fonts/OFL-LXGWWenKai.txt`、`assets/fonts/OFL-Newsreader.txt`；仓库根 `THIRD_PARTY_NOTICES.md` 第 15 / 16 行登记两款字体、版本、上游与许可文件路径。
- 字体不单独出售：只随程序内嵌分发。
- 不换许可：字体文件未修改、未重打包。
- 未使用修改版：分发的是上游原始文件，因此不触发条件 3 的保留名称限制。

## 4　本项目的分发方式（如实记录）

- **原生侧**：`crates/desktop/src/platform.rs` 的 `EMBEDDED_FONTS` 用 `include_bytes!` 把四个 TTF **内嵌一次**，同时供两个 WebView 的 `/fonts/<file>` 自定义协议与原生文本系统 `cx.text_system().add_fonts` 使用。
- **Web 侧**：`web/build.mjs` 把 `assets/fonts/` 下的 `*.ttf` 原样复制到 `web/dist/fonts/`；`web/src/reader.css` 与 `web/src/radio/radio.css` 各 6 条 `@font-face`；`web/test-server.mjs` 的 `/fonts/` 路由从 `web/dist/fonts/` 提供（`font/ttf`）。
- **生成物**：`web/dist` 是生成物，不得手改（`AGENTS.md` §0.3）。

## 5　待确认项（不在本文件下结论）

1. **许可文本未随 `web/dist/fonts/` 一起分发**：`web/build.mjs` 只复制 `*.ttf`，`OFL-*.txt` 留在 `assets/fonts/`。OFL 条件 2 允许把声明放在「独立文本文件、可读文件头，或易于查看的机器可读元数据字段」中；TTF 的 name 表是否带有足以满足该条件的版权 / 许可字段**本轮未核实**，需人工确认；若不满足，需决定是让构建同时复制许可文本，还是改由安装包携带。
2. **「仅用于 web font 投递」的口径**：本项目把字体通过自定义协议喂给本机 WebView（不是公开的 web font 平台），同时也作为原生文本系统的字体注册。若将来改为子集 / WOFF2 并继续使用保留名称，需按上游附加许可的措辞人工确认本场景是否落在其范围内；在此之前按 `assets/SOURCES.md` 的保守口径（改格式即换家族名）执行。

## 6　变更规则

- 新增或更换字体前：先取到许可原文（不接受二手转述），逐文件登记「文件 / 字体与版本 / 字节数 / sha256 / 来源地址 / 许可 / 保留名称 / 再分发义务」，并同步 `assets/SOURCES.md` 与 `THIRD_PARTY_NOTICES.md`。
- 内嵌字体一律**不子集化、不改字形、不改家族名**；一旦改为子集或换格式，必须按 OFL 改用其他家族名并更新本登记。
- 改动字体文件后必须重算 sha256 并与本表比对；不一致即视为来源漂移，先查清再继续。
