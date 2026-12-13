mod actions;
mod features;
mod modals;
mod mood_journal;
mod radio_view;
mod reader;
mod shelf;
mod sidebar;
#[cfg(feature = "smoke-test")]
mod smoke;
mod theme_meta;
mod themes_view;

#[cfg(all(test, feature = "ui-test"))]
mod tests;

use theme_meta::*;

use crate::{
    platform,
    prism::{self, MotionEngine, MotionSnapshot, ThemeAtmosphere},
    quotecard::{self, CompletionTicketDraft, QuoteCardDraft, QuoteCardStyle},
    radio,
    soundscape::{ChimeSource, SoundscapeHandle, SoundscapePreset, SoundscapeSource},
    tts,
};
use anyhow::Context as _;
use glow_core::{
    AiSettings, BookCompanionCache, EchoResult, JournalEntry, LocalSecrets, Location, MemoryHit,
    SoundscapeMix, Store, Theme as ReadingTheme,
    bridge::{
        BRIDGE_PROTOCOL_VERSION, BridgeCommand, BridgeCommandEnvelope, BridgeEvent,
        BridgeHighlight, BridgeTheme, EdgePosition, RADIO_TELEMETRY_LEN, RadioBridgeCommand,
        RadioBridgeCommandEnvelope, RadioBridgeEvent, RadioBridgeState, RadioStationSummary,
        RadioUiAction, ReaderMode, SearchHit, TocEntry, ZenAction,
    },
    catalog, clipper, diagnostics, dictionary, e2ee, echo, exporter, i18n,
    model::themes,
    mood, opds, rss, sync_client, update,
};
use gpui_kit::assets::IconName;
use gpui_kit::base::Disableable;
use gpui_kit::component::{
    Icon, Theme as KitTheme, ThemeMode,
    button::{Button, ButtonCustomVariant, ButtonVariants},
    h_flex,
    input::{Escape as InputEscape, Input, InputEvent, InputState, Textarea, TextareaState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_webview::WebView;
use rodio::Source;
use std::{
    collections::HashSet,
    fs,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    time::{Duration, Instant, UNIX_EPOCH},
};

actions!(
    glow,
    [
        Escape,
        Import,
        Previous,
        Next,
        Search,
        Palette,
        Shortcuts,
        ToggleSidebar
    ]
);

type RediscoveryTarget = (String, String);
type RediscoveryItem = (String, String, Option<RediscoveryTarget>);
type DailyRediscovery = (String, String, Option<RediscoveryTarget>, usize);
type ClipResult = anyhow::Result<(Vec<u8>, bool)>;

pub(super) struct ShelfExcerptCache {
    pub(super) book_id: String,
    pub(super) cfi: Option<String>,
    pub(super) progress_permille: Option<u32>,
    pub(super) excerpt: Option<String>,
}

pub(super) const TEXT_DISPLAY: f32 = 24.0;
pub(super) const TEXT_HEADING: f32 = 17.0;
pub(super) const TEXT_BODY: f32 = 14.0;
pub(super) const TEXT_SM: f32 = 12.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShelfFilter {
    All,
    Reading,
    Unread,
    Finished,
    Paused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShelfTab {
    Library,
    Catalog,
    SlowRead,
    Opds,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JournalFilter {
    All,
    Favorite,
    Mood,
    Selection,
    Ticket,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SettingsTab {
    Spaces,
    Ai,
    Tts,
    SyncBackup,
    General,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SliderTarget {
    ReaderFontSize,
    ReaderLineHeight,
    ReaderWidth,
    MixTrack(SoundscapePreset),
    MasterVolume,
    DraftFontSize,
    DraftLineHeight,
    DraftWidth,
    DraftOverlay,
    DraftVolume,
}

impl SliderTarget {
    pub(super) const COUNT: usize = 15;

    pub(super) fn index(self) -> usize {
        match self {
            Self::ReaderFontSize => 0,
            Self::ReaderLineHeight => 1,
            Self::ReaderWidth => 2,
            Self::MixTrack(preset) => {
                3 + SoundscapePreset::ALL
                    .iter()
                    .position(|p| *p == preset)
                    .unwrap_or(0)
            }
            Self::MasterVolume => 9,
            Self::DraftFontSize => 10,
            Self::DraftLineHeight => 11,
            Self::DraftWidth => 12,
            Self::DraftOverlay => 13,
            Self::DraftVolume => 14,
        }
    }

    pub(super) fn spec(self) -> (f32, f32, f32) {
        match self {
            Self::ReaderFontSize | Self::DraftFontSize => (14.0, 36.0, 1.0),
            Self::ReaderLineHeight | Self::DraftLineHeight => (1.3, 2.6, 0.1),
            Self::ReaderWidth | Self::DraftWidth => (400.0, 1100.0, 20.0),
            Self::MixTrack(_) | Self::DraftOverlay => (0.0, 1.0, 0.05),
            Self::MasterVolume | Self::DraftVolume => (0.05, 1.0, 0.05),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Page {
    Shelf,
    Reader,
    Radio,
    Journal,
    Themes,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ConfirmAction {
    RemoveBook(String),
    ClearJournal,
    DeleteJournalEntry(String),
    DeleteCustomTheme(String),
    RemoveCustomRadioStation(String),
}

#[derive(Clone, Debug)]
enum ActiveModal {
    Confirm(ConfirmAction),
    QuoteCard(QuoteCardDraft),
    Completion {
        book_id: String,
    },
    ThemePreview {
        path: PathBuf,
        preview: Box<glow_core::theme::ThemePackagePreview>,
    },
    FocusTimer,
    SoundscapeMixer,
    RadioDrawer,
    CommandPalette,
    Shortcuts,
    ThemeSwitcher,
    ThemeEditor,
    BookMenu(String),
}
#[derive(Clone, Debug)]
enum Action {
    Page(Page),
    Import,
    Open(String),
    OpenAt(Box<(String, String)>),
    Remove(String),
    ConfirmDestructive,
    Cancel,
    DismissNotice,
    DismissError,
    ResetShelfFilter,
    CopySyncPassphrase,
    Mode,
    Prev,
    Next,
    Focus,
    Toc,
    Search,
    SubmitSearch,
    Highlights,
    Highlight,
    HighlightColor(String),
    RecolorHighlight(Box<(String, String)>),
    EditHighlightNote(String),
    SaveHighlightNote,
    CancelHighlightNote,
    DeleteHighlight(String),
    SaveEchoToJournal,
    AskAiPassage,
    CancelAiPassage,
    Typography,
    #[allow(dead_code)]
    TypeSize(i8),
    #[allow(dead_code)]
    TypeLeading(i8),
    #[allow(dead_code)]
    TypeWidth(i16),
    ToggleWarmFilter,
    ResetTypography,
    Bookmarks,
    Bookmark,
    DeleteBookmark(String),
    Locate(String),
    CloseEcho,
    Mood(String),
    SubmitMood,
    CancelMood,
    OpenBreathingRoom,
    ToggleBreathing,
    ToggleTimerPicker,
    CloseTimerPicker,
    StepCustomTimer(i32),
    StartCustomFocusTimer,
    ToggleTimerWithAudio,
    StartFocusTimer(u32),
    StopFocusTimer,
    Favorite(String),
    DeleteEntry(String),
    ClearJournal,
    ShelfFilter(ShelfFilter),
    NextRediscovery,
    JournalFilter(JournalFilter),
    ExportJournalMarkdown,
    OpenQuoteCard(Box<QuoteCardDraft>),
    QuoteCardStyle(QuoteCardStyle),
    SaveQuoteCardPng,
    CopyQuoteCardText,
    CloseQuoteCard,
    TogglePalette,
    ClosePalette,
    PickTheme(usize),
    EditTheme,
    PreviewTheme,
    SaveTheme,
    CancelTheme,
    RequestCloseThemeEditor,
    KeepEditingTheme,
    SelectDraftFont(String),
    SetDraftSwatch(usize, String),
    ResetTheme,
    ImportTheme,
    ExportTheme,
    Asset(String),
    Audio,
    Soundscape(SoundscapePreset),
    #[allow(dead_code)]
    AudioVolume(i8),
    ReducedMotion,
    ToggleFlow,
    PetInteract(Point<Pixels>),
    RevealSpoiler(String),
    Privacy,
    Encoding(String),
    // Multi-Track Soundscape Mixer
    ToggleMixer,
    CloseMixer,
    SetMixTrack(SoundscapePreset, f32),
    ApplyMixRecipe(&'static str),
    // Spoiler-Free AI Companion (Recap & Character Graph)
    ToggleCompanion,
    CompanionTab(u8),
    SelectCharacter(usize),
    RefreshCompanion,
    CancelCompanion,
    OpenCompanionPoster,
    // Dual-Track Compliant TTS Audiobook Studio
    ToggleTtsDrawer,
    TtsStart,
    TtsPauseResume,
    TtsStop,
    TtsPrev,
    TtsNext,
    TtsVoice(String),
    TtsRate(f32),
    TtsToggleDuck,
    TtsToggleSleepTimer,
    // Multi-Provider AI Settings (Cloud + Local Offline Ollama/LM Studio/llama.cpp + Custom URL)
    SelectAiPreset(String),
    PickDiscoveredModel(String),
    SaveAiSettings,
    TestAiConnection,
    // Multi-Device Sync (GitHub Private Repo / Sync Folder)
    SelectSyncMode(String),
    PickSyncFolder,
    ToggleSyncBooks,
    ToggleSyncOnExit,
    SaveSyncSettings,
    TestSyncConnection,
    RunSyncNow,
    // Glow FM Late-Night Radio
    RadioTogglePlay,
    RadioTuneStation(String),
    RadioTuneMhz(f32),
    RadioPrevStation,
    RadioNextStation,
    RadioNextSegment,
    RadioToggleFavorite(String),
    RadioLampColor(String),
    RadioLampMode(String),
    RadioVolume(i8),
    RadioSetVolume(f32),
    RadioTogglePureGlow,
    RadioToggleImmersive,
    RadioToggleVisualMode,
    RadioCycleSleepTimer,
    RadioToggleDrawer,
    RadioCloseDrawer,
    RadioDrawerTab(u8),
    RadioToggleFavFilter,
    RadioSearchSubmit,
    RadioSearchTag(&'static str),
    RadioPreviewHit(usize),
    RadioAddHit(usize),
    RadioAddCustomStream,
    RadioRemoveCustomStation(String),
    RadioPickLocalFolder,
    RadioSetHostVoice(String),
    RadioSaveLineToJournal,
    RadioPickCustomBackdrop,
    RadioClearCustomBackdrop,
    // Phase 1 V1.0 Core Experience
    OnboardingStep(u8),
    OnboardingPickCatalog(String),
    ShelfTab(ShelfTab),
    ShelfMoodPick(String),
    InstallCatalogBook(String, bool),
    CycleBookStatus(String),
    EditBookMeta(String),
    SaveBookMeta,
    CancelBookMeta,
    OpdsAddFeed,
    OpdsRemoveFeed(String),
    OpdsFetchFeed(String),
    OpdsImportEntry(usize),
    DismissReunion,
    OpenFootnote(String),
    AskAiFootnote,
    CloseFootnote,
    OpenCompletionModal(String),
    GenerateAiCompletionLetter,
    ConfirmCompleteBook,
    SaveCompletionTicketPng,
    SaveJournalTicketPng(String),
    CloseCompletionModal,
    ToggleJournalLock,
    ToggleDaylightAuto,
    // Polish: Theme package inspection, custom theme editing/export/deletion, TTS engine config & cache, catalog filter
    InspectThemePackage(PathBuf),
    ConfirmImportThemePackage,
    CancelImportThemePackage,
    EditCustomTheme(String),
    ExportCustomTheme(String),
    DeleteCustomTheme(String),
    TtsProvider(String),
    SaveTtsSettings,
    TtsClearCache,
    CatalogCategory(String),
    // Phase 2 V1.5 Ecosystem: Web Clipper, RSS Slow-Read & Digest, Obsidian/Notion Export, Cover & Locale
    ClipWebUrl(bool),
    RssAddFeed,
    RssRemoveFeed(String),
    RssFetchFeed(String),
    RssImportItem(usize, bool),
    RssToggleSelect(usize),
    LoadDemoSlowReadFeed,
    CompileWeekendDigest,
    ExportObsidianVault,
    ExportNotionCsv,
    ExportBookMarkdown(String),
    ReplaceBookCover(String),
    SetLocale(String),
    // Phase 3 V2.0: Zero-Knowledge E2EE Sync & Local Health Diagnostics / Backup Center
    ToggleSyncE2ee,
    GenerateSyncPassphrase,
    RefreshDiagnostics,
    RepairDatabase,
    ExportFullBackup,
    ImportFullBackup,
    ExportDiagnosticsReport,
    // Pre-release polish: Keyboard Shortcuts Cheat-Sheet & Gentle Update Check
    ToggleShortcuts,
    CloseShortcuts,
    CheckForUpdates,
    OpenUpdateDownload,
    // Visual & Ergonomics Redesign: Quick Theme Switcher, Book Card Menu, Reader Tools Drawer, Optional Companions
    #[allow(dead_code)]
    ToggleThemePopover,
    CloseThemePopover,
    OpenBookMenu(String),
    CloseBookMenu,
    ToggleReaderTools,
    ToggleShowCompanions,
    ExitFocus,
    SettingsTab(SettingsTab),
    OpenSettingsTab(SettingsTab),
    ToggleSidebar,
    AmbientPopoverTab(u8),
}

struct PassageGenerated {
    book_id: Option<String>,
    passage: String,
    cfi: String,
    result: EchoResult,
}

pub struct ReadingApp {
    store: Store,
    page: Page,
    webview: Option<Entity<WebView>>,
    session: String,
    active_book: Option<String>,
    request: u64,
    last_event: u64,
    rx: Option<mpsc::Receiver<String>>,
    opened: bool,
    last_sent_reader_config: Option<(BridgeTheme, ReaderMode)>,
    #[cfg(all(test, feature = "ui-test"))]
    sent_commands: Vec<BridgeCommand>,
    #[cfg(all(test, feature = "ui-test"))]
    motion_frame_requests: usize,
    toc: Vec<TocEntry>,
    drawer: String,
    focus_mode: bool,
    zen_reveal_top: bool,
    zen_reveal_bottom: bool,
    zen_revealed_at: Option<Instant>,
    search_input: Entity<InputState>,
    search_results: Vec<SearchHit>,
    searching: bool,
    active_search_id: u64,
    echo: Option<EchoResult>,
    echo_input: String,
    echo_cfi: String,
    echo_saved: bool,
    echo_ai_rx: Option<mpsc::Receiver<anyhow::Result<PassageGenerated>>>,
    echo_ai_worker: fn(&str, &str) -> anyhow::Result<EchoResult>,
    echo_memories: Vec<MemoryHit>,
    highlight_note_target: Option<String>,
    highlight_note_input: Entity<TextareaState>,
    mood_reply: Option<(String, EchoResult)>,
    mood_rx: Option<mpsc::Receiver<anyhow::Result<mood::Generated>>>,
    mood_unsaved: Option<mood::Generated>,
    mood_worker: fn(&str, &str) -> anyhow::Result<EchoResult>,
    mood_scroll: ScrollHandle,
    journal_breathing_open: bool,
    mood: String,
    mood_input: Entity<TextareaState>,
    breathing_started: Option<Instant>,
    focus_timer_started: Option<Instant>,
    focus_timer_total_secs: u32,
    last_focus_timer_sec: Option<u32>,
    focus_timer_input: Entity<InputState>,
    focus_timer_with_audio: bool,
    shelf_search: Entity<InputState>,
    shelf_filter: ShelfFilter,
    shelf_tab: ShelfTab,
    shelf_mood_pick: String,
    shelf_excerpt_cache: Option<ShelfExcerptCache>,
    catalog_category: String,
    editing_book_id: Option<String>,
    book_meta_title_input: Entity<InputState>,
    book_meta_author_input: Entity<InputState>,
    book_meta_tags_input: Entity<InputState>,
    opds_name_input: Entity<InputState>,
    opds_url_input: Entity<InputState>,
    opds_active_title: String,
    opds_active_url: String,
    opds_entries: Vec<opds::OpdsEntry>,
    opds_fetch_rx: Option<mpsc::Receiver<anyhow::Result<(String, opds::OpdsFeed)>>>,
    opds_import_rx: Option<mpsc::Receiver<anyhow::Result<Vec<u8>>>>,
    clip_url_input: Entity<InputState>,
    clip_rx: Option<mpsc::Receiver<ClipResult>>,
    rss_name_input: Entity<InputState>,
    rss_url_input: Entity<InputState>,
    rss_active_title: String,
    rss_items: Vec<rss::RssItem>,
    rss_selected: HashSet<usize>,
    rss_fetch_rx: Option<mpsc::Receiver<anyhow::Result<rss::RssFeed>>>,
    onboarding_step: u8,
    reunion_dismissed: bool,
    footnote_term: String,
    footnote_dict: Option<dictionary::DictEntry>,
    footnote_ai_reply: Option<String>,
    footnote_ai_rx: Option<mpsc::Receiver<anyhow::Result<String>>>,
    completion_draft_letter: String,
    completion_letter_rx: Option<mpsc::Receiver<anyhow::Result<String>>>,
    rediscovery_offset: usize,
    journal_search: Entity<InputState>,
    journal_filter: JournalFilter,
    palette_selected: usize,
    palette_scroll: ScrollHandle,
    palette_input: Entity<InputState>,
    active_modal: Option<ActiveModal>,
    modal_error: Option<String>,
    settings_tab: SettingsTab,
    reader_sidebar_open: bool,
    sidebar_collapsed: bool,
    ambient_popover_tab: u8,
    page_transition_at: Instant,
    drawer_opened_at: Instant,
    error: Option<String>,
    notice: Option<String>,
    notice_set_at: Option<Instant>,
    focus: FocusHandle,
    draft: Option<ReadingTheme>,
    theme_draft_baseline: Option<ReadingTheme>,
    theme_editor_confirm_discard: bool,
    preview: Option<ReadingTheme>,
    fields: Vec<Entity<InputState>>,
    active_slider_drag: Option<SliderTarget>,
    slider_bounds: Vec<Arc<Mutex<Option<Bounds<Pixels>>>>>,
    slider_focuses: Vec<FocusHandle>,
    spoilers: HashSet<String>,
    audio: Option<(rodio::OutputStream, rodio::Sink, Option<SoundscapeHandle>)>,
    fading_audio: Vec<(rodio::OutputStream, rodio::Sink)>,
    chime_audio: Option<(rodio::OutputStream, rodio::Sink)>,
    dirty: bool,
    last_save: Instant,
    reader_load_started: Option<Instant>,
    reader_retry_used: bool,
    #[cfg(feature = "smoke-test")]
    smoke: bool,
    #[cfg(feature = "smoke-test")]
    smoke_step: u8,
    #[cfg(feature = "smoke-test")]
    smoke_global_started: Instant,
    #[cfg(feature = "smoke-test")]
    smoke_step_started: Instant,
    #[cfg(feature = "smoke-test")]
    smoke_render_count: u64,
    #[cfg(feature = "smoke-test")]
    smoke_target_render: u64,
    #[cfg(feature = "smoke-test")]
    smoke_location_seq: u64,
    #[cfg(feature = "smoke-test")]
    smoke_target_location_seq: u64,
    #[cfg(feature = "smoke-test")]
    smoke_narrow_reflow_cfi: String,
    #[cfg(feature = "smoke-test")]
    smoke_expected_mode: String,
    #[cfg(feature = "smoke-test")]
    smoke_verified_wide_reflow: bool,
    #[cfg(feature = "smoke-test")]
    smoke_verified_narrow_reflow: bool,
    #[cfg(feature = "smoke-test")]
    smoke_wide_used_focus: bool,
    #[cfg(feature = "smoke-test")]
    smoke_restore_probe: Arc<Mutex<Option<(String, String)>>>,
    #[cfg(feature = "smoke-test")]
    smoke_last_reader_error: Option<(u8, String)>,
    busy: bool,
    editorial_font_family: SharedString,
    motion: MotionEngine,
    frame_scheduled: bool,
    // Feature pillars state
    companion_tab: u8,
    companion_selected_char: usize,
    companion_rx: Option<mpsc::Receiver<anyhow::Result<(String, BookCompanionCache)>>>,
    tts_player: Option<tts::TtsPlayer>,
    tts_status: tts::TtsStatus,
    tts_ducking_applied: bool,
    tts_last_synced_segment: Option<usize>,
    tts_api_base_input: Entity<InputState>,
    tts_model_input: Entity<InputState>,
    ai_base_url_input: Entity<InputState>,
    ai_model_input: Entity<InputState>,
    ai_key_input: Entity<InputState>,
    ai_test_rx: Option<mpsc::Receiver<anyhow::Result<mood::ConnectionCheck>>>,
    discovered_ai_models: Vec<String>,
    sync_owner_input: Entity<InputState>,
    sync_repo_input: Entity<InputState>,
    sync_branch_input: Entity<InputState>,
    sync_api_base_input: Entity<InputState>,
    sync_token_input: Entity<InputState>,
    sync_passphrase_input: Entity<InputState>,
    health_report: Option<diagnostics::HealthReport>,
    last_diagnostics_note: Option<String>,
    update_rx: Option<mpsc::Receiver<anyhow::Result<update::UpdateCheckOutcome>>>,
    update_outcome: Option<update::UpdateCheckOutcome>,
    update_note: Option<String>,
    sync_rx: Option<mpsc::Receiver<anyhow::Result<sync_client::SyncOutcome>>>,
    sync_test_rx: Option<mpsc::Receiver<anyhow::Result<String>>>,
    #[cfg(any(test, feature = "smoke-test"))]
    custom_mood_worker_override: bool,
    #[cfg(all(test, feature = "ui-test"))]
    rendered_button_ids: std::cell::RefCell<Vec<String>>,
    // Glow FM Late-Night Radio state
    radio_player: Option<radio::RadioPlayer>,
    radio_status: radio::RadioStatus,
    radio_audio_level: f32,
    radio_breathe_started: Instant,
    radio_pure_glow: bool,
    radio_hide_sidebar: bool,
    radio_visual_mode: u8,
    radio_vinyl_angle: f32,
    radio_vinyl_vel: f32,
    radio_tonearm_pos: f32,
    radio_dial_display_mhz: f32,
    radio_dial_dragging: bool,
    radio_drag_mhz: Option<f32>,
    radio_dial_bounds: Arc<Mutex<Option<Bounds<Pixels>>>>,
    radio_vol_dragging: bool,
    radio_vol_bounds: Arc<Mutex<Option<Bounds<Pixels>>>>,
    radio_cover_cache: Arc<Mutex<prism::VinylCoverCache>>,
    radio_last_motion_at: Instant,
    radio_last_wheel_at: Instant,
    radio_toast_at: Option<Instant>,
    radio_drawer_tab: u8,
    radio_only_favorites: bool,
    radio_sleep_started: Option<Instant>,
    radio_sleep_total_secs: u32,
    last_radio_sleep_sec: Option<u32>,
    radio_search_input: Entity<InputState>,
    radio_search_rx: Option<mpsc::Receiver<anyhow::Result<Vec<radio::OnlineStationHit>>>>,
    radio_search_results: Vec<radio::OnlineStationHit>,
    radio_custom_name_input: Entity<InputState>,
    radio_custom_url_input: Entity<InputState>,
    // Isolated Living Sanctuary Radio WebView stage
    radio_webview: Option<Entity<WebView>>,
    radio_webview_creating: bool,
    radio_webview_ready: bool,
    radio_webview_failed: bool,
    radio_webview_was_visible: bool,
    radio_session: String,
    radio_request: u64,
    radio_last_event: u64,
    radio_rx: Option<mpsc::Receiver<String>>,
    radio_state_rev: u64,
    last_sent_radio_state: Option<RadioBridgeState>,
    radio_telemetry_loop_started: bool,
    radio_telemetry_in_flight: Arc<AtomicBool>,
    radio_telemetry_sent_at_ms: Arc<AtomicU64>,
    radio_telemetry_epoch: Instant,
    radio_scatter_until: Option<Instant>,
    radio_tune_debounce_until: Option<Instant>,
    radio_pending_tune_mhz: Option<f32>,
    #[cfg(all(test, feature = "ui-test"))]
    sent_radio_commands: Vec<RadioBridgeCommand>,
    #[cfg(all(test, feature = "ui-test"))]
    radio_boot_stage_rendered: std::cell::Cell<bool>,
}

impl ReadingApp {
    pub fn new(store: Store, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let en = i18n::Locale::from_code(&store.state.locale).is_english();
        let ph = |zh: &'static str, en_text: &'static str| -> &'static str {
            if en { en_text } else { zh }
        };
        let mood_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(ph(
                    "想说的话，可以写在这里（选填）",
                    "Write what is on your mind (optional)",
                ))
                .auto_grow(4, 8)
        });
        cx.observe(&mood_input, |_, _, cx| cx.notify()).detach();
        let highlight_note_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(ph(
                    "写下读到这一句时的想法（最多 1000 字）",
                    "Write a margin note for this passage (max 1000 chars)",
                ))
                .auto_grow(3, 6)
        });
        cx.observe(&highlight_note_input, |_, _, cx| cx.notify())
            .detach();
        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ph(
                "搜索书名、人物或书中一句话",
                "Search chapter, character, or phrase in book",
            ))
        });
        cx.subscribe_in(
            &search_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) && this.drawer == "search" {
                    this.act(Action::SubmitSearch, window, cx);
                }
            },
        )
        .detach();
        let shelf_search = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ph(
                "按书名或作者筛选藏书…",
                "Filter library by title or author...",
            ))
        });
        cx.observe(&shelf_search, |_, _, cx| cx.notify()).detach();
        let journal_search = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ph(
                "检索日记中的句子、心情或回响…",
                "Search journal reflections, moods, or quotes...",
            ))
        });
        cx.observe(&journal_search, |_, _, cx| cx.notify()).detach();
        let palette_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ph(
                "输入指令：切主题、开声景、呼吸放松、静读、导出…",
                "Type a command: theme, soundscape, timer, focus, export...",
            ))
        });
        cx.subscribe_in(
            &palette_input,
            window,
            |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    this.palette_selected = 0;
                    this.palette_scroll.scroll_to_item(0);
                    cx.notify();
                }
                InputEvent::PressEnter { .. } if this.is_palette_open() => {
                    this.defer_selected_palette_command(window, cx);
                }
                _ => {}
            },
        )
        .detach();
        cx.observe(&palette_input, |_, _, cx| cx.notify()).detach();
        let focus_timer_input = cx.new(|cx| {
            let mut state = InputState::new(window, cx).placeholder(ph("1 至 180", "1 to 180"));
            state.set_value("30", window, cx);
            state
        });
        cx.subscribe_in(
            &focus_timer_input,
            window,
            |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } if this.is_timer_picker_open() => {
                    let view = cx.weak_entity();
                    window.defer(cx, move |window, cx| {
                        if let Some(entity) = view.upgrade() {
                            entity.update(cx, |this, cx| {
                                this.act(Action::StartCustomFocusTimer, window, cx);
                            });
                        }
                    });
                }
                _ => {}
            },
        )
        .detach();
        cx.observe(&focus_timer_input, |_, _, cx| cx.notify())
            .detach();
        let fields: Vec<Entity<InputState>> = (0..13)
            .map(|_| cx.new(|cx| InputState::new(window, cx)))
            .collect();
        for field in fields.iter().take(6) {
            cx.observe(field, |_, _, cx| cx.notify()).detach();
        }
        let secrets = store.load_secrets();
        let tts_api_base_val = store.state.tts.api_base_url.clone();
        let tts_model_val = store.state.tts.model.clone();
        let tts_api_base_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder(ph(
                "可选独立语音服务地址（留空则复用 AI URL；如 http://127.0.0.1:8880/v1）",
                "Optional speech endpoint (blank reuses AI URL, e.g. http://127.0.0.1:8880/v1)",
            ));
            s.set_value(tts_api_base_val, window, cx);
            s
        });
        let tts_model_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder(ph(
                "语音模型名（默认 tts-1，本地 Kokoro 可填 kokoro）",
                "Voice model (default tts-1, or kokoro for local)",
            ));
            s.set_value(tts_model_val, window, cx);
            s
        });
        let ai_base_url_val = store.state.ai.base_url.clone();
        let ai_model_val = store.state.ai.model.clone();
        let ai_key_val = secrets.ai_api_key.clone();
        let ai_base_url_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder(ph(
                "Base URL 或完整接口（如 https://your-api/v1 或 http://127.0.0.1:11434/v1）",
                "Base URL or endpoint (e.g. https://your-api/v1 or http://127.0.0.1:11434/v1)",
            ));
            s.set_value(ai_base_url_val, window, cx);
            s
        });
        let ai_model_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder(ph(
                "例如 deepseek-chat 或 qwen2.5:7b",
                "e.g. gpt-4o-mini or qwen2.5:7b",
            ));
            s.set_value(ai_model_val, window, cx);
            s
        });
        let ai_key_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder(ph(
                "API Key（本地 Ollama/LM Studio 无需填写）",
                "API key (optional for local Ollama / LM Studio)",
            ));
            s.set_value(ai_key_val, window, cx);
            s.set_masked(true, window, cx);
            s
        });
        let sync_owner_val = store.state.sync.github_owner.clone();
        let sync_repo_val = store.state.sync.github_repo.clone();
        let sync_branch_val = store.state.sync.github_branch.clone();
        let sync_api_val = store.state.sync.github_api_base.clone();
        let sync_token_val = secrets.github_token.clone();
        let sync_passphrase_val = secrets.sync_passphrase.clone();
        let sync_owner_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx)
                .placeholder(ph("你的 GitHub 用户名", "Your GitHub username"));
            s.set_value(sync_owner_val, window, cx);
            s
        });
        let sync_repo_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder(ph(
                "私有同步仓库名（如 glow-reading-sync）",
                "Private sync repository (e.g. glow-reading-sync)",
            ));
            s.set_value(sync_repo_val, window, cx);
            s
        });
        let sync_branch_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder(ph("默认 main", "Default: main"));
            s.set_value(sync_branch_val, window, cx);
            s
        });
        let sync_api_base_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder(ph(
                "默认 https://api.github.com",
                "Default: https://api.github.com",
            ));
            s.set_value(sync_api_val, window, cx);
            s
        });
        let sync_token_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder(ph(
                "GitHub Personal Access Token（仅存本机）",
                "GitHub Personal Access Token (stored locally only)",
            ));
            s.set_value(sync_token_val, window, cx);
            s.set_masked(true, window, cx);
            s
        });
        let sync_passphrase_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder(ph(
                "零知识端到端加密密钥（至少 6 位，或点击右侧生成恢复密钥）",
                "Zero-knowledge E2EE passphrase (6+ chars, or click Generate)",
            ));
            s.set_value(sync_passphrase_val, window, cx);
            s.set_masked(true, window, cx);
            s
        });
        cx.observe(&sync_passphrase_input, |_, _, cx| cx.notify())
            .detach();
        let radio_search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ph(
                "输入电台名或关键词，如 lofi、jazz、piano、sleep…",
                "Filter stations by name or style: lofi, jazz, piano, sleep...",
            ))
        });
        cx.subscribe_in(
            &radio_search_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) && this.is_radio_drawer_open() {
                    this.act(Action::RadioSearchSubmit, window, cx);
                }
            },
        )
        .detach();
        let radio_custom_name_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ph(
                "自定义电台名称（如：雨夜东京爵士）",
                "Custom station name (e.g. Rainy Night Jazz)",
            ))
        });
        let radio_custom_url_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ph(
                "音频流地址（https://...mp3 或 .ogg）",
                "Audio stream URL (https://...mp3 or .ogg)",
            ))
        });
        let book_meta_title_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(ph("书名", "Title")));
        let book_meta_author_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(ph("作者", "Author")));
        let book_meta_tags_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ph(
                "书单标签（逗号分隔，如：睡前, 散文）",
                "Tags separated by commas (e.g. bedtime, essays)",
            ))
        });
        let opds_name_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ph(
                "书源名称（如：Calibre 书房）",
                "Catalog name (e.g. Calibre Study)",
            ))
        });
        let opds_url_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ph(
                "OPDS 1.2 地址（https://.../opds）",
                "OPDS 1.2 URL (https://.../opds)",
            ))
        });
        let clip_url_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ph(
                "粘贴长文网页 URL（https://...），自动去噪提纯为微光书页",
                "Paste an article URL (https://...) to clip as a clean book page",
            ))
        });
        cx.subscribe_in(
            &clip_url_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. })
                    && this.page == Page::Shelf
                    && this.shelf_tab == ShelfTab::SlowRead
                {
                    this.act(Action::ClipWebUrl(false), window, cx);
                }
            },
        )
        .detach();
        let rss_name_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ph(
                "订阅名称（如：林间周刊 / 个人博客）",
                "Feed name (e.g. Weekly Essays / Blog)",
            ))
        });
        let rss_url_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ph(
                "RSS / Atom 订阅地址（https://.../rss.xml）",
                "RSS / Atom feed URL (https://.../rss.xml)",
            ))
        });
        cx.subscribe_in(
            &radio_custom_url_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) && this.is_radio_drawer_open() {
                    this.act(Action::RadioAddCustomStream, window, cx);
                }
            },
        )
        .detach();
        let initial_radio_mhz = {
            let stations = radio::all_stations(&store.state.radio.custom_stations);
            radio::station_by_id(&stations, &store.state.radio.current_station_id).frequency_mhz
        };
        #[cfg(feature = "smoke-test")]
        let smoke = std::env::args().any(|a| a == "--smoke-test");
        let available_fonts = cx.text_system().all_font_names();
        let editorial_candidates: &[&str] = if cfg!(target_os = "windows") {
            &[
                "LXGW WenKai",
                "Source Han Serif SC",
                "Noto Serif SC",
                "STZhongsong",
                "FangSong",
                "Microsoft YaHei UI",
            ]
        } else if cfg!(target_os = "macos") {
            &[
                "LXGW WenKai",
                "Source Han Serif SC",
                "Noto Serif SC",
                "Songti SC",
                "PingFang SC",
            ]
        } else {
            &[
                "LXGW WenKai",
                "Source Han Serif SC",
                "Noto Serif SC",
                "Noto Serif CJK SC",
                "Noto Sans CJK SC",
            ]
        };
        let editorial_fallback = if cfg!(target_os = "windows") {
            "FangSong"
        } else if cfg!(target_os = "macos") {
            "Songti SC"
        } else {
            "Noto Serif CJK SC"
        };
        let editorial_font_family: SharedString = editorial_candidates
            .iter()
            .find(|name| available_fonts.iter().any(|f| f.eq_ignore_ascii_case(name)))
            .copied()
            .unwrap_or(editorial_fallback)
            .into();
        let app = Self {
            store,
            page: Page::Shelf,
            webview: None,
            session: String::new(),
            active_book: None,
            request: 0,
            last_event: 0,
            rx: None,
            opened: false,
            last_sent_reader_config: None,
            #[cfg(all(test, feature = "ui-test"))]
            sent_commands: vec![],
            #[cfg(all(test, feature = "ui-test"))]
            motion_frame_requests: 0,
            toc: vec![],
            drawer: String::new(),
            focus_mode: false,
            zen_reveal_top: false,
            zen_reveal_bottom: false,
            zen_revealed_at: None,
            search_input,
            search_results: vec![],
            searching: false,
            active_search_id: 0,
            echo: None,
            echo_input: String::new(),
            echo_cfi: String::new(),
            echo_saved: false,
            echo_ai_rx: None,
            echo_ai_worker: mood::generate_passage,
            echo_memories: vec![],
            highlight_note_target: None,
            highlight_note_input,
            mood_reply: None,
            mood_rx: None,
            mood_unsaved: None,
            mood_worker: mood::generate,
            mood_scroll: ScrollHandle::new(),
            journal_breathing_open: false,
            mood: "疲惫".into(),
            mood_input,
            breathing_started: None,
            focus_timer_started: None,
            focus_timer_total_secs: 25 * 60,
            last_focus_timer_sec: None,
            focus_timer_input,
            focus_timer_with_audio: false,
            shelf_search,
            shelf_filter: ShelfFilter::All,
            shelf_tab: ShelfTab::Library,
            shelf_mood_pick: String::new(),
            shelf_excerpt_cache: None,
            catalog_category: "全部".into(),
            editing_book_id: None,
            book_meta_title_input,
            book_meta_author_input,
            book_meta_tags_input,
            opds_name_input,
            opds_url_input,
            opds_active_title: String::new(),
            opds_active_url: String::new(),
            opds_entries: vec![],
            opds_fetch_rx: None,
            opds_import_rx: None,
            clip_url_input,
            clip_rx: None,
            rss_name_input,
            rss_url_input,
            rss_active_title: String::new(),
            rss_items: vec![],
            rss_selected: HashSet::new(),
            rss_fetch_rx: None,
            onboarding_step: 0,
            reunion_dismissed: false,
            footnote_term: String::new(),
            footnote_dict: None,
            footnote_ai_reply: None,
            footnote_ai_rx: None,
            completion_draft_letter: String::new(),
            completion_letter_rx: None,
            rediscovery_offset: 0,
            journal_search,
            journal_filter: JournalFilter::All,
            palette_selected: 0,
            palette_scroll: ScrollHandle::new(),
            palette_input,
            active_modal: None,
            modal_error: None,
            settings_tab: SettingsTab::Spaces,
            reader_sidebar_open: false,
            sidebar_collapsed: false,
            ambient_popover_tab: 0,
            page_transition_at: Instant::now() - Duration::from_secs(1),
            drawer_opened_at: Instant::now() - Duration::from_secs(1),
            error: None,
            notice: None,
            notice_set_at: None,
            focus: cx.focus_handle(),
            draft: None,
            theme_draft_baseline: None,
            theme_editor_confirm_discard: false,
            preview: None,
            fields,
            active_slider_drag: None,
            slider_bounds: (0..SliderTarget::COUNT)
                .map(|_| Arc::new(Mutex::new(None)))
                .collect(),
            slider_focuses: (0..SliderTarget::COUNT)
                .map(|_| cx.focus_handle())
                .collect(),
            spoilers: HashSet::new(),
            audio: None,
            fading_audio: vec![],
            chime_audio: None,
            dirty: false,
            last_save: Instant::now(),
            reader_load_started: None,
            reader_retry_used: false,
            #[cfg(feature = "smoke-test")]
            smoke,
            #[cfg(feature = "smoke-test")]
            smoke_step: 0,
            #[cfg(feature = "smoke-test")]
            smoke_global_started: Instant::now(),
            #[cfg(feature = "smoke-test")]
            smoke_step_started: Instant::now(),
            #[cfg(feature = "smoke-test")]
            smoke_render_count: 0,
            #[cfg(feature = "smoke-test")]
            smoke_target_render: 0,
            #[cfg(feature = "smoke-test")]
            smoke_location_seq: 0,
            #[cfg(feature = "smoke-test")]
            smoke_target_location_seq: 0,
            #[cfg(feature = "smoke-test")]
            smoke_narrow_reflow_cfi: String::new(),
            #[cfg(feature = "smoke-test")]
            smoke_expected_mode: String::new(),
            #[cfg(feature = "smoke-test")]
            smoke_verified_wide_reflow: false,
            #[cfg(feature = "smoke-test")]
            smoke_verified_narrow_reflow: false,
            #[cfg(feature = "smoke-test")]
            smoke_wide_used_focus: false,
            #[cfg(feature = "smoke-test")]
            smoke_restore_probe: Arc::new(Mutex::new(None)),
            #[cfg(feature = "smoke-test")]
            smoke_last_reader_error: None,
            busy: false,
            editorial_font_family,
            motion: MotionEngine::new(),
            frame_scheduled: false,
            companion_tab: 0,
            companion_selected_char: 0,
            companion_rx: None,
            tts_player: None,
            tts_status: tts::TtsStatus::default(),
            tts_ducking_applied: false,
            tts_last_synced_segment: None,
            tts_api_base_input,
            tts_model_input,
            ai_base_url_input,
            ai_model_input,
            ai_key_input,
            ai_test_rx: None,
            discovered_ai_models: vec![],
            sync_owner_input,
            sync_repo_input,
            sync_branch_input,
            sync_api_base_input,
            sync_token_input,
            sync_passphrase_input,
            health_report: None,
            last_diagnostics_note: None,
            update_rx: None,
            update_outcome: None,
            update_note: None,
            sync_rx: None,
            sync_test_rx: None,
            #[cfg(any(test, feature = "smoke-test"))]
            custom_mood_worker_override: false,
            #[cfg(all(test, feature = "ui-test"))]
            rendered_button_ids: std::cell::RefCell::new(Vec::new()),
            radio_player: None,
            radio_status: radio::RadioStatus::default(),
            radio_audio_level: 0.0,
            radio_breathe_started: Instant::now(),
            radio_pure_glow: false,
            radio_hide_sidebar: true,
            radio_visual_mode: 0,
            radio_vinyl_angle: 0.0,
            radio_vinyl_vel: 0.0,
            radio_tonearm_pos: 0.0,
            radio_dial_display_mhz: initial_radio_mhz,
            radio_dial_dragging: false,
            radio_drag_mhz: None,
            radio_dial_bounds: Arc::new(Mutex::new(None)),
            radio_vol_dragging: false,
            radio_vol_bounds: Arc::new(Mutex::new(None)),
            radio_cover_cache: Arc::new(Mutex::new(prism::VinylCoverCache::new())),
            radio_last_motion_at: Instant::now(),
            radio_last_wheel_at: Instant::now() - Duration::from_secs(1),
            radio_toast_at: None,
            radio_drawer_tab: 0,
            radio_only_favorites: false,
            radio_sleep_started: None,
            radio_sleep_total_secs: 30 * 60,
            last_radio_sleep_sec: None,
            radio_search_input,
            radio_search_rx: None,
            radio_search_results: vec![],
            radio_custom_name_input,
            radio_custom_url_input,
            radio_webview: None,
            radio_webview_creating: false,
            radio_webview_ready: false,
            radio_webview_failed: false,
            radio_webview_was_visible: false,
            radio_session: String::new(),
            radio_request: 0,
            radio_last_event: 0,
            radio_rx: None,
            radio_state_rev: 0,
            last_sent_radio_state: None,
            radio_telemetry_loop_started: false,
            radio_telemetry_in_flight: Arc::new(AtomicBool::new(false)),
            radio_telemetry_sent_at_ms: Arc::new(AtomicU64::new(0)),
            radio_telemetry_epoch: Instant::now(),
            radio_scatter_until: None,
            radio_tune_debounce_until: None,
            radio_pending_tune_mhz: None,
            #[cfg(all(test, feature = "ui-test"))]
            sent_radio_commands: vec![],
            #[cfg(all(test, feature = "ui-test"))]
            radio_boot_stage_rendered: std::cell::Cell::new(false),
        };
        Self::gc_radio_bg(
            &app.store.root,
            app.store.state.radio.custom_bg_file.as_deref(),
        );
        app.install_native_theme(cx);
        window.focus(&app.focus, cx);
        if !cfg!(test) {
            // Pre-warm the Radio WebView stage shortly after launch so that the very first
            // click on 电台 lands on the new stage instead of a boot screen (or the legacy page).
            let warm_handle = window.window_handle();
            let warm_view = cx.weak_entity();
            cx.spawn(async move |_, cx| {
                futures_timer::Delay::new(Duration::from_millis(900)).await;
                let Some(view) = warm_view.upgrade() else {
                    return;
                };
                let _ = warm_handle.update(cx, |_, window, cx| {
                    view.update(cx, |app, cx| app.ensure_radio_webview(window, cx));
                });
            })
            .detach();
            let window_handle = window.window_handle();
            let view = cx.weak_entity();
            cx.spawn(async move |_, cx| {
                loop {
                    futures_timer::Delay::new(Duration::from_millis(80)).await;
                    let Some(view) = view.upgrade() else {
                        break;
                    };
                    let _ = window_handle.update(cx, |_, window, cx| {
                        view.update(cx, |app, cx| app.tick(window, cx));
                    });
                }
            })
            .detach();
        }
        app
    }
    pub(super) fn is_smoke(&self) -> bool {
        #[cfg(feature = "smoke-test")]
        {
            self.smoke
        }
        #[cfg(not(feature = "smoke-test"))]
        {
            false
        }
    }
    pub(super) fn is_custom_mood_worker(&self) -> bool {
        #[cfg(any(test, feature = "smoke-test"))]
        {
            self.custom_mood_worker_override
        }
        #[cfg(not(any(test, feature = "smoke-test")))]
        {
            false
        }
    }
    fn theme(&self) -> &ReadingTheme {
        self.preview.as_ref().unwrap_or(&self.store.state.theme)
    }
    fn locale(&self) -> i18n::Locale {
        i18n::Locale::from_code(&self.store.state.locale)
    }
    fn tr<'a>(&self, zh: &'a str, en: &'a str) -> &'a str {
        i18n::pick(self.locale(), zh, en)
    }
    fn display_font(&self) -> SharedString {
        if self.theme().font_asset.is_some() {
            return self.theme().font.clone().into();
        }
        // Use crisp native screen sans for UI & card titles to prevent blurry CJK strokes on Windows
        self.ui_font()
    }
    fn editorial_font(&self) -> SharedString {
        if self.theme().font_asset.is_some() {
            return self.theme().font.clone().into();
        }
        self.editorial_font_family.clone()
    }
    fn ui_font(&self) -> SharedString {
        if cfg!(target_os = "windows") {
            "Microsoft YaHei UI".into()
        } else if cfg!(target_os = "macos") {
            "PingFang SC".into()
        } else {
            "Noto Sans CJK SC".into()
        }
    }
    fn install_native_theme(&self, cx: &mut App) {
        let t = self.theme();
        let dark = self.is_dark();
        if let Some(font) = &t.font_asset
            && let Ok(bytes) = fs::read(self.store.root.join("themes").join(&t.id).join(font))
        {
            let _ = cx
                .text_system()
                .add_fonts(vec![std::borrow::Cow::Owned(bytes)]);
        }
        KitTheme::change(
            if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            None,
            cx,
        );
        let accent_hex = hex(&t.accent);
        let danger_hex = self.danger_hex();
        let input_border_hex = self.input_border_hex();
        let primary_base: Hsla = rgb(accent_hex).into();
        let primary_hover: Hsla = shift_rgb(accent_hex, if dark { 0.08 } else { -0.07 }).into();
        let primary_active: Hsla = shift_rgb(accent_hex, if dark { -0.08 } else { -0.14 }).into();
        let danger_base: Hsla = rgb(danger_hex).into();
        let danger_hover: Hsla = shift_rgb(danger_hex, if dark { 0.08 } else { -0.08 }).into();
        let danger_active: Hsla = shift_rgb(danger_hex, if dark { -0.08 } else { -0.14 }).into();
        let kit = KitTheme::global_mut(cx);
        kit.colors.background = rgb(hex(&t.paper)).into();
        kit.colors.foreground = rgb(hex(&t.text)).into();
        kit.colors.border = rgb(input_border_hex).into();
        kit.colors.input = rgb(input_border_hex).into();
        kit.colors.ring = primary_base;
        kit.colors.primary = primary_base;
        kit.colors.primary_foreground = rgb(hex(&t.paper)).into();
        kit.colors.danger = danger_base;
        kit.colors.danger_hover = danger_hover;
        kit.colors.danger_active = danger_active;
        kit.colors.danger_foreground = rgb(hex(&t.paper)).into();
        kit.colors.button_primary = primary_base;
        kit.colors.button_primary_foreground = kit.colors.primary_foreground;
        kit.tokens.button_primary = primary_base.into();
        kit.tokens.button_primary_hover = primary_hover.into();
        kit.tokens.button_primary_active = primary_active.into();
        kit.colors.button_foreground = rgb(hex(&t.text)).into();
        kit.colors.muted_foreground = rgb(hex(&t.muted)).into();
        kit.colors.accent = rgb(hex(&t.background)).into();
        kit.colors.accent_foreground = rgb(hex(&t.text)).into();
        kit.radius = px(10.);
        kit.font_size = px(TEXT_BODY);
    }
    fn save(&mut self) {
        if let Err(e) = self.store.save() {
            self.error = Some(e.to_string());
        } else {
            self.dirty = false;
            self.last_save = Instant::now();
        }
    }
    fn send(&mut self, command: BridgeCommand, cx: &App) {
        #[cfg(all(test, feature = "ui-test"))]
        self.sent_commands.push(command.clone());
        self.request += 1;
        let envelope = BridgeCommandEnvelope {
            version: BRIDGE_PROTOCOL_VERSION,
            session: self.session.clone(),
            request_id: self.request,
            command,
        };
        let en = self.locale().is_english();
        let payload = match serde_json::to_string(&envelope) {
            Ok(payload) => payload,
            Err(e) => {
                self.error = Some(if en {
                    format!("Failed to encode reader command: {e}")
                } else {
                    format!("阅读消息编码失败：{e}")
                });
                return;
            }
        };
        if let Some(view) = &self.webview {
            let script = format!("window.glowReceive({});", payload);
            if let Err(e) = view.read(cx).raw().evaluate_script(&script) {
                self.error = Some(if en {
                    format!("Reader message could not be delivered: {e}")
                } else {
                    format!("阅读消息未送达：{e}")
                });
            }
        }
    }
    pub(super) fn sync_input_placeholders(&self, window: &mut Window, cx: &mut Context<Self>) {
        let en = self.locale().is_english();
        let ph = |zh: &'static str, en_text: &'static str| -> &'static str {
            if en { en_text } else { zh }
        };
        self.mood_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "想说的话，可以写在这里（选填）",
                    "Write what is on your mind (optional)",
                ),
                window,
                cx,
            );
        });
        self.highlight_note_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "写下读到这一句时的想法（最多 1000 字）",
                    "Write a margin note for this passage (max 1000 chars)",
                ),
                window,
                cx,
            );
        });
        self.search_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "搜索书名、人物或书中一句话",
                    "Search chapter, character, or phrase in book",
                ),
                window,
                cx,
            );
        });
        self.shelf_search.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "按书名或作者筛选藏书…",
                    "Filter library by title or author...",
                ),
                window,
                cx,
            );
        });
        self.journal_search.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "检索日记中的句子、心情或回响…",
                    "Search journal reflections, moods, or quotes...",
                ),
                window,
                cx,
            );
        });
        self.palette_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "输入指令：切主题、开声景、呼吸放松、静读、导出…",
                    "Type a command: theme, soundscape, timer, focus, export...",
                ),
                window,
                cx,
            );
        });
        self.focus_timer_input.update(cx, |s, cx| {
            s.set_placeholder(ph("1 至 180", "1 to 180"), window, cx);
        });
        self.tts_api_base_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "可选独立语音服务地址（留空则复用 AI URL；如 http://127.0.0.1:8880/v1）",
                    "Optional speech endpoint (blank reuses AI URL, e.g. http://127.0.0.1:8880/v1)",
                ),
                window,
                cx,
            );
        });
        self.tts_model_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "语音模型名（默认 tts-1，本地 Kokoro 可填 kokoro）",
                    "Voice model (default tts-1, or kokoro for local)",
                ),
                window,
                cx,
            );
        });
        self.ai_base_url_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "Base URL 或完整接口（如 https://your-api/v1 或 http://127.0.0.1:11434/v1）",
                    "Base URL or endpoint (e.g. https://your-api/v1 or http://127.0.0.1:11434/v1)",
                ),
                window,
                cx,
            );
        });
        self.ai_model_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "例如 deepseek-chat 或 qwen2.5:7b",
                    "e.g. gpt-4o-mini or qwen2.5:7b",
                ),
                window,
                cx,
            );
        });
        self.ai_key_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "API Key（本地 Ollama/LM Studio 无需填写）",
                    "API key (optional for local Ollama / LM Studio)",
                ),
                window,
                cx,
            );
        });
        self.sync_owner_input.update(cx, |s, cx| {
            s.set_placeholder(ph("你的 GitHub 用户名", "Your GitHub username"), window, cx);
        });
        self.sync_repo_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "私有同步仓库名（如 glow-reading-sync）",
                    "Private sync repository (e.g. glow-reading-sync)",
                ),
                window,
                cx,
            );
        });
        self.sync_branch_input.update(cx, |s, cx| {
            s.set_placeholder(ph("默认 main", "Default: main"), window, cx);
        });
        self.sync_api_base_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "默认 https://api.github.com",
                    "Default: https://api.github.com",
                ),
                window,
                cx,
            );
        });
        self.sync_token_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "GitHub Personal Access Token（仅存本机）",
                    "GitHub Personal Access Token (stored locally only)",
                ),
                window,
                cx,
            );
        });
        self.sync_passphrase_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "零知识端到端加密密钥（至少 6 位，或点击右侧生成恢复密钥）",
                    "Zero-knowledge E2EE passphrase (6+ chars, or click Generate)",
                ),
                window,
                cx,
            );
        });
        self.radio_search_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "输入电台名或关键词，如 lofi、jazz、piano、sleep…",
                    "Filter stations by name or style: lofi, jazz, piano, sleep...",
                ),
                window,
                cx,
            );
        });
        self.radio_custom_name_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "自定义电台名称（如：雨夜东京爵士）",
                    "Custom station name (e.g. Rainy Night Jazz)",
                ),
                window,
                cx,
            );
        });
        self.radio_custom_url_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "音频流地址（https://...mp3 或 .ogg）",
                    "Audio stream URL (https://...mp3 or .ogg)",
                ),
                window,
                cx,
            );
        });
        self.book_meta_title_input.update(cx, |s, cx| {
            s.set_placeholder(ph("书名", "Title"), window, cx);
        });
        self.book_meta_author_input.update(cx, |s, cx| {
            s.set_placeholder(ph("作者", "Author"), window, cx);
        });
        self.book_meta_tags_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "书单标签（逗号分隔，如：睡前, 散文）",
                    "Tags separated by commas (e.g. bedtime, essays)",
                ),
                window,
                cx,
            );
        });
        self.opds_name_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "书源名称（如：Calibre 书房）",
                    "Catalog name (e.g. Calibre Study)",
                ),
                window,
                cx,
            );
        });
        self.opds_url_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "OPDS 1.2 地址（https://.../opds）",
                    "OPDS 1.2 URL (https://.../opds)",
                ),
                window,
                cx,
            );
        });
        self.clip_url_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "粘贴长文网页 URL（https://...），自动去噪提纯为微光书页",
                    "Paste an article URL (https://...) to clip as a clean book page",
                ),
                window,
                cx,
            );
        });
        self.rss_name_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "订阅名称（如：林间周刊 / 个人博客）",
                    "Feed name (e.g. Weekly Essays / Blog)",
                ),
                window,
                cx,
            );
        });
        self.rss_url_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "RSS / Atom 订阅地址（https://.../rss.xml）",
                    "RSS / Atom feed URL (https://.../rss.xml)",
                ),
                window,
                cx,
            );
        });
    }
    fn bridge_theme(&self) -> BridgeTheme {
        let t = self.theme();
        let book_title = self
            .store
            .state
            .books
            .iter()
            .find(|b| Some(&b.id) == self.active_book.as_ref())
            .map(|b| b.title.clone());
        BridgeTheme {
            id: Some(t.id.clone()),
            paper: t.paper.clone(),
            text: t.text.clone(),
            accent: t.accent.clone(),
            font: t.font.clone(),
            font_size: self.store.state.reader_font_size.unwrap_or(t.font_size),
            line_height: self.store.state.reader_line_height.unwrap_or(t.line_height),
            width: self.store.state.reader_width.unwrap_or(t.width),
            font_url: t
                .font_asset
                .as_ref()
                .map(|font| format!("{}/theme/{}/{}", platform::origin(), t.id, font)),
            reduced_motion: t.reduced_motion,
            warm_filter: Some(self.effective_warm_filter()),
            locale: Some(self.locale().code().into()),
            focus_mode: Some(self.focus_mode),
            book_title,
        }
    }
    fn active_soundscape_preset(&self) -> SoundscapePreset {
        self.store
            .state
            .soundscape_preset
            .as_deref()
            .and_then(SoundscapePreset::from_id)
            .unwrap_or_else(|| SoundscapePreset::for_theme(&self.theme().id))
    }
    fn stop_audio_smoothly(&mut self) {
        if let Some((stream, sink, handle)) = self.audio.take() {
            if let Some(handle) = handle {
                handle.trigger_fade_out();
                self.fading_audio.retain(|(_, s)| !s.empty());
                if self.fading_audio.len() >= 3 {
                    self.fading_audio.remove(0);
                }
                self.fading_audio.push((stream, sink));
            } else {
                sink.set_volume(0.0);
                sink.stop();
            }
        }
    }
    fn active_soundscape_mix(&self) -> SoundscapeMix {
        let mix = self.store.state.soundscape_mix.clamped();
        if mix.is_silent() {
            SoundscapeMix::from_single(self.active_soundscape_preset().id())
        } else {
            mix
        }
    }
    fn start_audio(&mut self, prefer_preset: bool) -> anyhow::Result<String> {
        let vol = self.theme().volume.clamp(0.05, 1.0);
        if !prefer_preset && let Some(path) = &self.theme().audio {
            let source = rodio::Decoder::new(std::io::BufReader::new(fs::File::open(
                self.store
                    .root
                    .join("themes")
                    .join(&self.theme().id)
                    .join(path),
            )?))?;
            let (stream, handle) =
                crate::soundscape::try_default_output_stream().map_err(|_| {
                    anyhow::anyhow!(
                        "{}",
                        self.tr(
                            "未检测到可用的音频输出设备",
                            "No audio output device detected"
                        )
                    )
                })?;
            let sink = rodio::Sink::try_new(&handle)?;
            sink.set_volume(vol);
            sink.append(source.repeat_infinite());
            self.stop_audio_smoothly();
            self.audio = Some((stream, sink, None));
            return Ok(self.tr("自定义环境音", "Custom Soundscape").into());
        }
        let mix = self.active_soundscape_mix();
        let label = if self.locale().is_english() {
            SoundscapePreset::from_id(self.active_soundscape_preset().id())
                .filter(|_| !mix.is_silent())
                .map(|p| p.label_for(true).to_owned())
                .unwrap_or_else(|| mix.summary_label())
        } else {
            mix.summary_label()
        };
        if let Some((_, sink, Some(handle))) = &self.audio {
            handle.apply_mix(&mix);
            handle.set_ducking(
                self.tts_status.active
                    && !self.tts_status.paused
                    && self.store.state.tts.duck_soundscape,
            );
            sink.set_volume(vol);
            return Ok(label);
        }
        let (stream, handle) = crate::soundscape::try_default_output_stream().map_err(|_| {
            anyhow::anyhow!(
                "{}",
                self.tr(
                    "未检测到可用的音频输出设备",
                    "No audio output device detected"
                )
            )
        })?;
        let sink = rodio::Sink::try_new(&handle)?;
        sink.set_volume(vol);
        let (src, stop_handle) = SoundscapeSource::with_mix_handle(&mix);
        if self.tts_status.active && !self.tts_status.paused && self.store.state.tts.duck_soundscape
        {
            stop_handle.set_ducking(true);
        }
        sink.append(src);
        self.stop_audio_smoothly();
        self.audio = Some((stream, sink, Some(stop_handle)));
        Ok(label)
    }
    fn play_chime(&mut self) {
        if let Ok((stream, handle)) = crate::soundscape::try_default_output_stream()
            && let Ok(sink) = rodio::Sink::try_new(&handle)
        {
            sink.set_volume((self.theme().volume * 1.1).clamp(0.32, 0.85));
            sink.append(ChimeSource::new());
            self.chime_audio = Some((stream, sink));
        }
    }
    fn pet_celebration_origin(&self, window: &Window) -> Point<Pixels> {
        let sz = window.viewport_size();
        let w = f32::from(sz.width).max(320.0);
        let h = f32::from(sz.height).max(240.0);
        match self.page {
            Page::Reader => point(px((w - 220.0).max(160.0)), px((h - 32.0).max(80.0))),
            Page::Journal => point(px(580.0_f32.min(w - 80.0)), px(150.0)),
            _ => point(px((w - 92.0).max(160.0)), px(44.0)),
        }
    }
    pub(super) fn is_sidebar_visible(&self) -> bool {
        match self.page {
            Page::Reader => !self.focus_mode && self.reader_sidebar_open,
            Page::Radio => !self.radio_pure_glow && !self.radio_hide_sidebar,
            _ => !self.sidebar_collapsed,
        }
    }
    pub(super) fn show_sidebar_edge_trigger(&self) -> bool {
        match self.page {
            Page::Reader => !self.focus_mode && !self.reader_sidebar_open,
            Page::Radio => false,
            _ => self.sidebar_collapsed,
        }
    }
    pub(super) fn current_study_resume_book(&self) -> Option<(usize, &glow_core::Book)> {
        let is_active_reading = |book: &glow_core::Book| {
            book.location.is_some()
                || book.effective_status() == "reading"
                || book.progress.is_some_and(|p| p > 0.0)
        };
        if let Some(last_id) = self.store.state.last_book.as_ref()
            && let Some((idx, book)) = self
                .store
                .state
                .books
                .iter()
                .enumerate()
                .find(|(_, b)| &b.id == last_id)
            && is_active_reading(book)
        {
            return Some((idx, book));
        }
        self.store
            .state
            .books
            .iter()
            .enumerate()
            .filter(|(_, b)| is_active_reading(b))
            .max_by(|(idx_a, a), (idx_b, b)| {
                a.updated_at
                    .as_deref()
                    .unwrap_or("")
                    .cmp(b.updated_at.as_deref().unwrap_or(""))
                    .then_with(|| idx_b.cmp(idx_a))
            })
    }
    fn ensure_shelf_resume_excerpt(&mut self) {
        let Some((_, book)) = self.current_study_resume_book() else {
            self.shelf_excerpt_cache = None;
            return;
        };
        let book_id = book.id.clone();
        let cfi = book.location.as_ref().map(|loc| loc.cfi.clone());
        let chapter = book.chapter.clone();
        let progress = book.progress.map(|p| p.clamp(0.0, 1.0));
        let permille = progress.map(|p| (p * 1000.0).round() as u32);
        if let Some(cached) = &self.shelf_excerpt_cache
            && cached.book_id == book_id
            && cached.cfi == cfi
            && cached.progress_permille == permille
        {
            return;
        }
        let epub_path = self
            .store
            .root
            .join("books")
            .join(&book_id)
            .join("book.epub");
        let excerpt = fs::read(epub_path)
            .ok()
            .and_then(|bytes| glow_core::book_context::extract_epub_chapters(&bytes).ok())
            .and_then(|chapters| {
                let target_idx = chapter
                    .as_deref()
                    .map(str::trim)
                    .filter(|c| !c.is_empty())
                    .and_then(|target| {
                        chapters.iter().position(|ch| {
                            ch.title == target
                                || ch.title.contains(target)
                                || target.contains(&ch.title)
                        })
                    })
                    .or_else(|| {
                        cfi.as_deref()
                            .and_then(glow_core::book_context::spine_index_from_cfi)
                            .filter(|&idx| idx < chapters.len())
                    })
                    .or_else(|| {
                        progress.map(|p| {
                            let idx =
                                ((chapters.len().saturating_sub(1)) as f32 * p).round() as usize;
                            idx.min(chapters.len().saturating_sub(1))
                        })
                    })
                    .unwrap_or(0);
                let ch = chapters.get(target_idx)?;
                let mut picked = Vec::new();
                for para in &ch.paragraphs {
                    let clean = para.trim();
                    if clean.is_empty() {
                        continue;
                    }
                    if picked.is_empty() && clean == ch.title.trim() && ch.paragraphs.len() > 1 {
                        continue;
                    }
                    picked.push(clean);
                    if picked.iter().map(|p| p.chars().count()).sum::<usize>() >= 120
                        || picked.len() >= 2
                    {
                        break;
                    }
                }
                let joined = picked.join(" ");
                let trimmed = joined.trim();
                if trimmed.is_empty() {
                    None
                } else if trimmed.chars().count() > 176 {
                    Some(format!(
                        "{}…",
                        trimmed.chars().take(176).collect::<String>().trim_end()
                    ))
                } else {
                    Some(trimmed.to_owned())
                }
            });
        self.shelf_excerpt_cache = Some(ShelfExcerptCache {
            book_id,
            cfi,
            progress_permille: permille,
            excerpt,
        });
    }
    fn is_narrow_reader(&self, window: &Window) -> bool {
        let chrome_w = if self.is_sidebar_visible() {
            184.
        } else if self.show_sidebar_edge_trigger() {
            36.
        } else {
            0.
        };
        f32::from(window.viewport_size().width) - chrome_w - 364. < 640.
    }
    fn is_palette_open(&self) -> bool {
        matches!(self.active_modal, Some(ActiveModal::CommandPalette))
    }
    fn is_timer_picker_open(&self) -> bool {
        matches!(self.active_modal, Some(ActiveModal::FocusTimer))
    }
    fn is_mixer_open(&self) -> bool {
        matches!(self.active_modal, Some(ActiveModal::SoundscapeMixer))
    }
    fn is_radio_drawer_open(&self) -> bool {
        matches!(self.active_modal, Some(ActiveModal::RadioDrawer))
    }
    fn is_shortcuts_open(&self) -> bool {
        matches!(self.active_modal, Some(ActiveModal::Shortcuts))
    }
    fn is_theme_popover_open(&self) -> bool {
        matches!(self.active_modal, Some(ActiveModal::ThemeSwitcher))
    }
    fn is_theme_editor_open(&self) -> bool {
        matches!(self.active_modal, Some(ActiveModal::ThemeEditor))
    }
    fn active_book_menu_id(&self) -> Option<&str> {
        match &self.active_modal {
            Some(ActiveModal::BookMenu(id)) => Some(id.as_str()),
            _ => None,
        }
    }
    fn active_completion_book_id(&self) -> Option<&str> {
        match &self.active_modal {
            Some(ActiveModal::Completion { book_id }) => Some(book_id.as_str()),
            _ => None,
        }
    }
    fn active_quote_card(&self) -> Option<&QuoteCardDraft> {
        match &self.active_modal {
            Some(ActiveModal::QuoteCard(draft)) => Some(draft),
            _ => None,
        }
    }
    fn active_quote_card_mut(&mut self) -> Option<&mut QuoteCardDraft> {
        match &mut self.active_modal {
            Some(ActiveModal::QuoteCard(draft)) => Some(draft),
            _ => None,
        }
    }
    #[cfg(all(test, feature = "ui-test"))]
    fn active_confirm(&self) -> Option<&ConfirmAction> {
        match &self.active_modal {
            Some(ActiveModal::Confirm(action)) => Some(action),
            _ => None,
        }
    }
    fn set_notice(&mut self, message: impl Into<String>) {
        self.notice = Some(message.into());
        self.notice_set_at = Some(Instant::now());
    }
    fn set_error(&mut self, message: impl Into<String>) {
        let msg = message.into();
        if self.active_modal.is_some() {
            self.modal_error = Some(msg.clone());
        }
        self.error = Some(msg);
    }
    fn open_modal(&mut self, modal: ActiveModal, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.active_modal, Some(ActiveModal::Completion { .. })) {
            self.completion_letter_rx = None;
        }
        if matches!(modal, ActiveModal::RadioDrawer) {
            self.radio_pure_glow = false;
        }
        self.modal_error = None;
        self.hide(cx);
        if self.radio_webview_was_visible {
            self.radio_webview_was_visible = false;
            if self.radio_webview_ready {
                self.send_radio(RadioBridgeCommand::SetActive { active: false }, cx);
            }
        }
        let focus_target = match &modal {
            ActiveModal::CommandPalette => {
                self.palette_selected = 0;
                self.palette_scroll.scroll_to_item(0);
                self.palette_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                Some(self.palette_input.read(cx).focus_handle(cx).clone())
            }
            ActiveModal::FocusTimer => {
                let cur = self.focus_timer_input.read(cx).value().trim().to_owned();
                if cur.parse::<u32>().is_err() {
                    let fallback = (self.focus_timer_total_secs / 60).clamp(1, 180);
                    self.focus_timer_input
                        .update(cx, |s, cx| s.set_value(fallback.to_string(), window, cx));
                }
                Some(self.focus_timer_input.read(cx).focus_handle(cx).clone())
            }
            _ => None,
        };
        self.active_modal = Some(modal);
        if let Some(target) = focus_target {
            window.focus(&target, cx);
        } else {
            window.focus(&self.focus, cx);
        }
    }
    pub(super) fn close_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.active_modal, Some(ActiveModal::Completion { .. })) {
            self.completion_letter_rx = None;
        }
        if let Some(modal_err) = self.modal_error.take()
            && self.error.as_deref() == Some(modal_err.as_str())
        {
            self.error = None;
        }
        self.active_modal = None;
        window.focus(&self.focus, cx);
    }
    pub(super) fn has_visible_companion(&self) -> bool {
        self.store.state.show_companions
            && self.store.state.privacy_seen
            && self.active_modal.is_none()
            && self.page == Page::Journal
    }
    pub(super) fn should_track_pointer(&self) -> bool {
        !self.theme().reduced_motion && self.has_visible_companion()
    }
    fn handle_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_theme_editor_open() {
            self.act(Action::RequestCloseThemeEditor, window, cx);
        } else if self.active_modal.is_some() {
            self.close_modal(window, cx);
            cx.notify();
        } else if self.editing_book_id.is_some() {
            self.editing_book_id = None;
            window.focus(&self.focus, cx);
            cx.notify();
        } else if self.highlight_note_target.is_some() {
            self.highlight_note_target = None;
            window.focus(&self.focus, cx);
            cx.notify();
        } else if !self.drawer.is_empty() {
            self.act(Action::CloseEcho, window, cx);
            window.focus(&self.focus, cx);
        } else if self.page == Page::Reader && self.reader_sidebar_open {
            self.reader_sidebar_open = false;
            window.focus(&self.focus, cx);
            cx.notify();
        } else if self.page == Page::Reader && self.focus_mode {
            self.act(Action::ExitFocus, window, cx);
        } else if self.page == Page::Radio && self.radio_pure_glow {
            self.radio_pure_glow = false;
            if self.radio_webview_ready {
                self.sync_radio_state_if_changed(cx);
            }
            cx.notify();
        } else if self.page == Page::Radio && self.radio_hide_sidebar {
            self.radio_hide_sidebar = false;
            if self.radio_webview_ready {
                self.sync_radio_state_if_changed(cx);
            }
            cx.notify();
        } else {
            self.act(Action::CloseEcho, window, cx);
        }
    }
    fn configure(&mut self, cx: &App) {
        let theme = self.bridge_theme();
        let mode = ReaderMode::from_state_str(&self.store.state.mode);
        self.last_sent_reader_config = Some((theme.clone(), mode));
        self.send(
            BridgeCommand::Configure {
                theme: Some(theme),
                mode: Some(mode),
            },
            cx,
        );
    }
    fn open(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        self.save();
        let book = self
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == id)
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "{}",
                    self.tr("书籍已不在书架中", "Book is no longer in your library")
                )
            })?;
        let bytes = fs::read(
            self.store
                .root
                .join("books")
                .join(&book.id)
                .join("book.epub"),
        )?;
        if let Some(view) = self.webview.take() {
            view.update(cx, |v, _| v.hide());
        }
        if self.page == Page::Radio {
            self.park_radio_webview(cx);
            self.radio_webview_was_visible = false;
            if self.radio_webview_ready {
                self.send_radio(RadioBridgeCommand::SetActive { active: false }, cx);
            }
        }
        let session = format!(
            "{}-{}",
            id,
            glow_core::model::now().replace([':', '.'], "-")
        );
        self.session = session.clone();
        let (tx, rx) = mpsc::sync_channel(128);
        #[cfg(all(target_os = "windows", not(test)))]
        {
            let raw_handle = wry::raw_window_handle::HasWindowHandle::window_handle(window)
                .map_err(|e| anyhow::anyhow!("阅读组件启动失败：{e}"))?
                .as_raw();
            let root = self.store.root.clone();
            let async_session = session.clone();
            self.webview = None;
            cx.spawn_in(window, async move |this, cx| {
                futures_timer::Delay::new(Duration::ZERO).await;
                let should_build = this
                    .read_with(cx, |app, _| {
                        app.session == async_session
                            && app.webview.is_none()
                            && app.active_book.is_some()
                    })
                    .unwrap_or(false);
                if !should_build {
                    return;
                }
                let built =
                    platform::build_reader_raw(raw_handle, async_session.clone(), bytes, root, tx);
                let _ = this.update_in(cx, |app, window, cx| {
                    if app.session != async_session || app.active_book.is_none() {
                        return;
                    }
                    match built {
                        Ok(raw_webview) => {
                            let view = cx.new(|cx| WebView::new(raw_webview, window, cx));
                            app.webview = Some(view);
                            cx.notify();
                        }
                        Err(err) => {
                            app.reader_load_started = None;
                            app.error = Some(err.to_string());
                            cx.notify();
                        }
                    }
                });
            })
            .detach();
        }
        #[cfg(any(not(target_os = "windows"), test))]
        {
            self.webview = Some(platform::create_reader(
                window,
                cx,
                session,
                bytes,
                self.store.root.clone(),
                tx,
            )?);
        }
        self.rx = Some(rx);
        self.request = 0;
        self.last_event = 0;
        self.opened = false;
        self.last_sent_reader_config = None;
        self.reader_load_started = Some(Instant::now());
        self.reader_retry_used = false;
        self.active_book = Some(id.into());
        self.page = Page::Reader;
        self.reader_sidebar_open = false;
        self.drawer.clear();
        self.search_results.clear();
        self.searching = false;
        self.echo = None;
        self.echo_input.clear();
        self.echo_cfi.clear();
        self.echo_saved = false;
        self.echo_ai_rx = None;
        self.echo_memories.clear();
        self.reunion_dismissed = false;
        self.footnote_term.clear();
        self.footnote_dict = None;
        self.footnote_ai_reply = None;
        self.footnote_ai_rx = None;
        self.tts_last_synced_segment = None;
        self.highlight_note_target = None;
        self.zen_reveal_top = false;
        self.zen_reveal_bottom = false;
        self.zen_revealed_at = None;
        self.toc.clear();
        self.search_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.store.state.last_book = Some(id.into());
        self.save();
        Ok(())
    }
}

impl Render for ReadingApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, feature = "ui-test"))]
        self.rendered_button_ids.borrow_mut().clear();
        #[cfg(feature = "smoke-test")]
        {
            self.smoke_render_count = self.smoke_render_count.wrapping_add(1);
        }
        let t = self.theme().clone();
        let dark = self.is_dark();
        let radio_wv_visible = self.is_radio_webview_visible();
        let radio_wv_ready_visible = self.is_radio_webview_ready_visible();
        let radio_live_on_stage = !radio_wv_ready_visible
            && self.page == Page::Radio
            && ((self.radio_status.playing && !self.radio_status.paused)
                || self.store.state.radio.lamp_mode == "breathe_478");
        let tts_meter_visible = self.page == Page::Reader
            && self.drawer == "tts"
            && self.tts_status.active
            && !self.tts_status.paused
            && !self.tts_status.loading;
        let breathing_visible = self.page == Page::Journal && self.breathing_started.is_some();
        let focus_vial_visible = matches!(self.active_modal, Some(ActiveModal::FocusTimer))
            && self.focus_timer_started.is_some();
        let continuous_flow = !t.reduced_motion
            && (radio_live_on_stage
                || tts_meter_visible
                || breathing_visible
                || focus_vial_visible);
        let track_pointer = self.should_track_pointer();
        let page_fade_progress = if t.reduced_motion || cfg!(test) || self.is_smoke() {
            1.0
        } else {
            let elapsed = self.page_transition_at.elapsed().as_secs_f32();
            let raw = (elapsed / 0.16).clamp(0.0, 1.0);
            1.0 - (1.0 - raw).powi(3)
        };
        let drawer_fade_progress = if t.reduced_motion || cfg!(test) || self.is_smoke() {
            1.0
        } else {
            let elapsed = self.drawer_opened_at.elapsed().as_secs_f32();
            let raw = (elapsed / 0.15).clamp(0.0, 1.0);
            1.0 - (1.0 - raw).powi(3)
        };
        let transition_active = !t.reduced_motion
            && !cfg!(test)
            && !self.is_smoke()
            && (page_fade_progress < 0.999 || drawer_fade_progress < 0.999);
        let needs_frame = self
            .motion
            .step(t.reduced_motion, continuous_flow, track_pointer);
        let radio_needs_frame = self.step_radio_motion(t.reduced_motion);
        if needs_frame || radio_needs_frame || transition_active {
            self.schedule_motion_frame(window, cx);
        }
        let snap = self.motion_snapshot();
        let narrow = self.is_narrow_reader(window);
        let visible = self.page == Page::Reader
            && !self.busy
            && self.active_modal.is_none()
            && self.store.state.privacy_seen
            && (self.drawer.is_empty() || !narrow || self.drawer == "type");
        if let Some(view) = &self.webview {
            if visible {
                view.update(cx, |v, _| v.show());
            } else {
                view.update(cx, |v, _| v.hide());
            }
        }
        if self.radio_webview_was_visible != radio_wv_visible {
            self.radio_webview_was_visible = radio_wv_visible;
            if radio_wv_ready_visible {
                // Only reveal the child WebView once its page is ready: until then the new
                // boot stage stays on screen instead of a blank WebView background.
                if let Some(view) = &self.radio_webview {
                    view.update(cx, |v, _| v.show());
                    let _ = view.read(cx).raw().focus();
                }
            } else {
                self.park_radio_webview(cx);
            }
            if self.radio_webview_ready {
                self.send_radio(
                    RadioBridgeCommand::SetActive {
                        active: radio_wv_visible,
                    },
                    cx,
                );
            }
        } else if !radio_wv_visible {
            self.park_radio_webview(cx);
        }
        if self.page == Page::Shelf && self.shelf_tab == ShelfTab::Library {
            self.ensure_shelf_resume_excerpt();
        }
        let page = match self.page {
            Page::Shelf => self.shelf(window, cx),
            Page::Reader => self.reader(window, cx),
            Page::Radio => self.radio_page(window, cx),
            Page::Journal => self.journal(cx),
            Page::Themes => self.theme_page(cx),
        };
        let main = v_flex().flex_1().h_full().min_w_0().child(
            div()
                .flex_1()
                .min_h_0()
                .opacity(if self.page == Page::Reader {
                    1.0
                } else {
                    0.82 + 0.18 * page_fade_progress
                })
                .child(page),
        );
        let mut root = h_flex()
            .relative()
            .id("glow-app")
            .key_context("GlowReading")
            .track_focus(&self.focus)
            .size_full()
            .bg(rgb(hex(&t.background)))
            .text_color(rgb(hex(&t.text)))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                let reduced = this.theme().reduced_motion;
                let mut should_notify = false;
                if this.radio_dial_dragging {
                    if event.pressed_button == Some(MouseButton::Left) {
                        this.update_radio_dial_drag(event.position, window, cx);
                    } else {
                        this.finish_radio_dial_drag(window, cx);
                    }
                    should_notify = true;
                }
                if this.radio_vol_dragging {
                    if event.pressed_button == Some(MouseButton::Left) {
                        this.update_radio_vol_drag(event.position, window, cx);
                    } else {
                        this.finish_radio_vol_drag(cx);
                    }
                    should_notify = true;
                }
                if this.active_slider_drag.is_some() {
                    if event.pressed_button == Some(MouseButton::Left) {
                        this.update_slider_drag(event.position, window, cx);
                    } else {
                        this.finish_slider_drag(window, cx);
                    }
                    should_notify = true;
                }
                let track_pointer = this.should_track_pointer();
                if track_pointer {
                    this.motion.on_mouse_move(event.position, reduced, false);
                    this.schedule_motion_frame(window, cx);
                    should_notify = true;
                }
                if should_notify {
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.finish_radio_drags(window, cx);
                    this.finish_slider_drag(window, cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.finish_radio_drags(window, cx);
                    this.finish_slider_drag(window, cx);
                }),
            )
            .on_action(cx.listener(|this, _: &Escape, window, cx| {
                this.handle_escape(window, cx);
            }))
            .on_action(cx.listener(|this, _: &InputEscape, window, cx| {
                this.handle_escape(window, cx);
            }))
            .on_action(cx.listener(|this, _: &Palette, window, cx| {
                this.act(Action::TogglePalette, window, cx);
            }))
            .on_action(cx.listener(|this, _: &Shortcuts, window, cx| {
                this.act(Action::ToggleShortcuts, window, cx);
            }))
            .on_action(
                cx.listener(|this, _: &Import, window, cx| this.act(Action::Import, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &Previous, window, cx| this.act(Action::Prev, window, cx)),
            )
            .on_action(cx.listener(|this, _: &Next, window, cx| this.act(Action::Next, window, cx)))
            .on_action(
                cx.listener(|this, _: &Search, window, cx| this.act(Action::Search, window, cx)),
            )
            .on_action(cx.listener(|this, _: &ToggleSidebar, window, cx| {
                this.act(Action::ToggleSidebar, window, cx);
            }))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                if !this.busy {
                    this.begin_import(paths.paths().to_vec(), cx);
                }
            }));
        if let Some(image) = &t.image {
            root = root
                .child(
                    img(self.store.root.join("themes").join(&t.id).join(image))
                        .absolute()
                        .size_full()
                        .object_fit(ObjectFit::Cover),
                )
                .child(
                    div()
                        .absolute()
                        .size_full()
                        .bg(rgb(hex(&t.background)).opacity(t.overlay)),
                );
        }
        if self.page != Page::Reader
            && let Some(scene) = Self::scene_asset_for(&t.id)
        {
            root = root.child(
                img(scene)
                    .absolute()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .opacity(if dark { 0.05 } else { 0.035 }),
            );
        }
        if self.is_sidebar_visible() {
            root = root.child(self.render_sidebar(&t, snap.clone(), cx).relative());
        } else if self.show_sidebar_edge_trigger() {
            root = root.child(self.render_sidebar_edge_trigger(&t, cx).relative());
        }
        root = root.child(main.relative());
        // Unified floating non-shifting Toast overlay (zero layout shift; WebView2-safe band on Reader)
        if self.store.state.privacy_seen
            && self.active_modal.is_none()
            && !radio_wv_visible
            && let Some(toast) = self.render_floating_toast(&t, visible, cx)
        {
            root = root.child(toast);
        }
        // Blocking root-level Onboarding locks sidebar and entire shell
        if !self.store.state.privacy_seen {
            root = root.child(self.render_welcome(&t, cx));
        } else if let Some(modal) = &self.active_modal {
            let modal_el = match modal {
                ActiveModal::Confirm(confirm) => self.render_confirm(&t, confirm, cx),
                ActiveModal::QuoteCard(draft) => self.quote_card_modal(draft, cx),
                ActiveModal::Completion { book_id } => self.completion_ceremony_modal(book_id, cx),
                ActiveModal::ThemePreview { preview, .. } => self.theme_preview_modal(preview, cx),
                ActiveModal::FocusTimer => self.focus_timer_modal(snap.clone(), cx),
                ActiveModal::SoundscapeMixer => {
                    self.soundscape_mixer_modal(snap.clone(), window, cx)
                }
                ActiveModal::RadioDrawer => self.radio_drawer_modal(cx),
                ActiveModal::CommandPalette => self.command_palette_modal(snap.clone(), cx),
                ActiveModal::Shortcuts => self.shortcuts_modal(snap.clone(), cx),
                ActiveModal::ThemeSwitcher => self.theme_switcher_modal(cx),
                ActiveModal::ThemeEditor => self.theme_editor_modal(window, cx),
                ActiveModal::BookMenu(book_id) => self.book_action_menu_modal(book_id, cx),
            };
            root = root.child(modal_el);
        }
        if !snap.pet_sparks.is_empty() {
            root = root.child(prism::cursor_fx_overlay_canvas(snap));
        }
        root
    }
}
impl Drop for ReadingApp {
    fn drop(&mut self) {
        if let Some(player) = self.tts_player.take() {
            player.stop();
        }
        if let Some(radio) = self.radio_player.take() {
            radio.stop();
        }
        let _ = self.store.save();
        if !cfg!(test)
            && self.store.state.sync.auto_sync_on_exit
            && self.store.state.sync.mode != "off"
        {
            let secrets = self.store.load_secrets();
            if let Ok(outcome) = sync_client::run_sync(
                &self.store.root,
                &self.store.state,
                &self.store.state.sync,
                &secrets.github_token,
                &secrets.sync_passphrase,
            ) {
                self.store.state = outcome.merged_state;
                let _ = self.store.save();
            }
        }
    }
}

pub fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("escape", Escape, Some("GlowReading")),
        KeyBinding::new("ctrl-k", Palette, Some("GlowReading")),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-k", Palette, Some("GlowReading")),
        KeyBinding::new("ctrl-/", Shortcuts, Some("GlowReading")),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-/", Shortcuts, Some("GlowReading")),
        KeyBinding::new("f1", Shortcuts, Some("GlowReading")),
        KeyBinding::new("ctrl-o", Import, Some("GlowReading")),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-o", Import, Some("GlowReading")),
        KeyBinding::new("ctrl-f", Search, Some("GlowReading")),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-f", Search, Some("GlowReading")),
        KeyBinding::new("alt-m", ToggleSidebar, Some("GlowReading")),
        KeyBinding::new("pageup", Previous, Some("GlowReading")),
        KeyBinding::new("pagedown", Next, Some("GlowReading")),
        KeyBinding::new("left", Previous, Some("GlowReading")),
        KeyBinding::new("right", Next, Some("GlowReading")),
    ]
}
