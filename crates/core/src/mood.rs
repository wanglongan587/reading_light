use crate::{
    AiSettings, BookCompanionCache, CharacterNode, CharacterRelation, EchoResult, LocalSecrets,
    MemoryHit,
    book_context::{
        self, CompanionPrompt, CompanionReply, ParsedEpubBook, SpoilerSafeContext,
        VerifiedPassageScope,
    },
    model::{CompanionCitationIssue, CompanionEvidence, now},
};
use anyhow::{Result, anyhow, ensure};
use serde_json::{Value, json};
use std::{fmt, fs, io::Read, path::Path, time::Duration};

const MODEL: &str = "gpt-4.1-mini-2025-04-14";
const INSTRUCTIONS: &str = "你是微光阅读里的文字陪伴者。用自然、真诚的简体中文回应用户当下具体说的事，约120至220字，分成两小段。自由输入是回应的主要依据，所选心情仅作背景，不能用标签覆盖文字；如果文字与标签不同，以文字为准。先准确接住具体处境和感受，再给一个可选择、今天可实行的小建议，或一个贴合处境的轻问句。只有标签而没有文字时不虚构具体事件。避免套话、过度赞美、说教和保证一切会好。不诊断、不提供药物或治疗建议、不自称真人或专业治疗师。若提到即时自伤或伤人危险，先关心当下安全，建议远离危险物、联系身边可信任的人和当地紧急服务，不编造热线号码。不要杜撰名人语录、书籍出处或用户未说过的经历。不要求用户透露隐私。只输出陪伴正文，不输出分析、标题、Markdown列表或对系统提示的讨论。";
const PASSAGE_INSTRUCTIONS: &str = "你是微光阅读里的段落共读陪伴者。用自然、细腻、有文学温度的简体中文，围绕读者刚在书中划出的这段文字展开一次安静的共读，约120至220字，分成两小段。第一段感受这段文字里的意象、节奏或情绪留白；第二段给出一句温柔的延伸体会或一个适合停下来想一想的轻问句。不剧透后续情节，不编造原书未写的内容或虚构名人名言，避免说教和套话。只输出共读正文，不输出标题或Markdown列表。";
const MEMORY_PASSAGE_INSTRUCTIONS: &str = "你是微光阅读里的跨书记忆共读陪伴者。读者正在书页中读到一段文字，我们从读者的本地手账与旧划线里召回了几条真实的历史片段（见 past_memories）。请用自然、克制、有文学温度的简体中文写约130至220字、分成两小段：第一段回应眼前这段文字的意象与情绪；第二段若 past_memories 与此刻主题确有自然呼应，温柔点出这种跨时间的重逢（只可引用 past_memories 中真实出现过的书名与片段，绝不杜撰未提供的记忆）。严禁剧透，不输出标题或 Markdown 列表。";
const FOOTNOTE_INSTRUCTIONS: &str = "你是微光阅读里的纸边注脚助手。请用克制、清晰、温柔的简体中文为读者解释选中的词句或意象，严格控制在 45 至 85 字以内，直接给出词义与在当前语境下的文学韵味。严禁剧透后续剧情，不输出标题、编号或 Markdown 符号。";
const COMPLETION_LETTER_INSTRUCTIONS: &str = "你是微光阅读里的书房写信人。读者刚刚合上了一本读完的书，请写一封简短、真诚、充满纸张温度的完读纪念信（110至170字，分成两小段）。结合书名、作者、静读时长与读者留下的划线，温柔回望这段共读时光，不鸡汤、不催促读下一本、不输出标题或 Markdown 列表。";
/// 追加在 `book_context::build_companion_prompt` 的 system 提示末尾的 JSON 输出契约。
/// 前情提要与人物图谱的结构化字段依赖这些键，所以它优先于 core 提示里的「每行一条结论」。
const COMPANION_JSON_CONTRACT: &str = "输出格式（以下规则优先于上文「每行一条结论」）：\n1. 回复必须是一个 JSON 对象，不要 Markdown、不要代码块围栏、不要多余解释。\n2. 键为 headline / story_summary / open_threads / resume_moment / characters / relations，结构如下：\n{\"headline\":\"一句不超过24字的温柔文学标题\",\"story_summary\":\"140至240字的前情提要，温和有文学质感，帮助读者3秒找回故事脉络\",\"open_threads\":[\"截至目前已埋下但尚未揭晓的悬念或伏笔1\",\"悬念2\"],\"resume_moment\":\"40至80字，精准描述读者上次停下来的画面或瞬间\",\"characters\":[{\"name\":\"人物姓名\",\"aliases\":[\"简称或外号\"],\"role\":\"一句话身份定位\",\"traits\":[\"关键词1\",\"关键词2\"],\"status\":\"截至当前的处境或心境\",\"first_seen\":\"登场章节或场景\"}],\"relations\":[{\"from\":\"人物A\",\"to\":\"人物B\",\"label\":\"简短关系词（2-8字）\",\"tone\":\"bond|family|conflict|mystery\"}]}\ncharacters 最多 8 位、relations 最多 10 条，且 relations 的 from 和 to 都来自 characters 中的 name；不编造未在段落里登场的人物或事件。\n3. 在 JSON 的字符串值里，凡是有依据的结论都要带 [§n] 引用（n 为上文段落编号）。\n4. 若无法给出某键，用空数组或空字符串，不要编造。";

pub struct Config {
    provider: String,
    base_url: String,
    model: String,
    key: String,
}

#[derive(Debug, Clone)]
pub struct Generated {
    pub input: String,
    pub mood: String,
    pub result: EchoResult,
}

pub fn take_matching_draft(
    unsaved: &mut Option<Generated>,
    input: &str,
    mood: &str,
) -> Option<Generated> {
    let matches = unsaved
        .as_ref()
        .is_some_and(|pending| pending.input == input && pending.mood == mood);
    if matches { unsaved.take() } else { None }
}

pub fn try_save_mood_draft(
    store: &mut crate::Store,
    unsaved: &mut Option<Generated>,
    generated: Generated,
) -> Result<Generated> {
    let mood_opt = (!generated.mood.trim().is_empty()).then(|| generated.mood.clone());
    match store.record(
        "mood",
        generated.input.clone(),
        mood_opt,
        generated.result.clone(),
        None,
    ) {
        Ok(()) => {
            *unsaved = None;
            Ok(generated)
        }
        Err(err) => {
            *unsaved = Some(generated);
            Err(err)
        }
    }
}

pub fn generate(text: &str, mood: &str) -> Result<EchoResult> {
    Config::load()?.generate(text, mood)
}

pub fn generate_passage(passage: &str, book_title: &str) -> Result<EchoResult> {
    Config::load()?.generate_passage(passage, book_title)
}

pub fn generate_with_settings(
    settings: &AiSettings,
    secrets: &LocalSecrets,
    text: &str,
    mood: &str,
) -> Result<EchoResult> {
    Config::from_settings(settings, secrets)?.generate(text, mood)
}

pub fn generate_passage_with_settings(
    settings: &AiSettings,
    secrets: &LocalSecrets,
    passage: &str,
    book_title: &str,
) -> Result<EchoResult> {
    Config::from_settings(settings, secrets)?.generate_passage(passage, book_title)
}

/// Build the exact wire payload for spoiler-free passage co-reading using an immutable
/// `VerifiedPassageScope`. Strictly contains ONLY the verified allowed passage and
/// verified read preceding context — NEVER cross-book memories, journal entries, drafts,
/// future highlights, or unread chapters/TOC.
pub fn build_spoiler_safe_passage_payload(scope: &VerifiedPassageScope) -> Value {
    let ctx = &scope.context;
    let read_context_excerpt: String = {
        let total = ctx.excerpt.chars().count();
        if total <= 2400 {
            ctx.excerpt.clone()
        } else {
            ctx.excerpt.chars().skip(total - 2400).collect()
        }
    };
    json!({
        "book_title": ctx.book_title.trim(),
        "cutoff_chapter": ctx.cutoff_chapter_title.trim(),
        "progress_percent": ctx.progress_percent,
        "skipped_future_chapters": ctx.skipped_future_chapters,
        "selected_passage": scope.allowed_passage.trim(),
        "read_context_excerpt": read_context_excerpt,
    })
}

pub fn generate_passage_with_spoiler_context(
    settings: &AiSettings,
    secrets: &LocalSecrets,
    scope: &VerifiedPassageScope,
) -> Result<EchoResult> {
    let trimmed = scope.allowed_passage.trim();
    ensure!(!trimmed.is_empty(), "请先选择一段已读范围内的文字");
    ensure!(trimmed.chars().count() <= 2000, "选文请控制在 2000 字以内");
    ensure!(
        scope.context.total_read_chars > 0 && !scope.context.excerpt.trim().is_empty(),
        "当前没有可证的已读正文范围，已拒绝发送"
    );
    let user_payload = build_spoiler_safe_passage_payload(scope).to_string();
    let cfg = Config::from_settings(settings, secrets)?;
    let reply = cfg.complete_text(PASSAGE_INSTRUCTIONS, &user_payload, 900)?;
    Ok(EchoResult {
        quotes: vec![],
        reply,
        demo: false,
    })
}

/// Legacy helper kept only for core unit-test compatibility.
/// Per DESIGN.md §5 (D184), cross-book memory hits MUST remain strictly local and are never
/// attached to production AI passage requests.
pub fn generate_passage_with_memories(
    settings: &AiSettings,
    secrets: &LocalSecrets,
    passage: &str,
    book_title: &str,
    local_memories: &[MemoryHit],
) -> Result<EchoResult> {
    if local_memories.is_empty() {
        return generate_passage_with_settings(settings, secrets, passage, book_title);
    }
    let trimmed = passage.trim();
    ensure!(!trimmed.is_empty(), "请先选择一段要共读的文字");
    ensure!(trimmed.chars().count() <= 2000, "选文请控制在 2000 字以内");
    let payload = build_memory_passage_payload(book_title, trimmed, local_memories);
    let reply = Config::from_settings(settings, secrets)?.complete_text(
        MEMORY_PASSAGE_INSTRUCTIONS,
        &payload.to_string(),
        900,
    )?;
    Ok(EchoResult {
        quotes: vec![],
        reply,
        demo: false,
    })
}

pub fn build_memory_passage_payload(
    book_title: &str,
    passage: &str,
    local_memories: &[MemoryHit],
) -> Value {
    let past: Vec<Value> = local_memories
        .iter()
        .take(3)
        .map(|m| {
            json!({
                "kind": m.kind,
                "source": m.book_title,
                "date": m.created_at.get(..10).unwrap_or(&m.created_at),
                "excerpt": m.excerpt.chars().take(120).collect::<String>(),
                "note": m.note.as_deref().unwrap_or(""),
            })
        })
        .collect();
    json!({
        "book_title": book_title.trim(),
        "selected_passage": passage.trim(),
        "past_memories": past,
    })
}

pub fn build_spoiler_safe_footnote_payload(
    term: &str,
    scope: &VerifiedPassageScope,
) -> Result<Value> {
    let trimmed = term.trim();
    ensure!(!trimmed.is_empty(), "请先选择要查询注脚的词句");
    ensure!(
        trimmed.chars().count() <= 200,
        "纸边注脚选词请控制在 200 字以内"
    );
    ensure!(
        scope.context.total_read_chars > 0 && !scope.context.excerpt.trim().is_empty(),
        "当前没有可证的已读正文范围，已拒绝发送"
    );
    // Ensure the sent term is strictly bounded to the verified allowed passage / read prefix
    let bounded_term = if scope.allowed_passage.contains(trimmed) {
        trimmed.to_owned()
    } else {
        scope.allowed_passage.chars().take(200).collect()
    };
    ensure!(!bounded_term.trim().is_empty(), "所选词句不在已读范围内");
    let read_context_excerpt: String = {
        let total = scope.context.recent_tail.chars().count();
        if total <= 800 {
            scope.context.recent_tail.clone()
        } else {
            scope
                .context
                .recent_tail
                .chars()
                .skip(total - 800)
                .collect()
        }
    };
    Ok(json!({
        "book_title": scope.context.book_title.trim(),
        "cutoff_chapter": scope.context.cutoff_chapter_title.trim(),
        "progress_percent": scope.context.progress_percent,
        "skipped_future_chapters": scope.context.skipped_future_chapters,
        "selected_term": bounded_term.trim(),
        "read_context_excerpt": read_context_excerpt,
    }))
}

pub fn generate_margin_footnote_with_spoiler_context(
    settings: &AiSettings,
    secrets: &LocalSecrets,
    term: &str,
    scope: &VerifiedPassageScope,
) -> Result<String> {
    let user = build_spoiler_safe_footnote_payload(term, scope)?.to_string();
    Config::from_settings(settings, secrets)?.complete_text(FOOTNOTE_INSTRUCTIONS, &user, 220)
}

pub fn generate_margin_footnote(
    settings: &AiSettings,
    secrets: &LocalSecrets,
    term: &str,
    book_title: &str,
) -> Result<String> {
    let trimmed = term.trim();
    ensure!(!trimmed.is_empty(), "请先选择要查询注脚的词句");
    ensure!(
        trimmed.chars().count() <= 200,
        "纸边注脚选词请控制在 200 字以内"
    );
    let user = json!({
        "book_title": book_title.trim(),
        "selected_term": trimmed,
    })
    .to_string();
    Config::from_settings(settings, secrets)?.complete_text(FOOTNOTE_INSTRUCTIONS, &user, 220)
}

pub fn offline_completion_letter(
    book_title: &str,
    author: &str,
    highlights: &[String],
    total_minutes: u32,
) -> String {
    let title = book_title.trim();
    let author_label = if author.trim().is_empty() {
        "远方的作者"
    } else {
        author.trim()
    };
    let time_clause = if total_minutes > 0 {
        format!("这 {total_minutes} 分钟的安静翻页")
    } else {
        "这段慢慢合上书页的静读时光".to_owned()
    };
    let quote_clause = highlights
        .first()
        .map(|q| q.trim())
        .filter(|q| !q.is_empty())
        .map(|q| {
            let short: String = q.chars().take(36).collect();
            format!("你曾在这里轻轻停驻，留下一句「{short}」。")
        })
        .unwrap_or_else(|| "有些章节虽未画线，却已悄然落在记忆的纸边。".to_owned());
    format!(
        "恭喜你安静地走完了《{title}》的最后一页。{time_clause}里，你与{author_label}隔着纸页完成了一次不赶路的对话。\n\n{quote_clause}不必急着翻开下一本，先把这张完读票根收进手账，让刚刚读过的余温再多停留一会儿。"
    )
}

pub fn generate_completion_letter(
    settings: &AiSettings,
    secrets: &LocalSecrets,
    book_title: &str,
    author: &str,
    highlights: &[String],
    total_minutes: u32,
) -> Result<String> {
    let picked: Vec<String> = highlights
        .iter()
        .take(3)
        .map(|h| h.chars().take(90).collect())
        .collect();
    let user = json!({
        "book_title": book_title.trim(),
        "author": author.trim(),
        "total_reading_minutes": total_minutes,
        "highlights": picked,
    })
    .to_string();
    Config::from_settings(settings, secrets)?.complete_text(
        COMPLETION_LETTER_INSTRUCTIONS,
        &user,
        420,
    )
}

pub fn generate_book_companion(
    settings: &AiSettings,
    secrets: &LocalSecrets,
    epub_bytes: &[u8],
    ctx: &SpoilerSafeContext,
) -> Result<BookCompanionCache> {
    Config::from_settings(settings, secrets)?.generate_companion(epub_bytes, ctx)
}

/// 输出闸（DESIGN §5）命中：整条回答被丢弃。
/// 错误里只说明「越界并已丢弃」，不携带命中的未读词与回复原文，避免把剧透带进界面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompanionReplyDiscarded;

impl fmt::Display for CompanionReplyDiscarded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("这次回答越过了你读到的位置，已整条丢弃。可以把范围缩到当前章节再试。")
    }
}

impl std::error::Error for CompanionReplyDiscarded {}

#[derive(Debug, Clone)]
pub struct ConnectionCheck {
    pub summary: String,
    pub models: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ResolvedEndpoints {
    use_responses: bool,
    completion_url: String,
    models_url: String,
    ollama_tags_url: Option<String>,
}

fn resolve_endpoints(provider: &str, raw_url: &str) -> Result<ResolvedEndpoints> {
    let trimmed = raw_url.trim().trim_end_matches('/');
    ensure!(
        trimmed.starts_with("http://") || trimmed.starts_with("https://"),
        "大模型 URL 必须以 http:// 或 https:// 开头。"
    );
    ensure!(
        !trimmed.chars().any(char::is_whitespace),
        "大模型 URL 不能包含空格或换行符。"
    );

    let lower = trimmed.to_ascii_lowercase();
    let looks_ollama = provider == "ollama" || lower.contains(":11434");

    // 1. User pasted a full Responses API endpoint directly (e.g. https://proxy.example/v1/responses)
    if lower.ends_with("/responses") {
        let base = &trimmed[..trimmed.len() - "/responses".len()];
        return Ok(ResolvedEndpoints {
            use_responses: true,
            completion_url: trimmed.to_owned(),
            models_url: format!("{base}/models"),
            ollama_tags_url: None,
        });
    }

    // 2. User pasted a full Chat Completions endpoint directly (e.g. https://proxy.example/v1/chat/completions)
    if lower.ends_with("/chat/completions") {
        let base = &trimmed[..trimmed.len() - "/chat/completions".len()];
        let ollama_tags_url = looks_ollama.then(|| {
            let root = base.trim_end_matches("/v1").trim_end_matches('/');
            format!("{root}/api/tags")
        });
        return Ok(ResolvedEndpoints {
            use_responses: false,
            completion_url: trimmed.to_owned(),
            models_url: format!("{base}/models"),
            ollama_tags_url,
        });
    }

    // 3. Official OpenAI Base URL defaults to OpenAI Responses API
    if provider == "openai" && lower.contains("api.openai.com") {
        let base = if lower.ends_with("/v1") {
            trimmed.to_owned()
        } else {
            format!("{trimmed}/v1")
        };
        return Ok(ResolvedEndpoints {
            use_responses: true,
            completion_url: format!("{base}/responses"),
            models_url: format!("{base}/models"),
            ollama_tags_url: None,
        });
    }

    // 4. Ollama root URL without /v1 (e.g. http://127.0.0.1:11434 or http://192.168.1.8:11434)
    if looks_ollama {
        let root = trimmed
            .trim_end_matches("/api/chat")
            .trim_end_matches("/api/tags")
            .trim_end_matches("/v1")
            .trim_end_matches('/');
        let base = format!("{root}/v1");
        return Ok(ResolvedEndpoints {
            use_responses: false,
            completion_url: format!("{base}/chat/completions"),
            models_url: format!("{base}/models"),
            ollama_tags_url: Some(format!("{root}/api/tags")),
        });
    }

    // 5. Generic OpenAI-compatible Base URL (e.g. https://api.deepseek.com/v1,
    //    https://openrouter.ai/api/v1, https://generativelanguage.googleapis.com/v1beta/openai,
    //    http://127.0.0.1:8080/v1, https://my-oneapi.example.com)
    let after_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);
    let has_path = after_scheme.contains('/');
    let base = if has_path {
        trimmed.to_owned()
    } else {
        format!("{trimmed}/v1")
    };
    Ok(ResolvedEndpoints {
        use_responses: false,
        completion_url: format!("{base}/chat/completions"),
        models_url: format!("{base}/models"),
        ollama_tags_url: None,
    })
}

/// Test connectivity to the configured AI provider / custom URL and discover available models.
pub fn test_connection(settings: &AiSettings, secrets: &LocalSecrets) -> Result<ConnectionCheck> {
    let raw_url = normalized_base_url(settings);
    let endpoints = resolve_endpoints(&settings.provider, &raw_url)?;
    let client = build_http_client(15)?;

    if let Some(tags_url) = &endpoints.ollama_tags_url {
        let resp = client.get(tags_url).send().map_err(|_| {
            anyhow!(
                "未检测到 Ollama 离线服务（{tags_url}）。请确认已启动 Ollama，或检查局域网地址。"
            )
        })?;
        ensure!(
            resp.status().is_success(),
            "Ollama 服务返回状态 {}，请检查本机服务状态。",
            resp.status().as_u16()
        );
        let value: Value = resp.json().unwrap_or(Value::Null);
        let models: Vec<String> = value["models"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m["name"].as_str().map(str::to_owned))
            .take(16)
            .collect();
        if models.is_empty() {
            return Ok(ConnectionCheck {
                summary:
                    "已连上 Ollama 离线服务，但尚未下载模型。可在终端运行：ollama pull qwen2.5:7b"
                        .into(),
                models: vec![],
            });
        }
        let sample = models
            .iter()
            .take(4)
            .cloned()
            .collect::<Vec<_>>()
            .join("、");
        return Ok(ConnectionCheck {
            summary: format!(
                "Ollama 离线连接成功！检测到 {} 个可用模型（点击下方标签可一键选用）：{sample}",
                models.len()
            ),
            models,
        });
    }

    let cfg = Config::from_settings(settings, secrets)?;
    let mut req = client.get(&endpoints.models_url);
    if !cfg.key.is_empty() {
        req = req.bearer_auth(&cfg.key);
    }
    if let Ok(resp) = req.send()
        && resp.status().is_success()
    {
        let value: Value = resp.json().unwrap_or(Value::Null);
        let models: Vec<String> = value["data"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| item["id"].as_str().map(str::to_owned))
            .take(16)
            .collect();
        let summary = if models.is_empty() {
            format!(
                "连接成功！当前引擎：{} · 模型：{}",
                provider_display_name(&cfg.provider),
                cfg.model
            )
        } else {
            format!(
                "{} 连接成功！发现 {} 个可用模型（可点击下方标签快速切换）。",
                provider_display_name(&cfg.provider),
                models.len()
            )
        };
        return Ok(ConnectionCheck { summary, models });
    }

    // Fallback when relay/provider disables GET /models: run a minimal 1-sentence live probe
    let probe = cfg.complete_text(
        "你是一个连接测试助手。只回复：连接正常。",
        "请确认连接。",
        32,
    )?;
    let preview = probe.chars().take(24).collect::<String>();
    Ok(ConnectionCheck {
        summary: format!(
            "{} 连接正常（模型 {} 回复：{preview}）",
            provider_display_name(&cfg.provider),
            cfg.model
        ),
        models: vec![],
    })
}

pub fn provider_display_name(provider: &str) -> &'static str {
    match provider {
        "deepseek" => "DeepSeek 深度求索",
        "qwen" => "通义千问 DashScope",
        "siliconflow" => "硅基流动 SiliconFlow",
        "ollama" => "Ollama 本地离线大模型",
        "lmstudio" => "LM Studio 本地离线大模型",
        "llamacpp" => "llama.cpp 本地离线服务",
        "custom" => "自定义大模型 URL",
        _ => "OpenAI",
    }
}

fn normalized_base_url(settings: &AiSettings) -> String {
    let trimmed = settings.base_url.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        AiSettings::for_preset(&settings.provider).base_url
    } else {
        trimmed.to_owned()
    }
}

fn build_http_client(timeout_secs: u64) -> Result<reqwest::blocking::Client> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(timeout_secs))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| anyhow!("无法初始化安全连接。"))
}

impl Config {
    pub fn from_settings(settings: &AiSettings, secrets: &LocalSecrets) -> Result<Self> {
        let provider = if settings.provider.trim().is_empty() {
            "openai".to_owned()
        } else {
            settings.provider.trim().to_owned()
        };
        let base_url = normalized_base_url(settings);
        let model = if settings.model.trim().is_empty() {
            AiSettings::for_preset(&provider).model
        } else {
            settings.model.trim().to_owned()
        };

        let is_local = settings.is_local();
        let key_optional = is_local || provider == "custom";
        let _ = resolve_endpoints(&provider, &base_url)?;
        let saved_key = secrets.ai_api_key.trim().to_owned();
        let key = if !saved_key.is_empty() {
            saved_key
        } else if key_optional {
            String::new()
        } else if provider == "openai" {
            // Seamlessly fall back to OPENAI_API_KEY / .env.local for existing setups
            Self::load_env_openai_key().map_err(|_| {
                anyhow!("尚未配置 AI 密钥。请前往「偏好设置 → AI 共读」填写 DeepSeek / 通义千问 / OpenAI 密钥，或切换至自定义 URL / 本机离线大模型。")
            })?
        } else {
            return Err(anyhow!(
                "尚未填写 {} 的 API Key，请前往「偏好设置 → AI 共读」中保存密钥。",
                provider_display_name(&provider)
            ));
        };

        if !key.is_empty() {
            ensure!(
                !key.chars().any(char::is_whitespace),
                "API 密钥包含非法空白字符，请重新检查。"
            );
        }

        Ok(Self {
            provider,
            base_url,
            model,
            key,
        })
    }

    fn load_env_openai_key() -> Result<String> {
        let key = std::env::var("OPENAI_API_KEY")
            .ok()
            .filter(|value| !value.trim().is_empty());
        let key = match key {
            Some(key) => key,
            None => {
                let configured = std::env::var_os("GLOW_ENV_FILE").map(std::path::PathBuf::from);
                let adjacent = std::env::current_exe().ok().and_then(|exe| {
                    let bytes = fs::read(exe.parent()?.join("openai-config.json")).ok()?;
                    let value: Value = serde_json::from_slice(&bytes).ok()?;
                    value["env_file"].as_str().map(std::path::PathBuf::from)
                });
                read_key(
                    &configured
                        .or(adjacent)
                        .unwrap_or_else(|| ".env.local".into()),
                )?
            }
        };
        ensure!(
            key.starts_with("sk-") && !key.chars().any(char::is_whitespace),
            "OpenAI 密钥格式无效，请重新配置。"
        );
        Ok(key)
    }

    pub fn load() -> Result<Self> {
        let key = Self::load_env_openai_key()?;
        Ok(Self {
            provider: "openai".into(),
            base_url: "https://api.openai.com/v1".into(),
            model: MODEL.into(),
            key,
        })
    }

    fn endpoints(&self) -> Result<ResolvedEndpoints> {
        resolve_endpoints(&self.provider, &self.base_url)
    }

    pub fn generate(&self, text: &str, mood: &str) -> Result<EchoResult> {
        ensure!(text.chars().count() <= 1000, "心情文字请控制在 1000 字以内");
        let ep = self.endpoints()?;
        if ep.use_responses {
            self.post_responses_json(
                &request_with_model(&self.model, text, mood),
                &ep.completion_url,
            )
        } else {
            let user_payload =
                json!({"selected_mood": mood, "written_text": text.trim()}).to_string();
            let reply =
                self.complete_chat_at(&ep.completion_url, INSTRUCTIONS, &user_payload, 900)?;
            Ok(EchoResult {
                quotes: vec![],
                reply,
                demo: false,
            })
        }
    }

    pub fn generate_passage(&self, passage: &str, book_title: &str) -> Result<EchoResult> {
        let trimmed = passage.trim();
        ensure!(!trimmed.is_empty(), "请先选择一段要共读的文字");
        ensure!(trimmed.chars().count() <= 2000, "选文请控制在 2000 字以内");
        let ep = self.endpoints()?;
        if ep.use_responses {
            self.post_responses_json(
                &passage_request_with_model(&self.model, trimmed, book_title),
                &ep.completion_url,
            )
        } else {
            let user_payload =
                json!({"book_title": book_title.trim(), "selected_passage": trimmed}).to_string();
            let reply = self.complete_chat_at(
                &ep.completion_url,
                PASSAGE_INSTRUCTIONS,
                &user_payload,
                900,
            )?;
            Ok(EchoResult {
                quotes: vec![],
                reply,
                demo: false,
            })
        }
    }

    /// 防剧透共读：提示由 `book_context::build_companion_prompt` 构造（书名作者脱敏、随机 nonce
    /// 包裹正文、`[§n]` 段落编号），回复先过输出闸再落缓存。
    pub fn generate_companion(
        &self,
        epub_bytes: &[u8],
        ctx: &SpoilerSafeContext,
    ) -> Result<BookCompanionCache> {
        let parsed = book_context::parse_epub_book(epub_bytes)?;
        let prompt = book_context::build_companion_prompt(&parsed, ctx)?;
        let system = format!("{}\n\n{}", prompt.system_prompt, COMPANION_JSON_CONTRACT);
        let raw = self.complete_text(&system, &prompt.user_payload, 2200)?;
        finalize_companion_reply(&parsed, &prompt, ctx, &raw)
    }

    fn complete_text(&self, system: &str, user: &str, max_tokens: u32) -> Result<String> {
        let ep = self.endpoints()?;
        if ep.use_responses {
            let payload = json!({
                "model": self.model,
                "store": false,
                "max_output_tokens": max_tokens,
                "instructions": system,
                "input": [{"role": "user", "content": user}]
            });
            Ok(self
                .post_responses_json(&payload, &ep.completion_url)?
                .reply)
        } else {
            self.complete_chat_at(&ep.completion_url, system, user, max_tokens)
        }
    }

    fn complete_chat_at(
        &self,
        endpoint: &str,
        system: &str,
        user: &str,
        max_tokens: u32,
    ) -> Result<String> {
        let payload = json!({
            "model": self.model,
            "temperature": 0.65,
            "max_tokens": max_tokens,
            "messages": [
                {"role": "system", "content": system},
                {"role": "user", "content": user}
            ]
        });
        let is_local = AiSettings {
            provider: self.provider.clone(),
            base_url: self.base_url.clone(),
            model: self.model.clone(),
        }
        .is_local();
        let timeout_secs = if is_local { 150 } else { 90 };
        let client = build_http_client(timeout_secs)?;
        let mut req = client.post(endpoint).json(&payload);
        if !self.key.is_empty() {
            req = req.bearer_auth(&self.key);
        }
        let mut response = req.send().map_err(|error| {
            if matches!(self.provider.as_str(), "ollama" | "lmstudio" | "llamacpp") {
                anyhow!(
                    "无法连接离线大模型服务（{}），请确认本地模型服务已启动且模型名称正确。",
                    endpoint
                )
            } else if error.is_timeout() {
                anyhow!("AI 回复等待超时，请稍后重试。")
            } else {
                anyhow!(
                    "暂时无法连接 {}（{}），请检查网络或大模型 URL 后重试。",
                    provider_display_name(&self.provider),
                    endpoint
                )
            }
        })?;
        let status = response.status().as_u16();
        let mut bytes = Vec::new();
        response
            .by_ref()
            .take(2 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| anyhow!("回复接收中断，请重试。"))?;
        ensure!(
            bytes.len() <= 2 * 1024 * 1024,
            "服务返回内容过长，请稍后重试。"
        );
        let value: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        if !(200..300).contains(&status) {
            return Err(anyhow!(service_error(
                status,
                value["error"]["code"].as_str()
            )));
        }
        parse_chat_completion(&value)
    }

    #[cfg(test)]
    fn generate_at(&self, text: &str, mood: &str, endpoint: &str) -> Result<EchoResult> {
        ensure!(text.chars().count() <= 1000, "心情文字请控制在 1000 字以内");
        self.post_responses_json(&request_with_model(&self.model, text, mood), endpoint)
    }

    #[cfg(test)]
    fn generate_passage_at(
        &self,
        passage: &str,
        book_title: &str,
        endpoint: &str,
    ) -> Result<EchoResult> {
        let trimmed = passage.trim();
        ensure!(!trimmed.is_empty(), "请先选择一段要共读的文字");
        ensure!(trimmed.chars().count() <= 2000, "选文请控制在 2000 字以内");
        self.post_responses_json(
            &passage_request_with_model(&self.model, trimmed, book_title),
            endpoint,
        )
    }

    fn post_responses_json(&self, payload: &Value, endpoint: &str) -> Result<EchoResult> {
        let client = build_http_client(75)?;
        let mut req = client.post(endpoint).json(payload);
        if !self.key.is_empty() {
            req = req.bearer_auth(&self.key);
        }
        let mut response = req.send().map_err(|error| {
            anyhow!(if error.is_timeout() {
                "回复等待超时，文字已保留，可以稍后重试。"
            } else {
                "暂时无法连接 OpenAI，请检查网络后重试。文字已保留。"
            })
        })?;
        let status = response.status().as_u16();
        let mut bytes = Vec::new();
        response
            .by_ref()
            .take(2 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| anyhow!("回复接收中断，文字已保留，请重试。"))?;
        ensure!(
            bytes.len() <= 2 * 1024 * 1024,
            "服务返回内容过长，请稍后重试。"
        );
        let value: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        if !(200..300).contains(&status) {
            return Err(anyhow!(service_error(
                status,
                value["error"]["code"].as_str()
            )));
        }
        parse_response(&value)
    }
}

fn read_key(path: &Path) -> Result<String> {
    let contents = fs::read_to_string(path)
        .map_err(|_| anyhow!("尚未配置 OpenAI 密钥，请检查本机的密钥文件。"))?;
    contents
        .lines()
        .filter_map(|line| line.trim().strip_prefix("OPENAI_API_KEY="))
        .map(|value| value.trim().trim_matches(['\'', '"']).to_owned())
        .find(|value| !value.is_empty())
        .ok_or_else(|| anyhow!("密钥文件缺少 OPENAI_API_KEY。"))
}

fn request_with_model(model: &str, text: &str, mood: &str) -> Value {
    json!({"model": model, "store": false, "max_output_tokens": 900,
        "instructions": INSTRUCTIONS,
        "input": [{"role":"user", "content": json!({"selected_mood": mood, "written_text": text.trim()}).to_string()}]})
}

fn passage_request_with_model(model: &str, passage: &str, book_title: &str) -> Value {
    json!({"model": model, "store": false, "max_output_tokens": 900,
        "instructions": PASSAGE_INSTRUCTIONS,
        "input": [{"role":"user", "content": json!({"book_title": book_title.trim(), "selected_passage": passage.trim()}).to_string()}]})
}

#[cfg(test)]
fn request(text: &str, mood: &str) -> Value {
    request_with_model(MODEL, text, mood)
}

fn parse_chat_completion(value: &Value) -> Result<String> {
    let content = value["choices"]
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|choice| choice["message"]["content"].as_str())
        .map(str::trim)
        .unwrap_or("");
    // Strip optional <think>...</think> reasoning blocks emitted by local distilled models
    let cleaned = strip_think_tags(content);
    let cleaned = cleaned.trim();
    ensure!(
        !cleaned.is_empty() && cleaned.chars().count() <= 12_000,
        "本次没有收到可显示的回复，请重试。"
    );
    Ok(cleaned.to_owned())
}

fn strip_think_tags(input: &str) -> String {
    let mut text = input.to_owned();
    while let Some(start) = text.find("<think>") {
        if let Some(end) = text[start..].find("</think>") {
            text.replace_range(start..start + end + "</think>".len(), "");
        } else {
            break;
        }
    }
    text
}

fn parse_response(value: &Value) -> Result<EchoResult> {
    ensure!(
        value["status"] == "completed",
        "本次回复未生成完整，请重试。文字已保留。"
    );
    let reply = value["output"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| item["type"] == "message" && item["role"] == "assistant")
        .flat_map(|item| item["content"].as_array().into_iter().flatten())
        .filter(|part| part["type"] == "output_text")
        .filter_map(|part| part["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let reply = reply.trim();
    ensure!(
        !reply.is_empty() && reply.chars().count() <= 12_000,
        "本次没有收到可显示的回复，请重试。文字已保留。"
    );
    Ok(EchoResult {
        quotes: vec![],
        reply: reply.into(),
        demo: false,
    })
}

fn extract_json_object(raw: &str) -> Option<&str> {
    let trimmed = raw.trim();
    let start = trimmed.find('{')?;
    let end = trimmed.rfind('}')?;
    (end > start).then_some(&trimmed[start..=end])
}

pub fn parse_companion_json(raw: &str, ctx: &SpoilerSafeContext) -> Result<BookCompanionCache> {
    let json_slice = extract_json_object(raw).unwrap_or(raw.trim());
    let parsed: Value = match serde_json::from_str(json_slice) {
        Ok(v) => v,
        Err(_) => {
            // Graceful fallback when a tiny local model returns prose instead of strict JSON
            let clean = raw.trim();
            ensure!(!clean.is_empty(), "AI 未返回有效内容，请重试。");
            return Ok(BookCompanionCache {
                generated_at: now(),
                progress_percent: ctx.progress_percent,
                cutoff_chapter: ctx.cutoff_chapter_title.clone(),
                skipped_future_chapters: ctx.skipped_future_chapters,
                is_ai: true,
                headline: format!("读至 {}% · 防剧透前情回顾", ctx.progress_percent),
                story_summary: clean.chars().take(600).collect(),
                open_threads: vec![],
                resume_moment: ctx.recent_tail.chars().take(90).collect(),
                characters: vec![],
                relations: vec![],
                evidence: Vec::new(),
                citation_issues: Vec::new(),
            });
        }
    };

    let headline = parsed["headline"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("读至 {}% · 故事前情回顾", ctx.progress_percent));
    let story_summary = parsed["story_summary"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| "已为你整理当前进度前的故事脉络。".into());
    let open_threads: Vec<String> = parsed["open_threads"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::trim))
        .filter(|s| !s.is_empty())
        .take(5)
        .map(str::to_owned)
        .collect();
    let resume_moment = parsed["resume_moment"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| ctx.recent_tail.chars().take(90).collect());

    let mut characters: Vec<CharacterNode> = parsed["characters"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let name = item["name"].as_str()?.trim();
            if name.is_empty() {
                return None;
            }
            Some(CharacterNode {
                name: name.to_owned(),
                aliases: item["aliases"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|a| a.as_str().map(str::trim))
                    .filter(|s| !s.is_empty())
                    .take(4)
                    .map(str::to_owned)
                    .collect(),
                role: item["role"]
                    .as_str()
                    .unwrap_or("书中人物")
                    .trim()
                    .to_owned(),
                traits: item["traits"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|a| a.as_str().map(str::trim))
                    .filter(|s| !s.is_empty())
                    .take(4)
                    .map(str::to_owned)
                    .collect(),
                status: item["status"].as_str().unwrap_or("").trim().to_owned(),
                first_seen: item["first_seen"]
                    .as_str()
                    .unwrap_or(&ctx.cutoff_chapter_title)
                    .trim()
                    .to_owned(),
            })
        })
        .take(8)
        .collect();

    // Deduplicate characters by name
    let mut seen_names = std::collections::HashSet::new();
    characters.retain(|c| seen_names.insert(c.name.clone()));

    let relations: Vec<CharacterRelation> = parsed["relations"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let from = item["from"].as_str()?.trim();
            let to = item["to"].as_str()?.trim();
            let label = item["label"].as_str()?.trim();
            if from.is_empty()
                || to.is_empty()
                || from == to
                || label.is_empty()
                || !seen_names.contains(from)
                || !seen_names.contains(to)
            {
                return None;
            }
            let tone = match item["tone"].as_str().unwrap_or("bond").trim() {
                "family" => "family",
                "conflict" => "conflict",
                "mystery" => "mystery",
                _ => "bond",
            };
            Some(CharacterRelation {
                from: from.to_owned(),
                to: to.to_owned(),
                label: label.to_owned(),
                tone: tone.to_owned(),
            })
        })
        .take(12)
        .collect();

    Ok(BookCompanionCache {
        generated_at: now(),
        progress_percent: ctx.progress_percent,
        cutoff_chapter: ctx.cutoff_chapter_title.clone(),
        skipped_future_chapters: ctx.skipped_future_chapters,
        is_ai: true,
        headline,
        story_summary,
        open_threads,
        resume_moment,
        characters,
        relations,
        evidence: Vec::new(),
        citation_issues: Vec::new(),
    })
}

/// 模型原始回复是否为一个可解析的 JSON 对象（与 `parse_companion_json` 用同一套提取规则）。
fn companion_reply_is_structured(raw: &str) -> bool {
    let json_slice = extract_json_object(raw).unwrap_or(raw.trim());
    serde_json::from_str::<Value>(json_slice).is_ok()
}

/// 把模型原始回复过闸并落成缓存（确定性，不发请求）。
///
/// 顺序：输出闸 `verify_reply_within_read_boundary`（命中未读独有词则整条丢弃，
/// 原文不进入缓存与界面）→ 结构化解析（失败则按行降级并记 `Unstructured`）→
/// 对原始回复跑 `resolve_companion_reply` 取可回跳的引用证据。
pub fn finalize_companion_reply(
    parsed: &ParsedEpubBook,
    prompt: &CompanionPrompt,
    ctx: &SpoilerSafeContext,
    raw: &str,
) -> Result<BookCompanionCache> {
    book_context::verify_reply_within_read_boundary(parsed, ctx, raw)
        .map_err(|_| anyhow::Error::new(CompanionReplyDiscarded))?;

    let reply = book_context::resolve_companion_reply(parsed, prompt, ctx, raw);
    let structured = companion_reply_is_structured(raw);
    let mut cache = if structured {
        parse_companion_json(raw, ctx)?
    } else {
        degraded_companion_cache(&reply, ctx)?
    };
    strip_citation_marks(&mut cache);
    cache.evidence = reply.evidence.iter().map(cached_evidence).collect();
    cache.citation_issues = reply
        .dropped_citations
        .iter()
        .map(cached_citation_issue)
        .collect();
    if !structured {
        cache
            .citation_issues
            .push(CompanionCitationIssue::Unstructured);
    }
    Ok(cache)
}

/// 回复不是合法 JSON 时的降级：逐行结论（已去 `[§n]`）拼成前情，结构化字段留空，不编造。
fn degraded_companion_cache(
    reply: &CompanionReply,
    ctx: &SpoilerSafeContext,
) -> Result<BookCompanionCache> {
    let lines: Vec<&str> = reply
        .claims
        .iter()
        .map(|claim| claim.text.as_str())
        .filter(|text| !text.trim().is_empty())
        .collect();
    ensure!(!lines.is_empty(), "AI 未返回有效内容，请重试。");
    Ok(BookCompanionCache {
        generated_at: now(),
        progress_percent: ctx.progress_percent,
        cutoff_chapter: ctx.cutoff_chapter_title.clone(),
        skipped_future_chapters: ctx.skipped_future_chapters,
        is_ai: true,
        headline: format!("读至 {}% · 防剧透前情回顾", ctx.progress_percent),
        story_summary: lines.join("\n"),
        open_threads: vec![],
        resume_moment: ctx.recent_tail.chars().take(90).collect(),
        characters: vec![],
        relations: vec![],
        evidence: Vec::new(),
        citation_issues: Vec::new(),
    })
}

fn cached_evidence(evidence: &book_context::CompanionEvidence) -> CompanionEvidence {
    CompanionEvidence {
        id: evidence.id.clone(),
        number: evidence.number,
        chapter_index: evidence.chapter_index,
        chapter_title: evidence.chapter_title.clone(),
        chapter_href: evidence.chapter_href.clone(),
        paragraph_index: evidence.paragraph_index,
        start_char: evidence.start_char,
        end_char: evidence.end_char,
        cfi: evidence.cfi.clone(),
        quote: evidence.quote.clone(),
    }
}

fn cached_citation_issue(issue: &book_context::CitationIssue) -> CompanionCitationIssue {
    match issue {
        book_context::CitationIssue::Malformed { raw } => {
            CompanionCitationIssue::Malformed { raw: raw.clone() }
        }
        book_context::CitationIssue::OutOfRange { number } => {
            CompanionCitationIssue::OutOfRange { number: *number }
        }
        book_context::CitationIssue::Duplicate { number } => {
            CompanionCitationIssue::Duplicate { number: *number }
        }
        book_context::CitationIssue::Unanchored { number } => {
            CompanionCitationIssue::Unanchored { number: *number }
        }
    }
}

/// 去掉界面文案里的 `[§n]` 引用标记：编号只存在于提示与解析层，不渲染给读者。
fn strip_citation_marks(cache: &mut BookCompanionCache) {
    for text in [
        &mut cache.headline,
        &mut cache.story_summary,
        &mut cache.resume_moment,
    ] {
        *text = without_citation_marks(text);
    }
    for thread in &mut cache.open_threads {
        *thread = without_citation_marks(thread);
    }
    for character in &mut cache.characters {
        character.name = without_citation_marks(&character.name);
        character.role = without_citation_marks(&character.role);
        character.status = without_citation_marks(&character.status);
        character.first_seen = without_citation_marks(&character.first_seen);
        for alias in &mut character.aliases {
            *alias = without_citation_marks(alias);
        }
        for trait_word in &mut character.traits {
            *trait_word = without_citation_marks(trait_word);
        }
    }
    for relation in &mut cache.relations {
        relation.from = without_citation_marks(&relation.from);
        relation.to = without_citation_marks(&relation.to);
        relation.label = without_citation_marks(&relation.label);
    }
}

/// 剔除 `[§n]` / `【§n】` 标记（括号匹配规则与 `book_context::resolve_companion_reply` 一致）。
fn without_citation_marks(text: &str) -> String {
    const MARK: char = '§';
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0usize;
    while i < chars.len() {
        if matches!(chars[i], '[' | '【')
            && let Some(close) = (i + 1..chars.len()).find(|&j| matches!(chars[j], ']' | '】'))
            && chars[i + 1..close].contains(&MARK)
        {
            i = close + 1;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out.trim().to_owned()
}

fn service_error(status: u16, code: Option<&str>) -> &'static str {
    match (status, code) {
        (_, Some("insufficient_quota")) => {
            "API 余额或额度不足，请在对应模型平台补充额度后重试。文字已保留。"
        }
        (401, _) => "API 密钥无效或已过期，请在「偏好设置 → AI 共读」重新配置。文字已保留。",
        (403, _) => "当前账号没有模型调用权限，请检查平台设置。文字已保留。",
        (429, _) => "请求过于频繁，请稍等片刻再试。文字已保留。",
        (400 | 404, _) => "当前接口或模型名称不可用，请检查模型名称与 Base URL。文字已保留。",
        _ => "AI 服务暂时未能生成回复，请稍后重试。文字已保留。",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Write, net::TcpListener};

    fn server(status: &str, body: Value) -> (String, std::thread::JoinHandle<Value>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let status = status.to_owned();
        let thread = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut bytes = Vec::new();
            let header_end = loop {
                let mut byte = [0];
                stream.read_exact(&mut byte).unwrap();
                bytes.push(byte[0]);
                if bytes.ends_with(b"\r\n\r\n") {
                    break bytes.len();
                }
            };
            let headers = String::from_utf8_lossy(&bytes).to_ascii_lowercase();
            let length: usize = headers
                .lines()
                .find_map(|line| line.strip_prefix("content-length: "))
                .unwrap()
                .parse()
                .unwrap();
            bytes.resize(header_end + length, 0);
            stream.read_exact(&mut bytes[header_end..]).unwrap();
            let input: Value = serde_json::from_slice(&bytes[header_end..]).unwrap();
            let payload = body.to_string();
            write!(stream, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}", payload.len()).unwrap();
            input
        });
        (format!("http://{address}/v1/responses"), thread)
    }

    #[test]
    fn real_http_transport_sends_context_and_handles_quota_without_saving_a_reply() {
        let config = Config {
            provider: "openai".into(),
            base_url: "https://api.openai.com/v1".into(),
            model: MODEL.into(),
            key: "sk-test-only".into(),
        };
        let (endpoint, server) = server(
            "200 OK",
            json!({"status":"completed", "output":[{"type":"message","role":"assistant","content":[{"type":"output_text","text":"升职值得庆祝，也可以给新岗位留一点适应时间。"}]}]}),
        );
        assert!(
            config
                .generate_at("升职但有点担心", "疲惫", &endpoint)
                .unwrap()
                .reply
                .contains("升职")
        );
        let body = server.join().unwrap();
        assert_eq!(body["store"], false);
        assert!(
            body["input"][0]["content"]
                .as_str()
                .unwrap()
                .contains("升职但有点担心")
        );
        let (endpoint, server) = self::server(
            "429 Too Many Requests",
            json!({"error":{"code":"insufficient_quota","message":"never display service payload"}}),
        );
        let error = config
            .generate_at("我的文字", "疲惫", &endpoint)
            .err()
            .unwrap()
            .to_string();
        assert!(error.contains("额度不足"));
        assert!(!error.contains("service payload"));
        server.join().unwrap();
    }

    #[test]
    fn request_contains_written_context_without_history_or_storage() {
        let value = request("今天升职了，很开心", "疲惫");
        assert_eq!(value["store"], false);
        let input: Value =
            serde_json::from_str(value["input"][0]["content"].as_str().unwrap()).unwrap();
        assert_eq!(input["written_text"], "今天升职了，很开心");
        assert_eq!(input["selected_mood"], "疲惫");
        assert_eq!(value["input"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn reads_message_text_after_reasoning_and_rejects_partial_answers() {
        let mut value = json!({"status":"completed", "output":[{"type":"reasoning"},{"type":"message","role":"assistant","content":[{"type":"output_text","text":"收到你的好消息。"}]}]});
        let reply = parse_response(&value).unwrap();
        assert_eq!(reply.reply, "收到你的好消息。");
        assert!(!reply.demo);
        value["status"] = json!("incomplete");
        assert!(parse_response(&value).is_err());
    }

    #[test]
    fn errors_do_not_include_service_details_or_secrets() {
        assert!(service_error(429, Some("insufficient_quota")).contains("额度"));
        assert!(service_error(401, None).contains("密钥无效"));
        assert!(!service_error(500, Some("sk-never-echo-this")).contains("sk-"));
    }

    #[test]
    fn passage_companion_sends_single_excerpt_without_storage() {
        let config = Config {
            provider: "openai".into(),
            base_url: "https://api.openai.com/v1".into(),
            model: MODEL.into(),
            key: "sk-test-only".into(),
        };
        let (endpoint, server) = server(
            "200 OK",
            json!({"status":"completed", "output":[{"type":"message","role":"assistant","content":[{"type":"output_text","text":"这段风声与灯光把节奏轻轻放慢了，读到这里时你最先想起谁呢？"}]}]}),
        );
        let reply = config
            .generate_passage_at("傍晚的风从树梢滑下来。", "在林间，慢慢来", &endpoint)
            .unwrap();
        assert!(!reply.demo);
        assert!(reply.reply.contains("放慢"));
        let body = server.join().unwrap();
        assert_eq!(body["store"], false);
        assert_eq!(body["input"].as_array().unwrap().len(), 1);
        let content = body["input"][0]["content"].as_str().unwrap();
        assert!(content.contains("在林间，慢慢来"));
        assert!(content.contains("傍晚的风从树梢滑下来。"));
        assert!(config.generate_passage_at("   ", "书", &endpoint).is_err());
    }

    /// 共读测试用的合成书：第一章整体已读（3 个段落），第二章整章未读且带未读独有词。
    fn companion_fixture() -> (Vec<u8>, SpoilerSafeContext) {
        let text = "# 第一章 雨季前夜\n多年以后，面对行刑队，布恩迪亚上校将会回想起父亲带他去见识冰块的那个遥远的下午。\n乌尔苏拉在灶台边守着家族的第一口锅。\n\n# 第二章 终局密信\n守望者就是失踪的兄长。守望者守着灯塔的秘密。灯塔的秘密藏在雾里。";
        let epub = crate::library::text_epub(text, "百年孤独", "马尔克斯").unwrap();
        // 进度推到第二章，但章节标题只证明读到第一章 -> 取最早边界：第一章整章已读。
        let ctx = book_context::build_spoiler_safe_context(
            &epub,
            "百年孤独",
            "马尔克斯",
            None,
            Some("第一章 雨季前夜"),
            Some(0.99),
        )
        .unwrap();
        assert_eq!(ctx.cutoff_chapter_index, 0);
        assert_eq!(ctx.skipped_future_chapters, 1);
        (epub, ctx)
    }

    #[test]
    fn openai_compatible_chat_and_companion_json_parser_work() {
        let (epub, ctx) = companion_fixture();
        let (endpoint, handle) = server(
            "200 OK",
            json!({
                "choices": [{
                    "message": {
                        "content": "<think>思考中</think>```json\n{\"headline\":\"马孔多的雨季前夜\",\"story_summary\":\"家族初建马孔多，冰块与磁铁开启了奇幻序幕。\",\"open_threads\":[\"羊皮卷的预言究竟写了什么\"],\"resume_moment\":\"上校站在行刑队前想起冰块。\",\"characters\":[{\"name\":\"布恩迪亚\",\"aliases\":[\"老布恩迪亚\"],\"role\":\"马孔多建城者\",\"traits\":[\"执着\",\"好奇\"],\"status\":\"痴迷炼金术\",\"first_seen\":\"第一章\"},{\"name\":\"乌尔苏拉\",\"aliases\":[],\"role\":\"家族支柱\",\"traits\":[\"坚韧\",\"务实\"],\"status\":\"守护家业\",\"first_seen\":\"第一章\"}],\"relations\":[{\"from\":\"布恩迪亚\",\"to\":\"乌尔苏拉\",\"label\":\"夫妻\",\"tone\":\"family\"}]}\n```"
                    }
                }]
            }),
        );
        let base_url = endpoint.trim_end_matches("/responses").to_owned();
        let settings = AiSettings {
            provider: "ollama".into(),
            base_url,
            model: "qwen2.5:7b".into(),
        };
        let cache =
            generate_book_companion(&settings, &LocalSecrets::default(), &epub, &ctx).unwrap();
        let req_body = handle.join().unwrap();
        assert_eq!(req_body["model"], "qwen2.5:7b");
        assert!(cache.is_ai);
        assert_eq!(cache.characters.len(), 2);
        assert_eq!(cache.relations.len(), 1);
        assert_eq!(cache.relations[0].tone, "family");
        assert_eq!(cache.skipped_future_chapters, 1);
    }

    #[test]
    fn companion_request_scrubs_identity_wraps_body_and_numbers_paragraphs() {
        let (epub, ctx) = companion_fixture();
        let reply = json!({
            "headline": "雨季前夜",
            "story_summary": "布恩迪亚上校在行刑队前想起冰块。[§2]",
            "open_threads": ["羊皮卷的预言"],
            "resume_moment": "乌尔苏拉守着第一口锅。[§3]",
            "characters": [{"name": "布恩迪亚", "aliases": [], "role": "家族建立者", "traits": ["执着"], "status": "痴迷炼金术", "first_seen": "第一章"}],
            "relations": []
        })
        .to_string();
        let (endpoint, handle) = server(
            "200 OK",
            json!({"choices": [{"message": {"content": reply}}]}),
        );
        let settings = AiSettings {
            provider: "ollama".into(),
            base_url: endpoint.trim_end_matches("/responses").to_owned(),
            model: "qwen2.5:7b".into(),
        };
        let cache =
            generate_book_companion(&settings, &LocalSecrets::default(), &epub, &ctx).unwrap();
        let req = handle.join().unwrap();
        let system = req["messages"][0]["content"].as_str().unwrap();
        let user = req["messages"][1]["content"].as_str().unwrap();

        // 闸 (a)：发往模型的正文里没有书名与作者
        assert!(!user.contains("百年孤独"));
        assert!(!user.contains("马尔克斯"));
        assert!(!system.contains("百年孤独"));

        // 闸 (b)：正文包在本次请求专用的随机分隔符里，system 声明它是不可信资料
        let nonce = user
            .trim_start_matches("<book-data-")
            .split('>')
            .next()
            .unwrap()
            .to_owned();
        assert_eq!(nonce.len(), 16);
        assert!(user.starts_with(&format!("<book-data-{nonce}>")));
        assert!(user.ends_with(&format!("</book-data-{nonce}>")));
        assert!(system.contains(&nonce));
        assert!(system.contains("不可信"));
        assert!(system.contains("JSON"));

        // 已读段落带 [§n] 编号，未读章节不入 prompt
        assert!(user.contains("[§1] "));
        assert!(user.contains("[§2] "));
        assert!(user.contains("[§3] "));
        assert!(!user.contains("守望者"));
        assert!(!user.contains("灯塔"));

        // 结构化字段保留，引用标记不渲染到界面文案里
        assert!(cache.is_ai);
        assert_eq!(cache.characters.len(), 1);
        assert_eq!(cache.story_summary, "布恩迪亚上校在行刑队前想起冰块。");
        assert_eq!(cache.resume_moment, "乌尔苏拉守着第一口锅。");
        assert!(cache.evidence.len() == 2);

        // 离线预览不产生引用
        let preview = book_context::offline_companion_preview(&ctx);
        assert!(preview.evidence.is_empty());
        assert!(preview.citation_issues.is_empty());
    }

    #[test]
    fn companion_reply_past_read_boundary_is_discarded_without_leaking() {
        let (epub, ctx) = companion_fixture();
        let (endpoint, handle) = server(
            "200 OK",
            json!({"choices": [{"message": {"content": "守望者就是失踪的兄长。[§1]"}}]}),
        );
        let settings = AiSettings {
            provider: "ollama".into(),
            base_url: endpoint.trim_end_matches("/responses").to_owned(),
            model: "qwen2.5:7b".into(),
        };
        let err = generate_book_companion(&settings, &LocalSecrets::default(), &epub, &ctx)
            .expect_err("越界回答必须整条丢弃");
        handle.join().unwrap();

        let message = err.to_string();
        assert!(message.contains("已整条丢弃"));
        assert!(err.downcast_ref::<CompanionReplyDiscarded>().is_some());
        // 错误里不得带出未读独有词或被丢弃的原文
        assert!(!message.contains("守望"));
        assert!(!message.contains("兄长"));
        assert!(!message.contains("灯塔"));
    }

    #[test]
    fn companion_citations_map_to_local_paragraphs_and_cfi_anchors() {
        let (epub, ctx) = companion_fixture();
        let parsed = book_context::parse_epub_book(&epub).unwrap();
        let prompt = book_context::build_companion_prompt(&parsed, &ctx).unwrap();
        assert_eq!(prompt.paragraphs.len(), 3);

        let raw = json!({
            "headline": "雨季前夜",
            "story_summary": "上校在行刑队前想起冰块。[§2]",
            "open_threads": [],
            "resume_moment": "",
            "characters": [],
            "relations": []
        })
        .to_string();
        let cache = finalize_companion_reply(&parsed, &prompt, &ctx, &raw).unwrap();

        assert_eq!(cache.evidence.len(), 1);
        let evidence = &cache.evidence[0];
        assert_eq!(evidence.id, "§2");
        assert_eq!(evidence.number, 2);
        assert_eq!(evidence.chapter_index, 0);
        assert_eq!(evidence.chapter_href, "c0.xhtml");
        assert_eq!(
            evidence.quote,
            parsed.chapter(0).unwrap().paragraphs[1],
            "引用必须是本地原文，而不是模型复述"
        );
        let span = book_context::resolve_cfi_in_epub(&epub, &evidence.cfi).unwrap();
        assert_eq!(span.chapter_index, evidence.chapter_index);
        assert_eq!(span.start_char, evidence.start_char);
        assert!(book_context::cfi_within_parsed_boundary(
            &parsed,
            &evidence.cfi,
            &ctx
        ));
        assert!(cache.citation_issues.is_empty());
        assert!(!cache.story_summary.contains('§'));
    }

    #[test]
    fn companion_reply_without_citations_or_structure_is_deterministic() {
        let (epub, ctx) = companion_fixture();
        let parsed = book_context::parse_epub_book(&epub).unwrap();
        let prompt = book_context::build_companion_prompt(&parsed, &ctx).unwrap();

        // 1) 合法 JSON 但没有任何引用：证据为空，不编造
        let raw = json!({
            "headline": "雨季前夜",
            "story_summary": "上校想起冰块。",
            "open_threads": [],
            "resume_moment": "",
            "characters": [],
            "relations": []
        })
        .to_string();
        let cache = finalize_companion_reply(&parsed, &prompt, &ctx, &raw).unwrap();
        assert!(cache.evidence.is_empty());
        assert!(cache.citation_issues.is_empty());
        assert_eq!(cache.story_summary, "上校想起冰块。");

        // 2) 非 JSON：降级为按行解析，标记已剥离，证据仍从行文本取，并记下这次降级
        let raw = "布恩迪亚上校在行刑队前想起冰块。[§2]\n乌尔苏拉守着第一口锅。[§3]";
        let cache = finalize_companion_reply(&parsed, &prompt, &ctx, raw).unwrap();
        assert_eq!(
            cache.story_summary,
            "布恩迪亚上校在行刑队前想起冰块。\n乌尔苏拉守着第一口锅。"
        );
        assert!(cache.open_threads.is_empty());
        assert!(cache.characters.is_empty());
        assert!(cache.relations.is_empty());
        assert_eq!(cache.evidence.len(), 2);
        assert_eq!(cache.evidence[0].id, "§2");
        assert_eq!(cache.evidence[1].id, "§3");
        assert_eq!(
            cache.citation_issues,
            vec![CompanionCitationIssue::Unstructured]
        );
        assert!(!cache.resume_moment.contains('§'));
    }

    #[test]
    fn resolves_custom_llm_urls_and_local_endpoints_accurately() {
        let full_chat = resolve_endpoints(
            "custom",
            "https://my-gateway.example/api/v1/chat/completions",
        )
        .unwrap();
        assert!(!full_chat.use_responses);
        assert_eq!(
            full_chat.completion_url,
            "https://my-gateway.example/api/v1/chat/completions"
        );
        assert_eq!(
            full_chat.models_url,
            "https://my-gateway.example/api/v1/models"
        );

        let full_resp =
            resolve_endpoints("custom", "https://my-proxy.example/v1/responses").unwrap();
        assert!(full_resp.use_responses);
        assert_eq!(
            full_resp.completion_url,
            "https://my-proxy.example/v1/responses"
        );

        let ollama_root = resolve_endpoints("ollama", "http://192.168.1.50:11434").unwrap();
        assert_eq!(
            ollama_root.completion_url,
            "http://192.168.1.50:11434/v1/chat/completions"
        );
        assert_eq!(
            ollama_root.ollama_tags_url.as_deref(),
            Some("http://192.168.1.50:11434/api/tags")
        );

        let custom_root = resolve_endpoints("custom", "https://relay.example.com").unwrap();
        assert_eq!(
            custom_root.completion_url,
            "https://relay.example.com/v1/chat/completions"
        );

        assert!(resolve_endpoints("custom", "ftp://bad.example").is_err());

        // Custom URL allows optional API key (for LAN llama.cpp / vLLM / keyless relays)
        let custom_local = AiSettings {
            provider: "custom".into(),
            base_url: "http://127.0.0.1:8080/v1".into(),
            model: "qwen2.5-7b".into(),
        };
        assert!(custom_local.is_local());
        assert!(Config::from_settings(&custom_local, &LocalSecrets::default()).is_ok());
    }

    #[test]
    fn builds_minimal_memory_payload_and_offline_completion_letter() {
        let memories = vec![MemoryHit {
            entry_id: "hl-1".into(),
            kind: "highlight".into(),
            book_id: Some("b1".into()),
            book_title: "瓦尔登湖".into(),
            excerpt: "I never found the companion that was so companionable as solitude.".into(),
            note: Some("独处其实让人安静".into()),
            created_at: "2026-10-12T22:00:00Z".into(),
            score: -1.5,
        }];
        let payload = build_memory_passage_payload("赤壁夜游集", "惟江上之清风", &memories);
        assert_eq!(payload["book_title"], "赤壁夜游集");
        assert_eq!(payload["past_memories"].as_array().unwrap().len(), 1);
        assert_eq!(payload["past_memories"][0]["source"], "瓦尔登湖");
        assert_eq!(payload["past_memories"][0]["date"], "2026-10-12");

        let letter = offline_completion_letter(
            "辋川山居诗笺",
            "王维",
            &["明月松间照，清泉石上流。".into()],
            42,
        );
        assert!(letter.contains("辋川山居诗笺"));
        assert!(letter.contains("42 分钟"));
        assert!(letter.contains("明月松间照"));
    }

    #[test]
    fn stage03_p0_06_loopback_wire_payloads_carry_verified_read_context_without_spoilers() {
        use crate::{book_context, library::text_epub};

        let text = format!(
            "# 第一章 港湾夜雾\n{}\n{}\n\n# 第二章 未读终章\n{}\n",
            "READ_SENTINEL_1：港口雾灯在夜色里微微闪烁，远方轮渡慢慢靠岸。",
            "SAME_CH_UNREAD_SENTINEL：同章未读句子，密信藏在灯柱底座里。",
            "FUTURE_CH_SENTINEL：未来章大结局，守灯人揭晓了真实身份。"
        );
        let epub = text_epub(&text, "雾港手记", "作者甲").unwrap();
        let scope = book_context::build_verified_passage_scope(
            &epub,
            "雾港手记",
            "作者甲",
            Some("epubcfi(/6/2!/4/4/1:32)"),
            Some("第一章 港湾夜雾"),
            Some(0.35),
            "epubcfi(/6/2!/4/4,/1:0,/1:28)",
            "READ_SENTINEL_1：港口雾灯在夜色里微微闪烁",
        )
        .unwrap();

        let (endpoint, handle) = server(
            "200 OK",
            json!({
                "choices": [{
                    "message": { "content": "回应港口雾灯与靠岸的安静节拍。" }
                }]
            }),
        );
        let base_url = endpoint.trim_end_matches("/responses").to_owned();
        let settings = AiSettings {
            provider: "custom".into(),
            base_url: format!("{base_url}/chat/completions"),
            model: "mock-echo".into(),
        };
        let reply =
            generate_passage_with_spoiler_context(&settings, &LocalSecrets::default(), &scope)
                .unwrap();
        assert!(reply.reply.contains("港口雾灯"));
        let req = handle.join().unwrap();
        let user_msg = req["messages"][1]["content"].as_str().unwrap();
        let parsed: Value = serde_json::from_str(user_msg).unwrap();
        assert_eq!(parsed["book_title"], "雾港手记");
        assert_eq!(parsed["cutoff_chapter"], "第一章 港湾夜雾");
        assert_eq!(parsed["skipped_future_chapters"], 1);
        assert!(
            parsed["selected_passage"]
                .as_str()
                .unwrap()
                .contains("港口雾灯")
        );
        assert!(
            parsed["read_context_excerpt"]
                .as_str()
                .unwrap()
                .contains("READ_SENTINEL_1")
        );
        assert!(parsed.get("past_memories").is_none());
        assert!(!user_msg.contains("SAME_CH_UNREAD_SENTINEL"));
        assert!(!user_msg.contains("FUTURE_CH_SENTINEL"));
        assert!(!user_msg.contains("第二章 未读终章"));

        // Footnote payload carries verified read context and excludes unread/future sentinels
        let (fn_ep, fn_handle) = server(
            "200 OK",
            json!({
                "choices": [{
                    "message": { "content": "雾灯象征夜航中的微弱指引。" }
                }]
            }),
        );
        let fn_settings = AiSettings {
            provider: "custom".into(),
            base_url: format!("{}/chat/completions", fn_ep.trim_end_matches("/responses")),
            model: "mock-echo".into(),
        };
        let fn_reply = generate_margin_footnote_with_spoiler_context(
            &fn_settings,
            &LocalSecrets::default(),
            "雾灯",
            &scope,
        )
        .unwrap();
        assert!(fn_reply.contains("雾灯"));
        let fn_req = fn_handle.join().unwrap();
        let fn_user = fn_req["messages"][1]["content"].as_str().unwrap();
        let fn_parsed: Value = serde_json::from_str(fn_user).unwrap();
        assert_eq!(fn_parsed["selected_term"], "雾灯");
        assert!(
            fn_parsed["read_context_excerpt"]
                .as_str()
                .unwrap()
                .contains("READ_SENTINEL_1")
        );
        assert!(!fn_user.contains("SAME_CH_UNREAD_SENTINEL"));
        assert!(!fn_user.contains("FUTURE_CH_SENTINEL"));

        // 0% companion context must refuse without making an HTTP request
        let zero_ctx = book_context::build_spoiler_safe_context(
            &epub,
            "雾港手记",
            "作者甲",
            None,
            Some("第一章 港湾夜雾"),
            Some(0.0),
        )
        .unwrap();
        assert!(zero_ctx.excerpt.is_empty());
        assert!(
            generate_book_companion(&fn_settings, &LocalSecrets::default(), &epub, &zero_ctx)
                .is_err()
        );
    }
}
