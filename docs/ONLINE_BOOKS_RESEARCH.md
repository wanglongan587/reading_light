# 在线书海 · Z-Library（zh.z-lib.by）对接可行性研究

**日期**：2026-12-17　**范围**：仅公开、无登录 GET / 归档 / 公开扫描；未请求任何 `/dl/` 下载地址，未下载书籍，未绕过验证码、Cloudflare、登录或付费墙。
**结论（评审共识 Q1）**：**不直连**。原型零外联、仅本地公版/原创演示源；生产不接入 Z-Library 及其镜像。理由与证据如下。

## 1. 当前可访问性

- 本环境对 `https://zh.z-lib.by/`、`/robots.txt`、`/s/{query}` 的无登录 GET 均返回 **HTTP 503**，正文为 `Checking your browser ...` 的 JS 校验页（Cloudflare `Server: cloudflare`、`cf-ray`、`Set-Cookie: bsrv=…`）。
- 真实浏览器扫描可 200：urlscan 2026-09-18（Cloudflare AS13335、HTML ≈95 KB）；xpaling 2026-11-25 同样记录 Cloudflare 后正常页面，并发现自定义滑块验证码（`captcha-slider`，310×155）与 `c_token`/`bsrv`/`siteLanguage` Cookie。
- 中国大陆可达性不稳定：GreatFire 记录近 90 天 100% 受干扰。
- **解读**：503 是 WAF 对非浏览器/数据中心 IP 的拦截，而非站点下线；"浏览器能开" ≠ "可程序化访问"。任何集成都不应依赖模拟浏览器、过验证码、借用 Cookie 或分布式 IP。

## 2. 页面结构与接口（基于 2025–2026 归档）

- 搜索：`GET /s/{urlencoded-query}`（表单 `method=get action=/s/`，参数 `q`）；过滤 `e/yearFrom/yearTo/languages[]/extensions[]/content_type/page`；全文检索 `/fulltext`。
- 结果：`#searchResultBox` → `.book-item.resItemBoxBooks` → `<z-bookcard href="/book/…" download="/dl/…">`；分页 `.paginator`；总数异步 `/papi/search/{type}/total`。
- 详情：`/book/{id}/{hash}/{slug}.html`（两种路由形态，ID/slug 不稳定）；字段含封面/作者/评分/简介/格式/大小/IPFS CID/在线阅读/下载。
- 下载：`/dl/{book_id}/{download_hash}` 动态签名链接；在线阅读 `reader.z-lib.by/read/…?client_key=…&signature=…`。**均未请求**。
- 内部接口：`/papi/*`（Web AJAX）、`/eapi/*`（移动端，需 `remix_userid/remix_userkey` 会话与 `source: android` 头）。社区文档明确 EAPI "no public, stable, officially authorized contract"。
- OpenSearch `/search.xml` 仅为浏览器搜索描述，模板指向 `z-library.sk`，**不是数据 API**。
- **官方 OPDS：无**。官方身份账号在 LibTalk 回复 "No, we don't currently have a publicly available OPDS catalog"。社区 `zlib opds` 是用**用户已登录会话**在本机生成的 OPDS 服务，非官方目录。

## 3. robots / 服务条款 / 法律

- robots 归档（2025-12-03）：`User-agent: * / Disallow: /`（与页面 meta `index,all` 矛盾）。
- `/tos`（最后更新 2023-03-05）明确禁止：自动化/非人类访问（bot、脚本）、系统性抓取/数据挖掘、绕过访问限制/安全功能、反编译/逆向、商业用途与未经许可复制/聚合；许可仅限个人非商业。
- 法律记录：2022-11-16 美国纽约东区联邦检察官对两名运营者提起刑事指控（版权侵权/电信欺诈/洗钱），约 249 个域名被扣押；2024-09 法国法院命令封锁 98 个域名；Arcom 2024-11 将 Z-library 列入 L.331-25 名单。**指控不等于定罪**，但风险真实。
- 版权下架规模巨大（DMCALens 搜索摘要：12 个月 391,134 条通知、约 2,689 万 URL；原页 403 未独立核验）。
- 仿冒/钓鱼：The Hindu、TorrentFreak、Heise 报道仿冒站收集约 976 万用户数据；域名频繁轮换（`z-lib.id`/`z-lib.sk`/`z-library.sk`/`z-library.gy` 互相冲突），`z-lib.by` 官方身份未被本次证据确认。

## 4. 可直接对接 vs 不可对接

| 对象 | 可否 | 边界 |
|---|---|---|
| `/s/{query}`、`/book/…` | 仅用户主动浏览器跳转 | 不得服务器端抓取；robots/ToS 禁止；结构易变 |
| `/search.xml` | 否 | 仅描述文件，非 API |
| `/papi/*`、`/eapi/*` | 否 | 内部/逆向接口，需会话，无官方契约 |
| `/dl/{id}/{hash}` | 否 | 动态签名 + 配额 + 版权限制 |
| 官方 API / OPDS | 无 | 未发现公开官方接口 |

## 5. 合规替代（M2 候选）

- **Project Gutenberg**：开放公版 OPDS `https://www.gutenberg.org/ebooks.opds/`、搜索 OPDS、RDF/CSV 元数据；机器访问有明确例外；XML OPDS 预计 2027 停用、OPDS2 测试中。
- **Open Library**：JSON/YAML/RDF 搜索/书目 API；默认 1 req/s、标识后 3 req/s；要求缓存与 User-Agent 联系信息；**主要是元数据/发现，不假定全文下载**。
- **中文维基文库**：中文公版/自由文本；经 MediaWiki 官方 API/XML 导出，遵守许可与署名。
- **Calibre-Web / Komga / Kavita**：用户自有书库 OPDS。
- **Standard Ebooks**：完整 OPDS 为 Patrons Circle 权益（需成员令牌）；开放新书 Atom 仅作发现。
- **本地导入**：用户已合法持有的 EPUB/PDF/TXT 拖入或选择文件。

## 6. 技术路径评估（摘要）

| 路径 | 结论 |
|---|---|
| 官方 API / OPDS | 推荐（合法源） |
| 用户会话 Cookie 客户端 | 拒绝（z-lib）；仅明确授权的官方接口才考虑，密钥进 OS keychain |
| 网页 HTML 抓取 | 拒绝（z-lib）；仅书面许可才考虑 |
| 内置 WebView 登录拦截下载 | 拒绝（RFC 8252 要求外部 user-agent；宿主可读凭据） |
| 外部浏览器 + 文件导入 | 推荐通用降级 |
| 自动发现/轮换镜像 | 拒绝 |

配额/限速应为一等状态（`RateLimited{retry_after}`）；下载链接按短期票据处理（`expires_at`，不持久化、不写日志）；EPUB/PDF 校验魔数/ZIP/DRM，拒加密不破解。

## 7. 证据来源（ kept ）

- Internet Archive：zh.z-lib.by 首页 2026-07-17、结果页 2025-09-25、详情页 2025-09-25、robots 2025-12-03、/tos 2025-09-25、/search.xml 2025-07-30。
- urlscan.io 2026-09-18；xpaling 2026-11-25；robots.jeka.by 2026-12-17（503 交叉验证）。
- LibTalk 官方身份回复（无公开 OPDS）；heartleo/zlib docs/eapi.md、docs/opds.md。
- Z-Library FAQ（z-lib.im/faq）、Terms（z-lib.im/terms）。
- U.S. DOJ 2022-11-16；SNE 2024-09-12；Arcom 2024-1019；TorrentFreak 2024-09-13、2023-05-11；The Hindu；Heise。
- Cloudflare Challenges 文档（supported browsers / how challenges work）；RFC 8252；AWS presigned URL 文档。
- Project Gutenberg robot_access / offline_catalogs；Open Library developers/api；Standard Ebooks feeds；Google Books terms。

**缺失证据**：当前实时 DOM/robots/配额/验证码阈值未直接取得（503）；`z-lib.by` 官方身份未确认；法律结论需按法域判断，本文非法律意见。

## 2026-12-18 复核（M2 落地前实测）

本节追加于原文之后，**保留上述全部内容与结论**。§5 中「Project Gutenberg 开放公版 OPDS / 搜索 OPDS 可用」的判断已被下述实测推翻，M2 以本节为准。

### 实测记录（2026-12-18，本机直连，无登录）

| 对象 | 实测结果 |
|---|---|
| `https://www.gutenberg.org/robots.txt` | `User-agent: *` 下 **`Disallow: /ebooks/search`**（覆盖 `/ebooks/search.opds/`） |
| `https://www.gutenberg.org/policy/robot_access.html` | 原文：「The Project Gutenberg website is intended for human users only. Any perceived use of automated tools to access the Project Gutenberg website will result in a temporary or permanent block of your IP address. The only exceptions to this rule are below.」例外仅：镜像、`wget -w 2 -m -H "…/robot/harvest?filetypes[]=…"`、**catalog data（machine-readable，granted to the public domain）** |
| `https://www.gutenberg.org/ebooks/offline_catalogs.html` | 机器可读目录入口为 `/cache/epub/feeds/pg_catalog.csv`；OPDS 与 RDF 变体未列为可用的机器可读目录（RDF 实测 404） |
| `https://www.gutenberg.org/cache/epub/feeds/pg_catalog.csv` | HTTP **200**，`content-type: text/csv`，`Content-Length: 21290329`，`last-modified: Sun, 08 Nov 2026` |
| `https://www.gutenberg.org/ebooks/11.opds` | **302** 跳转（未跟随、未取正文）；不在允许请求集合内 |
| `https://www.gutenberg.org/ebooks/11.epub3.images` | **302** 跳转（未跟随、未取正文）；不在允许请求集合内 |
| `https://zh.wikisource.org/w/api.php?action=query&list=search&format=json` | HTTP **200**，返回 JSON |
| `https://openlibrary.org/search.json` | HTTP **200**（仅元数据） |

### 明确结论：PG OPDS 搜索不可程序化使用

- PG 的 `robots.txt` 显式禁止 `/ebooks/search`（含 `/ebooks/search.opds/`），且 `robot_access.html` 将站点定位为**仅供人类用户**、对自动化访问以封 IP 处置；例外只有镜像、`robot/harvest` 与**授于公共领域的机器可读目录数据**。
- 因此**「用 OPDS 搜索 + 拿单书文件」在 PG 上不可程序化使用**：`/ebooks/search*`、`/ebooks/{id}.opds`、`/ebooks/{id}.epub*`、`/cache/epub/{id}/*` 均不请求（302 行为本身也不作为可用性证据，仅记录）。
- 这与 M1 任务书「仅接文档化官方接口：Project Gutenberg OPDS / 元数据」的表述冲突，已在 [DESIGN §3.4.11](../DESIGN.md) 与 [INTEGRATION §0.1](ONLINE_BOOKS_INTEGRATION.md) 中**如实收窄**，未美化。

### 替代方案（M2 实际采用）

1. **PG 仅用目录数据 + 外部浏览器**：拉取并本地缓存公共领域机器可读目录 `pg_catalog.csv`（登记来源 / 日期 / 许可 / SHA-256 / 商标），search / detail 在**本地**完成；取书一律 `ExternalBrowser { url: "https://www.gutenberg.org/ebooks/{id}", reason }`，由用户自行在浏览器下载后导入。
2. **中文维基文库**：走官方 MediaWiki API（`list=search`、`prop=info|extracts`、`action=parse` 或 `Special:Export`），本地转 EPUB；许可与署名写入 provenance。
3. **Open Library**：仅元数据（1 req/s），取书返回 `Unavailable` / `ExternalBrowser`。
4. **用户自建 OPDS**：Calibre-Web / Komga / Kavita，按用户配置的 feed 走既有 OPDS 解析。
5. **本地导入**：用户已合法持有的 EPUB / PDF / TXT。

**新增未决项**：Wikimedia 与 Open Library 的 User-Agent 政策要求 UA 带可联系到人的方式；本项目尚无公开仓库地址与联系邮箱。默认 UA 保持诚实（`GlowReading/2.1 (+local desktop client)`），**不得编造**地址或邮箱，联系方式待项目方提供。
