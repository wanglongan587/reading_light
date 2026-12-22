# R18 · AI 在阅读软件里：用户真正想要什么、讨厌什么，以及 2026 的新形态

> 第三轮增量。基线：`docs/research/round2/R07-ai-companion.md`（防剧透工程、Readwise/Kindle/Google 官方口径、OWASP、BYOK 留存）与 `docs/research/round2/R02-reading-products-2026.md`（阅读产品盘点、微信读书差评、买断模式）。本轮只写**旧报告没有的事实、更细的数字、没被覆盖的角度**；R07 已论证的「引用回原文 P0」「四道闸」「上下文预算分档」不重复展开，只在有新增证据时补。
> **检索限制（如实记录）**：本轮 Exa 多次 429 限流；Reddit（`reddit.com` / `old.reddit.com`）与 V2EX 返回 403；`pair.withgoogle.com` 为 JS 渲染无法取正文；Bing/Google/DDG 的 HTML 检索要么被挑战要么返回无关结果。因此社区证据改用 **HN Algolia API**（`hn.algolia.com`，可回源到具体 comment id）与 **GitHub REST API**（readest issue/PR 原文），中文社区只回源到 PTT 原帖。凡标「搜索摘录」者**未回源**，发布前须复核。

---

## 摘要（可执行）

1. **用户最讨厌的不是「替你读」，是「乱掰」——而且代价是真金白银。** 一手案例（PTT，2026-12-15）：用 AI 整理轻小说大纲，模型「劇情順序錯亂、擅自推測人物情感增加劇情」，来回修正耗掉约 20% 额度；换 GPT 后「一看就沒什麼錯，只是有點短」。**结论：可核对性（能点回原文、能说不知道）比篇幅重要，输出短而准 > 长而像。**
2. **「把书变成播客」吸引人的是声音不暴露 AI 腔，但同样会暴露内容错误。** HN 用户实测（2026-02-19）：Gemini Notebook 的 Audio Overview「聽起來不像 AI 寫的」，而 Slide Decks / Reports「一聽就是 AI 寫的」；另一位用户（2026-07-16）直说双人播客格式「kind of annoying」且不会念数学。**结论：语音形态是 slop 放大器，必须与文本回复同样挂引用与「可能出错」标注，且默认不导出、不分享。**
3. **「书作为 AI 源」在 2026 已经是出版商授权闸门 + 平台自限。** Google 的 Expert Intelligence 要求书页有 `Tools` 徽章 / `Use with Gemini Notebook` 按钮，仅英文、出版商未开启即不合格，自上传到 Play Books 的书不可作源；官方还写明「以 Play Books 电子书为源生成的产物可能因出版商限制无法下载」「避免上传你没有权利的文档」。**微光只处理用户自己的本地文件，但一旦提供「导出/分享 AI 产物」，就跨进了同一条合规线。**
4. **Readest 已经把 AI RAG 写进 main，但没给用户。** README 仍把 `AI-Powered Summarization` 标 🛠 Building、Features 表无 AI；2026-12-21 的 issue/PR 却显示已有索引、混合检索（BM25 + 向量）、Ollama / OpenAI 兼容 / OpenRouter / AI Gateway，且 PR 描述反复出现「The AI settings tab is hidden in production」。**它踩过的坑（整本共享一个 signal/deadline、429 重试撞每分钟限额、Tauri body-stream abort 泄漏）值得直接抄成微光的验收项。**
5. **端侧与本地 RAG 的选型在 2026 已经换了。** Ollama 库当前主力是 `qwen3.5`（0.8b–122b，全系 256K 上下文，vision+tools+thinking），R07 建议的 `qwen2.5:7b` 已过时；书内检索用 `bge-small-zh-v1.5`（512 维 / 95.8 MB / MIT）+ `fastembed-rs v8`（Apache-2.0，含 DirectML）+ `sqlite-vec 0.1.10-alpha.4`（**pre-v1，官方明说会破坏性变更**）即可完全离线，**不需要任何大模型**。

---

## 关键发现

### 1. 被讨厌的第一名：幻觉 + 修正成本，且用户能精确描述失败模式
**结论**：PTT `C_Chat` 帖（2026-12-15 00:46，作者 WashiJoe）记录了完整的失败链：① 需求正当（重看动画后想回顾小说已读部分、并对比改编差异）；② 用 Muse 整理大纲，「根本就在亂掰」「劇情順序錯亂就算了，還會擅自推測人物情感增加劇情」「到底是在創作還是整理」；③ 反复修正耗掉约 20% 用量，「越來越越沒有耐心」；④ 换 GPT，「一看就沒什麼錯，只是有點短」，加长后可用。跟帖补充：Muse「AI 幻覺蠻嚴重的……我貼了 GPT 版的摘要給他，他居然還跟我說 GPT 看錯了」；「大部分的時候都是在敷衍使用者」；「重翻就是最好的方法了其實」；「有些你直接翻 wiki 比較快」；「notebookLM 整理這個算不錯」。
**来源**：<https://www.ptt.cc/bbs/C_Chat/M.1797266777.A.E5E.html>
**证据类型**：社区反馈（一手原帖，已回源）｜**置信度**：高（个案事实）；总体分布无数据。

### 2. 「替你读」的反感真实存在，且指向**所有权**而非**准确度**
**结论**：三条独立证据：① HN 用户转述 404 Media 的「Zombie Internet」定义，其中点名「AI summaries of real books being sold as the book itself」（2026-05-11）；② HN 讨论把 AI 摘要与 CliffsNotes 明确区分——CliffsNotes 是作者另行撰写的可购买短内容，而「AI 摘要由无关第三方生成、让读者可以不去买原书，这是完全不同的情形」（2025-05-13）；③ 中文侧，读者自述「我必须先自己读，再反刍性地理解」，并把 AI 定位为读书方法之外的东西（腾讯新闻 2026-01-28，**搜索摘录**）。另有一条反向但同源的评论：「如果自我提升类书只是要洞察，那些读书摘要 App 早就是十亿美元公司了——它们不是。AI 能比任何书更快地给出洞察，但速度是问题本身，不是解药。书慢，而慢就是重点。」
**来源**：<https://news.ycombinator.com/item?id=48095915>、<https://news.ycombinator.com/item?id=43975810>、<https://hn.algolia.com/api/v1/search?query=AI%20book%20summary&tags=comment>、<https://news.qq.com/rain/a/20260128A05DGP00>
**证据类型**：社区反馈 + 媒体转述｜**置信度**：中（态度证据，非因果）。

### 3. 「替你读」的正面需求全部是**回到书里**
**结论**：被正面描述的用途高度一致：① 隔了两个月忘了早期出场人物，想确认「我是不是该认识这个角色」（MacRumors 论坛，2025-12-15，**搜索摘录**）；② 回顾已读、对比改编（PTT 原帖）；③ 独立开发者把「我隔了一段时间重新听，不记得上次发生了什么」直接做成产品功能（MyNarratorAI 作者自述，HN 2025-03-20）；④ 有人把它类比为「改进版 X-Ray」，而反对者只说「那还读它干什么，Cole's Notes 一下不就行了」（同上论坛）。**没有一条正面评价是「帮我省掉读这本书」。**
**来源**：<https://forums.macrumors.com/threads/kindle-app-now-includes-ai-assistant-for-character-and-plot-questions.2474728/>、<https://news.ycombinator.com/item?id=43420214>、<https://www.ptt.cc/bbs/C_Chat/M.1797266777.A.E5E.html>
**证据类型**：社区反馈｜**置信度**：中。

### 4. 「播客化」的具体好评与差评
**结论**：正面：Gemini Notebook 的 Audio Overview「不像 AI 写的」，被当作头脑风暴工具（HN 2026-02-19，用户 rrherr，同时批评 Slide Decks / Reports 默认「一听就是 AI 写的」，但可用自定义 prompt 改善）。负面：双人播客格式本身被嫌「kind of annoying」，且「can't pronounce math」（HN 2026-07-16）；播客化的可信度问题被 404 Media 的读者侧叙事点名。**推论（研究者）：语音之所以吸引人，是它把「AI 腔」这一最显眼的 slop 信号抹掉了；代价是错误也一起被抹掉。**
**来源**：<https://news.ycombinator.com/item?id=47076499>、<https://news.ycombinator.com/item?id=48937720>
**证据类型**：社区反馈（一手评论）｜**置信度**：中高（个案）。

### 5. Gemini Notebook（原 NotebookLM，2026-07 更名）的**可抄规格**
**结论**（全部取自官方帮助页，已回源）：
- **源**：支持 **ePub**、PDF、DOCX、Markdown、TXT、CSV、PPTX、Google Docs/Slides/Sheets（Sheets 限 100k tokens）、图片、音频（导入时转写）、YouTube（仅公开且有字幕）、Web URL（仅正文文本，不含图片/嵌套页，不支持付费墙）、**已购 Play Books 电子书（仅文本）**、Gemini Chats；**单源上限 500,000 词或 200 MB；免费用户最多 50 个源**。
- **Audio Overview 三形态**：`Deep Dive`（双主持深入对谈）、`Brief`（单人，两分钟内讲完要点）、`Immersive`（多人对话 + 音乐与音效，可提示口音/语气/氛围，或选建议节目形式）；输出语言 **80+ 种**（含简体中文、繁体中文）；官方明示「Audio Overviews, including voices, are AI-generated and may contain inaccuracies or audio glitches」。
- **Interactive mode**：可「Join」进对话向主持提问，主持基于你的源回答后回到原节目；**目前仅英语、仅 Deep Dive**。
- **合规自限（关键）**：「Depending on the publisher's content restrictions, you may not be able to download artifacts generated using a notebook that has a Play Books ebook as a source.」；「Avoid uploading documents you don't have rights to.」
- **引用的边界**：「If the source content is too short, Gemini Notebook references the entire document without citing individual text from your source.」；源更新/删除后，已生成的 studio 产物**不会**随之改变。
- **成本可见性（关键）**：Studio 生成前底部显示 **expected AI usage cost** 条（越满越贵）；配额每 5 小时刷新直到周上限；无配额时可 **Generate later**（仅 Web，可能需要几小时，完成后通知）；套餐倍数：无订阅 / AI Plus 2× / AI Pro 4× / AI Ultra 5× 或 20×（相对 AI Pro）。
**来源**：<https://support.google.com/gemininotebook/answer/16215270?hl=en>、<https://support.google.com/gemininotebook/answer/16212820?hl=en>、<https://support.google.com/gemininotebook/answer/17670842?hl=en>
**证据类型**：官方文档｜**置信度**：高。

### 6. 出版商授权闸门：Google Expert Intelligence
**结论**：只有「Play Books 中符合条件的**英文**电子书」可作为 Gemini Notebook 的源；书详情页在页数旁有 `Tools` 徽章，库里已购书在 Read 旁显示 `Use with Gemini Notebook` 按钮；不合格的书可见但置灰；官方明确「Some books aren't eligible … because the publisher hasn't enabled the feature or because of the book's language or formatting. The number of enabled books changes over time.」；**用户自己上传到 Play Books 的书不能作为源**。
**来源**：<https://support.google.com/googleplay/answer/17068529?hl=en>
**证据类型**：官方文档｜**置信度**：高。

### 7. 「听」是 2026 年 AI 阅读的主战场，定价已经稳定
**结论**：
- **ElevenReader**：Free $0（每月 10 小时 TTS、1,000+ 声音、4.0× 速度、网页与移动同步）；**Ultra $11/月 或 $99/年（年付折 $8.25/月）**：上传内容无限 TTS、200,000+ 付费有声书每月 20 小时、离线下载、**Character Voices（每个角色一个独立声音）**、自定义声音、「Smarter file imports（跳过页眉页脚与填充文本）」。支持 PDF/DOCX/EPUB/Markdown/TXT；90+ 语言；**明确不允许导出音频**（「today the app is only for personal listening and reading」，导出只在网页平台或 ElevenLabs App）。官网自报 4.7★ / 70k+ 评分 / 500 万+ 安装。
- **Speechify**：Free（10 个标准声音、≤1.5×、最多上传 5 个文件）；**Premium $139/年（$11.58/月）或 $29/月**：400+ 声音 / 60+ 语言、≤4.5×、**AI quizzes**、**AI podcasts from any doc**、**AI voice companion for anything you read**。
**来源**：<https://elevenreader.io/>、<https://speechify.com/pricing>
**证据类型**：官方页面（营销口径，数字为一手标价）｜**置信度**：高（价格与功能）；「70k+ 评分」为公司自报。

### 8. 中文侧：AI 被做成「替你读/替你评」的商业卖点，正是差评来源
**结论**（除注明外均为**搜索摘录，未回源**）：
- **得到**：App Store 描述含「AI 学习助手 + AI 学习圈」；用户自述（2026-10-10）提到「AI 伴读功能：看不懂的地方可以根据书中内容提问；读之前也能先看 AI 导读和知识卡片」。
- **帆书（原樊登读书）智能版**：定位「AI 樊登」数字人对话 + 专属记忆 + 讲书；App Store 显示 299 个评分 5.0；小米应用商店版本 1.1.6，更新时间 2026-12-18；另有独立企业版 App（2026-03）。
- **「且听」**（罗永浩，2025-12-30 发布）：用 AI 把一本书压成几万字文稿再朗读；播客评测（2026-01-21）专门讨论「AI 幻觉在且听的使用中是否存在」，并指出书库里没有小说。
- **微信读书**（2026-11）：留言区在进入正文前就把后几十页的情节讨论摆到前面（剧透），同时留言区充满「三段式、末尾情绪转折」的模型书评。
**来源**：<https://apps.apple.com/tm/app/%E5%BE%97%E5%88%B0-%E8%AF%BE%E7%A8%8B%E5%90%AC%E4%B9%A6%E7%94%B5%E5%AD%90%E4%B9%A6/id1016323413>、<https://www.sina.cn/weibo/detail/5352413781296893.html>、<https://apps.apple.com/cn/app/%E5%B8%86%E4%B9%A6%E6%99%BA%E8%83%BD%E7%89%88-ai%E6%A8%8A%E7%99%BB%E9%99%AA%E4%BD%A0%E8%81%8A%E4%B9%A6-%E8%A7%A3%E6%83%91-%E8%AF%BB%E6%96%87%E6%A1%A3/id6749564239>、<https://app.mi.com/details?id=com.xinxuan.fanshuzhinengban>、<https://www.xiaoyuzhoufm.com/episode/696f3feeef1cf272a76cd916>、<https://www.chatpicture.com/zh-tw/blog/%E9%82%A3%E5%80%8B%E5%A4%A7%E5%AE%B6%E9%96%8B%E5%A7%8B%E6%87%B7%E7%96%91%E6%9B%B8%E8%A9%95%E6%98%AFai%E5%AF%AB%E7%9A%84%E9%96%B1%E8%AE%80app>
**证据类型**：应用商店页 / 媒体报道 / 社区帖（搜索摘录）｜**置信度**：中（功能存在）；低（评分、用户量、具体体验描述）。

### 9. 独立新品形态（HN 一手自述）
**结论**：① **Lex**（`lex-books.com`，创始人 2026-03-26 自述）：600 万+ 书籍与有声书免费、无需注册即可读/听；Premium 提供独家译本、授权内容、**lexicons（书籍摘要）** 与 **Lex AI（带 RAG / 书籍索引的对话式阅读助手）**。② **MyNarratorAI**（2025-03-20）：ePub → 全角色配音有声书，附加「问 AI 上次发生了什么」「选中文本让 AI 画出来」「从提示生成有声书」「接入古登堡公版书」「逐角色改配音」。③ **Vois**（2026-03-12）：**全本地**桌面语音工作室（Tauri 2 + Rust），三个引擎（快速 / 表现力 / 多语言 23 种）、63 个声音、15 秒样本克隆、文本描述设计声音、多说话人脚本、多轨时间线、响度母带；**$29/月 或 $14/月（年付 $168）**，免费档每天 10 次生成。
**来源**：<https://news.ycombinator.com/item?id=47525829>、<https://news.ycombinator.com/item?id=43420214>、<https://news.ycombinator.com/item?id=47350847>
**证据类型**：社区反馈（创始人自述，营销立场）｜**置信度**：中。

### 10. Readest：AI 已进 main，但对用户隐藏；它的工程教训可直接抄
**结论**：README（main 分支，已回源）的 Features 表**没有 AI**，`AI-Powered Summarization` 仍在 Planned Features 标 🛠。但 GitHub API 显示 2026-12-20/21 有一串 AI 索引 issue/PR（#9187、#9189、#9198、#9200、#9205、#9207、#9211），包含：IndexedDB 索引器、`hybridSearch`（向量 + **BM25 关键词回落**）、`Reedy` 后端、Ollama / OpenAI 兼容 / OpenRouter / AI Gateway provider、AI tab；多条 PR 描述写着「The AI settings tab is hidden in production」。可抄的**具体数字与失败模式**：
- 分块 **500 字符**；批大小 **16**；每批独立 **120 s** deadline 与 abort signal；查询 embedding **30 s** 超时后回落 BM25；索引失败只重试失败批、全部成功才落盘；取消则不保存任何 chunk。
- 规模换算：**2,048 chunk ≈ 90 万字符**；一本 3,051 chunk 的书在批大小 16 下是 **191 次请求**；实测《战争与和平》393 个 section → **6,753 个 passage**；提取阶段曾做 762 次章节深拷贝，改为复用后 11 次，中位耗时 74.65 ms → 26.55 ms。
- 429 陷阱：OpenRouter 免费 embedding（`nvidia/nemotron-3.5-embed-1b:free` 等）限 **20 次/分钟**，而重试退避是 2/4/8 秒，全部落在限速窗口内 → 整本索引失败且**不保存任何进度**。
- Tauri 特有：多个请求共用一个 `abortSignal` 时，已完成的请求会在 deadline 触发后抛「The resource id … is invalid」（body-stream abort 监听器残留）。
**来源**：<https://raw.githubusercontent.com/readest/readest/main/README.md>、<https://api.github.com/search/issues?q=repo:readest/readest+AI+in:title>（issue #9187/#9189/#9198/#9200/#9205/#9207/#9211，2026-12-21）
**证据类型**：一手源码仓库 / 一手 issue｜**置信度**：高。

### 11. 端侧模型 2026：主力已经换成 qwen3.5
**结论**（Ollama 官方库页，已回源）：`qwen3.5`（30.8M 下载，更新 2 个月前）标签 `vision tools thinking`，尺寸 **0.8b / 2b / 4b / 9b / 27b / 35b / 122b**，**全部 256K 上下文**，输入 Text+Image；体积：`0.8b` 1.2–1.3 GB、`2b` 2.7–3.1 GB、`4b` 3.3–4.0 GB、`9b` 6.6–7.6 GB（= `latest`）、`27b` 17–20 GB、`35b` 22 GB、`122b` 81 GB；另有 MLX 变体。库内同期新品：`qwen4`（6 天前）、`qwen3.8`（27b，6 天前）、`qwen3.6`（27b/35b，1 个月前）、`gemma4`（含 `audio` 标签，e2b/e4b/12b/26b/31b，2 个月前）、`glm-4.7-flash`（自称 30B 级最强，6 个月前）、`lfm2.5-thinking`（1.2b，端侧）。embedding 侧：`qwen3-embedding`（0.6b/4b/8b）、`embeddinggemma`（300m）、`bge-m3`（567m）、`nomic-embed-text-v2-moe`。
**来源**：<https://ollama.com/library>、<https://ollama.com/library/qwen3.5>
**证据类型**：官方文档｜**置信度**：高（体积/上下文/标签）；**中文长文质量无一手评测**，不写结论。

### 12. 书内检索的离线栈：数字全部可核
**结论**：
- **`BAAI/bge-small-zh-v1.5`**：BERT，**512 维**，参数量 **23,954,432**，`model.safetensors` **95,827,648 字节（95.8 MB）**，**MIT 许可（可商用）**，HF 下载 1,419,494，最后更新 2023-10-12。C-MTEB：small-zh-v1.5 avg **57.82** / retrieval **61.77**；base-zh-v1.5（768 维）63.13 / 69.49；large-zh-v1.5（1024 维）64.53 / 70.46。
- **用法要点（官方 FAQ）**：相似度分布约在 **[0.6, 1]**，**0.5 以上不代表相似**；需要阈值时按自己数据选（示例 0.8 / 0.85 / 0.9）；短查询检索长文档时**给查询加指令**「为这个句子生成表示以用于检索相关文章：」，**文档一律不加**；v1.5 不加指令也只轻微退化。
- **`fastembed-rs` v8**（Apache-2.0，同步 API、无需 Tokio，基于 `ort` + HF tokenizers）：内置 `BAAI/bge-small-zh-v1.5`、`bge-large-zh-v1.5`、`bge-m3`、`Qwen/Qwen3-Embedding-0.6B/4B/8B`（`qwen3` feature，candle 后端，支持 GGUF 量化）、`google/embeddinggemma-300m`（含 4-bit）、重排 `BAAI/bge-reranker-base`、`jinaai/jina-reranker-v2-base-multilingual`；**Windows GPU 走 `directml` feature**（`ort = "=2.0.0-rc.15"`）；自带 `similarity::{cosine_similarity, top_k}`；模型首次下载后离线可用，缓存目录可用 `FASTEMBED_CACHE_DIR` / `with_cache_dir` 控制，`HF_ENDPOINT` 可换镜像。
- **`sqlite-vec`**：当前版本 **0.1.10-alpha.4**，README 明写「pre-v1, so expect breaking changes」；纯 C 无依赖，支持 float / int8 / binary 向量与 metadata / auxiliary / partition key 列；Rust 绑定 `cargo add sqlite-vec`。
**来源**：<https://huggingface.co/BAAI/bge-small-zh-v1.5>、<https://huggingface.co/api/models/BAAI/bge-small-zh-v1.5?blobs=true>、<https://github.com/Anush008/fastembed-rs>、<https://github.com/asg017/sqlite-vec>
**证据类型**：官方模型卡 / 一手源码仓库｜**置信度**：高。

### 13. 引用不是免费的：让模型复述引文会同时伤害质量与可核对性
**结论**：HN 线程（2026-07-16）里两种体验并列：「让 LLM 把所有引文都复制一遍很笨重，结果还答不好；不复制你又看不到来源」vs「Claude / ChatGPT 找不到东西就开始编，Notebook 99% 的回答都基于引文」。**推论：引用必须由应用侧从本地原文取（R07 的 evidence id 方案），不要让模型输出引文文本。**
**来源**：<https://news.ycombinator.com/item?id=48937670>、<https://news.ycombinator.com/item?id=48937802>
**证据类型**：社区反馈｜**置信度**：中。

### 14. 信任侵蚀是整体性的，且与成本强相关
**结论**：同一线程里有人写「I can't trust NotebookLM with serious work and have stopped using it」；另有人报「一个 prompt 用掉 83% 的会话配额」「一次 prompt 烧掉一周额度」。**推论：AI 阅读功能的信任不是靠「更准的模型」修的，是靠「这次花多少、依据哪几段、错了怎么退」修的。**
**来源**：<https://news.ycombinator.com/item?id=48937872>、<https://news.ycombinator.com/item?id=48939363>、<https://news.ycombinator.com/item?id=48946060>
**证据类型**：社区反馈｜**置信度**：中。

### 15. 「不直接给答案」是可迁移的教学法设计（ChatGPT Study Mode）
**结论**：OpenAI 官方博文写明 Study Mode 由**与教师、科学家、教育学专家共同编写的自定义系统指令**驱动，行为准则包括：鼓励主动参与、管理认知负荷、主动发展元认知与自我反思、激发好奇、提供可执行且支持性的反馈；功能形态是苏格拉底式提问 + 提示 + 自我反思提示、分段脚手架回答、按水平个性化、知识点检查；可随时开关。官方同时承认局限：「powered by custom system instructions… even if it results in some inconsistent behavior and mistakes」，并计划在学到经验后把行为训练进主模型。
**来源**：<https://openai.com/index/chatgpt-study-mode/>（页面未显示发布日期）
**证据类型**：官方文档｜**置信度**：高（描述）；**迁移到小说阅读的有效性：待核实**。

---

## 可直接落地的规格

### A. AI 功能优先级矩阵

评分：用户价值 1–5（5 最高）；信任风险 1–5（5 最危险）；实现成本 1–5（5 最贵）。括号内为**研究者推断**（无公开数据），其余基于上文证据。

| 功能 | 用户价值 | 信任风险 | 实现成本 | 结论 |
|---|---:|---:|---:|---|
| 段落共读（已有）+ **引用可点回原文** | 5 | 5（幻觉/剧透） | 3 | **P0**（R07 已列为最大缺口，本轮证据再次确认「乱掰」是第一差评来源） |
| 前情提要（已读边界硬约束） | 4 | 5 | 3 | **P0**（补输出校验闸 + 缓存指纹，R07 §A/§E） |
| **发送前代价预览**（段数/字数/是否出境/预计用量条） | 4 | 2 | 1 | **P0**（Gemini Notebook 的 expected cost 条 + Generate later 是可抄先例） |
| **语义重逢**（本地嵌入 + FTS5 兜底） | 4 | 1（纯本地） | 3 | **P0/P1**（不需要大模型，见 §C①） |
| 离线人物共现图谱（诚实标签「同段共现 N 次」） | 3 | 2 | 2 | **P1**（R07 §G 已有规格） |
| 词句注脚「请求上下文释义」（预算 ≤600 in / ≤300 out） | 3 | 3 | 2 | **P1**（R02 S2 已给预算） |
| **把已读变成可听的回顾**（本地 TTS + 前情/划线文本，**不导出**） | 4 | 3 | 3 | **P1**（见 §E 合规边界） |
| 模型选择「快 / 细」两档 + BYOK 列表 | 3 | 2 | 2 | **P1**（预置改 qwen3.5，见 §D） |
| 完读信 AI 润色（保留人工编辑） | 2 | 3 | 1 | **P2** |
| 本地只读 MCP 出口（R02 S3） | 3 | 3 | 3 | **P2** |
| 整本书摘要 / 「三分钟掌握」 | 1 | 5 | 1 | **不做**（证据 2：反所有权） |
| AI 代写书评 / 代写笔记 / AI 划线评论 | 1 | 5 | 1 | **不做**（证据 8：微信读书差评核心） |
| 双人播客式解读整本书 | 2 | 4 | 4 | **不做**（证据 4：格式被嫌 + 掩盖错误）；只做「听你自己的划线回顾」 |
| 云端 AI 朗读整本书 | 3 | 3（版权/导出） | 3 | **P2**（微光已有本地 TTS；ElevenReader 明确不导出，说明这是雷区） |
| 自由聊天框 | 2 | 5 | 1 | **不做**（用「换一个问题」chip；R07 已定） |

### B. 5 条「AI 界面反 slop」规则

1. **引文只能来自本地原文。** 模型只允许返回 evidence id（`E3`），应用侧按 id 取 `quote`/`cfi`；模型自造的引号串一律剥离并降级。（证据 13）
2. **召回不足就说不知道。** 触发条件（任一）：evidence 为空、`top1 cosine < 阈值`（bge-small-zh 建议先按 0.80 起测，官方提醒分布集中在 [0.6,1]、0.5 无意义）、命中片段全部越出已读边界。固定文案：「在你已读到这里的内容里，我没找到足够依据。」**不允许模型自由发挥填空。**
3. **禁总结腔。** 禁 emoji、禁标题、禁 Markdown 列表、禁「省流 / 三分钟 / 替你读完 / 你一定会」；前情提要按 Spotify 四维度验收（记忆线索 / 语气 / 期待感 / 剧透），不按「摘要相似度」验收。（R07 + 证据 2）
4. **代价前置、可延后。** 每次发送前一行：`将发送 {n} 段、约 {k} 字已读正文给 {provider}`；本机/局域网/云端三态标签必须精确（R07 已指出 `is_local()` 漏 `172.16.0.0/12`）；超额时给「稍后生成」而不是排队黑盒（Gemini Notebook `Generate later`）。
5. **语音不等于免检。** 音频回顾同样挂引用与「AI 生成，可能有误」；**默认不导出、不分享、不进备份**；如确需导出，PNG/音频元数据写 AIGC 标识（GB 45438—2025 思路，适用性待法务确认）。

### C. 3 个「不需要大模型」的 AI 感功能

① **语义重逢（本地嵌入）**
- 栈：`fastembed = "8"` + `EmbeddingModel::BGESmallZhV15`（512 维 / 95.8 MB / MIT）+ `sqlite-vec 0.1.10-alpha.4`；Windows 可选 `features = ["directml"]`。
- 写入：每条划线/手账条目按 **≤500 字符**切块（与 Readest 对齐），`query_instruction` **只加在查询侧**（`为这个句子生成表示以用于检索相关文章：{q}`），文档侧不加；向量 L2 归一化后存 `float[512]`。
- 读取：`FTS5 BM25 top 20 ∪ vec0 KNN top 20` → 合并去重 → 可选 `bge-reranker-base` 取 top 3 → 展示时**必须带原文 + 章节 + 日期**，点击 `locate(cfi)`。
- 兜底：向量库不可用或 30 s 超时 → 纯 FTS5（Readest 的 BM25 回落同款）。
- 风险控制：`sqlite-vec` 是 **pre-v1 alpha**，必须把向量表做成**可随时重建的派生数据**（记录 `model_id` + `dim` + `chunker_version`，不匹配即丢弃重建）。

② **人物共现图谱骨架（纯 SQL/规则）**
- 候选沿用 `extract_candidate_names` 三类启发式 + 阈值：出现 ≥3 次、跨 ≥2 章、单章占比 <60%、停用词表 ~120 条。
- 边：段落级共现，同段内两名字距离 ≤120 字计 1 次，**`weight ≥ 3` 才画边**；UI 只写「同段共现 N 次」，**不写关系语义**（师徒/敌对留给 LLM，且默认不做）。
- 修正 R07 指出的缺陷：`offline_companion_preview` 现在用 `characters.windows(2)` 造线性假关系，应改为真实共现矩阵。

③ **「你反复回到的念头」（划线聚类）**
- 对单书（≥8 条划线）或跨书（≥20 条）做 k-means（k=3..5，k 由轮廓系数在 2..6 中选），输入为 ①的 512 维向量。
- 展示：只给**每簇的 2 条代表原句 + 簇内条数 + 时间跨度**；不生成簇名（生成名字 = 又一次幻觉入口）；标题固定为「你反复回到的几个念头」。
- 入口：手账 → 更多 → 阅读回响；不占书房/书页首屏预算（DESIGN §1.2 书房 6 项、书页 4 项、手账 5 项不变）。

### D. 模型与检索参数表（替换 R07 的旧预置）

| 项 | 现状 | 建议 |
|---|---|---|
| Ollama 预置模型 | `qwen2.5:7b` | `qwen3.5:4b`（3.3–4.0 GB，256K 上下文）/ 高配 `qwen3.5:9b`（6.6–7.6 GB）；提示文案同步改 `ollama pull qwen3.5:4b` |
| 上下文预算 | 硬编码 7200/4800/1200 字符 | 按 `num_ctx` 分档（R07 §B），但**默认值改为显式传参**，不依赖 Ollama 默认 |
| 温度 | 全任务 0.65 | 严格 JSON（前情/图谱）0.2–0.4；散文（共读/心情）0.6–0.7 |
| 查询 embedding 超时 | 无 | **30 s**，超时回落 FTS5 |
| 索引批 | 无 | 批大小 **16**，每批独立 signal + **120 s** deadline，失败只重试该批，全部成功才落盘 |
| 429 处理 | 无 | 读 `Retry-After` / `retry-after-ms`；缺失时退避 **≥60 s**（Readest 用 2/4/8 s 撞了 20 RPM 的限额） |
| 取消语义 | 硬超时 | 取消后丢弃迟到回复，且**不写入任何半成品索引** |

### E. 「把书变成可听的回顾」的最小合规实现

- **输入只限用户自己的东西**：已读范围内的前情文本、用户划线、手账条目；**不发送整本书、不发送未读部分**（与 §5「已读边界」一致）。
- **生成在本机**：`Kokoro`/系统语音等本地 TTS（微光已有双轨 TTS），单说话人；**不做双人对话**（证据 4：格式被嫌，且对谈会诱导模型「演」而不是「引」）。
- **时长**：60–120 秒；结构固定为「你读到第 N 章 → 三条记忆线索 → 一句原文引用（读原句，不读模型改写）」。
- **引用**：每条记忆线索后念出「出自第 N 章」，UI 同时给出可点击的 `locate(cfi)`。
- **导出**：默认**不提供**导出与分享（ElevenReader 明确「only for personal listening」）；若后续要导出，必须先过法务并写 AIGC 元数据。
- **标注**：播放条常驻「AI 整理，可能有误」。

---

## 对微光阅读的建议

**P0（立刻做）**
1. **引用回原文**：在 `crates/core/src/model.rs` 的 `BookCompanionCache` 增加 `#[serde(default)] evidence: Vec<CompanionEvidence>`，在 `crates/core/src/mood.rs::parse_companion_json` 之后做 id 白名单 + `cfi_within_parsed_boundary` 校验；UI 悬停显示原句、点击 `locate(cfi)`。（R07 §D 已给结构，本轮新增证据 13 强化「不要模型复述引文」）
2. **发送前代价预览 + 三态位置标签**：`crates/core/src/mood.rs` 各 payload 构造处统一走一个 `describe_outbound()`，返回 `{segments, chars, provider, locality}`；修 `AiSettings::is_local()` 的 `172.16.0.0/12` 漏判。
3. **输出校验闸**（未读独有词二次校验）与**缓存指纹失效**（`boundary_fingerprint`）：R07 §A/§E，代码位置同 1。
4. **语义重逢的可行性验证**：先做**只读原型**（`fastembed` + `sqlite-vec`，向量表为可重建派生数据），用 3 本中文书对比「FTS5 only vs 混合」的 top-5 命中，达标再排期。
5. **索引与查询的超时/取消/429 规格**（§D 表）写进 DESIGN §4.2 第 4 点与 §5，避免重蹈 Readest 的整本重试。

**P1（值得做）**
6. **人物共现图谱**：按 §C② 改为真实共现矩阵，去掉 `characters.windows(2)` 的线性假关系；标签只写「同段共现 N 次」。
7. **「你反复回到的念头」**（§C③）：入口放手账 → 更多，不占首屏预算。
8. **模型预置升级到 qwen3.5**，并在连接测试里读 `/api/tags` 时把超时覆盖到 body 读取（Readest #9189 的教训）。
9. **可听的回顾**（§E）：限定为「已读 + 用户自己的划线 + 本机 TTS + 不导出」。
10. **文案纪律落进 `COMPANION_INSTRUCTIONS`**：禁 emoji/标题/列表/断言句，禁「省流/三分钟/替你读完」。

**P2（观察）**
11. 本地只读 MCP 出口（R02 S3）。
12. 完读信润色保留但默认不主动出现。
13. 观察 Gemini Notebook 的 Interactive mode（目前仅英语 + Deep Dive）是否下放到中文；若下放且口碑好，再评估「可以插话」的回顾形态——但仍限于已读范围。

---

## 与现有实现的差距

| # | 2026 市场事实（本轮） | 微光现状（DESIGN v2.4 / 代码路径） | 差距 | 建议 |
|---|---|---|---|---|
| 1 | 差评第一来源是「乱掰」而非「替你读」（证据 1） | DESIGN §4.2 第 4 点已限定「仅发送本段与已读前文」「先本地预览再发送」；但 `BookCompanionCache` 无 evidence 字段（R07 差距 #1） | **P0**：可核对性缺失 | 见 P0-1 |
| 2 | 引用应由应用侧取原文（证据 13） | `parse_companion_json` 只解析 JSON | **P0** | evidence id 白名单 |
| 3 | Gemini Notebook 在生成前显示 expected usage cost 条 + Generate later（证据 5） | DESIGN §4.2 只规定「等待时可停止，失败可重试」 | 缺**代价前置**与**延后生成** | P0-2 |
| 4 | Readest 索引批/超时/429 规格（证据 10） | 无向量层，无索引批概念 | 若做语义重逢，需先写规格 | P0-5 |
| 5 | 端侧主力换 qwen3.5（R07 写 qwen2.5:7b） | `AiSettings::for_preset("ollama")` 默认 `qwen2.5:7b`（R07 差距 #10） | 预置过期 | P1-8 |
| 6 | 「播客化」需挂引用 + 不导出（证据 4、7） | DESIGN 未规定任何音频 AI 产物 | 缺规格 | P1-9 + §E |
| 7 | 出版商授权是「书作为 AI 源」的通用闸门（证据 6） | 微光只处理用户本地文件，DESIGN §3.4.11 已严格限制在线来源 | 方向安全；**风险点在导出/分享 AI 产物** | 导出前过法务 |
| 8 | 桥接协议冻结：11 命令 / 15 事件，不得新增变体，可选字段须登记，第三个字段须升版（DESIGN §7.1） | AI 全部落在原生抽屉 | **约束提醒**：AI 引用跳转只能复用现有 `locate(cfi)`，不得新增桥接变体 | 在 §7.2 登记 AI 引用的落点 |
| 9 | 首屏预算：书房 6 / 书页 4 / 手账 5（DESIGN §1.2） | 伴读在 NativeDrawer 内 | 新 AI 入口不得占首屏；聚类入口放手账「更多」 | P1-7 |
| 10 | 静止态严格 0 FPS（DESIGN §6.3） | — | 任何「正在思考」动画必须是有期限的静态骨架，禁止呼吸式骨架 | 沿用现有规范 |

---

## 矛盾与缺口

**矛盾（记录不调和）**
1. **「播客化」到底是蜜糖还是砒霜**：同一 HN 线程里有人说 Audio Overview 不像 AI 写的（好评），有人说双人格式很烦、不会念数学（差评）；媒体侧（虎嗅，R02 已引）说 AI 摘要「介于有声书与原书之间」。**没有公开数据能判定哪种格式的留存更好。**
2. **Readest 到底发没发 AI**：README 仍标 🛠 Building、Features 无 AI，但 main 已有完整 AI 索引代码且 PR 写明「AI settings tab is hidden in production」。**两种事实并存：代码存在 ≠ 用户可见。** R02/R07 记的「Readest 未发布 AI」需要补这句限定。
3. **Readwise 的承诺 vs 现实**（R07 矛盾 1）本轮未获新证据，维持原记录。
4. **「更快」的价值**：有人认为 AI 能比书更快给出洞察（正），有人认为「速度是问题本身」（反）。这是产品立场分歧，不可调和，只能选边：微光选「回到书里」。

**缺口（未核实）**
- Reddit（r/books / r/readwise / r/ereader / r/ChatGPT）**本轮完全无法访问**（403），所有英文社区证据来自 HN；HN 用户结构与 Reddit 读书社区不同，**不能外推**。
- App Store / 小红书 / 知乎 / X 的原始评论流本轮未抓取；微信读书 2026-11 争议、得到、帆书、且听均为**搜索摘录未回源**。
- 端侧中文小模型在「前情提要」这一具体任务上的质量**仍无一手评测**（R07 同一缺口未闭合）；本轮只补了体积/上下文/标签。
- Gemini Notebook 与 Expert Intelligence 的中文支持：Play Books 侧**仅英文**；Audio Overview 输出语言支持中文，但**是否有中文书源可用未核实**。
- ElevenReader / Speechify 的「AI 播客 / AI voice companion」的具体交互形态与是否可回原文：官网未细述，**待核实**。
- `Empty`（V2EX，2026-06-21，称按 `utf16Offset` 字符级硬过滤）与 `Graspium`（2026-09-19，按书签边界回答）**均 403/未回源**，其实现细节不可引用。
- 微信读书 AI 问书条款更新日期、Readwise Books 发布日期、Google「spoiler-free」原始出处：R07 已标待核实，本轮未闭合。
- 各云厂商当前价格：仍不写任何价格数字（R07 同一决定）。

---

## 来源清单

**保留（一手 / 已回源）**
- PTT C_Chat 帖（2026-12-15）<https://www.ptt.cc/bbs/C_Chat/M.1797266777.A.E5E.html> — 幻觉、修正成本、模型对比的第一手个案。
- Gemini Notebook：源与限制 <https://support.google.com/gemininotebook/answer/16215270?hl=en>；Audio Overview <https://support.google.com/gemininotebook/answer/16212820?hl=en>；用量与 Generate later <https://support.google.com/gemininotebook/answer/17670842?hl=en>；Expert Intelligence <https://support.google.com/googleplay/answer/17068529?hl=en>。
- Google 官方博客（2024-09-11）Audio Overview 发布文 <https://blog.google/technology/ai/notebooklm-audio-overviews/> — 「不是全面或客观的观点，只是你上传源的反映」「可能引入不准确」「当时只能说英语」。
- ElevenReader 官网 <https://elevenreader.io/> — 定价、Character Voices、**不导出音频**。
- Speechify 定价页 <https://speechify.com/pricing> — Free/Premium 权益与价格。
- OpenAI Study Mode <https://openai.com/index/chatgpt-study-mode/> — 教学法驱动的系统指令与已知局限。
- Ollama 模型库 <https://ollama.com/library>、qwen3.5 <https://ollama.com/library/qwen3.5> — 2026 端侧模型现状与体积/上下文。
- BAAI bge-small-zh-v1.5 模型卡 <https://huggingface.co/BAAI/bge-small-zh-v1.5>、HF API <https://huggingface.co/api/models/BAAI/bge-small-zh-v1.5?blobs=true> — 维度、参数量、文件大小、许可、C-MTEB 分数、相似度分布说明。
- fastembed-rs <https://github.com/Anush008/fastembed-rs> — v8、模型清单、DirectML、缓存、similarity 工具。
- sqlite-vec <https://github.com/asg017/sqlite-vec>（VERSION = `0.1.10-alpha.4`）— pre-v1 声明与能力。
- readest README <https://raw.githubusercontent.com/readest/readest/main/README.md> — AI 仍未进 Features。
- GitHub REST API（readest AI issue/PR，2026-12-21）<https://api.github.com/search/issues?q=repo:readest/readest+AI+in:title> — 索引批、超时、429、Tauri abort 的具体数字与失败模式。
- HN 评论（一手社区）：<https://news.ycombinator.com/item?id=48095915>、<https://news.ycombinator.com/item?id=43975810>、<https://news.ycombinator.com/item?id=47076499>、<https://news.ycombinator.com/item?id=48937720>、<https://news.ycombinator.com/item?id=48937670>、<https://news.ycombinator.com/item?id=48937802>、<https://news.ycombinator.com/item?id=48937872>、<https://news.ycombinator.com/item?id=48939363>、<https://news.ycombinator.com/item?id=48946060>、<https://news.ycombinator.com/item?id=47525829>（Lex）、<https://news.ycombinator.com/item?id=43420214>（MyNarratorAI）、<https://news.ycombinator.com/item?id=47350847>（Vois）；检索入口 <https://hn.algolia.com/api/v1/search?query=AI%20book%20summary&tags=comment>。

**降权 / 未回源（仅作线索，标注「搜索摘录」）**
- 得到 App Store 页、新浪微博用户帖、帆书 App Store / 小米商店页、小宇宙「且听」评测、chatpicture 微信读书 AI 书评长文、MacRumors 论坛帖、MakeUseOf 评测、Meredith Rankin Substack、腾讯新闻「我的读书搭子是 AI」、V2EX `Empty`、Graspium 博客 — 全部**未回源**，数字与引语不得直接引用。
- Bing / DuckDuckGo / Google 的 HTML 检索 — 被挑战或返回无关结果，未采用。
- `pair.withgoogle.com`（People + AI Guidebook）— JS 渲染，无法取正文；本轮因此**没有**引入 PAIR 的解释性/反馈控制原则原文，改用 Gemini Notebook 与 Study Mode 的官方产品化实例。
- 各类「本地模型中文质量横评」SEO 文章 — 无一手实测，未采用。
