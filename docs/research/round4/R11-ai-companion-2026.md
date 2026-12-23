# R11 · AI 在阅读软件里：2026 下半年—2027 初，用户真正想要什么

> 第四轮增量。基线：`docs/research/round3/R18-ai-reading-what-users-want.md`（2026-12-22）、`docs/research/round2/R07-ai-companion.md`、`docs/lanes/ai-wire.md`（引用证据 lane，已落地）。本轮只写**旧报告没有的事实、更细的数字、没被覆盖的角度、可直接落地的规格**；R07/R18 已论证的「四道闸」「上下文预算分档」「引文只能来自本地原文」不重复展开，只在有新证据时补。
> **检索限制（如实记录）**：本轮 `web_search` 的 Exa 多次 429（免费配额），改用 `provider: "all"` 混合与直接抓取已知权威 URL；Reddit / V2EX / 小红书 / 知乎未尝试（前三轮已记 403）。社区证据仍以 **HN Algolia API**（可回源到 objectID）与 GitHub README 为主。**本轮未使用 `source_check`**（无可用检索后端做独立二次校验），关键数字一律回源到官方页面原文。凡未回源者标「搜索摘录」。
> **代码定位说明**：本轮只读工具不返回行号，「与现有实现的差距」按 `文件::符号` 定位，不写行号。

---

## 摘要（可执行）

1. **「防剧透 + 可核对」在 2026-12 已经从差异化变成品类门槛，而且官方口径比微光现在的实现更硬。** Google Play Books 官方帮助页写明 Book insights「only references the text up to your current reading position」且**回答不可复制**；Readest 的 X-Ray 明写「An item is kept only with a quote the book really contains」与「回退后后面的内容再次隐藏」；Readwise Books 把「quick, **cited** answers」写进付费权益（Books Plus $44.99/年）。微光 ai-wire lane 已落地 evidence id 与 CFI 回跳，但**缓存里没有「结论↔证据」的映射，也没有「无依据结论数」**——读者只看到一串并列引用，无法知道哪句话有依据、哪句话没有。
2. **端侧数字终于可算，而且算出来的结论与直觉相反。** AMD XDNA2 NPU 上 `qwen3.5:4b` 的首字延迟在 8k 上下文是 3.24 s、32k 是 13.28 s（9b 为 3.82 s / 17.5 s），长上下文 decode 约 11–19 tok/s。微光当前「本机 150 s 硬超时 + 前情 `max_tokens = 2200` + 约 12k 字符上下文」在这类硬件上**会落在超时边缘或直接超时**。另一份 2026-07 的一手分档评测显示：**整书综合任务上 4b 的叙述者召回 12/12，9b 与 27b 反而掉到约 5/12**——前情提要这类「要细节」的任务不应默认更大的模型。
3. **2026 下半年最大的新动向是「把阅读数据出闸给 Agent」。** 微信读书发布官方 Skill（`Tencent/WeChatReading`，Apache-2.0，v1.0.7，13 类能力，API Key 前缀 `wrk-`）；Readwise Books 上线 MCP/API（十余个工具、可上传 EPUB、**私密书可对 MCP 隐藏**）。微光的对应物是**本机只读 MCP / Skill**——R02 把它列为 P2，现在有两个一手先例，可提到 P1。
4. **「不剧透」的工程共识在 2026 收敛为三条硬规则，且三个独立实现一致**：① 截止线是**构造**出来的（只喂已读段落 / 只造到进度的章节摘要），不是提示词请求；② 引文必须**在本地原文里校验存在**才入库；③ 前进或回退必须让越界内容**重新隐藏**。微光 ①② 已有，③（`boundary_fingerprint`）DESIGN §5 已要求、代码未实现。
5. **中文主流产品仍在做「替你读」**（掌阅：书籍摘要 / 一键速读 / 思维导图 / 双人 AI 讲书电台；京东读书：AI 问书 + AI 书评），而微信读书的 AI 问书条款自己写着「我们鼓励你积极阅读原作品，自行从原作品中寻找答案」。**微光的差异化就是把这句话做成产品**：不做整书摘要、不做双人播客、不做代写书评。

---

## 关键发现

### 1. Google Play Books：官方把「止于你的位置」写进产品说明，并禁止复制回答（闭合 R07 待核实）
**结论**（Partner Center 帮助页，已回源）：Book insights「is designed to give spoiler-free answers. It only references the text up to your current reading position. Responses are limited to a few paragraphs.」并附 **Tip: Users can't copy any text from the responses.** 入口三种：划选文字选 Book insights、顶部灯泡图标、Ask Play Books 输入框（可用建议问题）。准入是硬闸：**只有对该书有 entitlement（购买 / 租赁）的用户可用**；目前**仅英文 `.epub`**；出版商有账号级（Catalog → Advanced options → AI settings，改动最长 48 小时生效）与单书级（Book info → Settings → Advanced settings，支持 CSV 批量）两级开关，单书级优先；已购时开启过的书，用户在出版商关闭后**仍可继续使用**。
**来源**：<https://support.google.com/books/partner/answer/16994370?hl=en>
**证据类型**：官方文档｜**置信度**：高

### 2. Book insights 的规模与时间线（2026-06 → 2026-09）
**结论**：2026-09-02 Google 官方博客宣布 Book insights 覆盖「more than a million English language ebooks」并登陆 iOS app（首发为 Android app 与 web reader）。第三方整理称首发日是 2026-06-16；Google Play 2026 Q3 汇总（2026-10-26）复述了同一条。
**来源**：<https://blog.google/products-and-platforms/platforms/google-play/book-insights-ios-million-ebooks/>（2026-09-02）、<https://google.play/the-latest/2026-q3/>（2026-10-26）；首发日期 2026-06-16 为**搜索摘录**（bookrecapapps / aideguild），未回源。
**证据类型**：官方博客 + 搜索摘录｜**置信度**：中高（规模与 iOS 为一手；首发日期待核实）

### 3. Gemini Notebook 2026-12-09：把「少幻觉 + 更多引用」当质量指标，并允许彻底关掉联网
**结论**（Google 官方博客，已回源）：chat 升级到 Gemini 4 推理模型；官方称在 NotebookBench 上 Gemini 4 输出相对 Gemini 3「preferred nearly 9 out of 10 times」（Study 92% / Work 89% / Everyday 88%），**total hallucinations 下降 93%**，同时「improving overall citation accuracy and increasing citation frequency by 21%」；被用户标为 unhelpful 的回答率降 33%；最多 600 个源；答案完成快 13%、复杂查询快 33%；断网或关浏览器后任务在后台跑完。**新增控制：可完全关闭 chat 的 web search（对所有用户开放），且即使开启，Notebook 也只在用户明确要求时才搜网。**
**来源**：<https://blog.google/innovation-and-ai/products/gemini-notebook/better-quality-speed-gemini-notebook/>（页面本身未显示日期；9to5Google 记为 2026-12-09）
**证据类型**：官方博客（评测口径为 Google 自定）｜**置信度**：高（表述为一手）；中（数字可复现性）

### 4. Gemini Notebook 2026-12-16：Immersive Audio Overviews（beta）——播客化仍是主推形态
**结论**：新增 Immersive 形态（音乐 + 音效、可定制语气 / 口音 / 主持人数 1–10、80+ 语言），官方称「People have created more than 250 million Audio Overviews」；12-18 官方社媒称已全量。经典 Deep Dive / Brief 保留。
**来源**：<https://blog.google/innovation-and-ai/products/gemini-notebook/immersive-audio-overviews-gemini-notebook/>（2026-12-16）、<https://workspaceupdates.googleblog.com/2026/12/more-ways-to-learn-with-immersive-audio-Overviews-and-comics-in-Gemini-Notebook.html>（2026-12-18）
**证据类型**：官方博客｜**置信度**：高（形态）；与 R18「双人格式被嫌」并列记录，不调和

### 5. Readest 的 X-Ray 已发布：微光可以直接抄的防剧透规格（最大新增）
**结论**（`readest.com/docs/reading`，已回源）：
- X-Ray 收集「characters, places, organizations, objects, terms, events, concepts」+ 相互关系 + 时间线，**全部来自当前位置之前的页面**；「Nothing past your page goes in, and **if you go back in the book, what comes later is hidden again**.」
- **「An item is kept only with a quote the book really contains.」**（条目必须有书中真实存在的引文才保留）
- 增量更新：从「X-Ray 结束处」读到当前页，**分批**问 AI；可 Stop；「Update While Reading」**默认关**，理由是「every update spends your own API tokens」。
- 条目结构：Also known as（别名）/ facts / 相关条目链接 / **Mentions（首次与最近一次出现处，任何引文可跳回原文）**；搜索框按名字过滤，**没有条目的名字也会列出它的 mentions**。
- 查名字时字典弹窗带 X-Ray 卡；**「Lookups and mentions come from what's already collected and from the book's text, so they don't call the AI.」**
- **「The X-Ray is kept on this device and isn't synced.」**；漫画（无文本）不支持；Clear X-Ray 可整本删除。
**来源**：<https://readest.com/docs/reading>
**证据类型**：官方文档｜**置信度**：高
**对微光的含义**：R18 记的「Readest AI 已进 main 但对用户隐藏」在 2026-12 已变成**对用户可见的 X-Ray**（需自备 AI 模型 + Plus/Pro/Full Customization 档）。它的「回退即重新隐藏」正是 DESIGN §5 要求、微光未实现的那一条。

### 6. Readwise Books 2026-12-16 正式发布：把「带引用的回答」写进付费权益
**结论**（Readwise 官方博客，已回源）：10-28 邀请制发布，12-16 全量；7 周 beta 内测试者读了 4+ million pages。Books Plus **$44.99/年**（完整 Readwise 订阅免费含）：「**Ask your books questions.** Chat with your uploaded EPUBs while you read and get quick, **cited** answers, whether you need to recall a character, untangle a passage, or get a recap before you pick a book back up.」同文还写明：高级阅读指标可逐项关闭（Weekly snapshot / Word count indicator / WPM / Last session recap），理由是「some others find that they corrupt the purity of the book reading experience」；MCP/API 新增十余个工具（浏览书籍、记录与编辑 session、拉阅读统计）、**可通过 MCP/API 上传 EPUB**、**「Private books flag: Any books you've set to private can be hidden from results when using the MCP or API.」**
**来源**：<https://blog.readwise.io/readwise-books-launched/>（2026-12-16）、<https://blog.readwise.io/readwise-books/>（2026-10-28）
**证据类型**：官方博客｜**置信度**：高（**闭合 R07「Readwise Books 发布日期待核实」**）

### 7. Readwise AI Policy（Books 版页面，Last updated: October 28, 2026）：可抄的「克制」条款
**结论**（已回源，R07 只引了通用页，本页有 Books 专属细节）：
- **Ask Questions**：「get answers grounded in passages from the book. **It does not generate derivative content, such as role-play or alternate storylines.**」
- **Personal Session Recaps**：「like the 'previously on' segment before a TV episode, a recap of only what you last read」。
- **Shared Session Recaps（soon）**：小说「spoiler-free and capture the mood of a passage without revealing the plot」；非小说「one takeaway with a quote」；可完全隐藏朋友的 recap。
- **Translate** 明确「does not translate full passages or chapters」。
- **Assistive Reader** 被定位为无障碍功能：「no performance or narration of its own. It is not an audiobook, and it is not meant to replace one.」且不要求用户证明残障。
- **§4「AI that runs in the background」** 明列关掉功能开关也关不掉的项（embedding 检索、清理保存内容、页照片识别、推荐、书城目录分类、社区安全），并写明「Turning off AI features does not affect the rest of the app.」
- **§5**：「We send each provider only the data needed for the feature or background task, usually a selection of text and its surrounding context」；自带 OpenAI Key 的请求「the commitments above do not cover them」。
- **§6**：「Ghostreader is a reading companion, not an authority, so when it matters, check the source.」
**来源**：<https://readwise.io/books/ai-policy>
**证据类型**：官方政策页｜**置信度**：高

### 8. Kindle：止于位置是默认，越界是显式动作
**结论**（Amazon 官方页，2025-04-02 发布、**2026-12-18 更新**，已回源）：Story So Far 提供「spoiler-free refreshers up to where you've read」，覆盖 Kindle 设备与 Kindle iOS app；整书 Recaps 覆盖 Kindle 设备、iOS / Android app 与 Amazon.com 系列页；Ask this Book 在 Kindle 设备上集成进书内搜索栏，在 iOS / Android app 上位于顶部导航或划线后；「All responses provide immediate, contextual information up to your current reading position, **but you can also choose to ask questions about the entire book**.」全部限美国、thousands of best-selling English-language eBooks（购买或借阅）。
**来源**：<https://www.aboutamazon.com/news/books-and-authors/kindle-recaps-feature-ebook-series-refreshers>
**证据类型**：官方页面｜**置信度**：高
**设计含义**：「越界」只能是用户显式选择，不能是默认或自动回退；微光现在没有「问整本」入口，这是**正确的克制**，应写进规格防止以后被当成缺陷补上。

### 9. 微信读书：条款把「回到原书」写成官方立场，也把数据收集写清楚
**结论**（AI 问书服务条款正文已回源；**页面抓取未含日期行**，搜索摘录显示「更新时间 2026 年 12 月 3 日 / 生效 2026 年 12 月 2 日」，R07 的待核实**部分闭合**）：
- 3.1 仅供个人学习研究欣赏，不得商业化；
- **3.2 合理使用时「应当以显著方式予以标识或提示内容由 AI 生成并标注信息引用来源（包括但不限于作者姓名或者名称、作品名称）」**；
- **3.3「我们鼓励你积极阅读原作品，自行从原作品中寻找答案。」**；
- 4.3.2 禁止自动化提取；**4.3.3 禁止用生成内容研发竞品 / 训练模型**；4.4.2 输入内容需有合法授权；
- 9.1 收集**搜索记录、访问时间、互动记录（点赞、点踩、反馈）**并上传服务器；
- 11.1 反馈途径：点赞 / 点踩，或**长按答案文本点「反馈」图标**。
App Store 版本历史（**搜索摘录**，未回源）：10.2.3（10-26）「选中文字，可反馈疑似 AI 生成内容」；10.2.0（6-30）新增微信读书 Skill。
**来源**：<https://weread.qq.com/policy?type=ai_book>、<https://apps.apple.com/cn/app/%E5%BE%AE%E4%BF%A1%E8%AF%BB%E4%B9%A6/id952059546>
**证据类型**：官方条款（一手）＋应用商店版本历史（搜索摘录）｜**置信度**：高（条款正文）；中（日期与版本历史）

### 10. 微信读书官方 Skill：阅读平台把数据交给 Agent（2026 新形态）
**结论**（GitHub README，已回源）：`npx skills add Tencent/WeChatReading -g` + `WEREAD_API_KEY=wrk-…`；13 类能力——搜索书籍、书籍信息（**含阅读进度**）、有声书 / 专辑信息、单书阅读明细、书架管理、**文件导入（把 HTML / Markdown 导入微信读书书架）**、用户基本信息、笔记划线、**热门划线（全书或指定章节的热门划线及划线人数）**、阅读统计、书籍点评、推荐发现、朋友在读；当前版本 **1.0.7**，每次请求带版本号、服务端用 `upgrade_info` 给非阻塞升级提示；许可证 **Apache-2.0，Copyright © 2026 Tencent**。
**来源**：<https://github.com/Tencent/WeChatReading>、<https://weread.qq.com/r/weread-skills>
**证据类型**：一手源码仓库 / 官方页面｜**置信度**：高
**对微光的含义**：① 「导出给 Agent」已成主流；② 热门划线与朋友在读是微光**明确禁止**的（虚构热度 / 社交），Skill 清单里出现它们正好是反例；③ 第三方文章称该 Skill「仅支持读取、不支持写入」，与官方 README 的「文件导入」矛盾（见「矛盾与缺口」）。

### 11. 掌阅 / 京东读书：中文侧仍是「替你读 + 替你评」
**结论**：掌阅 2025 年年度报告摘要（2026-04-25，上海证券报）自述 AI 功能为「书童导读、速览群书、书籍摘要、一键速读、逐句精读、思维导图」+ **AI 讲书电台（双人虚拟角色对话）**；小米商店页（v8.8.2，2026-11-28）文案为「AI 自动提炼全书核心内容、思维导图、章节速读」。京东读书 App Store 版本历史（**搜索摘录**）显示 4.70.1（7-20）「上线 AI 问书功能，提供书籍智能体服务」、4.40.2（2025-06-26）「新增 AI 书评功能，接入 DeepSeek-R1 模型生成个性化书评」；媒体（韬奋基金会 2026-04-29、中国出版传媒商报 2026-07-24 / 08-31、中国日报网 2026-07-03）称 JoyAI 读书助手与 JoyInside 智能伴读自 2026-01-22 起向行业免费开放、JoyRead 走「一书一 AI 智能体」并落地出版社与纸质书二维码。
**来源**：<https://paper.cnstock.com/html/2026-04/25/content_2206235.htm>、<https://app.mi.com/details?id=com.chaozh.iReaderFree>、<https://apps.apple.com/co/app/%E4%BA%AC%E4%B8%9C%E8%AF%BB%E4%B9%A6-%E8%AF%BB%E5%A5%BD%E4%B9%A6-%E4%B8%8A%E4%BA%AC%E4%B8%9C/id1330602531>、<https://www.taofenfoundation.com/Foundation_Party_branch_2/25.html>、<https://www.cbbr.com.cn/contents/533/110903.html>
**证据类型**：上市公司年报（一手）＋应用商店 / 媒体转述｜**置信度**：中（功能存在）；低（体验与效果）

### 12. 端侧数字：NPU 上的首字延迟与 decode（可用来重算微光的超时）
**结论**（FastFlowLM 基准页，AMD XDNA2 NPU，已回源）：`qwen3.5:4b` 的 prefill TTFT 在 1k / 2k / 4k / 8k / 16k / 32k 上下文分别为 **0.45 / 0.83 / 1.61 / 3.24 / 5.99 / 13.28 s**；`qwen3.5:9b` 为 **0.50 / 0.94 / 1.87 / 3.82 / 7.81 / 17.5 s**。decode 随上下文增长下降：4b 约 **18.8 → 10.9 tok/s**、9b 约 **10.0 → 7.2 tok/s**（1k→32k；**表头在抓取中部分缺失，按同表列序推断，标中置信**）。**投机解码对中文几乎无增益**：4b 的 DFlash 2 草稿「keeps open writing and CJK text within about 3% of `qwen3.5:4b`」，9b 的 CJK 组加速比仅 **1.11×**。
**来源**：<https://fastflowlm.com/docs/benchmarks/qwen3.5_results/>
**证据类型**：厂商基准页｜**置信度**：中（TTFT 高；decode 列序为推断）

### 13. qwen3.5 分档一手评测：4b 是「改写检索」的能力悬崖，也是「细节召回」的最佳点
**结论**（labs.naida.ai，2026-07-05；素材为一本 17,286 词 / 76 章英文书；temperature 0.2、**关闭 thinking**；约 580 次生成；两轮加硬）：
- 0.8b：严格 JSON 抽取 100、字面 needle 100，但多轮对话从第 6 轮开始漂移 →「0.8b is for machine-checked pipelines only」；
- 2b：文档对话 12/12、短摘要 100（经追问式事实探针）、校对 90；
- **4b：改写检索（paraphrased retrieval）33% → 100% 的能力悬崖**；推理 57 → 86；**整书综合 100，且 12/12 叙述者召回——9b 与 27b 只有约 5/12（「bigger models abstract away detail」）**；
- 9b：推理 100、无标注上下文切换 12/12；27b：唯一抓到埋入的逻辑矛盾、创意改写 100。
- 方法学警告：thinking 不关时 Qwen 3.5 会「burns 300+ tokens reasoning about 'say OK'」；第一轮四个 100 分的测试被作者自己判定「太容易」并加硬（改写 needle、退化检测、无标注切换、追问式摘要探针）。
**来源**：<https://labs.naida.ai/fable-local-qwen-eval.html>
**证据类型**：评测（单一作者、单一英文书、脚本化可复现）｜**置信度**：中（**中文长文与前情提要任务仍未测**，R07/R18 的同一缺口未闭合）

### 14. MNN 4-bit 体积与纯 CPU 速度（端侧可行性的下限）
**结论**（zhaode 博客，2026-03-02，**文末自述由 AI 协助撰写**）：HQQ 4-bit 导出后含视觉权重 0.8B ≈ **533 MB**、2B ≈ 1.37 GB、4B ≈ 2.59 GB、9B ≈ 4.85 GB；Apple M3 Pro 纯 CPU、4 线程：decode 140 / 70 / 60 / 50 tok/s，prefill 500 / 300 / 250 / 200 tok/s，首 token 约 0.5 / 0.9 / 1.1 / 1.5 s；**0.8B 解码更快但平均响应反而比 2B 慢 43%**（陷入过度思考循环、生成大量无效 token）；架构为 75% 线性注意力 + 25% 全注意力，长上下文 KV Cache 内存约减 75%。
**来源**：<https://zhaode.wang/blog/2026/qwen35-eval/>
**证据类型**：评测（个人、AI 辅助）｜**置信度**：中

### 15. 供给侧爆发、需求未证：2025-10 → 2026-12 至少 8 个独立「不剧透」项目
**结论**（HN Algolia，一手帖文）：Paige（2026-06-28，「I have a terrible memory and often forget characters or minor plot points if I put a book down for too long」）、Thulr（2026-06-17，spoiler-free wiki；动机是「现有 wiki 在头几句就把完整人物弧光剧透」，且「听有声书跨几个月」最难记）、Where Was I?（2025-11-15，ADHD + 200 本待读；「spending 20 minutes flipping back through chapters trying to remember if the butler was suspicious」）、Aristotle（2026-01-13，「so many tools optimize for shortcuts: summaries, takeaways, skipping the hard parts」）、book-wiki / Anathem（2025-10-16）、curie（2026-05-07，ePub 人物防剧透描述）、magicbookshelf（2026-06-30）等。中文侧：coread（41★）、对坐 skill（2026-08-25）、dsh-reading-companion（2026-09-23）。
**关键限定**：这些帖子的 **points ≤ 7、评论 ≤ 1**——这是**开发者自用痛点的重复出现**，不是已验证的大众需求。Thulr 作者还给出一条硬教训：**身份揭示（Voldemort / Tom Riddle）在早期时间点无法「不剧透」，但那段文字在晚期必须留在条目里**——人物图谱的别名合并不能靠「删掉」。
**来源**：<https://hn.algolia.com/api/v1/search_by_date?query=spoiler-free&tags=story&hitsPerPage=20>（objectID 48709372 / 48570560 / 45940593 / 46602851 / 45604237 / 48047547 / 48738909）、<https://github.com/Lumenocturne/coread>
**证据类型**：社区反馈（一手帖文）｜**置信度**：中（动机一致）；低（需求规模）

### 16. coread 的「防踩坑清单」：可直接抄成微光的验收项
**结论**（README，MIT，已回源）：
- 每轮把**读者正读的真实原文窗口（选中句 ±300 字）**放进上下文，并明确「就这段文字本身聊，绝不凭印象补充」；
- 章节摘要 ≤120 字、懒生成、**只造到读者进度为止**——「截止线同时就是防剧透线」；
- AI 批注标记 `[批注:原文片段|批注内容]` **必须校验原文片段真是本章子串才入库**（「模型会记错、会转述、会"优化"原文。校验不过就丢弃，宁缺勿假」）；
- 长回复被反代 / 隧道 / CDN 掐断（Cloudflare 免费层 100 s）→ **SSE 全链路 + 心跳**；SSE 清理要挂 `res.on('close')` 而不是 `req`；UTF-8 分块必须用 `TextDecoder({stream:true})`（中文字 3 字节会被切在块边界）；流式预览要藏半截标记；
- 懒生成必须「失败即停」；用户消息先落库、AI final 后落库；**注入的历史摘要必须写明「这是过去」**。
**来源**：<https://github.com/Lumenocturne/coread>
**证据类型**：一手源码仓库（个人项目，经验性）｜**置信度**：中高

### 17. 「不要剧透」不是技术保证（立场记录）
**结论**：一篇 2026-10-13 的中文长文（EUVOLA，厂商博客）明确写「避免剧透的请求不是技术保证」，并建议读者先决定「只聊你提供的内容」还是「让系统回答书里的事实」；若连暗示都会破坏体验，读完之前就不要把事实性问题交给 AI。
**来源**：<https://geteuvola.com/cn/blog/discuss-books-with-ai-companion-without-spoilers>
**证据类型**：厂商博客（营销立场）｜**置信度**：低（仅作立场记录，不作事实依据）

---

## 可直接落地的规格

### A. AI 共读功能清单（按价值 / 风险排序，第四轮更新）

评分沿用 R18 口径：用户价值 1–5、信任风险 1–5、实现成本 1–5；括号内为**研究者推断**。本轮相对 R18 的变化用 **▲** 标出。

| 功能 | 价值 | 风险 | 成本 | 结论 | 本轮新增依据 |
|---|---:|---:|---:|---|---|
| 段落共读 + **结论↔证据映射**（哪句话依据哪一段） | 5 | 5 | 2 | **P0** | 发现 5 / 6：Readest 与 Readwise 都把「引文可核」做成产品事实；微光现在只有并列引用列表 |
| **无依据结论降级 + 计数**（「本次 N 条结论，M 条有依据」） | 5 | 5 | 1 | **P0** | 现有 `CompanionReply.unreferenced_claims` 已算出但**未进缓存**，UI 无法展示 |
| 前情提要（已读边界硬约束） | 4 | 5 | 3 | **P0**（补 `boundary_fingerprint`） | 发现 5：Readest「回退后重新隐藏」；DESIGN §5 已要求 |
| **发送前代价预览 + 三态位置标签** | 4 | 2 | 1 | **P0** | 发现 3（可关联网 / 只在明确要求时搜网）、发现 5（每次更新花你自己的 token） |
| **端侧档位与超时重算**（按 `num_ctx` 分档 + 显式关 thinking） | 4 | 3 | 1 | **P0▲**（R18 列为 P1） | 发现 12 / 13：12k 上下文 + 2200 输出在 NPU 上会撞 150 s 超时 |
| **章节摘要缓存（只造到进度）** 供前情与图谱复用 | 4 | 4 | 3 | **P1▲**（新增） | 发现 16：截止线即防剧透线；可把每次请求从 12k 字符降到「摘要 + 最近 2 章原文」 |
| 语义重逢（本地嵌入 + FTS5 兜底，纯本地） | 4 | 1 | 3 | **P1**（沿用 R18 §C①） | 无新证据，参数不变 |
| 人物共现图谱（真实共现矩阵，标签只写「同段共现 N 次」） | 3 | 2 | 2 | **P1** | 发现 15：别名 / 身份揭示不可靠「删除」解决，必须保留原段并标时间点 |
| 词句注脚「请求上下文释义」 | 3 | 3 | 2 | **P1** | 发现 7：Readwise Translate 明确不译整段整章——微光同样应限「词句」 |
| **本机只读 MCP / Skill**（书库、划线、手账、进度；默认关） | 3 | 3 | 3 | **P1▲**（R02 列为 P2） | 发现 6 / 10：两个一手先例；Readwise 的「私密书对 MCP 隐藏」可直接抄 |
| 把已读变成可听的回顾（本机 TTS、不导出） | 4 | 3 | 3 | **P2**（沿用 R18 §E） | 发现 4：播客化仍被大厂主推，但微光不做双人对话 |
| 完读信 AI 润色（保留人工编辑） | 2 | 3 | 1 | **P2** | 无新证据 |
| 整书摘要 / 三分钟掌握 / 思维导图 / 速览群书 | 1 | 5 | 1 | **不做** | 发现 11：这是竞品的差评来源区；发现 9：官方条款自己都劝读者回到原书 |
| AI 代写书评 / 代写笔记 / AI 划线评论 | 1 | 5 | 1 | **不做** | 发现 11（京东 AI 书评）＋ R18 微信读书差评 |
| 双人播客式解读整本书 | 2 | 4 | 4 | **不做** | 发现 4 / 11：掌阅与 Google 都在做，但 R18 已记格式被嫌、掩盖错误 |
| 自由聊天框 / 「问整本书」 | 2 | 5 | 1 | **不做**（用「换一个问题」chip） | 发现 8：Kindle 把越界做成**显式选择**；微光不提供该入口 |
| 分享 / 导出 AI 产物 | 1 | 5 | 2 | **不做** | 发现 1：Google 直接禁止复制回答；R18 合规边界不变 |

### B. 引用回原文的实现规格（v2，替换 R07 §D、补充 ai-wire）

**B1. 缓存结构增量**（全部 `#[serde(default)]`，不改既有字段、不升 `CURRENT_STATE_VERSION`）

```rust
pub struct BookCompanionCache {
    // … 既有 13 个字段保持不变
    #[serde(default)] pub evidence: Vec<CompanionEvidence>,          // 已有
    #[serde(default)] pub citation_issues: Vec<CompanionCitationIssue>, // 已有
    // ── 本轮新增 ──
    /// 结论 ↔ 证据映射：每条结论（story_summary 的每个句子 / 每条 open_thread /
    /// 每个 character / 每条 relation）对应哪些 evidence.number。
    #[serde(default)] pub claim_evidence: Vec<CompanionClaimEvidence>,
    /// 没有任何合格证据的结论条数（现已在 book_context 算出，未持久化）。
    #[serde(default)] pub unreferenced_claims: usize,
    /// 授权指纹：sha256(book_id | cutoff_chapter_index | cutoff_char_offset | prompt 段落表 hash)。
    #[serde(default)] pub boundary_fingerprint: String,
    /// 本次生成实际使用的 provider / model（UI 标注与失效判断用）。
    #[serde(default)] pub provider: String,
    #[serde(default)] pub model: String,
}

pub struct CompanionClaimEvidence {
    pub claim_kind: String,   // "summary" | "thread" | "character" | "relation"
    pub claim_index: usize,   // 在该 kind 里的序号
    pub numbers: Vec<usize>,  // evidence.number，顺序为首次出现顺序
}
```

**B2. 解析层改动（关键）**　现状 `mood::finalize_companion_reply` 对**原始回复文本**跑 `book_context::resolve_companion_reply`，而该函数按**行**扫描并把每行当作一条 claim——对结构化 JSON 回复，这些「行」是 JSON 片段，随后被 `parse_companion_json` 覆盖，**claim 与 evidence 的对应关系丢失**。规格：
1. 结构化回复：先 `parse_companion_json` 得到字段，再**对每个字段值单独**跑 `scan_citations`，产出 `claim_evidence`；
2. 非结构化回复（降级路径）：保持按行扫描，行为不变；
3. 两种路径都必须走同一套确定性校验（见 B3），且**引文文本永远由本地取**（`quote` 来自 `CompanionParagraph.text`，模型复述一律剥离）。

**B3. 确定性校验（缺一即丢弃该条引用，不丢弃整条回答）**

| # | 规则 | 失败行为 |
|---|---|---|
| 1 | `number ∈ 1..=prompt.paragraphs.len()` | 记 `OutOfRange`，丢弃 |
| 2 | `paragraph_anchor_cfi` 生成成功且 `resolve_cfi_in_parsed` 反解回同一 `start_char` | 记 `Unanchored`，丢弃 |
| 3 | `cfi_within_parsed_boundary(parsed, cfi, ctx) == true` | 记 `Unanchored`，丢弃 |
| 4 | 同一条结论内编号去重 | 记 `Duplicate`，保留首次 |
| 5 | 回复中出现的「引号原文串」不在任一 evidence.quote 中 | 剥离引号串并降级显示，不入库 |

**B4. 展示层（不新增常驻控件、不占首屏预算、不渲染编号）**
- 每条有依据的结论末尾加**一枚 6px 墨点锚**（颜色用当前空间 accent 派生，不新增第二强调色；形状与四色墨痕的形状体系一致，避免只靠颜色）；
- 悬停 / 键盘聚焦（`tab_index(0)`、`role="button"`）显示**本地原文 ≤64 字 + 章节名**；点击 / Enter / Space 发既有 `Action::Locate(cfi)`，**不自动跳转、不抢焦点**（沿用 ai-wire 已有行为）；
- **无依据的结论整句降级为 muted**，并在该结论末尾加一句固定文案「这条没有可回溯的依据」；不编造引用；
- 抽屉底部一行汇总：「本次 N 条结论，M 条有依据」；`unreferenced_claims == N` 时该行用 warning 语义色；
- 引用区仍只在「前情提要」页签；人物图谱页签的引用区**本轮不做**（登记为 P2）。

**B5. 授权与撤销（DESIGN §5 已要求，代码缺口）**
- 展示前用**当前** location 重算边界，`boundary_fingerprint` 不匹配即失效、回落本地预览；**不做近似匹配**（进度差 <5% 视为有效 = 漏剧透入口）；
- 进度回退后，越界的 `evidence` 与 `claim_evidence` 必须随之隐藏（Readest 语义）；
- **关闭「AI 共读」总开关时清空 `companion` 缓存**（`quote` 是已读原文片段）；锁态按 §5 立即丢弃缓存与待展示结果（当前是否实现**待核实**）；
- 缓存随 `state.json` / `glow.db` 持久化与同步的现状保留，但 `evidence.quote` 建议限制为 ≤64 字摘录（UI 已如此，缓存里目前是整段——**建议截断**，减少把原文写进同步快照的面）。

**B6. 若做章节摘要缓存（对应 A 表 P1）**
- 每章 ≤120 字，懒生成、串行、**失败即停**（coread 教训）；只生成到 `cutoff_chapter_index`；
- 摘要同样是模型产物 → 摘要条目必须挂「依据的段落区间」，且**摘要文本不作为引用展示给读者**（只作为下一次请求的上下文）；
- 进度回退时丢弃该章之后的摘要；摘要表记 `model_id` + `prompt_version`，不匹配即重建。

### C. 发送前代价预览与三态位置标签（补 R18 P0-2，本轮给出确切文案）

预览行（第二次点击「发送本段 / 更新分析」之前显示，替代当前无字段的本地预览）：

```
将发送 {n} 段、约 {k} 字已读正文 · {位置标签} · 不会上传整本书
```

| 位置 | 判定 | 标签文案（中 / 英） |
|---|---|---|
| 本机 | `localhost / 127.0.0.1 / ::1 / 0.0.0.0` | 本机模型 · 内容不出这台电脑 / On-device model · text stays on this machine |
| 局域网 | `192.168.0.0/16`、`10.0.0.0/8`、**`172.16.0.0/12`** | 局域网模型 · 内容不出你的网络 / LAN model · text stays on your network |
| 云端 | 其他 | 云端模型 · {provider} / Cloud model · {provider} |

- **修 `AiSettings::is_local()`**：现在只判 `localhost/127.0.0.1/::1/0.0.0.0`、`192.168.`、`10.`，**漏 `172.16.0.0/12`**，且把局域网一律显示为「本机」；
- 预览行同时给出**「这次不会发送」清单**：未读章节、书名与作者（参数记忆闸已抹除）、其他书的划线、手账草稿、跨书记忆；
- 本机档追加一句成本提示（Readest 口径）：「本机模型不产生云端费用，但会占用本机算力」；
- 位置标签必须精确，**禁止把局域网显示为「本机」**。

### D. 端侧档位、上下文与超时（用本轮数字重算，替换 R07 §B 的档位表）

现状（`mood.rs`）：全任务 `temperature: 0.65`；前情 `max_tokens = 2200`；本机 150 s / 云端 90 s 硬超时；`complete_chat_at` 只发 `model / temperature / max_tokens / messages`，**不发 `num_ctx`、不关 thinking**；无流式。

| 档位 | 触发条件 | 上下文预算（字符） | 输出上限 | 超时 | 建议模型 |
|---|---|---|---:|---:|---|
| 本机·小 | 本地且 `num_ctx ≤ 8192` | 更早章节 2400 + 当前章 2400 | **≤ 600** | 90 s | `qwen3.5:2b`（2.7–3.1 GB） |
| 本机·中 | 本地且 `8192 < num_ctx ≤ 32768` | 更早章节 4800 + 当前章 4800 | **≤ 900** | 180 s | `qwen3.5:4b`（3.3–4.0 GB） |
| 本机·大 | 本地且 `num_ctx ≥ 65536` | 7200 + 4800（现状） | ≤ 2200 | 300 s + 流式 | `qwen3.5:9b`（6.6–7.6 GB） |
| 云端 | 非本地 | 7200 + 4800 | 2200 | 90 s | 不变 |

依据与推论（**研究者推断**，基于发现 12 的厂商数字）：12k 字符中文约 8k–12k token；`qwen3.5:4b` 在 8k 上下文 TTFT 3.24 s、decode 约 16 tok/s，2200 token ≈ 137 s，合计 ≈ 140 s——**已贴近 150 s 硬超时**；9b 在同条件约 240 s，**必然超时**。因此本机档必须同时降 `max_tokens`、降上下文或改流式。
- **thinking 必须显式关闭**（发现 13：不关会为一句「say OK」烧 300+ token）；Ollama 的 OpenAI 兼容端点不接受 `options.num_ctx`（R07 已记），因此本机档要么改走原生 `/api/chat` 带 `options`，要么在连接测试通过后提示用户在 Ollama 侧设置；
- 若做流式：SSE 全链路 + 心跳、清理挂 `res.on('close')`、UTF-8 用 `TextDecoder({stream:true})`（发现 16）；**中文场景不要指望投机解码**（发现 12）；
- 模型预置：`AiSettings::for_preset("ollama")` 仍是 `qwen2.5:7b`，`test_connection` 文案仍提示 `ollama pull qwen2.5:7b` → 建议改 `qwen3.5:4b`（**默认 4b 而非 9b**：发现 13 的细节召回结论）。

### E. 本机只读 MCP / Skill（把 R02 S3 提到 P1 的具体形态）

- **只读**：工具集 = `list_books` / `book_progress` / `list_highlights(book_id?)` / `list_journal(only_unlocked)` / `search_highlights(query)` / `reading_sessions(range)`；**不提供**写入（不建划线、不改进度、不写手账），与 Readwise 的 MCP 可上传 EPUB 形成对照——微光不需要「让 Agent 改我的书房」；
- **默认关**，开启时逐项勾选数据范围；**锁态下 `list_journal` 直接返回空且不查询**（DESIGN §5「锁先于渲染和查询」）；
- 提供「对 Agent 隐藏这本书」的单书开关（抄 Readwise 的 private books flag）；
- 传输：本机 stdio，不监听端口、不出网；日志不落正文；
- 诚实声明：**Agent 侧拿到什么由 Agent 的宿主决定**，微光只保证「不主动外发、不提供写入」；BYOK 口径同理（Readwise §5）。

### F. 隐私与本地优先的表达（承接 R18 §B，补三条）

1. **「本机没有后台 AI」要写成事实，而不是口号**：微光没有 embedding 索引、没有云端推荐、没有目录分类（Readwise §4 不得不向用户解释这些关不掉）；这句对比本身就是差异化，应写进设置页的 AI 共读说明。
2. **默认关 + 逐项可见**：AI 共读总开关默认关；打开后每个动作（定义 / 查词 / 前情 / 图谱 / 共读 / 完读信）单独可见、可单独关；关闭后不再生成、且清缓存（B5）。
3. **「AI 整理，可能有误」常驻在 AI 文本块上**（微信读书 3.2 的显著标识要求同向）；导出物默认不含 AI 文本（R18 已定）。

---

## 落地候选 Top 5

1. **结论↔证据映射 + 无依据降级**
   一句话：让读者看到「这句话依据哪一段」，没有依据的句子降级并计数。
   落在：`crates/core/src/model.rs`（`BookCompanionCache` 增 5 个 `#[serde(default)]` 字段）、`crates/core/src/mood.rs`（`finalize_companion_reply` 改为按字段解析引用）、`crates/core/src/book_context.rs`（复用 `scan_citations` / `build_evidence`）、`crates/desktop/src/app/features.rs`（`companion_evidence_rows` 旁新增墨点锚与汇总行）。
   成本：中｜风险：JSON 字段切分与降级路径的回归；`unreferenced_claims` 语义要在两种解析路径下一致。
   是否需修订 DESIGN.md：**需登记规格增量**（§4.2 第 4 点补「每条结论可回跳；无依据结论降级并明示」；不违反任何硬约束）。
   证据强度：**强**（Readest / Readwise / Google 三个一手产品事实 + 自有代码缺口）。

2. **`boundary_fingerprint` 缓存授权失效**
   一句话：回退 / 换书 / 多端同步后，旧的前情与引用一律失效回落本地预览。
   落在：`model.rs` + 展示前校验（桌面侧读取 `Book.companion` 的所有入口）。
   成本：小｜风险：指纹过严会导致频繁重算（可接受，重算成本 = 一次本地预览）。
   是否需修订 DESIGN.md：**否**（§5 已明写「换书、回退、锁定或撤销使不合范围的请求和缓存失效」）。
   证据强度：**强**（DESIGN 条文 + Readest 一手行为 + ai-wire 风险清单第 4 条）。

3. **发送前代价预览 + 三态位置标签 + 端侧档位 / 超时重算**
   一句话：发出去之前说清「发几段、多少字、去哪儿」，并让本机档不再撞 150 s 超时。
   落在：`mood.rs`（统一 `describe_outbound()`）、`model.rs`（`is_local()` 补 `172.16.0.0/12` 并区分本机 / 局域网）、`mood.rs`（分档 `max_tokens` / 超时 / 显式关 thinking）、桌面 AI 设置页文案。
   成本：小｜风险：档位判定依赖 provider 能力探测（连接测试已有 `/api/tags`，需扩展）；预览行不得变成常驻控件（只在第二次点击前出现）。
   是否需修订 DESIGN.md：**否**（§4.2 已有「第一次点击仅打开本地范围预览」；补字段即可）。
   证据强度：**强**（FastFlowLM 数字 + Readest / Google 的成本与联网控制先例 + 自有代码缺口）。

4. **本机只读 MCP / Skill（默认关、锁态不查询、单书可隐藏）**
   一句话：让用户自己的 Agent 能读他的书房，但微光一不外发、二不提供写入。
   落在：新增 `crates/core/src/mcp.rs`（工具实现）+ 桌面设置页开关 + `AGENTS.md` / DESIGN 登记；不进 `bridge.rs`。
   成本：中｜风险：Agent 宿主侧的数据流向不可控（必须写进说明）；锁态与私密书两条路径要有负向测试。
   是否需修订 DESIGN.md：**需新增小节**（DESIGN 未规定任何对外接口；属新增能力，不违反硬约束）。
   证据强度：**中**（微信读书 Skill 与 Readwise MCP 为一手先例；但「用户是否想要」无直接证据，属供给侧趋势）。

5. **章节摘要缓存（只造到进度）+ 前情提要改为「摘要 + 最近原文」**
   一句话：把每次前情请求从约 12k 字符降到「已读章节摘要 + 最近 2 章原文」，既省时间又让截止线成为构造事实。
   落在：`book_context.rs`（摘要表与懒生成）、`mood.rs`（提示构造）、桌面侧缓存失效。
   成本：中｜风险：摘要本身是模型产物（必须同样挂依据与失效）；懒生成必须「失败即停」；摘要串行会拉长首次体验。
   是否需修订 DESIGN.md：**需登记规格增量**（§4.2 第 4 点补「章节摘要只生成到已读位置，且不作为引用展示」）。
   证据强度：**中**（coread 一手经验 + 端侧超时推算；无中文小说上的实测）。

---

## 与现有实现的差距

| # | 2026 市场事实（本轮） | 微光现状（DESIGN v2.4/v2.5 · 代码符号） | 差距 | 建议 |
|---|---|---|---|---|
| 1 | 引用要能落到**具体结论**（Readest 条目 / Readwise cited answers） | `BookCompanionCache.evidence` 是**扁平列表**；`CompanionReply.unreferenced_claims` 算出后未持久化 | **P0**：结论↔证据映射缺失、无依据不可见 | Top 5-1 |
| 2 | 回退后越界内容重新隐藏（Readest）；DESIGN §5 已要求 | `BookCompanionCache` 无 `boundary_fingerprint` / `cutoff_char_offset` / `provider` / `model` | **P0**：回退或多端同步后可能展示越界缓存 | Top 5-2 |
| 3 | 发送前可见代价与位置（Google 可关联网；Readest 提示花自己的 token） | `mood.rs` 无 `describe_outbound()`；`AiSettings::is_local()` 漏 `172.16.0.0/12` 且把局域网当本机 | **P0**：代价前置与位置标签缺失 | Top 5-3 |
| 4 | 端侧 12k 上下文 + 2200 输出在 NPU 上约 140–240 s | `complete_chat_at`：本机 150 s 硬超时、`temperature: 0.65` 全任务统一、不发 `num_ctx`、不关 thinking、无流式 | **P0**：本机档会超时；thinking 浪费 token | Top 5-3 / §D |
| 5 | 4b 在「要细节」的任务上优于 9b/27b | `for_preset("ollama")` = `qwen2.5:7b`；`test_connection` 文案提示 `ollama pull qwen2.5:7b` | **P1**：预置过期且默认档位偏大 | §D（默认 `qwen3.5:4b`） |
| 6 | AI 批注必须校验「原文真是本章子串」（Readest / coread） | 微光已用 evidence id + 本地取 `quote` + CFI 反解校验（ai-wire） | **符合**；只需补「模型自造引号串剥离」与展示层 | B3-5 / B4 |
| 7 | 截止线是构造出来的（只喂已读 / 只造到进度） | `build_companion_prompt` 只取已读段落、nonce 包裹、抹书名作者；`verify_reply_within_read_boundary` 输出闸 | **符合**（本轮未发现反向缺口） | 保持；补章节摘要时同样口径 |
| 8 | 关闭 AI 后不得再生成、且应清缓存 | 未见「关闭 AI 共读即清 `companion` 缓存」的路径（**待核实**：锁态是否清缓存本轮未读到实现） | **P1**：撤销授权不彻底 | B5 |
| 9 | 引用文本应尽量短（Readest 引文可跳、Readwise 悬停预览） | 缓存里 `evidence.quote` 是**整段**（UI 只显示 ≤64 字） | **P2**：原文写进同步快照的面偏大 | B5（缓存截断到 ≤64 字） |
| 10 | 人物图谱：别名 / 身份揭示不能靠删除（Thulr） | `offline_companion_preview` 仍用 `characters.windows(2)` 造线性假关系（R07 已记）；`extract_candidate_names` 仍是三类启发式 + 40 条停用词 | **P1**：未改 | 沿用 R18 §C②，并补「别名条目保留原段 + 标时间点」 |
| 11 | 阅读数据出闸给 Agent（微信读书 Skill / Readwise MCP） | 无任何对外接口 | **P1**：能力空白（同时也是隐私优势） | Top 5-4 |
| 12 | 桥接冻结：只允许新增可选字段 / 可选变体 + 三条件（DESIGN §7.1 v2.5） | AI 全在原生抽屉；引用跳转复用既有 `locate(cfi)` | **约束提醒**：引用锚点不得新增桥接变体；MCP 不得走桥接 | 在 §7.2 登记 AI 引用的落点 |
| 13 | 首屏预算（书房 6 / 书页 4 / 听书 5 / 手账 5 / 专注 2）与「不新增常驻控件」 | 伴读在 NativeDrawer 内 | **约束提醒**：墨点锚、汇总行、代价预览都只能在抽屉内按需出现 | B4 / §C |
| 14 | 静止态严格 0 FPS；动效只动 transform / opacity / clip-path | — | **约束提醒**：「正在思考」必须是有期限的静态文案，禁止呼吸式骨架 | 沿用现有规范 |

---

## 矛盾与缺口

**矛盾（记录不调和）**
1. **微信读书 Skill 到底能不能写**：官方 README 的能力表含「文件导入（把 HTML / Markdown 导入微信读书书架）」，属写入；第三方文章（猫目）称「目前仅支持读取个人阅读数据，暂不支持自动加书架、同步笔记回传等写入操作」。**两者并存**，未回源第三方文章，采信官方 README。
2. **京东读书「AI 问书」的版本号**：App Store 版本历史（哥伦比亚区页面）写「4.70.1 · 20 jul · 上线 AI 问书功能」，360 宝库文章写「4.70.0」。**未回源 360 文章**，以商店页面为准。
3. **Kindle Story So Far 是否上 Android**：Amazon 官方页（2026-12-18 更新）写 Story So Far 覆盖「Kindle devices and the Kindle app for iOS」，整书 Recaps 覆盖 iOS 与 Android；goodereader（2026-12-18）标题称「Kindle Recaps is now available for Kindle for Android」。**官方页未写 Story So Far 上 Android**，记为待核实。
4. **播客化是蜜糖还是砒霜**：Google（250M+ Audio Overviews）与掌阅（AI 讲书电台）都在主推；R18 记 HN 用户嫌双人格式烦、不会念数学。**无公开数据能判定留存**。
5. **「更快」的价值**：R18 已记（AI 更快给洞察 vs「速度是问题本身」），本轮 Readwise 的「corrupt the purity of the book reading experience」是同一分歧的产品化表达。微光选「回到书里」。
6. **Readest 的 AI 可见性**：R18 记「AI settings tab is hidden in production」，本轮官方文档已公开 X-Ray 的完整用法与限制——**两种事实随时间变化**，以 2026-12 的文档为准。

**缺口（未核实）**
- **中文长文 / 前情提要任务上的端侧模型质量仍无一手评测**（R07、R18 同一缺口未闭合）；本轮只补了英文书上的分档评测（发现 13）与厂商 NPU 数字（发现 12）。
- Reddit / V2EX / 小红书 / 知乎 / App Store 评论流本轮未抓取；中文社区证据只有 GitHub README 与 HN。
- 微信读书条款的**日期行**未抓到（正文已回源）；App Store 版本历史（10.2.3「可反馈疑似 AI 生成内容」、10.2.0 Skill）为搜索摘录。
- Google Play Books Book insights 的**首发日期 2026-06-16** 为搜索摘录；官方博客只确认 2026-09-02 的扩展。
- Readwise Books 的「cited answers」**引用形态**（是否逐段可跳、是否显示原句）官网未细述；Mothli 的对比页为竞品自述，未回源。
- FastFlowLM 的 decode 表**列头在抓取中部分缺失**，本报告按同表列序推断 1k→32k 递减，标中置信。
- 微光锁态下是否清空 `companion` 缓存、关闭 AI 开关是否清缓存：**本轮未读到实现**，标待核实。
- 「用户是否真的想要阅读数据出闸给 Agent」无直接需求证据（只有两个平台的供给侧动作）。

---

## 来源清单

**保留（一手 / 已回源）**
- Google Play Books Partner Center：Book insights 说明与出版商开关 <https://support.google.com/books/partner/answer/16994370?hl=en> — 「only references the text up to your current reading position」「Users can't copy any text from the responses」「only English .epub」「entitlement」的一手出处。
- Google 官方博客：Book insights 扩到 100 万+ 英文电子书与 iOS（2026-09-02）<https://blog.google/products-and-platforms/platforms/google-play/book-insights-ios-million-ebooks/>；Google Play Q3 2026 汇总（2026-10-26）<https://google.play/the-latest/2026-q3/>。
- Google 官方博客：Gemini Notebook 质量与速度升级（2026-12-09，页面本身无日期）<https://blog.google/innovation-and-ai/products/gemini-notebook/better-quality-speed-gemini-notebook/> — 幻觉 −93%、引用频次 +21%、可完全关闭 web search。
- Google 官方博客：Immersive Audio Overviews（2026-12-16）<https://blog.google/innovation-and-ai/products/gemini-notebook/immersive-audio-overviews-gemini-notebook/>；Workspace Updates（2026-12-18）<https://workspaceupdates.googleblog.com/2026/12/more-ways-to-learn-with-immersive-audio-Overviews-and-comics-in-Gemini-Notebook.html>。
- Readest 官方文档：Reading / X-Ray <https://readest.com/docs/reading> — 本轮最重要的可抄规格。
- Readwise 官方博客：Books 正式发布（2026-12-16）<https://blog.readwise.io/readwise-books-launched/>；首发公告（2026-10-28）<https://blog.readwise.io/readwise-books/>。
- Readwise AI Policy（Books 版，Last updated 2026-10-28）<https://readwise.io/books/ai-policy>；Readwise Books 官网 FAQ <https://readwise.io/books>。
- Amazon 官方页（2025-04-02 发布 / 2026-12-18 更新）<https://www.aboutamazon.com/news/books-and-authors/kindle-recaps-feature-ebook-series-refreshers>。
- 微信读书 AI 问书服务条款 <https://weread.qq.com/policy?type=ai_book>；微信读书 Skills 仓库 <https://github.com/Tencent/WeChatReading>；官方 Skill 页 <https://weread.qq.com/r/weread-skills>。
- 掌阅科技 2025 年年度报告摘要（2026-04-25）<https://paper.cnstock.com/html/2026-04/25/content_2206235.htm>；掌阅小米商店页 <https://app.mi.com/details?id=com.chaozh.iReaderFree>。
- FastFlowLM Qwen 3.5 NPU 基准 <https://fastflowlm.com/docs/benchmarks/qwen3.5_results/>。
- Ollama `qwen3.5` 模型页 <https://ollama.com/library/qwen3.5>（**与 R18 记录一致：31M 下载、2 个月前更新、体积与 256K 上下文未变**，本轮无新增）。
- HN Algolia API（`search_by_date?query=spoiler-free&tags=story`，objectID 48709372 / 48570560 / 45940593 / 46602851 / 45604237 / 48047547 / 48738909 / 48727858）；HN 评论 50975135（NotebookLM 用于有依据的研究）、51007132（因专有政策出走但离不开 Notebook）。
- GitHub：coread <https://github.com/Lumenocturne/coread>（README + 防踩坑清单）。

**降权 / 未回源（仅作线索，标注「搜索摘录」）**
- 京东读书 App Store 版本历史（哥伦比亚区）、360 宝库文章、韬奋基金会文章、中国出版传媒商报两篇、中国日报网一篇 — 功能存在性可用，细节与数字不得直接引用。
- Mothli 对比页（2026-12-22，竞品自述）<https://mothli.com/compare/best-ai-reading-companions> — 12 款产品的「是否止于已读 / 是否支持自带 EPUB」分类表有参考价值，但立场偏向自家，未逐条回源。
- BookPal 博客（2026-02-22，仍是 waitlist 阶段）<https://www.getbookpal.com/blog/best-ai-reading-companion-apps-2026> — 营销页，仅记录「Spoiler Shield / Previously On… / Session Insights / Snap and Sync」这些形态名。
- Bookwise 博客与 FAQ、PagePal 官网、StoryGraph Threads 帖、Literal 对比页、notebooktools / 9to5Google / droidfeats 等二手 changelog — 仅用于发现线索。
- labs.naida.ai 分档评测 <https://labs.naida.ai/fable-local-qwen-eval.html>、zhaode 端侧测评 <https://zhaode.wang/blog/2026/qwen35-eval/> — 个人评测（后者自述 AI 辅助），可复现性中等，已在正文标注局限。
- EUVOLA 中文长文（2026-10-13）— 厂商博客，仅作立场记录。
- 猫目 / AgentMatter / 苏米客 关于微信读书 Skill 的安装教程 — 与官方 README 冲突处不采信。

**本轮未做**
- `source_check`（无可用检索后端）；Reddit / V2EX / 小红书 / 知乎 / App Store 评论流；任何云厂商价格数字（沿用 R07 决定，不写价格）。
