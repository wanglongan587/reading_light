pub use glow_core::tts::*;

use glow_core::book_context::TtsSegment;
use rodio::Source;
use std::{
    io::Cursor,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

/// 句间停顿（毫秒）：同一段落里读完一句、接着读下一句时叠加的停顿。
pub const SENTENCE_PAUSE_MS: u64 = 350;
/// 段间停顿（毫秒）：读完一段、下一段在下一个段落时叠加的停顿。
pub const PARAGRAPH_PAUSE_MS: u64 = 700;
/// 章间停顿（毫秒）：读完一章、下一段在下一章时叠加的停顿。
pub const CHAPTER_PAUSE_MS: u64 = 1_200;
/// 历史名字：句间停顿（三档里的「句」档），保留给既有调用方与回归用例。
pub const DEFAULT_SEGMENT_GAP_MS: u64 = SENTENCE_PAUSE_MS;
/// 等待当前段音频超过这个时间、且预取没赶上时，状态条给一次「合成稍慢」的温和提示。
pub const DEGRADED_HINT_AFTER_MS: u64 = 400;
/// 连续这么多段失败才停止整本书；单段失败只跳过该段。
pub const MAX_CONSECUTIVE_FAILURES: u32 = 3;

/// 首尾静音裁剪的相对门限：只裁「最响 10 ms 帧低于**同段**最响帧 −40 dB」的区间。
/// 用相对口径而不是绝对 dBFS，安静的一段不会被整段吃掉。
pub const SILENCE_TRIM_REL_DB: f32 = -40.0;
/// 量能量用的帧长（毫秒）。
pub const SILENCE_FRAME_MS: u32 = 10;
/// 起音前保留的余量（毫秒）：裁剪不吃字头。
pub const HEAD_KEEP_MS: u32 = 50;
/// 收尾后保留的余量（毫秒）：裁剪不把尾音切干净。
pub const TAIL_KEEP_MS: u32 = 120;

/// 睡前渐弱窗口（秒）：与静读计时最后 60 秒的渐弱共用 `sleep_fade_factor`。
pub const SLEEP_FADE_SECS: u32 = 60;
/// 「读到本章末」睡眠定时估算朗读速度用的系数（非空白字符 / 秒，语速 1.0）。
/// 只用于决定末 60 s 渐弱何时开始；真正的停播点是片段表里的实际章边界。
pub const CHAPTER_END_CHARS_PER_SEC: f32 = 4.5;

/// 听书时声景压低的目标与时间参数的真源在声景侧（`crate::soundscape`）：
/// −12 dB、600 ms 斜坡、停止后 1.2 s 保持、600 ms 恢复，由音频线程的 `DuckRamp` 执行。
/// 本文件只保留宿主侧的「是否请求压低」直通门。
///
/// 压低斜坡时长（毫秒）与保持时长（毫秒）在此转出，宿主与测试都读同一处常量。
#[allow(unused_imports)]
pub use crate::soundscape::{DUCK_ATTACK_MS, DUCK_HOLD_MS, duck_gain};

/// 宿主侧压低请求的直通门：听书时请求压低，停止时立刻交还。
///
/// 1.2 s 保持原先由本结构体在宿主侧延迟；斜坡落地后已由声景侧 `DuckRamp` 执行，
/// 两处都延迟会把恢复叠成 2.4 s，所以这里不再自带延迟（见 `docs/lanes/audio.md`）。
#[derive(Debug, Default)]
pub struct DuckEnvelope {
    ducked: bool,
}

impl DuckEnvelope {
    /// `want_duck` 是「此刻是否正在朗读」；`now` 保留给调用方（声景侧已不需要时间）。
    pub fn update(&mut self, want_duck: bool, _now: Instant) -> bool {
        self.ducked = want_duck;
        self.ducked
    }

    #[allow(dead_code)]
    pub fn ducked(&self) -> bool {
        self.ducked
    }
}

/// 宿主推给「正在读」条的最后一次同步指纹：只有指纹变了才重发 `tts_highlight`，
/// 同一句不会重复推（避免无谓的滚动与重排）。
#[derive(Clone, Debug, PartialEq)]
pub struct TtsBarSync {
    pub index: usize,
    pub state: Option<glow_core::bridge::TtsPlayState>,
    pub rate_bits: u32,
    pub hint: Option<String>,
    pub sleep_remaining_secs: Option<u32>,
}

/// 状态条的三条提示（按当前 locale 给 zh/en 两版，与宿主 `tr(zh, en)` 机制一致）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TtsHint {
    /// 预取没赶上，这一句正在准备。
    Slow,
    /// 连续失败达上限，整本朗读已停止。
    Stopped,
    /// 单段合成失败，已跳过继续往下读。
    Skipped,
    /// 云端语音整体不可用（401 / 404），已自动改用本机离线系统语音。
    CloudUnavailable,
    /// 首次使用云端神经音色时的合成语音披露。
    SynthesizedSpeech,
    /// 读到锚定章末，已停播。
    ChapterEnd,
}

/// 取当前 locale 下的提示文案。
pub fn tts_hint(en: bool, hint: TtsHint) -> String {
    let (zh, en_text) = match hint {
        TtsHint::Slow => (
            "合成稍慢，这一句正在准备…",
            "Synthesis is a little slow; this line is on its way…",
        ),
        TtsHint::Stopped => ("朗读已停止", "Reading has stopped"),
        TtsHint::Skipped => (
            "有一句没能合成，已跳过，继续往下读。",
            "One line could not be synthesized and was skipped; reading on.",
        ),
        TtsHint::CloudUnavailable => (
            "云端语音不可用（401/404），已自动改用本机离线系统语音。",
            "The cloud voice is unavailable (401/404); switched to the offline system voice.",
        ),
        TtsHint::SynthesizedSpeech => {
            return cloud_voice_disclosure(en).to_owned();
        }
        TtsHint::ChapterEnd => (
            "已读到本章末，已停播。",
            "Reached the end of this chapter; playback stopped.",
        ),
    };
    if en {
        en_text.to_owned()
    } else {
        zh.to_owned()
    }
}

/// 状态条与容错所需的附加信息（核心 `TtsStatus` 之外的字段）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TtsExtra {
    /// 累计被跳过的片段数。
    pub skipped: usize,
    /// 预取没赶上播放，已降级为「播完再合成」。
    pub degraded: bool,
    /// 给状态条的一句温和提示（不弹窗、不终止朗读）。
    pub hint: Option<String>,
    /// 播放器因「读到本章末」定时在锚定章末停播（宿主据此走与静读计时相同的渐弱收尾链）。
    pub chapter_end_stopped: bool,
}

/// 单段失败的处置结果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureDecision {
    /// 跳过该段，继续下一段。
    Skip,
    /// 连续失败已达上限，停止整本书。
    Stop,
}

/// 连续失败计数：单段失败只跳过，连续 [`MAX_CONSECUTIVE_FAILURES`] 段失败才停。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FailureTracker {
    consecutive: u32,
    skipped: usize,
}

impl FailureTracker {
    pub fn record_failure(&mut self) -> FailureDecision {
        self.consecutive += 1;
        self.skipped += 1;
        if self.consecutive >= MAX_CONSECUTIVE_FAILURES {
            FailureDecision::Stop
        } else {
            FailureDecision::Skip
        }
    }

    pub fn record_success(&mut self) {
        self.consecutive = 0;
    }

    pub fn skipped(&self) -> usize {
        self.skipped
    }

    #[allow(dead_code)]
    pub fn consecutive(&self) -> u32 {
        self.consecutive
    }
}

/// 播放第 `current` 段时应当预取的下一段下标；没有下一段时返回 `None`。
pub fn prefetch_index(current: usize, len: usize) -> Option<usize> {
    let next = current.checked_add(1)?;
    (next < len).then_some(next)
}

/// 等待当前段音频多久之后才算「合成慢于播放」。首段没有可对比的播放节奏，不提示。
pub fn should_flag_degraded(waited: Duration, played_any: bool) -> bool {
    played_any && waited >= Duration::from_millis(DEGRADED_HINT_AFTER_MS)
}

/// 句间静音时长（钳制在 0–2000 ms）。
pub fn segment_gap(ms: u64) -> Duration {
    Duration::from_millis(ms.min(2_000))
}

/// 读完一段之后与下一段之间的边界类型，决定叠加哪一档停顿。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentBoundary {
    /// 同一段落里的下一句。
    Sentence,
    /// 下一段在下一个段落（同章，字符偏移不接）。
    Paragraph,
    /// 下一段在下一章。
    Chapter,
    /// 后面没有段了（整本读完）。
    BookEnd,
}

/// 判定 `current` 读完后的边界类型。
///
/// 判定只用片段表自带的偏移与章节号：
/// - 章节号不同 → 章；
/// - 同章且 `next.char_start > current.char_end` → 段（宿主分句时段落之间占 1 个分隔字符，
///   同一段落内的片段一定首尾相接）；
/// - 其余 → 句。
pub fn boundary_after(current: &TtsSegment, next: Option<&TtsSegment>) -> SegmentBoundary {
    let Some(next) = next else {
        return SegmentBoundary::BookEnd;
    };
    if next.chapter_index != current.chapter_index {
        SegmentBoundary::Chapter
    } else if next.char_start > current.char_end {
        SegmentBoundary::Paragraph
    } else {
        SegmentBoundary::Sentence
    }
}

/// 边界对应的停顿时长。`sentence_pause_ms` 是句档（宿主可配置），段 / 章两档固定。
pub fn pause_for_boundary(boundary: SegmentBoundary, sentence_pause_ms: u64) -> Duration {
    match boundary {
        SegmentBoundary::Sentence => segment_gap(sentence_pause_ms),
        SegmentBoundary::Paragraph => segment_gap(PARAGRAPH_PAUSE_MS),
        SegmentBoundary::Chapter => segment_gap(CHAPTER_PAUSE_MS),
        SegmentBoundary::BookEnd => Duration::ZERO,
    }
}

/// 睡前渐弱系数：剩余 ≤ 60 s 开始线性压低，下限 0.08（与静读计时最后 60 秒同一条公式）。
pub fn sleep_fade_factor(remaining_secs: u32) -> f32 {
    (remaining_secs as f32 / SLEEP_FADE_SECS as f32).clamp(0.08, 1.0)
}

fn spoken_chars(text: &str) -> usize {
    text.chars().filter(|c| !c.is_whitespace()).count()
}

/// 第 `chapter_index` 章从 `current_idx` 起还剩多少非空白字符未读（含当前段）。
pub fn remaining_chapter_chars(
    segments: &[TtsSegment],
    current_idx: usize,
    chapter_index: usize,
) -> usize {
    segments
        .iter()
        .enumerate()
        .skip(current_idx)
        .take_while(|(_, seg)| seg.chapter_index == chapter_index)
        .map(|(_, seg)| spoken_chars(&seg.text))
        .sum()
}

/// 当前播放段是否已经越过锚定章（真实章界，不靠时间估算）。
pub fn chapter_passed(segments: &[TtsSegment], current_idx: usize, anchor_chapter: usize) -> bool {
    segments
        .get(current_idx)
        .is_some_and(|seg| seg.chapter_index > anchor_chapter)
}

/// 「读到本章末」睡眠定时：锚定章 + 当前段计时起点（段内平滑递减，段切换自动纠偏）。
#[derive(Clone, Copy, Debug)]
pub struct ChapterEndSleep {
    pub anchor_chapter: usize,
    pub started: Instant,
    current_seg: usize,
    seg_started: Instant,
}

impl ChapterEndSleep {
    pub fn start(anchor_chapter: usize, current_seg: usize, now: Instant) -> Self {
        Self {
            anchor_chapter,
            started: now,
            current_seg,
            seg_started: now,
        }
    }

    #[cfg(test)]
    pub fn current_segment(&self) -> usize {
        self.current_seg
    }

    /// 记录当前段：段推进或暂停时从此刻重新计时（暂停期间估值不前进）。
    pub fn observe(&mut self, current_idx: usize, paused: bool, now: Instant) {
        if paused || self.current_seg != current_idx {
            self.current_seg = current_idx;
            self.seg_started = now;
        }
    }

    /// 估计还需多少秒读完锚定章：当前段剩余字符按已过时间线性递减，后续段按字符数累加。
    pub fn remaining_secs(&self, segments: &[TtsSegment], rate: f32, now: Instant) -> u32 {
        let rate = rate.clamp(0.5, 2.0);
        let cps = CHAPTER_END_CHARS_PER_SEC * rate;
        let Some(current) = segments.get(self.current_seg) else {
            return 0;
        };
        if current.chapter_index != self.anchor_chapter {
            // 还在锚定章之前（或已越过）：按整章字符数估算。
            let chars: usize = segments
                .iter()
                .filter(|seg| seg.chapter_index == self.anchor_chapter)
                .map(|seg| spoken_chars(&seg.text))
                .sum();
            return (chars as f32 / cps).ceil() as u32;
        }
        let current_chars = spoken_chars(&current.text) as f32;
        let elapsed = now
            .saturating_duration_since(self.seg_started)
            .as_secs_f32();
        let current_left = (current_chars - elapsed * cps).max(0.0);
        let after = remaining_chapter_chars(segments, self.current_seg + 1, self.anchor_chapter);
        ((current_left + after as f32) / cps).ceil() as u32
    }
}

/// 一个 10 ms 能量帧占多少个交错采样（声道数 × 每声道采样数，至少 1）。
pub fn frame_len_samples(channels: u16, sample_rate: u32) -> usize {
    let per_channel = (sample_rate as usize * SILENCE_FRAME_MS as usize) / 1_000;
    per_channel.max(1) * channels.max(1) as usize
}

/// 逐帧取各声道的最大绝对值（跳过非有限采样，避免 NaN 污染门限）。
pub fn frame_peaks(samples: &[f32], frame_len: usize) -> Vec<f32> {
    if frame_len == 0 {
        return Vec::new();
    }
    samples
        .chunks(frame_len)
        .map(|chunk| {
            chunk
                .iter()
                .filter(|s| s.is_finite())
                .fold(0.0_f32, |acc, s| acc.max(s.abs()))
        })
        .collect()
}

/// 按 −40 dB 相对口径算出要保留的帧区间 `[start, end)`。
///
/// 只裁首尾静音：最响帧的峰值为基准，峰值低于基准 −40 dB 的帧算静音；
/// 首尾各保留 `HEAD_KEEP_MS` / `TAIL_KEEP_MS` 余量。全静音或空输入原样保留。
pub fn trim_silence_frames(peaks: &[f32]) -> (usize, usize) {
    if peaks.is_empty() {
        return (0, 0);
    }
    let loudest = peaks.iter().copied().fold(0.0_f32, f32::max);
    if loudest <= 0.0 {
        return (0, peaks.len());
    }
    let threshold = loudest * 10f32.powf(SILENCE_TRIM_REL_DB / 20.0);
    let Some(first) = peaks.iter().position(|p| *p >= threshold) else {
        return (0, peaks.len());
    };
    let last = peaks.iter().rposition(|p| *p >= threshold).unwrap_or(first);
    let head = (HEAD_KEEP_MS / SILENCE_FRAME_MS) as usize;
    let tail = (TAIL_KEEP_MS / SILENCE_FRAME_MS) as usize;
    let start = first.saturating_sub(head);
    let end = (last + 1 + tail).min(peaks.len());
    (start, end)
}

/// 把帧区间折算成采样区间 `[start, end)`（交错采样，`end` 不含）。
pub fn trim_silence_bounds(samples: &[f32], channels: u16, sample_rate: u32) -> (usize, usize) {
    let frame_len = frame_len_samples(channels, sample_rate);
    if samples.len() < frame_len {
        return (0, samples.len());
    }
    let peaks = frame_peaks(samples, frame_len);
    let (start_frame, end_frame) = trim_silence_frames(&peaks);
    let start = start_frame * frame_len;
    let end = (end_frame * frame_len).min(samples.len());
    if start >= end {
        (0, samples.len())
    } else {
        (start, end)
    }
}

/// 解码一段音频并裁掉首尾静音（相对 −40 dB 口径，保留 head 50 ms / tail 120 ms）。
///
/// 逐句合成时模型自己会带首尾静音；不裁就直接叠 350 ms 停顿会变成双停顿。
fn decode_and_trim(audio: SynthAudio) -> Result<(u16, u32, Vec<f32>), String> {
    let decoder = match audio {
        SynthAudio::Mp3(bytes) => rodio::Decoder::new_mp3(Cursor::new(bytes)),
        SynthAudio::Wav(bytes) => rodio::Decoder::new_wav(Cursor::new(bytes)),
    }
    .map_err(|err| format!("音频解码失败：{err}"))?;
    let channels = decoder.channels();
    let sample_rate = decoder.sample_rate();
    if channels == 0 || sample_rate == 0 {
        return Err("音频解码失败：声道或采样率无效".to_owned());
    }
    let samples: Vec<f32> = decoder.convert_samples::<f32>().collect();
    let (start, end) = trim_silence_bounds(&samples, channels, sample_rate);
    Ok((channels, sample_rate, samples[start..end].to_vec()))
}

enum TtsCommand {
    Start {
        segments: Vec<TtsSegment>,
        start_index: usize,
        voice: String,
        rate: f32,
        volume: f32,
        config: TtsRuntimeConfig,
    },
    Pause,
    Resume,
    Stop,
    Jump(usize),
    SetRate(f32),
    /// 设置「读到本章末」的锚定章（`None` 取消）；播完锚定章末段后停播。
    SleepAtChapterEnd(Option<usize>),
    #[allow(dead_code)]
    SetVolume(f32),
}

struct SynthJob {
    generation: u64,
    index: usize,
    text: String,
    voice: String,
    rate: f32,
    config: TtsRuntimeConfig,
}

struct SynthOutcome {
    generation: u64,
    index: usize,
    result: Result<(SynthAudio, &'static str), String>,
    /// 云端轨道因 401 / 404 自动落到了系统语音（本轮之后钉在系统语音上并提示一次）。
    fell_back_to_system: bool,
}

struct SharedTtsStatus {
    inner: Mutex<(TtsStatus, TtsExtra)>,
    on_change: Option<Arc<dyn Fn() + Send + Sync>>,
    /// 状态条提示的语言（宿主按当前 locale 设置；默认中文）。
    english: AtomicBool,
}

impl SharedTtsStatus {
    fn new(on_change: Option<Arc<dyn Fn() + Send + Sync>>) -> Self {
        Self {
            inner: Mutex::new((TtsStatus::default(), TtsExtra::default())),
            on_change,
            english: AtomicBool::new(false),
        }
    }
}

pub struct TtsPlayer {
    cmd_tx: mpsc::Sender<TtsCommand>,
    status: Arc<SharedTtsStatus>,
    generation: Arc<AtomicU64>,
    stop_signal: Arc<AtomicBool>,
    gap_ms: Arc<AtomicU64>,
}

impl TtsPlayer {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self::new_with_notifier(None)
    }

    pub fn new_with_notifier(on_change: Option<Arc<dyn Fn() + Send + Sync>>) -> Self {
        let _ = rustls::crypto::ring::default_provider().install_default();
        let (cmd_tx, cmd_rx) = mpsc::channel::<TtsCommand>();
        let (job_tx, job_rx) = mpsc::channel::<SynthJob>();
        let (out_tx, out_rx) = mpsc::channel::<SynthOutcome>();
        let status = Arc::new(SharedTtsStatus::new(on_change));
        let generation = Arc::new(AtomicU64::new(0));
        let stop_signal = Arc::new(AtomicBool::new(false));
        let gap_ms = Arc::new(AtomicU64::new(DEFAULT_SEGMENT_GAP_MS));

        let status_bg = Arc::clone(&status);
        let gen_bg = Arc::clone(&generation);
        let stop_bg = Arc::clone(&stop_signal);
        let gap_bg = Arc::clone(&gap_ms);

        // 合成放到独立线程：播放第 N 段时后台合成第 N+1 段（预取），合成不再阻塞命令处理。
        std::thread::Builder::new()
            .name("glow-tts-synth".into())
            .spawn(move || synth_worker_loop(job_rx, out_tx))
            .expect("spawn glow-tts-synth thread");
        std::thread::Builder::new()
            .name("glow-tts".into())
            .spawn(move || {
                tts_worker_loop(cmd_rx, job_tx, out_rx, status_bg, gen_bg, stop_bg, gap_bg);
            })
            .expect("spawn glow-tts thread");

        Self {
            cmd_tx,
            status,
            generation,
            stop_signal,
            gap_ms,
        }
    }

    /// 状态条提示的语言（宿主在每次开始朗读前按当前 locale 设置）。
    pub fn set_english(&self, en: bool) {
        self.status.english.store(en, Ordering::Relaxed);
    }

    pub fn status(&self) -> TtsStatus {
        self.status
            .inner
            .lock()
            .map(|guard| guard.0.clone())
            .unwrap_or_default()
    }

    pub fn extra(&self) -> TtsExtra {
        self.status
            .inner
            .lock()
            .map(|guard| guard.1.clone())
            .unwrap_or_default()
    }

    pub fn start(
        &self,
        segments: Vec<TtsSegment>,
        start_index: usize,
        voice: String,
        rate: f32,
        volume: f32,
        config: TtsRuntimeConfig,
    ) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.stop_signal.store(false, Ordering::SeqCst);
        let _ = self.cmd_tx.send(TtsCommand::Start {
            segments,
            start_index,
            voice,
            rate,
            volume,
            config,
        });
    }

    pub fn pause(&self) {
        let _ = self.cmd_tx.send(TtsCommand::Pause);
    }

    pub fn resume(&self) {
        let _ = self.cmd_tx.send(TtsCommand::Resume);
    }

    pub fn stop(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.stop_signal.store(true, Ordering::SeqCst);
        let _ = self.cmd_tx.send(TtsCommand::Stop);
    }

    pub fn jump(&self, index: usize) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.stop_signal.store(false, Ordering::SeqCst);
        let _ = self.cmd_tx.send(TtsCommand::Jump(index));
    }

    /// 改语速：当前段按新语速重新合成（音高不变），已预取的片段作废。
    pub fn set_rate(&self, rate: f32) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        let _ = self.cmd_tx.send(TtsCommand::SetRate(rate.clamp(0.5, 2.0)));
    }

    /// 句档停顿（毫秒，钳制在 0–2000）；段 / 章两档固定为 700 / 1200 ms。
    /// 宿主 UI 尚未暴露该开关，默认 [`SENTENCE_PAUSE_MS`]。
    #[allow(dead_code)]
    pub fn set_gap_ms(&self, ms: u64) {
        self.gap_ms.store(ms.min(2_000), Ordering::Relaxed);
    }

    /// 设定 / 取消「读到本章末」停播（锚定章下标）。
    pub fn stop_at_chapter_end(&self, anchor_chapter: Option<usize>) {
        let _ = self
            .cmd_tx
            .send(TtsCommand::SleepAtChapterEnd(anchor_chapter));
    }

    #[allow(dead_code)]
    pub fn gap_ms(&self) -> u64 {
        self.gap_ms.load(Ordering::Relaxed)
    }

    #[allow(dead_code)]
    pub fn set_volume(&self, volume: f32) {
        let _ = self
            .cmd_tx
            .send(TtsCommand::SetVolume(volume.clamp(0.05, 1.0)));
    }
}

impl Drop for TtsPlayer {
    fn drop(&mut self) {
        self.stop();
    }
}

fn update_state(shared: &Arc<SharedTtsStatus>, edit: impl FnOnce(&mut TtsStatus, &mut TtsExtra)) {
    if let Ok(mut guard) = shared.inner.lock() {
        let (status, extra) = &mut *guard;
        edit(status, extra);
    }
    if let Some(cb) = &shared.on_change {
        cb();
    }
}

fn synth_worker_loop(job_rx: mpsc::Receiver<SynthJob>, out_tx: mpsc::Sender<SynthOutcome>) {
    for job in job_rx {
        let detailed =
            synthesize_with_config_detailed(&job.config, &job.text, &job.voice, job.rate);
        let fell_back_to_system = detailed.as_ref().is_ok_and(|r| r.fell_back_to_system);
        let result = detailed
            .map(|r| (r.audio, r.engine_label))
            .map_err(|err| err.to_string());
        if out_tx
            .send(SynthOutcome {
                generation: job.generation,
                index: job.index,
                result,
                fell_back_to_system,
            })
            .is_err()
        {
            break;
        }
    }
}

/// 播放会话的运行期状态（命令处理与播放推进共用）。
struct Playback {
    segments: Vec<TtsSegment>,
    voice: String,
    rate: f32,
    volume: f32,
    config: TtsRuntimeConfig,
    current_idx: usize,
    active: bool,
    paused: bool,
    /// 一次会话复用同一个输出流与 sink（旧的实现每段新建一次设备流）。
    session: Option<(rodio::OutputStream, rodio::Sink)>,
    /// sink 队列里是否还有音频在播。
    playing: bool,
    /// 句间静音的结束时刻。
    gap_until: Option<Instant>,
    /// 已经合成好、尚未播放的一段。
    prefetched: Option<SynthOutcome>,
    /// 已发出合成请求、尚未返回的下标。
    in_flight: Option<usize>,
    /// 开始等待当前段音频的时刻。
    wait_started: Option<Instant>,
    /// 是否已经播过至少一段（首段等待不算「合成慢于播放」）。
    played_any: bool,
    /// 状态里已经播报过的片段下标（避免每 60ms 重复通知）。
    announced: Option<usize>,
    degraded_flagged: bool,
    failures: FailureTracker,
    /// 「读到本章末」的锚定章（`None` 表示未启用）。
    sleep_chapter_end: Option<usize>,
    /// 首次云端音色朗读时披露一次「合成语音」。
    cloud_disclosure_pending: bool,
    cloud_disclosed: bool,
    /// 本轮会话已经提示过 401 / 404 落系统语音。
    fallback_noted: bool,
}

impl Playback {
    fn halt(&mut self) {
        if let Some((_, sink)) = self.session.take() {
            sink.stop();
        }
        self.playing = false;
        self.gap_until = None;
        self.prefetched = None;
        self.in_flight = None;
        self.wait_started = None;
        self.degraded_flagged = false;
    }

    fn ensure_sink(&mut self) -> anyhow::Result<()> {
        if self.session.is_some() {
            return Ok(());
        }
        let (stream, handle) = crate::soundscape::try_default_output_stream()?;
        let sink = rodio::Sink::try_new(&handle)?;
        sink.set_volume(self.volume);
        self.session = Some((stream, sink));
        Ok(())
    }
}

fn tts_worker_loop(
    cmd_rx: mpsc::Receiver<TtsCommand>,
    job_tx: mpsc::Sender<SynthJob>,
    out_rx: mpsc::Receiver<SynthOutcome>,
    shared: Arc<SharedTtsStatus>,
    generation: Arc<AtomicU64>,
    stop_signal: Arc<AtomicBool>,
    gap_ms: Arc<AtomicU64>,
) {
    let mut pb = Playback {
        segments: Vec::new(),
        voice: VOICES[0].id.to_owned(),
        rate: 1.0_f32,
        volume: 0.9_f32,
        config: TtsRuntimeConfig::default(),
        current_idx: 0,
        active: false,
        paused: false,
        session: None,
        playing: false,
        gap_until: None,
        prefetched: None,
        in_flight: None,
        wait_started: None,
        played_any: false,
        announced: None,
        degraded_flagged: false,
        failures: FailureTracker::default(),
        sleep_chapter_end: None,
        cloud_disclosure_pending: false,
        cloud_disclosed: false,
        fallback_noted: false,
    };

    loop {
        let recv_result = if pb.active && !pb.paused {
            cmd_rx.recv_timeout(Duration::from_millis(60))
        } else {
            cmd_rx
                .recv()
                .map_err(|_| mpsc::RecvTimeoutError::Disconnected)
        };

        match recv_result {
            Ok(cmd) => match cmd {
                TtsCommand::Start {
                    segments: next_segs,
                    start_index,
                    voice: next_voice,
                    rate: next_rate,
                    volume: next_vol,
                    config: next_config,
                } => {
                    pb.halt();
                    let disclose_cloud = next_config.uses_cloud_voice();
                    pb.segments = next_segs;
                    pb.voice = next_voice;
                    pb.rate = next_rate.clamp(0.5, 2.0);
                    pb.volume = next_vol.clamp(0.05, 1.0);
                    pb.config = next_config;
                    pb.current_idx = start_index.min(pb.segments.len().saturating_sub(1));
                    pb.active = !pb.segments.is_empty();
                    pb.paused = false;
                    pb.played_any = false;
                    pb.announced = None;
                    pb.failures = FailureTracker::default();
                    pb.sleep_chapter_end = None;
                    pb.fallback_noted = false;
                    pb.cloud_disclosure_pending = disclose_cloud && !pb.cloud_disclosed;
                    update_state(&shared, |s, e| {
                        s.active = pb.active;
                        s.paused = false;
                        s.loading = pb.active;
                        s.segment_index = pb.current_idx;
                        s.total_segments = pb.segments.len();
                        s.error = None;
                        if let Some(seg) = pb.segments.get(pb.current_idx) {
                            s.chapter_title = seg.chapter_title.clone();
                            s.current_text = seg.text.clone();
                        }
                        *e = TtsExtra::default();
                    });
                }
                TtsCommand::SleepAtChapterEnd(anchor) => {
                    pb.sleep_chapter_end = anchor;
                }
                TtsCommand::Pause => {
                    pb.paused = true;
                    if let Some((_, sink)) = &pb.session {
                        sink.pause();
                    }
                    update_state(&shared, |s, _| s.paused = true);
                }
                TtsCommand::Resume => {
                    pb.paused = false;
                    if let Some((_, sink)) = &pb.session {
                        sink.play();
                    }
                    update_state(&shared, |s, _| s.paused = false);
                }
                TtsCommand::Stop => {
                    pb.halt();
                    pb.active = false;
                    pb.paused = false;
                    update_state(&shared, |s, _| {
                        s.active = false;
                        s.paused = false;
                        s.loading = false;
                    });
                }
                TtsCommand::Jump(idx) => {
                    if !pb.segments.is_empty() {
                        pb.halt();
                        pb.current_idx = idx.min(pb.segments.len() - 1);
                        pb.active = true;
                        pb.paused = false;
                        pb.announced = None;
                        update_state(&shared, |s, _| {
                            s.active = true;
                            s.paused = false;
                            s.loading = true;
                            s.segment_index = pb.current_idx;
                            s.error = None;
                            if let Some(seg) = pb.segments.get(pb.current_idx) {
                                s.chapter_title = seg.chapter_title.clone();
                                s.current_text = seg.text.clone();
                            }
                        });
                    }
                }
                TtsCommand::SetRate(next_rate) => {
                    pb.rate = next_rate.clamp(0.5, 2.0);
                    if pb.active {
                        // 当前段按新语速重新合成：停掉在播音频并作废预取（暂停态保持暂停）。
                        pb.halt();
                        pb.announced = None;
                        update_state(&shared, |s, _| s.loading = true);
                    }
                }
                TtsCommand::SetVolume(vol) => {
                    pb.volume = vol;
                    if let Some((_, sink)) = &pb.session {
                        sink.set_volume(pb.volume);
                    }
                }
            },
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }

        if !pb.active || pb.paused {
            continue;
        }

        let my_gen = generation.load(Ordering::SeqCst);

        // 回收后台合成结果（过期的结果直接丢弃）。
        while let Ok(outcome) = out_rx.try_recv() {
            if outcome.generation != my_gen {
                continue;
            }
            if outcome.fell_back_to_system {
                // 401 / 404：这条云端轨道整体不可用，后续段落直接走系统语音，并提示一次。
                pb.config.provider = "system".to_owned();
                if !pb.fallback_noted {
                    pb.fallback_noted = true;
                    update_state(&shared, |_, e| {
                        e.hint = Some(tts_hint(
                            shared.english.load(Ordering::Relaxed),
                            TtsHint::CloudUnavailable,
                        ));
                    });
                }
            }
            if pb.in_flight == Some(outcome.index) {
                pb.in_flight = None;
            }
            pb.prefetched = Some(outcome);
        }

        // 播放中：保持下一段已合成。
        if pb.playing {
            let still_playing = pb.session.as_ref().is_some_and(|(_, sink)| !sink.empty());
            if still_playing {
                if let Some(next) = prefetch_index(pb.current_idx, pb.segments.len())
                    && pb.in_flight != Some(next)
                    && !matches!(&pb.prefetched, Some(o) if o.index == next)
                    && let Some(seg) = pb.segments.get(next)
                {
                    let _ = job_tx.send(SynthJob {
                        generation: my_gen,
                        index: next,
                        text: seg.text.clone(),
                        voice: pb.voice.clone(),
                        rate: pb.rate,
                        config: pb.config.clone(),
                    });
                    pb.in_flight = Some(next);
                }
                continue;
            }
            pb.playing = false;
            pb.played_any = true;
            pb.failures.record_success();
            let finished = pb.current_idx;
            let next_index = pb.current_idx + 1;
            let boundary = boundary_after(&pb.segments[finished], pb.segments.get(next_index));
            // 「读到本章末」：播完锚定章最后一段就停，不跨到下一章。
            if let Some(anchor) = pb.sleep_chapter_end
                && pb.segments[finished].chapter_index == anchor
                && matches!(
                    boundary,
                    SegmentBoundary::Chapter | SegmentBoundary::BookEnd
                )
            {
                pb.sleep_chapter_end = None;
                pb.halt();
                pb.active = false;
                update_state(&shared, |s, e| {
                    s.active = false;
                    s.paused = false;
                    s.loading = false;
                    e.chapter_end_stopped = true;
                    e.hint = Some(tts_hint(
                        shared.english.load(Ordering::Relaxed),
                        TtsHint::ChapterEnd,
                    ));
                });
                continue;
            }
            pb.current_idx = next_index;
            if pb.current_idx >= pb.segments.len() {
                pb.halt();
                pb.active = false;
                update_state(&shared, |s, _| {
                    s.active = false;
                    s.paused = false;
                    s.loading = false;
                });
                continue;
            }
            // 停顿分三档：句 / 段 / 章（首尾静音已在解码时裁掉，这里只叠一次）。
            pb.gap_until =
                Some(Instant::now() + pause_for_boundary(boundary, gap_ms.load(Ordering::Relaxed)));
            continue;
        }

        // 句间静音。
        if let Some(until) = pb.gap_until {
            if Instant::now() < until {
                continue;
            }
            pb.gap_until = None;
        }

        let Some(seg) = pb.segments.get(pb.current_idx).cloned() else {
            pb.active = false;
            continue;
        };

        // 播放第 N 段之前先把状态推到宿主（宿主据此发 tts_highlight）。
        if pb.announced != Some(pb.current_idx) {
            pb.announced = Some(pb.current_idx);
            let disclose = pb.cloud_disclosure_pending;
            if disclose {
                pb.cloud_disclosure_pending = false;
                pb.cloud_disclosed = true;
            }
            update_state(&shared, |s, e| {
                s.active = true;
                s.loading = true;
                s.segment_index = pb.current_idx;
                s.total_segments = pb.segments.len();
                s.chapter_title = seg.chapter_title.clone();
                s.current_text = seg.text.clone();
                s.error = None;
                e.degraded = false;
                if disclose {
                    e.hint = Some(tts_hint(
                        shared.english.load(Ordering::Relaxed),
                        TtsHint::SynthesizedSpeech,
                    ));
                }
            });
        }

        let ready = matches!(&pb.prefetched, Some(o) if o.generation == my_gen && o.index == pb.current_idx);
        if !ready {
            if pb.in_flight != Some(pb.current_idx) {
                let _ = job_tx.send(SynthJob {
                    generation: my_gen,
                    index: pb.current_idx,
                    text: seg.text.clone(),
                    voice: pb.voice.clone(),
                    rate: pb.rate,
                    config: pb.config.clone(),
                });
                pb.in_flight = Some(pb.current_idx);
                pb.wait_started = Some(Instant::now());
            }
            let waited = pb.wait_started.map(|at| at.elapsed()).unwrap_or_default();
            if !pb.degraded_flagged && should_flag_degraded(waited, pb.played_any) {
                pb.degraded_flagged = true;
                update_state(&shared, |_, e| {
                    e.degraded = true;
                    e.hint = Some(tts_hint(
                        shared.english.load(Ordering::Relaxed),
                        TtsHint::Slow,
                    ));
                });
            }
            continue;
        }

        let Some(outcome) = pb.prefetched.take() else {
            continue;
        };
        if stop_signal.load(Ordering::SeqCst) || generation.load(Ordering::SeqCst) != my_gen {
            continue;
        }

        let appended = match outcome.result {
            Ok((audio, engine_label)) => match pb.ensure_sink() {
                Ok(()) => {
                    let Some((_, sink)) = pb.session.as_ref() else {
                        continue;
                    };
                    let decode_res =
                        decode_and_trim(audio).map(|(channels, sample_rate, samples)| {
                            sink.append(rodio::buffer::SamplesBuffer::new(
                                channels,
                                sample_rate,
                                samples,
                            ));
                        });
                    match decode_res {
                        Ok(()) => Ok(engine_label),
                        Err(err) => Err(err),
                    }
                }
                Err(_) => Err("未检测到可用的音频输出设备".to_owned()),
            },
            Err(err) => Err(err),
        };

        match appended {
            Ok(engine_label) => {
                pb.playing = true;
                pb.wait_started = None;
                pb.degraded_flagged = false;
                update_state(&shared, |s, e| {
                    s.loading = false;
                    s.engine_label = engine_label.into();
                    s.error = None;
                    e.degraded = false;
                    if e.hint.as_deref()
                        == Some(
                            tts_hint(shared.english.load(Ordering::Relaxed), TtsHint::Slow)
                                .as_str(),
                        )
                    {
                        e.hint = None;
                    }
                });
            }
            Err(err) => {
                // 单段失败：跳过该段继续下一段，连续失败达上限才停整本书。
                let decision = pb.failures.record_failure();
                pb.announced = None;
                let skipped = pb.failures.skipped();
                if decision == FailureDecision::Stop {
                    pb.halt();
                    pb.active = false;
                    update_state(&shared, |s, e| {
                        s.active = false;
                        s.loading = false;
                        s.error = Some(format!(
                            "连续 {MAX_CONSECUTIVE_FAILURES} 段合成失败，已停止朗读：{err}"
                        ));
                        e.skipped = skipped;
                        e.hint = Some(tts_hint(
                            shared.english.load(Ordering::Relaxed),
                            TtsHint::Stopped,
                        ));
                    });
                    continue;
                }
                let failed = pb.current_idx;
                pb.current_idx += 1;
                if pb.current_idx >= pb.segments.len() {
                    pb.halt();
                    pb.active = false;
                    update_state(&shared, |s, e| {
                        s.active = false;
                        s.loading = false;
                        e.skipped = skipped;
                    });
                    continue;
                }
                let boundary =
                    boundary_after(&pb.segments[failed], pb.segments.get(pb.current_idx));
                pb.gap_until = Some(
                    Instant::now() + pause_for_boundary(boundary, gap_ms.load(Ordering::Relaxed)),
                );
                update_state(&shared, |s, e| {
                    s.loading = true;
                    e.skipped = skipped;
                    e.degraded = false;
                    e.hint = Some(tts_hint(
                        shared.english.load(Ordering::Relaxed),
                        TtsHint::Skipped,
                    ));
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefetch_targets_the_next_segment_only() {
        assert_eq!(prefetch_index(0, 3), Some(1));
        assert_eq!(prefetch_index(1, 3), Some(2));
        assert_eq!(prefetch_index(2, 3), None);
        assert_eq!(prefetch_index(0, 0), None);
        assert_eq!(prefetch_index(usize::MAX, 4), None);
    }

    #[test]
    fn single_failure_skips_and_only_consecutive_failures_stop() {
        let mut tracker = FailureTracker::default();
        assert_eq!(tracker.record_failure(), FailureDecision::Skip);
        assert_eq!(tracker.record_failure(), FailureDecision::Skip);
        assert_eq!(tracker.consecutive(), 2);
        assert_eq!(tracker.skipped(), 2);
        // 成功一段即清零连续计数：整本书不会因为零散失败而停。
        tracker.record_success();
        assert_eq!(tracker.consecutive(), 0);
        assert_eq!(tracker.skipped(), 2);
        assert_eq!(tracker.record_failure(), FailureDecision::Skip);
        assert_eq!(tracker.record_failure(), FailureDecision::Skip);
        assert_eq!(tracker.record_failure(), FailureDecision::Stop);
        assert_eq!(tracker.skipped(), 5);
    }

    #[test]
    fn degraded_hint_only_after_prefetch_missed_a_played_segment() {
        assert!(!should_flag_degraded(Duration::from_millis(2_000), false));
        assert!(!should_flag_degraded(
            Duration::from_millis(DEGRADED_HINT_AFTER_MS - 1),
            true
        ));
        assert!(should_flag_degraded(
            Duration::from_millis(DEGRADED_HINT_AFTER_MS),
            true
        ));
    }

    #[test]
    fn segment_gap_defaults_to_350ms_and_is_clamped() {
        assert_eq!(DEFAULT_SEGMENT_GAP_MS, 350);
        assert_eq!(
            segment_gap(DEFAULT_SEGMENT_GAP_MS),
            Duration::from_millis(350)
        );
        assert_eq!(segment_gap(0), Duration::ZERO);
        assert_eq!(segment_gap(9_999), Duration::from_millis(2_000));
    }

    #[test]
    fn duck_envelope_passes_the_request_through_to_the_soundscape_ramp() {
        let start = Instant::now();
        let mut env = DuckEnvelope::default();
        assert!(!env.ducked());

        assert!(env.update(true, start));
        assert!(env.ducked());

        // 停止朗读后立刻交还；1.2 s 保持与 600 ms 斜坡由声景侧 DuckRamp 执行。
        assert!(!env.update(false, start + Duration::from_millis(1)));
        assert!(!env.ducked());

        // 未压低时不该被「停止」事件误触发。
        let mut idle = DuckEnvelope::default();
        assert!(!idle.update(false, start));
    }

    #[test]
    fn duck_target_gain_is_about_minus_twelve_db() {
        let gain = duck_gain();
        assert!((gain - 0.251).abs() < 0.005, "gain={gain}");
        assert_eq!(DUCK_ATTACK_MS, 600);
        assert_eq!(DUCK_HOLD_MS, 1_200);
    }

    fn seg(chapter_index: usize, char_start: usize, char_end: usize) -> TtsSegment {
        TtsSegment {
            chapter_index,
            chapter_title: format!("第 {chapter_index} 章"),
            text: "一句。".to_owned(),
            char_start,
            char_end,
        }
    }

    #[test]
    fn boundary_after_tells_sentence_paragraph_and_chapter_apart() {
        let same_para = seg(0, 0, 4);
        let next_in_para = seg(0, 4, 8);
        // 宿主分句时段落之间占 1 个分隔字符：下一段的起点比上一段的终点大 1。
        let next_para = seg(0, 5, 9);
        let next_chapter = seg(1, 0, 4);

        assert_eq!(
            boundary_after(&same_para, Some(&next_in_para)),
            SegmentBoundary::Sentence
        );
        assert_eq!(
            boundary_after(&same_para, Some(&next_para)),
            SegmentBoundary::Paragraph
        );
        assert_eq!(
            boundary_after(&same_para, Some(&next_chapter)),
            SegmentBoundary::Chapter
        );
        assert_eq!(boundary_after(&same_para, None), SegmentBoundary::BookEnd);
    }

    #[test]
    fn pause_for_boundary_uses_the_three_tiers_and_honours_the_sentence_override() {
        assert_eq!(
            pause_for_boundary(SegmentBoundary::Sentence, SENTENCE_PAUSE_MS),
            Duration::from_millis(350)
        );
        assert_eq!(
            pause_for_boundary(SegmentBoundary::Paragraph, SENTENCE_PAUSE_MS),
            Duration::from_millis(700)
        );
        assert_eq!(
            pause_for_boundary(SegmentBoundary::Chapter, SENTENCE_PAUSE_MS),
            Duration::from_millis(1_200)
        );
        // 整本读完不再叠停顿；句档可由宿主调小，段 / 章两档不动。
        assert_eq!(
            pause_for_boundary(SegmentBoundary::BookEnd, SENTENCE_PAUSE_MS),
            Duration::ZERO
        );
        assert_eq!(
            pause_for_boundary(SegmentBoundary::Sentence, 0),
            Duration::ZERO
        );
        assert_eq!(
            pause_for_boundary(SegmentBoundary::Paragraph, 0),
            Duration::from_millis(700)
        );
    }

    /// 10 ms 一帧的峰值序列：静音帧为 0，有声帧给一个幅度。
    fn peaks(
        silence_head: usize,
        voiced: usize,
        silence_tail: usize,
        voiced_peak: f32,
    ) -> Vec<f32> {
        let mut out = vec![0.0_f32; silence_head];
        out.extend(std::iter::repeat_n(voiced_peak, voiced));
        out.extend(std::iter::repeat_n(0.0_f32, silence_tail));
        out
    }

    #[test]
    fn trim_silence_frames_cuts_head_and_tail_but_keeps_the_margins() {
        // 200 ms 静音 + 100 ms 有声 + 300 ms 静音；保留 head 50 ms / tail 120 ms。
        let frames = peaks(20, 10, 30, 0.5);
        let (start, end) = trim_silence_frames(&frames);
        assert_eq!(start, 15, "head 应保留 50 ms（5 帧）");
        assert_eq!(end, 42, "tail 应保留 120 ms（12 帧）");
        assert_eq!(end - start, 5 + 10 + 12);
    }

    #[test]
    fn trim_uses_a_relative_threshold_not_an_absolute_floor() {
        // 整段很轻（最响帧 0.02，相对 −40 dB 门限 = 0.0002）。
        // 头部 0.001（−60 dBFS）高于相对门限：按绝对 −40 dBFS 会被当静音裁掉，相对口径下必须保留。
        let mut frames = peaks(30, 10, 30, 0.02);
        for frame in frames.iter_mut().take(30) {
            *frame = 0.001;
        }
        let (start, end) = trim_silence_frames(&frames);
        assert_eq!(start, 0, "轻底噪高于相对门限，不该被裁成静音");
        assert_eq!(end, 52);

        // 尾部 0.0001 低于相对门限：该裁的仍然裁到 tail 余量（12 帧）为止。
        let mut frames = peaks(30, 10, 30, 0.02);
        for frame in frames.iter_mut().skip(40) {
            *frame = 0.0001;
        }
        let (start, end) = trim_silence_frames(&frames);
        assert_eq!(start, 25);
        assert_eq!(end, 52, "尾部 0.0001 低于相对门限，裁到 tail 余量为止");
    }

    #[test]
    fn trim_keeps_silent_empty_and_short_audio_untouched() {
        assert_eq!(trim_silence_frames(&[]), (0, 0));
        assert_eq!(trim_silence_frames(&[0.0; 40]), (0, 40));
        // 不够一帧的音频原样保留。
        assert_eq!(trim_silence_bounds(&[0.5, 0.5], 1, 16_000), (0, 2));
        // 起音就在第一帧：只裁尾部。
        let frames = peaks(0, 10, 30, 0.5);
        assert_eq!(trim_silence_frames(&frames), (0, 22));
    }

    /// 手写一个 16-bit PCM 单声道 WAV（不引入新依赖）。
    fn wav_mono_16k(samples: &[i16]) -> Vec<u8> {
        let data_len = (samples.len() * 2) as u32;
        let mut out = Vec::with_capacity(44 + samples.len() * 2);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + data_len).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&16_000u32.to_le_bytes());
        out.extend_from_slice(&(16_000u32 * 2).to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        for s in samples {
            out.extend_from_slice(&s.to_le_bytes());
        }
        out
    }

    #[test]
    fn decode_and_trim_cuts_the_padding_a_synthesizer_leaves_around_a_line() {
        // 300 ms 静音 + 200 ms 有声 + 400 ms 静音：逐句合成自带的首尾静音。
        let sr = 16_000usize;
        let mut samples = vec![0i16; sr * 300 / 1_000];
        samples.extend(std::iter::repeat_n(16_000i16, sr * 200 / 1_000));
        samples.extend(vec![0i16; sr * 400 / 1_000]);
        let original = samples.len();

        let (channels, sample_rate, kept) =
            decode_and_trim(SynthAudio::Wav(wav_mono_16k(&samples))).expect("decode");
        assert_eq!(channels, 1);
        assert_eq!(sample_rate, 16_000);

        // 保留 head 50 ms + 有声 200 ms + tail 120 ms = 370 ms。
        let expected = sr * 370 / 1_000;
        let frame = sr * SILENCE_FRAME_MS as usize / 1_000;
        assert!(
            kept.len().abs_diff(expected) <= frame,
            "kept={} expected≈{}",
            kept.len(),
            expected
        );
        assert!(kept.len() < original, "首尾静音必须被裁掉");
        assert!(kept.iter().any(|s| s.abs() > 0.4), "有声部分必须保留");
    }

    fn seg_text(chapter_index: usize, text: &str) -> TtsSegment {
        TtsSegment {
            chapter_index,
            chapter_title: format!("第 {chapter_index} 章"),
            text: text.to_owned(),
            char_start: 0,
            char_end: text.chars().count(),
        }
    }

    #[test]
    fn sleep_fade_factor_reuses_the_focus_timer_curve() {
        // 与静读计时末 60 s 同一条公式：remaining / 60，clamp 到 0.08..=1.0。
        assert_eq!(sleep_fade_factor(60), 1.0);
        assert_eq!(sleep_fade_factor(120), 1.0);
        assert!((sleep_fade_factor(30) - 0.5).abs() < 1e-6);
        assert!((sleep_fade_factor(6) - 0.1).abs() < 1e-6);
        assert_eq!(sleep_fade_factor(2), 0.08);
        assert_eq!(sleep_fade_factor(0), 0.08);
        assert_eq!(SLEEP_FADE_SECS, 60);
    }

    #[test]
    fn chapter_end_sleep_tracks_remaining_chars_and_the_real_chapter_boundary() {
        // 第 0 章两段（45 + 45 个非空白字符），第 1 章一段（45 字符）。
        let segs = vec![
            seg_text(0, &"甲".repeat(45)),
            seg_text(0, &"乙".repeat(45)),
            seg_text(1, &"丙".repeat(45)),
        ];
        let t0 = Instant::now();
        assert_eq!(remaining_chapter_chars(&segs, 0, 0), 90);
        assert_eq!(remaining_chapter_chars(&segs, 1, 0), 45);
        assert_eq!(remaining_chapter_chars(&segs, 2, 0), 0);

        // 4.5 字符/秒：第 0 章从第 0 段起共 90 字 → 20 s。
        let mut sleep = ChapterEndSleep::start(0, 0, t0);
        assert_eq!(sleep.current_segment(), 0);
        assert_eq!(sleep.remaining_secs(&segs, 1.0, t0), 20);
        // 在首段内过了 5 s（消耗 22.5 字）→ 剩 67.5 字 → 15 s。
        assert_eq!(
            sleep.remaining_secs(&segs, 1.0, t0 + Duration::from_secs(5)),
            15
        );
        // 倍速 2.0 → 字符/秒翻倍 → 10 s。
        assert_eq!(sleep.remaining_secs(&segs, 2.0, t0), 10);
        // 段推进：从第二段起点重新计时，只剩本段 45 字 → 10 s。
        sleep.observe(1, false, t0 + Duration::from_secs(10));
        assert_eq!(sleep.current_segment(), 1);
        assert_eq!(
            sleep.remaining_secs(&segs, 1.0, t0 + Duration::from_secs(10)),
            10
        );
        // 暂停期间不前进：同一时刻估值不变。
        let paused_at = t0 + Duration::from_secs(13);
        sleep.observe(1, true, paused_at);
        assert_eq!(sleep.remaining_secs(&segs, 1.0, paused_at), 10);
        // 真实章界：第 1 章的第 2 段（下标 2）已越过锚定章 0；仍在第 0 章则没有。
        assert!(!chapter_passed(&segs, 0, 0));
        assert!(!chapter_passed(&segs, 1, 0));
        assert!(chapter_passed(&segs, 2, 0));
        assert!(!chapter_passed(&segs, 5, 0));
        // 锚定章是最后一章：估值为该章全部字符。
        let last = ChapterEndSleep::start(1, 2, t0);
        assert_eq!(last.remaining_secs(&segs, 1.0, t0), 10);
    }

    #[test]
    fn tts_hints_carry_cloud_fallback_disclosure_and_chapter_end_in_both_locales() {
        for hint in [
            TtsHint::CloudUnavailable,
            TtsHint::SynthesizedSpeech,
            TtsHint::ChapterEnd,
        ] {
            let zh = tts_hint(false, hint);
            let en = tts_hint(true, hint);
            assert!(!zh.trim().is_empty(), "{hint:?} zh");
            assert!(!en.trim().is_empty(), "{hint:?} en");
            assert_ne!(zh, en, "{hint:?} 必须中英成对");
        }
        assert!(tts_hint(false, TtsHint::CloudUnavailable).contains("401"));
        assert!(tts_hint(true, TtsHint::CloudUnavailable).contains("401"));
        assert_eq!(
            tts_hint(false, TtsHint::SynthesizedSpeech),
            "这是合成语音，不是真人录音。"
        );
        assert_eq!(
            tts_hint(true, TtsHint::SynthesizedSpeech),
            "This is synthesized speech, not a human recording."
        );
        assert!(tts_hint(false, TtsHint::ChapterEnd).contains("本章末"));
        assert!(tts_hint(true, TtsHint::ChapterEnd).contains("chapter"));
    }
}
