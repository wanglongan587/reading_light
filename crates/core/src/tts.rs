use crate::{AiSettings, LocalSecrets, TtsSettings};
use anyhow::{Result, anyhow, ensure};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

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
            model: "tts-1".into(),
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
        let model = if tts.model.trim().is_empty() {
            "tts-1".to_owned()
        } else {
            tts.model.trim().to_owned()
        };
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
        let lower = self.api_base_url.trim().to_ascii_lowercase();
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

    pub fn can_use_api(&self) -> bool {
        self.resolved_speech_endpoint().is_some()
            && (!self.api_key.is_empty() || self.is_local_endpoint())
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
            model: cfg.model.clone(),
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

        let payload = json!({
            "model": self.model,
            "input": text,
            "voice": opt.openai_voice,
            "speed": speed,
            "response_format": "mp3"
        });
        let mut builder = client.post(&self.endpoint).json(&payload);
        if !self.api_key.is_empty() {
            builder = builder.bearer_auth(&self.api_key);
        }
        let resp = builder
            .send()
            .map_err(|e| anyhow!("合规语音接口连接失败：{e}"))?;
        if !resp.status().is_success() {
            return Err(anyhow!("语音服务返回状态码 {}", resp.status().as_u16()));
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

pub fn synthesize_with_config(
    cfg: &TtsRuntimeConfig,
    text: &str,
    voice: &str,
    rate: f32,
) -> Result<(SynthAudio, &'static str)> {
    let req = TtsRequest { text, voice, rate };
    let system = SystemNativeTtsProvider;
    if cfg.provider == "system" {
        return synthesize_with_providers(&req, None, &system);
    }
    let api_provider = OpenAiCompatibleTtsProvider::from_config(cfg);
    if cfg.provider == "openai_compatible" {
        let Some(api) = api_provider else {
            return Err(anyhow!(
                "尚未配置合规语音接口（请在「偏好设置 → 听书语音」填写本地或云端语音服务地址）"
            ));
        };
        return api.synthesize(&req).map(|a| (a, api.label()));
    }
    synthesize_with_providers(
        &req,
        api_provider.as_ref().map(|p| p as &dyn TtsProvider),
        &system,
    )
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

/// Role of a planned unit. Chosen from the last meaningful character of the segment, so a
/// merged short fragment keeps the kind of the punctuation it ends with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TtsSegmentKind {
    /// Ends at sentence-final punctuation (`。！？；…` / `.!?;`), possibly followed by
    /// closing quotes, brackets and whitespace that belong to the same sentence.
    Sentence,
    /// Ends at a soft pause (`，`, `、`, `,`) because the sentence exceeded `max_chars`.
    Clause,
    /// Has no terminal punctuation: a hard split at `max_chars`, an unterminated tail,
    /// or whitespace-only leftover text.
    Remainder,
}

/// One speakable unit produced by [`plan_segments`].
///
/// `char_start` / `char_end` are **character** indices (not bytes, not UTF-16) into the
/// original text, with `char_end` exclusive. `text` is the exact original slice, so
/// concatenating every segment in order restores the input character for character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TtsSegment {
    pub text: String,
    pub char_start: usize,
    pub char_end: usize,
    pub kind: TtsSegmentKind,
}

/// Segments with fewer non-whitespace characters than this are merged into a neighbour.
const MIN_SEGMENT_CHARS: usize = 6;

/// Western abbreviations whose trailing period must never end a sentence.
const ABBREVIATIONS: &[&str] = &[
    "mr", "mrs", "ms", "dr", "prof", "st", "vs", "etc", "no", "fig", "jr", "sr", "inc", "ltd",
    "co", "approx", "dept", "est", "al", "cf",
];

/// Quote / bracket pairs that suppress splitting while they stay open.
const DELIMITER_PAIRS: &[(char, char)] = &[
    ('「', '」'),
    ('『', '』'),
    ('“', '”'),
    ('‘', '’'),
    ('（', '）'),
    ('(', ')'),
    ('《', '》'),
    ('〈', '〉'),
    ('【', '】'),
    ('[', ']'),
];

fn is_cjk_sentence_end(c: char) -> bool {
    matches!(c, '。' | '！' | '？' | '；')
}

fn is_western_sentence_end(c: char) -> bool {
    matches!(c, '.' | '!' | '?' | ';')
}

fn is_soft_break(c: char) -> bool {
    matches!(c, '，' | '、' | ',')
}

fn is_closing_delimiter(c: char) -> bool {
    DELIMITER_PAIRS.iter().any(|(_, close)| *close == c) || c == '"'
}

fn opener_for(closer: char) -> Option<char> {
    DELIMITER_PAIRS
        .iter()
        .find(|(_, close)| *close == closer)
        .map(|(open, _)| *open)
}

fn is_opening_delimiter(c: char) -> bool {
    DELIMITER_PAIRS.iter().any(|(open, _)| *open == c)
}

fn is_ellipsis_char(c: char) -> bool {
    c == '.' || c == '…'
}

/// `i` belongs to a run of two or more `.` / `…` characters, i.e. an ellipsis that must
/// never be read as a sentence end. A lone `…` still counts as a sentence end.
fn in_ellipsis_run(chars: &[char], i: usize) -> bool {
    (i > 0 && is_ellipsis_char(chars[i - 1]))
        || chars.get(i + 1).is_some_and(|&c| is_ellipsis_char(c))
}

/// Western terminators only end a sentence when nothing word-like follows directly.
fn next_allows_terminator(chars: &[char], i: usize) -> bool {
    match chars.get(i + 1) {
        None => true,
        Some(&c) => {
            c.is_whitespace()
                || is_closing_delimiter(c)
                || is_western_sentence_end(c)
                || is_cjk_sentence_end(c)
                || c == '…'
        }
    }
}

/// The period at `i` closes an abbreviation (`Mr.`, `etc.`) or an initial (`U.S.`, `e.g.`).
fn is_abbreviation(chars: &[char], i: usize) -> bool {
    let mut start = i;
    while start > 0 && chars[start - 1].is_ascii_alphabetic() {
        start -= 1;
    }
    let len = i - start;
    if len == 0 {
        return false;
    }
    if len == 1 {
        return true;
    }
    let token: String = chars[start..i]
        .iter()
        .collect::<String>()
        .to_ascii_lowercase();
    ABBREVIATIONS.contains(&token.as_str())
}

fn is_sentence_boundary(chars: &[char], depths: &[usize], i: usize) -> bool {
    if depths[i] > 0 {
        return false;
    }
    let c = chars[i];
    if c == '…' {
        return !in_ellipsis_run(chars, i);
    }
    if is_cjk_sentence_end(c) {
        return true;
    }
    if !is_western_sentence_end(c) || !next_allows_terminator(chars, i) {
        return false;
    }
    if c == '.' {
        if in_ellipsis_run(chars, i) {
            return false;
        }
        let decimal = i > 0
            && chars[i - 1].is_ascii_digit()
            && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit());
        if decimal || is_abbreviation(chars, i) {
            return false;
        }
    }
    true
}

/// `depths[i]` is the number of still-open quotes / brackets in front of index `i`.
/// A straight double quote is only honoured when the text contains an even number of them,
/// so a stray `"` cannot silence sentence splitting for the rest of the text.
fn delimiter_depths(chars: &[char]) -> Vec<usize> {
    let balanced_double_quotes = chars.iter().filter(|c| **c == '"').count() % 2 == 0;
    let mut depths = Vec::with_capacity(chars.len());
    let mut stack: Vec<char> = Vec::new();
    let mut double_quote_open = false;
    for &c in chars {
        depths.push(stack.len() + usize::from(double_quote_open));
        if c == '"' {
            if balanced_double_quotes {
                double_quote_open = !double_quote_open;
            }
        } else if is_opening_delimiter(c) {
            stack.push(c);
        } else if let Some(open) = opener_for(c)
            && let Some(pos) = stack.iter().rposition(|&o| o == open)
        {
            stack.remove(pos);
        }
    }
    depths
}

/// Extend a boundary forward over repeated terminators, closing quotes / brackets and
/// whitespace, so the next segment starts on readable text.
fn absorb_terminator(chars: &[char], from: usize, limit: usize) -> usize {
    let mut end = from;
    while end < limit {
        let c = chars[end];
        if is_cjk_sentence_end(c)
            || is_western_sentence_end(c)
            || c == '…'
            || is_closing_delimiter(c)
            || c.is_whitespace()
        {
            end += 1;
        } else {
            break;
        }
    }
    end
}

fn content_chars(prefix: &[usize], start: usize, end: usize) -> usize {
    prefix[end] - prefix[start]
}

/// Cut `[start, end)` into pieces no longer than `limit` non-whitespace characters,
/// preferring soft pauses (`，、,`) outside quotes, then whitespace, then a hard cut.
fn split_overlong(
    chars: &[char],
    depths: &[usize],
    prefix: &[usize],
    start: usize,
    end: usize,
    limit: usize,
) -> Vec<(usize, usize)> {
    let mut pieces: Vec<(usize, usize)> = Vec::new();
    let mut from = start;
    while content_chars(prefix, from, end) > limit {
        let mut soft_best: Option<usize> = None;
        let mut soft_any: Option<usize> = None;
        let mut whitespace_cut: Option<usize> = None;
        let mut idx = from;
        while idx < end && content_chars(prefix, from, idx + 1) <= limit {
            if chars[idx].is_whitespace() {
                whitespace_cut = Some(idx + 1);
            } else if depths[idx] == 0 && is_soft_break(chars[idx]) {
                soft_any = Some(idx + 1);
                if content_chars(prefix, idx + 1, end) >= MIN_SEGMENT_CHARS {
                    soft_best = Some(idx + 1);
                }
            }
            idx += 1;
        }
        let cut = soft_best
            .or(soft_any)
            .or(whitespace_cut)
            .unwrap_or(idx)
            .max(from + 1)
            .min(end);
        let mut piece_end = cut;
        while piece_end < end && chars[piece_end].is_whitespace() {
            piece_end += 1;
        }
        pieces.push((from, piece_end));
        from = piece_end;
    }
    pieces.push((from, end));

    let mut merged: Vec<(usize, usize)> = Vec::with_capacity(pieces.len());
    for (idx, &(piece_start, piece_end)) in pieces.iter().enumerate() {
        let short = idx > 0 && content_chars(prefix, piece_start, piece_end) < MIN_SEGMENT_CHARS;
        if short && let Some(last) = merged.last_mut() {
            last.1 = piece_end;
        } else {
            merged.push((piece_start, piece_end));
        }
    }
    merged
}

fn classify(chars: &[char], start: usize, end: usize) -> TtsSegmentKind {
    let mut i = end;
    while i > start && (chars[i - 1].is_whitespace() || is_closing_delimiter(chars[i - 1])) {
        i -= 1;
    }
    if i == start {
        return TtsSegmentKind::Remainder;
    }
    let c = chars[i - 1];
    if is_cjk_sentence_end(c) || is_western_sentence_end(c) || c == '…' {
        TtsSegmentKind::Sentence
    } else if is_soft_break(c) {
        TtsSegmentKind::Clause
    } else {
        TtsSegmentKind::Remainder
    }
}

/// Plan speakable units for sentence-level highlighting and click-to-seek.
///
/// The whole input is covered by contiguous segments, so concatenating `text` in order
/// restores the original string exactly (whitespace and newlines included). Offsets are
/// character indices, never byte offsets, so no segment can split a multi-byte character.
///
/// `max_chars` bounds the non-whitespace length of a segment; it is clamped to
/// [`MIN_SEGMENT_CHARS`] so an overlong sentence split at `，、,` can never produce a
/// fragment shorter than the minimum segment length. The tail of a hard split may be
/// merged back into the previous piece, which can exceed `max_chars` slightly.
pub fn plan_segments(text: &str, max_chars: usize) -> Vec<TtsSegment> {
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len();
    if total == 0 {
        return Vec::new();
    }
    let limit = max_chars.max(MIN_SEGMENT_CHARS);
    let depths = delimiter_depths(&chars);
    let mut prefix = Vec::with_capacity(total + 1);
    prefix.push(0usize);
    let mut running = 0usize;
    for c in &chars {
        running += usize::from(!c.is_whitespace());
        prefix.push(running);
    }

    // 1. Sentence boundaries, never inside quotes / brackets.
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < total {
        if is_sentence_boundary(&chars, &depths, i) {
            let end = absorb_terminator(&chars, i + 1, total);
            ranges.push((start, end));
            start = end;
            i = end;
        } else {
            i += 1;
        }
    }
    if start < total {
        ranges.push((start, total));
    }

    // 2. Merge fragments shorter than MIN_SEGMENT_CHARS into a neighbour.
    let mut merged: Vec<(usize, usize)> = Vec::with_capacity(ranges.len());
    let mut idx = 0usize;
    while idx < ranges.len() {
        let (range_start, mut range_end) = ranges[idx];
        while content_chars(&prefix, range_start, range_end) < MIN_SEGMENT_CHARS
            && idx + 1 < ranges.len()
        {
            idx += 1;
            range_end = ranges[idx].1;
        }
        merged.push((range_start, range_end));
        idx += 1;
    }
    if merged.len() > 1 {
        let last = merged.len() - 1;
        if content_chars(&prefix, merged[last].0, merged[last].1) < MIN_SEGMENT_CHARS {
            let tail_end = merged[last].1;
            merged[last - 1].1 = tail_end;
            merged.pop();
        }
    }

    // 3. Split overlong sentences at soft pauses.
    let mut planned: Vec<(usize, usize)> = Vec::with_capacity(merged.len());
    for (range_start, range_end) in merged {
        planned.extend(split_overlong(
            &chars,
            &depths,
            &prefix,
            range_start,
            range_end,
            limit,
        ));
    }

    planned
        .into_iter()
        .map(|(seg_start, seg_end)| TtsSegment {
            text: chars[seg_start..seg_end].iter().collect(),
            char_start: seg_start,
            char_end: seg_end,
            kind: classify(&chars, seg_start, seg_end),
        })
        .collect()
}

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

    fn joined(segments: &[TtsSegment]) -> String {
        segments.iter().map(|s| s.text.as_str()).collect()
    }

    fn texts(segments: &[TtsSegment]) -> Vec<&str> {
        segments.iter().map(|s| s.text.as_str()).collect()
    }

    /// Every segment must be addressable by its character offsets, and the concatenation
    /// must restore the original text exactly.
    fn assert_restores(text: &str, segments: &[TtsSegment]) {
        assert_eq!(joined(segments), text, "segments must restore the original");
        let mut cursor = 0usize;
        for seg in segments {
            assert_eq!(seg.char_start, cursor, "segments must be contiguous");
            let slice: String = text
                .chars()
                .skip(seg.char_start)
                .take(seg.char_end - seg.char_start)
                .collect();
            assert_eq!(slice, seg.text, "char offsets must address the same text");
            cursor = seg.char_end;
        }
        assert_eq!(cursor, text.chars().count(), "segments must cover the text");
    }

    #[test]
    fn plan_segments_splits_at_chinese_and_western_sentence_ends() {
        let text = "今晚慢慢来，不必着急。明天再说吧！这样真的好吗？先歇一歇再说；明天见。\
                    Take your time. Are you sure? Yes; indeed.";
        let segments = plan_segments(text, 60);
        assert_restores(text, &segments);
        assert_eq!(
            texts(&segments),
            vec![
                "今晚慢慢来，不必着急。",
                "明天再说吧！",
                "这样真的好吗？",
                "先歇一歇再说；",
                "明天见。Take your time. ",
                "Are you sure? ",
                "Yes; indeed.",
            ]
        );
        assert!(segments.iter().all(|s| s.kind == TtsSegmentKind::Sentence));
    }

    #[test]
    fn plan_segments_never_splits_inside_quotes_or_brackets() {
        let text = "他说：「今天很好。」然后离开了。（见附录）Done (see note).";
        let segments = plan_segments(text, 60);
        assert_restores(text, &segments);
        assert_eq!(
            texts(&segments),
            vec![
                "他说：「今天很好。」然后离开了。",
                "（见附录）Done (see note)."
            ]
        );
    }

    #[test]
    fn closing_quote_stays_with_the_previous_sentence() {
        let text = "今天真的很累了。”她说完就走了。";
        let segments = plan_segments(text, 60);
        assert_restores(text, &segments);
        assert_eq!(
            texts(&segments),
            vec!["今天真的很累了。”", "她说完就走了。"]
        );
        assert_eq!(segments[0].kind, TtsSegmentKind::Sentence);

        // A sentence ending inside a quote is not a boundary at all.
        let quoted = "他轻轻地说：“晚安。”然后关上了灯。";
        let quoted_segments = plan_segments(quoted, 60);
        assert_restores(quoted, &quoted_segments);
        assert_eq!(texts(&quoted_segments), vec![quoted]);
    }

    #[test]
    fn plan_segments_keeps_abbreviations_decimals_and_ellipses() {
        let text = "Mr. Smith paid 3.14 dollars in the U.S. He bought milk, eggs, etc. \
                    He waited... then left…… finally.";
        let segments = plan_segments(text, 120);
        assert_restores(text, &segments);
        assert_eq!(texts(&segments), vec![text]);

        let ellipsis = "他犹豫了很久……然后还是走了。";
        assert_eq!(texts(&plan_segments(ellipsis, 60)), vec![ellipsis]);

        // A lone … is a sentence end, a …… run is not.
        let lone = "他犹豫了很久…然后还是走了。";
        let lone_segments = plan_segments(lone, 60);
        assert_restores(lone, &lone_segments);
        assert_eq!(
            texts(&lone_segments),
            vec!["他犹豫了很久…", "然后还是走了。"]
        );
    }

    #[test]
    fn short_fragments_merge_into_a_neighbouring_sentence() {
        let head = "好。今天天气很好，我们出去走走。";
        assert_eq!(texts(&plan_segments(head, 60)), vec![head]);

        let tail = "今天天气很好，我们出去走走。好。";
        assert_eq!(texts(&plan_segments(tail, 60)), vec![tail]);

        let middle = "第一句话在这里。第二句。好。第三句话也在这里。";
        let segments = plan_segments(middle, 60);
        assert_restores(middle, &segments);
        assert_eq!(
            texts(&segments),
            vec!["第一句话在这里。", "第二句。好。", "第三句话也在这里。"]
        );
    }

    #[test]
    fn overlong_sentence_splits_into_clauses_at_soft_breaks() {
        let text = "他慢慢地走在回家的路上，路灯一盏一盏亮起来，远处的狗叫了两声。";
        let segments = plan_segments(text, 12);
        assert_restores(text, &segments);
        assert_eq!(
            texts(&segments),
            vec![
                "他慢慢地走在回家的路上，",
                "路灯一盏一盏亮起来，",
                "远处的狗叫了两声。"
            ]
        );
        assert_eq!(
            segments.iter().map(|s| s.kind).collect::<Vec<_>>(),
            vec![
                TtsSegmentKind::Clause,
                TtsSegmentKind::Clause,
                TtsSegmentKind::Sentence
            ]
        );

        // No soft pause available: hard split, still restorable and still bounded.
        let plain = "这是一段没有任何标点符号的很长的文字需要被切开";
        let plain_segments = plan_segments(plain, 6);
        assert_restores(plain, &plain_segments);
        assert!(plain_segments.len() > 1);
        assert!(
            plain_segments
                .iter()
                .all(|s| s.kind == TtsSegmentKind::Remainder)
        );
    }

    #[test]
    fn overlong_western_text_prefers_commas_then_whitespace() {
        let text = "alpha beta gamma, delta epsilon zeta, eta theta iota";
        let segments = plan_segments(text, 20);
        assert_restores(text, &segments);
        assert_eq!(
            texts(&segments),
            vec![
                "alpha beta gamma, ",
                "delta epsilon zeta, ",
                "eta theta iota"
            ]
        );
        assert_eq!(
            segments.iter().map(|s| s.kind).collect::<Vec<_>>(),
            vec![
                TtsSegmentKind::Clause,
                TtsSegmentKind::Clause,
                TtsSegmentKind::Remainder
            ]
        );

        // Without a soft pause the hard cut falls back to whitespace, never mid-word.
        let plain = "this sentence has no commas at all and keeps going for a while";
        let plain_segments = plan_segments(plain, 20);
        assert_restores(plain, &plain_segments);
        assert!(plain_segments.len() > 1);
        assert!(
            plain_segments[..plain_segments.len() - 1]
                .iter()
                .all(|s| s.text.ends_with(' '))
        );
    }

    #[test]
    fn concatenation_restores_original_whitespace_and_newlines() {
        for text in [
            "  开头有空白。\n\n第二段在这里。\t制表符也在。",
            "月亮🌙很美。夜深了。",
            "中英 mixed 混排。OK? fine; ok.",
            "……",
            "   ",
            "no punctuation at all",
            "CRLF\r\n换行也保留。",
            "（括号里不能切。）外面可以。",
        ] {
            for max_chars in [1usize, 6, 12, 60, 200] {
                let segments = plan_segments(text, max_chars);
                assert_restores(text, &segments);
            }
        }
    }

    #[test]
    fn char_offsets_are_character_indices_and_utf8_safe() {
        let text = "月亮🌙很美。夜深了，灯还亮着。";
        let segments = plan_segments(text, 60);
        assert_restores(text, &segments);
        assert_eq!(texts(&segments), vec!["月亮🌙很美。", "夜深了，灯还亮着。"]);
        assert_eq!(segments[0].char_start, 0);
        assert_eq!(segments[0].char_end, 6);
        assert_eq!(segments[1].char_start, 6);
        assert_eq!(segments[1].char_end, 15);

        let byte_offsets: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
        for seg in &segments {
            let start_byte = byte_offsets[seg.char_start];
            let end_byte = byte_offsets
                .get(seg.char_end)
                .copied()
                .unwrap_or(text.len());
            assert!(text.is_char_boundary(start_byte));
            assert!(text.is_char_boundary(end_byte));
            assert_eq!(&text[start_byte..end_byte], seg.text);
        }
    }

    #[test]
    fn kinds_cover_sentence_clause_and_remainder() {
        let sentence = plan_segments("今天天气很好。", 60);
        assert_eq!(sentence[0].kind, TtsSegmentKind::Sentence);

        let clause = plan_segments("他慢慢地走在回家的路上，路灯一盏一盏亮起来。", 12);
        assert!(clause.iter().any(|s| s.kind == TtsSegmentKind::Clause));

        let remainder = plan_segments("这段文字没有句末标点", 60);
        assert_eq!(remainder[0].kind, TtsSegmentKind::Remainder);

        let blank = plan_segments("  \n ", 60);
        assert_eq!(blank.len(), 1);
        assert_eq!(blank[0].kind, TtsSegmentKind::Remainder);
        assert_restores("  \n ", &blank);
    }

    #[test]
    fn degenerate_inputs_terminate_and_restore() {
        assert!(plan_segments("", 60).is_empty());

        let text = "短。";
        assert_restores(text, &plan_segments(text, 0));
        assert_restores(text, &plan_segments(text, 1));

        let long = "一二三四五六七八九十".repeat(20);
        for max_chars in [0usize, 1, 3, 6, 7] {
            let segments = plan_segments(&long, max_chars);
            assert_restores(&long, &segments);
            assert!(!segments.is_empty());
        }
    }
}
