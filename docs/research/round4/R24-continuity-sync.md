# R24 · 跨设备连续性、本地优先与数据主权（第四轮增量）

> 口径：本轮只写**比 R20（第三轮）更新的事实、更细的数字、没被覆盖的角度、可直接落地的规格**。R20 已写过的 Obsidian 四态图标 / 冲突副本命名、Syncthing 冲突副本、1Password Emergency Kit、Proton 恢复短语、微信读书 Skill 字段、Readwise Kindle 截断、Notion 导出坑、Goodreads CSV 列、Simplenote 不去重、Nextcloud 完整性四分类、SQLite PRAGMA 一律不复述；R20 标「待核实」的条目本轮核实结果写在「矛盾与缺口」。
> **检索限制（如实记录）**：本轮 `web_search` 的 Exa provider 全程 HTTP 429（免费额度耗尽），`tavily` 无 key（`Tavily API key not found`），因此**本轮零「搜索发现型」证据**，全部结论来自 `fetch_content` 直取已知权威 URL（官方文档站 / 官方仓库 / GitHub REST API / crates.io API / arXiv）。`source_check` 因无可用检索后端**未使用**，没有独立二次校验；关键数字均在正文标注来源与置信度。抓取失败并已放弃的 URL：Signal 支持中心备份页（403）、Amazon 帮助页 nodeId=201376400（403）、`drafts.opds.io/opds-2.0`（404，改用 `specs.opds.io`）、`miniflux.app/docs/integration.html`（404，改用 `/docs/integrations.html`）、`github.com/koreader/kosync` 与 `raw…/kosync/main/README.md`（404，改用 `koreader/koreader-sync-server`）、`plugins/progresssync.koplugin/main.lua`（404，未取得插件源码）。
> 只读纪律：本轮只读代码与文档，**未修改仓库任何文件**（除本报告）。行号为只读浏览时的近似定位，均附函数名以便复核。

## 摘要（5 条，可执行）

1. **「位置」必须从「谁更新」改成「谁更远 + 是否回退」两件事，并且回退必须显式。** KOReader 生态用八年时间踩出的最贵的一个坑是：服务端/客户端一旦退化成「按百分比比较」，**较新的、但更靠前的位置会被判为「倒退」并被静默丢弃**（kosync-conformance SPEC §9.1，2026-09-21 实测）。微光 `remote_book_is_newer` 恰好是同一形状（`updated_at` → 进度兜底），因此「在 B 设备重读前面章节」这一最常见的连续性场景今天会静默丢位置。落点：`crates/core/src/sync.rs`。
2. **同步的「未读过」与「出错」必须可区分。** kosync 的一致性规范要求**未知文档返回 `200 {}` 而不是 404**，客户端靠「没有 `percentage` 字段」判断「这本还没读过」；被调查的服务器里有两台返回 404/502，结果把「新书」渲染成「同步错误」。微光的 `github_get_snapshot` 把 404 当「无远端」是对的，但书籍文件路径与快照路径共用同一套错误文案，用户无法区分「远端还没有」与「远端坏了」。
3. **失败重试必须有终止条件。** KOReader 客户端会**把任何非 401 的失败推送排队重试四周**——一个永久性错误（400/500）会变成一个月的重试循环。微光相反：只有「请再点一次」，没有队列也没有终止条件。两端都该学：微光需要**有界重试 + 永久错误分类**，KOReader 的教训是**错误码必须能表达「别再试了」**。
4. **口令加密不需要为后量子做任何事——这条可以直接写进加密说明页，替用户关掉一个焦虑。** age v1.4.0（2026-12-01，标题即「post-quantum by default」）与官方 `pq-warning` 页明确：**口令加密的文件（`age -p`）已经是后量子安全的，无需任何动作**；需要动作的只有非对称旧密钥。微光的 `PBKDF2-HMAC-SHA256 + AES-256-GCM` 属于对称口令方案，**不在这次迁移范围内**。
5. **导出现在是「给人看的」，不是「能拿回来的」。** 现有三种导出（单书 Markdown、Obsidian Vault、Notion 书单 CSV）都不含 CFI / 位置 / 划线 ID，**没有任何一条能回导**；KOReader 的导出器把「本地 JSON / HTML / Markdown / TXT + 远端 Joplin / Readwise / Nextcloud Notes」做成了可选项清单并支持「本书 / 全库」两种范围。补一份**可回导的 JSON** 与**逐条划线 CSV** 是本轮性价比最高的可携带性增量。

## 关键发现

### A. 位置与进度的跨设备语义（连续性规格的证据基础）

1. **KOReader Progress sync 的语义边界非常窄，且是刻意的**：账号制（在一台设备注册、其它设备登录同一账号）；勾选 Auto sync 后**在文档打开与关闭时各同步一次**，另有手动 Sync now；「Document matching method」可选 **Binary（默认，保证只有完全相同的文件才同步进度）** 或 **Filename**；**插件不发送文件名、也不发送任何文件内容**，传输仅走 HTTPS；**两台设备都必须各自持有这本书的副本**。
   - 来源：<https://github.com/koreader/koreader/wiki/Progress-sync>｜证据类型：官方文档｜置信度：高
   - 落地要点：微光的 `book.id` 是 64 位哈希（按内容），已经等价于 Binary 匹配；但**「另一台设备必须先有书」这一前提没有在界面上说过**——`books_failed` 之外没有「远端有书名、无正文」的状态。

2. **KOReader 官方同步服务器的数据模型是「每文档一条记录 + 取最远进度」**：服务器**不存文件名与文件内容**，用 32 位 MD5 串标识同一文档，并**保留该文档的 furthest reading progress**；Redis 键形态为 `user:<user>:document:<md5>:percentage` → `"0.31879884821061"`、`:progress` → `"/body/DocFragment[20]/body/p[22]/img.0"`、`:device` → `"PocketBook"`；账号鉴权键 `user:<user>:key` → MD5。
   - 来源：<https://github.com/koreader/koreader-sync-server>（README）｜证据类型：一手源码（官方仓库）｜置信度：高
   - 落地要点：**「最远进度」是一条可解释的规则**（不需要时间戳，也不怕时钟漂移）；`device` 只是标签，不参与鉴权，也不是设备身份。

3. **kosync 协议终于有了成文规范 + 一致性验证器（第三方，CC0），并给出五个「静默丢位置」的实测教训**（实测日期 2026-09-21；参考实现 `koreader/kosync:latest` 49 项通过 / MUST 失败 0 / SHOULD 失败 2，判定 conformant；`pid1/tsundoku` 47 / 0 / 2）：
   - **未知文档必须返回 `200 {}`，不是 404**——客户端靠「没有 `percentage` 字段」判断「未读过」；被调查的两台服务器返回 404 与 502，把新书渲染成同步错误。
   - **文档哈希取 12 个采样且第一个偏移是 0**（循环 `i = -1..10`，`lshift(1024, -2)` 溢出为 0 而非 256）；一台实现取 11 个采样，**在 ≥1 GiB 的每个文件上都与参考实现分叉**。
   - **`POST /users/create` 里的 `password` 已经是 MD5**，服务器再哈希一次会导致账号永远登不上。
   - **GET 省略 `timestamp` 会反转默认同步策略**：强制走百分比比较，于是「较新但更靠前的位置」被判为倒退，而**倒退同步默认关闭 → 位置被静默丢弃**（SPEC §9.1）。
   - **任何非 401 的失败推送都会被客户端排队重试四周**；把永久错误报成 400/500 会变成一个月的重试循环。
   - 参考实现自身有一个缺陷：`PUT` 接受任意文档 id，而 `GET` 只路由 `[A-Za-z0-9_]+`，**含连字符或点的 id 存得进、读不出**；上游 master 已修（`d941a63`，`PUT` 改为 403/2007），但**尚无带标签的发布或 Docker 镜像**。
   - 生态规模：**至少九个独立重实现**，规范点名的有 `crosspoint-reader/crosspoint-sync`、`Cmooon/kosync`、`nperez0111/koreader-sync`、`jberlyn/kosync-dotnet`、`Kareadita/Kavita`、`crocodilestick/calibre-web-automated`、`readest/readest`。
   - 来源：<https://github.com/pid1/kosync-conformance>（README / SPEC.md 摘要）｜证据类型：一手源码（第三方规范，附实测表）｜置信度：高（实测表）／中（对「客户端如何表现」的描述为观测性而非规范性，仓库自述「参考实现与规范冲突时以参考实现为准」）
   - 落地要点：这是本轮**唯一一份把「跨设备位置为什么会悄悄丢」写成可验证条款**的材料；微光应把其中三条（未读 vs 出错、回退显式、重试有界）直接写进规格。

4. **kosync-conformance 的许可边界对微光（MIT）很关键**：`SPEC.md` 与 `vectors/vectors.json` 为 **CC0-1.0**（可自由复制进任何代码库，无署名义务）；`verify.mjs` / `vectors/check.mjs` 为 **BSD-3-Clause**（可 vendor 测试）；但 `vectors/samples.lua` 是 **AGPL-3.0-or-later**（逐字转写自 KOReader `frontend/util.lua` 的 `util.partialMD5`，KOReader 本体 AGPL-3.0）。规范正文里引用的代码片段仍按原许可（KOReader / koreader-sync-server 为 AGPL-3.0，ostinelli/gin 为 MIT）。
   - 来源：同上（README「Licence」节）｜证据类型：一手源码｜置信度：高
   - 落地要点：**要复用 KOSync 文档指纹算法，只能依据 CC0 的 SPEC + vectors 自行实现，不得拷贝 `samples.lua` 或 KOReader 源码**；验证器本身**会往服务器写合成文档 id**（不是只读），且**永不探测 `DELETE /users/me`**。

5. **Kavita v0.9.2（2026-12-17）把「原生 Kobo 同步」做成了一等能力**：版本名即「Kobo Sync Support and Massive Scanner Improvements」；实现方式是让用户改一行 Kobo 配置指向自己的服务器，书籍直接出现在设备上并**回报进度**；Kavita 侧允许同步 **libraries / collections / reading lists**，并**自动双向同步批注（annotations 2 way sync）**。
   - 来源：<https://github.com/Kareadita/Kavita/releases/tag/v0.9.2>（同 <https://api.github.com/repos/Kareadita/Kavita/releases/tags/v0.9.2>）｜证据类型：一手源码（官方发布说明）｜置信度：高（版本与日期）／中（功能细节为发布说明自述，未见规范文档）
   - 落地要点：**「进度 + 批注」被拆成两条独立通道**（进度走设备原生回报，批注走双向同步），这是目前自托管阅读器里最完整的连续性形态；微光若做「只同步批注、进度各设备独立」的中间态，反而比现状更诚实。

6. **Audiobookshelf v3.0.0（2026-12-20）/ v3.0.1（2026-12-22）是本季度最值得警惕的同步安全案例**：破坏性变更「**移除 legacy auth tokens，改用 API keys**」；修复项里有一条「**Local session sync not checking that the user can access the item's library**」，以及「非 root 用户可以删除 root API keys」「socket 事件只发给有权访问它们的用户」。
   - 来源：<https://api.github.com/repos/advplyr/audiobookshelf/releases/tags/v3.0.0>｜证据类型：一手源码（官方发布说明）｜置信度：高
   - 落地要点：**「会话/进度同步」是权限校验最容易被漏掉的一条路径**。微光当前同步凭据是用户的 GitHub PAT（权限面由 GitHub 决定），但**本地同步盘模式没有任何鉴权与归属校验**——共享目录里的快照任何进程都能改。

7. **Joplin 的推送/拉取节奏是不对称的，并且官方把冲突归因于此**：改动后**几秒内上传**，但**下载按固定间隔（几分钟，配置页可调）**；官方建议「编辑前先同步、编辑完再同步」，并说明离线一段时间再同步、或网络中断导致同步从头重来，都会产生冲突。
   - 来源：<https://joplinapp.org/help/apps/conflict>｜证据类型：官方文档｜置信度：高
   - 落地要点：微光是**手动单次「拉→合→推」**，节奏比 Joplin 更保守（冲突更少），但也意味着**用户永远不知道「我这次改动什么时候到另一台设备」**——这正是 R20 S1 状态位要解决的问题。

### B. 冲突、合并与墓碑

8. **Joplin 的冲突模型是「远端赢 + 本地进冲突笔记本 + 可回滚」**：检测到冲突时**新建一个 Conflict 笔记本并把本地版本复制进去，然后远端版本覆盖本地**；用户比对后手工合并；若确认本地某版更好，走 **Note Properties → Previous versions of this note → 选版本 → Restore**；官方另指一个社区冲突解决插件。文档还给出「不记得上次失败同步后改了什么」的十步手工合并流程（外部 diff 工具）。
   - 来源：<https://joplinapp.org/help/apps/conflict>｜证据类型：官方文档｜置信度：高
   - 落地要点：**「冲突笔记本」是最低成本的冲突容器**——它不要求逐字段 diff、不要求新控件、只需要一个可被检索的集合；微光可以把它映射为「设置 → 同步与备份 → 冲突（n）」，条目即副本。

9. **Joplin 的 E2EE 启用流程是「单机建主密钥 → 同步分发 → 逐台启用」**：必须先在一台设备（建议桌面）启用并创建由口令保护的 Master Key，同步完成后其它设备在同步时**收到主密钥并要求输入口令**，随后自动启用；**明确禁止多台设备并行启用**（会产生多把密钥，虽被支持但多半不是用户想要的）；关闭时也要逐台进行；口令**出于安全原因不可恢复**。
   - 来源：<https://joplinapp.org/help/apps/sync/e2ee>｜证据类型：官方文档｜置信度：高
   - 落地要点：微光是「全端共享一句口令」，没有主密钥对象，因此**「换密钥」只能等于「重建同步位置」**——这一点必须在界面上说清（R20 已提，本轮补 Joplin 的对照：有人把「多把密钥」做成被支持的状态，微光连这个都没有）。

10. **Joplin 的同步后端是「文件系统抽象 + 可换驱动」**：Joplin Cloud、Nextcloud、S3、WebDAV、Dropbox、OneDrive、**本地文件系统**；内容变更后应用在后台自动同步；终端客户端可 `joplin sync` 配合 cron（文档示例 `*/30 * * * *`）。
    - 来源：<https://joplinapp.org/help/apps/sync/>｜证据类型：官方文档｜置信度：高
    - 落地要点：**「本地目录」被当作一等后端**（微光已有 folder 模式，方向正确）；缺的是**后台定时同步与可解释的间隔**。

11. **GitHub Contents API 的并发语义（微光 409 的权威依据）**：`PUT /repos/{owner}/{repo}/contents/{path}` 更新文件时**必须带 `sha`（被替换文件的 blob SHA）**；`PUT` 与 `DELETE` 的状态码表都列了 **409 Conflict**；官方明确「**并行使用创建/更新与删除端点会冲突报错，必须串行**」；`committer` 缺 `name`/`email` 会得到 **422**；经典 PAT 需要 `repo` scope；响应里同时回 `content.sha` 与 `commit.sha`。
    - 来源：<https://docs.github.com/en/rest/repos/contents>｜证据类型：官方文档｜置信度：高
    - 落地要点：微光已经正确地「有 sha 才带 sha」（`github_put_file`），但**书籍文件上传一律 `sha: None`**——等于放弃了书籍文件的并发保护；且 `folder` 模式完全没有等价 CAS。

12. **CRDT 路线在 2026 下半年有两个新事实，但都不构成「现在就换」的理由**：
    - Automerge JS **3.6.0（2026-12-18）** 新增实验性 **attested 模式**（用 Ed25519 对历史签名与验签，`insertSignatures` / `signingRequests` / `hasUnpublishedChanges`）、**author masking**（`maskAuthor` / `revealAuthor` / `isAuthorMasked`，被遮蔽的改动仍会存储与同步）与 **ViewPoint**（`view` / `diff` / `diffPath` 接受 `Heads | ViewPoint`）；attested 文档**拒绝 `generateSyncMessage` / `receiveSyncMessage`** 与历史 clone。
      - 来源：<https://github.com/automerge/automerge/releases/tag/js/automerge-3.6.0>｜证据类型：一手源码（官方发布说明）｜置信度：高
    - **Eg-walker**（Kleppmann 等，arXiv 2409.14252，EuroSys 2025 接收）：相比现有 CRDT **稳态内存低一个数量级、从磁盘加载快若干数量级**，相比 OT **合并长时间离线分支快若干数量级**，可用于无中心服务器的 P2P。
      - 来源：<https://arxiv.org/abs/2409.14252>｜证据类型：一手（论文摘要）｜置信度：高（摘要所述）／低（对微光是否划算为推断）
    - 研究者推断：微光的合并对象是**结构化记录（书目/划线/手账）而非自由文本**，且冲突面只有四类；引入 CRDT 的收益（免冲突）远小于成本（快照格式、桥接、备份、迁移全部要动）。**attested 模式唯一值得记住的是「可验证的变更历史」这个产品概念**（P2）。

13. **Syncthing 的 2.x 线在 2026-12 仍在演进**：v2.2.0（2026-12-08）、v2.2.1-rc.1（2026-12-19）。R20 已详述其冲突副本与扫描参数，本轮不重复。
    - 来源：<https://api.github.com/repos/syncthing/syncthing/releases?per_page=3>｜证据类型：一手源码（GitHub API）｜置信度：高（版本与日期）／低（未读本版变更说明）

### C. 密钥、设备身份与撤销

14. **age v1.4.0（2026-12-01）「post-quantum by default」，并给出可抄的迁移话术**：`age-keygen` 默认生成后量子密钥，`age` 对任何旧非 PQ 密钥**告警**；官方明说「**用旧密钥加密的文件可能在未来被追溯解密，且比多数人预期的更早**」；未来版本将**阻止**用旧非 PQ 密钥加密；环境变量 `AGE_PQC_REQUIRED` 可取 `ALLOW_ONLY_DECRYPT`（未来默认）、`YES`（连解密也拦）、`ALLOW_INSECURE`（当前默认），`AGE_PQC_WARNINGS` 可取 `SILENCE_I_KNOW_ITS_NOT_SAFE` / `VERBOSE`；安全前缀为 `age1pq1…` / `AGE-SECRET-KEY-PQ-1…` / `age1tagpq1…`；**「加密到 SSH 密钥」这条路被正式宣告结束**。
    - 来源：<https://api.github.com/repos/FiloSottile/age/releases/tags/v1.4.0>、<https://age-encryption.org/pq-warning>｜证据类型：官方文档 + 一手发布说明｜置信度：高

15. **口令加密已经是后量子安全的，微光不需要动**：官方 `pq-warning` 页原文要点——「Password-encrypted files (`age -p`) are already post-quantum and require no action.」（对称密钥长度与量子计算机的担忧被官方称为「misguided」）。
    - 来源：<https://age-encryption.org/pq-warning>｜证据类型：官方文档｜置信度：高
    - 落地要点：微光 `e2ee.rs` 是 PBKDF2-HMAC-SHA256 + AES-256-GCM 的**口令对称方案**，**不在 PQ 迁移范围**；可以把这句写进「加密说明」，并顺手把「口令下限 6 位」这条（R20 已指出）改成 12 位或强制生成恢复密钥。**注意：age 用 scrypt，微光用 PBKDF2；是否换成 scrypt/Argon2id 属于强度取舍，本轮无一手对比数据，不下结论。**

16. **Rust 侧实现可用 `rage` 0.13.0**：crates.io API 显示 `newest_version` / `max_stable_version` 均为 **0.13.0**（与 age v1.4.0 发布说明里「rage 0.13.0 支持新 PQ 密钥类型并告警」一致）；Rust crate 提供 `legacy` 与 `legacy-decrypt` 编译期 feature（当前默认开启），且 **Rust/Go 库不会打印告警**（只有命令行会）。
    - 来源：<https://crates.io/api/v1/crates/rage>、<https://age-encryption.org/pq-warning>｜证据类型：registry API + 官方文档｜置信度：高
    - 落地要点：如果将来要把备份包换成 age 格式，**必须自己实现「告警 / 拒绝旧算法」**，因为库层是静默的。

17. **Tailscale 的「设备批准」给出了一个比「撤销」更完整的设备状态机**（页面标注 Last validated Jan 5, 2026）：开启后新设备进入网络前必须被审阅，**等待批准的设备无法收发任何流量**；控制台 Machines 页顶部出现带 **Needs approval** 徽标的设备；批准后**立即生效，无需重启或切换**；可用**预批准的 auth key** 自动放行；可用 `nodeNeedsApproval` webhook + 设备授权 API 自动化；**撤销 = 同一 API 传 `{"authorized": false}`**。限制：批准针对**设备**而非节点（共享设备只批一次）。
    - 来源：<https://tailscale.com/kb/1099/device-management>｜证据类型：官方文档｜置信度：高
    - 落地要点：微光没有设备身份，但可以先落**「等待批准」这一态**：新设备首次连接一个已存在的同步位置时，本机只读不写，直到用户在另一台设备上确认（这是唯一不需要 per-device 密钥就能防「陌生设备静默推快照」的做法）。

18. **Signal Secure Backups 把「恢复密钥」的形态与代价说到了最狠**（官方博客；**发布日期本轮未提取到，标待核实**）：**64 字符恢复密钥在设备上生成、从不与 Signal 服务器共享**；「**它是唯一能解开备份的钥匙，丢了就永久失去备份，Signal 无法帮你恢复**」；可以重新生成新密钥；建议写在本子上或存进密码管理器；备份**每天刷新并替换前一天的归档**（因此过去 24 小时内删除的内容会从最新归档里消失）；免费档含 **100 MiB 消息 + 最近 45 天媒体**，付费 **US$1.99/月**、上限 **100 GB**；媒体被**二次加密并加填充**以掩盖真实体积；归档**与支付信息、账号都没有直接关联**（零知识）。
    - 来源：<https://signal.org/blog/introducing-secure-backups/>｜证据类型：官方博客｜置信度：中（内容）／低（日期未核实）
    - 落地要点：微光的恢复密钥是 `GLOW-XXXX-XXXX-XXXX-XXXX`（24 字符、80 位 CSPRNG），熵足够；缺的是 Signal 式的三句话：**它是唯一钥匙 / 丢了就永久失去 / 我们无法恢复**，以及「每天刷新、删除在 24 小时后从归档消失」这种**归档语义**的明示。

### D. 备份、校验与恢复演练

19. **restic 把「检查」分成两级，并给出「坏仓库的诚实后果」**：默认 `check` 只验**结构一致性与完整性**（snapshots / trees / pack files）；要验**实际数据**必须加 `--read-data`（要下载全部 pack，带宽与时间成本更高），或用 `--read-data-subset` 分批：`n/t`（把全部 pack 逻辑分成 t 组只查第 n 组）、`x%`（随机百分比）、`nS`（按大小换算成百分比）。官方警告：**只要仓库有损坏，恢复某些文件就会失败，新快照也不保证可恢复**；仓库格式版本升级会**抬高最低客户端版本**（v2 需 restic ≥ 0.14.0），且升级前必须先 `check` 通过。
    - 来源：<https://restic.readthedocs.io/en/stable/045_working_with_repos.html>｜证据类型：官方文档｜置信度：高
    - 落地要点：微光 `.glowbackup` 的 manifest **既无校验和也无 `min_app_version`**（R20 已指出），restic 的两条正好对应：**结构校验（manifest 自洽）+ 数据校验（逐文件哈希）+ 最低版本门槛**；`--read-data-subset=n/t` 的分批思路可以直接用于「每月校验 1/5 的备份包」。

### E. 导出、导入与可携带性

20. **KOReader 的导出器是一份现成的「导出格式清单」参照**：本地格式 **JSON / HTML / Markdown / TXT**（Markdown 的格式可配置）；远端目标 **Joplin、Readwise、Nextcloud Notes**，以及**已被标注「unsupported, will be removed soon」的 Memos / Flomo**；范围二选一：**本书全部笔记 / 全库全部笔记**；导出时**同时写到所有已启用的目标**；该插件**取代了已弃用的 Evernote 导出**；并且它同时能导出「Kindle 原生阅读器里的划线与笔记」和 KOReader 自己的划线。
    - 来源：<https://github.com/koreader/koreader/wiki/Highlight-export>｜证据类型：官方文档｜置信度：高
    - 落地要点：微光缺的正是「**多目标同时写**」与「**本书/全库**」这两个维度；另外「Memos/Flomo 即将移除」提醒：**导出目标要按「会不会消失」排序**，别把社交/笔记服务当成长期承诺。

21. **Readwise 的导出语义第二次确认（与 R20 一致，本轮补「追加到末尾」这一条）**：新增划线会**追加到已导出笔记的末尾**；在 Readwise 侧编辑已导出的划线或加标签**不会回传**；要重新导出必须「在目标 App 里删掉旧页面 → 导出偏好里打开 Select Items to be Exported → 点该文档的刷新图标 → 触发一次新导出」。
    - 来源：<https://docs.readwise.io/readwise/docs/exporting-highlights>｜证据类型：官方文档｜置信度：高
    - 落地要点：**「追加到末尾 + 不回传 + 显式刷新」**是可以直接写进 DESIGN §8 能力 28 的语义；微光现在是「整文件覆盖写」，重导出时用户手工改动会消失。

22. **Miniflux 的「保存」语义跨协议统一，并且给出了一个 2025 年的服务消失案例**：Save 类集成在用户点 **Save 按钮、按 `s` 快捷键或调 REST API** 时发送条目；**通过 Google Reader API 或 Fever API 连接的客户端里，「加星」同样会触发发送**；多个集成可同时启用；默认**拒绝向私有网络发请求**（管理员须设 `INTEGRATION_ALLOW_PRIVATE_NETWORKS=1`）；Readeck 集成提供「**只发 URL**（让对方自己抓正文）」与「自动推送新条目」两个开关；**Pocket 已在 Miniflux 2.2.10 移除，原因是该服务于 2025-07-08 关闭**。
    - 来源：<https://miniflux.app/docs/integrations.html>｜证据类型：官方文档｜置信度：高（Miniflux 侧）／中（Pocket 关闭日期为 Miniflux 文档转述并链接 Mozilla 支持页）
    - 落地要点：**「加星 == 保存」是跨协议连续性的最小公分母**——微光若做慢读箱，应让「收藏」与「进慢读箱」是同一个动作；「默认拒绝私有网络」是本地优先产品抓 RSS/OPDS 时**必须抄的默认值**（否则用户的一个内网 URL 就成了 SSRF 面）。

### F. OPDS / RSS 慢读箱

23. **OPDS 2.0 的核心自 2017 年起稳定，是「活的规范」**：基于 Readium Web Publication Manifest；feed 媒体类型 `application/opds+json`；**必须至少包含 `navigation` / `publications` / `groups` 之一**，`metadata` 必须有 `title`，`links` 必须有 `self`；五个集合角色（navigation / publications / images / facets / groups）；`facets` 的 Link 可带 `properties.numberOfItems` 提示数量、可用 `self` 表示当前激活项；`groups` 的 metadata 可带 `numberOfItems`；`images` 至少要有一个 `image/jpeg|avif|webp|jxl|png|gif`；搜索通过 `rel: "search"` + **URI 模板**（`search{?query}`，可扩展为 `search{?query,title,author}`，`templated: true`）；分页用 `metadata` 的 `numberOfItems` / `itemsPerPage` / `currentPage` 与 `links` 的 `next` 等关系。编辑 Hadrien Gardeur；上一版为 OPDS 1.2。
    - 来源：<https://specs.opds.io/opds-2.0>｜证据类型：官方规范｜置信度：高
    - 落地要点：DESIGN §8 能力 04 现在写的是「**OPDS 1.2** 与 Calibre / Komga / Kavita」——**升级到 2.0 属于规格修订**；但 2.0 的「搜索模板 + 分页元数据 + facets」正好是「慢读箱」需要的三个原语。

24. **KOReader 的 OPDS 同步给出了一组可直接抄的默认值**：可为目录开启 Sync（菜单「Sync all」），**服务器必须按 new 排序**（可加自定义目录或子目录）；全局同步设置含「**每次同步最多下载的文件数（默认 50）**」「允许的文件类型（逗号分隔，空 = 全部）」「同步文件夹（必须设置，否则不能同步）」；另有可离线稍后下载的「下载列表」（按加入时的设置下载，不用最新设置）；接入 Calibre 内容服务器时**只支持 basic 认证、不支持 digest**，并明确警告**未加密的 basic 认证不安全**；calibre-web 的 OPDS 地址**末尾要带斜杠**。
    - 来源：<https://github.com/koreader/koreader/wiki/OPDS-support>｜证据类型：官方文档｜置信度：高
    - 落地要点：「**默认上限 50 + 显式文件夹 + 只按 new 排序**」是「不会把用户硬盘塞满」的三个开关；微光慢读箱（§8 能力 06）应显式写上限与退路。

25. **KOReader 的 RSS/Atom 下载器是「手动一次拉取 + 极简配置」**：抓 RSS/Atom 条目并**存成本地 HTML 文件**，每个订阅源一个子文件夹；条目语法 `{"url", limit=N, download_full_article=true/false}`，`limit=0` 表示不限，`download_full_article` **默认 true 且「不一定总能正确工作」**；操作为按「Download news」手动触发。
    - 来源：<https://github.com/koreader/koreader/wiki/News-downloader>｜证据类型：官方文档｜置信度：高
    - 落地要点：**「全文抓取不保证成功」必须写进微光慢读箱的文案**（微光已有「提纯」能力，但同样需要诚实声明）；「每源一个文件夹」是导出/落盘的确定性命名参考。

26. **2026 下半年到 2026-12 的相关版本事实（全部取自 GitHub REST API 的 `published_at`）**：KOReader 稳定版 **v2026.07.1（2026-08-01）**，OTA 预发布标签 `ota`（published 2026-09-29）内含 Android 构建 `2026.07.2-431`（资产日期 2026-12-18）；Syncthing **v2.2.0（2026-12-08）**、v2.2.1-rc.1（2026-12-19）；age **v1.4.0（2026-12-01）**；Automerge JS **3.6.0（2026-12-18）**；Joplin 稳定版 **v3.7.27（2026-12-20）**、预发布 v3.8.6（2026-12-18）；Audiobookshelf **v3.0.0（2026-12-20）**、v3.0.1（2026-12-22）；Kavita **v0.9.2（2026-12-17）**。
    - 来源：各仓库 `https://api.github.com/repos/<owner>/<repo>/releases`（本轮抓取）｜证据类型：一手（API）｜置信度：高（版本与日期）／低（未逐版读变更说明）

## 可直接落地的规格

### S1　连续性体验规格（跨设备语义总表）

> 原则：**每一类数据都必须能回答三个问题——同步什么、谁赢、输了怎么办。** 「输了怎么办」不允许是「静默丢弃」。

| 对象 | 跨设备语义 | 谁赢（默认） | 输了怎么办 | 现状 |
|---|---|---|---|---|
| 阅读位置（CFI / 章节 / 进度） | 同步；但**必须区分「更远」与「更新」** | **最远进度胜**（对齐 KOReader 服务端「furthest progress」）；时间戳只用于「同一位置谁更晚读到」 | 若本机位置**更靠前但时间更新**（重读/回看），**不推送、不覆盖**，在另一台设备打开时给一次性提示：「另一台设备停在第 X 章（更靠前）· 保持本机 / 跳到那里」 | 现状是 `updated_at` 优先、进度兜底 → **回退被静默丢弃** |
| 书签 | 并集（按 CFI 去重），尊重墓碑 | 无冲突（并集） | 墓碑命中即两侧都删 | 已实现（`sync.rs:300` 附近） |
| 划线（文本+颜色） | 并集（按 CFI） | 无冲突 | — | 已实现 |
| 划线批注（同 CFI 两端都有且不同） | **必须产生冲突记录** | 本机胜（现状） | **远端批注另存为冲突副本**，可在冲突抽屉里「采用远端 / 两个都留」 | **现状静默丢远端** |
| 手账条目（内容） | 按 ID 并集；`ticket` 类按「书更新者胜」 | 见 S3 | 内容不同且无法判定 → 冲突记录 | 部分（`sync.rs:455-478` 只置 `changed_remote`，不产生冲突） |
| 手账 `favorite` | **不能是「或」运算** | **最后修改者胜**（需要 `favorite_updated_at`） | 若两端时间相同 → 保留 true 并记冲突 | **现状是「或」，取消收藏会被另一端覆盖回来** |
| 自定义主题 | 按 ID 并集 | 本机胜（现状） | 远端版本另存为「冲突副本主题」（不进主题画廊，藏在冲突抽屉） | 现状本地永远胜出、无墓碑 |
| 声景混音 / 电台收藏 / 自定义台 | 收藏与台按 ID 并集；**混音是设备级偏好，不同步** | — | — | **`soundscape_mix` 完全没有合并分支**（快照里有、合并里没有），应改为「明确不同步」并写进文案 |
| 阅读时长（今日分钟 / sessions） | 今日分钟按日期取 max；sessions 按 ID 并集 | max | 跨日只保留较新日期的今日分钟（旧的按 session 归档） | 已实现（`sync.rs:531` 起） |
| 书籍文件（EPUB） | 只同步 EPUB；另一端必须先有书 | — | **显式三态**：本机有 / 远端有未下载 / 远端有但超过上限 | **>15 MB 静默跳过**、非 EPUB 静默跳过 |
| 设置（主题选择、字号、版心、语速、快捷键…） | **不同步**（设备级偏好） | — | — | 已不同步；**需要在设置卡里写明「这些设置只在这台设备」** |
| 完读票根编号 / 完读信 | 信按「书更新者胜」；编号只补缺 | 见 S3 | 冲突 → 副本 | 已实现但不产生冲突记录 |

### S2　「回退」显式化（位置的三态决策）

```text
远端位置 R，本机位置 L
├─ R.progress > L.progress           → 采用 R（更远），记录「已前进」
├─ R.progress < L.progress 且 R.updated_at > L.updated_at
│    → 这是「另一台设备往回读了」
│    → 不动 L；在状态位上留一条一次性提示（见 S4 文案 3）
│    → 另一台设备下次同步时同样不会被覆盖（因为它更靠后）
└─ R.progress == L.progress 但 CFI 不同（章内不同句）
     → 采用 updated_at 较新者；相同则保留本机，并在冲突抽屉记一条「位置分歧」（低优先级）
```

- **不要**把「更靠前」当成「更旧」：`remote_book_is_newer` 的兜底分支（进度比较）只在**时间戳缺失或相同**时使用；时间戳存在且更新时，即使进度更小也**不覆盖本机**。
- 提示必须**不占首屏预算**、**不是第二处进度**：只出现在「设置 → 同步与备份」卡片与一次性非阻塞提示里；文案不含百分比以外的绩效词。

### S3　冲突呈现 UI 规格（三层 + 锁态 + 容器）

| 层 | 规格 |
|---|---|
| 容器 | 「设置 → 同步与备份 → 冲突（n）」。n>0 时该行可点；n=0 时置灰。**不新增任何首屏常驻项**（守住 §1.2）。 |
| 策略 | 设备级二选一：`自动合并（默认）` / `另存冲突副本`。界面必须写明「**每台设备都要各设一次**」（Obsidian 的原话级教训，R20 已记）。 |
| 副本 | 命名 `{原名} (冲突副本 {设备名} {YYYYMMDDHHMM})`；内容为**检测到冲突的那台设备**的版本；原记录保留另一端版本（Joplin / Obsidian 同口径）。副本与原记录同类型（划线批注 / 手账条目 / 主题 / 位置）。 |
| 详情 | 抽屉内并排两版（文本用词级 diff；位置用「第 X 章 · 进度」两行）；三个动作：`采用本机` / `采用远端` / `两个都留`。**任何动作都不覆盖未选择的那一版**（先复制再改）。 |
| 锁态 | **手账类冲突在私密锁开启时不得渲染内容**：抽屉只显示「有 1 条手账冲突（已上锁）」+ 数量，不显示 `input` / `echo.reply` / 引文；解锁后才可查看与处理（对齐 §5「锁先于渲染和查询」，且同步不得向界面泄露正文）。 |
| 冲突记录字段 | `{ id, kind: highlight_note|journal|favorite|theme|position, book_id?, local_ref, remote_ref, detected_at, device_remote, resolution: pending|kept_local|kept_remote|kept_both }`；`MergeReport` 增 `conflicts: Vec<Conflict>`（**内存结构，不进快照、不改 `SyncSnapshot.version`**）。 |
| 不可合并项 | 位置分歧按 S2 处理，不进冲突容器（避免噪音）；`soundscape_mix` 明确不同步，不产生冲突。 |

### S4　同步状态位（补 R20 S1/S6 的新事实）

在 R20 的五态基础上，本轮新增三条来自 2026 事实的约束：

1. **新增「等待这台设备被批准」态**（Tailscale 模式）：新设备首次连到一个已存在的同步位置时，本机**只读不写**，直到用户在另一台设备上确认；文案「这台设备还没有被其它设备确认 · 暂时只读」。这是没有 per-device 密钥时唯一能防「陌生设备静默推快照」的做法。
2. **「未读过」与「出错」必须分开**（kosync 教训）：远端返回 404/空快照 = 「云端还没有这份数据」（中性提示），只有解析失败 / 长度不符 / 解密失败才是错误。当前 `github_get_snapshot` 与书籍下载共用 `Err` 通道，界面上无法区分。
3. **重试必须有界且可分类**（KOReader 四周重试的反面教训）：

| 事件 | 自动重试 | 终止条件 | 用户可见 |
|---|---|---|---|
| 409（远端刚被更新） | 立即重跑一次「拉→合→推」，最多 2 次 | 2 次后仍 409 → 停 | 「另一台设备刚刚也同步了」 |
| 401/403 | 不重试 | 立即停 | 「同步凭据已失效」 |
| 网络中断 | 指数退避 30s / 2m / 10m | **最多 3 次后停**，标记「等待重试」 | 「离线 · 改动只在本机」 |
| 单本书失败 | 下次同步重试 | **最多 3 次**后标「未上传」并停止 | 书卡细标 + 原因 |
| 解密失败 | 换密钥重试一次 | 仍失败 → 判为损坏，**保留密文不覆盖本地** | 「密钥不对，或这份密文已损坏」 |
| 永久性错误（422 / 404 仓库 / 权限） | **不重试** | 立即停 | 直接给可执行动作 |

- 状态位位置仍按 R20：**不新增首屏常驻项**；默认只在「菜单 → 同步与备份」与设置卡片顶部；只有「失败」「等待重试」「等待批准」给一次性非阻塞提示。
- **若要把状态位放进侧栏或菜单栏**，属于新增常驻项 → **需修订 DESIGN §1.2 / §2.3**（并注意 §2.3 禁徽章/胶囊：状态必须是「图标形状 + 文案」，不能做成胶囊徽标）。

### S5　导出格式清单（目标态）

| # | 格式 | 范围 | 内容 | 可回导 | 落点 | 状态 |
|---|---|---|---|---|---|---|
| 1 | 单书 Markdown | 本书 | YAML frontmatter + 划线/批注/书签/完读信/关联手账 | ✗（无 CFI/ID） | 书目更多 → 导出 | 已有 |
| 2 | Obsidian Vault | 全库 | `微光书房总览.md` + `书籍/*.md` + `手账/YYYY-MM.md` | ✗ | 手账 → 更多 → 导出 | 已有 |
| 3 | Notion 书单 CSV | 全库书目 | 10 列（Title/Author/Format/Status/Progress/Tags/Highlights/ReadingMinutes/FinishedAt/LastHighlight），BOM + RFC 4180 | ✗ | 同上 | 已有 |
| 4 | **逐条划线 CSV（Readwise 兼容）** | 本书 / 全库 | 一行一条：`Title, Author, Category, Source, Highlight, Note, Color, Location(CFI), Chapter, CreatedAt, Tags` | ✗（但可被外部工具消费） | 新增 | **缺** |
| 5 | **可回导 JSON（`glow-export-v1`）** | 全库 | 书目 + 划线（含 `id`/`cfi`/`color`/`note`/`created_at`）+ 书签 + 手账（受锁）+ 主题；**含 schema 版本与每条记录哈希** | **✓**（导入时按 id 幂等合并） | 新增 | **缺** |
| 6 | **KOReader 兼容 Markdown / HTML** | 本书 / 全库 | 纯文本可读、含章节与位置提示 | ✗ | 新增（P2） | 缺 |
| 7 | `.glowbackup` | 全库 + 书文件 | manifest + snapshot（可加密） | ✓（合并恢复） | 设置 → 备份恢复 | 已有，缺校验和与 `min_app_version` |

导出语义（写死，对齐 Readwise / KOReader）：**单向、覆盖写整文件、导出后本地改动不回传**；重导出前必须提示「会覆盖你在这个文件里手工改过的内容」；范围二选一（本书 / 全库）；多目标可同时启用；导出完成以**写盘成功**为准并回报路径与字节数（对 Notion 的「邮件 + 7 天过期」是明确优势，R20 已记）。
路径安全：`sanitize_filename` 需补 **Windows 保留设备名（CON/PRN/AUX/NUL/COM1–9/LPT1–9）** 与**全路径长度上限**（单文件名 72 字符已有；建议整路径 > 200 字符时降级为 `{书名}-{短哈希}`）；去重命名 `{base} ({n})` 依赖遍历顺序，**跨次导出可能改名**，建议改为 `{base}-{短哈希}`。

### S6　备份校验与恢复演练（restic 口径）

- manifest 增补：`schema_version`、`min_app_version`、`snapshot_sha256`、`files: [{path, bytes, sha256}]`、`e2ee: {kdf, iterations, cipher, aad}`、`created_by_device`（R20 已提，本轮补 restic 的两级校验）：
  - **结构校验（默认，每次恢复前必跑）**：manifest 自洽、文件齐全、哈希字段格式正确 → 失败则**不进入解密与合并**。
  - **数据校验（按需 / 分批）**：「校验备份包」按钮做全量 `--read-data` 等价校验；健康检查里每月自动做 **1/5 分批**（`--read-data-subset=1/5` 思路），任一批失败即降级为「需修复」。
- **诚实后果文案**（照 restic）：「备份包有损坏时，部分文件可能恢复失败；在此期间新生成的备份也不保证能恢复。请先修复或换一份备份。」
- **恢复演练**：健康检查新增「上次恢复演练」字段；提供「演练恢复（不写库）」：在临时目录解包 → 校验 → 统计条数 → 报告，**不触碰现有数据**。建议每季度一次，界面上只提示不催促。

### S7　加密与设备（可直接抄的三条）

1. 加密说明页加一句（age 官方口径）：「**口令加密本身就是后量子安全的，不需要为此做任何事**」；同时保留「旧明文快照仍在仓库历史里」（R20 已指出）与「密钥丢了我们无法恢复」。
2. 口令下限从 6 位提到 **12 位**，或开启 E2EE 时强制使用生成的恢复密钥（R20 已提，本轮无新反证）。
3. 设备批准（最小可行，不引入 per-device 密钥）：`SyncSnapshot` 增可选字段 `devices: [{ id, name, first_seen, last_sync }]`（**只追加可选字段，不改 `version`**；旧快照缺省为空），配合 S4 的「等待批准」态；撤销 = 从列表移除 + 轮换口令 + 明说「已下载到那台设备的本地数据不会被删除」。

### S8　慢读箱 / OPDS 增量（需修订 §8 能力 04 / 06）

- **OPDS 2.0**（`application/opds+json`）：必须实现 `metadata.title` + `links[self]` + 至少一个 `navigation|publications|groups`；搜索用 `rel: "search"` + URI 模板 `search{?query}`；分页读 `metadata.numberOfItems / itemsPerPage / currentPage` 与 `links[rel=next]`；facets 读 `properties.numberOfItems`。**DESIGN §8 能力 04 现在只写 OPDS 1.2 → 升级属规格修订。**
- **抓取安全默认值**（抄 Miniflux）：默认**拒绝向私有网络发请求**（127.0.0.0/8、10/8、172.16/12、192.168/16、::1、link-local），需要用户显式开启「允许本地网络书源」。
- **同步/拉取默认值**（抄 KOReader）：每次拉取**默认上限 50 条**（可改）、只按 new 排序、必须指定落盘位置。
- **保存语义统一**（抄 Miniflux）：「收藏」与「进慢读箱」是同一个动作；跨协议（OPDS / RSS / GReader / Fever 兼容层）行为一致。
- **诚实文案**（抄 KOReader）：「全文抓取不保证成功，部分站点只能拿到摘要」。

## 落地候选 Top 5

| # | 名称 | 一句话 | 落点 | 成本 | 风险 | 是否需要修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | **位置回退显式化** | 把「更远」与「更新」拆开，回退不再静默丢弃，改为一次性提示 | `crates/core/src/sync.rs`（`remote_book_is_newer` / `merge_single_book`）+ 设置卡文案 | 中 | 低（只改合并判定，不动快照格式） | 不需要（属 §8 能力 30「三向合并」范围内）；**若要在书页/书房显示提示，需裁决是否触犯 §3.2「全书进度只有一处」——建议只在设置与一次性提示里出现** | 强（kosync 实测 + KOReader 服务端语义 + 自有源码） |
| 2 | **冲突记录 + 冲突副本容器** | 四类静默丢信息改为「产生冲突记录 + 副本 + 三动作抽屉」，锁态不渲染内容 | `sync.rs`（`MergeReport` 增 `conflicts`）、`sync_client.rs`、设置卡 + 新抽屉 | 中 | 中（抽屉是新原生面，须守 §1.1「只用 GPUI 排版/线/静态填色」） | **需要**：§8 能力 30 补「冲突」验收；§5 补「锁态下冲突详情不渲染」；若抽屉计入首屏预算需核 §1.2（建议只从设置进入） | 强（Joplin 冲突笔记本 + Obsidian 副本 + 自有源码） |
| 3 | **同步状态位与有界重试** | 五态 + 「等待批准」态；409 自动重跑、重试有界、未读与出错分开 | `sync_client.rs`（结构化事件替代 `summary` 字符串）、设置卡、活动日志抽屉 | 中 | 中（状态位若进菜单/侧栏即新增常驻项） | **需要裁决**：状态位只放设置卡 = 不需修订；放菜单/侧栏 = 需修订 §1.2，且 §2.3 禁胶囊徽标 | 强（kosync 404/重试四周 + Tailscale 批准态 + GitHub 409 文档） |
| 4 | **可回导 JSON + 逐条划线 CSV** | 导出从「给人看」补齐到「能拿回来 / 能被外部工具消费」 | `crates/core/src/exporter.rs`（新增两个渲染器）+ 导出入口 | 中 | 低（纯新增，不改现有三种导出） | **需要**：§8 能力 28 增补两种格式与「单向、覆盖写、不回传」语义 | 强（KOReader 导出清单 + Readwise 追加/刷新语义 + 自有源码） |
| 5 | **备份两级校验 + 恢复演练** | manifest 补校验和与 `min_app_version`；结构校验必跑、数据校验分批；演练恢复不写库 | `crates/core/src/diagnostics.rs`（`BackupManifest` / `HealthReport`）+ 设置卡 | 小 | 低 | **需要**：§8 能力 32 补「校验备份包」与「演练恢复」验收 | 强（restic 两级 check + 分批子集 + 官方损坏后果话术） |

**明确不做（记录理由）**：引入 CRDT / Automerge / Eg-walker（对象是结构化记录，冲突面只有四类，收益低于快照格式与迁移成本）；per-device 密钥与信封 key id（会动 `glow-e2ee-v1` 信封与快照版本，等真实多端用户出现再评估）；KOSync 兼容服务端（可先只复用 CC0 的文档指纹语义做「同一本书」识别，**不得拷贝 AGPL 的 `samples.lua` 或 KOReader 源码**）。

## 与现有实现的差距

| 2026 事实 | 微光现状（代码路径，行号为近似定位） | 差距 | 建议 |
|---|---|---|---|
| kosync：未知文档必须 `200 {}`，客户端靠「无 `percentage`」判断未读 | `sync_client.rs:188-247` `github_get_file` 把 404 当 `Ok(None)`（正确），但书籍路径与快照路径共用同一 `Err` 文案；`sync_client.rs:~700-720` 书籍下载失败统一进 `book_errors` | 界面上「云端还没有」与「云端坏了」不可区分 | S4-2 |
| kosync SPEC §9.1：省略时间戳会退化为百分比比较 → 较新但更靠前的位置被静默丢弃 | `sync.rs:~213-221` `remote_book_is_newer`：`updated_at` 不同则比时间，否则比进度；`merge_single_book`（`sync.rs:~225-300`）只在「远端更新」时覆盖位置 | **重读/回看场景静默丢位置**（与 kosync 同一 bug 形状） | S2 |
| KOReader 服务端：每文档保留 furthest progress | 位置合并没有「最远」概念，只有「更新」 | 缺可解释规则 | S1 / S2 |
| KOReader：两台设备必须各自有书；插件不发文件名/内容 | `sync_client.rs:13` `MAX_SYNC_BOOK_BYTES = 15MB`；`sync_client.rs:~613-620` 超限**静默跳过**（无计数、无原因码）；非 EPUB 既不上传也不下载 | 用户看到书名打不开正文，且不知道原因 | S1 书籍行 + S4 重试表 |
| KOReader：`device` 只是标签；Tailscale：设备需批准、可撤销 | `sync_client.rs:41-46` `device_name()` 取 `COMPUTERNAME`/`HOSTNAME`，兜底 `GlowDesktop`，不可编辑；`SyncSnapshot`（`sync.rs:12-58`）只有 `device_name`，无设备 id / 列表 | 无设备身份 → 无批准、无撤销 | S7-3 + S4-1 |
| Joplin：冲突进 Conflict 笔记本 + 远端覆盖本地 + 可回滚 | `sync.rs:154` `merge_highlights`：同 CFI 时只补本地缺失的 `note`/`color`，**远端批注被丢弃**；`sync.rs:439-443` 手账 `favorite` 是「或」运算（取消收藏会被覆盖回来）；`sync.rs:~505-529` 主题按 ID 并集、本地永远胜出、无墓碑；`soundscape_mix` 在 `merge_state_with_snapshot`（`sync.rs:330` 起）**完全没有合并分支** | 四处静默丢信息；`MergeReport`（`sync.rs:60-90`）只有计数与一句 `summary()` | S3 |
| Joplin：冲突可从「历史版本」恢复；Obsidian：版本历史分档 | `sync.rs:148-151` `union_tombstones` 上限 500 条、**先进先出且不带时间戳** | 墓碑被挤出后已删内容可能复活；无「最近删除」可恢复窗口 | P2（把墓碑改成带时间戳 + 保留期） |
| GitHub Contents API：更新必须带 `sha`，409 = 冲突；并行创建/删除会冲突 | `sync_client.rs:514-533` `github_put_file` 正确按 `sha` 传；但**书籍上传一律 `sha: None`**（`sync_client.rs:~640-660`）且**只在远端不存在时上传**（无更新路径） | 书籍文件无并发保护、远端损坏不会重传 | S4 重试表 + 书籍 sha |
| GitHub：409 官方文档化 | `sync_client.rs:~534-538` 409 直接返回「请再点一次同步即可自动合并」，**无自动重跑**；失败时 `last_sync_at` 不更新（成功才写，`sync_client.rs:~765`） | 用户以为「同步过了」 | S4 |
| 本地同步盘模式需要 CAS / 冲突副本 | `sync_client.rs:~880-930` `sync_folder`：读 `snapshot.json` → 合并 → `atomic_write` 覆盖，**无锁、无 CAS、无冲突副本** | 两台设备同时同步到同一目录会**互相覆盖丢更新**（比 GitHub 模式更危险，且云盘自身还可能再产生冲突副本） | S3 副本策略 + folder 模式加「.lock / 版本号 + 冲突副本」 |
| 明文提交信息会泄露元数据（Obsidian 已披露同类边界，R20 记） | `sync_client.rs:~735-739` 明文模式提交信息含 `device_name()`；`sync_client.rs:~632` 明文书籍提交信息含**书名** | 明文模式下 GitHub 提交历史会暴露设备名与书名 | 加密说明页披露；或明文模式也隐去书名 |
| age 官方：口令加密已后量子 | `e2ee.rs:16-24` 常量 `pbkdf2-hmac-sha256` / `aes-256-gcm`；`e2ee.rs:~121` `derive_key` 口令下限 **6 字符**；`EncryptedEnvelope`（`e2ee.rs:29-38`）**无 key id、无设备字段** | PQ 无需动作（可写进说明）；口令下限与「零知识」承诺不匹配 | S7-1/2 |
| 快照版本未被校验 | `e2ee.rs:~236-260` `decrypt_or_parse_snapshot` 只解析不校验 `version`；`SyncSnapshot`（`sync.rs:12`）带 `#[serde(default)]` | **schema 漂移会静默丢字段**（新版本重命名字段 → 旧端静默按默认值合并） | 解析时校验 `version`，高于本端支持版本则拒绝合并并提示升级 |
| restic：结构校验 vs 数据校验；损坏仓库的诚实后果 | `diagnostics.rs:60-69` `BackupManifest` 只有 `format/app_version/created_at/encrypted/…count`，**无校验和、无 `min_app_version`**；`diagnostics.rs:44-47` `is_healthy()` **只判 `db_ok` 与 `missing_book_titles`** | 无完整性校验、无分级 | S6 |
| KOReader 导出：本地 JSON/HTML/MD/TXT + 多目标 + 本书/全库 | `exporter.rs:363-390` `render_notion_csv` 只有**书目级 10 列**；`exporter.rs:~96-220` `render_book_markdown_scoped` **不含 CFI / 划线 ID / 位置**；`exporter.rs:225-330` `export_obsidian_vault` 整文件覆盖写 | 无逐条划线导出、**无任何可回导格式**、重导出会覆盖用户手工改动 | S5 |
| 路径安全（Windows 保留名 / 长度） | `exporter.rs:14-33` `sanitize_filename`：替换 `/\:*?"<>|`、去首尾句点、截断 72 字符；**不查 Windows 保留设备名**、无整路径上限；`exporter.rs:~227-232` 去重为 `{base} ({n})`（依赖遍历顺序） | 长路径 / 保留名 / 跨次改名风险 | S5 路径安全 |
| Miniflux：默认拒绝私有网络 | 慢读箱抓取（§8 能力 06）本轮未读实现，无法确认是否存在内网地址过滤 | **待核实**（本轮未读 `crates/core` 中 RSS/OPDS 相关实现） | S8 |
| OPDS 2.0 已是稳定核心 | DESIGN §8 能力 04 写「OPDS 1.2 与 Calibre / Komga / Kavita」 | 只支持 1.2，无 2.0 的搜索模板 / 分页元数据 / facets | S8（**需修订 §8 能力 04**） |

## 矛盾与缺口

**矛盾（记录不调和）**

1. **「合并永不丢数据」的注释 vs 四处静默丢弃**：`sync.rs` 的文档注释写「without ever losing concurrent highlights, bookmarks, journal entries, or newer reading progress」，但同 CFI 的远端批注、`favorite` 的取消、主题修改与声景混音都会丢（R20 已记，本轮复核仍成立）。修复前应先改注释或改行为。
2. **「零知识」vs 口令下限 6 位**：`e2ee.rs` 允许 6 字符口令，`passphrase_strength` 三档只提示不阻断；UI 同时宣传零知识。
3. **「同步不向界面泄露正文」（§5）vs 冲突详情抽屉**：任何展示两版手账内容的冲突 UI 都必须在锁态下被门控，否则直接违反 §5。这是本轮新增的、必须在实现前裁决的矛盾。
4. **KOReader「最远进度」vs 微光「更新时间」**：两种位置语义在「重读」场景下结论相反（前者保留更远、后者保留更新）。本报告建议「最远胜 + 回退显式」，但这会让「我在 B 设备重读第三章」无法反映到 A 设备——**这是产品取舍，需要主会话裁决**。
5. **age 的 PQ 告警只在命令行**：`rage` 0.13.0 / Go 库**不打印告警**，只有 CLI 会。若将来改用 age 格式，「旧算法告警」必须自己实现，否则用户不会知道。
6. **Kavita 把「进度」与「批注」拆成两条通道 vs 微光把两者绑在同一本书记录里**：前者允许「批注全网同步、进度各设备独立」，后者一旦位置规则选错就同时影响批注可见性。

**缺口（本轮未能核实）**

- **R20 标「待核实」的条目本轮核实结果**：Signal 备份页仍 403（本轮改用官方博客取得 64 字符恢复密钥等事实，但**发布日期未提取到 → 仍待核实**）；Apple「高级数据保护 / 恢复密钥」页未重试（**仍待核实**）；Goodreads 官方帮助页、The StoryGraph 官方页、Readwise CSV 列名专页、OneDrive 图标、Things / Day One 同步状态**本轮未重试，仍待核实**；Obsidian「可验证 E2EE」博文正文未单独抓取（**仍待核实**）。
- **未取得的原文**：KOReader `progresssync` 插件源码（404，因此「客户端如何判定倒退」只能依据 kosync-conformance 的观测性描述）；Amazon Whispersync / Apple Books 同步的官方页面（403 / 未尝试）；Syncthing v2.2.0 变更说明；Kavita Kobo 同步的规范文档（只有发布说明）；Audiobookshelf 的进度同步 API 文档（只有发布说明）。
- **本轮未读的代码**：`crates/core` 中 RSS / OPDS / 慢读箱相关实现、`crates/desktop` 的 `settings_sync_card` 与 `settings_diagnostics_card`（因此「设置卡当前有哪几行」是引用 R20 的描述，未复核）、`crates/mobile-ffi` 的 E2EE 合并路径。
- **无社区反馈类证据**：Reddit / V2EX / 小红书 / App Store 评论本轮零采集（检索后端不可用），所有结论均为官方文档 / 一手源码 / 论文。
- **无独立二次校验**：`source_check` 未使用；关键数字（64 字符、US$1.99、100 MiB / 45 天 / 100 GB、12 采样、`--read-data-subset` 三种形式、OPDS 分页三元组）均只来自单一官方页面。

## 来源清单

**保留（一手 / 官方 / 直接相关）**

- KOReader Wiki：Progress sync <https://github.com/koreader/koreader/wiki/Progress-sync>；Highlight export <https://github.com/koreader/koreader/wiki/Highlight-export>；OPDS support <https://github.com/koreader/koreader/wiki/OPDS-support>；News downloader <https://github.com/koreader/koreader/wiki/News-downloader>
- KOReader 官方同步服务器（README：数据模型、furthest progress、API 指向 CC0 规范）<https://github.com/koreader/koreader-sync-server>
- kosync 一致性规范与验证器（实测表、五条静默丢位置教训、三许可边界）<https://github.com/pid1/kosync-conformance>
- Joplin 文档：冲突 <https://joplinapp.org/help/apps/conflict>；E2EE <https://joplinapp.org/help/apps/sync/e2ee>；同步后端与 CLI <https://joplinapp.org/help/apps/sync/>
- age：发布说明 <https://api.github.com/repos/FiloSottile/age/releases/tags/v1.4.0>；后量子说明 <https://age-encryption.org/pq-warning>；age v1 规范（C2SP）<https://age-encryption.org/v1>
- crates.io API（rage 0.13.0）<https://crates.io/api/v1/crates/rage>
- Tailscale 设备批准（Last validated Jan 5, 2026）<https://tailscale.com/kb/1099/device-management>
- Signal Secure Backups 官方博客 <https://signal.org/blog/introducing-secure-backups/>
- GitHub REST：仓库内容端点（sha / 409 / 422 / 并发冲突）<https://docs.github.com/en/rest/repos/contents>
- restic 文档：检查完整性与一致性 <https://restic.readthedocs.io/en/stable/045_working_with_repos.html>
- OPDS Catalog 2.0 规范 <https://specs.opds.io/opds-2.0>
- Miniflux 集成文档（Save 语义、私有网络默认拒绝、Pocket 移除）<https://miniflux.app/docs/integrations.html>
- Readwise 导出文档 <https://docs.readwise.io/readwise/docs/exporting-highlights>
- Automerge JS 3.6.0 发布说明 <https://github.com/automerge/automerge/releases/tag/js/automerge-3.6.0>
- Eg-walker 论文摘要（EuroSys 2025）<https://arxiv.org/abs/2409.14252>
- GitHub REST API 发布列表（本轮抓取，用于版本与日期）：`koreader/koreader`、`syncthing/syncthing`、`FiloSottile/age`、`automerge/automerge`、`laurent22/joplin`、`advplyr/audiobookshelf`（含 `releases/tags/v3.0.0`）、`Kareadita/Kavita`（含 `releases/tags/v0.9.2`）
- 本地源码（只读）：`crates/core/src/sync.rs`、`crates/core/src/sync_client.rs`、`crates/core/src/e2ee.rs`、`crates/core/src/diagnostics.rs`、`crates/core/src/exporter.rs`、`Cargo.toml`（`license = "MIT"`）、`DESIGN.md`（§1.1、§1.2、§2.3、§3.2、§5、§7.1、§8 能力 04/06/28/30/31/32/34）

**降权 / 未采用**

- `kosync-conformance` 的**观测性**描述：仓库自述「不是官方 KOReader 项目、无背书；与参考实现冲突时以参考实现为准」——本报告据此把「客户端行为」类结论标为中置信度。
- Signal 博客的**日期**：页面提取未含日期，所有 Signal 数字标中置信度并注明日期待核实。
- Kavita / Audiobookshelf 的**功能细节**：仅来自发布说明自述，无规范文档，标中置信度。
- 抓取失败并放弃：Signal 支持中心（403）、Amazon 帮助页（403）、`drafts.opds.io`（404）、`miniflux.app/docs/integration.html`（404）、`koreader/kosync`（404）、KOReader 插件源码（404）。
- 未重试的 R20 待核实项（Apple 高级数据保护、Goodreads / StoryGraph 官方页、Readwise CSV 列名、OneDrive 图标、Things / Day One）：本轮无新证据，不引用。
