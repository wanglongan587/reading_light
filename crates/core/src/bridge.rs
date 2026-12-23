use crate::model::{RadioVisualParams, RadioVisualSlot};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const BRIDGE_PROTOCOL_VERSION: u32 = 1;
pub const RADIO_TELEMETRY_LEN: usize = 35;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RadioTelemetryIndex {
    pub rms: usize,
    pub bass: usize,
    pub mid: usize,
    pub treble: usize,
    pub onset: usize,
    pub voice: usize,
    pub piano_pulse: usize,
    pub crackle_pulse: usize,
    pub bands_start: usize,
    pub bands_count: usize,
    pub breath_factor: usize,
    pub dim_factor: usize,
    pub playing_bit: usize,
}

pub const RADIO_TELEMETRY_INDEX: RadioTelemetryIndex = RadioTelemetryIndex {
    rms: 0,
    bass: 1,
    mid: 2,
    treble: 3,
    onset: 4,
    voice: 5,
    piano_pulse: 6,
    crackle_pulse: 7,
    bands_start: 8,
    bands_count: 24,
    breath_factor: 32,
    dim_factor: 33,
    playing_bit: 34,
};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum ReaderMode {
    #[default]
    Scrolled,
    Paginated,
}

impl ReaderMode {
    pub fn from_state_str(value: &str) -> Self {
        if value == "paginated" {
            Self::Paginated
        } else {
            Self::Scrolled
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum EdgePosition {
    Top,
    Bottom,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
pub struct BridgeTheme {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub id: Option<String>,
    pub paper: String,
    pub text: String,
    pub accent: String,
    pub font: String,
    pub font_size: f32,
    pub line_height: f32,
    pub width: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub font_url: Option<String>,
    pub reduced_motion: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub warm_filter: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub locale: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub focus_mode: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub book_title: Option<String>,
    // Book typography: 2em first-line indent, justified prose, no paragraph gap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub book_style: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
pub struct BridgeHighlight {
    pub id: String,
    pub cfi: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(deny_unknown_fields)]
pub struct TocEntry {
    pub label: String,
    pub href: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(deny_unknown_fields)]
pub struct SearchHit {
    pub cfi: String,
    pub excerpt: String,
    pub chapter: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BridgeCommand {
    Open {
        url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        cfi: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        highlights: Option<Vec<BridgeHighlight>>,
        theme: BridgeTheme,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        mode: Option<ReaderMode>,
    },
    Configure {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        theme: Option<BridgeTheme>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        mode: Option<ReaderMode>,
    },
    Locate {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        cfi: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        href: Option<String>,
        // Text to pulse at the destination (search hit, bookmark excerpt, …).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        pulse: Option<String>,
    },
    Prev {},
    Next {},
    Restore {},
    Search {
        query: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        #[ts(type = "number")]
        search_id: Option<u64>,
    },
    Highlight {
        highlight: BridgeHighlight,
    },
    Unhighlight {
        cfi: String,
    },
    TtsHighlight {
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        chapter: Option<String>,
        // Optional "正在读" bar payload. Absent fields keep the pre-v1.1 behaviour: highlight only.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        #[ts(type = "number")]
        index: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        #[ts(type = "number")]
        total: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        state: Option<TtsPlayState>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        rate: Option<f32>,
        /// Gentle, non-blocking hint (skipped sentence, synthesis slower than playback, …).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        hint: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        #[ts(type = "number")]
        sleep_remaining_secs: Option<u32>,
    },
    TtsClear {},
}

/// Playback state carried by `TtsHighlight.state`; drives the "正在读" bar icon only.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum TtsPlayState {
    Playing,
    Paused,
    Loading,
}

/// Control actions sent by the in-page "正在读" bar. Optional event variant: a host that does not
/// know `tts_control` rejects it in `parse_event` and drops it without side effects.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum TtsControlAction {
    PlayPause,
    Prev,
    Next,
    RateUp,
    RateDown,
    Close,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
pub struct BridgeCommandEnvelope {
    pub version: u32,
    pub session: String,
    #[ts(type = "number")]
    pub request_id: u64,
    #[serde(flatten)]
    pub command: BridgeCommand,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum ZenAction {
    ExitFocus,
    Toc,
    Typography,
    Prev,
    Next,
    Search,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BridgeEvent {
    Ready {},
    Opened {},
    Selection {
        #[serde(default)]
        text: String,
        #[serde(default)]
        cfi: String,
    },
    Echo {
        #[serde(default)]
        text: String,
        #[serde(default)]
        cfi: String,
    },
    Footnote {
        #[serde(default)]
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        cfi: Option<String>,
    },
    Highlight {
        #[serde(default)]
        text: String,
        #[serde(default)]
        cfi: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        color: Option<String>,
        #[serde(default)]
        open_note: bool,
    },
    Copy {
        #[serde(default)]
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        cfi: Option<String>,
    },
    Edge {
        text: EdgePosition,
    },
    Palette {},
    Location {
        #[serde(default)]
        cfi: String,
        #[serde(default)]
        chapter: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        progress: Option<f32>,
    },
    Toc {
        #[serde(default)]
        entries: Vec<TocEntry>,
    },
    Search {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        text: Option<String>,
        #[serde(default)]
        results: Vec<SearchHit>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        #[ts(type = "number")]
        search_id: Option<u64>,
        #[serde(default)]
        cancelled: bool,
    },
    Error {
        #[serde(default)]
        text: String,
    },
    ZenAction {
        action: ZenAction,
    },
    Escape {},
    TtsControl {
        action: TtsControlAction,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
pub struct BridgeEventEnvelope {
    pub version: u32,
    pub session: String,
    #[ts(type = "number")]
    pub request_id: u64,
    #[serde(flatten)]
    pub event: BridgeEvent,
}

pub type ReaderEvent = BridgeEventEnvelope;

pub fn sanitize_radio_font_family(raw: &str, _has_font_url: bool) -> String {
    const BANNED: &[&str] = &[
        "serif",
        "inter",
        "simsun",
        "times new roman",
        "georgia",
        "garamond",
        "palatino",
    ];
    let kept: Vec<&str> = raw
        .split(',')
        .map(str::trim)
        .filter(|face| {
            if face.is_empty() {
                return false;
            }
            let unquoted = face.trim_matches(|c| c == '"' || c == '\'').trim();
            !unquoted.is_empty()
                && !BANNED
                    .iter()
                    .any(|banned| unquoted.eq_ignore_ascii_case(banned))
        })
        .collect();
    if kept.is_empty() {
        "\"LXGW WenKai\", \"Source Han Serif SC\", \"Noto Serif SC\", \"Songti SC\", \"PingFang SC\", \"Microsoft YaHei\", sans-serif".into()
    } else {
        kept.join(", ")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(deny_unknown_fields)]
pub struct RadioStationSummary {
    pub id: String,
    pub frequency_mhz: f32,
    pub name: String,
    pub subtitle: String,
    pub mood_line: String,
    pub kind: String,
    pub badge_label: String,
    pub scene_url: String,
    pub suggested_lamp: String,
    pub default_scene: String,
    pub is_favorite: bool,
    pub is_custom: bool,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(deny_unknown_fields)]
pub struct RadioBridgeState {
    pub locale: String,
    pub reduced_motion: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub font_url: Option<String>,
    pub font_family: String,
    pub playing: bool,
    pub paused: bool,
    pub tuning: bool,
    pub connecting: bool,
    pub fallback_offline: bool,
    pub host_speaking: bool,
    pub station_id: String,
    pub station_name: String,
    pub frequency_mhz: f32,
    pub now_playing_title: String,
    pub current_line: String,
    pub source_hint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub stream_meta: Option<String>,
    pub lamp_color: String,
    pub lamp_mode: String,
    pub volume: f32,
    /// Optional: `None` when the host does not know about mute (old host), `Some(true)` while the
    /// stage is muted. `volume` keeps the remembered level in both cases.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub muted: Option<bool>,
    pub pure_glow: bool,
    pub sidebar_hidden: bool,
    pub can_back_to_reader: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sleep_remaining_secs: Option<u32>,
    pub dim_factor: f32,
    pub visual: RadioVisualParams,
    pub visual_slots: Vec<RadioVisualSlot>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub custom_bg_url: Option<String>,
    pub custom_bg_is_video: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[allow(clippy::large_enum_variant)]
pub enum RadioBridgeCommand {
    SyncStations {
        stations: Vec<RadioStationSummary>,
    },
    SyncState {
        #[ts(type = "number")]
        state_rev: u64,
        state: RadioBridgeState,
    },
    SetActive {
        active: bool,
    },
    Toast {
        message: String,
        is_error: bool,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
pub struct RadioBridgeCommandEnvelope {
    pub version: u32,
    pub session: String,
    #[ts(type = "number")]
    pub request_id: u64,
    #[serde(flatten)]
    pub command: RadioBridgeCommand,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "snake_case")]
pub enum RadioUiAction {
    Ready,
    TogglePlay,
    PrevStation,
    NextStation,
    NextSegment,
    CycleSleepTimer,
    // Adds `minutes` on top of whatever is left; never switches the timer off.
    ExtendSleepTimer { minutes: u32 },
    TogglePureGlow,
    ToggleSidebar,
    SaveLineToJournal,
    OpenExploreDrawer,
    BackToShelf,
    BackToReader,
    OpenPalette,
    Escape,
    PickCustomBackdrop,
    ClearCustomBackdrop,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum RadioBridgeEvent {
    Action {
        action: RadioUiAction,
    },
    TuneStation {
        station_id: String,
    },
    TuneMhz {
        mhz: f32,
    },
    ToggleFavorite {
        station_id: String,
    },
    SetVolume {
        volume: f32,
    },
    /// Optional variant (DESIGN §7.1): never sent by an old page, and an old host drops the whole
    /// event because `parse_radio_event` rejects the unknown `kind`. `set_volume` cannot express
    /// silence because the host clamps volume to 0.05..=1.0.
    SetMuted {
        muted: bool,
    },
    SetLamp {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        color: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        mode: Option<String>,
    },
    UpdateVisual {
        params: RadioVisualParams,
    },
    SaveVisualSlot {
        index: u8,
        name: String,
    },
    ApplyVisualSlot {
        index: u8,
    },
    BackdropError {
        reason: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
pub struct RadioBridgeEventEnvelope {
    pub version: u32,
    pub session: String,
    #[ts(type = "number")]
    pub request_id: u64,
    #[serde(flatten)]
    pub event: RadioBridgeEvent,
}

pub fn render_typescript_bindings() -> String {
    let cfg = ts_rs::Config::new().with_large_int("number");
    let declarations = [
        ReaderMode::decl(&cfg),
        EdgePosition::decl(&cfg),
        ZenAction::decl(&cfg),
        TtsPlayState::decl(&cfg),
        TtsControlAction::decl(&cfg),
        BridgeTheme::decl(&cfg),
        BridgeHighlight::decl(&cfg),
        TocEntry::decl(&cfg),
        SearchHit::decl(&cfg),
        BridgeCommand::decl(&cfg),
        BridgeCommandEnvelope::decl(&cfg),
        BridgeEvent::decl(&cfg),
        BridgeEventEnvelope::decl(&cfg),
        RadioVisualParams::decl(&cfg),
        RadioVisualSlot::decl(&cfg),
        RadioStationSummary::decl(&cfg),
        RadioBridgeState::decl(&cfg),
        RadioBridgeCommand::decl(&cfg),
        RadioBridgeCommandEnvelope::decl(&cfg),
        RadioUiAction::decl(&cfg),
        RadioBridgeEvent::decl(&cfg),
        RadioBridgeEventEnvelope::decl(&cfg),
    ];
    let mut out =
        String::from("// GENERATED FILE — DO NOT EDIT\n// Source: crates/core/src/bridge.rs\n\n");
    for decl in declarations {
        out.push_str("export ");
        out.push_str(decl.trim());
        out.push_str("\n\n");
    }
    out.push_str(&format!(
        "export const RADIO_TELEMETRY_LEN = {} as const;\n\n",
        RADIO_TELEMETRY_LEN
    ));
    out.push_str(&format!(
        "export const RADIO_TELEMETRY_INDEX = {{ rms: {}, bass: {}, mid: {}, treble: {}, onset: {}, voice: {}, piano_pulse: {}, crackle_pulse: {}, bands_start: {}, bands_count: {}, breath_factor: {}, dim_factor: {}, playing_bit: {} }} as const;\n\n",
        RADIO_TELEMETRY_INDEX.rms,
        RADIO_TELEMETRY_INDEX.bass,
        RADIO_TELEMETRY_INDEX.mid,
        RADIO_TELEMETRY_INDEX.treble,
        RADIO_TELEMETRY_INDEX.onset,
        RADIO_TELEMETRY_INDEX.voice,
        RADIO_TELEMETRY_INDEX.piano_pulse,
        RADIO_TELEMETRY_INDEX.crackle_pulse,
        RADIO_TELEMETRY_INDEX.bands_start,
        RADIO_TELEMETRY_INDEX.bands_count,
        RADIO_TELEMETRY_INDEX.breath_factor,
        RADIO_TELEMETRY_INDEX.dim_factor,
        RADIO_TELEMETRY_INDEX.playing_bit,
    ));
    let normalized = out.replace("\r\n", "\n");
    format!("{}\n", normalized.trim_end())
}

fn validate_optional_cfi(cfi: Option<&str>) -> Result<()> {
    if let Some(cfi) = cfi {
        ensure!(cfi.len() <= 4096, "内容过长");
        ensure!(
            cfi.is_empty() || crate::model::valid_cfi(cfi),
            "无效阅读位置"
        );
    }
    Ok(())
}

pub fn parse_event(input: &str, session: &str) -> Result<BridgeEventEnvelope> {
    ensure!(input.len() <= 128 * 1024, "消息过长");
    let mut map: serde_json::Map<String, serde_json::Value> = serde_json::from_str(input)?;
    let version_val = map
        .remove("version")
        .ok_or_else(|| anyhow::anyhow!("缺少协议版本"))?;
    let session_val = map
        .remove("session")
        .ok_or_else(|| anyhow::anyhow!("缺少会话标识"))?;
    let request_id_val = map
        .remove("request_id")
        .ok_or_else(|| anyhow::anyhow!("缺少请求编号"))?;
    let version: u32 = serde_json::from_value(version_val)?;
    let event_session: String = serde_json::from_value(session_val)?;
    let request_id: u64 = serde_json::from_value(request_id_val)?;
    ensure!(
        version == BRIDGE_PROTOCOL_VERSION && event_session == session,
        "过期的阅读会话"
    );

    let kind = map
        .get("kind")
        .and_then(|value| value.as_str())
        .ok_or_else(|| anyhow::anyhow!("未知消息类型"))?;
    let allowed_keys: &[&str] = match kind {
        "ready" | "opened" | "palette" | "escape" => &["kind"],
        "selection" | "echo" | "footnote" | "copy" => &["kind", "text", "cfi"],
        "highlight" => &["kind", "text", "cfi", "color", "open_note"],
        "edge" | "error" => &["kind", "text"],
        "zen_action" => &["kind", "action"],
        "location" => &["kind", "cfi", "chapter", "progress"],
        "toc" => &["kind", "entries"],
        "search" => &["kind", "text", "results", "search_id", "cancelled"],
        "tts_control" => &["kind", "action"],
        _ => anyhow::bail!("未知消息类型"),
    };
    for key in map.keys() {
        ensure!(allowed_keys.contains(&key.as_str()), "未知消息字段：{key}");
    }

    let event: BridgeEvent = serde_json::from_value(serde_json::Value::Object(map))?;
    match &event {
        BridgeEvent::Ready {}
        | BridgeEvent::Opened {}
        | BridgeEvent::Edge { .. }
        | BridgeEvent::Palette {}
        | BridgeEvent::Escape {} => {}
        BridgeEvent::Selection { text, cfi } | BridgeEvent::Echo { text, cfi } => {
            ensure!(text.len() <= 16_384, "内容过长");
            validate_optional_cfi(Some(cfi.as_str()))?;
        }
        BridgeEvent::Footnote { text, cfi } | BridgeEvent::Copy { text, cfi } => {
            ensure!(text.len() <= 16_384, "内容过长");
            validate_optional_cfi(cfi.as_deref())?;
        }
        BridgeEvent::Highlight {
            text,
            cfi,
            color,
            open_note: _,
        } => {
            ensure!(text.len() <= 16_384, "内容过长");
            validate_optional_cfi(Some(cfi.as_str()))?;
            ensure!(
                color
                    .as_deref()
                    .is_none_or(|c| c.is_empty() || crate::model::valid_highlight_color(c)),
                "无效划线颜色"
            );
        }
        BridgeEvent::Location {
            cfi,
            chapter,
            progress,
        } => {
            validate_optional_cfi(Some(cfi.as_str()))?;
            ensure!(
                progress.is_none_or(|value| (0.0..=1.0).contains(&value)),
                "无效阅读进度"
            );
            ensure!(chapter.len() <= 300, "章节名称过长");
        }
        BridgeEvent::Toc { entries } => {
            ensure!(entries.len() <= 2000, "目录过长");
            for item in entries {
                ensure!(
                    item.label.len() <= 1024
                        && item.href.len() <= 2048
                        && !item.href.contains(':')
                        && !item.href.starts_with('/'),
                    "无效目录链接"
                );
            }
        }
        BridgeEvent::Search {
            text,
            results,
            search_id: _,
            cancelled: _,
        } => {
            ensure!(
                text.as_deref().is_none_or(|value| value.len() <= 16_384),
                "内容过长"
            );
            ensure!(results.len() <= 100, "搜索结果过多");
            for hit in results {
                ensure!(
                    crate::model::valid_cfi(&hit.cfi)
                        && hit.excerpt.len() <= 1024
                        && hit.chapter.len() <= 300,
                    "无效搜索结果"
                );
            }
        }
        BridgeEvent::Error { text } => {
            ensure!(text.len() <= 16_384, "内容过长");
        }
        BridgeEvent::ZenAction { .. } => {}
        BridgeEvent::TtsControl { .. } => {}
    }

    Ok(BridgeEventEnvelope {
        version,
        session: event_session,
        request_id,
        event,
    })
}

pub fn parse_radio_event(input: &str, session: &str) -> Result<RadioBridgeEventEnvelope> {
    ensure!(input.len() <= 32 * 1024, "消息过长");
    let mut map: serde_json::Map<String, serde_json::Value> = serde_json::from_str(input)?;
    let version_val = map
        .remove("version")
        .ok_or_else(|| anyhow::anyhow!("缺少协议版本"))?;
    let session_val = map
        .remove("session")
        .ok_or_else(|| anyhow::anyhow!("缺少会话标识"))?;
    let request_id_val = map
        .remove("request_id")
        .ok_or_else(|| anyhow::anyhow!("缺少请求编号"))?;
    let version: u32 = serde_json::from_value(version_val)?;
    let event_session: String = serde_json::from_value(session_val)?;
    let request_id: u64 = serde_json::from_value(request_id_val)?;
    ensure!(
        version == BRIDGE_PROTOCOL_VERSION && event_session == session,
        "过期的电台会话"
    );

    let kind = map
        .get("kind")
        .and_then(|value| value.as_str())
        .ok_or_else(|| anyhow::anyhow!("未知电台消息类型"))?;
    let allowed_keys: &[&str] = match kind {
        "action" => &["kind", "action"],
        "tune_station" | "toggle_favorite" => &["kind", "station_id"],
        "tune_mhz" => &["kind", "mhz"],
        "set_volume" => &["kind", "volume"],
        "set_muted" => &["kind", "muted"],
        "set_lamp" => &["kind", "color", "mode"],
        "update_visual" => &["kind", "params"],
        "save_visual_slot" => &["kind", "index", "name"],
        "apply_visual_slot" => &["kind", "index"],
        "backdrop_error" => &["kind", "reason"],
        _ => anyhow::bail!("未知电台消息类型"),
    };
    for key in map.keys() {
        ensure!(
            allowed_keys.contains(&key.as_str()),
            "未知电台消息字段：{key}"
        );
    }

    if kind == "update_visual" {
        const ALLOWED_PARAMS_KEYS: &[&str] = &[
            "scene",
            "backdrop_mode",
            "mood_preset",
            "intensity",
            "mist",
            "refraction",
            "reactivity",
            "camera_motion",
            "glass_opacity",
        ];
        let params_obj = map
            .get("params")
            .and_then(|value| value.as_object())
            .ok_or_else(|| anyhow::anyhow!("视觉参数格式无效"))?;
        for key in params_obj.keys() {
            ensure!(
                ALLOWED_PARAMS_KEYS.contains(&key.as_str()),
                "未知视觉参数字段：{key}"
            );
        }
    }

    let event: RadioBridgeEvent = serde_json::from_value(serde_json::Value::Object(map))?;
    match &event {
        RadioBridgeEvent::Action { .. } => {}
        RadioBridgeEvent::TuneStation { station_id }
        | RadioBridgeEvent::ToggleFavorite { station_id } => {
            ensure!(
                !station_id.trim().is_empty()
                    && station_id.len() <= 120
                    && !station_id.chars().any(char::is_control),
                "无效电台标识"
            );
        }
        RadioBridgeEvent::TuneMhz { mhz } => {
            ensure!(
                mhz.is_finite() && (88.0..=108.0).contains(mhz),
                "无效调频频率"
            );
        }
        RadioBridgeEvent::SetVolume { volume } => {
            ensure!(
                volume.is_finite() && (0.05..=1.0).contains(volume),
                "无效音量"
            );
        }
        RadioBridgeEvent::SetMuted { .. } => {}
        RadioBridgeEvent::SetLamp { color, mode } => {
            ensure!(
                color
                    .as_deref()
                    .is_none_or(crate::model::valid_radio_lamp_color),
                "无效灯色"
            );
            ensure!(
                mode.as_deref()
                    .is_none_or(crate::model::valid_radio_lamp_mode),
                "无效灯效模式"
            );
        }
        RadioBridgeEvent::UpdateVisual { params } => {
            ensure!(params.is_valid(), "无效视觉舞台参数");
        }
        RadioBridgeEvent::SaveVisualSlot { index, name } => {
            ensure!(*index < 3, "无效视觉槽位");
            ensure!(
                !name.trim().is_empty()
                    && name.chars().count() <= 40
                    && !name.chars().any(char::is_control),
                "无效视觉槽位名称"
            );
        }
        RadioBridgeEvent::ApplyVisualSlot { index } => {
            ensure!(*index < 3, "无效视觉槽位");
        }
        RadioBridgeEvent::BackdropError { reason } => {
            ensure!(reason.len() <= 512, "错误信息过长");
        }
    }

    Ok(RadioBridgeEventEnvelope {
        version,
        session: event_session,
        request_id,
        event,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_theme() -> BridgeTheme {
        BridgeTheme {
            id: Some("forest".into()),
            paper: "#FAF6EA".into(),
            text: "#353E35".into(),
            accent: "#536A49".into(),
            font: "serif".into(),
            font_size: 20.0,
            line_height: 1.9,
            width: 720,
            font_url: Some("http://127.0.0.1:4178/theme/forest/font.woff2".into()),
            reduced_motion: true,
            warm_filter: Some(false),
            locale: Some("zh-CN".into()),
            focus_mode: Some(false),
            book_title: Some("在林间，慢慢来".into()),
            book_style: Some(false),
        }
    }

    fn sample_highlight() -> BridgeHighlight {
        BridgeHighlight {
            id: "hl-1".into(),
            cfi: "epubcfi(/6/2!/4/2,/1:0,/1:4)".into(),
            text: Some("微光".into()),
            color: Some("amber".into()),
        }
    }

    #[test]
    fn stale_and_privileged_messages_are_rejected() {
        assert!(
            parse_event(
                r#"{"version":1,"session":"old","request_id":1,"kind":"ready"}"#,
                "new"
            )
            .is_err()
        );
        assert!(
            parse_event(
                r#"{"version":2,"session":"s","request_id":1,"kind":"ready"}"#,
                "s"
            )
            .is_err()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":1,"kind":"delete_file"}"#,
                "s"
            )
            .is_err()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":1,"kind":"location","cfi":"file:///etc/passwd"}"#,
                "s"
            )
            .is_err()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":1,"kind":"location","cfi":"epubcfi(/6/2)","progress":1.2}"#,
                "s"
            )
            .is_err()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":1,"kind":"location","cfi":"epubcfi(/6/2)","progress":-0.1}"#,
                "s"
            )
            .is_err()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":1,"kind":"search","results":[{"cfi":"epubcfi(/6/2!/4/2)","excerpt":"文字","chapter":"第一章"}]}"#,
                "s"
            )
            .is_ok()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":1,"kind":"ready"}"#,
                "s"
            )
            .is_ok()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":2,"kind":"highlight","text":"句子","cfi":"epubcfi(/6/2!/4/2)","color":"amber","open_note":true}"#,
                "s"
            )
            .is_ok()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":3,"kind":"highlight","text":"句子","cfi":"epubcfi(/6/2!/4/2)","color":"bad"}"#,
                "s"
            )
            .is_err()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":4,"kind":"copy","text":"摘录"}"#,
                "s"
            )
            .is_ok()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":5,"kind":"edge","text":"top"}"#,
                "s"
            )
            .is_ok()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":6,"kind":"edge","text":"evil"}"#,
                "s"
            )
            .is_err()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":7,"kind":"palette"}"#,
                "s"
            )
            .is_ok()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":8,"kind":"footnote","text":"豁然开朗","cfi":"epubcfi(/6/2!/4/2,/1:0,/1:4)"}"#,
                "s"
            )
            .is_ok()
        );
    }

    #[test]
    fn unknown_and_cross_variant_fields_and_bounds_are_rejected() {
        // Unknown field on empty variant
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":1,"kind":"ready","extra":true}"#,
                "s"
            )
            .is_err()
        );
        // Cross-variant field (cfi on ready, results on location, entries on error)
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":1,"kind":"ready","cfi":"epubcfi(/6/2)"}"#,
                "s"
            )
            .is_err()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":1,"kind":"location","cfi":"epubcfi(/6/2)","results":[]}"#,
                "s"
            )
            .is_err()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":1,"kind":"error","text":"oops","entries":[]}"#,
                "s"
            )
            .is_err()
        );
        // Unknown field inside nested TocEntry / SearchHit
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":1,"kind":"toc","entries":[{"label":"A","href":"a.xhtml","extra":1}]}"#,
                "s"
            )
            .is_err()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":1,"kind":"search","results":[{"cfi":"epubcfi(/6/2)","excerpt":"x","chapter":"c","extra":1}]}"#,
                "s"
            )
            .is_err()
        );
        // Invalid TOC hrefs (scheme or leading slash)
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":1,"kind":"toc","entries":[{"label":"A","href":"https://evil.example"}]}"#,
                "s"
            )
            .is_err()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":1,"kind":"toc","entries":[{"label":"A","href":"/abs.xhtml"}]}"#,
                "s"
            )
            .is_err()
        );
        // Oversized text & oversized message payload
        let long_text = "a".repeat(16_385);
        assert!(
            parse_event(
                &format!(
                    r#"{{"version":1,"session":"s","request_id":1,"kind":"error","text":"{long_text}"}}"#
                ),
                "s"
            )
            .is_err()
        );
        let huge_payload = " ".repeat(128 * 1024 + 1);
        assert!(parse_event(&huge_payload, "s").is_err());
    }

    #[test]
    fn all_bridge_command_variants_roundtrip() {
        let commands = vec![
            BridgeCommand::Open {
                url: "http://127.0.0.1:4178/book.epub".into(),
                cfi: Some("epubcfi(/6/2!/4/2)".into()),
                highlights: Some(vec![sample_highlight()]),
                theme: sample_theme(),
                mode: Some(ReaderMode::Paginated),
            },
            BridgeCommand::Configure {
                theme: Some(sample_theme()),
                mode: Some(ReaderMode::Scrolled),
            },
            BridgeCommand::Locate {
                cfi: Some("epubcfi(/6/4!/4/2)".into()),
                href: None,
                pulse: None,
            },
            BridgeCommand::Prev {},
            BridgeCommand::Next {},
            BridgeCommand::Restore {},
            BridgeCommand::Search {
                query: "微光".into(),
                search_id: Some(7),
            },
            BridgeCommand::Highlight {
                highlight: sample_highlight(),
            },
            BridgeCommand::Unhighlight {
                cfi: "epubcfi(/6/2!/4/2,/1:0,/1:4)".into(),
            },
            BridgeCommand::TtsHighlight {
                text: "今天有些疲惫。".into(),
                chapter: Some("第一章".into()),
                index: None,
                total: None,
                state: None,
                rate: None,
                hint: None,
                sleep_remaining_secs: None,
            },
            BridgeCommand::TtsClear {},
        ];
        assert_eq!(commands.len(), 11);

        for (idx, command) in commands.into_iter().enumerate() {
            let envelope = BridgeCommandEnvelope {
                version: BRIDGE_PROTOCOL_VERSION,
                session: "sess-1".into(),
                request_id: (idx + 1) as u64,
                command,
            };
            let json_str = serde_json::to_string(&envelope).unwrap();
            let value: serde_json::Value = serde_json::from_str(&json_str).unwrap();
            let obj = value.as_object().unwrap();
            assert_eq!(obj["version"], 1);
            assert_eq!(obj["session"], "sess-1");
            assert_eq!(obj["request_id"], (idx + 1) as u64);
            assert!(obj.contains_key("kind"));

            let decoded: BridgeCommandEnvelope = serde_json::from_str(&json_str).unwrap();
            assert_eq!(decoded, envelope);
        }
    }

    #[test]
    fn all_bridge_event_variants_roundtrip_via_parse_event() {
        let events = vec![
            BridgeEvent::Ready {},
            BridgeEvent::Opened {},
            BridgeEvent::Selection {
                text: "选中的句子".into(),
                cfi: "epubcfi(/6/2!/4/2,/1:0,/1:5)".into(),
            },
            BridgeEvent::Echo {
                text: "回响句子".into(),
                cfi: "epubcfi(/6/2!/4/2,/1:0,/1:4)".into(),
            },
            BridgeEvent::Footnote {
                text: "豁然开朗".into(),
                cfi: Some("epubcfi(/6/2!/4/2,/1:0,/1:4)".into()),
            },
            BridgeEvent::Highlight {
                text: "划线句子".into(),
                cfi: "epubcfi(/6/2!/4/2,/1:0,/1:4)".into(),
                color: Some("rose".into()),
                open_note: true,
            },
            BridgeEvent::Copy {
                text: "复制的句子".into(),
                cfi: Some("epubcfi(/6/2!/4/2,/1:0,/1:5)".into()),
            },
            BridgeEvent::Edge {
                text: EdgePosition::Bottom,
            },
            BridgeEvent::Palette {},
            BridgeEvent::Location {
                cfi: "epubcfi(/6/4!/4/2)".into(),
                chapter: "第二章".into(),
                progress: Some(0.5),
            },
            BridgeEvent::Toc {
                entries: vec![TocEntry {
                    label: "第一章".into(),
                    href: "c0.xhtml".into(),
                }],
            },
            BridgeEvent::Search {
                text: Some("疲惫".into()),
                results: vec![SearchHit {
                    cfi: "epubcfi(/6/2!/4/2)".into(),
                    excerpt: "今天有些疲惫。".into(),
                    chapter: "第一章".into(),
                }],
                search_id: Some(7),
                cancelled: false,
            },
            BridgeEvent::Error {
                text: "读取失败".into(),
            },
            BridgeEvent::ZenAction {
                action: ZenAction::ExitFocus,
            },
            BridgeEvent::Escape {},
            BridgeEvent::TtsControl {
                action: TtsControlAction::PlayPause,
            },
        ];
        assert_eq!(events.len(), 16);

        for (idx, event) in events.into_iter().enumerate() {
            let envelope = BridgeEventEnvelope {
                version: BRIDGE_PROTOCOL_VERSION,
                session: "sess-1".into(),
                request_id: (idx + 1) as u64,
                event,
            };
            let json_str = serde_json::to_string(&envelope).unwrap();
            let parsed = parse_event(&json_str, "sess-1").unwrap();
            assert_eq!(parsed, envelope);
        }
    }

    #[test]
    fn zen_action_accepts_all_six_variants_and_rejects_invalid() {
        let valid = [
            ("exit_focus", ZenAction::ExitFocus),
            ("toc", ZenAction::Toc),
            ("typography", ZenAction::Typography),
            ("prev", ZenAction::Prev),
            ("next", ZenAction::Next),
            ("search", ZenAction::Search),
        ];
        for (idx, (wire, expected)) in valid.iter().enumerate() {
            let payload = format!(
                r#"{{"version":1,"session":"s","request_id":{},"kind":"zen_action","action":"{wire}"}}"#,
                idx + 1
            );
            let parsed = parse_event(&payload, "s").unwrap();
            assert_eq!(parsed.event, BridgeEvent::ZenAction { action: *expected });
        }
        for bad in ["unknown", "", "EXIT_FOCUS", "delete_all"] {
            let payload = format!(
                r#"{{"version":1,"session":"s","request_id":99,"kind":"zen_action","action":"{bad}"}}"#
            );
            assert!(
                parse_event(&payload, "s").is_err(),
                "invalid zen_action {bad:?} must be rejected"
            );
        }
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":100,"kind":"zen_action"}"#,
                "s"
            )
            .is_err()
        );
    }

    #[test]
    fn search_event_preserves_search_id_and_cancelled_flag() {
        let parsed = parse_event(
            r#"{"version":1,"session":"s","request_id":5,"kind":"search","results":[],"search_id":42,"cancelled":true}"#,
            "s",
        )
        .unwrap();
        assert_eq!(
            parsed.event,
            BridgeEvent::Search {
                text: None,
                results: vec![],
                search_id: Some(42),
                cancelled: true,
            }
        );
    }

    #[test]
    fn generated_typescript_bindings_are_up_to_date() {
        let checked_in = include_str!("../../../web/src/bridge.generated.ts").replace("\r\n", "\n");
        assert_eq!(
            render_typescript_bindings(),
            checked_in,
            "web/src/bridge.generated.ts is out of date; run: cargo run -p glow-core --example export_bridge -- web/src/bridge.generated.ts"
        );
    }

    #[test]
    fn radio_bridge_commands_and_events_roundtrip_and_reject_unknown_fields() {
        let sanitized_font = sanitize_radio_font_family("SimSun, \"LXGW WenKai\", serif", false);
        assert!(!sanitized_font.to_ascii_lowercase().contains("simsun"));
        assert!(!sanitized_font.split(',').any(|p| p.trim() == "serif"));
        assert!(sanitized_font.contains("LXGW WenKai"));

        let fallback_font = sanitize_radio_font_family("SimSun, serif, Inter", false);
        assert!(!fallback_font.split(',').any(|p| p.trim() == "serif"));

        let cmd_env = RadioBridgeCommandEnvelope {
            version: BRIDGE_PROTOCOL_VERSION,
            session: "radio-s1".into(),
            request_id: 7,
            command: RadioBridgeCommand::SyncState {
                state_rev: 3,
                state: RadioBridgeState {
                    locale: "zh-CN".into(),
                    reduced_motion: false,
                    font_url: None,
                    font_family: sanitized_font,
                    playing: true,
                    paused: false,
                    tuning: false,
                    connecting: false,
                    fallback_offline: false,
                    host_speaking: false,
                    station_id: "lofi-rain".into(),
                    station_name: "雨夜电台".into(),
                    frequency_mhz: 91.2,
                    now_playing_title: "Window Rain".into(),
                    current_line: "雨滴落在窗棂上".into(),
                    source_hint: "本地声景".into(),
                    stream_meta: None,
                    lamp_color: "amber".into(),
                    lamp_mode: "audio".into(),
                    volume: 0.72,
                    muted: None,
                    pure_glow: false,
                    sidebar_hidden: false,
                    can_back_to_reader: true,
                    sleep_remaining_secs: Some(900),
                    dim_factor: 0.9,
                    visual: RadioVisualParams::default(),
                    visual_slots: vec![RadioVisualSlot {
                        name: "雨夜窗台".into(),
                        ..RadioVisualSlot::default()
                    }],
                    custom_bg_url: None,
                    custom_bg_is_video: false,
                },
            },
        };
        let cmd_json = serde_json::to_string(&cmd_env).unwrap();
        assert!(!cmd_json.contains("\"font_url\""));
        assert!(!cmd_json.contains("\"muted\""));
        let cmd_roundtrip: RadioBridgeCommandEnvelope = serde_json::from_str(&cmd_json).unwrap();
        assert_eq!(cmd_roundtrip, cmd_env);

        let stations_cmd = RadioBridgeCommandEnvelope {
            version: BRIDGE_PROTOCOL_VERSION,
            session: "radio-s1".into(),
            request_id: 8,
            command: RadioBridgeCommand::SyncStations {
                stations: vec![RadioStationSummary {
                    id: "lofi-rain".into(),
                    frequency_mhz: 91.2,
                    name: "雨夜电台".into(),
                    subtitle: "Rain".into(),
                    mood_line: "Calm".into(),
                    kind: "builtin".into(),
                    badge_label: "FM".into(),
                    scene_url: "http://glowradio.localhost/assets/scene-rain.png".into(),
                    suggested_lamp: "amber".into(),
                    default_scene: "rain_glass".into(),
                    is_favorite: true,
                    is_custom: false,
                    tags: vec!["rain".into()],
                }],
            },
        };
        let st_json = serde_json::to_string(&stations_cmd).unwrap();
        assert_eq!(
            serde_json::from_str::<RadioBridgeCommandEnvelope>(&st_json).unwrap(),
            stations_cmd
        );

        let events = [
            RadioBridgeEvent::Action {
                action: RadioUiAction::PickCustomBackdrop,
            },
            RadioBridgeEvent::TuneStation {
                station_id: "lofi-rain".into(),
            },
            RadioBridgeEvent::TuneMhz { mhz: 96.4 },
            RadioBridgeEvent::ToggleFavorite {
                station_id: "lofi-rain".into(),
            },
            RadioBridgeEvent::SetVolume { volume: 0.8 },
            RadioBridgeEvent::SetMuted { muted: true },
            RadioBridgeEvent::SetLamp {
                color: Some("ember".into()),
                mode: None,
            },
            RadioBridgeEvent::UpdateVisual {
                params: RadioVisualParams {
                    scene: "dust_particles".into(),
                    ..RadioVisualParams::default()
                },
            },
            RadioBridgeEvent::SaveVisualSlot {
                index: 1,
                name: "微光角落".into(),
            },
            RadioBridgeEvent::ApplyVisualSlot { index: 1 },
            RadioBridgeEvent::BackdropError {
                reason: "timeout".into(),
            },
        ];
        for (idx, ev) in events.into_iter().enumerate() {
            let env = RadioBridgeEventEnvelope {
                version: BRIDGE_PROTOCOL_VERSION,
                session: "radio-s1".into(),
                request_id: idx as u64 + 1,
                event: ev.clone(),
            };
            let raw = serde_json::to_string(&env).unwrap();
            let parsed = parse_radio_event(&raw, "radio-s1").unwrap();
            assert_eq!(parsed, env);
        }

        // Unknown outer field
        assert!(
            parse_radio_event(
                r#"{"version":1,"session":"radio-s1","request_id":1,"kind":"action","action":"ready","extra":123}"#,
                "radio-s1"
            )
            .is_err()
        );
        // Unknown nested params field in update_visual
        assert!(
            parse_radio_event(
                r#"{"version":1,"session":"radio-s1","request_id":2,"kind":"update_visual","params":{"scene":"rain_glass","evil":1}}"#,
                "radio-s1"
            )
            .is_err()
        );
        // Out of bounds mhz, volume, slot index, invalid scene
        assert!(
            parse_radio_event(
                r#"{"version":1,"session":"radio-s1","request_id":3,"kind":"tune_mhz","mhz":109.5}"#,
                "radio-s1"
            )
            .is_err()
        );
        assert!(
            parse_radio_event(
                r#"{"version":1,"session":"radio-s1","request_id":4,"kind":"set_volume","volume":0.01}"#,
                "radio-s1"
            )
            .is_err()
        );
        assert!(
            parse_radio_event(
                r#"{"version":1,"session":"radio-s1","request_id":5,"kind":"apply_visual_slot","index":3}"#,
                "radio-s1"
            )
            .is_err()
        );
        assert!(
            parse_radio_event(
                r#"{"version":1,"session":"radio-s1","request_id":6,"kind":"update_visual","params":{"scene":"liquid_vinyl"}}"#,
                "radio-s1"
            )
            .is_err()
        );
        assert!(parse_radio_event("x", "wrong").is_err());
        let ts = render_typescript_bindings();
        assert!(ts.contains("export const RADIO_TELEMETRY_LEN = 35 as const;"));
        assert!(ts.contains("export const RADIO_TELEMETRY_INDEX ="));
    }
    /// 新增的「正在读」条字段全部可选：旧宿主只发 `text`（+`chapter`）时，序列化结果里不出现
    /// 任何新字段，旧形状的 JSON 仍能解析，行为与 v1 完全一致。
    #[test]
    fn tts_highlight_optional_fields_default_and_tts_control_event_parses() {
        let envelope = BridgeCommandEnvelope {
            version: BRIDGE_PROTOCOL_VERSION,
            session: "s".into(),
            request_id: 1,
            command: BridgeCommand::TtsHighlight {
                text: "晚安。".into(),
                chapter: None,
                index: None,
                total: None,
                state: None,
                rate: None,
                hint: None,
                sleep_remaining_secs: None,
            },
        };
        let json = serde_json::to_string(&envelope).unwrap();
        for absent in [
            "index",
            "total",
            "state",
            "rate",
            "hint",
            "sleep_remaining_secs",
        ] {
            assert!(
                !json.contains(absent),
                "unexpected field {absent} in {json}"
            );
        }
        assert_eq!(
            serde_json::from_str::<BridgeCommandEnvelope>(&json).unwrap(),
            envelope
        );

        let legacy = r#"{"version":1,"session":"s","request_id":2,"kind":"tts_highlight","text":"晚安。","chapter":"第一章"}"#;
        let parsed: BridgeCommandEnvelope = serde_json::from_str(legacy).unwrap();
        assert_eq!(
            parsed.command,
            BridgeCommand::TtsHighlight {
                text: "晚安。".into(),
                chapter: Some("第一章".into()),
                index: None,
                total: None,
                state: None,
                rate: None,
                hint: None,
                sleep_remaining_secs: None,
            }
        );

        let full = BridgeCommand::TtsHighlight {
            text: "晚安。".into(),
            chapter: Some("第一章".into()),
            index: Some(3),
            total: Some(120),
            state: Some(TtsPlayState::Paused),
            rate: Some(1.25),
            hint: Some("跳过一句".into()),
            sleep_remaining_secs: Some(90),
        };
        let full_json = serde_json::to_string(&full).unwrap();
        assert!(full_json.contains(r#""state":"paused""#));
        assert_eq!(
            serde_json::from_str::<BridgeCommand>(&full_json).unwrap(),
            full
        );

        assert_eq!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":3,"kind":"tts_control","action":"play_pause"}"#,
                "s"
            )
            .unwrap()
            .event,
            BridgeEvent::TtsControl {
                action: TtsControlAction::PlayPause
            }
        );
        // 未知动作与多余字段一律拒绝（等同旧宿主丢弃无法解析的事件）。
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":4,"kind":"tts_control","action":"explode"}"#,
                "s"
            )
            .is_err()
        );
        assert!(
            parse_event(
                r#"{"version":1,"session":"s","request_id":5,"kind":"tts_control","action":"close","extra":1}"#,
                "s"
            )
            .is_err()
        );
    }

    /// 可选变体 `set_muted`（DESIGN §7.1 三条件之一）：旧正文不发，旧宿主 `parse_radio_event`
    /// 拒收未知 `kind` 后整条丢弃；`RadioBridgeState.muted` / `RadioSettings.muted` 缺省不传，
    /// 旧状态与旧 `state.json` 读回来仍然可用。
    #[test]
    fn radio_mute_stays_optional_in_both_directions() {
        let parsed = parse_radio_event(
            r#"{"version":1,"session":"radio-s1","request_id":1,"kind":"set_muted","muted":true}"#,
            "radio-s1",
        )
        .unwrap();
        assert_eq!(parsed.event, RadioBridgeEvent::SetMuted { muted: true });

        // 缺 `muted`、多余字段、错类型一律拒收（等同旧宿主丢弃无法解析的事件）。
        assert!(
            parse_radio_event(
                r#"{"version":1,"session":"radio-s1","request_id":2,"kind":"set_muted"}"#,
                "radio-s1"
            )
            .is_err()
        );
        assert!(
            parse_radio_event(
                r#"{"version":1,"session":"radio-s1","request_id":3,"kind":"set_muted","muted":true,"volume":0.5}"#,
                "radio-s1"
            )
            .is_err()
        );
        assert!(
            parse_radio_event(
                r#"{"version":1,"session":"radio-s1","request_id":4,"kind":"set_muted","muted":"yes"}"#,
                "radio-s1"
            )
            .is_err()
        );

        // 旧 `state.json` 没有 `muted`：读回 false，记住的音量不变。
        let legacy: crate::model::RadioSettings =
            serde_json::from_str(r#"{"volume":0.4,"lamp_color":"amber"}"#).unwrap();
        assert!(!legacy.muted);
        assert_eq!(legacy.volume, 0.4);
        let muted: crate::model::RadioSettings =
            serde_json::from_str(r#"{"volume":0.4,"muted":true}"#).unwrap();
        assert!(muted.muted);
    }
}
