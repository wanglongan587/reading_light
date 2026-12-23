use crate::{AiSettings, LocalSecrets, TtsSettings};
use anyhow::{Result, anyhow, ensure};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fmt, fs,
    path::{Path, PathBuf},
    time::Duration,
};

/// OpenAI 官方语音端点主机名：只有指向它时才提示 `tts-1` 系列退役（自建 Kokoro-FastAPI 也常用 `tts-1` 作模型名）。
pub const OPENAI_SPEECH_HOST: &str = "api.openai.com";
/// OpenAI 官方弃用表：`tts-1` / `tts-1-hd` / `gpt-4o-mini-tts`（含日期快照）于该日关停；
/// 官方替代 `gpt-realtime-2.1-mini` 不支持 `/v1/audio/speech`，不能作为逐句高亮的音源。
pub const OPENAI_SPEECH_SHUTDOWN_DATE: &str = "2027-01-06";
/// 指向 OpenAI 官方端点的退役提示（中 / 英）；文案只陈述官方关停日期与迁移路径。
pub fn openai_retirement_hint_text(en: bool) -> &'static str {
    if en {
        "OpenAI shuts down its speech models (tts-1, tts-1-hd, gpt-4o-mini-tts) on 2027-01-06. After that this endpoint can no longer read aloud; switch to the offline system voice or another compliant speech service."
    } else {
        "OpenAI 将于 2027-01-06 关停语音模型（tts-1 / tts-1-hd / gpt-4o-mini-tts）。届时该端点无法继续朗读；改用本机离线系统语音或其它合规语音服务。"
    }
}
/// 云端神经音色披露（R09 A1）：设置页与首次开始朗读时各显示一次；离线系统语音不披露。
pub fn cloud_voice_disclosure(en: bool) -> &'static str {
    if en {
        "This is synthesized speech, not a human recording."
    } else {
        "这是合成语音，不是真人录音。"
    }
}
/// `/audio/speech` 返回的非成功 HTTP 状态码（带类型，调用方按状态码决定是否整体落系统语音）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeechHttpStatusError(pub u16);

impl fmt::Display for SpeechHttpStatusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "语音服务返回状态码 {}", self.0)
    }
}

impl std::error::Error for SpeechHttpStatusError {}

/// 引擎整体不可用（401 认证失败 / 404 模型或端点不存在）→ 自动落本机离线系统语音。
pub fn should_fall_back_to_system(status: u16) -> bool {
    matches!(status, 401 | 404)
}

/// 从配置的 `api_base_url` 里取小写主机名（去掉 scheme、端口、路径与查询串）。
fn endpoint_host_lower(api_base_url: &str) -> String {
    let lower = api_base_url.trim().to_ascii_lowercase();
    let lower = lower
        .strip_prefix("http://")
        .or_else(|| lower.strip_prefix("https://"))
        .unwrap_or(lower.as_str());
    let host = lower.split(['/', '?']).next().unwrap_or("");
    if host.starts_with('[') {
        host.split(']')
            .next()
            .unwrap_or(host)
            .trim_start_matches('[')
            .to_owned()
    } else {
        host.split(':').next().unwrap_or(host).to_owned()
    }
}

/// 指向的语音端点是否是 OpenAI 官方主机（`api.openai.com`）。
pub fn is_openai_speech_endpoint(api_base_url: &str) -> bool {
    let host = endpoint_host_lower(api_base_url);
    host == OPENAI_SPEECH_HOST || host.ends_with(".api.openai.com")
}

#[derive(Clone, Copy, Debug)]
pub struct VoiceOption {
    pub id: &'static str,
    pub openai_voice: &'static str,
    pub label: &'static str,
    pub style: &'static str,
    #[allow(dead_code)]
    pub lang: &'static str,
}

impl VoiceOption {
    pub fn localized_label(&self, en: bool) -> &'static str {
        if !en {
            return self.label;
        }
        match self.id {
            "zh-CN-XiaoxiaoNeural" => "Xiaoxiao",
            "zh-CN-YunxiNeural" => "Yunxi",
            "zh-CN-XiaoyiNeural" => "Xiaoyi",
            "zh-CN-YunjianNeural" => "Yunjian",
            "zh-CN-liaoning-XiaobeiNeural" => "Xiaobei",
            _ => self.label,
        }
    }

    pub fn localized_style(&self, en: bool) -> &'static str {
        if !en {
            return self.style;
        }
        match self.id {
            "zh-CN-XiaoxiaoNeural" => "Warm calming female",
            "zh-CN-YunxiNeural" => "Clear young male",
            "zh-CN-XiaoyiNeural" => "Gentle storyteller female",
            "zh-CN-YunjianNeural" => "Steady narrator male",
            "zh-CN-liaoning-XiaobeiNeural" => "Friendly natural female",
            _ => "Multilingual natural female",
        }
    }
}

pub const VOICES: &[VoiceOption] = &[
    VoiceOption {
        id: "zh-CN-XiaoxiaoNeural",
        openai_voice: "nova",
        label: "晓晓",
        style: "温柔治愈女声",
        lang: "zh-CN",
    },
    VoiceOption {
        id: "zh-CN-YunxiNeural",
        openai_voice: "onyx",
        label: "云希",
        style: "清朗少年男声",
        lang: "zh-CN",
    },
    VoiceOption {
        id: "zh-CN-XiaoyiNeural",
        openai_voice: "shimmer",
        label: "晓伊",
        style: "细腻娓娓女声",
        lang: "zh-CN",
    },
    VoiceOption {
        id: "zh-CN-YunjianNeural",
        openai_voice: "echo",
        label: "云健",
        style: "沉稳说书男声",
        lang: "zh-CN",
    },
    VoiceOption {
        id: "zh-CN-liaoning-XiaobeiNeural",
        openai_voice: "alloy",
        label: "晓北",
        style: "亲切自然女声",
        lang: "zh-CN",
    },
    VoiceOption {
        id: "en-US-EmmaMultilingualNeural",
        openai_voice: "fable",
        label: "Emma",
        style: "多语种自然女声",
        lang: "en-US",
    },
];

pub fn voice_by_id(id: &str) -> VoiceOption {
    VOICES
        .iter()
        .copied()
        .find(|v| v.id == id || v.openai_voice == id)
        .unwrap_or(VOICES[0])
}

#[allow(dead_code)]
pub fn format_rate_percent(rate: f32) -> String {
    let pct = ((rate.clamp(0.5, 2.0) - 1.0) * 100.0).round() as i32;
    if pct >= 0 {
        format!("+{pct}%")
    } else {
        format!("{pct}%")
    }
}

#[derive(Clone, Debug, Default)]
pub struct TtsStatus {
    pub active: bool,
    pub paused: bool,
    pub loading: bool,
    pub segment_index: usize,
    pub total_segments: usize,
    pub chapter_title: String,
    pub current_text: String,
    pub engine_label: String,
    pub error: Option<String>,
}

#[derive(Clone, Debug)]
pub struct TtsRuntimeConfig {
    pub provider: String,
    pub api_base_url: String,
    pub model: String,
    pub api_key: String,
    pub cache_dir: Option<PathBuf>,
}

impl Default for TtsRuntimeConfig {
    fn default() -> Self {
        Self {
            provider: "auto".into(),
            api_base_url: String::new(),
            // 默认模型不再写死 `tts-1`：空串表示由 provider 决定（见 `effective_model`）。
            model: String::new(),
            api_key: String::new(),
            cache_dir: None,
        }
    }
}

impl TtsRuntimeConfig {
    pub fn from_store(
        tts: &TtsSettings,
        ai: &AiSettings,
        secrets: &LocalSecrets,
        data_root: &Path,
    ) -> Self {
        let base_url = if !tts.api_base_url.trim().is_empty() {
            tts.api_base_url.trim().to_owned()
        } else if !secrets.ai_api_key.trim().is_empty() || ai.is_local() {
            ai.base_url.trim().to_owned()
        } else {
            String::new()
        };
        // 空串保留为空（由 provider 决定），不再回落到写死的 `tts-1`。
        let model = tts.model.trim().to_owned();
        Self {
            provider: tts.provider.trim().to_ascii_lowercase(),
            api_base_url: base_url,
            model,
            api_key: secrets.ai_api_key.trim().to_owned(),
            cache_dir: Some(data_root.join("tts_cache")),
        }
    }

    pub fn resolved_speech_endpoint(&self) -> Option<String> {
        let trimmed = self.api_base_url.trim().trim_end_matches('/');
        if trimmed.is_empty()
            || !(trimmed.starts_with("http://") || trimmed.starts_with("https://"))
            || trimmed.chars().any(char::is_whitespace)
        {
            return None;
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.ends_with("/audio/speech") {
            return Some(trimmed.to_owned());
        }
        if lower.ends_with("/chat/completions") {
            let base = &trimmed[..trimmed.len() - "/chat/completions".len()];
            return Some(format!("{base}/audio/speech"));
        }
        if lower.ends_with("/responses") {
            let base = &trimmed[..trimmed.len() - "/responses".len()];
            return Some(format!("{base}/audio/speech"));
        }
        if lower.ends_with("/v1") {
            Some(format!("{trimmed}/audio/speech"))
        } else {
            Some(format!("{trimmed}/v1/audio/speech"))
        }
    }

    pub fn is_local_endpoint(&self) -> bool {
        let host_no_port = endpoint_host_lower(&self.api_base_url);
        matches!(
            host_no_port.as_str(),
            "localhost" | "127.0.0.1" | "::1" | "0.0.0.0"
        ) || host_no_port.starts_with("192.168.")
            || host_no_port.starts_with("10.")
    }

    /// 配置的语音端点是否是 OpenAI 官方主机（`api.openai.com`）。
    pub fn is_openai_host(&self) -> bool {
        is_openai_speech_endpoint(&self.api_base_url)
    }

    /// 实际发给 `/audio/speech` 的模型名：显式填写的模型优先；空串返回 `None`，由服务端 / provider 决定。
    pub fn effective_model(&self) -> Option<&str> {
        let model = self.model.trim();
        (!model.is_empty()).then_some(model)
    }

    /// 指向 OpenAI 官方端点时的退役提示（含 2027-01-06 关停日期）；其它主机返回 `None`。
    pub fn openai_retirement_hint(&self, en: bool) -> Option<&'static str> {
        self.is_openai_host()
            .then(|| openai_retirement_hint_text(en))
    }

    /// 这次配置是否会走云端神经音色（非本地端点、非纯系统轨道且 API 可用）→ 需要「合成语音」披露。
    pub fn uses_cloud_voice(&self) -> bool {
        self.provider != "system" && self.can_use_api() && !self.is_local_endpoint()
    }

    pub fn can_use_api(&self) -> bool {
        // OpenAI 官方端点没有可长期依赖的默认模型：没有显式模型名时不走 API（自动双轨落系统语音）。
        let model_ok = !self.is_openai_host() || self.effective_model().is_some();
        self.resolved_speech_endpoint().is_some()
            && (!self.api_key.is_empty() || self.is_local_endpoint())
            && model_ok
    }
}

pub fn provider_label(provider: &str) -> &'static str {
    provider_label_for(provider, false)
}

pub fn provider_label_for(provider: &str, en: bool) -> &'static str {
    match (provider.trim().to_ascii_lowercase().as_str(), en) {
        ("system", false) => "纯离线系统语音",
        ("system", true) => "Offline System Voice",
        ("openai_compatible", false) => "神经语音 API",
        ("openai_compatible", true) => "Neural Speech API",
        (_, false) => "自动双轨",
        (_, true) => "Auto Dual-Track",
    }
}

pub fn detect_local_engine_hint() -> (&'static str, &'static str) {
    detect_local_engine_hint_for(false)
}

pub fn detect_local_engine_hint_for(en: bool) -> (&'static str, &'static str) {
    #[cfg(target_os = "windows")]
    {
        if en {
            (
                "Offline Ready",
                "Windows SAPI local speech is available for offline reading",
            )
        } else {
            (
                "离线就绪",
                "Windows SAPI 本机离线语音可用，断网也能安静听书",
            )
        }
    }
    #[cfg(target_os = "macos")]
    {
        if en {
            (
                "Offline Ready",
                "macOS system voice is available for offline reading",
            )
        } else {
            (
                "离线就绪",
                "macOS 系统 say 本机离线语音可用，断网也能安静听书",
            )
        }
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let has_espeak = std::env::var_os("PATH")
            .map(|paths| {
                std::env::split_paths(&paths)
                    .any(|dir| dir.join("espeak-ng").is_file() || dir.join("espeak").is_file())
            })
            .unwrap_or(false);
        if has_espeak {
            if en {
                (
                    "Offline Ready",
                    "Local espeak-ng engine detected for offline reading",
                )
            } else {
                ("离线就绪", "检测到本机 espeak-ng 离线语音引擎，断网可听书")
            }
        } else {
            if en {
                (
                    "Setup Needed",
                    "Install espeak-ng or configure a local Kokoro / speech API below",
                )
            } else {
                (
                    "需安装或配 API",
                    "Linux 可安装 espeak-ng，或在下方接入本地 Kokoro / 云端语音 API",
                )
            }
        }
    }
}

pub fn cache_stats(data_root: &Path) -> (usize, u64) {
    let dir = data_root.join("tts_cache");
    let Ok(entries) = fs::read_dir(dir) else {
        return (0, 0);
    };
    let mut count = 0usize;
    let mut bytes = 0u64;
    for entry in entries.flatten() {
        if let Ok(meta) = entry.metadata()
            && meta.is_file()
        {
            count += 1;
            bytes = bytes.saturating_add(meta.len());
        }
    }
    (count, bytes)
}

pub fn clear_cache(data_root: &Path) -> Result<usize> {
    let dir = data_root.join("tts_cache");
    if !dir.exists() {
        return Ok(0);
    }
    let mut removed = 0usize;
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            fs::remove_file(path)?;
            removed += 1;
        }
    }
    Ok(removed)
}

#[derive(Clone, Debug)]
pub struct TtsRequest<'a> {
    pub text: &'a str,
    pub voice: &'a str,
    pub rate: f32,
}

#[derive(Clone, Debug)]
pub enum SynthAudio {
    Mp3(Vec<u8>),
    Wav(Vec<u8>),
}

/// Pluggable compliant speech synthesis provider trait.
/// Replaces unofficial reverse-engineered TTS libraries with explicit offline + licensed API backends.
pub trait TtsProvider: Send + Sync {
    fn label(&self) -> &'static str;
    fn synthesize(&self, req: &TtsRequest<'_>) -> Result<SynthAudio>;
}

/// Compliant OpenAI-compatible `/audio/speech` provider with persistent SHA-256 disk caching.
/// Works seamlessly with licensed cloud providers (OpenAI, SiliconFlow, Volcano/Aliyun gateways)
/// as well as local offline neural servers (Kokoro-FastAPI, Sherpa-ONNX HTTP).
pub struct OpenAiCompatibleTtsProvider {
    endpoint: String,
    model: String,
    api_key: String,
    is_local: bool,
    cache_dir: Option<PathBuf>,
}

impl OpenAiCompatibleTtsProvider {
    pub fn from_config(cfg: &TtsRuntimeConfig) -> Option<Self> {
        if !cfg.can_use_api() {
            return None;
        }
        Some(Self {
            endpoint: cfg.resolved_speech_endpoint()?,
            model: cfg.effective_model().unwrap_or_default().to_owned(),
            api_key: cfg.api_key.clone(),
            is_local: cfg.is_local_endpoint(),
            cache_dir: cfg.cache_dir.clone(),
        })
    }

    pub fn cache_key(&self, req: &TtsRequest<'_>, voice: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.model.as_bytes());
        hasher.update(b"|");
        hasher.update(voice.as_bytes());
        hasher.update(b"|");
        hasher.update(format!("{:.2}", req.rate.clamp(0.5, 2.0)).as_bytes());
        hasher.update(b"|");
        hasher.update(req.text.trim().as_bytes());
        let digest = hasher.finalize();
        let mut hex = String::with_capacity(64);
        for b in digest {
            use std::fmt::Write as _;
            let _ = write!(&mut hex, "{b:02x}");
        }
        hex
    }
}

impl TtsProvider for OpenAiCompatibleTtsProvider {
    fn label(&self) -> &'static str {
        if self.is_local {
            "本地神经语音服务"
        } else {
            "合规云端神经语音"
        }
    }

    fn synthesize(&self, req: &TtsRequest<'_>) -> Result<SynthAudio> {
        let text = req.text.trim();
        ensure!(!text.is_empty(), "待朗读文本为空");
        let opt = voice_by_id(req.voice);
        let speed = req.rate.clamp(0.5, 2.0);
        let cache_path = self
            .cache_dir
            .as_ref()
            .map(|dir| dir.join(format!("{}.mp3", self.cache_key(req, opt.openai_voice))));

        if let Some(path) = &cache_path
            && let Ok(cached) = fs::read(path)
            && cached.len() > 128
        {
            return Ok(SynthAudio::Mp3(cached));
        }

        let _ = rustls::crypto::ring::default_provider().install_default();
        let client = reqwest::blocking::Client::builder()
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(24))
            .user_agent("GlowReading/2.0")
            .build()
            .map_err(|e| anyhow!("无法初始化语音客户端：{e}"))?;

        let mut payload = json!({
            "input": text,
            "voice": opt.openai_voice,
            "speed": speed,
            "response_format": "mp3"
        });
        // 默认模型不再写死：调用方没填模型时不发 `model` 字段，由兼容服务端决定。
        if let Some(model) = (!self.model.trim().is_empty()).then_some(self.model.as_str()) {
            payload["model"] = json!(model);
        }
        let mut builder = client.post(&self.endpoint).json(&payload);
        if !self.api_key.is_empty() {
            builder = builder.bearer_auth(&self.api_key);
        }
        let resp = builder
            .send()
            .map_err(|e| anyhow!("合规语音接口连接失败：{e}"))?;
        if !resp.status().is_success() {
            return Err(SpeechHttpStatusError(resp.status().as_u16()).into());
        }
        let bytes = resp
            .bytes()
            .map_err(|e| anyhow!("读取语音音频流失败：{e}"))?
            .to_vec();
        ensure!(bytes.len() > 128, "语音接口未返回有效音频数据");

        if let Some(path) = &cache_path {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::write(path, &bytes);
        }
        Ok(SynthAudio::Mp3(bytes))
    }
}

/// 100% offline zero-cost native OS speech synthesis fallback.
pub struct SystemNativeTtsProvider;

impl TtsProvider for SystemNativeTtsProvider {
    fn label(&self) -> &'static str {
        "本机离线系统语音"
    }

    fn synthesize(&self, req: &TtsRequest<'_>) -> Result<SynthAudio> {
        synthesize_system_native(req.text, req.rate)
    }
}

pub fn synthesize_with_providers(
    req: &TtsRequest<'_>,
    primary: Option<&dyn TtsProvider>,
    fallback: &dyn TtsProvider,
) -> Result<(SynthAudio, &'static str)> {
    if let Some(p) = primary {
        match p.synthesize(req) {
            Ok(audio) => return Ok((audio, p.label())),
            Err(primary_err) => {
                if let Ok(audio) = fallback.synthesize(req) {
                    return Ok((audio, fallback.label()));
                }
                return Err(primary_err);
            }
        }
    }
    let audio = fallback.synthesize(req)?;
    Ok((audio, fallback.label()))
}

/// 一次合成实际用的引擎与是否因为云端整体不可用（401 / 404）而落到了系统语音。
#[derive(Debug)]
pub struct SynthResult {
    pub audio: SynthAudio,
    pub engine_label: &'static str,
    /// `true` 表示这次是 401 / 404 触发的自动落系统语音；调用方应把后续段落也钉在系统语音上。
    pub fell_back_to_system: bool,
}

fn is_system_fallback_error(err: &anyhow::Error) -> bool {
    err.downcast_ref::<SpeechHttpStatusError>()
        .is_some_and(|status| should_fall_back_to_system(status.0))
}

/// 与 [`synthesize_with_config`] 同一条降级链，但允许注入兜底 provider（单测用）并报告是否发生了 401 / 404 降级。
pub fn synthesize_with_config_and_fallback(
    cfg: &TtsRuntimeConfig,
    text: &str,
    voice: &str,
    rate: f32,
    fallback: &dyn TtsProvider,
) -> Result<SynthResult> {
    let req = TtsRequest { text, voice, rate };
    if cfg.provider == "system" {
        let audio = fallback.synthesize(&req)?;
        return Ok(SynthResult {
            audio,
            engine_label: fallback.label(),
            fell_back_to_system: false,
        });
    }
    let api_provider = OpenAiCompatibleTtsProvider::from_config(cfg);
    if cfg.provider == "openai_compatible" {
        let Some(api) = api_provider else {
            return Err(if cfg.is_openai_host() && cfg.effective_model().is_none() {
                anyhow!(
                    "OpenAI 官方语音端点没有默认模型（tts-1 系列 2027-01-06 关停）：在「偏好设置 → 听书语音」填写模型名，或改用纯离线系统语音"
                )
            } else {
                anyhow!(
                    "尚未配置合规语音接口（在「偏好设置 → 听书语音」填写本地或云端语音服务地址）"
                )
            });
        };
        match api.synthesize(&req) {
            Ok(audio) => {
                return Ok(SynthResult {
                    audio,
                    engine_label: api.label(),
                    fell_back_to_system: false,
                });
            }
            // 401 / 404：整条云端轨道不可用 → 自动落系统语音（不静默，调用方提示一次）。
            Err(err) if is_system_fallback_error(&err) => {
                let audio = fallback.synthesize(&req)?;
                return Ok(SynthResult {
                    audio,
                    engine_label: fallback.label(),
                    fell_back_to_system: true,
                });
            }
            Err(err) => return Err(err),
        }
    }
    // auto：优先云端 / 本地 API；任何失败都落系统语音，其中 401 / 404 报告出来以便把后续段落钉在系统语音上。
    if let Some(api) = api_provider {
        match api.synthesize(&req) {
            Ok(audio) => {
                return Ok(SynthResult {
                    audio,
                    engine_label: api.label(),
                    fell_back_to_system: false,
                });
            }
            Err(err) => {
                let fell_back_to_system = is_system_fallback_error(&err);
                if let Ok(audio) = fallback.synthesize(&req) {
                    return Ok(SynthResult {
                        audio,
                        engine_label: fallback.label(),
                        fell_back_to_system,
                    });
                }
                return Err(err);
            }
        }
    }
    let audio = fallback.synthesize(&req)?;
    Ok(SynthResult {
        audio,
        engine_label: fallback.label(),
        fell_back_to_system: false,
    })
}

/// 听书与电台共用的合成入口（系统兜底固定为本机原生语音）。
pub fn synthesize_with_config_detailed(
    cfg: &TtsRuntimeConfig,
    text: &str,
    voice: &str,
    rate: f32,
) -> Result<SynthResult> {
    synthesize_with_config_and_fallback(cfg, text, voice, rate, &SystemNativeTtsProvider)
}

pub fn synthesize_with_config(
    cfg: &TtsRuntimeConfig,
    text: &str,
    voice: &str,
    rate: f32,
) -> Result<(SynthAudio, &'static str)> {
    synthesize_with_config_detailed(cfg, text, voice, rate).map(|r| (r.audio, r.engine_label))
}

pub fn synthesize_for_radio(
    cfg: &TtsRuntimeConfig,
    text: &str,
    voice: &str,
    rate: f32,
) -> Result<(SynthAudio, &'static str)> {
    synthesize_with_config(cfg, text, voice, rate)
}

#[cfg(target_os = "windows")]
fn synthesize_system_native(text: &str, rate: f32) -> Result<SynthAudio> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let wav_path =
        std::env::temp_dir().join(format!("glow-tts-{}-{stamp}.wav", std::process::id()));
    let sapi_rate = (((rate - 1.0) * 6.0).round() as i32).clamp(-6, 6);
    let script = r#"
Add-Type -AssemblyName System.Speech
$synth = New-Object System.Speech.Synthesis.SpeechSynthesizer
$synth.Rate = [int]$env:GLOW_TTS_RATE
$synth.SetOutputToWaveFile($env:GLOW_TTS_WAV)
$synth.Speak($env:GLOW_TTS_TEXT)
$synth.Dispose()
"#;
    let status = std::process::Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("GLOW_TTS_RATE", sapi_rate.to_string())
        .env("GLOW_TTS_WAV", &wav_path)
        .env("GLOW_TTS_TEXT", text)
        .status();
    let bytes_res = status.map_err(anyhow::Error::from).and_then(|st| {
        if !st.success() {
            Err(anyhow!("Windows 本机离线语音合成不可用"))
        } else {
            fs::read(&wav_path).map_err(anyhow::Error::from)
        }
    });
    let _ = fs::remove_file(&wav_path);
    let bytes = bytes_res?;
    ensure!(bytes.len() >= 64, "本机离线语音未生成有效音频");
    Ok(SynthAudio::Wav(bytes))
}

#[cfg(target_os = "macos")]
fn synthesize_system_native(text: &str, rate: f32) -> Result<SynthAudio> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let aiff_path =
        std::env::temp_dir().join(format!("glow-tts-{}-{stamp}.aiff", std::process::id()));
    let wav_path =
        std::env::temp_dir().join(format!("glow-tts-{}-{stamp}.wav", std::process::id()));
    let wpm = (180.0 * rate.clamp(0.5, 2.0)).round() as u32;
    let say_ok = std::process::Command::new("say")
        .args(["-r", &wpm.to_string(), "-o"])
        .arg(&aiff_path)
        .arg(text)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    let convert_ok = say_ok
        && std::process::Command::new("afconvert")
            .args(["-f", "WAVE", "-d", "LEI16"])
            .arg(&aiff_path)
            .arg(&wav_path)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
    let bytes = if convert_ok {
        fs::read(&wav_path).ok()
    } else {
        None
    };
    let _ = fs::remove_file(&aiff_path);
    let _ = fs::remove_file(&wav_path);
    let bytes = bytes.ok_or_else(|| anyhow!("macOS 本机离线语音合成不可用"))?;
    ensure!(bytes.len() >= 64, "本机离线语音未生成有效音频");
    Ok(SynthAudio::Wav(bytes))
}

#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
fn synthesize_system_native(text: &str, rate: f32) -> Result<SynthAudio> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let wav_path =
        std::env::temp_dir().join(format!("glow-tts-{}-{stamp}.wav", std::process::id()));
    let wpm = (165.0 * rate.clamp(0.5, 2.0)).round() as u32;
    let mut synthesized = false;
    for bin in ["espeak-ng", "espeak"] {
        if let Ok(st) = std::process::Command::new(bin)
            .args(["-s", &wpm.to_string(), "-w"])
            .arg(&wav_path)
            .arg(text)
            .status()
            && st.success()
        {
            synthesized = true;
            break;
        }
    }
    let bytes = if synthesized {
        fs::read(&wav_path).ok()
    } else {
        None
    };
    let _ = fs::remove_file(&wav_path);
    let bytes = bytes.ok_or_else(|| {
        anyhow!("未检测到本机离线语音引擎（Linux 可安装 espeak-ng，或在设置中配置合规云端/本地语音服务）")
    })?;
    ensure!(bytes.len() >= 64, "本机离线语音未生成有效音频");
    Ok(SynthAudio::Wav(bytes))
}

pub use crate::segment::{TtsSegment, TtsSegmentKind, plan_segments};

#[cfg(test)]
mod tests {
    use super::*;

    struct FailingProvider;
    impl TtsProvider for FailingProvider {
        fn label(&self) -> &'static str {
            "failing-cloud"
        }
        fn synthesize(&self, _req: &TtsRequest<'_>) -> Result<SynthAudio> {
            Err(anyhow!("network offline"))
        }
    }

    struct StubOfflineProvider;
    impl TtsProvider for StubOfflineProvider {
        fn label(&self) -> &'static str {
            "offline-stub"
        }
        fn synthesize(&self, _req: &TtsRequest<'_>) -> Result<SynthAudio> {
            Ok(SynthAudio::Wav(vec![0u8; 128]))
        }
    }

    #[test]
    fn rate_string_and_voice_lookup_are_well_formed() {
        assert_eq!(format_rate_percent(1.0), "+0%");
        assert_eq!(format_rate_percent(1.25), "+25%");
        assert_eq!(format_rate_percent(0.75), "-25%");
        assert_eq!(voice_by_id("zh-CN-YunxiNeural").label, "云希");
        assert_eq!(voice_by_id("onyx").label, "云希");
        assert_eq!(voice_by_id("unknown-voice").id, "zh-CN-XiaoxiaoNeural");
    }

    #[test]
    fn provider_fallback_and_endpoint_resolution_and_disk_cache_work() {
        let req = TtsRequest {
            text: "今晚慢慢来，不必着急。",
            voice: "zh-CN-XiaoxiaoNeural",
            rate: 1.0,
        };
        let (audio, label) =
            synthesize_with_providers(&req, Some(&FailingProvider), &StubOfflineProvider).unwrap();
        assert_eq!(label, "offline-stub");
        assert!(matches!(audio, SynthAudio::Wav(_)));

        let dir = tempfile::tempdir().unwrap();
        let cfg = TtsRuntimeConfig {
            provider: "auto".into(),
            api_base_url: "http://127.0.0.1:8880/v1".into(),
            model: "kokoro".into(),
            api_key: String::new(),
            cache_dir: Some(dir.path().to_path_buf()),
        };
        assert_eq!(
            cfg.resolved_speech_endpoint().as_deref(),
            Some("http://127.0.0.1:8880/v1/audio/speech")
        );
        let provider = OpenAiCompatibleTtsProvider::from_config(&cfg).unwrap();
        assert_eq!(provider.label(), "本地神经语音服务");

        // Pre-populate disk cache and verify cache hit returns without hitting network
        let key = provider.cache_key(&req, voice_by_id(req.voice).openai_voice);
        let fake_mp3 = vec![0xFFu8; 256];
        fs::write(dir.path().join(format!("{key}.mp3")), &fake_mp3).unwrap();
        let cached = provider.synthesize(&req).unwrap();
        match cached {
            SynthAudio::Mp3(bytes) => assert_eq!(bytes, fake_mp3),
            SynthAudio::Wav(_) => panic!("expected cached mp3"),
        }
    }

    #[test]
    fn cache_stats_and_clear_cache_round_trip() {
        assert_eq!(provider_label("auto"), "自动双轨");
        assert_eq!(provider_label("system"), "纯离线系统语音");
        assert_eq!(provider_label("openai_compatible"), "神经语音 API");
        let (badge, detail) = detect_local_engine_hint();
        assert!(!badge.is_empty() && !detail.is_empty());

        let dir = tempfile::tempdir().unwrap();
        assert_eq!(cache_stats(dir.path()), (0, 0));
        let cache_dir = dir.path().join("tts_cache");
        fs::create_dir_all(&cache_dir).unwrap();
        fs::write(cache_dir.join("seg1.mp3"), vec![1u8; 512]).unwrap();
        fs::write(cache_dir.join("seg2.mp3"), vec![2u8; 1024]).unwrap();

        assert_eq!(cache_stats(dir.path()), (2, 1536));
        assert_eq!(clear_cache(dir.path()).unwrap(), 2);
        assert_eq!(cache_stats(dir.path()), (0, 0));
    }

    /// `crate::tts::plan_segments` 是历史公共路径，实现已搬到不受 feature 门控的
    /// `crate::segment`，这里固定住重导出。
    #[test]
    fn tts_re_exports_the_segment_planner() {
        let segments = crate::tts::plan_segments("今晚慢慢来，不必着急。明天再说吧。", 60);
        assert_eq!(
            segments.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(),
            vec!["今晚慢慢来，不必着急。", "明天再说吧。"]
        );
        assert!(
            segments
                .iter()
                .all(|s| s.kind == crate::tts::TtsSegmentKind::Sentence)
        );
    }

    fn stub_status_server(status: u16) -> (String, std::thread::JoinHandle<()>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                use std::io::{Read, Write};
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = [0u8; 8192];
                let _ = stream.read(&mut buf);
                let body = "{\"error\":{\"message\":\"stub\"}}";
                let resp = format!(
                    "HTTP/1.1 {status} Stub\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.flush();
            }
        });
        (format!("http://{addr}/v1"), handle)
    }

    fn stub_ok_server() -> (
        String,
        std::sync::mpsc::Receiver<String>,
        std::thread::JoinHandle<()>,
    ) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let handle = std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                use std::io::{Read, Write};
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") && head.len() < 16 * 1024 {
                    match stream.read(&mut byte) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => head.push(byte[0]),
                    }
                }
                let header = String::from_utf8_lossy(&head).to_ascii_lowercase();
                let content_len = header
                    .lines()
                    .find_map(|line| line.strip_prefix("content-length:"))
                    .and_then(|v| v.trim().parse::<usize>().ok())
                    .unwrap_or(0);
                let mut body = vec![0u8; content_len];
                let _ = stream.read_exact(&mut body);
                let _ = tx.send(String::from_utf8_lossy(&body).into_owned());
                let audio = vec![0xFFu8; 256];
                let resp_head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: audio/mpeg\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    audio.len()
                );
                let _ = stream.write_all(resp_head.as_bytes());
                let _ = stream.write_all(&audio);
                let _ = stream.flush();
            }
        });
        (format!("http://{addr}/v1"), rx, handle)
    }

    #[test]
    fn default_model_is_not_hardcoded_to_tts_1() {
        let cfg = TtsRuntimeConfig::default();
        assert_eq!(cfg.model, "");
        assert!(cfg.effective_model().is_none());

        // 新库的 TtsSettings 默认也不写死模型；from_store 原样保留空串。
        let defaults = TtsSettings::default();
        assert_eq!(defaults.model, "");
        let dir = tempfile::tempdir().unwrap();
        let tts = TtsSettings {
            api_base_url: "http://127.0.0.1:8880/v1".into(),
            ..Default::default()
        };
        let cfg = TtsRuntimeConfig::from_store(
            &tts,
            &AiSettings::default(),
            &LocalSecrets::default(),
            dir.path(),
        );
        assert_eq!(cfg.model, "");
        assert!(cfg.effective_model().is_none());
        let tts = TtsSettings {
            model: "kokoro".into(),
            ..tts
        };
        let cfg = TtsRuntimeConfig::from_store(
            &tts,
            &AiSettings::default(),
            &LocalSecrets::default(),
            dir.path(),
        );
        assert_eq!(cfg.effective_model(), Some("kokoro"));
    }

    #[test]
    fn openai_host_gets_the_shutdown_date_hint_and_other_hosts_do_not() {
        let openai = TtsRuntimeConfig {
            api_base_url: "https://api.openai.com/v1".into(),
            model: "tts-1".into(),
            api_key: "sk-test".into(),
            ..Default::default()
        };
        assert!(openai.is_openai_host());
        let zh = openai
            .openai_retirement_hint(false)
            .expect("OpenAI host hint");
        let en = openai
            .openai_retirement_hint(true)
            .expect("OpenAI host hint");
        assert!(zh.contains("2027-01-06"), "{zh}");
        assert!(en.contains("2027-01-06"), "{en}");
        assert!(en.contains("tts-1"));
        assert_eq!(zh, openai_retirement_hint_text(false));

        // 自建 Kokoro-FastAPI 也常用 tts-1 作模型名：只有 api.openai.com 才提示。
        let kokoro = TtsRuntimeConfig {
            api_base_url: "http://127.0.0.1:8880/v1".into(),
            model: "tts-1".into(),
            ..Default::default()
        };
        assert!(!kokoro.is_openai_host());
        assert!(kokoro.openai_retirement_hint(false).is_none());
        assert!(kokoro.openai_retirement_hint(true).is_none());
        assert!(is_openai_speech_endpoint("https://API.OpenAI.com/v1"));
        assert!(!is_openai_speech_endpoint(
            "https://api.openai.com.evil.example/v1"
        ));
    }

    #[test]
    fn openai_host_without_explicit_model_refuses_the_api_instead_of_sending_tts_1() {
        let cfg = TtsRuntimeConfig {
            api_base_url: "https://api.openai.com/v1".into(),
            api_key: "sk-test".into(),
            ..Default::default()
        };
        assert!(cfg.effective_model().is_none());
        assert!(!cfg.can_use_api());
        assert!(OpenAiCompatibleTtsProvider::from_config(&cfg).is_none());
        // 自动双轨：没有显式模型就不调 OpenAI，直接落本机离线系统语音。
        let auto = synthesize_with_config_and_fallback(
            &cfg,
            "你好",
            "zh-CN-XiaoxiaoNeural",
            1.0,
            &StubOfflineProvider,
        )
        .expect("auto track falls back to the offline voice");
        assert_eq!(auto.engine_label, "offline-stub");
        assert!(!auto.fell_back_to_system);
        // 显式要求神经语音 API 轨道：报错里写明关停日期，而不是静默发 tts-1。
        let explicit_track = TtsRuntimeConfig {
            provider: "openai_compatible".into(),
            ..cfg.clone()
        };
        let err = synthesize_with_config_and_fallback(
            &explicit_track,
            "你好",
            "zh-CN-XiaoxiaoNeural",
            1.0,
            &StubOfflineProvider,
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("2027-01-06"), "{err}");
        assert!(err.contains("tts-1"), "{err}");

        // 显式填了模型（如旧配置里的 tts-1）才走 API，并仍提示关停日期。
        let explicit = TtsRuntimeConfig {
            model: "tts-1".into(),
            ..cfg
        };
        assert!(explicit.can_use_api());
        assert!(OpenAiCompatibleTtsProvider::from_config(&explicit).is_some());
        assert!(explicit.openai_retirement_hint(false).is_some());
    }

    #[test]
    fn cloud_voice_discloses_synthesized_speech_and_offline_voice_does_not() {
        assert_eq!(
            cloud_voice_disclosure(false),
            "这是合成语音，不是真人录音。"
        );
        assert_eq!(
            cloud_voice_disclosure(true),
            "This is synthesized speech, not a human recording."
        );
        let cloud = TtsRuntimeConfig {
            provider: "auto".into(),
            api_base_url: "https://api.openai.com/v1".into(),
            model: "gpt-4o-mini-tts".into(),
            api_key: "sk-test".into(),
            cache_dir: None,
        };
        assert!(cloud.uses_cloud_voice());
        let local = TtsRuntimeConfig {
            api_base_url: "http://127.0.0.1:8880/v1".into(),
            ..cloud.clone()
        };
        assert!(local.can_use_api());
        assert!(!local.uses_cloud_voice(), "本地 Kokoro 不算云端音色");
        let system = TtsRuntimeConfig {
            provider: "system".into(),
            ..cloud.clone()
        };
        assert!(!system.uses_cloud_voice(), "纯离线系统语音不披露");
        let unconfigured = TtsRuntimeConfig::default();
        assert!(!unconfigured.uses_cloud_voice());
    }

    #[test]
    fn empty_model_is_not_sent_on_the_wire() {
        let (base, body_rx, handle) = stub_ok_server();
        let cfg = TtsRuntimeConfig {
            provider: "openai_compatible".into(),
            api_base_url: base,
            model: String::new(),
            api_key: String::new(),
            cache_dir: None,
        };
        let out = synthesize_with_config_and_fallback(
            &cfg,
            "今晚慢慢来",
            "zh-CN-XiaoxiaoNeural",
            1.0,
            &StubOfflineProvider,
        )
        .unwrap();
        assert_eq!(out.engine_label, "本地神经语音服务");
        assert!(!out.fell_back_to_system);
        let body = body_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(!body.contains("\"model\""), "默认模型不再写死：{body}");
        assert!(body.contains("\"input\":\"今晚慢慢来\""), "{body}");
        let _ = handle.join();
    }

    #[test]
    fn openai_compatible_track_falls_back_to_system_only_on_401_and_404() {
        assert!(should_fall_back_to_system(401));
        assert!(should_fall_back_to_system(404));
        assert!(!should_fall_back_to_system(400));
        assert!(!should_fall_back_to_system(429));
        assert!(!should_fall_back_to_system(500));
        assert!(!should_fall_back_to_system(503));

        for status in [401u16, 404] {
            let (base, handle) = stub_status_server(status);
            let cfg = TtsRuntimeConfig {
                provider: "openai_compatible".into(),
                api_base_url: base,
                model: "tts-1".into(),
                api_key: "sk-test".into(),
                cache_dir: None,
            };
            let out = synthesize_with_config_and_fallback(
                &cfg,
                "你好",
                "zh-CN-XiaoxiaoNeural",
                1.0,
                &StubOfflineProvider,
            )
            .expect("401/404 must fall back to the system voice");
            assert_eq!(out.engine_label, "offline-stub");
            assert!(
                out.fell_back_to_system,
                "status {status} must report fallback"
            );
            let _ = handle.join();
        }

        // 其它错误（500）在显式 openai_compatible 轨道仍报错，不假装成功；auto 轨道照旧兜底但不钉死系统语音。
        let (base, handle) = stub_status_server(500);
        let explicit = TtsRuntimeConfig {
            provider: "openai_compatible".into(),
            api_base_url: base.clone(),
            model: "tts-1".into(),
            api_key: "sk-test".into(),
            cache_dir: None,
        };
        let err = synthesize_with_config_and_fallback(
            &explicit,
            "你好",
            "zh-CN-XiaoxiaoNeural",
            1.0,
            &StubOfflineProvider,
        )
        .unwrap_err();
        assert_eq!(
            err.downcast_ref::<SpeechHttpStatusError>(),
            Some(&SpeechHttpStatusError(500))
        );
        let _ = handle.join();

        let (base, handle) = stub_status_server(401);
        let auto = TtsRuntimeConfig {
            provider: "auto".into(),
            api_base_url: base,
            model: "tts-1".into(),
            api_key: "sk-test".into(),
            cache_dir: None,
        };
        let out = synthesize_with_config_and_fallback(
            &auto,
            "你好",
            "zh-CN-XiaoxiaoNeural",
            1.0,
            &StubOfflineProvider,
        )
        .unwrap();
        assert_eq!(out.engine_label, "offline-stub");
        assert!(out.fell_back_to_system);
        let _ = handle.join();
    }
}
