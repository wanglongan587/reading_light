# R20 · 跨设备连续性与数据安全感：同步、备份、导入导出的体验设计（第三轮增量）

> 口径：本轮只写「比 R02 更细、可直接落地、旧报告未覆盖」的部分。R02 已写过的微信读书 Skill 入口、Readwise 定价与功能盘点、Obsidian 单向导出结论不重复，只补**新事实与新数字**。检索时间 2026-12；所有日期取自来源页面标注，未标注写「待核实」。
> **检索限制（如实记录）**：`web_search` 本轮绝大多数查询被 Exa 免费额度限流（429），仅 1 次成功；因此改为**直接 fetch 已知权威 URL**（官方文档站 / 一手源码 / 官方帮助中心）。以下来源在本轮**未能取得原文**：Signal 备份页（403）、Apple「高级数据保护 / 恢复密钥」页（429）、Goodreads 官方导入导出帮助（404）、The StoryGraph 官网 FAQ（403）、OneDrive 图标说明页（404）、Readwise CSV 字段专页（404）、Things / Day One 同步状态专页（抓到的不是目标页）。相关结论一律标「待核实」或改用可核实的替代来源。

## 摘要（5 条可执行）

1. **「已同步」必须是一个可点开的状态位，而不是一句 summary 字符串。** Obsidian 的做法是四态图标（已同步／同步中／已暂停／未连接）+ 点击弹出五项菜单（暂停或继续、版本历史、活动日志、已删除文件、同步设置）+ 可按「全部／错误／跳过／合并冲突」筛选并搜索的活动日志。微光现在只有 `MergeReport::summary()` 一句话（`crates/core/src/sync.rs`），用户无法回答「哪一条没上去、为什么」。
2. **冲突要显式化到「策略 + 副本 + 筛选」三层。** Obsidian 自 1.9.7 起让用户选「自动合并」或「另存冲突副本」，副本命名 `原名 (Conflicted copy 设备名 YYYYMMDDHHMM).md`，原文件保留远端版本；Syncthing 则一律生成 `<名>.sync-conflict-<日期>-<时间>-<修改者>.<ext>` 并让副本继续同步到所有设备。微光当前对同 CFI 的两条不同批注是**静默丢远端**（`merge_highlights`），必须补冲突记录。
3. **恢复密钥要走「生成 → 保存 → 复述校验 → 定期复验」四步，并写明「我们无法替你恢复」。** 1Password 的 Emergency Kit 是 PDF（含登录地址、邮箱、Secret Key、口令填写位、Setup Code 二维码）并建议打印、抄写口令、给信任的人一份；Proton 明确提醒**不要**把恢复短语存在自家云盘／密码管理器里（会被一起锁在门外）；Obsidian 写明忘记密钥后数据「永久无法使用」并给出六步重建流程。
4. **当前架构没有「设备」这个概念，因此撤销设备与密钥轮换都不存在——这是 P0 的诚实缺口。** 同步是「单文件快照 + 全端共享一句口令」（`crates/core/src/sync_client.rs`：`glow-sync/snapshot.json`；`e2ee.rs`：PBKDF2 + AES-256-GCM 信封里没有 key id、没有设备字段）。开启 E2EE 后，**旧的明文快照仍留在 GitHub 仓库历史／同步盘历史里**；口令最短只要 6 位（`derive_key`），与「零知识」承诺不匹配。
5. **导入要做成向导 v2：来源 → 预检（格式／截断／重复）→ 预览映射 → 分批进度 → 可撤销。** 一手细节已足够写死规则：微信读书 `file_import` 用 `status=3` 表示「书架已有相同内容」；Readwise 说明 Kindle 划线受出版方导出上限（约 10%–20% 正文）截断且**只有 location 数字、没有页码**；Goodreads CSV 的 ISBN 被包成 `="978…"`、`My Rating=0` 表示未评分、日期为 `2026/03/14` 且手改后可能不一致；Simplenote 则公开声明导入**不合并、不去重**。

## 关键发现

### A. 用户如何感知「已同步」

1. **Obsidian Sync 的状态图标是四态，且颜色只是辅助。** 已同步（通常绿色）／同步中（通常紫色）／已暂停（通常紫色）／未连接（通常红色）；位置在桌面状态栏与移动端右侧栏。点击弹出菜单含：暂停或继续、版本历史（未打开笔记时置灰）、打开活动日志、已删除文件、同步设置。
   - 来源：<https://help.obsidian.md/sync/messages>（本次读取的原始 Markdown：<https://publish-01.obsidian.md/access/f786db9fac45774fa4f0d8112e232d67/Obsidian%20Sync/Status%20icon%20and%20messages.md>）
   - 证据类型：官方文档｜置信度：高
   - 落地要点：微光 DESIGN §2.3 规定「颜色不作为唯一提示」，因此四态必须**图标形状 + 文案 + 颜色**三重表达。

2. **Obsidian 的活动日志有分类、筛选、搜索，并且明确告知「关掉应用后日志不保留，出问题请先复制」。** 分类为常规／错误／跳过／账户／网络；筛选器为 All / Errors / Skipped / Merge Conflicts；入口三处（点状态图标、设置 → Sync → Activity log、命令面板）。具体消息文案可整套照抄其**语义**：`Connecting to server`、`Connected to server. Detecting changes...`、`Fully synced`、`Merging conflicted file`（合并而非覆盖，不满意可用版本历史或文件恢复回退）、`Rejected server change`（远端比本地旧，保留本地、忽略远端）。
   - 来源：同上｜证据类型：官方文档｜置信度：高

3. **同一份文档还给了「跨系统文件名非法字符」清单**：文件系统保留字符 `/ \ : * ? " < > |`、结尾空格或句点、Windows 保留设备名（CON、PRN、AUX、NUL、COM1–COM9、LPT1–LPT9）、Obsidian 链接用字符 `# ^ [ ]`、多个句点或 emoji（部分 Android 拒绝）。跳过消息为 `Unable to download file with illegal name`，并要求在源设备改名后重新上传。
   - 来源：同上｜证据类型：官方文档｜置信度：高
   - 落地要点：微光导出 Vault／备份包时同样会踩 Windows 260 字符与保留名问题（见发现 14）。

4. **Dropbox 用「六个文件级图标 + 五个任务栏图标」区分状态，并且刻意把「上传中／下载中／有问题或等待上传」合并成同一个旋转箭头。** 文件级：已同步且可离线（绿勾）／仅在线（云）／已同步但非用户显式标记（白底绿边勾）／更新中或有问题（双箭头）／无法更新（红圈白叉）／被忽略（灰圈减号）／**棕色盒子 = OneDrive 造成的同步冲突**。任务栏级：完全同步、同步中、已暂停、未联网、发生错误。窗口左下角文案为 `Your files are up to date`。
   - 来源：<https://help.dropbox.com/sync/sync-icons>
   - 证据类型：官方文档｜置信度：高
   - 研究者推断：把「进行中」与「有问题但还在排队」合并成一个图标，是**用户投诉的常见来源**；微光应把「等待重试」单列一态。

5. **Simplenote 把同步新鲜度下沉到单条笔记：信息面板里同时显示 Synced 与 Modified 时间，「Synced 早于 Modified，或新笔记根本没有 Synced 时间」＝这条只存在于本机。** 并且给出最狠的一句警告：**同步没确认前不要登出**，登出会删除尚未同步的笔记且无法从历史恢复；清应用数据、重装同理。
   - 来源：<https://simplenote.com/help/>
   - 证据类型：官方文档｜置信度：高
   - 落地要点：微光最该抄的是「**逐条未同步标记**」——例如手账条目、划线在未推送时显示一个「仅本机」细标，而不是全库一个状态。

### B. 首次配对与设备身份

6. **Obsidian 的首次开启刻意「先连接、但不要立刻开始同步」**：连上远端库后官方要求先关掉「Exclude Folders / Start Syncing」弹窗，去检查选择性同步与配置同步开关，改完设置要**重启应用**，然后才出现 `Start Syncing` 或 `Resume` 按钮。同步完成以右下角绿色对勾 + 日志出现 `Fully synced` 为准。
   - 来源：<https://help.obsidian.md/sync/setup>
   - 证据类型：官方文档｜置信度：高

7. **同一份设置文档里有三条微光必须照抄的前置提醒**：①「A syncing service is not a backup」并建议先有备份体系；②若当前库已经在 iCloud／OneDrive／Dropbox 等同步目录里（或不确定），先读迁移说明再继续（双重同步会让文件反复消失）；③**必须给设备起名**，否则同步日志无法阅读。
   - 来源：同上｜证据类型：官方文档｜置信度：高

8. **Syncthing 的配对是「双向确认」而不是「分享链接」**：两台设备都必须知道对方的 Device ID 才能建立连接；Device ID 是证书 SHA-256 指纹的人类可读编码，**官方明确说它不敏感**（「知道 ID 也不能建立连接或拿到文件列表，伪造 ID 等于伪造任意 TLS 证书」）；官方解释「设置比 Resilio 复杂」是「安全优先于便利」，并称这是长期改进方向。丢失设备时应在其它设备上撤销其访问权。
   - 来源：<https://docs.syncthing.net/users/faq.html>、<https://docs.syncthing.net/users/security.html>
   - 证据类型：官方文档｜置信度：高
   - 落地要点：微光若做「扫码／设备码配对」，应把它定位成**降低输入成本**，安全边界仍由「两端都要确认 + 口令」承担；不要把二维码当成秘密。

9. **1Password 的跨设备配对用 Setup Code 二维码**，与 Emergency Kit 同一份 PDF 内（登录地址、邮箱、Secret Key、口令填写位、Setup Code）。
   - 来源：<https://support.1password.com/emergency-kit/>（页面标注 Published: August 17, 2026）
   - 证据类型：官方文档｜置信度：高

### C. 冲突的可视化与处理

10. **Obsidian 的冲突定义与处理是分类型的**：同一文件在两台设备都改过且未同步即冲突，离线越久越容易发生。Markdown 用 Google diff-match-patch 合并；其它文件类型（含 Canvas）用「最后修改者胜」；设置类 JSON 是「本地键覆盖远端键」的合并。
    - 来源：<https://help.obsidian.md/sync/troubleshoot>
    - 证据类型：官方文档｜置信度：高

11. **自 Obsidian 1.9.7 起冲突策略可由用户选**：`Automatically merge`（默认，可能产生重复文本或格式问题，需手工修）与 `Create conflict file`（生成独立冲突文件，用户自己比对合并）。冲突文件命名 `original-note-name (Conflicted copy device-name YYYYMMDDHHMM).md`，**冲突文件里是「检测到冲突的那台设备」的改动，原文件保留远端版本**；日志可按 Merge Conflicts 筛选或搜 `Conflict`。并且官方提醒该设置**是设备级的，必须在每台设备上各配一次**。
    - 来源：同上｜证据类型：官方文档｜置信度：高

12. **Syncthing 的冲突规则是确定性的、可复述的**：内容确实不同才叫冲突；**修改时间较旧的那个**被改名为 `<文件名>.sync-conflict-<日期>-<时间>-<修改者>.<扩展名>`；时间相同则「Device ID 前 63 位数值较大」的那台被标为冲突方；「修改 vs 删除」且删除胜出时，文件同样保留为冲突副本。冲突副本生成后**被当作普通文件继续同步**，因为冲突在其它设备上同样存在、而系统无法判断哪个「更好」。
    - 来源：<https://docs.syncthing.net/users/syncing.html>
    - 证据类型：官方文档｜置信度：高

13. **Syncthing 还把「大小写冲突」单独处理**：Windows／macOS／Android 视为同一名字的两份文件无法同时落盘，会被报告为 case conflict，且**哪一个胜出不可预测**，只能人工统一命名；同时说明 1.9.0 之前会因此互相覆盖丢数据。
    - 来源：同上｜证据类型：官方文档｜置信度：高
    - 研究者推断：微光书架按 `book.id`（64 位哈希）而非文件名标识书籍，天然规避了大小写冲突；但**导出到文件系统**时仍会遇到（同一书名导出两次 → `书名.md` 与 `书名 (1).md`），需要在导出层定义确定性命名。

### D. 离线、重连、失败与重试

14. **Syncthing 的「多久才算变了」有明确参数**：watcher 累积 10 秒（`fsWatcherDelayS`）才触发扫描，**删除再多延迟 1 分钟**；默认每小时一次全量扫描，实际间隔在设定值的 3/4–5/4 之间随机以避免同时扫描；块大小随文件大小在 128 KiB–16 MiB 之间，每块 SHA-256；**从不直接写目标文件**，先写临时副本再原子替换，出错时临时文件最多保留 1 天。
    - 来源：<https://docs.syncthing.net/users/syncing.html>、<https://docs.syncthing.net/users/faq.html>
    - 证据类型：官方文档｜置信度：高
    - 落地要点：微光的「保存后多久同步」应给出可解释的延迟说明，且**删除要比新增更保守**（与 §3.3 的 5 秒撤销、墓碑延迟删除一致）。

15. **Obsidian 对「远端消失」是诚实且具体的**：`Vault not found` 会在三种情况下出现——远端库被别的设备删除、**订阅停用超过 30 天导致远端库被移除**、订阅取消或退款导致删除；处理是断开并新建远端库，同时保证本地数据保留。断线消息为 `Disconnected from server / Unable to connect to server`，并说明会周期性重连。
    - 来源：<https://help.obsidian.md/sync/messages>
    - 证据类型：官方文档｜置信度：高

16. **微光当前的失败处理只有「报错 + 请再点一次」**：`github_put_file` 遇到 HTTP 409（远端刚被另一台设备更新）返回「云端同步快照刚刚被另一台设备更新，请再点一次同步即可自动合并。」——没有自动重试、没有把「本地已按过期远端合并过」这件事告诉用户，失败时 `last_sync_at` 也不会更新。
    - 来源：本地源码 `crates/core/src/sync_client.rs`（`github_put_file`、`sync_github`）
    - 证据类型：一手源码｜置信度：高

### E. 零知识 E2EE 的用户教育

17. **1Password 的 Emergency Kit 是「一份可打印的 PDF + 明确的存放建议」**：建议打印一份放在保险箱／与护照或出生证明放一起；把账户口令手写在至少一份打印件上（若开了两步验证，连同 16 位密钥一起抄）；另存一份到个人云存储；**给一个信任的人一份**（配偶或遗嘱受益人）。并直说：如果不写口令，Emergency Kit 仍然重要，因为它保住了 Secret Key。
    - 来源：<https://support.1password.com/emergency-kit/>
    - 证据类型：官方文档｜置信度：高

18. **Proton 的恢复短语是 12 个词、一次性备用口令，可下载 PDF 或复制；官方特别警告不要把它存在 Proton Drive 或 Proton Pass 里——「被锁在门外时你将无法访问 Proton 的任何服务」。** 另说明：若用邮箱／短信重置口令，部分加密数据仍会被锁住，只有恢复短语能解锁。
    - 来源：<https://proton.me/support/recovery-phrase>
    - 证据类型：官方文档｜置信度：高
    - 落地要点：微光的等价提醒是——**不要把恢复密钥只存在「被同步的那个目录」或「这台机器」上**。

19. **Obsidian 把「选哪种加密」放在建库那一刻，并给出最诚实的后果说明**：端到端加密为默认，标准加密由 Obsidian 托管密钥；原文是「如果忘记或丢失加密口令，你的数据将保持加密且永久不可用。我们无法为你恢复口令或任何加密数据」。忘记口令后的六步是：先整库备份 → 每台设备断开 → 在主设备新建远端库 → 等主设备出现绿勾 → 逐台连接（会提示库合并，属预期）→ 全部连完。技术细节公开为 AES-256 + scrypt 加盐 + GCM。
    - 来源：<https://help.obsidian.md/sync/security>
    - 证据类型：官方文档｜置信度：高

20. **Obsidian 主动披露 E2EE 的边界（值得直接抄进我们的「加密说明」）**：① 文件哈希是确定性加密的（相同内容 + 相同密钥与盐 → 相同密文哈希），攻击者若攻破服务器并能诱导上传指定文件，可探测「是否与此前上传的文件相同」；② **部分元数据不是端到端加密**：哪台设备上传或删除了文件、上传时间、以及加密路径与加密内容之间的映射，服务器可读；服务器若被攻破，攻击者可以篡改映射，让 A 文件的内容以 B 的路径下发（不泄露明文）。
    - 来源：同上｜证据类型：官方文档｜置信度：高
    - 落地要点：微光若把「设备名」写进明文提交信息（见发现 24），就属于这类元数据泄露，应在文案里承认或直接去掉。

21. **Obsidian 提供「可验证 E2EE」的一篇官方指南**（教用户如何在不信任官方的前提下验证数据在传输与服务器上是密文），并说明已完成第三方安全审计。
    - 来源：<https://obsidian.md/blog/verify-obsidian-sync-encryption/>（由 `sync/security` 页引用；本次未单独抓取该博文正文）
    - 证据类型：官方文档（引用）｜置信度：中

### F. 密钥轮换与加密版本

22. **Obsidian 的「密钥轮换」= 迁移助手，且被明确标为破坏性操作**：设置 → Sync → `Upgrade vault`（仅在有可用升级时出现）→ 再次确认备份 → **输入远端库名** → 选区域 → 设新口令 → 重新上传 → 其它设备重新连接。警告原文：远端数据会被替换、**全部版本历史丢失**；并且**所有设备都必须使用支持目标加密版本的客户端**。版本表：Sync version 3（2025-08-22，最低客户端 1.8.3）、version 0（2020-12-07，最低 0.9.21）。
    - 来源：<https://help.obsidian.md/sync/migrate>
    - 证据类型：官方文档｜置信度：高
    - 落地要点：「输入库名确认 + 先备份 + 明说会丢什么 + 其它设备要重连」是可以直接复用的四件套。

### G. 撤销设备

23. **行业现状是「撤销」能力参差**：Syncthing 官方要求丢失设备后从其它设备撤销其访问权（存在设备清单）；Simplenote 则公开说明**无法一次性远程登出所有设备**，只能逐台登出；Obsidian 的模型里根本没有设备清单（远端库 + 口令），撤销只能靠换口令重建。
    - 来源：<https://docs.syncthing.net/users/security.html>、<https://simplenote.com/help/>、<https://help.obsidian.md/sync/security>
    - 证据类型：官方文档｜置信度：高
    - 研究者推断：微光目前属于第三类。**最小可行的诚实方案是「撤销 = 轮换口令 + 逐台重连」并明说「撤销不会删除已下载到该设备的本地数据」**，而不是假装有设备级撤销。

### H. 导入体验

24. **微信读书官方 Skill 已升到 1.0.7**（R02 记录为 1.0.6），并给出可直接写进导入器的细节：统一入口 `POST https://i.weread.qq.com/api/agent/gateway`，`Authorization: Bearer wrk-…`；业务参数必须与 `api_name`、`skill_version` **平铺在 body 顶层**（包进 `params` 会导致分页失效）；笔记接口 `/user/notebooks` 用 `count` + `lastSort` 翻页；书架 `/shelf/sync` 的计数口径是 `books.length + albums.length + (mp 非空 ? 1 : 0)`；时间戳为 Unix 秒、阅读时长单位为秒；**文件导入的重复语义是一等公民**：HTML `status=0` 已入架、`status=3` 书架已有相同内容、Markdown `status=1` 仅表示已提交、`status=2` 需查 `errcode/errmsg`。
    - 来源：<https://github.com/Tencent/WeChatReading/blob/main/skills/SKILL.md>（本次读取 raw 版本）
    - 证据类型：一手源码（官方仓库）｜置信度：高

25. **Readwise 的 Kindle 导入文档把「格式与平台的真实限制」讲得很清楚**：Kindle 不提供 API，Readwise 用浏览器扩展读 `read.amazon.com/notebook`（只能读屏幕上有的，无法按书筛选，但会自动跳过重复）；**个人文档（侧载／邮件推送）的划线不会同步到云端**，只能用 USB 取 `My Clippings.txt` 或从 App 内笔记本分享到邮箱；出版方「版权导出上限」会让划线被截断，**通常约为正文的 10%–20%**，超出后划线变短；不以标点开头或结尾的片段会被自动加省略号；`amazon.co.jp` 与 `amazon.cn` 不兼容；**Kindle 划线只有 location 数字、没有页码**；连续 45 天没有新划线同步会发邮件提醒，登录态失效会在面板上显示一个橙点。
    - 来源：<https://docs.readwise.io/highlights/docs/importing-highlights/kindle>
    - 证据类型：官方文档｜置信度：高

26. **Kobo 同理**：只有从 Kobo 商店购买的书会同步到云端；侧载文档要插 USB 从设备数据库里取（Readwise 指向社区工具 October）；只支持 Rakuten Kobo 登录方式；该导入功能仍标 beta。
    - 来源：<https://docs.readwise.io/highlights/docs/importing-highlights/kobo>
    - 证据类型：官方文档｜置信度：高

27. **Simplenote 的导入承诺是「全部当新笔记」，并把不去重写进文档**：支持 Simplenote JSON、纯文本／Markdown、Evernote `.enex`（仅桌面），可浏览选择或**直接拖进导入窗口**，可勾选「对所有笔记启用 Markdown」；原文：导入工具会把导出文件里的所有内容作为新笔记导入，**不会合并到已有笔记，也不会忽略重复笔记**。
    - 来源：<https://simplenote.com/help/>
    - 证据类型：官方文档｜置信度：高
    - 落地要点：这是反面教材。微光的导入必须**默认去重 + 明说去重规则 + 允许用户改判**。

28. **Goodreads 导出只有一个 CSV，字段与坑位可枚举**（来源为第三方博客，标注 facts checked 2026-09-05；官方帮助页本轮 404）：`Book Id`、`Title`、`Author`、`ISBN`/`ISBN13`（被包成 `="9781234567890"` 以防 Excel 科学计数法）、`My Rating`（1–5，**0 表示未评分**）、`Average Rating`、`Publisher`、`Number of Pages`、`Year Published`、`Original Publication Year`、`Date Read`/`Date Added`（`2026/03/14`，手改后格式可能不同，是导入落错日期的最常见原因）、`Bookshelves`（逗号分隔的自定义书架）、`Exclusive Shelf`（`read`/`currently-reading`/`to-read` 或自定义独占书架）、`My Review`、`Private Notes`、`Read Count`。**不包含**：好友、你对他人书评的评论、阅读挑战历史。文件在页面内生成，不发邮件；手机 App 无法导出。
    - 来源：<https://slowreadapp.com/blog/export-goodreads-library/>
    - 证据类型：第三方评测（自述已核对官方帮助）｜置信度：中

29. **同一篇第三方文章顺带给出了 The StoryGraph 的导出方式**（在个人资料 Manage Account 发起、**通过邮件发送**，并且文件自己标注了 Did Not Finish），以及一个竞品导入器的 UX 细节：导入前把每个书架列给用户逐个决定「变成标签还是变成独立书架」，与已有同名的书架合并而不复制；重复书跳过并计数；封面在导入后陆续补齐。
    - 来源：同上｜证据类型：第三方评测｜置信度：中（StoryGraph 官方页面本轮 403，待核实）

### I. 导出与可携带性

30. **Readwise 的导出是「CSV 立即生成 + Markdown 模板化」**：CSV 一次导出全部划线；Markdown 走偏好页，用 **Jinja2 模板**自定义页面标题、元数据、划线小标题、以及一个可选的「本次新增／更新了哪些文件」的同步通知文件；默认标题模板是 `{{ title }}{% if not is_new_page %}(Updated {{ date }}){% endif %}`，默认元数据含作者、完整标题、分类与 URL。已导出的划线若在 Readwise 侧被编辑或加标签，**不会回传**；要重新导出必须先在目标 App 里删掉旧页面，再在导出设置里选中该文档点刷新。
    - 来源：<https://docs.readwise.io/readwise/docs/exporting-highlights>、<https://docs.readwise.io/highlights/docs/exporting-highlights/markdown-csv>
    - 证据类型：官方文档｜置信度：高
    - 落地要点：「单向 + 追加 + 明确的刷新流程」是导出功能最不容易被骂的语义；微光 §8 能力 28 应照此写死。

31. **Notion 的导出文档暴露了四个用户预期落差**：① Callout 块导出为 HTML（Markdown 无等价物）；② 数据库只能导出「当前视图或默认视图」，不支持一次导出所有视图；③ 整工作区导出**通过邮件发链接、链接 7 天过期、最长可能处理 30 小时**，且**无法通过重新上传导出内容来重建工作区**；④ Windows 默认 260 字符路径上限会让含子页面的 zip 无法解压，官方给两个办法：导出时取消「为子页面创建文件夹」或改用 7-Zip。另有：PDF 导出失败会自动降级为 HTML；「包含私人页面」开关默认关闭。
    - 来源：<https://www.notion.com/help/export-your-content>
    - 证据类型：官方文档｜置信度：高
    - 落地要点：微光的本地导出必须**同步写盘、成功才报完成**（这是我们对 Notion 的天然优势，要写进文案）；导出 zip 要**主动限制路径长度并在超限时降级为扁平结构**。

32. **Simplenote 的导出形态**：桌面端导出为 zip，**每个笔记的文件名是该笔记的第一行**；Android 导出为可改名保存的 `simplenote.json`；iOS 不能导出（只能复制粘贴）。
    - 来源：<https://simplenote.com/help/>
    - 证据类型：官方文档｜置信度：高

### J. 本地优先产品的「数据安全感」界面

33. **Nextcloud 的完整性检查给了「健康检查报告」的标准结构**：错误分四类 `INVALID_HASH`／`MISSING_FILE`／`EXTRA_FILE`／`EXCEPTION`；管理页提供三个动作——文档链接、列出无效文件、重新扫描；明细里同时给出 `expected` 与 `current` 哈希；修完点 `Rescan…` 复验；命令行有 `occ integrity:check-core` 与 `occ integrity:check-app`。
    - 来源：<https://docs.nextcloud.com/server/latest/admin_manual/issues/code_signing.html>
    - 证据类型：官方文档｜置信度：高

34. **Apple 的「最近删除」是 30 天可恢复、永久移除后不可恢复**；App Review 指南 5.1.1(v) 要求「支持创建账户的 App 必须同时在 App 内提供账户删除」，并要求「没有显著账户功能的 App 应允许不登录使用」。
    - 来源：<https://support.apple.com/zh-cn/guide/icloud/>（本次抓取到的页面标题为《在 iCloud.com 上恢复已删除的文件》，原请求 URL 被重定向，canonical 地址待核实）、<https://developer.apple.com/app-store/review/guidelines/>
    - 证据类型：官方文档｜置信度：中（iCloud 页）／高（App Review 指南原文可读）

35. **SQLite 官方 PRAGMA 文档提醒两件与「健康检查」直接相关的事**：未知 PRAGMA 会被**静默忽略**（拼错不会报错，健康检查可能假通过）；自 3.46.0（2024-05-23）起推荐用 `PRAGMA optimize` 代替手工 `ANALYZE` + `analysis_limit`。文档同时列出 `integrity_check` 与 `quick_check` 两个检查命令。
    - 来源：<https://www.sqlite.org/pragma.html>
    - 证据类型：官方文档｜置信度：高

36. **Obsidian 的版本历史保留期是分档的**：标准档笔记保留 1 个月、Plus 档 12 个月，**附件的旧版本只留两周**；删除或改名的文件在「设置 → Sync → Deleted files → View」里按版本恢复，支持勾选或 Shift+点击**批量恢复**（批量恢复的条目不能先预览）；设置文件也有版本历史，恢复后需重启生效。
    - 来源：<https://help.obsidian.md/sync/version-history>
    - 证据类型：官方文档｜置信度：高
    - 落地要点：微光没有云端版本历史，因此「删除可逆」必须由本地实现——DESIGN §3.3 的 5 秒撤销太短，建议对**同步墓碑与备份包**引入「最近删除」区（保留 N 天）。

### K. 微光现有实现的关键事实（用于差距表）

37. **加密信封是自描述的，但没有 key id、没有设备维度**：`glow-e2ee-v1` + `pbkdf2-hmac-sha256`（默认 150 000 次，下限 50 000、上限 1 000 000）+ `aes-256-gcm`，salt 16 字节、nonce 12 字节，AAD 分为 `glow-sync:snapshot`、`glow-sync:book:{id}`、`glow-backup:snapshot`、`glow-backup:asset:{path}`。恢复密钥生成器是 80 位 CSPRNG、格式 `GLOW-XXXX-XXXX-XXXX-XXXX`（32 字符无歧义字母表）；口令强度分「偏弱／良好／高强度」，但**实际下限只有 6 个字符**。
    - 来源：`crates/core/src/e2ee.rs`｜证据类型：一手源码｜置信度：高

38. **同步是「拉 → 解密 → 无冲突合并 → 加密 → 推」的单文件模型**，防降级已实现（`should_encrypt = settings.e2ee_enabled || remote_was_encrypted`，远端已加密时不允许退回明文）。但：设备名取自 `COMPUTERNAME`/`HOSTNAME`（兜底 `GlowDesktop`），不可编辑、不稳定；**明文模式的提交信息里带设备名，加密模式才隐去**；只有 EPUB 会被同步（`books/{id}/book.epub`），**超过 15 MB 的书被静默跳过**，非 EPUB 格式的书既不上传也不下载。
    - 来源：`crates/core/src/sync_client.rs`｜证据类型：一手源码｜置信度：高

39. **合并语义里有四处「静默丢信息」**：① 同 CFI 的两条划线，本地有批注时远端批注被丢弃（只补本地缺失的 note/color）；② 手账 `favorite` 是「或」运算，**在 A 端取消收藏会被 B 端的收藏覆盖回去**；③ 自定义主题只并入本地没有的 ID，本地改动永远胜出、删除无墓碑；④ `soundscape_mix` 在 `merge_state_with_snapshot` 中**完全没有合并分支**（远端混音被本地覆盖）。墓碑上限 500 条且按先进先出淘汰、不带时间戳。
    - 来源：`crates/core/src/sync.rs`（`merge_highlights`、`merge_state_with_snapshot`、`union_tombstones`）｜证据类型：一手源码｜置信度：高（本次通读了该文件的合并函数与测试区；`soundscape_mix` 未出现合并分支）

40. **备份与健康检查的现状**：备份格式 `glow-backup-v1`（`manifest.json` + `snapshot.json`／`snapshot.glowenc`），单书上限 64 MB、总量上限 512 MB，manifest 只有 `format / app_version / created_at / encrypted / book_count / journal_count / highlight_count / book_files_included`——**没有任何校验和、没有最低版本字段**；恢复是合并（`RestoreReport` 给出新增／更新／合并划线／新增手账／新增主题／恢复书文件）。健康报告字段较全（库是否 OK、schema 版本、FTS 条数、各类计数、缺失书名、孤儿目录、可回收字节、E2EE 与口令是否配置、同步模式），但 `is_healthy()` **只判断 `db_ok` 与「缺失书名」是否为空**，FTS 计数不符与孤儿目录不计入。
    - 来源：`crates/core/src/diagnostics.rs`｜证据类型：一手源码｜置信度：高

## 可直接落地的规格

### S1　同步状态位（四态 + 菜单 + 位置）

| 状态 | 图标（形状必须可区分） | 中文文案 | 英文文案 | 语义色（§2.2） |
|---|---|---|---|---|
| 已同步 | 实心圆 + 对勾 | 已同步 · {相对时间} | Synced · {relative} | Success（苔松／青瓷） |
| 同步中 | 两支环形箭头 | 正在同步…（{n}/{m}） | Syncing… ({n}/{m}) | 中性 `muted` |
| 等待重试 | 环形箭头 + 竖线（区别于「同步中」） | {n} 项等待重试 | {n} items waiting | Warning（赭／蜜） |
| 未连接／离线 | 云 + 斜杠 | 离线 · 改动只在本机 | Offline · changes stay on this device | 中性 `muted` |
| 失败 | 圆 + 叉 | 同步未完成 · 查看原因 | Sync incomplete · see why | Danger（砖红／珊瑚） |

- **位置**：不新增首屏常驻项（守住 §1.2 预算）。默认只在「菜单」内一行与「设置 → 同步与备份」卡片顶部；**只有「失败」与「等待重试」会额外出现一次性非阻塞提示**（可关闭、不占预算、不弹窗）。
- **点击后菜单（5 项，仿 Obsidian）**：立即同步／暂停或继续、查看活动日志、查看冲突（仅在有冲突时可点，否则置灰）、已删除与墓碑、同步设置。
- **逐条未同步标记**（仿 Simplenote）：手账条目、划线、书目在「本机有、远端未确认」时显示一枚 12px 细标「仅本机」/「Only here」，同步确认后消失；判定用 `dirty` 标记而非时间比较。

### S2　活动日志（分类、筛选、保留）

- 分类：常规／错误／跳过／冲突／网络／账户（本地优先产品可去掉「账户」）。
- 筛选：全部／错误／跳过／冲突；搜索框（按书名、文件名、消息）。
- 保留：本地环形缓冲 **2000 条或 30 天**（Obsidian 的「关掉应用就没了」对排障不友好，我们做得更好）；提供「复制为纯文本」与「导出脱敏日志」。
- 消息文案（直接可用，语义照抄 Obsidian）：
  - 正在连接同步位置…／Connecting to the sync location…
  - 已连接，正在比对改动…／Connected. Comparing changes…
  - 已全部同步／Fully synced
  - 已合并冲突文件（未覆盖）／Merged a conflicted file (nothing overwritten)
  - 已拒绝较旧的远端改动／Rejected an older remote change
  - 已跳过：文件名在目标系统不可用／Skipped: file name not usable on the target system

### S3　冲突策略（三层）

| 层 | 规格 |
|---|---|
| 策略 | 设置 → 同步与备份 → 冲突处理：`自动合并（默认）`／`另存冲突副本`。**这是设备级设置，界面必须写明「每台设备都要各设一次」**（Obsidian 的原话级教训）。 |
| 副本命名 | `{原名} (冲突副本 {设备名} {YYYYMMDDHHMM}).{ext}`；冲突副本放原目录，内容为**检测到冲突的那台设备**的版本；原文件保留远端版本（与 Obsidian 一致）。 |
| 冲突详情 | 抽屉内并排显示两版差异（文本用词级 diff），三个动作：`采用本机`／`采用远端`／`两个都留`。任何动作都**不覆盖未选择的另一版**，先复制成副本再改。 |
| 覆盖范围 | 划线批注（当前静默丢远端）、手账条目（`favorite` 冲突）、自定义主题（当前本地永远胜出）、声景混音（当前完全不合并）——四处都要产生冲突记录或明确的「以哪端为准」。 |
| 不可合并项 | 书籍进度与位置：`updated_at` 较新者胜；时间相同则进度较远者胜；**两者都不同且都较新时，提示「两个位置都在，选一个」**，不静默取其一。 |

### S4　首次开启（流程图 + 文案）

```text
设置 → 同步与备份
  └─ 选择方式：GitHub 私有仓库 ／ 本地同步盘目录
       └─ [前置检查] 该目录是否已被别的同步工具接管？
            ├─ 是 → 「这个目录已经在被另一个同步工具同步。
            │        同时用两个同步工具，文件会互相覆盖或反复消失。
            │        建议改用独立目录。」 [仍然继续] [换一个目录]
            └─ 否 ↓
       └─ 启用零知识加密（默认开）
            └─ 生成恢复密钥 → [S5 四步] → 未完成保存确认前，「立即同步」保持禁用
       └─ 设备名（必填，可改，默认取系统名）
       └─ 测试连接（写探针文件 → 读回 → 删除）
       └─ 「开始同步」（仿 Obsidian：连接成功 ≠ 开始同步，先给一次设置复核）
            └─ 首次同步结果页：新增 N 本 / 合并 M 条划线 / 跳过 K 项 / 失败清单
```

### S5　恢复密钥（四步 + 撤销 + 轮换）

```text
① 生成   → 展示一次：GLOW-XXXX-XXXX-XXXX-XXXX（等宽字体、可显隐、默认遮蔽）
② 保存   → [保存为 PDF（打印页）] [复制] ；三条存放建议（Proton 式反例提醒）：
            「不要只存在这台电脑上，也不要只存在正在同步的那个目录里。」
③ 复述   → 输入后 4 位校验（防止「复制了但没存下来」）；通过后才允许首次同步
④ 确认   → 「我已把恢复密钥存到这台电脑以外的地方」勾选；状态写入本地并在
            健康检查里显示「恢复密钥：已确认（2026-12-19）/ 未确认」
   之后：每 90 天在健康检查里提示一次「还能找到恢复密钥吗？」，可一键「我确认还在」
```

- **忘记口令的诚实文案**（照 Obsidian 的口径）：「密钥不在我们这里，也没有后门。丢了它，云端的密文就永远是密文——我们无法替你恢复。**本机的书、划线、手账不受影响**。要继续同步，请在每台设备上新建同步位置并重新分发新密钥。」
- **撤销设备（当前架构下的最小可行）**：设置 → 设备清单（本地记账：设备名、首次出现、最后同步、是否有未同步改动）→ `撤销这台设备` → 明确三句话：① 撤销＝立刻换新密钥，其它设备需要重新输入；② **已经下载到那台设备的本地数据不会被删除**；③ 旧密钥加密的历史快照仍可被旧密钥解开——若要彻底作废，勾选「同时重建同步位置（清空历史）」，需**输入同步位置名称确认**（仿 Obsidian 迁移助手）。
- **密钥轮换**：与撤销同一条路径；界面必须列出「会失去什么」：远端历史版本、其它设备需重连、以及「旧密文仍在仓库历史中」这一条。
- **下限修正**：E2EE 开启时把口令下限从 6 位提到 **12 位**，或直接强制使用生成的恢复密钥；保留 `passphrase_strength` 的三档文案。

### S6　失败与重试状态机

| 事件 | 界面 | 自动重试 | 用户动作 |
|---|---|---|---|
| 409 远端刚被更新 | 「另一台设备刚刚也同步了。再试一次就会把两边的改动合在一起。」 | **自动重跑一次**（重新拉取 → 合并 → 推送），最多 2 次 | 失败后给「再试一次」 |
| 401/403 令牌失效 | 「同步凭据已失效，需要重新填写。」 | 不重试 | 「去设置」 |
| 网络中断 | 「离线 · 改动只在本机」 | 指数退避（30s / 2m / 10m），恢复联网立即触发 | 手动「立即同步」 |
| 单本书上传失败 | 状态位转「等待重试」，书卡显示「未上传」细标 | 下次同步自动重试，最多 3 次 | 「查看原因」 |
| 单本书超过 15 MB | **必须显式告知**：「《X》体积 21 MB，超过 15 MB 上限，未上传。另一台设备会看到书名但打不开正文。」 | 不重试 | 「仍然上传」需显式开关 |
| 非 EPUB 格式 | 同上：「TXT/PDF/MD 暂不随同步传输」 | — | — |
| 解密失败 | 「密钥不对，或这份密文已损坏。」区分两种：换密钥重试一次仍失败 → 判为损坏，保留密文不覆盖本地 | 不重试 | 「换密钥」「导出损坏样本」 |
| 远端被清空 | 「同步位置里的快照不见了（可能被删除或超过 30 天未同步被清理）。本机数据完好。」 | 不自动推送（避免把空快照推上去） | 「重新建立」需确认 |

### S7　导入向导 v2

```text
① 来源   [微信读书] [Kindle · My Clippings.txt] [Kobo] [Readwise · CSV/MD]
         [Goodreads CSV] [StoryGraph CSV] [通用 CSV] [本地文件 / 文件夹 / 拖放]
② 预检   格式识别 → 编码 → 体积 → DRM/加密 → 重复 → 预计条数 → 截断告警
③ 预览   书架/状态/评分/日期/标签的映射表（逐列可改），重复项默认跳过
④ 执行   分批（每批 ≤ 200 条）、真实进度、失败可单条重试、可离开页面继续
⑤ 结果   新增 N / 跳过重复 M / 失败 K（清单）+ 「撤销本次导入」
⑥ 收尾   封面补抓、未能定位的划线清单、来源徽标写入 provenance
```

预检规则（可直接实现）：

| 来源 | 识别 | 必处理 | 告警 |
|---|---|---|---|
| 微信读书 | 需 `wrk-` 密钥；`/user/notebooks` 翻页（`count` + `lastSort`） | 时间戳秒 → 日期；阅读时长秒 → 分钟；书架计数按 `books + albums + mp` | `file_import` 返回 `status=3` 视为重复，不报错 |
| Kindle | `My Clippings.txt`（`==========` 分隔） | 只有 location 数字 → 用**文本锚定**在本书全文模糊匹配，匹配失败标为「未定位划线」，**不伪造 CFI** | 划线以 `…` 结尾或长度异常 → 「可能被原平台截断（出版方导出上限约 10%–20%）」 |
| Goodreads CSV | 列名匹配（`Book Id`/`Exclusive Shelf`/`My Rating`…） | 剥离 `="…"`；`My Rating=0` → 未评分；`Exclusive Shelf` → 在读／想读／完读；`Bookshelves` → 标签；`Date Read` 解析 `YYYY/MM/DD`，解析失败保留原串并提示 | 不包含好友、他人书评评论、阅读挑战历史（一句说明） |
| StoryGraph | CSV（邮件获取） | 自带 DNF 标记，无需猜书架名 | 官方页面本轮不可达，字段待核实 |
| 通用 CSV | 列名猜测（6 种语言） | 未识别列默认丢弃并在预览里列出 | 「有 N 列未能识别」 |

- **重复检测键**：本地文件用 SHA-256；跨源书目用 `(规范化书名, 规范化作者, ISBN13?)`；划线用 `(book_key, 文本哈希, 位置提示)`。命中重复默认跳过并计数，预览里可逐条改判「仍然导入」。
- **撤销**：导入完成后 30 秒内提供「撤销本次导入」（按批次记录 `import_batch_id`）；超过窗口后在「设置 → 同步与备份 → 导入记录」里保留 7 天可回滚。
- **锁态**：手账上锁时，导入只写书目与划线，手账类条目一律延后并提示（对齐 §5）。

### S8　导出与 `.glowbackup` 规格补全

- `manifest.json` 增补：`schema_version`、`min_app_version`、`snapshot_sha256`、`files: [{path, bytes, sha256}]`、`e2ee: {kdf, iterations, cipher, aad}`、`created_by_device`。
- 恢复流程改为：**先校验 → 再解密 → 再合并**；校验失败给「哪几个文件哈希不符」，不进入合并。
- 恢复提供两种模式：`合并恢复（默认）`／`替换恢复`（需输入 `REPLACE` 确认，且执行前自动生成一份当前状态的备份包）。
- 导出到文件系统：单文件路径超过 **200 字符**时降级为扁平命名 `{书名}-{短哈希}.md`；禁用 Windows 保留名与 `/\:*?"<>|`；导出完成以**写盘成功**为准，同步返回路径与字节数（对 Notion 的「邮件 + 7 天过期 + 30 小时」是明确优势）。
- 单书 Markdown / Obsidian Vault 的语义写死：**单向、追加、不回传**；刷新需「删除旧文件 → 重新导出」，并在导出页写明。

### S9　健康检查（分级 + 字段）

| 分级 | 判定 |
|---|---|
| 通过 | `db_ok` 且无缺失书、无孤儿目录、FTS 计数一致 |
| 需关注 | 存在孤儿目录／FTS 计数差／可回收字节 > 200 MB／**备份包超过 30 天**／**恢复密钥未确认**／同步超过 7 天未成功 |
| 需修复 | `db_ok=false`／有缺失书名／备份包校验失败 |

- 新增字段：`last_backup_at`、`last_backup_bytes`、`last_backup_verified`、`last_sync_ok_at`、`unsynced_item_count`、`recovery_key_confirmed_at`、`fts_expected_count`。
- 报告导出保持脱敏（无正文、无凭证），但**允许带哈希**：库文件 SHA-256、备份包 manifest 摘要，便于用户自己复算（对齐 §3.4.8 的「可重算 SHA-256」做法）。

### S10　10 条文案候选（中英）

1. 同步中｜「正在把这一页送到另一台设备…」／"Sending this page to your other device…"
2. 已同步｜「已同步 · 刚刚」／"Synced · just now"
3. 离线｜「离线中。你写的每一句都留在本机，联网后自动送达。」／"Offline. Everything you write stays here and goes out when you reconnect."
4. 失败｜「同步没有完成。书和笔记都在本机，一样都没丢。」／"Sync didn't finish. Your books and notes are all still here."
5. 冲突｜「这一条在两台设备上都改过。我们把两个版本都留下了，由你决定。」／"This was edited on two devices. We kept both versions for you to choose."
6. 恢复密钥｜「这串字符是唯一能解开云端数据的钥匙。请把它存到这台电脑以外的地方。」／"This key is the only way to unlock your synced data. Keep a copy somewhere other than this computer."
7. 忘记密钥｜「密钥不在我们这里，也没有后门。丢了它，云端的密文就永远是密文。」／"We don't have your key and there is no back door. Without it, the encrypted copy stays locked forever."
8. 撤销设备｜「撤销后，那台设备将无法再同步。它已经下载到本机的内容不会被删除。」／"After revoking, that device can no longer sync. What it already downloaded stays on it."
9. 备份完成｜「备份已写入：{n} 本书 · {m} 条划线 · {k} 篇手账（{size}）。」／"Backup written: {n} books · {m} highlights · {k} journal entries ({size})."
10. 导入重复｜「有 {n} 条与书架上已有的内容相同，已跳过。想保留两份可以逐条改判。」／"{n} items already exist in your library and were skipped. You can keep both, one by one."

## 对微光阅读的建议

**P0（立刻做）**

1. **把同步状态从一句话升级为四态状态位 + 活动日志**（S1/S2）。落点：`crates/core/src/sync_client.rs`（产出结构化事件而非 `summary` 字符串）、`crates/desktop/src/app/features.rs::settings_sync_card`（卡片顶部状态行 + 「查看日志」）、`modals.rs`（日志抽屉，沿用 `confirm-modal-overlay` 风格）。不新增首屏常驻项。
2. **停止静默丢信息**：划线批注冲突、手账 `favorite` 覆盖、主题本地永远胜出、`soundscape_mix` 不合并——四处至少先做到「产生冲突记录 + 可回退」（S3）。落点：`crates/core/src/sync.rs`（`merge_highlights`、`merge_state_with_snapshot` 新增 `conflicts: Vec<Conflict>`，`MergeReport` 增字段，不改表、不升快照版本）。
3. **补齐「诚实提示」三件套**：① 开启 E2EE 后旧明文仍在历史里；② 超过 15 MB 的书与非 EPUB 不会随同步传输；③ 密钥下限 6 位与零知识承诺不匹配（提到 12 位或强制生成密钥）。落点：`e2ee.rs`（下限常量与错误文案）、`sync_client.rs`（`books_failed` 之外新增 `books_skipped` 与原因码）、设置卡文案。
4. **409 自动重跑一次**（拉 → 合 → 推），失败再要求用户点击；失败时不要让用户以为「已经同步过了」。落点：`sync_client.rs::sync_github`。
5. **恢复密钥四步与「无法替你恢复」文案**（S5）。落点：`e2ee.rs`（生成与强度文案已有）、`features.rs::settings_sync_card`、健康检查新增「恢复密钥是否已确认」。

**P1（值得做）**

6. **导入向导 v2**（S7），先做微信读书、Kindle、Goodreads 三个来源 + 通用 CSV。落点：新建 `crates/core/src/importer/`（预检、映射、批次），书房「导入」入口扩展为向导（不增加书房首屏项，沿用「找书展开」的模式）。
7. **`.glowbackup` 增加校验与版本字段**（S8），并提供「校验备份包」入口。落点：`crates/core/src/diagnostics.rs`（`BackupManifest`、`RestoreReport`）。
8. **健康检查分级与新鲜度字段**（S9）。落点：`diagnostics.rs::HealthReport`（`is_healthy()` 拆成三档）、`features.rs::settings_diagnostics_card`。
9. **冲突副本 + 冲突详情抽屉**（S3 的第二、三层），命名与语义照 Obsidian；设备名可编辑。落点：`sync.rs`、`sync_client.rs::device_name`、设置卡。
10. **导出语义与路径安全**（S8 最后两条）。落点：`crates/core/src/exporter.rs`、手账「更多 → 导出」。

**P2（观察）**

11. **设备清单与撤销**（S5 撤销段）：先做「本地记账 + 撤销＝轮换口令」的诚实版本，等有真实多端用户后再评估每设备密钥（会动信封格式与快照版本）。
12. **最近删除区**（对齐 iCloud 30 天 / Obsidian 版本历史分档）：把同步墓碑与导入批次做成可恢复列表，替代单纯 500 条 FIFO。
13. **可验证 E2EE 说明页**：参照 Obsidian 的验证指南与「哪些元数据不是端到端加密」的披露，写一页「我们的加密边界」。
14. 观察 Things / Day One / Linear 的同步状态细节（本轮未取得一手页面），以及 Apple 高级数据保护的恢复密钥流程（429，待核实）。

## 与现有实现的差距

| 2026 事实 | 微光现状（含代码路径） | 差距 | 建议 |
|---|---|---|---|
| Obsidian 四态图标 + 五项菜单 + 可筛选日志 | `MergeReport::summary()` 一句话；`SyncOutcome.summary` 拼接电子书统计与 `[E2EE AES-256-GCM]` 后缀 | 无状态位、无日志、无冲突筛选 | S1/S2 |
| Obsidian 冲突策略可选 + 冲突副本命名 + 冲突筛选 | 同 CFI 划线远端批注被静默丢弃；`favorite` 是或运算；主题本地胜出；`soundscape_mix` 不合并（`sync.rs`） | 冲突不可见、不可回退 | S3 + P0-2 |
| Syncthing 冲突副本继续同步到所有设备 | 无冲突副本概念 | 冲突只发生在「赢的那一端」 | S3 |
| Obsidian「先连接、别急着同步」+ 设备名 + 双重同步警告 | 设置卡直接「启用 / 测试 / 保存 / 立即同步」（DESIGN §8 能力 30；`features.rs::settings_sync_card`） | 缺前置检查与设备命名 | S4 |
| 1Password Emergency Kit / Proton 恢复短语 / Obsidian「永久不可用」 | 有生成器与强度三档（`e2ee.rs`），DESIGN 仅写「填写或生成并备存密钥」 | 无保存确认、无复述校验、无定期复验、无「无法恢复」文案 | S5 |
| Obsidian 迁移助手（输入库名确认 + 列出损失 + 其它设备重连） | 无轮换路径；信封无 key id | 轮换＝只能换口令，历史密文仍可解 | S5 + P2-11 |
| Syncthing 要求撤销丢失设备；Simplenote 承认无法远程登出 | 无设备清单、无设备身份 | 「撤销设备」在当前架构下不存在 | S5 撤销段（P2） |
| Simplenote 逐条 Synced/Modified 与「登出会删未同步笔记」 | 无逐条未同步标记 | 用户无法知道哪条只在本机 | S1 |
| Dropbox 把「进行中」与「有问题」合并成一个图标 | 无 | 需单列「等待重试」 | S1 |
| 微信读书 `status=3` 重复语义；Readwise Kindle 截断与无页码；Goodreads 列与 `="…"` | 导入只有「选文件 / 拖入 / `Ctrl+O`」（§8 能力 01）；R02 S4 提到微信读书入口但无字段级规则 | 无预检、无映射预览、无去重规则、无截断告警 | S7 |
| Simplenote 明说导入不去重；Readwise 导出单向不回传 | §8 能力 28 未写单向语义与冲突策略（R02 已指出，本轮补具体做法） | 语义未写死 | S8 |
| Notion 导出：路径 260 字符、链接 7 天过期、无法重建 | 导出为本地写盘（优势），但无路径长度与保留名处理 | 需路径安全与同步完成语义 | S8 |
| Nextcloud 完整性四分类 + expected/current 哈希 + 重扫 | 备份包无任何校验和；健康检查只有通过/不通过 | 无完整性校验、无分级 | S8/S9 |
| iCloud 30 天最近删除；Obsidian 版本历史分档 | 手账删除 5 秒撤销；墓碑 500 条 FIFO 无时间戳 | 跨设备删除缺乏可恢复窗口 | P2-12 |
| Apple 5.1.1(v)：有账户就必须能删账户；无账户功能应允许免登录 | 微光无账户（符合），但同步依赖用户的 GitHub 令牌与仓库 | 需在卸载/清除数据流程里说明「删除本机数据不会删除你的 GitHub 仓库」 | 文案补一条 |

## 矛盾与缺口

**矛盾（记录不调和）**

1. **「E2EE 保护你」与「历史里仍有明文」**：微光开启 E2EE 后只保证**此后**的快照是密文；此前推送的明文快照仍留在 GitHub 仓库历史或同步盘的历史版本中。Obsidian 用「远端库迁移会删除旧数据与版本历史」来保证迁移后干净，微光没有等价动作。
2. **「零知识」与「6 位口令下限」**：`derive_key` 允许 6 字符口令，而 UI 同时宣传零知识加密；强度标签（偏弱／良好／高强度）存在但不阻断。
3. **「设备名只是显示名」与「它会泄露」**：`device_name()` 取系统名且写进明文提交信息；Obsidian 明确披露「哪台设备上传、何时上传」这类元数据不是端到端加密。微光既没有披露，也没有提供改名。
4. **「合并永不丢数据」与实际语义**：注释写「without ever losing concurrent highlights…」，但同 CFI 的远端批注、`favorite` 的取消、主题修改与声景混音都会丢；这是注释与实现之间的矛盾，应在修复前先改注释或改行为。
5. **「备份可恢复」与「恢复是合并」**：DESIGN §8 能力 32 写「旧包合并保留新笔记」，即恢复不覆盖；但用户对「恢复」的直觉是回到备份那一刻。需要把「合并恢复／替换恢复」讲清楚。
6. **Dropbox 的图标合并 vs Obsidian 的图标细分**：前者把等待与出错合并，后者把暂停与同步中分开。没有公开数据能判定哪种更好；建议按「用户是否会据此行动」来定——能行动的状态才单列。

**缺口（未能核实）**

- Apple「高级数据保护 / 恢复密钥」的具体流程与措辞（429）。
- Signal 备份恢复码的位数与流程（403）。
- Goodreads 官方导入导出帮助页原文（404）；列信息来自第三方博客。
- The StoryGraph 导出的字段与邮件流程（官网 403）。
- Readwise CSV 的确切列名（专页 404；只确认「CSV 立即生成全部划线」）。
- OneDrive 图标语义（404）、Things / Day One 同步状态（抓到的不是目标页）。
- Obsidian「可验证 E2EE」博文正文（未单独抓取）。
- 微信读书 Skill 1.0.7 的 `notes.md` / `shelf.md` 字段级说明（本轮只读了 SKILL.md）。
- `sync_client.rs` 第 400 行之后的推送重试与本地目录模式的收尾细节（本次只读到约 900 行）；`decrypt_or_parse_snapshot` 对「口令错误 vs 密文损坏」的区分文案未读。
- 移动端（能力 34）是否已有同步 UI：本轮未读 `crates/mobile-ffi`。

## 来源清单

**保留（一手 / 官方 / 直接相关）**

- Obsidian Help（本次均读取 publish 原始 Markdown）：状态图标与活动日志 <https://help.obsidian.md/sync/messages>；首次设置 <https://help.obsidian.md/sync/setup>；加密与元数据边界 <https://help.obsidian.md/sync/security>；加密版本与迁移助手 <https://help.obsidian.md/sync/migrate>；冲突处理 <https://help.obsidian.md/sync/troubleshoot>；版本历史与保留期 <https://help.obsidian.md/sync/version-history>
- Dropbox 同步图标 <https://help.dropbox.com/sync/sync-icons>
- Simplenote 帮助中心 <https://simplenote.com/help/>
- Syncthing 文档：安全原则 <https://docs.syncthing.net/users/security.html>；FAQ（含 Device ID、设置复杂度、审计日志）<https://docs.syncthing.net/users/faq.html>；同步机制与冲突处理 <https://docs.syncthing.net/users/syncing.html>
- 1Password Emergency Kit <https://support.1password.com/emergency-kit/>
- Proton 恢复短语 <https://proton.me/support/recovery-phrase>
- Notion 导出内容 <https://www.notion.com/help/export-your-content>
- Readwise 文档：导出总览与刷新语义 <https://docs.readwise.io/readwise/docs/exporting-highlights>；Markdown/CSV <https://docs.readwise.io/highlights/docs/exporting-highlights/markdown-csv>；Kindle 导入 <https://docs.readwise.io/highlights/docs/importing-highlights/kindle>；Kobo 导入 <https://docs.readwise.io/highlights/docs/importing-highlights/kobo>；其它来源 <https://docs.readwise.io/highlights/docs/importing-highlights/other-sources>
- 微信读书官方 Skill（SKILL.md，1.0.7）<https://github.com/Tencent/WeChatReading/blob/main/skills/SKILL.md>
- Nextcloud 完整性检查 <https://docs.nextcloud.com/server/latest/admin_manual/issues/code_signing.html>
- Apple App Review Guidelines（5.1.1(v)）<https://developer.apple.com/app-store/review/guidelines/>；Apple iCloud「恢复已删除的文件」（canonical 待核实）<https://support.apple.com/zh-cn/guide/icloud/>
- SQLite PRAGMA 文档 <https://www.sqlite.org/pragma.html>
- 本地源码（只读）：`crates/core/src/sync.rs`、`crates/core/src/sync_client.rs`、`crates/core/src/e2ee.rs`、`crates/core/src/diagnostics.rs`、`crates/core/src/lib.rs`；`DESIGN.md`（§1.2、§2.2、§2.3、§3.3、§3.4.8、§5、§8 能力 01/28/30/31/32/34）；`docs/UI_TRIAGE_CONTRACT.md`（`features.rs::settings_sync_card`、`settings_diagnostics_card`）

**降权 / 未采用**

- SlowRead 博客（Goodreads 列信息与竞品导入 UX）<https://slowreadapp.com/blog/export-goodreads-library/>：第三方，但字段级细节具体且标注核对日期，标中置信度使用。
- 其它 Goodreads 导出教程（getbooktracker、bookwisp、shelfola、pagehour、bookassembly）：内容同质、均为营销页，仅作旁证。
- Signal、OneDrive、StoryGraph、Goodreads 官方帮助、Apple 高级数据保护：403/404/429，未取得原文，结论中一律标待核实。
- R02 已覆盖且本轮无新事实的来源（Readwise 定价、Books、微信读书会员与 AI 争议等）：不重复引用。
