# 微光阅读 · M2 书海 — 交接文档（新会话入口）

**日期** 2026-12-20　**状态**：M2 书海 + 未决项收口全部落地；Rust/e2e/契约门禁全绿；web 套件在当前高负载环境下不稳定（详见 §3.1）。
**用途**：给**全新上下文**的会话使用。先读本文件，再按需读下面的「权威文件」。

---

## 0. 必读：仓库状态与并行会话

- **HEAD 已被并行会话推进**：本会话始于 `1b570e5`，现在 HEAD 是 `af31533`（2026-12-20 21:08）。
  并行会话在 **`e881500`（2026-12-18 21:17，checkpoint: online book discovery (M2) + healing-reading audit batch）**
  提交了本会话的 M2 成果，此后继续做了 token drift gate、tts wire、palette 修复、reader 稳定性修复等。
  → **M2 主体已入库**；本会话的**未决项收口**仍是**未提交**的工作区改动（见 §2.3）。
- **工作区有未提交改动**，且**不全是本会话的**。→ **禁止** `git stash/reset/checkout/clean/add -A`；
  **禁止**不带 `--check` 的 `cargo fmt`（会重写他人文件），只用 `cargo fmt -p <自己的包>`。
- 先跑 `git status --short` 与 `git log --oneline -5` 确认当前基线，**不要假设** HEAD 未动。

---

## 0.1 一句话现状

「书海（在线找书 → 下载 → 阅读）」已作为找书第 5 标签落地生产；合规来源限定为
**中文维基文库官方 MediaWiki API**、**Project Gutenberg 公共领域机器可读目录**、**Open Library 元数据**、
**用户自建 OPDS**；**不接入 Z-Library 及任何镜像**。

---

## 1. 权威文件（按此顺序读）

| 文件 | 作用 |
|---|---|
| `docs/ONLINE_BOOKS_DESIGN.md` | M1 原型规格（IA / 令牌 / 状态机 / 无障碍 / 来源透明） |
| `docs/ONLINE_BOOKS_INTEGRATION.md` | 生产蓝图 + **§0 M2 实施修订**（Provider 契约 / 加固 / 落点 / 门禁） |
| `docs/ONLINE_BOOKS_RESEARCH.md` | Z-Library 结论 + **2026-12-18 复核**（PG robots/robot_access 实测证据） |
| `docs/ONLINE_BOOKS_COUNCIL.md` | M1 九轮三方共识 |
| `DESIGN.md` | **v2.4** 生产视觉/交互 SSOT；**§3.4「书海 · 在线找书」是本功能 SSOT** |
| `docs/UI_TRIAGE_CONTRACT.md` | 34 项非回归 + **§5 书海非回归项 S-01…S-17** |
| `docs/ROADMAP.md` §8 | M2 门禁清单与未决项 |
| `target/m2-brief.md` | 本次会话的侦察落点地图 + 全 lane 共享约束（`target/` 已 gitignore，可能被清理；关键结论已写进 docs） |

---

## 2. 代码落点地图

### core（`crates/core/**`）
- `online.rs`（约 4.5k 行）：门禁常量 + Provider 契约（**同步阻塞** trait）+ `ProviderRegistry` 白名单 +
  `TokenBucket` / `CircuitBreaker` / `TtlCache` + 4 个 provider + 顶层 API
  （`search_all` / `detail` / `resolve_download` / `fetch_ready_ticket` / `fetch_ready_ticket_in` / `health_all`）。
- `netguard.rs`（约 1.7k 行）：`validate_remote_url` / `NetworkPolicy::{Production, DevLoopback, UserFeed}` /
  `guarded_get`（逐跳重验 + 流式 `take(MAX+1)` + Content-Type + 魔数 + DRM 拒收）/
  `ip_is_blocked` / `ip_is_always_blocked` / `ip_is_private_network` / `ip_is_fake_ip` /
  `system_proxy_configured` / `trust_proxy_dns`。
- `model.rs`：`BookSource`（provenance）、`Book.source`、`OpdsFeedConfig.{acknowledged, extra_download_hosts}`、
  `SyncSettings.include_unverified_sources`。**`CURRENT_STATE_VERSION` 仍为 2**。
- `library.rs`：`Store::import_epub_bytes_with_source`（旧 `import_epub_bytes_tagged` 签名零变化）。
- `store.rs`：`add_opds_feed`（恒定拒绝）/ `add_opds_feed_acknowledged` / `add_opds_feed_acknowledged_with_hosts`。
- `sync.rs` / `diagnostics.rs`：`SyncSnapshot::from_state` 默认排除 `source.is_some() && !source.verified`；
  开关打开后纳入。备份复用同一 snapshot。
- `opds.rs` / `clipper.rs`：走加固通道（`*_with_policy` 变体；默认 `Production`）。

### desktop（`crates/desktop/src/app/**`）
- `mod.rs`：`ShelfTab::Online`（第 5 位）、`Action::Online*`、`handle_escape` 书海层、`online_*` 状态字段。
- `shelf.rs`：`study_tabs`（5 项可聚焦 + roving + `aria_label`）、`shelf_online_view()`、
  `shelf_opds_view()`（含合规确认勾选框 + 额外下载主机输入框）、书卡来源徽标。
- `features.rs`：`perform_feature` online 段、`tick_features` 轮询（`search_id` 过期丢弃）、
  `finish_online_download`（provenance + **仅 `open_now` 才 `open()`**）、设置卡里的同步 opt-in 开关。
- `modals.rs`：命令面板「书房 · 打开书海」+ 来源笺（Z-Library 仅不可聚焦纯文本）。
- `tests.rs`：`online_*` 系列用例（见 §4）。

### e2e / scripts
- `e2e/tests/online_e2e.rs`（14 用例：正向闭环 + challenge/403/429/私网跳转/第 4 跳/非 HTTPS/流式超限/
  伪装 Content-Type/魔数/DRM/zip bomb/上游变更/硬禁用/重启恢复）。
- `scripts/cua-online-walkthrough.md` + `scripts/cua-online-notes.template.md`（真机 CUA 走查脚本与记录模板）。

---

### 2.3 本会话**未提交**的改动（未决项收口，待提交/评审）

`git status --short` 当前列出：

```
 M CHANGELOG.md
 M crates/core/src/model.rs            # OpdsFeedConfig.extra_download_hosts / SyncSettings.include_unverified_sources
 M crates/core/src/netguard.rs         # trust_proxy_dns / ip_is_fake_ip IPv6 对齐
 M crates/core/src/online.rs           # locale 双语 / with_contact / fetch_ready_ticket_in / 维基文库降噪
 M crates/core/src/opds.rs
 M crates/core/src/store.rs            # add_opds_feed_acknowledged_with_hosts
 M crates/core/src/sync.rs             # from_state 尊重 include_unverified_sources
 M crates/desktop/src/app/features.rs  # 检索取消 / 同步 opt-in / 额外主机 / 联系方式读写
 M crates/desktop/src/app/mod.rs       # OnlineCancelSearch / SaveOnlineContact / ToggleSyncUnverifiedSources
 M crates/desktop/src/app/modals.rs    # 命令面板条目
 M crates/desktop/src/app/shelf.rs     # 唯一主操作 / 检索首跳说明 / 触控 min_w
 M crates/desktop/src/app/tests.rs     # +5 个 ui-test
 M crates/desktop/src/app/themes_view.rs  # 设置项 UI
 M docs/UI_TRIAGE_CONTRACT.md          # S-14…S-17
 M e2e/tests/online_e2e.rs             # 最小编译修补（extra_download_hosts: Vec::new()）
?? docs/M2_HANDOFF.md                  # 本文件
```

（Lane G 对 `DESIGN.md` / `docs/ROADMAP.md` / `docs/ONLINE_BOOKS_INTEGRATION.md` 的修改已被并行会话提交，
内容已核实存在：`GLOW_TRUST_PROXY_DNS` / 代理 DNS 信任开关 / `fetch_ready_ticket_in` / 额外下载主机 / S-14…S-17。）

---

## 3. 门禁（一条都不能少，全部 exit 0）

```bash
cargo fmt --all -- --check
cargo test -p glow-core --all-features --locked
cargo test -p glow-mobile-ffi --locked
cargo test -p glow-reading --features ui-test --locked      # 先 cd web && npm run build
cargo test -p glow-e2e --locked
cargo run -p glow-core --example export_bridge -- web/src/bridge.generated.ts && git diff --exit-code -- web/src/bridge.generated.ts
cd web && npm ci && npm run build && npm test
cd web && npm run prototype:verify:online && npm run prototype:verify
task smoke:win        # 或 powershell -File scripts/smoke-windows.ps1
```

**并行会话新增的门禁（本会话改动后已复跑通过，exit 0）**：
```bash
node scripts/check-contrast.mjs      # WCAG 2.2 对比度门禁：218 pairs / 9 spaces / 0 failing
node scripts/check-token-drift.mjs   # 手写 Rust 颜色常量 vs design/tokens/glow.tokens.json：70 槽位 / 0 漂移
```
`Taskfile.yml` 里还新增了 `task test:a11y`（axe-core）与 `task test:visual`（视觉基线）；
`task test:web` 已收窄为 `--project=reader --project=radio-webgl --project=radio-fallback`。

**最近一次全绿记录**：`target/m2-final-gate3.log`（Rust 侧）、`target/m2-gate-web3.log`（web + 原型）。
计数：core **189** / ffi **5** / ui **165** / e2e **34**（`online_e2e`=14）/ bridge diff **0** /
`check:contrast` **0** / `check:tokens` **0** / 原型 **28 + 34**。

### 3.1 web 套件在当前环境下不稳定（**不是本会话改动导致**）

本会话**没有改动 `web/src/**` 或 `web/tests/**`**（`git status --short web/` 为空）。
在机器高负载 + 并行会话同时改 web/radio 代码的情况下，连续三次全量 `npm test` 各出现不同用例失败：

| 运行 | 结果 | 失败用例 |
|---|---|---|
| `target/m2-gate-web3.log` | 71 passed | — |
| `target/m2-gate-web4.log` | 70 passed / 1 failed | reader locate pulse 时序（1619ms vs ≤1600ms 预算） |
| `target/m2-gate-web5.log` | 70 passed / 1 failed | reader short-chapter ch4 定位 |
| `target/m2-gate-web6.log` | 68 passed / 3 failed | reader miyazaki themes / reader short-chapter ch4 / radio-webgl P1-13 |

单独复跑 `target/m2-rerun-pulse.log`、`target/m2-rerun-ch4.log` **均通过**。
→ 新会话接手后，请在**机器负载较低**时重跑 `task test:web` 确认；若仍失败，先查并行会话对
`web/src/reader.ts` / `web/src/radio/**` 的改动，**不要**把它归因于书海。

---

## 4. 已验证的真机证据

`target/cua-online/notes.md` + `target/cua-online/shots/*.png`
（真实窗口 + 真实互联网；断网项用「代理指向不可达端口」**模拟**，非物理断网）。
走通：找书 → 书海 → 搜索 → 信笺（provenance 含可重算 SHA-256）→ 下载 → 收书篓 → 立即阅读 →
翻章 → 返回 → Esc 还焦 → 书卡来源徽标 → 重启 → 接着读恢复 → 断网中文降级。
磁盘 `books/<id>/book.epub` 存在；`glow.db` 的 `json_extract(book_json,'$.source.kind')='online'`；
既有书 `source=null` 零回归；`state.version=2`。

**未在真机验证**：划线（CUA 在 Windows 不支持 `selectText`）。

---

## 5. 环境坑（务必先知道）

1. **工作区有未提交改动**（与书海无关的阅读时长/本地化/a11y 基线 + M1 原型 + 4 份 `ONLINE_BOOKS_*.md`）。
   → **禁止** `git stash/reset/checkout/clean/add -A`；**禁止**不带 `--check` 的 `cargo fmt`（会重写他人文件），
   只用 `cargo fmt -p <自己的包>`。
2. **`target/debug/glow-reading.exe` 与 `target/release/glow-reading.exe` 被本会话开始前就存在的旧实例占用**，
   常规 `cargo build -p glow-reading` 会在链接复制阶段报 `拒绝访问 (os error 5)`。
   → 用独立 target dir：`cargo build -p glow-reading --features smoke-test --locked --target-dir target/smoke-build`
   （本次已建好，约 16 GB）。**不要杀用户的进程**。
3. 机器启用了系统代理（Clash Verge，registry `ProxyEnable=1`、`ProxyServer=127.0.0.1:7897`），
   fake-IP 把公网域名解析到 `198.18.0.0/15`。加固**只在「已配置代理 且 解析结果落在 fake-IP 段」时放行**；
   私网/环回/链路本地/元数据在开代理时仍无条件拒绝。
4. 外网可达：gutenberg / zh.wikisource / openlibrary 均 200。

---

## 6. 硬边界（不可违反）

- 不接入 Z-Library 及任何镜像；不抓 HTML、不绕验证码/Cloudflare、不存第三方 Cookie、不破 DRM、不做镜像自动发现。
- **Bridge v1 冻结**：不改 `crates/core/src/bridge.rs` 枚举/字段、不改 `web/src/bridge.generated.ts`、
  不在 `web/src/reader.ts` 加网络请求。
- 不升 `CURRENT_STATE_VERSION`、不改 SQLite 表 / `SCHEMA_VERSION`。
- 未核验来源的书**默认**不进 E2EE 同步与备份（现已有显式 opt-in 开关，默认关）。
- 书房首屏 ≤6；书海只在「找书展开」后出现；不新增侧栏项 / 视觉令牌 / 强调色；圆角 6–8px；
  书海页 **0 FPS**（禁止任何持续帧请求）。
- 门禁：未完成加固 **且** `DESIGN.md` 首行未达 `v2.4` 时，在线搜索/下载在命令层硬禁用并返回中文错误
  （`core::online::ONLINE_HARDENING_COMPLETE` + `DESIGN_SSOT_VERSION`，有负向单测）。

---

## 7. 仍需项目方 / 用户决策的事项

1. **公开联系方式**：Wikimedia 与 Open Library 的 UA 政策要求 UA 带可联系方式；项目无公开仓库/邮箱。
   现在可在设置里填「在线书源联系邮箱或网址（可选）」，**默认留空、绝不编造**。
   → 若要合规使用这两家接口，需项目方提供公开联系邮箱或仓库 URL 并写入默认配置/文档。
2. **代理 `fake-ip-range` 配成私网段**时仍会被拒（宁可误拒）；已提供显式环境变量开关
   `GLOW_TRUST_PROXY_DNS=1`（默认关），但没有 UI 开关。

---

## 8. 建议的后续任务（按优先级）

1. **真机复验本轮新增设置项**（UA 联系方式、额外下载主机、同步 opt-in、检索取消、单一主操作）——
   本轮只有 ui-test 覆盖，没有真机 CUA 证据。
2. **维基文库检索降噪再评估**：本轮做了「像书优先排序 + 非书籍条目标记」，真机实测「桃花源记」
   真正的《桃花源記》仍可能不在首位；建议补条目类型过滤（Category / namespace）或「只看典籍」筛选。
3. **e2e 补维基文库检索用例**（当前 e2e 无 `list=search` 断言），按新的排序/标记规则书写。
4. **检索首跳体验**：gutenberg 首次需流式拉 21 MB 目录（约 20–40 秒），已有说明文案与取消；
   可考虑后台预取或增量索引。
5. **i18n 收尾**：`netguard.rs` 的错误串仍为中文-only（模块顶部注释已说明该边界）；
   可评估把 locale 透传进 `netguard`。
6. **自建 OPDS 跨主机**：现支持「额外下载主机」白名单；可评估在 UI 里支持按书源查看/编辑已登记主机。
7. **强制色 / 高对比**：纯 GPUI 壳无 CSS 强制色实现（全仓 0 命中），DESIGN §3.4.9 的措辞已在第二轮被
   标为「预存 SSOT 缺口」；建议改写为原生壳事实或补原生高对比支持。
8. **`fetch_ready_ticket` 纵深防御**：已有 `fetch_ready_ticket_in`；可让 desktop/e2e 全部改用带 registry 的变体。
