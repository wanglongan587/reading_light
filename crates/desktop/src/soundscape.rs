use glow_core::SoundscapeMix;
use rodio::Source;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    time::Duration,
};

const SAMPLE_RATE: u32 = 44_100;
const CHANNELS: u16 = 2;
const FADE_IN_SECONDS: f64 = 0.35;
const FADE_OUT_SECONDS: f64 = 0.26;

/// TTS ducking target in dB (DESIGN §8 第 18 项).
pub const DUCK_GAIN_DB: f32 = -12.0;
/// Linear ducking floor: the soundscape sits at [`DUCK_GAIN_DB`] while a book is read.
pub fn duck_gain() -> f32 {
    10f32.powf(DUCK_GAIN_DB / 20.0)
}
/// Attack ramp: the soundscape takes this long to fall from unity to [`duck_gain`].
pub const DUCK_ATTACK_MS: u64 = 600;
/// Hold: after the duck request is withdrawn the soundscape stays down this long, so a
/// pause between two sentences does not pull the bed away and bounce it back.
pub const DUCK_HOLD_MS: u64 = 1_200;
/// Release ramp back to unity. DESIGN §8 第 18 项 does not name a release length; the
/// attack length is reused so the bed comes back as gently as it left (researcher's
/// setting, flagged in `docs/lanes/audio.md`).
pub const DUCK_RELEASE_MS: u64 = 600;

/// Attack / hold / release envelope for TTS ducking (DESIGN §8 第 18 项).
///
/// The host used to hand over a boolean that was smoothed with a one-pole filter
/// (τ ≈ 19 ms), which made the bed jump out from under the voice. The ramp is linear in
/// amplitude and derived from the sampling rate, so its duration is the specified one at
/// any rate; the state is `f64` so a 600 ms ramp does not accumulate rounding drift.
struct DuckRamp {
    gain: f64,
    hold_frames: u64,
    hold_frames_max: u64,
    attack_step: f64,
    release_step: f64,
}

impl DuckRamp {
    fn new(fs: f64) -> Self {
        let floor = duck_gain() as f64;
        let attack_frames = (DUCK_ATTACK_MS as f64 / 1000.0 * fs).max(1.0);
        let release_frames = (DUCK_RELEASE_MS as f64 / 1000.0 * fs).max(1.0);
        Self {
            gain: 1.0,
            hold_frames: 0,
            hold_frames_max: (DUCK_HOLD_MS as f64 / 1000.0 * fs).round() as u64,
            attack_step: (1.0 - floor) / attack_frames,
            release_step: (1.0 - floor) / release_frames,
        }
    }

    /// Advance one frame and return the gain to apply. `want_duck` is the host's duck
    /// request for this frame; re-requesting during a release resumes the attack from
    /// the current level instead of jumping.
    fn advance(&mut self, want_duck: bool) -> f32 {
        let floor = duck_gain() as f64;
        if want_duck {
            self.hold_frames = self.hold_frames_max;
            self.gain = (self.gain - self.attack_step).max(floor);
        } else if self.gain < 1.0 {
            if self.hold_frames > 0 {
                self.hold_frames -= 1;
            } else {
                self.gain = (self.gain + self.release_step).min(1.0);
            }
        }
        self.gain as f32
    }

    #[cfg(test)]
    fn gain(&self) -> f32 {
        self.gain as f32
    }
}

/// `ln(1000)` — amplitude decay of 60 dB expressed as a natural-log exponent.
const LN_1000: f64 = 6.907_755_278_982_137;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundscapePreset {
    Rain,
    Fireplace,
    Breeze,
    Cosmos,
    Train,
    Piano,
}

impl SoundscapePreset {
    pub const ALL: [Self; 6] = [
        Self::Rain,
        Self::Fireplace,
        Self::Breeze,
        Self::Cosmos,
        Self::Train,
        Self::Piano,
    ];

    /// Compact 4-channel bar shown directly in the sidebar quick strip.
    #[allow(dead_code)]
    pub const SIDEBAR_QUICK: [Self; 4] = [Self::Rain, Self::Fireplace, Self::Breeze, Self::Cosmos];

    #[allow(dead_code)]
    pub fn index(self) -> usize {
        match self {
            Self::Rain => 0,
            Self::Fireplace => 1,
            Self::Breeze => 2,
            Self::Cosmos => 3,
            Self::Train => 4,
            Self::Piano => 5,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Rain => "rain",
            Self::Fireplace => "fireplace",
            Self::Breeze => "breeze",
            Self::Cosmos => "cosmos",
            Self::Train => "train",
            Self::Piano => "piano",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "rain" => Some(Self::Rain),
            "fireplace" => Some(Self::Fireplace),
            "breeze" => Some(Self::Breeze),
            "cosmos" => Some(Self::Cosmos),
            "train" => Some(Self::Train),
            "piano" => Some(Self::Piano),
            _ => None,
        }
    }

    pub fn for_theme(theme_id: &str) -> Self {
        match theme_id {
            "paper" | "kiki" | "lantern" => Self::Fireplace,
            "night" | "howl" => Self::Breeze,
            "prism" => Self::Cosmos,
            "spirited" => Self::Train,
            _ => Self::Rain,
        }
    }

    pub fn label(self) -> &'static str {
        self.label_for(false)
    }

    pub fn label_for(self, en: bool) -> &'static str {
        match (self, en) {
            (Self::Rain, false) => "天空细雨",
            (Self::Fireplace, false) => "壁炉微光",
            (Self::Breeze, false) => "静夜微风",
            (Self::Cosmos, false) => "黑曜星穹",
            (Self::Train, false) => "浅海电车",
            (Self::Piano, false) => "治愈琴韵",
            (Self::Rain, true) => "Soft Rain",
            (Self::Fireplace, true) => "Hearth Fire",
            (Self::Breeze, true) => "Night Breeze",
            (Self::Cosmos, true) => "Night Sky",
            (Self::Train, true) => "Sea Tram",
            (Self::Piano, true) => "Gentle Piano",
        }
    }

    #[allow(dead_code)]
    pub fn short_label(self) -> &'static str {
        self.short_label_for(false)
    }

    pub fn short_label_for(self, en: bool) -> &'static str {
        match (self, en) {
            (Self::Rain, false) => "细雨",
            (Self::Fireplace, false) => "壁炉",
            (Self::Breeze, false) => "微风",
            (Self::Cosmos, false) => "星穹",
            (Self::Train, false) => "海轨",
            (Self::Piano, false) => "琴韵",
            (Self::Rain, true) => "Rain",
            (Self::Fireplace, true) => "Hearth",
            (Self::Breeze, true) => "Breeze",
            (Self::Cosmos, true) => "Sky",
            (Self::Train, true) => "Tram",
            (Self::Piano, true) => "Piano",
        }
    }

    #[allow(dead_code)]
    pub fn subtitle(self) -> &'static str {
        self.subtitle_for(false)
    }

    pub fn subtitle_for(self, en: bool) -> &'static str {
        match (self, en) {
            (Self::Rain, false) => "粉红雨幕 · 檐下水滴",
            (Self::Fireplace, false) => "深沉暖流 · 木柴轻响",
            (Self::Breeze, false) => "双频林风 · 远景夜虫",
            (Self::Cosmos, false) => "大九和弦 · 水晶风铃",
            (Self::Train, false) => "铁轨轻律 · 浅海潮汐",
            (Self::Piano, false) => "温柔电钢 · 轻缓五声琶音",
            (Self::Rain, true) => "Gentle rainfall · eaves droplets",
            (Self::Fireplace, true) => "Warm ember glow · soft crackle",
            (Self::Breeze, true) => "Forest wind · distant night crickets",
            (Self::Cosmos, true) => "Warm ninth chords · soft wind chimes",
            (Self::Train, true) => "Rhythmic rails · coastal tide",
            (Self::Piano, true) => "Electric piano · calm pentatonic notes",
        }
    }

    pub fn mix_value(self, mix: &SoundscapeMix) -> f32 {
        match self {
            Self::Rain => mix.rain,
            Self::Fireplace => mix.fireplace,
            Self::Breeze => mix.breeze,
            Self::Cosmos => mix.cosmos,
            Self::Train => mix.train,
            Self::Piano => mix.piano,
        }
    }

    pub fn set_mix_value(self, mix: &mut SoundscapeMix, value: f32) {
        let clamped = value.clamp(0.0, 1.0);
        match self {
            Self::Rain => mix.rain = clamped,
            Self::Fireplace => mix.fireplace = clamped,
            Self::Breeze => mix.breeze = clamped,
            Self::Cosmos => mix.cosmos = clamped,
            Self::Train => mix.train = clamped,
            Self::Piano => mix.piano = clamped,
        }
        mix.recipe = None;
    }
}

pub const MIXER_RECIPES: &[(&str, &str, &str)] = &[
    ("rain_hearth", "雨夜炉火", "细雨 + 壁炉 + 轻琴"),
    ("sea_train", "浅海列车", "海轨电车 + 微风 + 琴韵"),
    ("camphor_rain", "古樟晴雨", "林间细雨 + 微风 + 轻琴"),
    ("midnight_study", "深夜自习", "星穹 + 壁炉 + 细雨"),
    ("music_box", "林间琴房", "治愈琴韵 + 微风 + 星穹"),
];

pub fn mixer_recipe_text(
    id: &str,
    title_zh: &'static str,
    hint_zh: &'static str,
    en: bool,
) -> (&'static str, &'static str) {
    if !en {
        return (title_zh, hint_zh);
    }
    match id {
        "rain_hearth" => ("Rainy Hearth", "Rain + Hearth + Soft Piano"),
        "sea_train" => ("Coastal Tram", "Sea Tram + Breeze + Piano"),
        "camphor_rain" => ("Forest Shower", "Soft Rain + Breeze + Piano"),
        "midnight_study" => ("Late Study", "Night Sky + Hearth + Rain"),
        "music_box" => ("Music Room", "Gentle Piano + Breeze + Sky"),
        _ => (title_zh, hint_zh),
    }
}

/// Native procedural audio event pulses emitted directly from synthesis triggers
/// (piano arpeggio note triggers and fireplace crackle bursts).
#[derive(Debug)]
pub struct SoundscapeEventSignals {
    pub piano_pulse: AtomicU32,
    pub crackle_pulse: AtomicU32,
}

impl Default for SoundscapeEventSignals {
    fn default() -> Self {
        Self::new()
    }
}

impl SoundscapeEventSignals {
    pub fn new() -> Self {
        Self {
            piano_pulse: AtomicU32::new(0.0_f32.to_bits()),
            crackle_pulse: AtomicU32::new(0.0_f32.to_bits()),
        }
    }

    #[inline]
    pub fn trigger_piano(&self, strength: f32) {
        self.piano_pulse
            .store(strength.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    #[inline]
    pub fn trigger_crackle(&self, strength: f32) {
        self.crackle_pulse
            .store(strength.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    #[inline]
    pub fn take_piano(&self) -> f32 {
        f32::from_bits(self.piano_pulse.swap(0.0_f32.to_bits(), Ordering::Relaxed)).clamp(0.0, 1.0)
    }

    #[inline]
    pub fn take_crackle(&self) -> f32 {
        f32::from_bits(
            self.crackle_pulse
                .swap(0.0_f32.to_bits(), Ordering::Relaxed),
        )
        .clamp(0.0, 1.0)
    }
}

/// Thread-safe handle allowing live per-track gain adjustments, TTS ducking,
/// and smooth click-free cosine fade-out on a running multi-track soundscape.
#[derive(Clone)]
pub struct SoundscapeHandle {
    stop_flag: Arc<AtomicBool>,
    track_gains: Arc<[AtomicU32; 6]>,
    duck_requested: Arc<AtomicBool>,
}

impl SoundscapeHandle {
    pub fn trigger_fade_out(&self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }

    pub fn apply_mix(&self, mix: &SoundscapeMix) {
        let m = mix.clamped();
        let vals = [m.rain, m.fireplace, m.breeze, m.cosmos, m.train, m.piano];
        for (slot, v) in self.track_gains.iter().zip(vals) {
            slot.store(v.to_bits(), Ordering::Relaxed);
        }
    }

    #[allow(dead_code)]
    pub fn set_track_gain(&self, track: SoundscapePreset, gain: f32) {
        self.track_gains[track.index()].store(gain.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    /// Duck background soundscape volume while TTS audiobook playback is active.
    ///
    /// The timing (600 ms attack, 1.2 s hold, 600 ms release, −12 dB) lives in the audio
    /// thread's [`DuckRamp`], so every caller only has to say *whether* a book is being
    /// read. All six call sites (`app/features.rs` ×2, `app/mod.rs` ×2, `radio.rs` ×2)
    /// already pass a bool, so the signature is unchanged.
    pub fn set_ducking(&self, active: bool) {
        self.duck_requested.store(active, Ordering::Relaxed);
    }
}

#[derive(Clone)]
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn signed(&mut self) -> f32 {
        let v = (self.next_u64() >> 40) as f32 / ((1u32 << 24) as f32);
        v * 2.0 - 1.0
    }

    fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / ((1u32 << 24) as f32)
    }

    /// Uniform in `(0, 1]` — safe to take a logarithm of (never exactly zero).
    fn unit_open(&mut self) -> f64 {
        1.0 - self.unit() as f64
    }
}

/// Inter-event interval of a Poisson process with `rate_hz` events per second,
/// expressed in frames: `Δ = −ln(u)/λ` with `u` uniform in `(0, 1]`.
///
/// A uniform `A + rng % B` gap makes every event sound like a metronome; an
/// exponential gap has no lower edge and the same mean, so the event density is
/// unchanged while the rhythm stops being periodic.
fn poisson_gap_frames(u: f64, rate_hz: f64, fs: f64) -> f64 {
    -(u.clamp(1e-12, 1.0).ln()) / rate_hz.max(1e-6) * fs
}

/// Bubble damping `d = 0.043·f + 0.0014·f^1.5` (1/s) — van den Doel, *Physically-based
/// Models for Liquid Sounds* (ACM TAP 2(4), 2005), eq. (3) merged with Minnaert.
/// This frequency–damping relation is one of the two cues that make a decaying
/// sinusoid read as a liquid sound instead of an electronic beep.
fn bubble_damping(freq_hz: f64) -> f64 {
    0.043 * freq_hz + 0.0014 * freq_hz.powf(1.5)
}

/// T60 (seconds) for a mode damped at `damping` (1/s): `T60 = ln(1000)/d`.
fn t60_from_damping(damping: f64) -> f64 {
    LN_1000 / damping
}

fn bubble_t60(freq_hz: f64) -> f64 {
    t60_from_damping(bubble_damping(freq_hz))
}

/// Per-sample amplitude multiplier that reaches −60 dB after `t60` seconds.
fn decay_per_sample(t60: f64, fs: f64) -> f32 {
    (-LN_1000 / (t60.max(1e-4) * fs)).exp() as f32
}

/// One-pole smoothing coefficient for a corner frequency in Hz (sampling-rate aware).
fn one_pole_coeff(corner_hz: f64, fs: f64) -> f32 {
    1.0 - (-std::f64::consts::TAU * corner_hz / fs).exp() as f32
}

/// Pole of a leaky integrator whose corner stays at `corner_hz` for any sampling rate.
fn leaky_pole(corner_hz: f64, fs: f64) -> f32 {
    (-std::f64::consts::TAU * corner_hz / fs).exp() as f32
}

/// Number of basis branches of the pink-noise filter bank: log-spaced one-pole
/// lowpasses, alternating-sign (highpass-ish) poles that shape the top octave, and
/// one white branch.
const PINK_LOWPASS_BRANCHES: usize = 10;
const PINK_ALT_BRANCHES: usize = 3;
const PINK_BASIS: usize = PINK_LOWPASS_BRANCHES + PINK_ALT_BRANCHES + 1;
const PINK_CORNER_MIN_HZ: f64 = 8.0;
const PINK_CORNER_MAX_HZ: f64 = 18_000.0;
const PINK_PROBE_MIN_HZ: f64 = 20.0;
const PINK_PROBE_MAX_HZ: f64 = 20_000.0;
/// RMS the filter produces for uniform white input in `[-1, 1]`; matches the level of
/// the previous Paul Kellet 44.1 kHz filter so bed loudness is unchanged.
const PINK_TARGET_RMS: f64 = 0.192;

/// Sampling-rate independent pink noise.
///
/// The Paul Kellet coefficients the project used are only valid at 44.1 kHz. Instead of
/// hard-coding a second set for 48 kHz, the filter is *designed* for the rate it runs
/// at: a bank of one-pole sections with log-spaced corners (in Hz) is driven by
/// independent white noise per branch — so the branch powers add — and the branch
/// weights are fitted by non-negative least squares so that the summed power response
/// is `1/f` over 20 Hz – 20 kHz. A branch with pole 0 is exactly white, which is how the
/// flat top octave above the highest corner is represented.
#[derive(Clone)]
struct PinkFilter {
    poles: [f64; PINK_BASIS],
    in_gains: [f64; PINK_BASIS],
    states: [f64; PINK_BASIS],
    active: usize,
    norm: f64,
    rng: Rng,
}

/// Solve `a·x = b` by Gaussian elimination with partial pivoting (test/support helper
/// for the pink-noise design; `a` is square, `n` is its dimension).
fn solve_linear<const N: usize>(a: &mut [[f64; N]; N], b: &mut [f64; N]) -> [f64; N] {
    let n = b.len();
    for col in 0..n {
        let mut pivot = col;
        for row in col + 1..n {
            if a[row][col].abs() > a[pivot][col].abs() {
                pivot = row;
            }
        }
        a.swap(col, pivot);
        b.swap(col, pivot);
        if a[col][col].abs() < 1e-30 {
            continue;
        }
        for row in col + 1..n {
            let factor = a[row][col] / a[col][col];
            // The pivot row is copied out first: the update below borrows `a[row]` mutably,
            // so it cannot keep reading `a[col]` at the same time.
            let pivot_row = a[col];
            for (cell, pivot) in a[row][col..n].iter_mut().zip(&pivot_row[col..n]) {
                *cell -= factor * pivot;
            }
            b[row] -= factor * b[col];
        }
    }
    let mut x = [0.0_f64; N];
    for row in (0..n).rev() {
        if a[row][row].abs() < 1e-30 {
            continue;
        }
        let mut acc = b[row];
        for c in row + 1..n {
            acc -= a[row][c] * x[c];
        }
        x[row] = acc / a[row][row];
    }
    x
}

/// Power response `|H(e^{jω})|²` of one basis branch `y = p·y + (1−|p|)·x`.
fn pink_basis_power(pole: f64, freq_hz: f64, fs: f64) -> f64 {
    let w = std::f64::consts::TAU * freq_hz / fs;
    let re = 1.0 - pole * w.cos();
    let im = pole * w.sin();
    let g = 1.0 - pole.abs();
    g * g / (re * re + im * im)
}

impl PinkFilter {
    fn new(fs: f64, seed: u64) -> Self {
        let mut poles = [0.0_f64; PINK_BASIS];
        let fmax = PINK_CORNER_MAX_HZ.min(0.45 * fs);
        let ratio = (fmax / PINK_CORNER_MIN_HZ).powf(1.0 / (PINK_LOWPASS_BRANCHES as f64 - 1.0));
        for (i, pole) in poles.iter_mut().enumerate().take(PINK_LOWPASS_BRANCHES) {
            let corner = PINK_CORNER_MIN_HZ * ratio.powi(i as i32);
            *pole = (-std::f64::consts::TAU * corner / fs).exp();
        }
        for (j, frac) in [0.10_f64, 0.20, 0.35].iter().enumerate() {
            poles[PINK_LOWPASS_BRANCHES + j] = -(-std::f64::consts::TAU * frac).exp();
        }
        // Branch `PINK_BASIS - 1` keeps pole 0: a pure white (feed-through) branch.

        // Probe frequencies: quarter-octave steps across the audible band.
        let mut probes = [0.0_f64; 64];
        let mut probe_count = 0usize;
        let probe_hi = PINK_PROBE_MAX_HZ.min(0.45 * fs);
        for k in 0..64 {
            let f = PINK_PROBE_MIN_HZ * 2f64.powf(k as f64 / 4.0);
            if f > probe_hi {
                break;
            }
            probes[probe_count] = f;
            probe_count += 1;
        }

        // Relative-error least squares for the branch power weights, dropping any
        // branch the unconstrained fit wants to make negative (non-negative LS).
        let mut active = [true; PINK_BASIS];
        let mut weights = [0.0_f64; PINK_BASIS];
        loop {
            let mut ata = [[0.0_f64; PINK_BASIS]; PINK_BASIS];
            let mut atb = [0.0_f64; PINK_BASIS];
            for &f in probes.iter().take(probe_count) {
                let target = 1.0 / f;
                let weight = 1.0 / (target * target);
                let mut row = [0.0_f64; PINK_BASIS];
                for (i, r) in row.iter_mut().enumerate() {
                    *r = pink_basis_power(poles[i], f, fs);
                }
                for i in 0..PINK_BASIS {
                    if !active[i] {
                        continue;
                    }
                    atb[i] += weight * row[i] * target;
                    for j in 0..PINK_BASIS {
                        if active[j] {
                            ata[i][j] += weight * row[i] * row[j];
                        }
                    }
                }
            }
            for (i, row) in ata.iter_mut().enumerate() {
                row[i] *= 1.0 + 1e-12;
            }
            let solved = solve_linear(&mut ata, &mut atb);
            let worst = (0..PINK_BASIS)
                .filter(|&i| active[i])
                .min_by(|&a, &b| solved[a].partial_cmp(&solved[b]).unwrap());
            match worst {
                Some(i) if solved[i] < 0.0 => active[i] = false,
                _ => {
                    for i in 0..PINK_BASIS {
                        weights[i] = if active[i] { solved[i].max(0.0) } else { 0.0 };
                    }
                    break;
                }
            }
        }

        // Compact the surviving branches so the inner loop only touches live state.
        let mut filter = Self {
            poles: [0.0; PINK_BASIS],
            in_gains: [0.0; PINK_BASIS],
            states: [0.0; PINK_BASIS],
            active: 0,
            norm: 1.0,
            rng: Rng::new(seed),
        };
        let mut variance = 0.0_f64;
        for i in 0..PINK_BASIS {
            if weights[i] <= 0.0 {
                continue;
            }
            let pole = poles[i];
            let gain = weights[i].sqrt() * (1.0 - pole.abs());
            let slot = filter.active;
            filter.poles[slot] = pole;
            filter.in_gains[slot] = gain;
            // Output variance of `y = p·y + g·x` for unit-variance white input.
            variance += gain * gain / (1.0 - pole * pole);
            filter.active += 1;
        }
        // Uniform white in [-1, 1] has variance 1/3.
        filter.norm = PINK_TARGET_RMS / (variance / 3.0).sqrt();
        filter
    }

    #[inline]
    fn process(&mut self) -> f32 {
        let mut out = 0.0_f64;
        for i in 0..self.active {
            let white = self.rng.signed() as f64;
            let y = self.poles[i] * self.states[i] + self.in_gains[i] * white;
            self.states[i] = y;
            out += y;
        }
        (out * self.norm) as f32
    }
}

/// Maximum modes per struck voice (5 = the measured wind-chime tube mode count).
const MAX_MODES: usize = 5;
/// Maximum micro-collision pulses per strike (van den Doel: re-collisions within ~15 ms).
const MAX_TAPS: usize = 4;

/// One damped mode: a two-pole resonator with zeros at DC and Nyquist.
///
/// `H(z) = b0·(1 − z⁻²) / (1 − a1·z⁻¹ − a2·z⁻²)` with `R = 10^(−3/(T60·fs))` and
/// `cosθ = (2R/(1+R²))·cos ω0` (Lukkari & Välimäki, NORSIG 2004). The `(1 − z⁻²)`
/// numerator keeps DC out of the bank, which matters because the strike excitation is a
/// unipolar force pulse. `b0 = gain/2` makes the impulse response peak at `gain`, so a
/// unit-area strike pulse produces a ring of amplitude ≈ `gain`.
#[derive(Clone, Copy, Default)]
struct Mode {
    b0: f64,
    a1: f64,
    a2: f64,
    y1: f64,
    y2: f64,
}

impl Mode {
    fn new(freq: f32, t60: f32, gain: f32, fs: f64) -> Self {
        let w0 = std::f64::consts::TAU * (freq as f64 / fs).clamp(0.001, 0.45);
        let radius = 10f64.powf(-3.0 / (t60.max(1e-3) as f64 * fs));
        let cos_theta = (2.0 * radius / (1.0 + radius * radius)) * w0.cos();
        Self {
            b0: 0.5 * gain as f64,
            a1: 2.0 * radius * cos_theta,
            a2: -radius * radius,
            y1: 0.0,
            y2: 0.0,
        }
    }

    #[inline]
    fn tick(&mut self, x: f64, x2: f64) -> f64 {
        let y = self.b0 * (x - x2) + self.a1 * self.y1 + self.a2 * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }

    #[inline]
    fn reset(&mut self) {
        self.y1 = 0.0;
        self.y2 = 0.0;
    }
}

/// Parameters of one strike: the mode bank plus the contact-time excitation.
#[derive(Clone, Copy, Default)]
struct StrikeSpec {
    mode_count: usize,
    /// `(freq_hz, t60_seconds, gain)` per mode.
    modes: [(f32, f32, f32); MAX_MODES],
    amp: f32,
    pan: f32,
    /// Strike hardness as a contact time in frames: 0.2 ms (hard mallet) to 3.2 ms (soft).
    contact_samples: u32,
    /// Micro-collision pulse train: `(delay_frames, gain)` per pulse.
    taps: [(u32, f32); MAX_TAPS],
    tap_count: usize,
}

impl StrikeSpec {
    fn single_contact(
        modes: &[(f32, f32, f32)],
        amp: f32,
        pan: f32,
        contact_seconds: f64,
        fs: f64,
    ) -> Self {
        let mut spec = Self {
            mode_count: modes.len().min(MAX_MODES),
            amp,
            pan,
            contact_samples: ((contact_seconds * fs).round() as u32).max(2),
            taps: [(0, 1.0); MAX_TAPS],
            tap_count: 1,
            ..Self::default()
        };
        for (slot, m) in spec.modes.iter_mut().zip(modes) {
            *slot = *m;
        }
        spec
    }
}

/// A struck modal voice: excitation pulse train → independent mode bank → stereo pan.
///
/// Each voice owns its resonator state; a new strike never reuses coefficients while
/// sound is still inside them (the old ring is muted first), because moving the poles of
/// a ringing resonator moves the sound that is already in it.
struct ModalVoice {
    fs: f64,
    modes: [Mode; MAX_MODES],
    mode_count: usize,
    spec: StrikeSpec,
    active: bool,
    releasing: bool,
    out_gain: f32,
    release_step: f32,
    excite_age: u32,
    excite_len: u32,
    x1: f64,
    x2: f64,
    pan_l: f32,
    pan_r: f32,
    level: f32,
}

impl ModalVoice {
    fn new(fs: f64) -> Self {
        Self {
            fs,
            modes: [Mode::default(); MAX_MODES],
            mode_count: 0,
            spec: StrikeSpec::default(),
            active: false,
            releasing: false,
            out_gain: 1.0,
            release_step: 1.0 / (0.005 * fs) as f32,
            excite_age: 0,
            excite_len: 0,
            x1: 0.0,
            x2: 0.0,
            pan_l: 0.5,
            pan_r: 0.5,
            level: 0.0,
        }
    }

    fn strike(&mut self, spec: StrikeSpec) {
        self.spec = spec;
        if self.active {
            self.releasing = true;
        } else {
            self.begin();
        }
    }

    fn begin(&mut self) {
        for mode in &mut self.modes {
            mode.reset();
        }
        self.mode_count = self.spec.mode_count;
        for i in 0..self.mode_count {
            let (freq, t60, gain) = self.spec.modes[i];
            self.modes[i] = Mode::new(freq, t60, gain, self.fs);
        }
        self.pan_l = 1.0 - self.spec.pan;
        self.pan_r = self.spec.pan;
        self.excite_age = 0;
        self.excite_len = self
            .spec
            .taps
            .iter()
            .take(self.spec.tap_count)
            .map(|&(delay, _)| delay + self.spec.contact_samples)
            .max()
            .unwrap_or(self.spec.contact_samples);
        self.x1 = 0.0;
        self.x2 = 0.0;
        self.out_gain = 1.0;
        self.releasing = false;
        self.active = true;
        self.level = 1.0;
    }

    /// Raised-cosine force pulses (unit area each) at the micro-collision times.
    /// A mode whose period is shorter than the contact time simply is not driven hard,
    /// which is what makes strike hardness a contact time rather than a volume.
    fn excitation(&mut self) -> f64 {
        // release 期间不激励：此时 `self.spec` 已经是新敲击的 taps/amp，
        // 再用旧的 excite_age/excite_len 驱动旧模态组会串音（round4 P2-1）。
        if self.releasing || self.excite_age >= self.excite_len {
            return 0.0;
        }
        let k = self.excite_age;
        self.excite_age += 1;
        let n = self.spec.contact_samples.max(2) as f64;
        let mut x = 0.0_f64;
        for i in 0..self.spec.tap_count {
            let (delay, gain) = self.spec.taps[i];
            if k < delay {
                continue;
            }
            let local = (k - delay) as f64;
            if local >= n {
                continue;
            }
            let phase = (local + 0.5) / n;
            x += gain as f64 * (1.0 - (std::f64::consts::TAU * phase).cos()) / n;
        }
        x * self.spec.amp as f64
    }

    #[inline]
    fn tick(&mut self) -> (f32, f32) {
        if !self.active {
            return (0.0, 0.0);
        }
        if self.releasing {
            self.out_gain -= self.release_step;
            if self.out_gain <= 0.0 {
                self.begin();
            }
        }
        let x = self.excitation();
        let mut sum = 0.0_f64;
        let mut peak = 0.0_f64;
        for i in 0..self.mode_count {
            let y = self.modes[i].tick(x, self.x2);
            sum += y;
            peak = peak.max(y.abs());
        }
        self.x2 = self.x1;
        self.x1 = x;
        if self.excite_age >= self.excite_len && peak < 1e-6 {
            self.active = false;
            self.level = 0.0;
            return (0.0, 0.0);
        }
        self.level = peak as f32;
        let s = (sum as f32) * self.out_gain;
        (s * self.pan_l, s * self.pan_r)
    }
}

/// Early reflections: a handful of short, differently panned taps off a mono send.
///
/// Every track used to be bone dry, which leaves each event glued to the listener's
/// ears. This is deliberately not a reverb — just enough room to separate the strike
/// from the tail — and the alternating signs keep the two channels decorrelated.
struct EarlyReflections {
    buf: Vec<f32>,
    idx: usize,
    taps: [(usize, f32, f32); 4],
}

impl EarlyReflections {
    fn new(fs: f64) -> Self {
        const DELAY_MS: [f64; 4] = [7.0, 13.0, 21.0, 29.0];
        const GAINS: [(f32, f32); 4] = [(0.30, 0.12), (0.10, 0.26), (0.20, -0.14), (-0.08, 0.18)];
        let mut taps = [(0usize, 0.0_f32, 0.0_f32); 4];
        let mut len = 1usize;
        for i in 0..4 {
            let delay = ((DELAY_MS[i] / 1000.0) * fs).round().max(1.0) as usize;
            taps[i] = (delay, GAINS[i].0, GAINS[i].1);
            len = len.max(delay + 1);
        }
        Self {
            buf: vec![0.0; len],
            idx: 0,
            taps,
        }
    }

    #[inline]
    fn process(&mut self, send: f32) -> (f32, f32) {
        let len = self.buf.len();
        self.buf[self.idx] = send;
        let (mut l, mut r) = (0.0_f32, 0.0_f32);
        for &(delay, gain_l, gain_r) in &self.taps {
            let sample = self.buf[(self.idx + len - delay) % len];
            l += sample * gain_l;
            r += sample * gain_r;
        }
        self.idx = (self.idx + 1) % len;
        (l, r)
    }
}

/// Measured 5-mode wind-chime tube data (Lukkari & Välimäki 2004, table of a real
/// five-tube chime), reused as ratios so the tubes keep their metallic inharmonic
/// colour instead of the ideal free-bar ratios.
const CHIME_TUBES_HZ: [f32; 5] = [523.25, 587.33, 659.25, 783.99, 880.0];
const CHIME_MODE_RATIOS: [f32; 5] = [1.0, 2.6852, 5.0746, 8.0355, 11.4372];
const CHIME_MODE_GAINS: [f32; 5] = [0.0787, 0.1849, 1.0000, 0.0136, 0.0275];
/// T60 per mode, shortened from the low-pitched measured tubes because these tubes sit
/// two octaves higher (a researcher's setting, not a measurement).
const CHIME_MODE_T60: [f32; 5] = [18.0, 6.0, 2.0, 1.0, 0.5];
/// Each tube keeps one fixed position; a tube that jumps around stops being an object.
const CHIME_TUBE_PAN: [f32; 5] = [0.20, 0.35, 0.50, 0.65, 0.80];
const CHIME_CONTACT_SECONDS: f64 = 0.000_35;
const CHIME_STRIKE_AMP: f32 = 0.17;

/// Event rates in events per second, converted from the previous uniform gaps so the
/// event density of these tracks is unchanged: fireplace `3_400 + U[0, 13_500)` →
/// mean 10_150 frames; cosmos `28_000 + U[0, 44_000)` → 50_000; piano
/// `36_000 + U[0, 22_000)` → 47_000. Rain is no longer one drip process: it is a
/// bubble population with a total rate Λ (see [`RAIN_RADIUS_BINS`]).
const FIREPLACE_CRACKLE_RATE_HZ: f64 = 44_100.0 / 10_150.0;
const COSMOS_CHIME_RATE_HZ: f64 = 44_100.0 / 50_000.0;
const PIANO_NOTE_RATE_HZ: f64 = 44_100.0 / 47_000.0;
/// Piano notes keep a floor under the exponential gap: a 0.85–1.35 s arpeggio with
/// gaps down to zero turns into mush. The mean is preserved by subtracting the floor
/// from the mean interval before converting to a rate.
const PIANO_MIN_GAP_SECONDS: f64 = 0.35;
const PIANO_GAP_RATE_HZ: f64 = 1.0 / (1.0 / PIANO_NOTE_RATE_HZ - PIANO_MIN_GAP_SECONDS);

/// Piano partial amplitudes and the felt-hammer contact time (soft end of the
/// 0.2 ms–3.2 ms range), which is what keeps the upper partials down.
const PIANO_PARTIAL_GAINS: [f32; 3] = [1.0, 0.24, 0.06];
const PIANO_INHARMONICITY_B: f32 = 0.0004;
const PIANO_CONTACT_SECONDS: f64 = 0.002_4;

/// Fundamental T60 of a piano note: `2.4 s · (440/f0)^0.35` (researcher's setting).
fn piano_t60(f0: f32) -> f32 {
    2.4 * (440.0 / f0).powf(0.35)
}

#[derive(Default, Clone)]
struct BiquadBp {
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl BiquadBp {
    fn process(&mut self, x: f32, freq: f32, q: f32, fs: f64) -> f32 {
        let w0 = std::f32::consts::TAU * (freq / fs as f32).clamp(0.001, 0.45);
        let alpha = w0.sin() / (2.0 * q.max(0.4));
        let cos_w0 = w0.cos();
        let a0 = 1.0 + alpha;
        let b0 = alpha / a0;
        let b2 = -alpha / a0;
        let a1 = (-2.0 * cos_w0) / a0;
        let a2 = (1.0 - alpha) / a0;
        let y = b0 * x + b2 * self.x2 - a1 * self.y1 - a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// Rain is a population of bubbles, not a single drip (van den Doel, *Physically-based
/// Models for Liquid Sounds*, ACM TAP 2(4), 2005, §5–§6; R10 声景参数表 v3「细雨」行):
/// `RAIN_RADIUS_BINS` log-spaced radius bins, **each an independent Poisson process**
/// whose rate is proportional to `1/r^γ`. γ = 5 is what makes the texture read as rain
/// (γ = 0–3 reads as a stream), and a drizzle runs at a total rate Λ of 400–1000 events
/// per second — about two orders of magnitude above the 5.4 /s drip this replaced.
const RAIN_RADIUS_BINS: usize = 50;
const RAIN_RADIUS_MIN_MM: f64 = 0.5;
const RAIN_RADIUS_MAX_MM: f64 = 7.0;
/// Exponent γ of the rate law `λ̄ = 1/r^γ`.
const RAIN_GAMMA: f64 = 5.0;
/// Total event rate Λ (events/s) wanders inside this band on a slow random process, so
/// the drizzle thickens and thins instead of sitting at one stationary density.
const RAIN_LAMBDA_MIN_HZ: f64 = 400.0;
const RAIN_LAMBDA_MAX_HZ: f64 = 1_000.0;
/// Λ redraws its target every 5–20 s (a 0.05–0.2 Hz random process) and eases towards it.
const RAIN_LAMBDA_REDRAW_MIN_SECONDS: f64 = 5.0;
const RAIN_LAMBDA_REDRAW_MAX_SECONDS: f64 = 20.0;
const RAIN_LAMBDA_SMOOTH_HZ: f64 = 0.33;
/// Second-order resonator pool the bubbles are allocated to.
const RAIN_RESONATORS: usize = 64;
/// Bubble amplitude `a = D·r^1.5` with the depth factor `D = u^10` (van den Doel 2005,
/// eq. (4) and (5): β = 10 "works best in most situations with an audible effect").
/// The scale keeps the drizzle layer under the bed: measured −34.9 dBFS against the
/// bed's −16.7 dBFS (`docs/lanes/soundscape-rain.md`); it is the one knob to turn if
/// the listening pass finds the layer too faint or too sharp.
const RAIN_BUBBLE_AMP_SCALE: f32 = 0.6;
const RAIN_DEPTH_EXPONENT: i32 = 10;
/// Ceiling of a single bubble. Very large bubbles are rare at γ = 5 and van den Doel
/// reports that a very large bubble on its own sounds "obviously unnatural", so one
/// that would slam the bed is capped at the amplitude the drip used to have.
const RAIN_DROP_AMP_MAX: f32 = 0.26;
/// A ring that has fallen below this level (−74 dBFS) frees its resonator.
const RAIN_EVENT_FLOOR: f64 = 2.0e-4;
/// Every bubble gets its own position in the stereo field.
const RAIN_PAN_MIN: f32 = 0.1;
const RAIN_PAN_MAX: f32 = 0.9;

/// Minnaert resonance of a bubble: `f = 3 / r` with r in metres (van den Doel 2005,
/// eq. (1)) — 0.5 mm → 6 kHz, 7 mm → 428 Hz.
fn bubble_freq_hz(radius_mm: f64) -> f64 {
    3_000.0 / radius_mm
}

/// Radius of bin `bin`, log-spaced between the two ends (van den Doel 2005, §6).
fn rain_radius_mm(bin: usize) -> f64 {
    RAIN_RADIUS_MIN_MM
        * (RAIN_RADIUS_MAX_MM / RAIN_RADIUS_MIN_MM).powf(bin as f64 / (RAIN_RADIUS_BINS - 1) as f64)
}

/// Relative event rate of a radius bin: `λ̄ = 1/r^γ` (γ = 5 → mostly small bubbles).
fn rain_rate_weight(radius_mm: f64) -> f64 {
    1.0 / radius_mm.powf(RAIN_GAMMA)
}

/// Amplitude of one bubble of `radius_mm` whose depth factor is `depth_u`.
fn bubble_amp(radius_mm: f64, depth_u: f32) -> f32 {
    RAIN_BUBBLE_AMP_SCALE
        * radius_mm.powf(1.5) as f32
        * depth_u.clamp(0.0, 1.0).powi(RAIN_DEPTH_EXPONENT)
}

/// One bubble of the rain population: the two-pole resonator
/// `y[n+1] = 2R·cos(w)·y[n] − R²·y[n−1]` started from `y[0] = 0`, `y[1] = a·R·sin(w)`,
/// i.e. the bubble impulse response `ι(t) = a·sin(2πft)·e^(−dt)` with the pole radius R
/// of the frequency-dependent damping. The slot is only ticked while its ring is above
/// [`RAIN_EVENT_FLOOR`], so an idle resonator costs one comparison per frame.
#[derive(Default, Clone, Copy)]
struct BubbleSlot {
    /// y[n] — the sample this frame outputs.
    y: f32,
    /// y[n−1].
    y_prev: f32,
    /// `2·R·cos(w)` and `R²`.
    c1: f32,
    c2: f32,
    pan_l: f32,
    pan_r: f32,
    /// Frame at which the ring has fallen below the floor; the slot is free from then on.
    end_frame: u64,
}

impl BubbleSlot {
    fn start(&mut self, radius_mm: f64, amp: f32, pan: f32, frame: u64, fs: f64) {
        let freq = bubble_freq_hz(radius_mm).min(0.45 * fs);
        let t60 = bubble_t60(freq);
        let r = (-LN_1000 / (t60 * fs)).exp();
        let w = std::f64::consts::TAU * freq / fs;
        self.c1 = (2.0 * r * w.cos()) as f32;
        self.c2 = (r * r) as f32;
        self.y = (amp as f64 * r * w.sin()) as f32;
        self.y_prev = 0.0;
        self.pan_l = 1.0 - pan;
        self.pan_r = pan;
        let frames = if amp as f64 > RAIN_EVENT_FLOOR {
            (RAIN_EVENT_FLOOR / amp as f64).ln() / r.ln()
        } else {
            0.0
        };
        self.end_frame = frame + frames.max(1.0) as u64;
    }
}

/// Measured field-cricket calling song (Hirtenlehner & Römer 2014, *Gryllus
/// bimaculatus*, 48 kHz synthesis): **4 pulses of 23 ms** separated by **16 ms** gaps
/// (39 ms pulse period, 140 ms per chirp), chirp period **400–600 ms**, carrier
/// **4.0–5.3 kHz** with 4.9 kHz as the female's best frequency, 2 ms pulse rise/fall.
///
/// The previous "distant night insects" layer was a 28 Hz tremolo on a 2.68/3.12 kHz
/// carrier swelling every 9.7 s — about 20× off in time scale and 1.8 kHz off in pitch.
const CRICKET_COUNT: usize = 4;
const CRICKET_PULSES: usize = 4;
const CRICKET_PULSE_SECONDS: f64 = 0.023;
const CRICKET_PULSE_GAP_SECONDS: f64 = 0.016;
const CRICKET_RISE_SECONDS: f64 = 0.002;
/// Per-chirp jitter of the chirp period (±8 %).
const CRICKET_PERIOD_JITTER: f64 = 0.08;
/// Peak amplitude of the nearest cricket before its distance attenuation.
const CRICKET_AMP: f32 = 0.045;
/// A far cricket loses its top end: one-pole low-pass at 8 kHz.
const CRICKET_DISTANCE_LP_HZ: f64 = 8_000.0;
/// Per cricket: carrier (Hz), chirp period (s), fixed pan, distance (dB).
/// The nearest one sits on the 4.9 kHz best frequency; pans are fixed because a cricket
/// that jumps around stops being an animal.
const CRICKETS: [(f64, f64, f32, f32); CRICKET_COUNT] = [
    (4_900.0, 0.600, 0.38, -6.0),
    (4_700.0, 0.462, 0.15, -10.0),
    (5_300.0, 0.400, 0.85, -14.0),
    (4_400.0, 0.520, 0.62, -18.0),
];

struct Cricket {
    carrier_hz: f64,
    chirp_period_s: f64,
    pan_l: f32,
    pan_r: f32,
    gain: f32,
    lp_coeff: f32,
    lp: f32,
    next_chirp_frame: u64,
    chirp_start_frame: Option<u64>,
}

impl Cricket {
    fn new(index: usize, fs: f64) -> Self {
        let (carrier_hz, chirp_period_s, pan, distance_db) = CRICKETS[index];
        Self {
            carrier_hz,
            chirp_period_s,
            pan_l: 1.0 - pan,
            pan_r: pan,
            gain: CRICKET_AMP * 10f32.powf(distance_db / 20.0),
            lp_coeff: one_pole_coeff(CRICKET_DISTANCE_LP_HZ, fs),
            lp: 0.0,
            // Staggered starts so the four animals do not chirp in unison.
            next_chirp_frame: ((0.11 + 0.27 * index as f64) * fs) as u64,
            chirp_start_frame: None,
        }
    }

    /// Envelope of one pulse: 2 ms raised-cosine rise and fall, flat in between.
    fn pulse_envelope(tp: f64) -> f64 {
        if !(0.0..CRICKET_PULSE_SECONDS).contains(&tp) {
            return 0.0;
        }
        if tp < CRICKET_RISE_SECONDS {
            return 0.5 - 0.5 * (std::f64::consts::PI * tp / CRICKET_RISE_SECONDS).cos();
        }
        let fall_start = CRICKET_PULSE_SECONDS - CRICKET_RISE_SECONDS;
        if tp > fall_start {
            return 0.5
                - 0.5
                    * (std::f64::consts::PI * (CRICKET_PULSE_SECONDS - tp) / CRICKET_RISE_SECONDS)
                        .cos();
        }
        1.0
    }

    /// One frame of this cricket. `rng` only feeds the ±8 % chirp-period jitter.
    fn tick(&mut self, frame: u64, t: f64, fs: f64, rng: &mut Rng) -> (f32, f32) {
        if frame >= self.next_chirp_frame {
            let jitter = 1.0 + CRICKET_PERIOD_JITTER * (2.0 * rng.unit() as f64 - 1.0);
            self.chirp_start_frame = Some(frame);
            self.next_chirp_frame = frame + (self.chirp_period_s * jitter * fs).max(1.0) as u64;
        }
        let mut s = 0.0_f32;
        if let Some(start) = self.chirp_start_frame {
            let local = frame.saturating_sub(start) as f64 / fs;
            let period = CRICKET_PULSE_SECONDS + CRICKET_PULSE_GAP_SECONDS;
            let pulse = (local / period).floor() as usize;
            if pulse < CRICKET_PULSES {
                let tp = local - pulse as f64 * period;
                let env = Self::pulse_envelope(tp);
                if env > 0.0 {
                    s = TrackEngine::sine_hz(t, self.carrier_hz) * env as f32 * self.gain;
                }
            }
        }
        self.lp += (s - self.lp) * self.lp_coeff;
        (self.lp * self.pan_l, self.lp * self.pan_r)
    }
}

/// Event amplitudes are heavy-tailed (`A = a_max · u^k`) instead of uniform: a uniform
/// amplitude makes every event equally loud, which is the "too perfect" giveaway in
/// listening tests. Many quiet events plus a few loud ones is what a real source does.
/// The floor keeps an event from vanishing into the bed (−40 dB relative to `a_max`).
/// Rain has its own physically based law now ([`bubble_amp`]).
const EVENT_AMP_FLOOR_DB: f32 = -40.0;
/// Fireplace crackle amplitude: was `0.42 + u·0.46` (uniform 0.42–0.88).
const FIRE_CRACKLE_AMP_MAX: f32 = 0.88;
const FIRE_CRACKLE_AMP_EXPONENT: i32 = 4;
/// The fireplace bed (lapping) follows the crackle energy: Kersten & Purwins (DAFx-12,
/// 2012) report that noise bursts *not* synchronised with the foreground events make a
/// re-synthesis sound noisier than the original. Coupling 0.3–0.5, τ = 120 ms.
const FIRE_BACKGROUND_COUPLING: f32 = 0.4;
const FIRE_BACKGROUND_TAU_SECONDS: f64 = 0.120;
/// Cap of the accumulated crackle energy, so two pops in a row cannot double the bed.
const FIRE_BACKGROUND_ENERGY_MAX: f32 = 1.5;

fn heavy_tail_amp(u: f32, a_max: f32, exponent: i32) -> f32 {
    let floor = a_max * 10f32.powf(EVENT_AMP_FLOOR_DB / 20.0);
    (a_max * u.clamp(0.0, 1.0).powi(exponent)).max(floor)
}

struct TrackEngine {
    fs: f64,
    rng: Rng,
    pink_l: PinkFilter,
    pink_r: PinkFilter,
    lp_l: f32,
    lp_r: f32,
    brown_l: f32,
    brown_r: f32,
    bp_l: BiquadBp,
    bp_r: BiquadBp,
    bp_hi_l: BiquadBp,
    bp_hi_r: BiquadBp,
    bubbles: [BubbleSlot; RAIN_RESONATORS],
    /// Next event frame of every radius bin, and the earliest of them (one comparison
    /// per frame instead of fifty).
    rain_bin_next: [u64; RAIN_RADIUS_BINS],
    rain_next_frame: u64,
    /// Rate weights of the radius bins, normalised so they sum to one.
    rain_weights: [f32; RAIN_RADIUS_BINS],
    /// Current total rate Λ (events/s) and the slow random process that moves it.
    rain_lambda_hz: f64,
    rain_lambda_target_hz: f64,
    rain_lambda_coeff: f32,
    rain_lambda_redraw_frames: u64,
    #[cfg(test)]
    rain_bin_events: [u32; RAIN_RADIUS_BINS],
    #[cfg(test)]
    rain_max_active: u32,
    voices: [ModalVoice; 6],
    crickets: [Cricket; CRICKET_COUNT],
    reflections: EarlyReflections,
    crackle_env: f32,
    crackle_pan: f32,
    crackle_freq: f32,
    /// Smoothed energy of the crackle events; the fireplace bed gain follows it.
    crackle_energy: f32,
    crackle_energy_decay: f32,
    next_event_frame: u64,
    piano_step: usize,
    /// One-pole smoothing coefficients and leaky-integrator poles, derived from corner
    /// frequencies in Hz so they keep the same meaning at any sampling rate.
    rain_lp_coeff: f32,
    fire_lp_coeff: f32,
    piano_lp_coeff: f32,
    fire_brown_pole: f32,
    train_brown_pole: f32,
    crackle_decay: f32,
}

impl TrackEngine {
    fn new(seed: u64, fs: f64) -> Self {
        let mut engine = Self {
            fs,
            rng: Rng::new(seed),
            pink_l: PinkFilter::new(fs, seed ^ 0x9E37_79B9_7F4A_7C15),
            pink_r: PinkFilter::new(fs, seed ^ 0xC2B2_AE3D_27D4_EB4F),
            lp_l: 0.0,
            lp_r: 0.0,
            brown_l: 0.0,
            brown_r: 0.0,
            bp_l: BiquadBp::default(),
            bp_r: BiquadBp::default(),
            bp_hi_l: BiquadBp::default(),
            bp_hi_r: BiquadBp::default(),
            bubbles: [BubbleSlot::default(); RAIN_RESONATORS],
            rain_bin_next: [0; RAIN_RADIUS_BINS],
            rain_next_frame: 0,
            rain_weights: [0.0; RAIN_RADIUS_BINS],
            rain_lambda_hz: 0.5 * (RAIN_LAMBDA_MIN_HZ + RAIN_LAMBDA_MAX_HZ),
            rain_lambda_target_hz: 0.5 * (RAIN_LAMBDA_MIN_HZ + RAIN_LAMBDA_MAX_HZ),
            rain_lambda_coeff: one_pole_coeff(RAIN_LAMBDA_SMOOTH_HZ, fs),
            rain_lambda_redraw_frames: 0,
            #[cfg(test)]
            rain_bin_events: [0; RAIN_RADIUS_BINS],
            #[cfg(test)]
            rain_max_active: 0,
            voices: std::array::from_fn(|_| ModalVoice::new(fs)),
            crickets: std::array::from_fn(|i| Cricket::new(i, fs)),
            reflections: EarlyReflections::new(fs),
            crackle_env: 0.0,
            crackle_pan: 0.5,
            crackle_freq: 1850.0,
            crackle_energy: 0.0,
            crackle_energy_decay: (-1.0 / (FIRE_BACKGROUND_TAU_SECONDS * fs)).exp() as f32,
            next_event_frame: 3_200,
            piano_step: 0,
            // Corners of the previous per-sample constants at 44.1 kHz: 0.30 → 2502 Hz,
            // 0.10 → 739 Hz, 0.28 → 2305 Hz, brown 0.993 → 49.3 Hz, 0.992 → 56.3 Hz.
            rain_lp_coeff: one_pole_coeff(2502.0, fs),
            fire_lp_coeff: one_pole_coeff(739.0, fs),
            piano_lp_coeff: one_pole_coeff(2305.0, fs),
            fire_brown_pole: leaky_pole(49.3, fs),
            train_brown_pole: leaky_pole(56.3, fs),
            // The crackle pop kept its 15.6 ms T60.
            crackle_decay: decay_per_sample(0.0156, fs),
        };
        // Rain population: normalised `1/r^γ` weights, and a first gap per bin so the
        // drizzle starts in a stationary state instead of with fifty bubbles at once.
        let mut total = 0.0_f64;
        for bin in 0..RAIN_RADIUS_BINS {
            let weight = rain_rate_weight(rain_radius_mm(bin));
            engine.rain_weights[bin] = weight as f32;
            total += weight;
        }
        for bin in 0..RAIN_RADIUS_BINS {
            engine.rain_weights[bin] /= total as f32;
            let rate = engine.rain_lambda_hz * engine.rain_weights[bin] as f64;
            let gap = poisson_gap_frames(engine.rng.unit_open(), rate, fs);
            engine.rain_bin_next[bin] = gap.max(1.0) as u64;
        }
        engine.rain_next_frame = *engine.rain_bin_next.iter().min().unwrap_or(&0);
        engine
    }

    #[inline]
    fn sine_hz(t: f64, freq: f64) -> f32 {
        let phase = (t * freq).fract();
        (phase * std::f64::consts::TAU).sin() as f32
    }

    /// A free resonator, or — when the whole pool is still ringing — the one whose ring
    /// ends soonest, i.e. the quietest one left.
    fn free_bubble(&mut self) -> &mut BubbleSlot {
        let mut best = 0usize;
        for i in 1..self.bubbles.len() {
            if self.bubbles[i].end_frame < self.bubbles[best].end_frame {
                best = i;
            }
        }
        &mut self.bubbles[best]
    }

    fn quietest_voice(&mut self) -> &mut ModalVoice {
        let mut best = 0usize;
        for i in 1..self.voices.len() {
            if self.voices[i].level < self.voices[best].level {
                best = i;
            }
        }
        &mut self.voices[best]
    }

    /// Tick every bubble of the rain population that is still ringing. A bubble is a
    /// second-order resonator with the frequency-dependent damping that makes it read
    /// as liquid; an idle resonator costs one comparison per frame.
    fn advance_bubbles(&mut self, frame: u64) -> (f32, f32) {
        let mut l = 0.0_f32;
        let mut r = 0.0_f32;
        #[cfg(test)]
        let mut active = 0u32;
        for slot in &mut self.bubbles {
            if frame < slot.end_frame {
                #[cfg(test)]
                {
                    active += 1;
                }
                let s = slot.y;
                slot.y = slot.c1 * s - slot.c2 * slot.y_prev;
                slot.y_prev = s;
                l += s * slot.pan_l;
                r += s * slot.pan_r;
            }
        }
        #[cfg(test)]
        {
            self.rain_max_active = self.rain_max_active.max(active);
        }
        (l, r)
    }

    fn advance_voices(&mut self) -> (f32, f32) {
        let mut l = 0.0_f32;
        let mut r = 0.0_f32;
        for voice in &mut self.voices {
            if voice.active {
                let (vl, vr) = voice.tick();
                l += vl;
                r += vr;
            }
        }
        (l, r)
    }

    /// Gain the fireplace bed gets from the current crackle energy.
    fn background_coupling_gain(&self) -> f32 {
        1.0 + FIRE_BACKGROUND_COUPLING * self.crackle_energy
    }

    fn step_rain(&mut self, frame: u64, t: f64) -> (f32, f32) {
        let (bed_l, bed_r) = self.rain_bed(t);
        let (dl, dr) = self.rain_bubbles(frame);
        (bed_l + dl, bed_r + dr)
    }

    /// The pink-noise bed under the drizzle (kept as it was: low-passed pink noise plus
    /// an "air" band, swelling slowly).
    fn rain_bed(&mut self, t: f64) -> (f32, f32) {
        let w_l = self.rng.signed();
        let w_r = self.rng.signed();
        let p_l = self.pink_l.process();
        let p_r = self.pink_r.process();
        self.lp_l += (p_l - self.lp_l) * self.rain_lp_coeff;
        self.lp_r += (p_r - self.lp_r) * self.rain_lp_coeff;
        let air_l = self.bp_hi_l.process(w_l * 0.32, 2450.0, 0.9, self.fs);
        let air_r = self.bp_hi_r.process(w_r * 0.32, 2550.0, 0.9, self.fs);
        let swell = 0.84 + 0.16 * (t * 0.42).sin() as f32;
        let bed_l = ((self.lp_l * 0.85 + self.lp_r * 0.15) * 1.15 + air_l * 0.28) * swell;
        let bed_r = ((self.lp_r * 0.85 + self.lp_l * 0.15) * 1.15 + air_r * 0.28) * swell;
        (bed_l, bed_r)
    }

    /// The bubble population: fires the radius bins that are due on this frame and
    /// ticks the resonators that are still ringing.
    fn rain_bubbles(&mut self, frame: u64) -> (f32, f32) {
        // Λ wanders inside 400–1000 events/s on a slow random process (no LFO), so the
        // drizzle thickens and thins instead of sitting at one stationary density.
        self.rain_lambda_hz +=
            (self.rain_lambda_target_hz - self.rain_lambda_hz) * self.rain_lambda_coeff as f64;
        if self.rain_lambda_redraw_frames == 0 {
            self.rain_lambda_target_hz = RAIN_LAMBDA_MIN_HZ
                + (RAIN_LAMBDA_MAX_HZ - RAIN_LAMBDA_MIN_HZ) * self.rng.unit() as f64;
            self.rain_lambda_redraw_frames = ((RAIN_LAMBDA_REDRAW_MIN_SECONDS
                + (RAIN_LAMBDA_REDRAW_MAX_SECONDS - RAIN_LAMBDA_REDRAW_MIN_SECONDS)
                    * self.rng.unit() as f64)
                * self.fs) as u64;
        } else {
            self.rain_lambda_redraw_frames -= 1;
        }

        if frame >= self.rain_next_frame {
            // Every radius bin is its own Poisson process (`λ_k = Λ·w_k`); the bins due
            // on this frame fire, each draws its next gap from the current Λ.
            let fs = self.fs;
            let mut earliest = u64::MAX;
            for bin in 0..RAIN_RADIUS_BINS {
                if frame >= self.rain_bin_next[bin] {
                    let rate = self.rain_lambda_hz * self.rain_weights[bin] as f64;
                    let gap = poisson_gap_frames(self.rng.unit_open(), rate, self.fs);
                    self.rain_bin_next[bin] = frame + gap.max(1.0) as u64;
                    let radius = rain_radius_mm(bin);
                    let amp = bubble_amp(radius, self.rng.unit()).min(RAIN_DROP_AMP_MAX);
                    let pan = RAIN_PAN_MIN + self.rng.unit() * (RAIN_PAN_MAX - RAIN_PAN_MIN);
                    self.free_bubble().start(radius, amp, pan, frame, fs);
                    #[cfg(test)]
                    {
                        self.rain_bin_events[bin] += 1;
                    }
                }
                earliest = earliest.min(self.rain_bin_next[bin]);
            }
            self.rain_next_frame = earliest;
        }
        self.advance_bubbles(frame)
    }

    fn step_fireplace(
        &mut self,
        frame: u64,
        t: f64,
        gain: f32,
        signals: Option<&SoundscapeEventSignals>,
    ) -> (f32, f32) {
        let w_l = self.rng.signed();
        let w_r = self.rng.signed();
        let p_l = self.pink_l.process();
        let p_r = self.pink_r.process();
        self.brown_l = (self.brown_l + w_l * 0.036) * self.fire_brown_pole;
        self.brown_r = (self.brown_r + w_r * 0.036) * self.fire_brown_pole;
        self.lp_l += (self.brown_l - self.lp_l) * self.fire_lp_coeff;
        self.lp_r += (self.brown_r - self.lp_r) * self.fire_lp_coeff;
        let glow_l = self.bp_l.process(p_l, 420.0, 0.95, self.fs) * 1.25;
        let glow_r = self.bp_r.process(p_r, 450.0, 0.95, self.fs) * 1.25;
        let flutter = 0.80 + 0.14 * (t * 2.1).sin() as f32 + 0.06 * (t * 4.7).cos() as f32;
        // 背景层增益跟随爆裂能量（Kersten & Purwins 2012）：一次大爆裂会把炉膛底噪顶起来。
        self.crackle_energy *= self.crackle_energy_decay;
        let coupling = self.background_coupling_gain();
        let hearth_l = ((self.lp_l * 0.8 + self.lp_r * 0.2) * 1.35 + glow_l) * flutter * coupling;
        let hearth_r = ((self.lp_r * 0.8 + self.lp_l * 0.2) * 1.35 + glow_r) * flutter * coupling;

        if frame >= self.next_event_frame {
            let gap = poisson_gap_frames(self.rng.unit_open(), FIREPLACE_CRACKLE_RATE_HZ, self.fs);
            self.next_event_frame = frame + gap.max(1.0) as u64;
            self.crackle_env = heavy_tail_amp(
                self.rng.unit(),
                FIRE_CRACKLE_AMP_MAX,
                FIRE_CRACKLE_AMP_EXPONENT,
            );
            self.crackle_pan = 0.16 + self.rng.unit() * 0.68;
            self.crackle_freq = 1400.0 + self.rng.unit() * 1400.0;
            self.crackle_energy =
                (self.crackle_energy + self.crackle_env).min(FIRE_BACKGROUND_ENERGY_MAX);
            if let Some(sig) = signals {
                sig.trigger_crackle(
                    ((self.crackle_env / FIRE_CRACKLE_AMP_MAX) * gain).clamp(0.0, 1.0),
                );
            }
        }
        let crackle = if self.crackle_env > 0.001 {
            let pop = self
                .bp_hi_l
                .process(self.rng.signed(), self.crackle_freq, 1.8, self.fs)
                * self.crackle_env;
            self.crackle_env *= self.crackle_decay;
            pop
        } else {
            self.crackle_env = 0.0;
            0.0
        };
        let cl = crackle * (1.0 - self.crackle_pan);
        let cr = crackle * self.crackle_pan;
        (hearth_l + cl, hearth_r + cr)
    }

    fn step_breeze(&mut self, frame: u64, t: f64) -> (f32, f32) {
        let p_l = self.pink_l.process();
        let p_r = self.pink_r.process();
        let freq_l = 360.0 + 150.0 * (t * 0.34).sin() as f32 + 55.0 * (t * 0.17 + 1.1).cos() as f32;
        let freq_r = 390.0 + 145.0 * (t * 0.29 + 0.8).sin() as f32 + 50.0 * (t * 0.21).cos() as f32;
        let body_l = self.bp_l.process(p_l, freq_l, 1.2, self.fs) * 2.55;
        let body_r = self.bp_r.process(p_r, freq_r, 1.2, self.fs) * 2.55;

        let leaf_freq_l = 1280.0 + 360.0 * (t * 0.23 + 0.4).sin() as f32;
        let leaf_freq_r = 1340.0 + 340.0 * (t * 0.27 + 1.9).cos() as f32;
        let leaf_swell_l = 0.65 + 0.35 * (t * 0.31).sin() as f32;
        let leaf_swell_r = 0.65 + 0.35 * (t * 0.26 + 1.2).cos() as f32;
        let leaves_l = self.bp_hi_l.process(p_l, leaf_freq_l, 1.1, self.fs) * 1.45 * leaf_swell_l;
        let leaves_r = self.bp_hi_r.process(p_r, leaf_freq_r, 1.1, self.fs) * 1.45 * leaf_swell_r;

        // 远景夜虫：3–5 只实测蟋蟀（各自固定声像、载波、组周期）。
        let (insects_l, insects_r) = self.advance_crickets(frame, t);
        (body_l + leaves_l + insects_l, body_r + leaves_r + insects_r)
    }

    fn advance_crickets(&mut self, frame: u64, t: f64) -> (f32, f32) {
        let fs = self.fs;
        let mut l = 0.0_f32;
        let mut r = 0.0_f32;
        for cricket in &mut self.crickets {
            let (cl, cr) = cricket.tick(frame, t, fs, &mut self.rng);
            l += cl;
            r += cr;
        }
        (l, r)
    }

    fn step_cosmos(&mut self, frame: u64, t: f64) -> (f32, f32) {
        let breath1 = 0.72 + 0.28 * (t * 0.26).sin() as f32;
        let breath2 = 0.72 + 0.28 * (t * 0.19 + 1.9).cos() as f32;
        let pad_l = Self::sine_hz(t, 130.81) * 0.24 * breath1
            + Self::sine_hz(t, 196.00) * 0.19 * breath2
            + Self::sine_hz(t, 293.66) * 0.12 * breath1
            + Self::sine_hz(t, 329.63) * 0.10 * breath2
            + Self::sine_hz(t, 392.00) * 0.07 * breath1;
        let pad_r = Self::sine_hz(t, 131.05) * 0.24 * breath2
            + Self::sine_hz(t, 195.70) * 0.19 * breath1
            + Self::sine_hz(t, 294.00) * 0.12 * breath2
            + Self::sine_hz(t, 329.95) * 0.09 * breath1
            + Self::sine_hz(t, 493.88) * 0.065 * breath2;

        if frame >= self.next_event_frame {
            let gap = poisson_gap_frames(self.rng.unit_open(), COSMOS_CHIME_RATE_HZ, self.fs);
            self.next_event_frame = frame + gap.max(1.0) as u64;
            let tube = (self.rng.next_u64() % CHIME_TUBES_HZ.len() as u64) as usize;
            let spec = chime_strike(tube, self.fs, &mut self.rng);
            self.quietest_voice().strike(spec);
        }
        let (cl, cr) = self.advance_voices();
        let (el, er) = self.reflections.process(cl + cr);
        (pad_l + cl + el, pad_r + cr + er)
    }

    /// Gentle coastal rail rhythm (soft double-beat track pulse) + shallow ocean tide wash.
    fn step_train(&mut self, t: f64) -> (f32, f32) {
        let w_l = self.rng.signed();
        let w_r = self.rng.signed();
        let p_l = self.pink_l.process();
        let p_r = self.pink_r.process();

        // Cabin warm rolling bed
        self.brown_l = (self.brown_l + w_l * 0.032) * self.train_brown_pole;
        self.brown_r = (self.brown_r + w_r * 0.032) * self.train_brown_pole;
        let roll_l = self
            .bp_l
            .process(self.brown_l + p_l * 0.45, 220.0, 0.85, self.fs)
            * 1.45;
        let roll_r = self
            .bp_r
            .process(self.brown_r + p_r * 0.45, 235.0, 0.85, self.fs)
            * 1.45;

        // Shallow sea tide wash breathing every ~7 seconds
        let tide = (0.5 + 0.5 * (t * 0.90).sin()).powi(2) as f32;
        let sea_l = self
            .bp_hi_l
            .process(p_l, 780.0 + 320.0 * tide, 0.8, self.fs)
            * (0.65 + 0.95 * tide);
        let sea_r = self
            .bp_hi_r
            .process(p_r, 820.0 + 300.0 * tide, 0.8, self.fs)
            * (0.65 + 0.95 * tide);

        // Iconic soft rail joint double-pulse ("da-dum ... da-dum") every 1.45s
        let cycle = t % 1.45;
        let pulse_a = (-((cycle - 0.12) / 0.045).powi(2)).exp() as f32;
        let pulse_b = (-((cycle - 0.31) / 0.052).powi(2)).exp() as f32 * 0.82;
        let clack_env = pulse_a + pulse_b;
        let clack = (Self::sine_hz(t, 92.0) * 0.55 + Self::sine_hz(t, 148.0) * 0.25 + p_l * 0.45)
            * clack_env
            * 0.26;

        (
            (roll_l * 0.72 + sea_l * 0.58 + clack * 0.92) * 1.32,
            (roll_r * 0.72 + sea_r * 0.58 + clack * 1.08) * 1.32,
        )
    }

    /// Warm Hisaishi-inspired pentatonic / maj7 soft Rhodes piano & celesta gentle arpeggio.
    fn step_piano(
        &mut self,
        frame: u64,
        t: f64,
        gain: f32,
        signals: Option<&SoundscapeEventSignals>,
    ) -> (f32, f32) {
        // Gentle Fmaj7 -> G6 -> Em7 -> Am7 progression frequencies (Hz)
        const CHORDS: &[[f32; 4]] = &[
            [174.61, 220.00, 261.63, 329.63], // Fmaj7
            [196.00, 246.94, 293.66, 329.63], // G6
            [164.81, 246.94, 293.66, 392.00], // Em7
            [220.00, 261.63, 329.63, 392.00], // Am7
        ];
        const MELODY: &[f32] = &[
            523.25, 587.33, 659.25, 783.99, 659.25, 587.33, 523.25, 440.00,
        ];

        if frame >= self.next_event_frame {
            // Shifted exponential: an exponential tail above a musical floor, with the
            // mean interval of the old 0.85–1.35 s uniform gap preserved.
            let gap = PIANO_MIN_GAP_SECONDS * self.fs
                + poisson_gap_frames(self.rng.unit_open(), PIANO_GAP_RATE_HZ, self.fs);
            self.next_event_frame = frame + gap.max(1.0) as u64;
            let chord = CHORDS[(self.piano_step / 4) % CHORDS.len()];
            let note_idx = self.piano_step % 4;
            let freq = if note_idx == 3 && self.rng.unit() > 0.35 {
                MELODY[self.piano_step % MELODY.len()]
            } else {
                chord[note_idx]
            };
            self.piano_step = self.piano_step.wrapping_add(1);
            let pan = 0.24 + self.rng.unit() * 0.52;
            let amp = if freq > 450.0 { 0.14 } else { 0.20 };
            let spec = piano_strike(freq, amp, pan, self.fs);
            self.quietest_voice().strike(spec);
            if let Some(sig) = signals {
                sig.trigger_piano(((amp / 0.20) * gain).clamp(0.0, 1.0));
            }
        }

        // Subtle warm felt-piano air pad underneath so loudness stays cozy and continuous
        let pad_env = 0.76 + 0.24 * (t * 0.22).sin() as f32;
        let bed_l = (Self::sine_hz(t, 174.61) * 0.12 + Self::sine_hz(t, 261.63) * 0.09) * pad_env;
        let bed_r = (Self::sine_hz(t, 220.00) * 0.11 + Self::sine_hz(t, 329.63) * 0.08) * pad_env;

        let (nl, nr) = self.advance_voices();
        let (el, er) = self.reflections.process(nl + nr);
        let raw_l = bed_l + (nl + el) * 1.45;
        let raw_r = bed_r + (nr + er) * 1.45;
        // Soft low-pass warmth so keys sound felt-damped
        self.lp_l += (raw_l - self.lp_l) * self.piano_lp_coeff;
        self.lp_r += (raw_r - self.lp_r) * self.piano_lp_coeff;
        (self.lp_l * 1.65, self.lp_r * 1.65)
    }
}

/// Strike spec for one wind-chime tube: the measured 5-mode bank, a hard contact time
/// and a short micro-collision train (the striker bounces within ~15 ms).
fn chime_strike(tube: usize, fs: f64, rng: &mut Rng) -> StrikeSpec {
    let f0 = CHIME_TUBES_HZ[tube];
    let mut modes = [(0.0_f32, 0.0_f32, 0.0_f32); MAX_MODES];
    for (slot, i) in modes.iter_mut().zip(0..MAX_MODES) {
        *slot = (
            f0 * CHIME_MODE_RATIOS[i],
            CHIME_MODE_T60[i],
            CHIME_MODE_GAINS[i],
        );
    }
    let mut spec = StrikeSpec::single_contact(
        &modes,
        CHIME_STRIKE_AMP,
        CHIME_TUBE_PAN[tube],
        CHIME_CONTACT_SECONDS,
        fs,
    );
    spec.tap_count = 3;
    let mut delay = 0u32;
    for i in 1..3 {
        let gap = (0.0016 + rng.unit() * 0.0042) * fs as f32;
        delay += gap as u32;
        spec.taps[i] = (delay, (0.55 / i as f32) * (0.75 + rng.unit() * 0.5));
    }
    spec
}

/// Strike spec for one piano note: 3 stretched partials, upper partials decaying
/// faster, and a soft felt contact time that keeps the high partials quiet.
fn piano_strike(f0: f32, amp: f32, pan: f32, fs: f64) -> StrikeSpec {
    let t60 = piano_t60(f0);
    let mut modes = [(0.0_f32, 0.0_f32, 0.0_f32); MAX_MODES];
    for (k, slot) in modes.iter_mut().enumerate().take(3) {
        let k = (k + 1) as f32;
        let freq = k * f0 * (1.0 + PIANO_INHARMONICITY_B * k * k).sqrt();
        *slot = (freq, t60 / k.sqrt(), PIANO_PARTIAL_GAINS[k as usize - 1]);
    }
    StrikeSpec::single_contact(&modes[..3], amp, pan, PIANO_CONTACT_SECONDS, fs)
}

/// Real-time 6-track stereo ambient mixer source with per-track atomic gains,
/// click-free smoothing, and automatic TTS audio ducking.
pub struct SoundscapeSource {
    frame: u64,
    sample_rate: u32,
    fade_in_frames: f64,
    fade_out_frames: u32,
    emit_right: bool,
    pending_right: f32,
    stop_flag: Arc<AtomicBool>,
    fade_out_frame: Option<u32>,
    track_gains: Arc<[AtomicU32; 6]>,
    smoothed_gains: [f32; 6],
    duck_requested: Arc<AtomicBool>,
    duck: DuckRamp,
    engines: [TrackEngine; 6],
    event_signals: Option<Arc<SoundscapeEventSignals>>,
}

impl SoundscapeSource {
    #[cfg(test)]
    pub fn new(preset: SoundscapePreset) -> Self {
        Self::with_handle(preset).0
    }

    /// Gain the ducking envelope is applying right now (test support).
    #[cfg(test)]
    pub fn duck_gain(&self) -> f32 {
        self.duck.gain()
    }

    #[allow(dead_code)]
    pub fn with_handle(preset: SoundscapePreset) -> (Self, SoundscapeHandle) {
        let mut mix = SoundscapeMix {
            rain: 0.0,
            fireplace: 0.0,
            breeze: 0.0,
            cosmos: 0.0,
            train: 0.0,
            piano: 0.0,
            recipe: None,
        };
        preset.set_mix_value(&mut mix, 1.0);
        Self::with_mix_handle(&mix)
    }

    pub fn with_mix_handle(mix: &SoundscapeMix) -> (Self, SoundscapeHandle) {
        Self::with_mix_handle_and_signals(mix, None)
    }

    pub fn with_mix_handle_and_signals(
        mix: &SoundscapeMix,
        event_signals: Option<Arc<SoundscapeEventSignals>>,
    ) -> (Self, SoundscapeHandle) {
        Self::with_mix_handle_and_signals_at_rate(mix, event_signals, SAMPLE_RATE)
    }

    /// Same as [`Self::with_mix_handle_and_signals`], but synthesises at `sample_rate`
    /// instead of the 44.1 kHz default. Every rate-dependent constant (pink-noise design,
    /// one-pole corners, event gaps, fades) is derived from this value, so a caller that
    /// knows the device rate can avoid rodio's resampling step.
    pub fn with_mix_handle_and_signals_at_rate(
        mix: &SoundscapeMix,
        event_signals: Option<Arc<SoundscapeEventSignals>>,
        sample_rate: u32,
    ) -> (Self, SoundscapeHandle) {
        let fs = sample_rate.max(8_000) as f64;
        let m = mix.clamped();
        let initial = [m.rain, m.fireplace, m.breeze, m.cosmos, m.train, m.piano];
        let track_gains = Arc::new([
            AtomicU32::new(initial[0].to_bits()),
            AtomicU32::new(initial[1].to_bits()),
            AtomicU32::new(initial[2].to_bits()),
            AtomicU32::new(initial[3].to_bits()),
            AtomicU32::new(initial[4].to_bits()),
            AtomicU32::new(initial[5].to_bits()),
        ]);
        let duck_requested = Arc::new(AtomicBool::new(false));
        let stop_flag = Arc::new(AtomicBool::new(false));
        let handle = SoundscapeHandle {
            stop_flag: Arc::clone(&stop_flag),
            track_gains: Arc::clone(&track_gains),
            duck_requested: Arc::clone(&duck_requested),
        };
        let engines = [
            TrackEngine::new(0x51A7_9E23_8841_C0D1, fs),
            TrackEngine::new(0x7F31_4B12_1905_AA37, fs),
            TrackEngine::new(0x2C94_D718_553E_91B3, fs),
            TrackEngine::new(0x9E48_22F1_67C4_3319, fs),
            TrackEngine::new(0x4A11_C8E7_3109_F42D, fs),
            TrackEngine::new(0xB390_77A2_54C1_826F, fs),
        ];
        let source = Self {
            frame: 0,
            sample_rate: sample_rate.max(8_000),
            fade_in_frames: FADE_IN_SECONDS * fs,
            fade_out_frames: (FADE_OUT_SECONDS * fs) as u32,
            emit_right: false,
            pending_right: 0.0,
            stop_flag,
            fade_out_frame: None,
            track_gains,
            smoothed_gains: initial,
            duck_requested,
            duck: DuckRamp::new(fs),
            engines,
            event_signals,
        };
        (source, handle)
    }

    fn synthesize_frame(&mut self) -> Option<(f32, f32)> {
        if self.fade_out_frame.is_none() && self.stop_flag.load(Ordering::Relaxed) {
            self.fade_out_frame = Some(0);
        }
        let fade_out = if let Some(ref mut step) = self.fade_out_frame {
            if *step >= self.fade_out_frames {
                return None;
            }
            let p = *step as f64 / self.fade_out_frames as f64;
            *step += 1;
            (0.5 + 0.5 * (p * std::f64::consts::PI).cos()) as f32
        } else {
            1.0
        };

        let t = self.frame as f64 / self.sample_rate as f64;
        let fade_in = if (self.frame as f64) < self.fade_in_frames {
            let p = self.frame as f64 / self.fade_in_frames;
            (0.5 - 0.5 * (p * std::f64::consts::PI).cos()) as f32
        } else {
            1.0
        };

        let want_duck = self.duck_requested.load(Ordering::Relaxed);
        let fade = fade_in * fade_out * self.duck.advance(want_duck);

        let mut mix_l = 0.0_f32;
        let mut mix_r = 0.0_f32;
        let mut energy_weight = 0.0_f32;

        for i in 0..6 {
            let target =
                f32::from_bits(self.track_gains[i].load(Ordering::Relaxed)).clamp(0.0, 1.0);
            self.smoothed_gains[i] += (target - self.smoothed_gains[i]) * 0.0025;
            let g = self.smoothed_gains[i];
            if g < 0.001 {
                continue;
            }
            let (tl, tr) = match i {
                0 => self.engines[0].step_rain(self.frame, t),
                1 => {
                    self.engines[1].step_fireplace(self.frame, t, g, self.event_signals.as_deref())
                }
                2 => self.engines[2].step_breeze(self.frame, t),
                3 => self.engines[3].step_cosmos(self.frame, t),
                4 => self.engines[4].step_train(t),
                _ => self.engines[5].step_piano(self.frame, t, g, self.event_signals.as_deref()),
            };
            mix_l += tl * g;
            mix_r += tr * g;
            energy_weight += g * g;
        }

        // Gentle RMS compensation when multiple tracks are active simultaneously
        let norm = if energy_weight > 1.0 {
            1.0 / energy_weight.sqrt()
        } else {
            1.0
        };

        self.frame = self.frame.wrapping_add(1);
        let l = (mix_l * norm * fade * 1.38).tanh() * 0.86;
        let r = (mix_r * norm * fade * 1.38).tanh() * 0.86;
        Some((l, r))
    }
}

impl Iterator for SoundscapeSource {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.emit_right {
            self.emit_right = false;
            return Some(self.pending_right);
        }
        let (l, r) = self.synthesize_frame()?;
        self.pending_right = r;
        self.emit_right = true;
        Some(l)
    }
}

impl Source for SoundscapeSource {
    fn current_frame_len(&self) -> Option<usize> {
        Some(2048)
    }

    fn channels(&self) -> u16 {
        CHANNELS
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Soft 3-note windchime arpeggio played gently when a Reading Light Vial focus session completes.
pub struct ChimeSource {
    frame: u64,
    total_frames: u64,
    emit_right: bool,
    pending_right: f32,
}

impl ChimeSource {
    pub fn new() -> Self {
        Self {
            frame: 0,
            total_frames: (SAMPLE_RATE as u64) * 3,
            emit_right: false,
            pending_right: 0.0,
        }
    }
}

impl Iterator for ChimeSource {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.emit_right {
            self.emit_right = false;
            return Some(self.pending_right);
        }
        if self.frame >= self.total_frames {
            return None;
        }
        let t = self.frame as f32 / SAMPLE_RATE as f32;
        self.frame += 1;
        let notes: &[(f32, f32, f32)] = &[
            (0.00, 523.25, 0.35), // C5
            (0.28, 659.25, 0.50), // E5
            (0.56, 783.99, 0.65), // G5
        ];
        let mut l = 0.0_f32;
        let mut r = 0.0_f32;
        for &(start, freq, pan) in notes {
            if t >= start {
                let dt = t - start;
                let attack = (dt / 0.025).min(1.0);
                let env = attack * (-dt * 1.9).exp() * 0.22;
                let tone = (dt * std::f32::consts::TAU * freq).sin()
                    + (dt * std::f32::consts::TAU * freq * 2.0).sin() * 0.18;
                let s = tone * env;
                l += s * (1.0 - pan);
                r += s * pan;
            }
        }
        self.pending_right = r.clamp(-0.85, 0.85);
        self.emit_right = true;
        Some(l.clamp(-0.85, 0.85))
    }
}

impl Source for ChimeSource {
    fn current_frame_len(&self) -> Option<usize> {
        Some(
            ((self.total_frames - self.frame) as usize) * CHANNELS as usize
                + usize::from(self.emit_right),
        )
    }

    fn channels(&self) -> u16 {
        CHANNELS
    }

    fn sample_rate(&self) -> u32 {
        SAMPLE_RATE
    }

    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs(3))
    }
}

/// Anchors Windows COM in the process-wide MTA on a parked daemon thread and primes
/// `cpal`'s global `IMMDeviceEnumerator` inside that MTA.
///
/// `cpal 0.15` initializes a process-global `IMMDeviceEnumerator` inside a `OnceLock`
/// using thread-local STA COM (`CoInitializeEx(COINIT_APARTMENTTHREADED)`). If the
/// first caller is a short-lived worker thread (e.g. a test, radio, or TTS thread),
/// thread exit calls `CoUninitialize()`, tearing down its apartment and invalidating
/// the global enumerator for subsequent threads (`STATUS_ACCESS_VIOLATION`).
#[cfg(target_os = "windows")]
fn ensure_wasapi_mta_anchor() {
    use std::ffi::c_void;
    use std::sync::{OnceLock, mpsc};

    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoInitializeEx(pv_reserved: *mut c_void, dw_co_init: u32) -> i32;
    }
    const COINIT_MULTITHREADED: u32 = 0x0;

    static ANCHOR: OnceLock<()> = OnceLock::new();
    ANCHOR.get_or_init(|| {
        let (tx, rx) = mpsc::sync_channel(0);
        if std::thread::Builder::new()
            .name("glow-wasapi-com".into())
            .spawn(move || {
                unsafe {
                    let _ = CoInitializeEx(std::ptr::null_mut(), COINIT_MULTITHREADED);
                }
                let _ = rodio::cpal::traits::HostTrait::default_output_device(
                    &rodio::cpal::default_host(),
                );
                let _ = tx.send(());
                loop {
                    std::thread::park();
                }
            })
            .is_ok()
        {
            let _ = rx.recv();
        }
    });
}

pub fn try_default_output_stream()
-> Result<(rodio::OutputStream, rodio::OutputStreamHandle), rodio::StreamError> {
    #[cfg(target_os = "windows")]
    ensure_wasapi_mta_anchor();
    rodio::OutputStream::try_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_soundscape_presets_produce_finite_non_clipping_audible_samples() {
        for preset in SoundscapePreset::ALL {
            let mut src = SoundscapeSource::new(preset);
            assert_eq!(src.channels(), 2);
            assert_eq!(src.sample_rate(), 44_100);
            let first_l = src.next().unwrap();
            let first_r = src.next().unwrap();
            assert!(
                first_l.abs() < 0.01 && first_r.abs() < 0.01,
                "{preset:?} should fade in smoothly without initial click"
            );
            let mut max_abs = 0.0_f32;
            let mut energy = 0.0_f64;
            let warmup = 44_100;
            for _ in 0..warmup {
                let _ = src.next().unwrap();
            }
            let count = 44_100 * 4;
            for _ in 0..count {
                let sample = src.next().unwrap();
                assert!(sample.is_finite(), "{preset:?} emitted non-finite sample");
                max_abs = max_abs.max(sample.abs());
                energy += (sample as f64) * (sample as f64);
            }
            assert!(max_abs <= 0.88, "{preset:?} clipped: max_abs={max_abs}");
            let rms = (energy / count as f64).sqrt();
            eprintln!(
                "soundscape {preset:?}: rms={rms:.4} ({:.1} dBFS), peak={max_abs:.4}",
                20.0 * rms.log10()
            );
            assert!(
                (0.14..=0.38).contains(&rms),
                "{preset:?} loudness outside comfortable audible target: rms={rms}"
            );
        }
    }

    #[test]
    fn event_amplitudes_are_heavy_tailed_instead_of_uniform() {
        let mut rng = Rng::new(0xA3B1_C2D3_E4F5_0617);
        let n = 20_000usize;
        // Rain left this law when it became a bubble population (`a = D·r^1.5`,
        // `D = u^10` — see `rain_bubbles_...`); the fireplace crackle still uses it.
        for (name, a_max, exponent, old_min) in [(
            "fireplace",
            FIRE_CRACKLE_AMP_MAX,
            FIRE_CRACKLE_AMP_EXPONENT,
            0.42_f32,
        )] {
            let mut amps: Vec<f32> = (0..n)
                .map(|_| heavy_tail_amp(rng.unit(), a_max, exponent))
                .collect();
            let floor = a_max * 10f32.powf(EVENT_AMP_FLOOR_DB / 20.0);
            let mean = amps.iter().map(|a| *a as f64).sum::<f64>() / n as f64;
            amps.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let median = amps[n / 2] as f64;
            // 重尾：中位数远低于均值（均匀分布下两者只差一个常数）。
            assert!(
                median < 0.5 * mean,
                "{name}: median {median:.4} vs mean {mean:.4} — not heavy-tailed"
            );
            // 绝大多数事件比旧均匀分布的下限还轻。
            let below = amps.iter().filter(|a| **a < old_min).count() as f64 / n as f64;
            assert!(below > 0.5, "{name}: only {below:.2} below the old floor");
            assert!(amps[0] >= floor - 1e-6, "{name}: below the -40 dB floor");
            assert!(amps[n - 1] <= a_max + 1e-6, "{name}: above a_max");
            // 形状：对 u^k 的理论 CDF 做 KS（-40 dB 截断会把约 32 % 的样本并成一个值，
            // 所以按并列值的最后一名的经验 CDF 来比）。
            let mut d = 0.0_f64;
            let mut prev_cdf = 0.0_f64;
            let mut i = 0usize;
            while i < n {
                let a = amps[i];
                let mut j = i;
                while j + 1 < n && amps[j + 1] == a {
                    j += 1;
                }
                let cdf = if a < floor {
                    0.0
                } else {
                    ((a / a_max) as f64).powf(1.0 / exponent as f64)
                };
                d = d
                    .max(((j + 1) as f64 / n as f64 - cdf).abs())
                    .max((prev_cdf - i as f64 / n as f64).abs());
                prev_cdf = cdf;
                i = j + 1;
            }
            let critical = 1.63 / (n as f64).sqrt();
            assert!(d < critical, "{name}: KS D={d:.5} exceeds {critical:.5}");
        }
    }

    #[test]
    fn fireplace_bed_follows_the_crackle_energy_with_a_120ms_tau() {
        let fs = 44_100.0;
        let mut engine = TrackEngine::new(0xF12E_0001, fs);
        assert_eq!(engine.background_coupling_gain(), 1.0);

        // 跑到第一声爆裂。
        let mut fired = None;
        for frame in 0..(2.0 * fs) as u64 {
            engine.step_fireplace(frame, frame as f64 / fs, 1.0, None);
            if engine.crackle_energy > 0.0 {
                fired = Some(frame);
                break;
            }
        }
        let fired = fired.expect("a crackle should fire within 2 s");
        let peak = engine.crackle_energy;
        assert!(
            (engine.background_coupling_gain() - (1.0 + FIRE_BACKGROUND_COUPLING * peak)).abs()
                < 1e-6,
            "bed gain must follow the crackle energy"
        );
        assert!(engine.background_coupling_gain() > 1.0);

        // 抑制后续事件，量一个纯粹的衰减。
        engine.next_event_frame = u64::MAX;
        let tau_frames = (FIRE_BACKGROUND_TAU_SECONDS * fs) as u64;
        for frame in fired + 1..=fired + tau_frames {
            engine.step_fireplace(frame, frame as f64 / fs, 1.0, None);
        }
        let expected = peak as f64 * (-1.0_f64).exp();
        assert!(
            (engine.crackle_energy as f64 - expected).abs() < 0.01 * expected,
            "energy {} after one tau, want {expected}",
            engine.crackle_energy
        );
    }

    #[test]
    fn crickets_chirp_in_four_23ms_pulses_on_a_measured_carrier() {
        let fs = 44_100.0;
        for (index, params) in CRICKETS.iter().enumerate().take(CRICKET_COUNT) {
            let mut cricket = Cricket::new(index, fs);
            let mut rng = Rng::new(0xC41C_7E57 + index as u64);
            let total = (6.0 * fs) as usize;
            let mut mono = Vec::with_capacity(total);
            let mut pan_error = 0.0_f32;
            for frame in 0..total as u64 {
                let (l, r) = cricket.tick(frame, frame as f64 / fs, fs, &mut rng);
                if l.abs() + r.abs() > 1e-5 {
                    // 固定声像：全程左右比例不变。
                    pan_error = pan_error.max((r / (l + r) - params.2).abs());
                }
                mono.push(l + r);
            }
            assert!(
                pan_error < 1e-4,
                "cricket {index} moved: pan error {pan_error}"
            );

            // 脉冲结构：先取 ±0.25 ms 的滑动峰值当包络（载波每 4.5 个样本过零一次，直接对
            // |s| 阈值会把一声脉冲切成上百段），再阈值切出每一声脉冲。
            let peak = mono.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
            let half = (0.00025 * fs) as usize;
            let rect: Vec<f32> = mono.iter().map(|s| s.abs()).collect();
            let envelope: Vec<f32> = (0..rect.len())
                .map(|i| {
                    let lo = i.saturating_sub(half);
                    let hi = (i + half).min(rect.len() - 1);
                    rect[lo..=hi].iter().fold(0.0_f32, |m, &s| m.max(s))
                })
                .collect();
            let threshold = 0.05 * peak;
            let mut pulses: Vec<(usize, usize)> = Vec::new();
            let mut start = None;
            for (i, s) in envelope.iter().enumerate() {
                if *s > threshold {
                    start.get_or_insert(i);
                } else if let Some(st) = start.take() {
                    pulses.push((st, i));
                }
            }
            // 载波：首个脉冲起的 16384 点 FFT 的峰值落在实测载波上。
            let n = 16_384;
            let offset = pulses.first().map(|p| p.0).unwrap_or(0);
            let mut re = vec![0.0_f64; n];
            let mut im = vec![0.0_f64; n];
            for (i, s) in mono[offset..offset + n].iter().enumerate() {
                re[i] = *s as f64;
            }
            fft(&mut re, &mut im);
            let mut best = (0.0_f64, 0usize);
            for bin in (3_000.0 / fs * n as f64) as usize..(7_000.0 / fs * n as f64) as usize {
                let mag = re[bin] * re[bin] + im[bin] * im[bin];
                if mag > best.0 {
                    best = (mag, bin);
                }
            }
            let peak_hz = best.1 as f64 * fs / n as f64;
            assert!(
                (peak_hz - cricket.carrier_hz).abs() < 0.01 * cricket.carrier_hz,
                "cricket {index}: carrier {peak_hz:.0} Hz vs {}",
                cricket.carrier_hz
            );
            assert!(
                (4_000.0..=5_300.0).contains(&cricket.carrier_hz),
                "cricket {index}: carrier {} outside the measured 4.0–5.3 kHz",
                cricket.carrier_hz
            );

            let mut chirps: Vec<Vec<(usize, usize)>> = Vec::new();
            for pulse in pulses {
                let joins = chirps
                    .last()
                    .and_then(|c| c.last())
                    .is_some_and(|&(_, end)| (pulse.0 - end) as f64 / fs < 0.030);
                if joins {
                    chirps.last_mut().unwrap().push(pulse);
                } else {
                    chirps.push(vec![pulse]);
                }
            }
            let complete: Vec<&Vec<(usize, usize)>> = chirps
                .iter()
                .filter(|c| c.len() == CRICKET_PULSES)
                .collect();
            assert!(
                complete.len() >= 6,
                "cricket {index}: only {} complete chirps",
                complete.len()
            );
            // 末尾那一声可能被 6 s 缓冲截断（截断的脉冲不会闭合），只对完整的组断言。
            let safe_end = total as f64 - 0.2 * fs;
            let interior: Vec<&Vec<(usize, usize)>> = chirps
                .iter()
                .filter(|c| (c[0].0 as f64) < safe_end)
                .collect();
            assert!(
                interior.iter().all(|c| c.len() == CRICKET_PULSES),
                "cricket {index}: a chirp did not have exactly 4 pulses"
            );
            for chirp in &complete {
                for (k, &(st, en)) in chirp.iter().enumerate() {
                    let len_ms = (en - st) as f64 / fs * 1000.0;
                    assert!(
                        (len_ms - 23.0).abs() < 1.5,
                        "cricket {index}: pulse {k} is {len_ms:.2} ms, want 23 ms"
                    );
                    if k > 0 {
                        let gap_ms = (st - chirp[k - 1].1) as f64 / fs * 1000.0;
                        assert!(
                            (gap_ms - 16.0).abs() < 1.5,
                            "cricket {index}: gap {k} is {gap_ms:.2} ms, want 16 ms"
                        );
                    }
                }
            }
            // 组周期：实测 400–600 ms（±8 % 抖动）。
            let onsets: Vec<f64> = complete.iter().map(|c| c[0].0 as f64 / fs).collect();
            for pair in onsets.windows(2) {
                let interval = pair[1] - pair[0];
                assert!(
                    (0.400 * 0.92..=0.600 * 1.08).contains(&interval),
                    "cricket {index}: chirp interval {interval:.3}s outside 400–600 ms ±8%"
                );
            }
            let mean = (onsets[onsets.len() - 1] - onsets[0]) / (onsets.len() - 1) as f64;
            assert!(
                (mean - cricket.chirp_period_s).abs() < 0.03 * cricket.chirp_period_s,
                "cricket {index}: mean chirp period {mean:.3}s vs {}",
                cricket.chirp_period_s
            );
        }
        // 4.9 kHz 是雌虫听觉最佳频率，必须有一只落在上面。
        assert!(CRICKETS.iter().any(|c| (c.0 - 4_900.0).abs() < 1e-6));
        // 声像各自固定且互不相同。
        for (i, a) in CRICKETS.iter().enumerate() {
            assert!((0.15..=0.85).contains(&a.2));
            for b in &CRICKETS[i + 1..] {
                assert!((a.2 - b.2).abs() > 0.05);
            }
        }
    }

    #[test]
    fn ducking_ramps_over_600ms_holds_1200ms_and_releases_over_600ms() {
        let floor = duck_gain();
        // −12 dB is the DESIGN §8 第 18 项 target; the old code landed on 0.24 (−12.4 dB).
        assert!((20.0 * floor.log10() + 12.0).abs() < 1e-3, "floor={floor}");
        for fs in [44_100.0_f64, 48_000.0] {
            let attack = (DUCK_ATTACK_MS as f64 / 1000.0 * fs) as usize;
            let hold = (DUCK_HOLD_MS as f64 / 1000.0 * fs) as usize;
            let release = (DUCK_RELEASE_MS as f64 / 1000.0 * fs) as usize;
            let mut ramp = DuckRamp::new(fs);

            // Attack: monotone, linear, and it takes the whole 600 ms.
            let mut previous = ramp.advance(true);
            for frame in 1..attack {
                let gain = ramp.advance(true);
                assert!(gain <= previous, "fs={fs}: attack not monotone at {frame}");
                previous = gain;
                if frame == attack / 2 {
                    let mid = (1.0 + floor) / 2.0;
                    assert!(
                        (gain - mid).abs() < 1e-3,
                        "fs={fs}: halfway gain {gain} vs {mid}"
                    );
                }
            }
            let landed = ramp.advance(true);
            assert!(
                (landed - floor).abs() < 1e-6,
                "fs={fs}: gain {landed} after {attack} frames, want {floor}"
            );
            // Two frames short of the ramp it is still above the floor.
            let mut early = DuckRamp::new(fs);
            for _ in 0..(attack - 2) {
                early.advance(true);
            }
            let two_steps = 2.0 * (1.0 - floor as f64) / attack as f64;
            assert!(
                (early.gain() as f64 - floor as f64 - two_steps).abs() < 1e-6,
                "fs={fs}: ramp finished early at {}",
                early.gain()
            );

            // Hold: withdrawing the request leaves the bed down for the full 1.2 s.
            for _ in 0..hold {
                let gain = ramp.advance(false);
                assert!(
                    (gain - floor).abs() < 1e-6,
                    "fs={fs}: bed moved during hold"
                );
            }
            // Release: back to unity 600 ms after the hold ends.
            let mut released = ramp.advance(false);
            for _ in 1..release {
                released = ramp.advance(false);
            }
            assert!(
                (released - 1.0).abs() < 1e-6,
                "fs={fs}: gain {released} after hold + release"
            );
            assert!((ramp.advance(false) - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn ducking_re_requested_during_a_release_resumes_from_the_current_level() {
        let fs = 44_100.0;
        let mut ramp = DuckRamp::new(fs);
        for _ in 0..((DUCK_ATTACK_MS as f64 / 1000.0 * fs) as usize + 10) {
            ramp.advance(true);
        }
        for _ in 0..((DUCK_HOLD_MS as f64 / 1000.0 * fs) as usize + 1_000) {
            ramp.advance(false);
        }
        let mid_release = ramp.gain();
        assert!(
            mid_release > duck_gain() && mid_release < 1.0,
            "{mid_release}"
        );
        // A new request must not jump: the next frame moves by at most one ramp step.
        let after = ramp.advance(true);
        let step = (1.0 - duck_gain() as f64) / (DUCK_ATTACK_MS as f64 / 1000.0 * fs);
        assert!(
            (mid_release - after).abs() < (step as f32) * 1.5,
            "jump of {} vs step {step}",
            mid_release - after
        );
    }

    #[test]
    fn soundscape_source_drives_its_duck_gain_from_the_handle() {
        let (mut src, handle) = SoundscapeSource::with_handle(SoundscapePreset::Breeze);
        let fs = SAMPLE_RATE as f64;
        let attack = (DUCK_ATTACK_MS as f64 / 1000.0 * fs) as usize;
        let hold = (DUCK_HOLD_MS as f64 / 1000.0 * fs) as usize;
        let pull = |src: &mut SoundscapeSource, frames: usize| {
            for _ in 0..frames {
                src.next().unwrap();
                src.next().unwrap();
            }
        };
        assert_eq!(src.duck_gain(), 1.0);
        handle.set_ducking(true);
        pull(&mut src, attack);
        assert!(
            (src.duck_gain() - duck_gain()).abs() < 1e-6,
            "source gain {} after the attack ramp",
            src.duck_gain()
        );
        handle.set_ducking(false);
        pull(&mut src, hold);
        assert!(
            (src.duck_gain() - duck_gain()).abs() < 1e-6,
            "source gain {} during the hold",
            src.duck_gain()
        );
        pull(&mut src, (DUCK_RELEASE_MS as f64 / 1000.0 * fs) as usize);
        assert!(
            (src.duck_gain() - 1.0).abs() < 1e-6,
            "source gain {} after the release ramp",
            src.duck_gain()
        );
    }

    #[test]
    fn multi_track_recipe_and_tts_ducking_scale_cleanly() {
        let mix = SoundscapeMix::from_recipe("sea_train");
        let (mut src, handle) = SoundscapeSource::with_mix_handle(&mix);
        for _ in 0..44_100 {
            let _ = src.next().unwrap();
        }
        let mut normal_e = 0.0_f64;
        for _ in 0..44_100 {
            let s = src.next().unwrap();
            assert!(s.abs() <= 0.88);
            normal_e += (s as f64) * (s as f64);
        }
        let normal_rms = (normal_e / 44_100.0).sqrt();

        handle.set_ducking(true);
        // 600 ms 斜坡 + 1.2 s 保持：等到斜坡走完再量电平。
        for _ in 0..44_100 {
            let _ = src.next().unwrap();
        }
        let mut ducked_e = 0.0_f64;
        for _ in 0..44_100 {
            let s = src.next().unwrap();
            ducked_e += (s as f64) * (s as f64);
        }
        let ducked_rms = (ducked_e / 44_100.0).sqrt();
        assert!(
            ducked_rms < normal_rms * 0.45,
            "TTS ducking should smoothly lower ambient loudness: normal={normal_rms}, ducked={ducked_rms}"
        );
    }

    #[test]
    fn rodio_default_output_pulls_real_frames_from_soundscape() {
        use std::sync::atomic::AtomicUsize;

        struct CountingSource {
            inner: SoundscapeSource,
            pulled: Arc<AtomicUsize>,
        }
        impl Iterator for CountingSource {
            type Item = f32;
            fn next(&mut self) -> Option<f32> {
                let s = self.inner.next()?;
                self.pulled.fetch_add(1, Ordering::Relaxed);
                Some(s)
            }
        }
        impl Source for CountingSource {
            fn current_frame_len(&self) -> Option<usize> {
                self.inner.current_frame_len()
            }
            fn channels(&self) -> u16 {
                self.inner.channels()
            }
            fn sample_rate(&self) -> u32 {
                self.inner.sample_rate()
            }
            fn total_duration(&self) -> Option<Duration> {
                self.inner.total_duration()
            }
        }

        if let Ok((_stream, handle)) = try_default_output_stream() {
            let sink = rodio::Sink::try_new(&handle).unwrap();
            sink.set_volume(0.0);
            let pulled = Arc::new(AtomicUsize::new(0));
            let (src, stop_handle) = SoundscapeSource::with_handle(SoundscapePreset::Breeze);
            sink.append(CountingSource {
                inner: src,
                pulled: Arc::clone(&pulled),
            });
            std::thread::sleep(Duration::from_millis(180));
            stop_handle.trigger_fade_out();
            let count = pulled.load(Ordering::Relaxed);
            assert!(count > 2_000, "pulled={count}");
        }
    }

    #[test]
    fn default_output_stream_survives_ephemeral_worker_threads() {
        for _ in 0..3 {
            std::thread::spawn(|| {
                let _ = try_default_output_stream();
            })
            .join()
            .expect("audio probe thread should not crash");
        }
    }

    #[test]
    fn chime_source_terminates_cleanly_without_clipping() {
        let mut chime = ChimeSource::new();
        let total = 44_100 * 3 * 2;
        assert_eq!(chime.current_frame_len(), Some(total));
        let first_l = chime.next().unwrap();
        let first_r = chime.next().unwrap();
        let mut count = 2usize;
        let mut max_abs = first_l.abs().max(first_r.abs());
        for sample in chime {
            assert!(sample.is_finite());
            max_abs = max_abs.max(sample.abs());
            count += 1;
        }
        assert_eq!(count, total);
        assert!(max_abs > 0.05 && max_abs <= 0.85);
    }

    #[test]
    fn long_running_cosmos_keeps_smooth_waveform_after_one_hour_and_fades_out_cleanly() {
        let (mut src, handle) = SoundscapeSource::with_handle(SoundscapePreset::Cosmos);
        src.frame = (SAMPLE_RATE as u64) * 3600;
        src.engines[3].next_event_frame = src.frame + 100_000;
        let mut prev_l = src.next().unwrap();
        let _prev_r = src.next().unwrap();
        let mut identical_runs = 0usize;
        let mut max_step = 0.0_f32;
        for _ in 0..2048 {
            let l = src.next().unwrap();
            let _r = src.next().unwrap();
            assert!(l.is_finite());
            let delta = (l - prev_l).abs();
            if delta < 1e-7 {
                identical_runs += 1;
            }
            max_step = max_step.max(delta);
            prev_l = l;
        }
        assert!(identical_runs < 10, "identical_runs={identical_runs}");
        assert!(max_step < 0.05, "max_step={max_step}");

        handle.trigger_fade_out();
        let fade_out_frames = src.fade_out_frames as usize;
        let mut remaining = Vec::new();
        for s in src {
            remaining.push(s);
            assert!(remaining.len() <= (fade_out_frames + 4) * 2);
        }
        assert_eq!(remaining.len(), fade_out_frames * 2);
        let tail_max = remaining[remaining.len() - 64..]
            .iter()
            .fold(0.0_f32, |m, &s| m.max(s.abs()));
        assert!(tail_max < 0.005, "tail_max={tail_max}");
    }

    /// Iterative radix-2 FFT (test support only).
    fn fft(re: &mut [f64], im: &mut [f64]) {
        let n = re.len();
        let mut j = 0usize;
        for i in 1..n {
            let mut bit = n >> 1;
            while j & bit != 0 {
                j ^= bit;
                bit >>= 1;
            }
            j |= bit;
            if i < j {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let mut len = 2;
        while len <= n {
            let ang = -std::f64::consts::TAU / len as f64;
            for start in (0..n).step_by(len) {
                for k in 0..len / 2 {
                    let (sin, cos) = (ang * k as f64).sin_cos();
                    let a = start + k;
                    let b = a + len / 2;
                    let tr = re[b] * cos - im[b] * sin;
                    let ti = re[b] * sin + im[b] * cos;
                    re[b] = re[a] - tr;
                    im[b] = im[a] - ti;
                    re[a] += tr;
                    im[a] += ti;
                }
            }
            len <<= 1;
        }
    }

    /// Octave-band power of `samples` (Hann window, non-overlapping frames).
    fn octave_band_power(samples: &[f32], fs: f64, centers: &[f64]) -> Vec<f64> {
        const N: usize = 16_384;
        let mut power = vec![0.0_f64; centers.len()];
        let mut frames = 0usize;
        for chunk in samples.chunks_exact(N) {
            let mut re = vec![0.0_f64; N];
            let mut im = vec![0.0_f64; N];
            for (i, &s) in chunk.iter().enumerate() {
                let window = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / N as f64).cos();
                re[i] = s as f64 * window;
            }
            fft(&mut re, &mut im);
            for (band, &fc) in centers.iter().enumerate() {
                let lo = (fc / std::f64::consts::SQRT_2 / fs * N as f64)
                    .floor()
                    .max(1.0) as usize;
                let hi =
                    ((fc * std::f64::consts::SQRT_2 / fs * N as f64).ceil() as usize).min(N / 2);
                for bin in lo..hi {
                    power[band] += re[bin] * re[bin] + im[bin] * im[bin];
                }
            }
            frames += 1;
        }
        for p in &mut power {
            *p /= frames.max(1) as f64;
        }
        power
    }

    #[test]
    fn poisson_event_gaps_follow_an_exponential_distribution() {
        let fs = 44_100.0;
        let mut rng = Rng::new(0xC0FF_EE11_2233_4455);
        let count = 20_000usize;
        for (name, rate) in [
            ("fireplace", FIREPLACE_CRACKLE_RATE_HZ),
            ("cosmos", COSMOS_CHIME_RATE_HZ),
        ] {
            let mut gaps: Vec<f64> = (0..count)
                .map(|_| poisson_gap_frames(rng.unit_open(), rate, fs) / fs)
                .collect();
            let mean = gaps.iter().sum::<f64>() / count as f64;
            let expected = 1.0 / rate;
            // Mean of the exponential law, relative tolerance from the 1/sqrt(N) spread.
            assert!(
                (mean - expected).abs() < 0.03 * expected,
                "{name}: mean gap {mean:.5}s vs expected {expected:.5}s"
            );
            // Kolmogorov–Smirnov against Exp(rate).
            gaps.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let mut d = 0.0_f64;
            for (i, &gap) in gaps.iter().enumerate() {
                let cdf = 1.0 - (-rate * gap).exp();
                let above = (i + 1) as f64 / count as f64 - cdf;
                let below = cdf - i as f64 / count as f64;
                d = d.max(above.abs().max(below.abs()));
            }
            let critical = 1.63 / (count as f64).sqrt(); // alpha = 0.01
            assert!(d < critical, "{name}: KS D={d:.5} exceeds {critical:.5}");
            // A uniform gap law has a hard lower edge; an exponential one does not.
            assert!(
                gaps[0] < 0.05 * expected,
                "{name}: shortest gap {:.5}s is not near zero",
                gaps[0]
            );
        }
    }

    #[test]
    fn event_rates_preserve_the_previous_uniform_gap_means() {
        // The old gaps were `A + rng % B` frames at 44.1 kHz, mean `A + B/2`. Rain is
        // deliberately not in this list any more: its event density moved from one drip
        // every 8_100 frames to a bubble population of Λ = 400–1000 events/s.
        for (name, rate, mean_frames) in [
            (
                "fireplace",
                FIREPLACE_CRACKLE_RATE_HZ,
                3_400.0 + 13_500.0 / 2.0,
            ),
            ("cosmos", COSMOS_CHIME_RATE_HZ, 28_000.0 + 44_000.0 / 2.0),
            ("piano", PIANO_NOTE_RATE_HZ, 36_000.0 + 22_000.0 / 2.0),
        ] {
            let mean_seconds = mean_frames / 44_100.0;
            assert!(
                (1.0 / rate - mean_seconds).abs() < 1e-9,
                "{name}: rate {rate} no longer matches mean gap {mean_seconds}s"
            );
        }
        // The piano floor is taken out of the mean, so the shifted exponential still
        // averages to the old interval.
        let shifted_mean = PIANO_MIN_GAP_SECONDS + 1.0 / PIANO_GAP_RATE_HZ;
        assert!((shifted_mean - 1.0 / PIANO_NOTE_RATE_HZ).abs() < 1e-9);
    }

    #[test]
    fn rain_bubbles_follow_a_fifty_bin_inverse_fifth_power_population() {
        // Radius bins: 50, log-spaced 0.5–7 mm, so `f = 3/r` spans 6 kHz … 428 Hz.
        assert_eq!(RAIN_RADIUS_BINS, 50);
        assert!((rain_radius_mm(0) - 0.5).abs() < 1e-12);
        assert!((rain_radius_mm(RAIN_RADIUS_BINS - 1) - 7.0).abs() < 1e-9);
        let ratio = rain_radius_mm(1) / rain_radius_mm(0);
        for bin in 1..RAIN_RADIUS_BINS {
            let step = rain_radius_mm(bin) / rain_radius_mm(bin - 1);
            assert!(
                (step - ratio).abs() < 1e-9 * ratio,
                "bin {bin} is not log-spaced: step {step} vs {ratio}"
            );
        }
        assert!((bubble_freq_hz(0.5) - 6_000.0).abs() < 1e-9);
        assert!((bubble_freq_hz(7.0) - 428.571).abs() < 0.01);

        let fs = 44_100.0;
        let mut engine = TrackEngine::new(0x5EED_0A11, fs);
        // Weights: `1/r^5`, normalised so the bins sum to one.
        let mut total = 0.0_f64;
        for bin in 0..RAIN_RADIUS_BINS {
            let weight = engine.rain_weights[bin] as f64;
            total += weight;
            let expected = (rain_radius_mm(0) / rain_radius_mm(bin)).powf(RAIN_GAMMA);
            let got = weight / engine.rain_weights[0] as f64;
            assert!(
                (got - expected).abs() < 1e-4 * expected,
                "bin {bin}: weight ratio {got} vs 1/r^5 {expected}"
            );
        }
        assert!((total - 1.0).abs() < 1e-5, "weights sum to {total}");
        // γ = 5 is the rain end of the scale (γ = 0–3 reads as a stream): the smallest
        // bubble is the most frequent one by a wide margin.
        assert!(engine.rain_weights[0] > 20.0 * engine.rain_weights[RAIN_RADIUS_BINS - 1]);

        // One minute of the population: the event rate stays inside Λ = 400–1000/s, the
        // total matches the Λ that was actually in force, and every bin's count follows
        // its Poisson expectation.
        let frames = (60.0 * fs) as u64;
        let mut lambda_sum = 0.0_f64;
        let mut lambda_min = f64::MAX;
        let mut lambda_max = 0.0_f64;
        for frame in 0..frames {
            let _ = engine.rain_bubbles(frame);
            lambda_sum += engine.rain_lambda_hz;
            lambda_min = lambda_min.min(engine.rain_lambda_hz);
            lambda_max = lambda_max.max(engine.rain_lambda_hz);
        }
        let seconds = frames as f64 / fs;
        let mean_lambda = lambda_sum / frames as f64;
        let events: u64 = engine.rain_bin_events.iter().map(|c| *c as u64).sum();
        let measured = events as f64 / seconds;
        eprintln!(
            "rain population: {events} events in {seconds:.0}s = {measured:.1}/s (mean Λ {mean_lambda:.0}/s, Λ range {lambda_min:.0}–{lambda_max:.0}), max {} of {RAIN_RESONATORS} resonators ringing at once",
            engine.rain_max_active
        );
        assert!(
            lambda_min >= RAIN_LAMBDA_MIN_HZ - 1e-6 && lambda_max <= RAIN_LAMBDA_MAX_HZ + 1e-6,
            "Λ left the 400–1000/s band: {lambda_min}–{lambda_max}"
        );
        assert!(
            (RAIN_LAMBDA_MIN_HZ..=RAIN_LAMBDA_MAX_HZ).contains(&measured),
            "measured event rate {measured:.1}/s outside 400–1000/s"
        );
        assert!(
            (measured - mean_lambda).abs() < 0.05 * mean_lambda,
            "measured rate {measured:.1}/s vs mean Λ {mean_lambda:.1}/s"
        );
        // The pool must never run out of resonators.
        assert!(
            engine.rain_max_active < RAIN_RESONATORS as u32,
            "pool saturated: {} of {RAIN_RESONATORS} ringing at once",
            engine.rain_max_active
        );
        for bin in 0..RAIN_RADIUS_BINS {
            let expected = mean_lambda * engine.rain_weights[bin] as f64 * seconds;
            let got = engine.rain_bin_events[bin] as f64;
            let tolerance = 5.0 * expected.sqrt() + 10.0;
            assert!(
                (got - expected).abs() < tolerance,
                "bin {bin} (r={:.2} mm): {got} events vs Poisson {expected:.1}",
                rain_radius_mm(bin)
            );
        }
    }

    #[test]
    fn rain_bubble_amplitudes_grow_with_the_radius_and_a_heavy_tailed_depth() {
        // a = D·r^1.5 with D = u^10: four times the radius is eight times the amplitude.
        for u in [0.1_f32, 0.5, 0.9, 1.0] {
            let small = bubble_amp(1.0, u);
            let big = bubble_amp(4.0, u);
            assert!(big > small);
            assert!(
                (big / small - 8.0).abs() < 1e-3,
                "u={u}: 4 mm / 1 mm amplitude ratio {} is not r^1.5",
                big / small
            );
        }
        // Depth factor: u^10 is heavy-tailed (median 0.5^10 ≈ 1e-3 against a mean of 1/11).
        let mut rng = Rng::new(0xA3B1_C2D3_E4F5_0617);
        let n = 20_000usize;
        let mut amps: Vec<f32> = (0..n).map(|_| bubble_amp(1.0, rng.unit())).collect();
        let mean = amps.iter().map(|a| *a as f64).sum::<f64>() / n as f64;
        amps.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let median = amps[n / 2] as f64;
        assert!(
            median < 0.02 * mean,
            "rain depth factor is not heavy-tailed: median {median:.5} vs mean {mean:.5}"
        );
        assert!(
            (median / mean - 0.5_f64.powi(10) * 11.0).abs() < 0.005,
            "median/mean {} does not match u^10",
            median / mean
        );
        // The largest of 20 000 draws sits just under the u = 1 end of the law.
        assert!(amps[n - 1] <= RAIN_BUBBLE_AMP_SCALE);
        assert!(
            amps[n - 1] > 0.99 * RAIN_BUBBLE_AMP_SCALE,
            "largest sample {} is not at the top of the law",
            amps[n - 1]
        );

        // How often does the ceiling bind? Draw bubbles the way the population does
        // (radius from the rate weights, depth uniform) and count the capped ones.
        let engine = TrackEngine::new(0x5EED_0A11, 44_100.0);
        let mut capped = 0usize;
        for _ in 0..n {
            let pick = rng.unit() as f64;
            let mut acc = 0.0_f64;
            let mut bin = RAIN_RADIUS_BINS - 1;
            for (b, w) in engine.rain_weights.iter().enumerate() {
                acc += *w as f64;
                if pick < acc {
                    bin = b;
                    break;
                }
            }
            if bubble_amp(rain_radius_mm(bin), rng.unit()) > RAIN_DROP_AMP_MAX {
                capped += 1;
            }
        }
        let fraction = capped as f64 / n as f64;
        eprintln!(
            "rain population: {fraction:.3} of the bubbles reach the {RAIN_DROP_AMP_MAX} ceiling"
        );
        assert!(
            fraction < 0.10,
            "the amplitude ceiling binds for {fraction:.3} of the bubbles"
        );
    }

    #[test]
    fn rain_drizzle_layer_is_audible_and_stays_under_the_bed() {
        let fs = 44_100.0;
        let warmup = (2.0 * fs) as u64;
        let frames = (20.0 * fs) as u64;
        let mut bubbles = TrackEngine::new(0x5EED_0A11, fs);
        let mut bed = TrackEngine::new(0x5EED_0A12, fs);
        let mut bubble_energy = 0.0_f64;
        let mut bed_energy = 0.0_f64;
        for frame in 0..frames {
            let (dl, dr) = bubbles.rain_bubbles(frame);
            let (bl, br) = bed.rain_bed(frame as f64 / fs);
            if frame < warmup {
                continue;
            }
            bubble_energy += (dl as f64).powi(2) + (dr as f64).powi(2);
            bed_energy += (bl as f64).powi(2) + (br as f64).powi(2);
        }
        let counted = 2.0 * (frames - warmup) as f64;
        let bubble_rms = (bubble_energy / counted).sqrt();
        let bed_rms = (bed_energy / counted).sqrt();
        eprintln!(
            "rain layers: drizzle rms={bubble_rms:.4} ({:.1} dBFS), bed rms={bed_rms:.4} ({:.1} dBFS)",
            20.0 * bubble_rms.log10(),
            20.0 * bed_rms.log10()
        );
        assert!(
            bubble_rms > 0.01,
            "the drizzle layer is inaudible: rms={bubble_rms:.4}"
        );
        assert!(
            bubble_rms < bed_rms,
            "the drizzle layer swamps the bed: {bubble_rms:.4} vs {bed_rms:.4}"
        );
    }

    #[test]
    fn six_tracks_synthesise_faster_than_realtime() {
        use std::time::Instant;
        let all = SoundscapeMix {
            rain: 1.0,
            fireplace: 1.0,
            breeze: 1.0,
            cosmos: 1.0,
            train: 1.0,
            piano: 1.0,
            recipe: None,
        };
        let mut without_rain = all.clone();
        without_rain.rain = 0.0;
        let rain_only = SoundscapeMix {
            rain: 1.0,
            fireplace: 0.0,
            breeze: 0.0,
            cosmos: 0.0,
            train: 0.0,
            piano: 0.0,
            recipe: None,
        };
        for (name, mix) in [
            ("six tracks", &all),
            ("five tracks without rain", &without_rain),
            ("rain alone", &rain_only),
        ] {
            let seconds = 20.0_f64;
            let (mut src, _handle) = SoundscapeSource::with_mix_handle(mix);
            // One second of warm-up, then time the synthesis of `seconds` of audio.
            for _ in 0..44_100 * 2 {
                let _ = src.next().unwrap();
            }
            let frames = (seconds * 44_100.0) as usize;
            let start = Instant::now();
            for _ in 0..frames * 2 {
                let _ = src.next().unwrap();
            }
            let elapsed = start.elapsed().as_secs_f64();
            let factor = seconds / elapsed;
            eprintln!(
                "soundscape CPU: {name} synthesises {seconds:.0}s in {elapsed:.3}s = {factor:.1}x realtime ({:.1}% of one core)",
                100.0 / factor
            );
            if name == "six tracks" {
                assert!(
                    factor > 1.0,
                    "six tracks cannot keep up with realtime: {factor:.2}x"
                );
            }
        }

        // The two rain layers on their own, so the cost of the bubble population can be
        // read off directly (engine level, no mixer, no ducking envelope).
        let frames = 44_100 * 20;
        let mut bubbles = TrackEngine::new(0x5EED_0A11, 44_100.0);
        let mut bed = TrackEngine::new(0x5EED_0A12, 44_100.0);
        for frame in 0..44_100 {
            let _ = bubbles.rain_bubbles(frame as u64);
            let _ = bed.rain_bed(frame as f64 / 44_100.0);
        }
        let start = Instant::now();
        for frame in 0..frames {
            let _ = bubbles.rain_bubbles(frame as u64);
        }
        let bubble_seconds = start.elapsed().as_secs_f64();
        let start = Instant::now();
        for frame in 0..frames {
            let _ = bed.rain_bed(frame as f64 / 44_100.0);
        }
        let bed_seconds = start.elapsed().as_secs_f64();
        eprintln!(
            "soundscape CPU: rain bubble population alone = {:.2}% of one core ({:.1}x realtime), rain bed alone = {:.2}% ({:.1}x realtime)",
            100.0 * bubble_seconds / 20.0,
            20.0 / bubble_seconds,
            100.0 * bed_seconds / 20.0,
            20.0 / bed_seconds
        );
    }

    #[test]
    fn bubble_t60_falls_monotonically_with_frequency() {
        let mut previous = f64::MAX;
        for step in 0..200 {
            let freq = 100.0 * 1.03_f64.powi(step);
            let t60 = bubble_t60(freq);
            assert!(
                t60 < previous,
                "T60 must fall with frequency: {freq:.1} Hz -> {t60:.5}s"
            );
            previous = t60;
        }
        // Reference points quoted from van den Doel (2005).
        let low = bubble_t60(400.0);
        let high = bubble_t60(1_500.0);
        assert!((low - 0.22).abs() < 0.05, "400 Hz T60={low}");
        assert!((high - 0.047).abs() < 0.005, "1500 Hz T60={high}");
        // A rain drop at 1920 Hz must ring far shorter than one at 740 Hz.
        assert!(bubble_t60(1_920.0) < 0.5 * bubble_t60(740.0));
    }

    #[test]
    fn struck_mode_reaches_its_designed_t60() {
        let fs = 44_100.0;
        for (freq, t60) in [(400.0_f32, 0.22_f32), (1_500.0, 0.047), (1_000.0, 0.5)] {
            let mut mode = Mode::new(freq, t60, 1.0, fs);
            // Unit impulse: the ring must be 60 dB down after `t60` seconds. The tail is
            // measured as the peak of one period so the phase of a single sample cannot
            // fake a faster decay.
            let frames = (t60 as f64 * fs) as usize;
            let period = (fs / freq as f64).ceil() as usize;
            let mut peak = 0.0_f64;
            for k in 0..frames {
                let y = mode.tick(if k == 0 { 1.0 } else { 0.0 }, 0.0);
                peak = peak.max(y.abs());
            }
            let mut tail = 0.0_f64;
            for _ in 0..period {
                tail = tail.max(mode.tick(0.0, 0.0).abs());
            }
            let measured_db = 20.0 * (tail / peak).log10();
            assert!(
                (measured_db + 60.0).abs() < 1.5,
                "{freq} Hz: {measured_db:.2} dB after {t60}s"
            );
        }
    }

    #[test]
    fn chime_strike_uses_five_modes_with_the_measured_gain_ratios() {
        let fs = 44_100.0;
        let mut rng = Rng::new(0x1234_5678_9ABC_DEF1);
        let spec = chime_strike(0, fs, &mut rng);
        assert_eq!(spec.mode_count, 5);
        assert_eq!(spec.modes.len(), MAX_MODES);
        // Third mode carries the energy (Lukkari & Välimäki measured 1.0000 vs 0.0787).
        let gains: Vec<f32> = spec.modes.iter().map(|m| m.2).collect();
        assert_eq!(gains, CHIME_MODE_GAINS.to_vec());
        assert!(gains[2] > 5.0 * gains[0]);
        // Inharmonic: the measured tube ratios, not a harmonic series (2.6852 is not 2).
        for k in 1..5 {
            let ratio = spec.modes[k].0 / spec.modes[k - 1].0;
            let expected = CHIME_MODE_RATIOS[k] / CHIME_MODE_RATIOS[k - 1];
            assert!(
                (ratio - expected).abs() < 1e-3,
                "mode {k} ratio {ratio} vs measured {expected}"
            );
            // More stretched than a harmonic series would be (2, 1.5, 1.33, 1.25).
            let harmonic = (k + 1) as f32 / k as f32;
            assert!(ratio > harmonic, "mode {k} ratio {ratio} is not inharmonic");
        }
        // Higher modes decay faster.
        for k in 1..5 {
            assert!(spec.modes[k].1 < spec.modes[k - 1].1);
        }
        // Micro-collisions stay inside the ~15 ms window quoted by FoleyAutomatic.
        let last = spec.taps[spec.tap_count - 1].0 as f64 / fs;
        assert!(last < 0.015, "last re-collision at {last}s");
    }

    #[test]
    fn strike_hardness_is_a_contact_time_not_a_volume() {
        let fs = 44_100.0;
        // Same mode, same amplitude, soft vs hard contact: the high mode must lose
        // energy when the contact pulse gets longer than its period.
        let soft = StrikeSpec::single_contact(&[(1_200.0, 1.0, 1.0)], 1.0, 0.5, 0.0032, fs);
        let hard = StrikeSpec::single_contact(&[(1_200.0, 1.0, 1.0)], 1.0, 0.5, 0.0002, fs);
        let peak_of = |spec: &StrikeSpec| {
            let mut voice = ModalVoice::new(fs);
            voice.strike(*spec);
            let mut peak = 0.0_f32;
            for _ in 0..4_410 {
                let (l, _) = voice.tick();
                peak = peak.max(l.abs());
            }
            peak
        };
        let soft_peak = peak_of(&soft);
        let hard_peak = peak_of(&hard);
        assert!(
            soft_peak < 0.5 * hard_peak,
            "soft contact should excite a 1.2 kHz mode less: soft={soft_peak}, hard={hard_peak}"
        );
    }

    #[test]
    fn pink_noise_has_equal_power_per_octave_at_every_sampling_rate() {
        for fs in [22_050.0_f64, 44_100.0, 48_000.0, 96_000.0] {
            let mut filter = PinkFilter::new(fs, 0x5EED_0001);
            let samples: Vec<f32> = (0..(16_384 * 12)).map(|_| filter.process()).collect();
            // Measured from 63 Hz up: below that the band is only a couple of FFT bins
            // wide, so the estimate is noise rather than filter error (the deterministic
            // check below covers the low end).
            let centers: Vec<f64> = [
                63.0, 125.0, 250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0,
            ]
            .iter()
            .copied()
            .filter(|&f| f < 0.4 * fs)
            .collect();
            let power = octave_band_power(&samples, fs, &centers);
            let xs: Vec<f64> = centers.iter().map(|f| f.log2()).collect();
            let ys: Vec<f64> = power.iter().map(|p| 10.0 * p.log10()).collect();
            let n = xs.len() as f64;
            let mean_x = xs.iter().sum::<f64>() / n;
            let mean_y = ys.iter().sum::<f64>() / n;
            let slope = xs
                .iter()
                .zip(&ys)
                .map(|(x, y)| (x - mean_x) * (y - mean_y))
                .sum::<f64>()
                / xs.iter().map(|x| (x - mean_x) * (x - mean_x)).sum::<f64>();
            // Pink noise carries the same power in every octave: a flat octave-band
            // spectrum, i.e. a -3 dB/octave power spectral density.
            assert!(
                slope.abs() < 0.4,
                "fs={fs}: octave-band slope {slope:.3} dB/octave (0 = pink)"
            );
            for (band, (&x, &y)) in xs.iter().zip(&ys).enumerate() {
                let residual = y - (mean_y + slope * (x - mean_x));
                assert!(
                    residual.abs() < 1.5,
                    "fs={fs}: band {band} ({:.0} Hz) off by {residual:.2} dB",
                    centers[band]
                );
            }
            // The fitted design itself, checked without any statistical noise: the summed
            // branch power response must stay within 0.5 dB of 1/f over the fitted band
            // (20 Hz – 20 kHz). Above that the fit does not constrain the response.
            for step in 0..64 {
                let freq = 20.0 * 2f64.powf(step as f64 / 4.0);
                if freq > PINK_PROBE_MAX_HZ.min(0.45 * fs) {
                    break;
                }
                let mut total = 0.0_f64;
                for i in 0..filter.active {
                    let w = std::f64::consts::TAU * freq / fs;
                    let (sin, cos) = w.sin_cos();
                    let re = 1.0 - filter.poles[i] * cos;
                    let im = filter.poles[i] * sin;
                    total += filter.in_gains[i] * filter.in_gains[i] / (re * re + im * im);
                }
                let deviation = 10.0 * (total * freq).log10();
                assert!(
                    deviation.abs() < 0.5,
                    "fs={fs}: design is {deviation:+.2} dB off 1/f at {freq:.0} Hz"
                );
            }
            // Level stays put across rates (this is what keeps bed loudness stable).
            let rms = (samples
                .iter()
                .map(|s| (*s as f64) * (*s as f64))
                .sum::<f64>()
                / samples.len() as f64)
                .sqrt();
            assert!(
                (rms - PINK_TARGET_RMS).abs() < 0.02,
                "fs={fs}: pink rms {rms:.4}"
            );
        }
    }

    #[test]
    fn soundscape_source_honours_an_explicit_device_sample_rate() {
        let mix = SoundscapeMix {
            rain: 1.0,
            fireplace: 0.0,
            breeze: 0.0,
            cosmos: 0.0,
            train: 0.0,
            piano: 0.0,
            recipe: None,
        };
        let (mut src, _handle) =
            SoundscapeSource::with_mix_handle_and_signals_at_rate(&mix, None, 48_000);
        assert_eq!(src.sample_rate(), 48_000);
        let mut max_abs = 0.0_f32;
        for _ in 0..96_000 {
            let s = src.next().unwrap();
            assert!(s.is_finite());
            max_abs = max_abs.max(s.abs());
        }
        assert!(max_abs <= 0.88 && max_abs > 0.05, "max_abs={max_abs}");
    }
}
