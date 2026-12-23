// GENERATED FILE — DO NOT EDIT
// Source: crates/core/src/bridge.rs

export type ReaderMode = "scrolled" | "paginated";

export type EdgePosition = "top" | "bottom" | "none";

export type ZenAction = "exit_focus" | "toc" | "typography" | "prev" | "next" | "search";

export type TtsPlayState = "playing" | "paused" | "loading";

export type TtsControlAction = "play_pause" | "prev" | "next" | "rate_up" | "rate_down" | "close";

export type BridgeTheme = { id?: string, paper: string, text: string, accent: string, font: string, font_size: number, line_height: number, width: number, font_url?: string, reduced_motion: boolean, warm_filter?: boolean, locale?: string, focus_mode?: boolean, book_title?: string, book_style?: boolean, };

export type BridgeHighlight = { id: string, cfi: string, text?: string, color?: string, };

export type TocEntry = { label: string, href: string, };

export type SearchHit = { cfi: string, excerpt: string, chapter: string, };

export type BridgeCommand = { "kind": "open", url: string, cfi?: string, highlights?: Array<BridgeHighlight>, theme: BridgeTheme, mode?: ReaderMode, } | { "kind": "configure", theme?: BridgeTheme, mode?: ReaderMode, } | { "kind": "locate", cfi?: string, href?: string, pulse?: string, } | { "kind": "prev", } | { "kind": "next", } | { "kind": "restore", } | { "kind": "search", query: string, search_id?: number, } | { "kind": "highlight", highlight: BridgeHighlight, } | { "kind": "unhighlight", cfi: string, } | { "kind": "tts_highlight", text: string, chapter?: string, index?: number, total?: number, state?: TtsPlayState, rate?: number, 
/**
 * Gentle, non-blocking hint (skipped sentence, synthesis slower than playback, …).
 */
hint?: string, sleep_remaining_secs?: number, } | { "kind": "tts_clear", };

export type BridgeCommandEnvelope = { version: number, session: string, request_id: number, } & ({ "kind": "open", url: string, cfi?: string, highlights?: Array<BridgeHighlight>, theme: BridgeTheme, mode?: ReaderMode, } | { "kind": "configure", theme?: BridgeTheme, mode?: ReaderMode, } | { "kind": "locate", cfi?: string, href?: string, pulse?: string, } | { "kind": "prev", } | { "kind": "next", } | { "kind": "restore", } | { "kind": "search", query: string, search_id?: number, } | { "kind": "highlight", highlight: BridgeHighlight, } | { "kind": "unhighlight", cfi: string, } | { "kind": "tts_highlight", text: string, chapter?: string, index?: number, total?: number, state?: TtsPlayState, rate?: number, 
/**
 * Gentle, non-blocking hint (skipped sentence, synthesis slower than playback, …).
 */
hint?: string, sleep_remaining_secs?: number, } | { "kind": "tts_clear", });

export type BridgeEvent = { "kind": "ready", } | { "kind": "opened", } | { "kind": "selection", text: string, cfi: string, } | { "kind": "echo", text: string, cfi: string, } | { "kind": "footnote", text: string, cfi?: string, } | { "kind": "highlight", text: string, cfi: string, color?: string, open_note: boolean, } | { "kind": "copy", text: string, cfi?: string, } | { "kind": "edge", text: EdgePosition, } | { "kind": "palette", } | { "kind": "location", cfi: string, chapter: string, progress?: number, } | { "kind": "toc", entries: Array<TocEntry>, } | { "kind": "search", text?: string, results: Array<SearchHit>, search_id?: number, cancelled: boolean, } | { "kind": "error", text: string, } | { "kind": "zen_action", action: ZenAction, } | { "kind": "escape", } | { "kind": "tts_control", action: TtsControlAction, };

export type BridgeEventEnvelope = { version: number, session: string, request_id: number, } & ({ "kind": "ready", } | { "kind": "opened", } | { "kind": "selection", text: string, cfi: string, } | { "kind": "echo", text: string, cfi: string, } | { "kind": "footnote", text: string, cfi?: string, } | { "kind": "highlight", text: string, cfi: string, color?: string, open_note: boolean, } | { "kind": "copy", text: string, cfi?: string, } | { "kind": "edge", text: EdgePosition, } | { "kind": "palette", } | { "kind": "location", cfi: string, chapter: string, progress?: number, } | { "kind": "toc", entries: Array<TocEntry>, } | { "kind": "search", text?: string, results: Array<SearchHit>, search_id?: number, cancelled: boolean, } | { "kind": "error", text: string, } | { "kind": "zen_action", action: ZenAction, } | { "kind": "escape", } | { "kind": "tts_control", action: TtsControlAction, });

export type RadioVisualParams = { scene: string, backdrop_mode: string, mood_preset: string, intensity: number, mist: number, refraction: number, reactivity: number, camera_motion: number, glass_opacity: number, };

export type RadioVisualSlot = { name: string, lamp_color: string, lamp_mode: string, params: RadioVisualParams, };

export type RadioStationSummary = { id: string, frequency_mhz: number, name: string, subtitle: string, mood_line: string, kind: string, badge_label: string, scene_url: string, suggested_lamp: string, default_scene: string, is_favorite: boolean, is_custom: boolean, tags: Array<string>, };

export type RadioBridgeState = { locale: string, reduced_motion: boolean, font_url?: string, font_family: string, playing: boolean, paused: boolean, tuning: boolean, connecting: boolean, fallback_offline: boolean, host_speaking: boolean, station_id: string, station_name: string, frequency_mhz: number, now_playing_title: string, current_line: string, source_hint: string, stream_meta?: string, lamp_color: string, lamp_mode: string, volume: number, 
/**
 * Optional: `None` when the host does not know about mute (old host), `Some(true)` while the
 * stage is muted. `volume` keeps the remembered level in both cases.
 */
muted?: boolean, pure_glow: boolean, sidebar_hidden: boolean, can_back_to_reader: boolean, sleep_remaining_secs?: number, dim_factor: number, visual: RadioVisualParams, visual_slots: Array<RadioVisualSlot>, custom_bg_url?: string, custom_bg_is_video: boolean, };

export type RadioBridgeCommand = { "kind": "sync_stations", stations: Array<RadioStationSummary>, } | { "kind": "sync_state", state_rev: number, state: RadioBridgeState, } | { "kind": "set_active", active: boolean, } | { "kind": "toast", message: string, is_error: boolean, };

export type RadioBridgeCommandEnvelope = { version: number, session: string, request_id: number, } & ({ "kind": "sync_stations", stations: Array<RadioStationSummary>, } | { "kind": "sync_state", state_rev: number, state: RadioBridgeState, } | { "kind": "set_active", active: boolean, } | { "kind": "toast", message: string, is_error: boolean, });

export type RadioUiAction = "ready" | "toggle_play" | "prev_station" | "next_station" | "next_segment" | "cycle_sleep_timer" | { "extend_sleep_timer": { minutes: number, } } | "toggle_pure_glow" | "toggle_sidebar" | "save_line_to_journal" | "open_explore_drawer" | "back_to_shelf" | "back_to_reader" | "open_palette" | "escape" | "pick_custom_backdrop" | "clear_custom_backdrop";

export type RadioBridgeEvent = { "kind": "action", action: RadioUiAction, } | { "kind": "tune_station", station_id: string, } | { "kind": "tune_mhz", mhz: number, } | { "kind": "toggle_favorite", station_id: string, } | { "kind": "set_volume", volume: number, } | { "kind": "set_muted", muted: boolean, } | { "kind": "set_lamp", color?: string, mode?: string, } | { "kind": "update_visual", params: RadioVisualParams, } | { "kind": "save_visual_slot", index: number, name: string, } | { "kind": "apply_visual_slot", index: number, } | { "kind": "backdrop_error", reason: string, };

export type RadioBridgeEventEnvelope = { version: number, session: string, request_id: number, } & ({ "kind": "action", action: RadioUiAction, } | { "kind": "tune_station", station_id: string, } | { "kind": "tune_mhz", mhz: number, } | { "kind": "toggle_favorite", station_id: string, } | { "kind": "set_volume", volume: number, } | { "kind": "set_muted", muted: boolean, } | { "kind": "set_lamp", color?: string, mode?: string, } | { "kind": "update_visual", params: RadioVisualParams, } | { "kind": "save_visual_slot", index: number, name: string, } | { "kind": "apply_visual_slot", index: number, } | { "kind": "backdrop_error", reason: string, });

export const RADIO_TELEMETRY_LEN = 35 as const;

export const RADIO_TELEMETRY_INDEX = { rms: 0, bass: 1, mid: 2, treble: 3, onset: 4, voice: 5, piano_pulse: 6, crackle_pulse: 7, bands_start: 8, bands_count: 24, breath_factor: 32, dim_factor: 33, playing_bit: 34 } as const;
