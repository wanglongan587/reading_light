pub use glow_core::tts::*;

use glow_core::book_context::TtsSegment;
use std::{
    io::Cursor,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

/// 句间静音：段与段之间留一次呼吸（可配置，0 表示紧贴）。
pub const DEFAULT_SEGMENT_GAP_MS: u64 = 350;
/// 等待当前段音频超过这个时间、且预取没赶上时，状态条给一次「合成稍慢」的温和提示。
pub const DEGRADED_HINT_AFTER_MS: u64 = 400;
/// 连续这么多段失败才停止整本书；单段失败只跳过该段。
pub const MAX_CONSECUTIVE_FAILURES: u32 = 3;

/// 听书时声景压低的目标增益（dB）。宿主当前只能向声景发布尔压低请求，
/// 声景侧的落点增益为 0.24（≈ -12.4 dB），与本常量同量级。
/// （仅由本文件单测消费，落地数值型接口后由 features.rs 使用。）
#[allow(dead_code)]
pub const DUCK_GAIN_DB: f32 = -12.0;
/// 压低斜坡时长（毫秒）。**当前宿主无法按此斜坡驱动**：`SoundscapeHandle::set_ducking`
/// 只接受布尔值，实际平滑由 `soundscape.rs` 的逐采样指数平滑决定（时间常数约 19 ms）。
/// 本常量写明规格取值，落地需要声景侧暴露数值型压低接口（见 lane 报告「需要别人配合」）。
#[allow(dead_code)]
pub const DUCK_ATTACK_MS: u64 = 600;
/// 朗读停止后延迟这么久才恢复声景，避免句间停顿把背景声景「抽走又弹回」。
pub const DUCK_RELEASE_DELAY_MS: u64 = 1_200;

/// `DUCK_GAIN_DB` 对应的线性增益（约 0.251）。
#[allow(dead_code)]
pub fn duck_gain() -> f32 {
    10f32.powf(DUCK_GAIN_DB / 20.0)
}

/// 声景压低的时间策略（纯逻辑）：听书时立刻压低，停止后延迟 [`DUCK_RELEASE_DELAY_MS`] 再恢复。
#[derive(Debug, Default)]
pub struct DuckEnvelope {
    ducked: bool,
    last_wanted_at: Option<Instant>,
}

impl DuckEnvelope {
    /// `want_duck` 是「此刻是否正在朗读」，`now` 由调用方给（便于单测）。
    pub fn update(&mut self, want_duck: bool, now: Instant) -> bool {
        if want_duck {
            self.ducked = true;
            self.last_wanted_at = Some(now);
            return true;
        }
        if !self.ducked {
            return false;
        }
        match self.last_wanted_at {
            Some(at)
                if now.saturating_duration_since(at)
                    < Duration::from_millis(DUCK_RELEASE_DELAY_MS) =>
            {
                true
            }
            _ => {
                self.ducked = false;
                self.last_wanted_at = None;
                false
            }
        }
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

    /// 句间静音（毫秒，钳制在 0–2000）。宿主 UI 尚未暴露该开关，默认 [`DEFAULT_SEGMENT_GAP_MS`]。
    #[allow(dead_code)]
    pub fn set_gap_ms(&self, ms: u64) {
        self.gap_ms.store(ms.min(2_000), Ordering::Relaxed);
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
        let result = synthesize_with_config(&job.config, &job.text, &job.voice, job.rate)
            .map_err(|err| err.to_string());
        if out_tx
            .send(SynthOutcome {
                generation: job.generation,
                index: job.index,
                result,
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
            pb.current_idx += 1;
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
            pb.gap_until = Some(Instant::now() + segment_gap(gap_ms.load(Ordering::Relaxed)));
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
            update_state(&shared, |s, e| {
                s.active = true;
                s.loading = true;
                s.segment_index = pb.current_idx;
                s.total_segments = pb.segments.len();
                s.chapter_title = seg.chapter_title.clone();
                s.current_text = seg.text.clone();
                s.error = None;
                e.degraded = false;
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
                        match audio {
                            SynthAudio::Mp3(bytes) => rodio::Decoder::new_mp3(Cursor::new(bytes))
                                .map(|src| sink.append(src)),
                            SynthAudio::Wav(bytes) => rodio::Decoder::new_wav(Cursor::new(bytes))
                                .map(|src| sink.append(src)),
                        };
                    match decode_res {
                        Ok(()) => Ok(engine_label),
                        Err(err) => Err(format!("音频解码失败：{err}")),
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
                pb.gap_until = Some(Instant::now() + segment_gap(gap_ms.load(Ordering::Relaxed)));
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
    fn duck_envelope_ducks_at_once_and_releases_after_the_delay() {
        let start = Instant::now();
        let mut env = DuckEnvelope::default();
        assert!(!env.ducked());

        assert!(env.update(true, start));
        assert!(env.ducked());

        // 停止朗读后 1.2 s 内仍保持压低，避免句间停顿把背景声景抽走又弹回。
        let just_after_stop = start + Duration::from_millis(DUCK_RELEASE_DELAY_MS - 1);
        assert!(env.update(false, just_after_stop));
        assert!(env.ducked());

        let after_delay = start + Duration::from_millis(DUCK_RELEASE_DELAY_MS);
        assert!(!env.update(false, after_delay));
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
        assert_eq!(DUCK_RELEASE_DELAY_MS, 1_200);
    }
}
