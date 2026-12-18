# Research: 阅读软件中的 AI 共读、回忆、总结与知识管理

## Summary

优秀产品把 AI 约束在用户授权范围内：默认只处理已读或选中内容，引用回到原文，写入和出境需明确同意。Glow 已有本地 FTS5、进度截断和 BYOK/Ollama；重点应是把这些卖点做成可验证的安全属性，而非继续堆功能。

## Findings

1. **Readwise：逐段证据与权限化工具。** 单文档聊天使用正文、元数据、阅读位置与会话历史；Global Ghostreader 搜全库后给逐段引用，悬停预览原句、点击跳原文。写工具默认每次确认，读工具可默认允许；自带 OpenAI Key 的请求走用户自己的 OpenAI 条款，不受 Readwise 承诺覆盖。文档只说使用阅读位置，并未承诺硬截断未来章节。[1][2][3]（官方文档；置信度：高）

2. **Kindle 与微信读书：默认边界与显式越界。** Kindle Story So Far 只回顾到停读处；Ask this Book 默认答到当前阅读位置，也可主动问整本。微信读书 AI 问书引用整理书中观点；条款要求标注 AI 与来源，承认可能不准确，并声明收集搜索记录、访问时间和赞踩反馈。[4][5]（官方原文；置信度：高）

3. **知识库：权限、记忆与回溯。** Notion AI 沿用页面权限，embedding 找页后交模型；默认不训练，非 Enterprise 的提供商留存不超过 30 天，少数企业模型为 opt-in 例外。Mem 2.0 主打离线优先、旧笔记自动浮现和可编辑笔记的 Agent，并有版本历史；但安全页称 AI 处理时内容会解密给第三方。Recall（recall.it，非 Windows Recall）默认只查个人库，可选 Web/混合，答案逐条链接卡片或视频时间戳，并配套间隔重复；知识库在云端，只有浏览增强是本地优先。[6][7][8]（官方文档；置信度：高）

4. **Perplexity 与 Arc Max：引用、透明与平台依赖。** Perplexity 返回带内联引用和来源标签的答案，API FAQ 明确 ZDR 非默认。Arc Max 曾逐项列出数据去向（Ask on Page 向 OpenAI/Anthropic 发送页面内容与 URL）；Arc 已宣布 2026-12-22 停服，说明 AI 能力应可关闭、可迁移。[9][10]（官方原文；置信度：高）

5. **防剧透是检索前的硬约束，不是提示词提醒（研究判断）。** 用 EPUB CFI/spine 或 TXT 段落号记进度，在 SQL/向量查询前按 `book_id + chapter_idx + end_offset <= cutoff` 过滤；当前章只给已读段，排除目录、后文、书评、作者注、他人笔记和联网结果。整本提问应为一次性显式解锁，二次确认且不记忆。对抗测试覆盖“结局是谁”等问句，并检查实际发送的上下文。即使上下文截断，模型仍可能凭预训练记得名场面，所以答案必须只依据所给证据，证据不足即拒答；文案说“只依据你读到的位置”，不承诺“绝对零剧透”。（研究判断；置信度：中高）

6. **引用要回原文并经代码校验。** 模型只返回证据编号；应用从数据库取真实片段，校验编号属于当前作用域，再生成悬停看原句、点击跳 CFI 的引用卡。区分“原文”“我的划线与手账”“模型补充”；没有合格证据就说“已读内容不足”。不要展示模型自己复述的“原句”，也不要在回答末尾只放文档链接。[1][2][5][8]（产品证据 + 研究建议；置信度：高）

7. **本地 RAG：先 FTS5/BM25，语义检索按证据增量引入。** FTS5 的 BM25 适合书名、专名、原句且无需模型，现有 CJK bigram 应保留；SQLite trigram 对少于 3 个 Unicode 字符的查询不命中，不适合二字词。embedding 解决换述召回，但增加分块、模型下载、索引重建与版本管理；Qdrant 也提醒混合检索增加存储、索引与查询成本，应先测 BM25 基线。建议用几十到上百条真实“跨书回响”查询建评测集；释义漏召回明显时，再加本地中文小模型（如 bge-small-zh-v1.5）、按段切块并写入书/章/CFI 元数据，用 RRF 合并。小库可先做剪枝余弦；sqlite-vec 自标 pre-v1，采用前应锁版本。换模型必须重建并删除旧向量。[11][12][13][14]（官方文档 + 建议；置信度：高）

8. **BYOK/本地 UX：区分“检索位置”和“推理位置”。** 状态分“本机检索”“本机模型”“云端模型”：检索在本机不代表生成在本机，片段仍可能出境。Key 放系统密钥链或同等保护，只显示尾号，不进入提示词、日志、备份和诊断；同一面板完成测试、删除、切换。请求前预览“发送片段数、章节范围、服务商”，失败不得静默切云，并提供“不联网，只用本机检索”。Readwise 明确自带 Key 受服务商条款约束，值得照搬。[3][10]（官方原文 + 建议；置信度：高）

9. **把书、剪藏和 OCR 当不可信输入。** OWASP 指出间接注入可藏在文件/网页中，RAG 不能完全消除；应隔离并标注外部内容、限制模型行为、敏感操作人工确认，工具按最小权限在代码侧执行。Glow 共读默认只读；写入划线/笔记走白名单命令并由界面确认，禁止 shell、任意 URL 和文件访问。AI 输出不渲染远程图片或任意 HTML；诊断与导出不含正文和密钥；删会话时同步清理检索/向量条目。[15]（标准 + 建议；置信度：高）

## Glow Reading 落地优先级

**P0：** ①把进度截断下沉为数据库/检索门禁并配对抗测试；②证据编号、原文卡、拒答；③本机/云端状态、发送预览、密钥隔离、禁止静默回退；④注入隔离与只读工具。**P1：** 会话与跨书记忆的查看/删除/保留设置；先用真实查询评估检索，再决定 embedding/RRF；旧句重逢与间隔重复由用户开启并附证据。**P2：** 全库综合、动态人物图谱、Agent 自动编辑——先有作用域过滤、来源分级和版本回滚；Mem 的版本历史与 Readwise 的写操作确认是底线。[1][2][7]（研究建议；置信度：中高）

**建议文案。** 状态：“只读到你这里 · 已读至第 {章}”“本机检索 · 不联网”“本机模型 · 内容不离机”“云端模型 · {provider}”。发送前：“检索在本机完成。继续后会把当前段落和 {n} 条相关划线发送给 {provider}，不会上传整本书。”无证据：“在你已读到这里的内容里，我没找到足够依据。要翻到下一章后再问吗？”整本：“开放整本会包含后文剧透，仅本次提问有效。”失败：“本机模型未连接。可重试、改用本机检索，或手动切到云端模型。”页脚：“AI 整理，可能出错；点引用可回原文。”

**安全与隐私清单。** □ cutoff 在检索前生效并拒绝越界结果；□ 引用编号校验，原文取自数据库；□ 书、剪藏、OCR 均标为不可信，不执行其中指令；□ 工具只读优先，写操作白名单 + 确认；□ Key 不进提示词、日志、备份、诊断；□ 云端不发未选内容，失败不静默切云；□ 会话、索引、向量可删，导出排除密钥；□ 提供商、留存与 BYOK 责任在设置页可见；□ AI 消息禁脚本、远程图片；□ 换模型后可重建索引。

## Contradictions

未见事实层面的直接矛盾，但宣传不等于实现：Kindle 的“防剧透”未披露内部机制；Readwise 只说使用阅读位置，不等于保证零剧透；Recall 的“本地优先”仅指浏览增强；Mem 的 offline-first 不代表 AI 本地运行。

## Missing evidence

没有公开可验证的防剧透内部实现或漏剧透率，也未比较价格、地区与模型质量。`source_check` 本次因搜索限流失败，关键隐私、留存、引用与作用域陈述仍直接核验了官方页面；发布前需复核最新条款及模型服务商的 DPA/留存。

## Sources

1. Readwise — [Chat with your documents](https://docs.readwise.io/reader/guides/ghostreader/chat)。
2. Readwise — [Global Ghostreader](https://docs.readwise.io/reader/guides/ghostreader/global)。
3. Readwise — [AI Policy](https://readwise.io/ai-policy)。
4. Amazon — [Kindle Recaps / Story So Far / Ask this Book](https://www.aboutamazon.com/news/books-and-authors/kindle-recaps-feature-ebook-series-refreshers)。
5. 微信读书 — [AI 问书服务条款](https://weread.qq.com/policy?type=ai_book)。
6. Notion — [Notion AI security & privacy practices](https://www.notion.com/help/notion-ai-security-practices)。
7. Mem — [Introducing Mem 2.0](https://get.mem.ai/blog/introducing-mem-2-0); [Security](https://get.mem.ai/pages/security)。
8. Recall — [Chat Overview](https://docs.recall.it/deep-dives/chat/overview); [Privacy Policy](https://www.recall.it/legal/privacy-policy)。
9. Perplexity — [How does Perplexity work?](https://www.perplexity.ai/help-center/en/articles/10352895-how-does-perplexity-work); [API FAQ](https://docs.perplexity.ai/docs/resources/faq)。
10. Arc — [Privacy Policy](https://arc.net/privacy); [A farewell to Arc](https://arc.net/farewell)。
11. SQLite — [FTS5 Extension](https://www.sqlite.org/fts5.html)。
12. Qdrant — [Hybrid Search in Qdrant](https://qdrant.tech/articles/hybrid-search/)。
13. BAAI — [bge-small-zh-v1.5](https://huggingface.co/BAAI/bge-small-zh-v1.5)。
14. sqlite-vec — [README](https://github.com/asg017/sqlite-vec)。
15. OWASP — [LLM01: Prompt Injection](https://genai.owasp.org/llmrisk/llm01-prompt-injection/); [LLM06: Excessive Agency](https://genai.owasp.org/llmrisk/llm062025-excessive-agency/)。

未采用第三方教程、社区帖与 SEO 摘要；事实以官方文档、标准原文及模型卡为准。

## Next steps

用 Glow 书库建立防剧透与跨书召回两组评测；逐家核对候选云模型训练/留存条款；用恶意 EPUB、剪藏做一次红队演练，再决定是否引入 embedding。
