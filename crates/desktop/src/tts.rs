pub use glow_core::tts::*;

use glow_core::book_context::TtsSegment;
use std::{
    io::Cursor,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    time::Duration,
};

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
    #[allow(dead_code)]
    SetVolume(f32),
}

struct SharedTtsStatus {
    inner: Mutex<TtsStatus>,
    on_change: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl SharedTtsStatus {
    fn new(on_change: Option<Arc<dyn Fn() + Send + Sync>>) -> Self {
        Self {
            inner: Mutex::new(TtsStatus::default()),
            on_change,
        }
    }
}

pub struct TtsPlayer {
    cmd_tx: mpsc::Sender<TtsCommand>,
    status: Arc<SharedTtsStatus>,
    generation: Arc<AtomicU64>,
    stop_signal: Arc<AtomicBool>,
}

impl TtsPlayer {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self::new_with_notifier(None)
    }

    pub fn new_with_notifier(on_change: Option<Arc<dyn Fn() + Send + Sync>>) -> Self {
        let _ = rustls::crypto::ring::default_provider().install_default();
        let (cmd_tx, cmd_rx) = mpsc::channel::<TtsCommand>();
        let status = Arc::new(SharedTtsStatus::new(on_change));
        let generation = Arc::new(AtomicU64::new(0));
        let stop_signal = Arc::new(AtomicBool::new(false));

        let status_bg = Arc::clone(&status);
        let gen_bg = Arc::clone(&generation);
        let stop_bg = Arc::clone(&stop_signal);

        std::thread::Builder::new()
            .name("glow-tts".into())
            .spawn(move || {
                tts_worker_loop(cmd_rx, status_bg, gen_bg, stop_bg);
            })
            .expect("spawn glow-tts thread");

        Self {
            cmd_tx,
            status,
            generation,
            stop_signal,
        }
    }

    pub fn status(&self) -> TtsStatus {
        self.status
            .inner
            .lock()
            .map(|guard| guard.clone())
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

fn update_status(status: &Arc<SharedTtsStatus>, edit: impl FnOnce(&mut TtsStatus)) {
    if let Ok(mut guard) = status.inner.lock() {
        edit(&mut guard);
    }
    if let Some(cb) = &status.on_change {
        cb();
    }
}

fn tts_worker_loop(
    cmd_rx: mpsc::Receiver<TtsCommand>,
    status: Arc<SharedTtsStatus>,
    generation: Arc<AtomicU64>,
    stop_signal: Arc<AtomicBool>,
) {
    let mut segments: Vec<TtsSegment> = Vec::new();
    let mut voice = VOICES[0].id.to_owned();
    let mut rate = 1.0_f32;
    let mut volume = 0.9_f32;
    let mut config = TtsRuntimeConfig::default();
    let mut current_idx = 0usize;
    let mut active = false;
    let mut paused = false;
    let mut active_sink: Option<(rodio::OutputStream, rodio::Sink)> = None;

    loop {
        let recv_result = if active && !paused {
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
                    if let Some((_, sink)) = active_sink.take() {
                        sink.stop();
                    }
                    segments = next_segs;
                    voice = next_voice;
                    rate = next_rate.clamp(0.5, 2.0);
                    volume = next_vol.clamp(0.05, 1.0);
                    config = next_config;
                    current_idx = start_index.min(segments.len().saturating_sub(1));
                    active = !segments.is_empty();
                    paused = false;
                    update_status(&status, |s| {
                        s.active = active;
                        s.paused = false;
                        s.loading = active;
                        s.segment_index = current_idx;
                        s.total_segments = segments.len();
                        s.error = None;
                        if let Some(seg) = segments.get(current_idx) {
                            s.chapter_title = seg.chapter_title.clone();
                            s.current_text = seg.text.clone();
                        }
                    });
                }
                TtsCommand::Pause => {
                    paused = true;
                    if let Some((_, sink)) = &active_sink {
                        sink.pause();
                    }
                    update_status(&status, |s| s.paused = true);
                }
                TtsCommand::Resume => {
                    paused = false;
                    if let Some((_, sink)) = &active_sink {
                        sink.play();
                    }
                    update_status(&status, |s| s.paused = false);
                }
                TtsCommand::Stop => {
                    active = false;
                    paused = false;
                    if let Some((_, sink)) = active_sink.take() {
                        sink.stop();
                    }
                    update_status(&status, |s| {
                        s.active = false;
                        s.paused = false;
                        s.loading = false;
                    });
                }
                TtsCommand::Jump(idx) => {
                    if !segments.is_empty() {
                        if let Some((_, sink)) = active_sink.take() {
                            sink.stop();
                        }
                        current_idx = idx.min(segments.len() - 1);
                        active = true;
                        paused = false;
                        update_status(&status, |s| {
                            s.active = true;
                            s.paused = false;
                            s.loading = true;
                            s.segment_index = current_idx;
                            s.error = None;
                            if let Some(seg) = segments.get(current_idx) {
                                s.chapter_title = seg.chapter_title.clone();
                                s.current_text = seg.text.clone();
                            }
                        });
                    }
                }
                TtsCommand::SetVolume(vol) => {
                    volume = vol;
                    if let Some((_, sink)) = &active_sink {
                        sink.set_volume(volume);
                    }
                }
            },
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }

        if !active || paused {
            continue;
        }

        if let Some((_, sink)) = &active_sink {
            if !sink.empty() {
                continue;
            }
            active_sink = None;
            current_idx += 1;
            if current_idx >= segments.len() {
                active = false;
                update_status(&status, |s| {
                    s.active = false;
                    s.paused = false;
                    s.loading = false;
                });
                continue;
            }
        }

        let Some(seg) = segments.get(current_idx).cloned() else {
            active = false;
            continue;
        };
        let my_gen = generation.load(Ordering::SeqCst);
        update_status(&status, |s| {
            s.active = true;
            s.loading = true;
            s.segment_index = current_idx;
            s.total_segments = segments.len();
            s.chapter_title = seg.chapter_title.clone();
            s.current_text = seg.text.clone();
            s.error = None;
        });

        let synth_outcome = synthesize_with_config(&config, &seg.text, &voice, rate);

        if stop_signal.load(Ordering::SeqCst) || generation.load(Ordering::SeqCst) != my_gen {
            continue;
        }

        match synth_outcome {
            Ok((audio, engine_label)) => {
                match crate::soundscape::try_default_output_stream()
                    .map_err(anyhow::Error::from)
                    .and_then(|(stream, handle)| {
                        rodio::Sink::try_new(&handle)
                            .map_err(anyhow::Error::from)
                            .map(|sink| (stream, sink))
                    }) {
                    Ok((stream, sink)) => {
                        let decode_res = match audio {
                            SynthAudio::Mp3(bytes) => rodio::Decoder::new_mp3(Cursor::new(bytes))
                                .map(|src| sink.append(src)),
                            SynthAudio::Wav(bytes) => rodio::Decoder::new_wav(Cursor::new(bytes))
                                .map(|src| sink.append(src)),
                        };
                        match decode_res {
                            Ok(()) => {
                                sink.set_volume(volume);
                                active_sink = Some((stream, sink));
                                update_status(&status, |s| {
                                    s.loading = false;
                                    s.engine_label = engine_label.into();
                                    s.error = None;
                                });
                            }
                            Err(e) => {
                                active = false;
                                update_status(&status, |s| {
                                    s.active = false;
                                    s.loading = false;
                                    s.error = Some(format!("音频解码失败：{e}"));
                                });
                            }
                        }
                    }
                    Err(_) => {
                        active = false;
                        update_status(&status, |s| {
                            s.active = false;
                            s.loading = false;
                            s.error = Some("未检测到可用的音频输出设备".into());
                        });
                    }
                }
            }
            Err(err) => {
                active = false;
                update_status(&status, |s| {
                    s.active = false;
                    s.loading = false;
                    s.error = Some(err.to_string());
                });
            }
        }
    }
}
