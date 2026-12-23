use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Location {
    pub book_id: String,
    pub cfi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Book {
    pub id: String,
    pub title: String,
    pub author: String,
    pub format: String,
    pub imported_at: String,
    pub cover: Option<String>,
    pub location: Option<Location>,
    pub bookmarks: Vec<Bookmark>,
    #[serde(default)]
    pub highlights: Vec<Highlight>,
    #[serde(default)]
    pub progress: Option<f32>,
    #[serde(default)]
    pub chapter: Option<String>,
    #[serde(default)]
    pub encoding: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub companion: Option<BookCompanionCache>,
    /// Optional explicit shelf status: "want" | "reading" | "finished" | "paused"
    #[serde(default)]
    pub shelf_status: Option<String>,
    /// User-defined booklist tags (e.g. "睡前必读", "心流散文")
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub finished_at: Option<String>,
    #[serde(default)]
    pub finish_letter: Option<String>,
    #[serde(default)]
    pub completion_ticket_no: Option<u32>,
    #[serde(default)]
    pub total_reading_minutes: u32,
    /// 来源 provenance（在线书源）；旧数据无此字段时为 `None`，行为零变化。
    #[serde(default)]
    pub source: Option<BookSource>,
}

/// 书卡上的来源记录（brief §2.5）。不升 `CURRENT_STATE_VERSION`：旧 JSON 无 `source` 可读。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct BookSource {
    /// "online" | "opds" | "local" 等。
    pub kind: String,
    pub name: String,
    pub host: String,
    pub fetched_at: String,
    /// 下载地址的 SHA-256（不保存真实 URL）。
    pub url_hash: String,
    pub license: Option<String>,
    /// 未核验的来源默认不进 E2EE 同步与备份。
    #[serde(default)]
    pub verified: bool,
}

pub fn valid_shelf_status(value: &str) -> bool {
    matches!(value, "want" | "reading" | "finished" | "paused")
}

impl Book {
    pub fn effective_status(&self) -> &'static str {
        match self.shelf_status.as_deref() {
            Some("want") => "want",
            Some("reading") => "reading",
            Some("finished") => "finished",
            Some("paused") => "paused",
            _ => {
                if self.finished_at.is_some() || self.progress.unwrap_or(0.0) >= 0.99 {
                    "finished"
                } else if self.progress.unwrap_or(0.0) > 0.0 || self.location.is_some() {
                    "reading"
                } else {
                    "want"
                }
            }
        }
    }

    pub fn status_label(status: &str) -> &'static str {
        match status {
            "reading" => "在读",
            "finished" => "已完读",
            "paused" => "搁置",
            _ => "想读",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default)]
pub struct OpdsFeedConfig {
    pub id: String,
    pub name: String,
    pub url: String,
    /// 用户已确认该书源的使用条款（未确认的书源不会保存）。
    pub acknowledged: bool,
    /// 该书源把 EPUB 放在**另一台主机**（CDN / 下载服务器）时，用户额外登记的下载主机。
    ///
    /// 只有在这里登记过的主机才会进入 `user-opds` provider 的 `allowed_hosts`；
    /// 未登记的下载主机会被 `resolve_download` 的主机白名单拒绝。
    /// 旧 JSON 无此字段时为空（行为零变化，不升 `CURRENT_STATE_VERSION`）。
    #[serde(default)]
    pub extra_download_hosts: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default)]
pub struct RssFeedConfig {
    pub id: String,
    pub name: String,
    pub url: String,
    pub added_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct CharacterNode {
    pub name: String,
    pub aliases: Vec<String>,
    pub role: String,
    pub traits: Vec<String>,
    pub status: String,
    pub first_seen: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CharacterRelation {
    pub from: String,
    pub to: String,
    pub label: String,
    /// One of: "bond" | "family" | "conflict" | "mystery"
    pub tone: String,
}

impl Default for CharacterRelation {
    fn default() -> Self {
        Self {
            from: String::new(),
            to: String::new(),
            label: String::new(),
            tone: "bond".into(),
        }
    }
}

/// 一条可点击回原文的共读引用（持久化形态，来源见 `book_context::CompanionEvidence`）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default)]
pub struct CompanionEvidence {
    /// 引用编号，形如 `§3`。
    pub id: String,
    pub number: usize,
    pub chapter_index: usize,
    pub chapter_title: String,
    pub chapter_href: String,
    pub paragraph_index: usize,
    pub start_char: usize,
    pub end_char: usize,
    /// 指向段落起点的 CFI 锚点（已对本书 OPF / DOM 校验通过）。
    pub cfi: String,
    /// 取自本地原文的段落文本，绝不使用模型复述。
    pub quote: String,
}

/// 被丢弃的引用及降级记录（与 `book_context::CitationIssue` 一一对应）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CompanionCitationIssue {
    /// 标记里没有可解析的编号。
    Malformed { raw: String },
    /// 编号不在本次发送的段落范围内。
    OutOfRange { number: usize },
    /// 同一条结论里重复出现的编号（保留首次出现）。
    Duplicate { number: usize },
    /// 段落无法生成或校验通过 CFI 锚点。
    Unanchored { number: usize },
    /// 模型回复不是合法 JSON，已降级为按行解析。
    Unstructured,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct BookCompanionCache {
    pub generated_at: String,
    pub progress_percent: u8,
    pub cutoff_chapter: String,
    pub skipped_future_chapters: usize,
    pub is_ai: bool,
    pub headline: String,
    pub story_summary: String,
    pub open_threads: Vec<String>,
    pub resume_moment: String,
    pub characters: Vec<CharacterNode>,
    pub relations: Vec<CharacterRelation>,
    /// 本次回答可回跳的引用（章节名 + 原文摘录 + CFI）；离线预览恒为空。
    #[serde(default)]
    pub evidence: Vec<CompanionEvidence>,
    /// 被丢弃的引用与降级记录；为空表示每条引用都映射成功。
    #[serde(default)]
    pub citation_issues: Vec<CompanionCitationIssue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AiSettings {
    /// "openai" | "deepseek" | "qwen" | "siliconflow" | "ollama" | "lmstudio" | "llamacpp" | "custom"
    pub provider: String,
    pub base_url: String,
    pub model: String,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            provider: "openai".into(),
            base_url: "https://api.openai.com/v1".into(),
            model: "gpt-4.1-mini-2025-04-14".into(),
        }
    }
}

impl AiSettings {
    pub fn for_preset(provider: &str) -> Self {
        match provider {
            "deepseek" => Self {
                provider: "deepseek".into(),
                base_url: "https://api.deepseek.com/v1".into(),
                model: "deepseek-chat".into(),
            },
            "qwen" => Self {
                provider: "qwen".into(),
                base_url: "https://dashscope.aliyuncs.com/compatible-mode/v1".into(),
                model: "qwen-plus".into(),
            },
            "siliconflow" => Self {
                provider: "siliconflow".into(),
                base_url: "https://api.siliconflow.cn/v1".into(),
                model: "Qwen/Qwen2.5-7B-Instruct".into(),
            },
            "ollama" => Self {
                provider: "ollama".into(),
                base_url: "http://127.0.0.1:11434/v1".into(),
                model: "qwen2.5:7b".into(),
            },
            "lmstudio" => Self {
                provider: "lmstudio".into(),
                base_url: "http://127.0.0.1:1234/v1".into(),
                model: "local-model".into(),
            },
            "llamacpp" => Self {
                provider: "llamacpp".into(),
                base_url: "http://127.0.0.1:8080/v1".into(),
                model: "local-model".into(),
            },
            "custom" => Self {
                provider: "custom".into(),
                base_url: "https://api.openai.com/v1".into(),
                model: "gpt-4o-mini".into(),
            },
            _ => Self::default(),
        }
    }

    pub fn is_local(&self) -> bool {
        if matches!(self.provider.as_str(), "ollama" | "lmstudio" | "llamacpp") {
            return true;
        }
        let lower = self.base_url.trim().to_ascii_lowercase();
        let host = lower
            .strip_prefix("http://")
            .or_else(|| lower.strip_prefix("https://"))
            .unwrap_or(&lower)
            .split(['/', '?'])
            .next()
            .unwrap_or("");
        let host_no_port = if host.starts_with('[') {
            host.split(']')
                .next()
                .unwrap_or(host)
                .trim_start_matches('[')
        } else {
            host.split(':').next().unwrap_or(host)
        };
        matches!(host_no_port, "localhost" | "127.0.0.1" | "::1" | "0.0.0.0")
            || host_no_port.starts_with("192.168.")
            || host_no_port.starts_with("10.")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct SoundscapeMix {
    pub rain: f32,
    pub fireplace: f32,
    pub breeze: f32,
    pub cosmos: f32,
    pub train: f32,
    pub piano: f32,
    pub recipe: Option<String>,
}

impl Default for SoundscapeMix {
    fn default() -> Self {
        Self {
            rain: 0.72,
            fireplace: 0.0,
            breeze: 0.0,
            cosmos: 0.0,
            train: 0.0,
            piano: 0.0,
            recipe: None,
        }
    }
}

impl SoundscapeMix {
    pub fn clamped(&self) -> Self {
        Self {
            rain: self.rain.clamp(0.0, 1.0),
            fireplace: self.fireplace.clamp(0.0, 1.0),
            breeze: self.breeze.clamp(0.0, 1.0),
            cosmos: self.cosmos.clamp(0.0, 1.0),
            train: self.train.clamp(0.0, 1.0),
            piano: self.piano.clamp(0.0, 1.0),
            recipe: self.recipe.clone(),
        }
    }

    pub fn is_silent(&self) -> bool {
        self.rain < 0.01
            && self.fireplace < 0.01
            && self.breeze < 0.01
            && self.cosmos < 0.01
            && self.train < 0.01
            && self.piano < 0.01
    }

    pub fn active_count(&self) -> usize {
        [
            self.rain,
            self.fireplace,
            self.breeze,
            self.cosmos,
            self.train,
            self.piano,
        ]
        .into_iter()
        .filter(|&v| v >= 0.01)
        .count()
    }

    pub fn from_single(preset: &str) -> Self {
        let mut mix = Self {
            rain: 0.0,
            fireplace: 0.0,
            breeze: 0.0,
            cosmos: 0.0,
            train: 0.0,
            piano: 0.0,
            recipe: None,
        };
        match preset {
            "fireplace" => mix.fireplace = 0.80,
            "breeze" => mix.breeze = 0.80,
            "cosmos" => mix.cosmos = 0.80,
            "train" => mix.train = 0.80,
            "piano" => mix.piano = 0.78,
            _ => mix.rain = 0.80,
        }
        mix
    }

    pub fn from_recipe(id: &str) -> Self {
        match id {
            "rain_hearth" => Self {
                rain: 0.65,
                fireplace: 0.55,
                breeze: 0.0,
                cosmos: 0.0,
                train: 0.0,
                piano: 0.30,
                recipe: Some("rain_hearth".into()),
            },
            "sea_train" => Self {
                rain: 0.0,
                fireplace: 0.0,
                breeze: 0.35,
                cosmos: 0.0,
                train: 0.68,
                piano: 0.42,
                recipe: Some("sea_train".into()),
            },
            "camphor_rain" => Self {
                rain: 0.55,
                fireplace: 0.0,
                breeze: 0.60,
                cosmos: 0.0,
                train: 0.0,
                piano: 0.22,
                recipe: Some("camphor_rain".into()),
            },
            "midnight_study" => Self {
                rain: 0.32,
                fireplace: 0.42,
                breeze: 0.0,
                cosmos: 0.52,
                train: 0.0,
                piano: 0.0,
                recipe: Some("midnight_study".into()),
            },
            "music_box" => Self {
                rain: 0.0,
                fireplace: 0.0,
                breeze: 0.40,
                cosmos: 0.25,
                train: 0.0,
                piano: 0.76,
                recipe: Some("music_box".into()),
            },
            _ => Self::default(),
        }
    }

    pub fn summary_label(&self) -> String {
        let mut names = Vec::new();
        if self.rain >= 0.01 {
            names.push("细雨");
        }
        if self.fireplace >= 0.01 {
            names.push("壁炉");
        }
        if self.breeze >= 0.01 {
            names.push("微风");
        }
        if self.cosmos >= 0.01 {
            names.push("星穹");
        }
        if self.train >= 0.01 {
            names.push("海轨");
        }
        if self.piano >= 0.01 {
            names.push("琴韵");
        }
        if names.is_empty() {
            "静音配方".into()
        } else {
            names.join(" + ")
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TtsSettings {
    /// "auto" | "system" | "openai_compatible"
    pub provider: String,
    /// Optional explicit TTS API base URL (empty reuses `ai.base_url` when configured).
    pub api_base_url: String,
    pub model: String,
    pub voice: String,
    pub rate: f32,
    pub duck_soundscape: bool,
    pub sleep_with_timer: bool,
}

impl Default for TtsSettings {
    fn default() -> Self {
        Self {
            provider: "auto".into(),
            api_base_url: String::new(),
            // 默认模型不再写死 `tts-1`（OpenAI 官方语音模型 2027-01-06 关停）；留空表示由服务端 / provider 决定。
            model: String::new(),
            voice: "zh-CN-XiaoxiaoNeural".into(),
            rate: 1.0,
            duck_soundscape: true,
            sleep_with_timer: true,
        }
    }
}

/// 会话来源：本机阅读 / 同步合并 / 外部导入。
pub const SESSION_SOURCES: [&str; 3] = ["local", "sync", "import"];
/// 会话形态：读 / 听 / 静读计时。三者分开计，互不折算。
pub const SESSION_KINDS: [&str; 3] = ["read", "listen", "focus"];

pub fn valid_session_source(value: &str) -> bool {
    SESSION_SOURCES.contains(&value)
}

pub fn valid_session_kind(value: &str) -> bool {
    SESSION_KINDS.contains(&value)
}

fn default_session_source() -> String {
    "local".into()
}

fn default_session_kind() -> String {
    "read".into()
}

/// 阅读会话（R02 #1）：时间之外，记录字数、速度、起止位置与来源。
/// 新增字段全部带默认值，旧 `state.json` / 同步快照 / 旧库行可无损读入。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReadingSession {
    pub id: String,
    #[serde(default)]
    pub book_id: Option<String>,
    /// Local calendar date in `YYYY-MM-DD` format for the anti-anxiety monthly glow calendar.
    pub date: String,
    pub minutes: u32,
    pub recorded_at: String,
    #[serde(default)]
    pub theme_id: Option<String>,
    /// 本次可证已读字数（中文按字、英文按词折算）；旧行为 0，不估算。
    #[serde(default)]
    pub words: u32,
    /// 本次平均速度（字/分钟）；旧行或 0 分钟会话为 0。
    #[serde(default)]
    pub wpm: u32,
    /// 会话起止位置（CFI 快路径）；旧行为 `None`。
    #[serde(default)]
    pub start_cfi: Option<String>,
    #[serde(default)]
    pub end_cfi: Option<String>,
    /// 会话起止章节标题；旧行为 `None`。
    #[serde(default)]
    pub start_chapter: Option<String>,
    #[serde(default)]
    pub end_chapter: Option<String>,
    /// "local" | "sync" | "import"
    #[serde(default = "default_session_source")]
    pub source: String,
    /// "read" | "listen" | "focus"
    #[serde(default = "default_session_kind")]
    pub session_kind: String,
}

/// 尚未分配 ID 与记录时间的会话草稿（写入前）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionDraft {
    pub book_id: Option<String>,
    pub date: String,
    pub minutes: u32,
    pub words: u32,
    pub start_cfi: Option<String>,
    pub end_cfi: Option<String>,
    pub start_chapter: Option<String>,
    pub end_chapter: Option<String>,
    pub source: String,
    pub session_kind: String,
    pub theme_id: Option<String>,
}

impl Default for SessionDraft {
    fn default() -> Self {
        Self {
            book_id: None,
            date: String::new(),
            minutes: 0,
            words: 0,
            start_cfi: None,
            end_cfi: None,
            start_chapter: None,
            end_chapter: None,
            source: default_session_source(),
            session_kind: default_session_kind(),
            theme_id: None,
        }
    }
}

/// 平均速度（字/分钟），向下取整；0 分钟不产生速度，避免除零。
pub fn words_per_minute(words: u64, minutes: u64) -> u32 {
    if minutes == 0 {
        return 0;
    }
    u32::try_from(words / minutes).unwrap_or(u32::MAX)
}

impl ReadingSession {
    /// 由草稿生成会话：速度按字数与时长计算，字段随后归一化。
    pub fn from_draft(draft: SessionDraft) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            book_id: draft.book_id,
            date: draft.date,
            minutes: draft.minutes,
            recorded_at: now(),
            theme_id: draft.theme_id,
            words: draft.words,
            wpm: words_per_minute(u64::from(draft.words), u64::from(draft.minutes)),
            start_cfi: draft.start_cfi,
            end_cfi: draft.end_cfi,
            start_chapter: draft.start_chapter,
            end_chapter: draft.end_chapter,
            source: draft.source,
            session_kind: draft.session_kind,
        }
        .normalized()
    }

    /// 归一化：未知来源/形态回落默认值，非法 CFI 丢弃，超长章节截断。
    /// 已有 `words` / `wpm` / `date` 原样保留（同步与导入的数据不因归一化而丢失）。
    pub fn normalized(&self) -> Self {
        let clean_cfi = |value: &Option<String>| {
            value
                .as_deref()
                .map(str::trim)
                .filter(|cfi| valid_cfi(cfi))
                .map(str::to_owned)
        };
        let clean_chapter = |value: &Option<String>| {
            value
                .as_deref()
                .map(str::trim)
                .filter(|chapter| !chapter.is_empty())
                .map(truncate_chapter)
        };
        Self {
            id: self.id.clone(),
            book_id: self.book_id.clone(),
            date: self.date.clone(),
            minutes: self.minutes,
            recorded_at: self.recorded_at.clone(),
            theme_id: self.theme_id.clone(),
            words: self.words,
            wpm: self.wpm,
            start_cfi: clean_cfi(&self.start_cfi),
            end_cfi: clean_cfi(&self.end_cfi),
            start_chapter: clean_chapter(&self.start_chapter),
            end_chapter: clean_chapter(&self.end_chapter),
            source: if valid_session_source(&self.source) {
                self.source.clone()
            } else {
                default_session_source()
            },
            session_kind: if valid_session_kind(&self.session_kind) {
                self.session_kind.clone()
            } else {
                default_session_kind()
            },
        }
    }
}

/// 聚合查询返回的单次会话（起止章节、时长、字数、速度）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionEntry {
    pub id: String,
    pub book_id: Option<String>,
    pub date: String,
    pub recorded_at: String,
    pub minutes: u32,
    pub words: u32,
    pub wpm: u32,
    pub start_cfi: Option<String>,
    pub end_cfi: Option<String>,
    pub start_chapter: Option<String>,
    pub end_chapter: Option<String>,
    pub source: String,
    pub session_kind: String,
    pub theme_id: Option<String>,
}

impl From<&ReadingSession> for SessionEntry {
    fn from(session: &ReadingSession) -> Self {
        Self {
            id: session.id.clone(),
            book_id: session.book_id.clone(),
            date: session.date.clone(),
            recorded_at: session.recorded_at.clone(),
            minutes: session.minutes,
            words: session.words,
            wpm: session.wpm,
            start_cfi: session.start_cfi.clone(),
            end_cfi: session.end_cfi.clone(),
            start_chapter: session.start_chapter.clone(),
            end_chapter: session.end_chapter.clone(),
            source: session.source.clone(),
            session_kind: session.session_kind.clone(),
            theme_id: session.theme_id.clone(),
        }
    }
}

/// 日/周汇总桶。`key` 为该桶起始日（周桶为周一）；`average_wpm` 为字数÷时长，不做算术平均。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionBucket {
    pub key: String,
    pub sessions: usize,
    pub minutes: u64,
    pub words: u64,
    pub average_wpm: u32,
}

/// 闭区间 `[from, to]` 内的会话聚合：逐次会话 + 日/周汇总。
/// 只做可回望的汇总，不产出连续天数、目标或排名。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionWindow {
    pub from: String,
    pub to: String,
    pub sessions: Vec<SessionEntry>,
    pub daily: Vec<SessionBucket>,
    pub weekly: Vec<SessionBucket>,
    pub total_minutes: u64,
    pub total_words: u64,
    pub average_wpm: u32,
}

/// 解析 `YYYY-MM-DD`；格式或日历非法时返回 `None`。
pub fn parse_ymd(value: &str) -> Option<time::Date> {
    let mut parts = value.split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: u8 = parts.next()?.parse().ok()?;
    let day: u8 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    let month = time::Month::try_from(month).ok()?;
    time::Date::from_calendar_date(year, month, day).ok()
}

pub fn format_ymd(date: time::Date) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        date.year(),
        u8::from(date.month()),
        date.day()
    )
}

/// 该日期所在 ISO 周的周一。
pub fn week_start(date: time::Date) -> time::Date {
    let offset = i64::from(date.weekday().number_days_from_monday());
    date.checked_sub(time::Duration::days(offset))
        .unwrap_or(date)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct SyncSettings {
    /// "off" | "github" | "folder"
    pub mode: String,
    pub github_owner: String,
    pub github_repo: String,
    pub github_branch: String,
    pub github_api_base: String,
    pub folder_path: String,
    pub sync_books: bool,
    pub auto_sync_on_exit: bool,
    /// When true, snapshots and synced EPUB blobs are AEAD-encrypted locally with AES-256-GCM
    /// before leaving the device (zero-knowledge sync).
    #[serde(default)]
    pub e2ee_enabled: bool,
    /// 用户显式选择把「未核验来源」的书也纳入同步快照 / 备份（默认关闭）。
    ///
    /// 关闭（默认）时 `SyncSnapshot::from_state` 排除 `source.is_some() && !source.verified`
    /// 的书；`source: None` 的既有书行为零变化。不升 `CURRENT_STATE_VERSION`。
    #[serde(default)]
    pub include_unverified_sources: bool,
    pub last_sync_at: Option<String>,
    pub last_sync_summary: Option<String>,
}

impl Default for SyncSettings {
    fn default() -> Self {
        Self {
            mode: "off".into(),
            github_owner: String::new(),
            github_repo: "glow-reading-sync".into(),
            github_branch: "main".into(),
            github_api_base: "https://api.github.com".into(),
            folder_path: String::new(),
            sync_books: false,
            auto_sync_on_exit: false,
            e2ee_enabled: false,
            include_unverified_sources: false,
            last_sync_at: None,
            last_sync_summary: None,
        }
    }
}

/// Stored ONLY in local `secrets.json` — never written to `state.json`, `glow.db`, or sync snapshots!
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct LocalSecrets {
    pub ai_api_key: String,
    pub github_token: String,
    /// User-held passphrase / recovery key for Zero-Knowledge E2EE Sync & encrypted `.glowbackup`.
    #[serde(default)]
    pub sync_passphrase: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Bookmark {
    pub label: String,
    pub location: Location,
}

pub fn bookmark_tombstone_key(book_id: &str, cfi: &str) -> String {
    format!("{book_id}::{cfi}")
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Highlight {
    pub id: String,
    pub text: String,
    pub cfi: String,
    pub created_at: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

pub fn valid_highlight_color(value: &str) -> bool {
    matches!(value, "amber" | "sage" | "rose" | "prism")
}

pub fn valid_soundscape_preset(value: &str) -> bool {
    matches!(
        value,
        "rain" | "fireplace" | "breeze" | "cosmos" | "train" | "piano"
    )
}

#[inline]
pub fn clamp_finite(value: f32, min: f32, max: f32, default: f32) -> f32 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        default
    }
}

pub fn valid_radio_lamp_color(value: &str) -> bool {
    matches!(value, "amber" | "ember" | "starry" | "rose")
}

pub fn valid_radio_lamp_mode(value: &str) -> bool {
    matches!(value, "audio" | "breathe_478" | "steady")
}

pub fn valid_radio_scene(value: &str) -> bool {
    matches!(
        value,
        "auto"
            | "rain_glass"
            | "dust_particles"
            | "cover_mosaic"
            | "star_river"
            | "eclipse_halo"
            | "neon_drizzle"
            | "prism_flock"
            | "abyssal_bloom"
            | "sonic_topography"
            | "vinyl_orbit"
            | "tunnel_drum"
            | "planet"
            | "pure_glass"
            | "hearth_ember"
            | "moonlit_caustics"
            | "aurora_veil"
            | "firefly_glade"
            | "mist_shafts"
            | "snowfall_hush"
            | "ink_wash_hills"
            | "tide_lull"
            | "jellyfish_drift"
            | "sakura_drift"
            | "leaf_shadows"
            | "tea_steam"
            | "candle_screen"
    )
}

pub fn valid_radio_backdrop_mode(value: &str) -> bool {
    matches!(value, "pure" | "station" | "fluid" | "custom")
}

pub fn valid_radio_mood_preset(value: &str) -> bool {
    matches!(value, "calm" | "balanced" | "expressive" | "custom")
}

pub fn valid_radio_bg_file(name: &str) -> bool {
    if name.is_empty()
        || name.len() > 128
        || name.starts_with('.')
        || name.contains("..")
        || name.contains('/')
        || name.contains('\\')
        || name.chars().any(char::is_control)
    {
        return false;
    }
    let Some((_, ext)) = name.rsplit_once('.') else {
        return false;
    };
    ext.eq_ignore_ascii_case("png")
        || ext.eq_ignore_ascii_case("jpg")
        || ext.eq_ignore_ascii_case("jpeg")
        || ext.eq_ignore_ascii_case("webp")
        || ext.eq_ignore_ascii_case("mp4")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadioBgKind {
    Png,
    Jpeg,
    Webp,
    Mp4,
}

impl RadioBgKind {
    pub fn mime(&self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
            Self::Mp4 => "video/mp4",
        }
    }

    pub fn max_bytes(&self) -> u64 {
        match self {
            Self::Png | Self::Jpeg | Self::Webp => 20 * 1024 * 1024,
            Self::Mp4 => 64 * 1024 * 1024,
        }
    }

    pub fn is_video(&self) -> bool {
        matches!(self, Self::Mp4)
    }

    pub fn matches_extension(&self, ext: &str) -> bool {
        match self {
            Self::Png => ext.eq_ignore_ascii_case("png"),
            Self::Jpeg => ext.eq_ignore_ascii_case("jpg") || ext.eq_ignore_ascii_case("jpeg"),
            Self::Webp => ext.eq_ignore_ascii_case("webp"),
            Self::Mp4 => ext.eq_ignore_ascii_case("mp4"),
        }
    }
}

pub fn sniff_radio_bg_media(header: &[u8]) -> Option<RadioBgKind> {
    if header.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Some(RadioBgKind::Png);
    }
    if header.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some(RadioBgKind::Jpeg);
    }
    if header.len() >= 12 && &header[0..4] == b"RIFF" && &header[8..12] == b"WEBP" {
        return Some(RadioBgKind::Webp);
    }
    if header.len() >= 12
        && &header[4..8] == b"ftyp"
        && matches!(
            &header[8..12],
            b"isom" | b"iso2" | b"avc1" | b"mp41" | b"mp42" | b"M4V " | b"qt  "
        )
    {
        return Some(RadioBgKind::Mp4);
    }
    None
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(default)]
pub struct RadioVisualParams {
    pub scene: String,
    pub backdrop_mode: String,
    pub mood_preset: String,
    pub intensity: f32,
    pub mist: f32,
    pub refraction: f32,
    pub reactivity: f32,
    pub camera_motion: f32,
    pub glass_opacity: f32,
}

impl Default for RadioVisualParams {
    fn default() -> Self {
        Self {
            scene: "auto".into(),
            backdrop_mode: "pure".into(),
            mood_preset: "balanced".into(),
            intensity: 0.68,
            mist: 0.42,
            refraction: 0.58,
            reactivity: 0.55,
            camera_motion: 0.45,
            glass_opacity: 0.52,
        }
    }
}

impl RadioVisualParams {
    pub fn sanitized(&self) -> Self {
        let def = Self::default();
        Self {
            scene: if valid_radio_scene(&self.scene) {
                self.scene.clone()
            } else {
                def.scene
            },
            backdrop_mode: if valid_radio_backdrop_mode(&self.backdrop_mode) {
                self.backdrop_mode.clone()
            } else {
                def.backdrop_mode
            },
            mood_preset: if valid_radio_mood_preset(&self.mood_preset) {
                self.mood_preset.clone()
            } else {
                def.mood_preset
            },
            intensity: clamp_finite(self.intensity, 0.0, 1.0, def.intensity),
            mist: clamp_finite(self.mist, 0.0, 1.0, def.mist),
            refraction: clamp_finite(self.refraction, 0.0, 1.0, def.refraction),
            reactivity: clamp_finite(self.reactivity, 0.0, 1.0, def.reactivity),
            camera_motion: clamp_finite(self.camera_motion, 0.0, 1.0, def.camera_motion),
            glass_opacity: clamp_finite(self.glass_opacity, 0.0, 1.0, def.glass_opacity),
        }
    }

    pub fn is_valid(&self) -> bool {
        valid_radio_scene(&self.scene)
            && valid_radio_backdrop_mode(&self.backdrop_mode)
            && valid_radio_mood_preset(&self.mood_preset)
            && [
                self.intensity,
                self.mist,
                self.refraction,
                self.reactivity,
                self.camera_motion,
                self.glass_opacity,
            ]
            .into_iter()
            .all(|v| v.is_finite() && (0.0..=1.0).contains(&v))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(default)]
pub struct RadioVisualSlot {
    pub name: String,
    pub lamp_color: String,
    pub lamp_mode: String,
    pub params: RadioVisualParams,
}

impl Default for RadioVisualSlot {
    fn default() -> Self {
        Self {
            name: String::new(),
            lamp_color: "amber".into(),
            lamp_mode: "audio".into(),
            params: RadioVisualParams::default(),
        }
    }
}

impl RadioVisualSlot {
    pub fn sanitized(&self) -> Self {
        let name: String = self.name.trim().chars().take(40).collect();
        Self {
            name,
            lamp_color: if valid_radio_lamp_color(&self.lamp_color) {
                self.lamp_color.clone()
            } else {
                "amber".into()
            },
            lamp_mode: if valid_radio_lamp_mode(&self.lamp_mode) {
                self.lamp_mode.clone()
            } else {
                "audio".into()
            },
            params: self.params.sanitized(),
        }
    }

    pub fn is_valid(&self) -> bool {
        let trimmed = self.name.trim();
        !trimmed.is_empty()
            && self.name.chars().count() <= 40
            && valid_radio_lamp_color(&self.lamp_color)
            && valid_radio_lamp_mode(&self.lamp_mode)
            && self.params.is_valid()
    }
}

pub fn valid_radio_stream_url(url: &str) -> bool {
    let trimmed = url.trim();
    !trimmed.is_empty()
        && trimmed.len() <= 1024
        && (trimmed.starts_with("http://") || trimmed.starts_with("https://"))
        && !trimmed.chars().any(|c| c.is_whitespace() || c.is_control())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CustomRadioStation {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub frequency_mhz: f32,
    /// "online" | "local_dir"
    pub kind: String,
    pub stream_url: String,
    pub tags: Vec<String>,
}

impl Default for CustomRadioStation {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            subtitle: String::new(),
            frequency_mhz: 98.5,
            kind: "online".into(),
            stream_url: String::new(),
            tags: vec![],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct RadioSettings {
    pub current_station_id: String,
    /// "amber" | "ember" | "starry" | "rose"
    pub lamp_color: String,
    /// "audio" | "breathe_478" | "steady"
    pub lamp_mode: String,
    pub volume: f32,
    /// True mute (DESIGN §7.1 optional `set_muted` event). `volume` keeps the remembered level,
    /// so unmuting restores it; an old `state.json` without this field reads back as `false`.
    #[serde(default)]
    pub muted: bool,
    pub favorites: Vec<String>,
    pub custom_stations: Vec<CustomRadioStation>,
    /// Local machine audio folder for the personal tape station (never synced).
    pub local_audio_folder: Option<String>,
    pub host_voice: String,
    #[serde(default)]
    pub visual: RadioVisualParams,
    #[serde(default)]
    pub visual_slots: Vec<RadioVisualSlot>,
    #[serde(default)]
    pub custom_bg_file: Option<String>,
}

impl Default for RadioSettings {
    fn default() -> Self {
        Self {
            current_station_id: "glow-night-talk".into(),
            lamp_color: "amber".into(),
            lamp_mode: "audio".into(),
            volume: 0.72,
            muted: false,
            favorites: vec!["glow-night-talk".into(), "lofi-rain".into()],
            custom_stations: vec![],
            local_audio_folder: None,
            host_voice: "zh-CN-XiaoxiaoNeural".into(),
            visual: RadioVisualParams::default(),
            visual_slots: vec![],
            custom_bg_file: None,
        }
    }
}

pub fn valid_cfi(value: &str) -> bool {
    value.starts_with("epubcfi(")
        && value.ends_with(')')
        && value.len() <= 4096
        && !value.chars().any(char::is_control)
}

pub const MAX_CHAPTER_CHARS: usize = 100;
pub const MAX_CHAPTER_BYTES: usize = 300;

pub fn valid_progress(value: f32) -> bool {
    value.is_finite() && (0.0..=1.0).contains(&value)
}

pub fn valid_chapter(chapter: &str) -> bool {
    chapter.chars().count() <= MAX_CHAPTER_CHARS && chapter.len() <= MAX_CHAPTER_BYTES
}

pub fn truncate_chapter(chapter: &str) -> String {
    let mut out = String::new();
    for (idx, ch) in chapter.chars().enumerate() {
        if idx >= MAX_CHAPTER_CHARS || out.len() + ch.len_utf8() > MAX_CHAPTER_BYTES {
            break;
        }
        out.push(ch);
    }
    out
}

pub fn valid_custom_radio_station(station: &CustomRadioStation) -> bool {
    !station.id.trim().is_empty()
        && station.id.len() <= 120
        && !station.name.trim().is_empty()
        && station.name.chars().count() <= 120
        && (88.0..=108.0).contains(&station.frequency_mhz)
        && (station.kind != "online" || valid_radio_stream_url(&station.stream_url))
}

pub fn validate_book_progress_fields(
    progress: Option<f32>,
    cfi: Option<&str>,
    chapter: Option<&str>,
) -> anyhow::Result<()> {
    if let Some(p) = progress {
        anyhow::ensure!(valid_progress(p), "阅读进度损坏（需为 0.0..=1.0 有限数值）");
    }
    if let Some(c) = cfi {
        anyhow::ensure!(valid_cfi(c), "阅读位置 CFI 损坏（需为合法 epubcfi(...)）");
    }
    if let Some(ch) = chapter {
        anyhow::ensure!(
            valid_chapter(ch),
            "阅读章节损坏（超出上限：最多 {MAX_CHAPTER_CHARS} 字符且最多 {MAX_CHAPTER_BYTES} 字节，实际 {} 字符 / {} 字节）",
            ch.chars().count(),
            ch.len()
        );
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Theme {
    pub version: u32,
    pub id: String,
    pub name: String,
    pub background: String,
    pub paper: String,
    pub text: String,
    pub muted: String,
    pub accent: String,
    pub font: String,
    pub font_size: f32,
    pub line_height: f32,
    pub width: u32,
    pub overlay: f32,
    pub image: Option<String>,
    pub font_asset: Option<String>,
    pub audio: Option<String>,
    pub volume: f32,
    pub reduced_motion: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            version: 1,
            id: "forest".into(),
            name: "晴空旧书房".into(),
            background: "#DCEBF8".into(),
            paper: "#F8FCFF".into(),
            text: "#1A324C".into(),
            muted: "#425F7D".into(),
            accent: "#1F66A6".into(),
            font: "LXGW WenKai, Source Han Serif SC, Noto Serif SC, STZhongsong, FangSong, Songti SC, Noto Serif CJK SC, serif".into(),
            font_size: 20.0,
            line_height: 1.9,
            width: 720,
            overlay: 0.86,
            image: None,
            font_asset: None,
            audio: None,
            volume: 0.55,
            reduced_motion: false,
        }
    }
}

/// Migrates built-in legacy v0.1.x theme names to original Glow Space names without touching user-renamed themes,
/// and upgrades legacy `SimSun` default font stacks to the modern editorial serif stack.
pub fn migrate_legacy_theme_name(theme: &mut Theme) {
    let replacement = match (theme.id.as_str(), theme.name.as_str()) {
        ("forest", "林间暖光") => Some("晴空旧书房"),
        ("paper", "素纸") => Some("素纸晨光"),
        ("night", "静夜") => Some("静夜台灯"),
        ("prism", "黑曜棱镜" | "星空棱镜") => Some("月夜星砂"),
        ("totoro", "龙猫林荫") => Some("夏风樟树下"),
        ("spirited", "千寻海轨") => Some("浅海晚风号"),
        ("howl", "哈尔花原") => Some("山谷秘密花园"),
        ("kiki", "魔女海镇") => Some("海港烘焙屋"),
        ("lantern", "汤屋灯夜") => Some("雨夜灯笼巷"),
        _ => None,
    };
    if let Some(next_name) = replacement {
        theme.name = next_name.into();
    }
    if theme.font.to_ascii_lowercase().contains("simsun") {
        let filtered: Vec<&str> = theme
            .font
            .split(',')
            .map(str::trim)
            .filter(|face| !face.is_empty() && !face.eq_ignore_ascii_case("simsun"))
            .collect();
        theme.font =
            if filtered.is_empty() || theme.font == "SimSun, Songti SC, Noto Serif CJK SC, serif" {
                Theme::default().font
            } else {
                filtered.join(", ")
            };
    }
}

pub fn themes() -> Vec<Theme> {
    vec![
        Theme::default(),
        Theme {
            id: "paper".into(),
            name: "素纸晨光".into(),
            background: "#ECEAE4".into(),
            paper: "#FFFCF6".into(),
            text: "#2E2B27".into(),
            muted: "#5C554D".into(),
            accent: "#8A5E3B".into(),
            ..Theme::default()
        },
        Theme {
            id: "night".into(),
            name: "静夜台灯".into(),
            background: "#111C1A".into(),
            paper: "#192825".into(),
            text: "#E8EFEA".into(),
            muted: "#9FB8AF".into(),
            accent: "#6BC29E".into(),
            ..Theme::default()
        },
        Theme {
            id: "prism".into(),
            name: "月夜星砂".into(),
            background: "#0F151E".into(),
            paper: "#161F2B".into(),
            text: "#E7EDF5".into(),
            muted: "#9BA9BC".into(),
            accent: "#7FA9CE".into(),
            ..Theme::default()
        },
        Theme {
            id: "totoro".into(),
            name: "夏风樟树下".into(),
            background: "#E1ECDF".into(),
            paper: "#F9FCF6".into(),
            text: "#1F3626".into(),
            muted: "#405C48".into(),
            accent: "#336E47".into(),
            ..Theme::default()
        },
        Theme {
            id: "spirited".into(),
            name: "浅海晚风号".into(),
            background: "#F3E4DE".into(),
            paper: "#FFF9F5".into(),
            text: "#3B2427".into(),
            muted: "#634549".into(),
            accent: "#A8443C".into(),
            ..Theme::default()
        },
        Theme {
            id: "howl".into(),
            name: "山谷秘密花园".into(),
            background: "#EAE6F5".into(),
            paper: "#FCFBF7".into(),
            text: "#2B2740".into(),
            muted: "#514B6D".into(),
            accent: "#5F5196".into(),
            ..Theme::default()
        },
        Theme {
            id: "kiki".into(),
            name: "海港烘焙屋".into(),
            background: "#F4E9D8".into(),
            paper: "#FFFDF7".into(),
            text: "#3B2A1E".into(),
            muted: "#634C3A".into(),
            accent: "#9F5027".into(),
            ..Theme::default()
        },
        Theme {
            id: "lantern".into(),
            name: "雨夜灯笼巷".into(),
            background: "#15121D".into(),
            paper: "#201B26".into(),
            text: "#F5E9D6".into(),
            muted: "#C4B09D".into(),
            accent: "#D99852".into(),
            ..Theme::default()
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quote {
    pub id: String,
    pub text: String,
    pub author: String,
    pub work: String,
    pub edition: String,
    pub chapter: String,
    pub source: String,
    pub tags: Vec<String>,
    pub spoiler: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EchoResult {
    pub quotes: Vec<Quote>,
    pub reply: String,
    pub demo: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntry {
    pub id: String,
    pub created_at: String,
    pub kind: String,
    pub input: String,
    pub mood: Option<String>,
    pub echo: EchoResult,
    pub location: Option<Location>,
    pub favorite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub version: u32,
    pub books: Vec<Book>,
    pub journal: Vec<JournalEntry>,
    pub theme: Theme,
    pub custom_themes: Vec<Theme>,
    pub mode: String,
    pub last_book: Option<String>,
    pub privacy_seen: bool,
    #[serde(default)]
    pub reader_font_size: Option<f32>,
    #[serde(default)]
    pub reader_line_height: Option<f32>,
    #[serde(default)]
    pub reader_width: Option<u32>,
    /// 书籍体例：首行缩进 + 两端对齐（`BridgeTheme.book_style` 的唯一真源）。
    #[serde(default)]
    pub reader_book_style: bool,
    #[serde(default)]
    pub soundscape_preset: Option<String>,
    #[serde(default)]
    pub warm_filter: bool,
    #[serde(default)]
    pub reading_minutes_today: u32,
    #[serde(default)]
    pub reading_minutes_date: Option<String>,
    #[serde(default)]
    pub reading_sessions: Vec<ReadingSession>,
    #[serde(default)]
    pub ai: AiSettings,
    #[serde(default)]
    pub soundscape_mix: SoundscapeMix,
    #[serde(default)]
    pub tts: TtsSettings,
    #[serde(default)]
    pub radio: RadioSettings,
    #[serde(default)]
    pub sync: SyncSettings,
    #[serde(default)]
    pub deleted_book_ids: Vec<String>,
    #[serde(default)]
    pub deleted_journal_ids: Vec<String>,
    #[serde(default)]
    pub deleted_highlight_ids: Vec<String>,
    #[serde(default)]
    pub deleted_bookmark_keys: Vec<String>,
    #[serde(default)]
    pub daylight_auto: bool,
    #[serde(default)]
    pub journal_locked: bool,
    #[serde(default)]
    pub show_companions: bool,
    #[serde(default)]
    pub opds_feeds: Vec<OpdsFeedConfig>,
    #[serde(default)]
    pub rss_feeds: Vec<RssFeedConfig>,
    #[serde(default)]
    pub next_ticket_no: u32,
    #[serde(default = "default_locale")]
    pub locale: String,
    /// 阅读记录里的「近 7 / 30 天汇总」（周快照）是否显示（R01 #2「指标逐项可关」）。
    #[serde(default = "default_true")]
    pub show_weekly_snapshot: bool,
    /// 阅读记录里的字数是否显示。
    #[serde(default = "default_true")]
    pub show_word_count: bool,
    /// 阅读记录里的阅读速度是否显示；默认关闭，关闭后不进入任何导出、PNG 与分享。
    #[serde(default)]
    pub show_reading_pace: bool,
    /// 书海窗景是否随二十四节气换季（纯本机日期，不联网、不取位置）。
    #[serde(default = "default_true")]
    pub seasonal_window_scene: bool,
}

fn default_true() -> bool {
    true
}

fn default_locale() -> String {
    "zh-CN".into()
}

impl Default for State {
    fn default() -> Self {
        Self {
            version: crate::store::CURRENT_STATE_VERSION,
            books: vec![],
            journal: vec![],
            theme: Theme::default(),
            custom_themes: vec![],
            mode: "scrolled".into(),
            last_book: None,
            privacy_seen: false,
            reader_font_size: None,
            reader_line_height: None,
            reader_width: None,
            reader_book_style: false,
            soundscape_preset: None,
            warm_filter: false,
            reading_minutes_today: 0,
            reading_minutes_date: None,
            reading_sessions: vec![],
            ai: AiSettings::default(),
            soundscape_mix: SoundscapeMix::default(),
            tts: TtsSettings::default(),
            radio: RadioSettings::default(),
            sync: SyncSettings::default(),
            deleted_book_ids: vec![],
            deleted_journal_ids: vec![],
            deleted_highlight_ids: vec![],
            deleted_bookmark_keys: vec![],
            daylight_auto: false,
            journal_locked: false,
            show_companions: false,
            opds_feeds: vec![],
            rss_feeds: vec![],
            next_ticket_no: 1,
            locale: default_locale(),
            show_weekly_snapshot: true,
            show_word_count: true,
            show_reading_pace: false,
            seasonal_window_scene: true,
        }
    }
}

pub fn now() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
}
