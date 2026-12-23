mod actions;
mod features;
mod journey;
mod modals;
mod mood_journal;
mod prewarm;
mod radio_view;
mod reader;
mod resume;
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
    quotecard::{
        self, CompletionTicketDraft, QuoteCardDraft, QuoteCardExport, QuoteCardPalette,
        QuoteCardStyle, QuoteCardTemplate, QuoteLongImageDraft,
    },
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
        RadioUiAction, ReaderMode, SearchHit, TocEntry, TtsControlAction, TtsPlayState, ZenAction,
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
    collections::{HashMap, HashSet},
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
        ToggleSidebar,
        // 书海覆盖层（信笺抽屉 / 来源笺）内的 Tab 焦点陷阱循环。
        OnlineLayerTab,
        OnlineLayerTabPrev
    ]
);

/// 书海覆盖层自己的按键上下文：比根部的 `Root` 更深，Tab / Shift+Tab 在这里被截住。
pub(super) const ONLINE_LAYER_CONTEXT: &str = "GlowOnlineLayer";

type RediscoveryTarget = (String, String);
type RediscoveryItem = (String, String, Option<RediscoveryTarget>);
type DailyRediscovery = (String, String, Option<RediscoveryTarget>, usize);
type ClipResult = anyhow::Result<(Vec<u8>, bool)>;

use resume::{BookSource, ShelfExcerptCache};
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
    /// 书海（M2 · DESIGN §3.4）：找书展开后的第 5 个标签，旧 4 项顺序与索引不变。
    Online,
}

impl ShelfTab {
    /// 标签条渲染顺序的唯一来源：书海固定在第 5 位。
    pub(super) const ALL: [ShelfTab; 5] = [
        ShelfTab::Library,
        ShelfTab::Catalog,
        ShelfTab::SlowRead,
        ShelfTab::Opds,
        ShelfTab::Online,
    ];

    pub(super) fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|tab| *tab == self)
            .expect("ShelfTab::ALL 必须覆盖全部变体")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum JournalFilter {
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

/// 阅读记录里可单独关闭的三项指标（R01 #2「指标逐项可关、速度默认不外泄」）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReadingMetric {
    /// 近 7 / 30 天汇总（周快照）。
    WeeklySnapshot,
    /// 字数。
    WordCount,
    /// 阅读速度（字 / 分钟），默认关闭。
    ReadingPace,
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
            Self::ReaderFontSize => (16.0, 32.0, 1.0),
            Self::ReaderLineHeight => (1.5, 2.2, 0.1),
            Self::ReaderWidth => (540.0, 820.0, 20.0),
            Self::DraftFontSize => (14.0, 36.0, 1.0),
            Self::DraftLineHeight => (1.3, 2.6, 0.1),
            Self::DraftWidth => (400.0, 1100.0, 20.0),
            Self::MixTrack(_) | Self::DraftOverlay => (0.0, 1.0, 0.05),
            Self::MasterVolume | Self::DraftVolume => (0.05, 1.0, 0.05),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Page {
    Shelf,
    Reader,
    Radio,
    Journal,
    Themes,
    Journey,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ConfirmAction {
    RemoveBook(String),
    ClearJournal,
    DeleteJournalEntry(String),
    DeleteHighlight {
        book_id: String,
        highlight_id: String,
        excerpt: String,
        note: Option<String>,
    },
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
    /// 进入「阅读旅程」阶段回顾页（R15 §S2；入口：手账更多 / Ctrl+K）。
    OpenJourney,
    ToggleBreathing,
    ToggleTimerPicker,
    CloseTimerPicker,
    StepCustomTimer(i32),
    StartCustomFocusTimer,
    ToggleTimerWithAudio,
    StartFocusTimer(u32),
    StopFocusTimer,
    /// 听书定时新档：「读到本章末」（锚定当前章，播到章末即渐弱停播；再次触发则取消）。
    ToggleChapterEndSleepTimer,
    Favorite(String),
    DeleteEntry(String),
    ClearJournal,
    ShelfFilter(ShelfFilter),
    NextRediscovery,
    JournalFilter(JournalFilter),
    ExportJournalMarkdown,
    OpenQuoteCard(Box<QuoteCardDraft>),
    QuoteCardStyle(QuoteCardStyle),
    QuoteCardExport(QuoteCardExport),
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
    // PetInteract and ToggleShowCompanions formally retired in Stage 08 (P1-10 / T64-65 / D186).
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
    // 首启不再有遮罩：这两个动作保留给旧状态迁移与测试，不再构造。
    #[allow(dead_code)]
    OnboardingStep(u8),
    #[allow(dead_code)]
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
    OpdsToggleAcknowledge,
    // 书海（M2 · DESIGN §3.4）
    OnlineSearchSubmit,
    /// 取消在途检索：清 rx、递增 `search_id` 让迟到结果作废；不产生任何文件。
    OnlineCancelSearch,
    OnlineSelectSource(glow_core::online::ProviderId),
    /// `bool` = `open_now`：下载完成是否直接打开阅读器。
    /// 信笺已收敛为唯一主操作「下载到书架」，这里不再有 `open_now = true` 的入口；
    /// 参数保留给既有路径（收书篓「打开」等）与既有 ui-test 断言。
    OnlineImportEntry(usize, bool),
    OnlineRetry,
    OnlineClear,
    OnlineOpenDetail(usize),
    OnlineCloseDetail,
    OnlineOpenSourceSheet,
    OnlineCloseSourceSheet,
    OnlineCancelDownload,
    OnlineToggleDock,
    OnlineRecomputeSnapshotSha,
    /// 保存「在线书源联系邮箱或网址」（写进 User-Agent）；仅存本机专用文件。
    SaveOnlineContact,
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
    /// 书籍体例（首行缩进 + 两端对齐）：写入 `State::reader_book_style` 并经 `BridgeTheme.book_style` 下发。
    ToggleBookStyle,
    /// 阅读记录指标开关：写入 `State::show_weekly_snapshot` / `show_word_count` / `show_reading_pace`。
    ToggleReadingMetric(ReadingMetric),
    /// 书海窗景随二十四节气换季：写入 `State::seasonal_window_scene`。
    ToggleSeasonalWindowScene,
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
    /// 未核验来源的在线书是否参与同步与备份（默认关闭）。
    ToggleSyncUnverifiedSources,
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
    // Visual & Ergonomics Redesign: Book Card Menu, Reader Tools Drawer, Optional Companions
    // Note: Former ToggleThemePopover / CloseThemePopover merged into SoundscapeMixer (ToggleMixer + AmbientPopoverTab(1) + CloseMixer)
    OpenBookMenu(String),
    CloseBookMenu,
    ToggleReaderTools,
    ExitFocus,
    SettingsTab(SettingsTab),
    OpenSettingsTab(SettingsTab),
    ToggleSidebar,
    AmbientPopoverTab(u8),
    // Stage 06: Journal jump-by-ID & return, FTS retry, per-entry post-save mood AI, separate highlight note clear
    OpenJournalEntry(String),
    ReturnFromJournalEntry,
    RetryEchoMemoryLookup,
    OpenJournalEntryAiPreview(String),
    CloseJournalEntryAiPreview,
    ConfirmJournalEntryAiReply(String),
    CancelJournalEntryAiReply,
    ClearHighlightNote(String),
}

// ───────────────────────────── 书海（M2 · DESIGN §3.4） ─────────────────────────────

/// 书海结果区状态：空 / 加载 / 错三态原位静态骨架；`Ready` 表示结果列表已就绪。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum OnlineNoticeState {
    Ready,
    /// 空态：`searched` 区分「尚未检索」与「检索无结果」。
    Empty {
        searched: bool,
    },
    Loading,
    Error(String),
}

/// 信笺抽屉里的详情状态（静态骨架 / 就绪 / 中文错因）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum OnlineDetailState {
    Loading,
    Ready,
    Error(String),
}

/// 收书篓任务状态：下载中 / 失败 / 完成三态；空篓（`None`）隐藏。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum OnlineDockState {
    Downloading {
        title: String,
        entry: usize,
        open_now: bool,
    },
    Failed {
        title: String,
        message: String,
        /// 限速与人工验证只提示、不给重试入口。
        retryable: bool,
    },
    Done {
        title: String,
        book_id: String,
    },
}

/// 信笺内的下载结果（下载中由收书篓状态表示）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum OnlineOutcome {
    Done { book_id: String, title: String },
    Failed { message: String, retryable: bool },
    RateLimited { retry_after_secs: u64 },
    HumanVerification,
    ExternalBrowser { url: String, reason: String },
    AuthRequired,
    Unavailable { reason: String },
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OnlineRetryTarget {
    Search,
    Detail(usize),
    Download(usize),
}

/// 信笺主操作区当前提供的动作（渲染与焦点陷阱共用同一份判定）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OnlineDetailActions {
    /// 尚未发起：唯一主操作「下载到书架」。
    Download,
    /// 下载中：只有次「先不收了」。
    Downloading,
    /// 完成：主「立即阅读」+ 次「再次下载」。
    Done,
    /// 失败（可重试）：主「重试」+ 次「关闭」。
    Retry,
    /// 外部浏览器：主「在浏览器打开」（显式，不自动）+ 次「关闭」。
    ExternalBrowser,
    /// 只提示（限速 / 人工验证 / 不可下载 / 已取消）：主「关闭」。
    Notice,
}

/// 一条纸签行（扁平化后的单来源结果）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OnlineResultRow {
    pub(super) provider: glow_core::online::ProviderId,
    pub(super) summary: glow_core::online::BookSummary,
    /// 登记级许可（`summary.license` 为空时兜底）。
    pub(super) license: String,
}

/// 已登记书源的展示信息（常显角标 / 来源笺用；不联网）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OnlineSourceInfo {
    pub(super) id: glow_core::online::ProviderId,
    pub(super) source_name: String,
    pub(super) license: String,
    pub(super) docs_url: String,
    pub(super) tos_reviewed_at: String,
    pub(super) allowed_hosts: Vec<String>,
    pub(super) download: bool,
    pub(super) formats: Vec<String>,
}

pub(super) struct OnlineSearchPayload {
    pub(super) search_id: u64,
    pub(super) result:
        Result<Vec<glow_core::online::OnlineSearchOutcome>, glow_core::online::ProviderError>,
}

pub(super) struct OnlineDetailPayload {
    pub(super) entry: usize,
    pub(super) result: Result<glow_core::online::BookDetail, glow_core::online::ProviderError>,
}

pub(super) enum OnlineDownloadResult {
    Bytes {
        bytes: Vec<u8>,
        provenance: glow_core::online::ProvenanceRecord,
        url_hash: String,
    },
    ExternalBrowser {
        url: String,
        reason: String,
    },
    AuthRequired,
    Unavailable {
        reason: String,
    },
}

pub(super) struct OnlineDownloadPayload {
    pub(super) entry: usize,
    pub(super) open_now: bool,
    pub(super) title: String,
    /// 用户显式确认条款的自建书源（`user-opds`）：用户自己核验过，参与同步与备份。
    pub(super) user_owned: bool,
    pub(super) result: Result<OnlineDownloadResult, glow_core::online::ProviderError>,
}

pub(super) type OnlineSearchFn =
    fn(
        &glow_core::online::ProviderRegistry,
        &glow_core::online::ProviderContext,
        &glow_core::online::SearchRequest,
    )
        -> Result<Vec<glow_core::online::OnlineSearchOutcome>, glow_core::online::ProviderError>;

pub(super) type OnlineDetailFn =
    fn(
        &glow_core::online::ProviderRegistry,
        &glow_core::online::ProviderContext,
        &glow_core::online::BookId,
    ) -> Result<glow_core::online::BookDetail, glow_core::online::ProviderError>;

pub(super) type OnlineDownloadFn =
    fn(
        &glow_core::online::ProviderRegistry,
        &glow_core::online::ProviderContext,
        &glow_core::online::DownloadRequest,
    ) -> Result<glow_core::online::DownloadResolution, glow_core::online::ProviderError>;

pub(super) type OnlineFetchFn = fn(
    &glow_core::online::ProviderContext,
    &glow_core::online::DownloadTicket,
) -> Result<Vec<u8>, glow_core::online::ProviderError>;

/// 书海各层自己的焦点句柄：roving 标签、纸签行、信笺、来源笺、收书篓。
#[derive(Clone)]
pub(super) struct OnlineFocusHandles {
    pub(super) tabs: Vec<FocusHandle>,
    pub(super) rows: Vec<FocusHandle>,
    pub(super) source_chip: FocusHandle,
    /// 「只看典籍（维基文库）」开关：隐藏提示重置筛选后把焦点交回这里。
    pub(super) classics_toggle: FocusHandle,
    pub(super) detail_title: FocusHandle,
    pub(super) detail_primary: FocusHandle,
    pub(super) detail_secondary: FocusHandle,
    pub(super) detail_close: FocusHandle,
    pub(super) sheet_title: FocusHandle,
    pub(super) sheet_sources: Vec<FocusHandle>,
    pub(super) sheet_copy: FocusHandle,
    pub(super) sheet_close: FocusHandle,
    pub(super) dock_primary: FocusHandle,
    pub(super) dock_secondary: FocusHandle,
}

/// 来源笺里的替代源按钮数：4 个已登记 provider + 本地导入。
pub(super) const ONLINE_SOURCE_SHEET_OPTIONS: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum EchoMemoryLookupState {
    Idle,
    Matched,
    ZeroHits,
    Failed(String),
}

#[derive(Clone, Debug)]
struct RadioReturnPoint {
    origin_page: Page,
    book_id: Option<String>,
    book_cfi: Option<String>,
    focus_mode: bool,
    shelf_tab: ShelfTab,
    shelf_filter: ShelfFilter,
    shelf_search_open: bool,
    shelf_discover_open: bool,
    journal_filter: JournalFilter,
    journal_search_open: bool,
    journal_scroll_offset: Point<Pixels>,
    return_focus: Option<FocusHandle>,
}

/// Zero-polling thread-safe async wakeup primitive backed by std `AtomicBool` + `Waker`.
#[derive(Clone, Default)]
pub(super) struct EventWakeup {
    inner: Arc<EventWakeupInner>,
}

#[derive(Default)]
struct EventWakeupInner {
    pending: AtomicBool,
    waker: Mutex<Option<std::task::Waker>>,
}

impl EventWakeup {
    pub(super) fn signal(&self) {
        self.inner.pending.store(true, Ordering::Release);
        if let Ok(mut guard) = self.inner.waker.lock()
            && let Some(waker) = guard.take()
        {
            waker.wake();
        }
    }

    pub(super) fn notified(&self) -> EventWakeupFuture<'_> {
        EventWakeupFuture { wakeup: self }
    }

    pub(super) fn notifier_fn(&self) -> Arc<dyn Fn() + Send + Sync> {
        let clone = self.clone();
        Arc::new(move || clone.signal())
    }
}

pub(super) struct EventWakeupFuture<'a> {
    wakeup: &'a EventWakeup,
}

impl std::future::Future for EventWakeupFuture<'_> {
    type Output = ();

    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        if self.wakeup.inner.pending.swap(false, Ordering::AcqRel) {
            return std::task::Poll::Ready(());
        }
        if let Ok(mut guard) = self.wakeup.inner.waker.lock() {
            *guard = Some(cx.waker().clone());
        }
        if self.wakeup.inner.pending.swap(false, Ordering::AcqRel) {
            std::task::Poll::Ready(())
        } else {
            std::task::Poll::Pending
        }
    }
}

/// Thin `mpsc::Sender` wrapper that signals `EventWakeup` whenever a background task delivers a result.
pub(super) struct NotifyingSender<T> {
    tx: mpsc::Sender<T>,
    wakeup: EventWakeup,
}

impl<T> NotifyingSender<T> {
    pub(super) fn send(&self, value: T) -> Result<(), mpsc::SendError<T>> {
        let res = self.tx.send(value);
        self.wakeup.signal();
        res
    }
}

/// Opt-in zero-overhead JSONL performance tracer activated only when `GLOW_PERF_TRACE_FILE` is set.
pub(super) struct PerfTracer {
    started: Instant,
    file: Mutex<std::fs::File>,
}

impl PerfTracer {
    pub(super) fn from_env() -> Option<Self> {
        let path = std::env::var("GLOW_PERF_TRACE_FILE").ok()?;
        let trimmed = path.trim();
        if trimmed.is_empty() {
            return None;
        }
        let pb = PathBuf::from(trimmed);
        if let Some(parent) = pb.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&pb)
            .ok()?;
        Some(Self {
            started: Instant::now(),
            file: Mutex::new(file),
        })
    }

    pub(super) fn log(&self, line: serde_json::Value) {
        use std::io::Write as _;
        if let Ok(mut f) = self.file.lock() {
            let _ = writeln!(f, "{line}");
            let _ = f.flush();
        }
    }

    pub(super) fn ts_ms(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }
}

#[derive(Clone, Debug)]
pub(super) struct JournalEntryJumpReturn {
    pub(super) target_entry_id: String,
    pub(super) return_page: Page,
    pub(super) return_book_id: Option<String>,
    pub(super) return_cfi: Option<String>,
    pub(super) return_drawer: String,
    pub(super) prev_filter: JournalFilter,
    pub(super) prev_search: String,
    pub(super) prev_scroll_offset: Point<Pixels>,
    pub(super) lifted_filter: bool,
}

#[derive(Clone, Debug)]
pub(super) struct JournalEntryAiPreview {
    pub(super) entry_id: String,
    pub(super) entry_input: String,
    pub(super) entry_mood: String,
    pub(super) lock_epoch: u64,
}

pub(super) type JournalEntryAiResult = (String, u64, u64, anyhow::Result<EchoResult>);

#[derive(Clone, Debug)]
pub(super) struct JournalEntryAiPending {
    pub(super) entry_id: String,
    pub(super) req_gen: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PendingEchoNoteSave {
    pub(super) book_id: String,
    pub(super) cfi: String,
    pub(super) excerpt: String,
    pub(super) note_text: String,
    pub(super) step1_highlight_id: Option<String>,
    pub(super) step2_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ReadPositionKey {
    pub(super) book_id: String,
    pub(super) cutoff_chapter_index: usize,
    pub(super) cutoff_char_offset: usize,
    pub(super) total_read_chars: usize,
    pub(super) skipped_future_chapters: usize,
    pub(super) progress_percent: u8,
    pub(super) cfi: Option<String>,
    pub(super) chapter: Option<String>,
    pub(super) progress_permille: Option<u32>,
}

impl ReadPositionKey {
    pub(super) fn from_book_and_ctx(
        book: &glow_core::Book,
        ctx: &glow_core::book_context::SpoilerSafeContext,
    ) -> Self {
        Self {
            book_id: book.id.clone(),
            cutoff_chapter_index: ctx.cutoff_chapter_index,
            cutoff_char_offset: ctx.cutoff_char_offset,
            total_read_chars: ctx.total_read_chars,
            skipped_future_chapters: ctx.skipped_future_chapters,
            progress_percent: ctx.progress_percent,
            cfi: book.location.as_ref().map(|l| l.cfi.clone()),
            chapter: book.chapter.clone(),
            progress_permille: book
                .progress
                .map(|p| (p.clamp(0.0, 1.0) * 1000.0).round() as u32),
        }
    }

    pub(super) fn is_within(&self, current: &Self) -> bool {
        self.book_id == current.book_id
            && (self.cutoff_chapter_index, self.cutoff_char_offset)
                <= (current.cutoff_chapter_index, current.cutoff_char_offset)
    }

    pub(super) fn matches_boundary(&self, current: &Self) -> bool {
        self.book_id == current.book_id
            && self.cutoff_chapter_index == current.cutoff_chapter_index
            && self.cutoff_char_offset == current.cutoff_char_offset
            && self.total_read_chars == current.total_read_chars
            && self.cfi == current.cfi
    }
}

#[derive(Debug, Clone)]
pub(super) struct AuthorizedPassageScope {
    pub(super) session: String,
    pub(super) lock_epoch: u64,
    pub(super) selection_gen: u64,
    pub(super) book_id: String,
    pub(super) cfi: String,
    pub(super) original_input: String,
    pub(super) boundary: ReadPositionKey,
    pub(super) scope: glow_core::book_context::VerifiedPassageScope,
}

#[derive(Debug, Clone)]
pub(super) enum EchoAiPreviewState {
    Authorized(Box<AuthorizedPassageScope>),
    Blocked(String),
}

#[derive(Debug, Clone)]
pub(super) struct AuthorizedFootnoteScope {
    pub(super) session: String,
    pub(super) lock_epoch: u64,
    pub(super) selection_gen: u64,
    pub(super) book_id: String,
    pub(super) cfi: String,
    pub(super) term: String,
    pub(super) boundary: ReadPositionKey,
    pub(super) scope: glow_core::book_context::VerifiedPassageScope,
}

#[derive(Debug, Clone)]
pub(super) enum FootnoteAiPreviewState {
    Authorized(Box<AuthorizedFootnoteScope>),
    Blocked(String),
}

#[derive(Debug, Clone)]
pub(super) struct AuthorizedCompanionScope {
    pub(super) session: String,
    pub(super) lock_epoch: u64,
    pub(super) book_id: String,
    pub(super) boundary: ReadPositionKey,
    pub(super) ctx: glow_core::book_context::SpoilerSafeContext,
}

pub(super) struct CompanionAsyncResult {
    pub(super) req_gen: u64,
    pub(super) session: String,
    pub(super) lock_epoch: u64,
    pub(super) book_id: String,
    pub(super) boundary: ReadPositionKey,
    pub(super) result: anyhow::Result<BookCompanionCache>,
}

pub(super) struct FootnoteAsyncResult {
    pub(super) req_gen: u64,
    pub(super) session: String,
    pub(super) lock_epoch: u64,
    pub(super) selection_gen: u64,
    pub(super) book_id: String,
    pub(super) cfi: String,
    pub(super) term: String,
    pub(super) boundary: ReadPositionKey,
    pub(super) result: anyhow::Result<String>,
}

pub(super) struct CompletionLetterAsyncResult {
    pub(super) req_gen: u64,
    pub(super) lock_epoch: u64,
    pub(super) book_id: String,
    pub(super) boundary: Option<ReadPositionKey>,
    pub(super) result: anyhow::Result<String>,
}

struct PassageGenerated {
    req_gen: u64,
    session: String,
    lock_epoch: u64,
    selection_gen: u64,
    book_id: Option<String>,
    passage: String,
    original_input: String,
    cfi: String,
    boundary: ReadPositionKey,
    result: EchoResult,
}

#[derive(Clone)]
pub(super) struct SegmentedOption<'a, T> {
    pub label: &'a str,
    pub selector: &'static str,
    pub value: T,
}

#[derive(Clone)]
pub(super) enum GalleryImageState {
    Loading,
    Ready(Arc<RenderImage>),
    Failed(#[allow(dead_code)] String),
}

pub(super) fn decode_png_to_render_image(bytes: &[u8]) -> anyhow::Result<Arc<RenderImage>> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map_err(|e| anyhow::anyhow!("PNG decode failed: {e}"))?;
    let mut rgba = img.to_rgba8();
    for pixel in rgba.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    Ok(Arc::new(RenderImage::new(smallvec::smallvec![
        image::Frame::new(rgba)
    ])))
}

pub struct ReadingApp {
    store: Store,
    page: Page,
    webview: Option<Entity<WebView>>,
    #[cfg(all(target_os = "windows", not(test)))]
    reader_shell: Option<(platform::ReaderPayload, mpsc::Receiver<String>)>,
    #[cfg_attr(test, allow(dead_code))]
    reader_prewarm: Option<prewarm::ReaderPrewarm>,
    #[cfg_attr(test, allow(dead_code))]
    prewarm_last_attempt: Option<(String, Instant)>,
    #[cfg_attr(test, allow(dead_code))]
    prewarm_last_failure: Option<(String, Instant)>,
    #[cfg_attr(test, allow(dead_code))]
    hovered_book: Option<(String, Instant)>,
    /// Set when a page switch is requested; cleared by the first frame of that page.
    pending_page_report: Option<Page>,
    session: String,
    session_seq: u64,
    active_book: Option<String>,
    request: u64,
    last_event: u64,
    rx: Option<mpsc::Receiver<String>>,
    opened: bool,
    last_sent_reader_config: Option<(BridgeTheme, ReaderMode)>,
    #[cfg(all(test, feature = "ui-test"))]
    sent_commands: Vec<BridgeCommand>,
    motion_frame_requests: usize,
    perf_render_count: u64,
    perf_tracer: Option<PerfTracer>,
    event_wakeup: EventWakeup,
    deadline_wakeup_gen: u64,
    last_breathing_sec: Option<u32>,
    window_visible: bool,
    window_active: bool,
    _window_subscriptions: Vec<Subscription>,
    radio_return_point: Option<RadioReturnPoint>,
    radio_frozen: bool,
    last_radio_sleep_min: Option<u32>,
    toc: Vec<TocEntry>,
    drawer: String,
    focus_mode: bool,
    zen_reveal_top: bool,
    zen_reveal_bottom: bool,
    zen_revealed_at: Option<Instant>,
    search_input: Entity<InputState>,
    search_results: Vec<SearchHit>,
    /// 产生当前 `search_results` 的查询原文（由 `BridgeEvent::Search.text` 回填），用于命中词高亮。
    search_query: String,
    searching: bool,
    active_search_id: u64,
    echo: Option<EchoResult>,
    echo_input: String,
    echo_cfi: String,
    echo_saved: bool,
    echo_selection_gen: u64,
    echo_ai_req_gen: u64,
    echo_ai_preview: Option<EchoAiPreviewState>,
    echo_ai_rx: Option<mpsc::Receiver<anyhow::Result<PassageGenerated>>>,
    echo_ai_rx_lock_epoch: u64,
    echo_ai_worker: fn(&str, &str) -> anyhow::Result<EchoResult>,
    echo_memories: Vec<MemoryHit>,
    echo_memory_state: EchoMemoryLookupState,
    journal_jump_return: Option<JournalEntryJumpReturn>,
    focused_journal_entry_id: Option<String>,
    highlight_note_target: Option<String>,
    highlight_note_input: Entity<TextareaState>,
    pending_echo_note_save: Option<PendingEchoNoteSave>,
    mood_reply: Option<(String, EchoResult)>,
    mood_rx: Option<mpsc::Receiver<anyhow::Result<mood::Generated>>>,
    mood_rx_lock_epoch: u64,
    mood_unsaved: Option<mood::Generated>,
    mood_worker: fn(&str, &str) -> anyhow::Result<EchoResult>,
    journal_entry_ai_preview: Option<JournalEntryAiPreview>,
    journal_entry_ai_req_gen: u64,
    journal_entry_ai_pending: Option<JournalEntryAiPending>,
    journal_entry_ai_rx: Option<mpsc::Receiver<JournalEntryAiResult>>,
    journal_entry_ai_error: Option<(String, String)>,
    journal_lock_epoch: u64,
    completion_letter_req_gen: u64,
    completion_letter_rx_lock_epoch: u64,
    completion_letter_rx_book_id: Option<String>,
    completion_ui_state: Option<features::CompletionUiState>,
    pending_journal_deletes: Vec<mood_journal::PendingJournalDelete>,
    pending_journal_delete_seq: u64,
    last_undo_countdown_snapshot: Vec<(String, u64)>,
    undo_wakeup_gen: u64,
    gallery_images: HashMap<String, GalleryImageState>,
    shelf_discover_open: bool,
    shelf_search_open: bool,
    journal_search_open: bool,
    #[cfg(any(test, feature = "ui-test"))]
    test_clock_now: Option<Instant>,
    #[cfg(any(test, feature = "ui-test"))]
    test_utc_now: Option<time::OffsetDateTime>,
    quote_card_from_journal: bool,
    quote_card_companion_bound: Option<ReadPositionKey>,
    /// 书摘卡模态里选中的导出形态（四套版式 + 长图）。
    quote_card_export: QuoteCardExport,
    /// 长图草稿：只在划线抽屉（同一本书 3–8 条划线）打开时可用；手账来源为 `None`。
    quote_card_long_draft: Option<QuoteLongImageDraft>,
    /// 当前选中导出形态的真实渲染预览（与导出走同一条渲染路径）。
    quote_card_preview: Option<Arc<RenderImage>>,
    /// 预览渲染失败的原因（导出仍可重试）。
    quote_card_preview_error: Option<String>,
    /// 预览提示（例如摘录较长、导出时会续页）。
    quote_card_preview_note: Option<String>,
    last_discarded_ai_reason: Option<String>,
    mood_scroll: ScrollHandle,
    journey: journey::JourneyState,
    journal_breathing_open: bool,
    mood: String,
    mood_input: Entity<TextareaState>,
    /// 手账草稿自动保存（journal lane）：去抖状态机、已知磁盘内容与一次性会话引导的完成位。
    journal_draft_scheduler: mood_journal::DraftScheduler,
    journal_draft_disk: std::cell::RefCell<Option<String>>,
    journal_bootstrap_started: std::cell::Cell<bool>,
    journal_bootstrap_done: std::cell::Cell<bool>,
    /// 本次会话从本机 FTS5 取到的那一条派生提示；外层 `None` 表示尚未查询。
    journal_prompt_line: std::cell::RefCell<Option<Option<glow_core::journal_prompts::PromptLine>>>,
    breathing_started: Option<Instant>,
    focus_timer_started: Option<Instant>,
    /// Wall-clock start of the current ordinary reading session. Kept timer-free
    /// so idle reading still schedules zero wakeups; flushed on page/book leave.
    reader_session_started: Option<Instant>,
    reader_session_carry_secs: u64,
    focus_timer_total_secs: u32,
    last_focus_timer_sec: Option<u32>,
    focus_timer_input: Entity<InputState>,
    focus_timer_with_audio: bool,
    /// 听书定时新档「读到本章末」：生效时记录锚定章与段内计时起点；与静读计时互斥。
    sleep_chapter_end: Option<tts::ChapterEndSleep>,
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
    /// 额外下载主机（逗号分隔，可选）：目录与电子书文件不在同一主机时填写。
    opds_extra_hosts_input: Entity<InputState>,
    opds_active_title: String,
    opds_active_url: String,
    opds_entries: Vec<opds::OpdsEntry>,
    opds_fetch_rx: Option<mpsc::Receiver<anyhow::Result<(String, opds::OpdsFeed)>>>,
    opds_import_rx: Option<mpsc::Receiver<anyhow::Result<Vec<u8>>>>,
    /// 用户已勾选「我已确认该书源允许程序化访问」。
    opds_acknowledged: bool,
    // ── 书海（M2 · DESIGN §3.4）──
    online_query_input: Entity<InputState>,
    /// 用户自己提供的联系方式（写进 User-Agent）；仅存本机专用文件，不进 state.json / 同步 / 备份。
    online_contact_input: Entity<InputState>,
    /// 当前生效的联系方式（空串 = 使用默认 UA）。
    online_contact: String,
    online_results: Vec<OnlineResultRow>,
    /// 书海「只看典籍（维基文库）」筛选：仅本次会话、默认关，不持久化。
    online_classics_only: bool,
    /// 单来源失败（不把整次搜索当失败）：`(来源名, 中文原因)`。
    online_source_errors: Vec<(String, String)>,
    online_search_rx: Option<mpsc::Receiver<OnlineSearchPayload>>,
    online_detail_rx: Option<mpsc::Receiver<OnlineDetailPayload>>,
    online_download_rx: Option<mpsc::Receiver<OnlineDownloadPayload>>,
    online_source_id: Option<glow_core::online::ProviderId>,
    online_selected: Option<usize>,
    /// 每次提交自增；结果回来时比对，过期的直接丢弃。
    online_search_id: u64,
    online_notice_state: OnlineNoticeState,
    online_detail_state: OnlineDetailState,
    online_detail: Option<glow_core::online::BookDetail>,
    online_dock: Option<OnlineDockState>,
    online_detail_open: bool,
    online_source_sheet_open: bool,
    online_outcome: Option<OnlineOutcome>,
    online_outcome_entry: Option<usize>,
    online_retry_target: Option<OnlineRetryTarget>,
    online_dock_collapsed: bool,
    /// 来源笺里目录快照 SHA-256 的重算比对结果。
    online_snapshot_note: Option<String>,
    online_search_worker: OnlineSearchFn,
    online_detail_worker: OnlineDetailFn,
    online_download_worker: OnlineDownloadFn,
    online_fetch_worker: OnlineFetchFn,
    online_focus: OnlineFocusHandles,
    #[cfg(all(test, feature = "ui-test"))]
    online_gate_override: Option<bool>,
    #[cfg(all(test, feature = "ui-test"))]
    online_worker_spawns: usize,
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
    /// 重逢明信片跳转待发的脉冲文本：书页就绪后发出一次带 `pulse` 的 `locate`，随后清空。
    pending_locate_pulse: Option<String>,
    footnote_term: String,
    footnote_cfi: String,
    footnote_selection_gen: u64,
    footnote_ai_req_gen: u64,
    footnote_ai_preview: Option<FootnoteAiPreviewState>,
    footnote_dict: Option<dictionary::DictEntry>,
    footnote_ai_reply: Option<String>,
    footnote_ai_rx: Option<mpsc::Receiver<FootnoteAsyncResult>>,
    completion_draft_letter: String,
    completion_letter_rx: Option<mpsc::Receiver<CompletionLetterAsyncResult>>,
    rediscovery_offset: usize,
    journal_search: Entity<InputState>,
    journal_filter: JournalFilter,
    palette_selected: usize,
    palette_scroll: ScrollHandle,
    palette_input: Entity<InputState>,
    active_modal: Option<ActiveModal>,
    modal_return_focus: Option<FocusHandle>,
    mixer_trigger_focus: FocusHandle,
    /// 侧栏「深夜电台」文字入口的独立焦点（DESIGN §1.2「尾端电台键有独立焦点和名称」）。
    radio_trigger_focus: FocusHandle,
    modal_error: Option<String>,
    settings_tab: SettingsTab,
    themes_scroll: ScrollHandle,
    settings_comfort_anchor: ScrollAnchor,
    comfort_daylight_focus: FocusHandle,
    comfort_warm_focus: FocusHandle,
    comfort_reduced_motion_focus: FocusHandle,
    contact_save_focus: FocusHandle,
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
    reader_source: Option<BookSource>,
    reader_cfi: Option<String>,
    reader_load_started: Option<Instant>,
    reader_retry_used: bool,
    session_location_confirmed: bool,
    session_end_reached_book: Option<String>,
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
    #[cfg(feature = "smoke-test")]
    smoke_last_command: String,
    #[cfg(feature = "smoke-test")]
    smoke_step40_drawer_before: String,
    #[cfg(feature = "smoke-test")]
    smoke_step40_cmd_sent: String,
    #[cfg(feature = "smoke-test")]
    smoke_step40_req_id: u64,
    #[cfg(feature = "smoke-test")]
    smoke_step40_pre_cfi: String,
    busy: bool,
    editorial_font_family: SharedString,
    motion: MotionEngine,
    frame_scheduled: bool,
    // Feature pillars state
    companion_tab: u8,
    companion_selected_char: usize,
    companion_req_gen: u64,
    companion_preview: Option<AuthorizedCompanionScope>,
    companion_runtime_bounds: std::collections::HashMap<String, (String, ReadPositionKey)>,
    companion_rx: Option<mpsc::Receiver<CompanionAsyncResult>>,
    tts_player: Option<tts::TtsPlayer>,
    tts_status: tts::TtsStatus,
    /// 最近一次交给播放器的片段表（带章节内字符偏移），换音色重新分句时用它生成 CFI 锚点。
    tts_segments: Vec<glow_core::book_context::TtsSegment>,
    tts_ducking_applied: bool,
    tts_last_synced_segment: Option<tts::TtsBarSync>,
    /// 状态条/容错附加信息（跳过计数、降级提示）。
    tts_extra: tts::TtsExtra,
    /// 声景压低的时间策略：朗读时立刻压低，停止后延迟恢复。
    tts_duck_envelope: tts::DuckEnvelope,
    /// 正文「正在读」条发来的控件动作（事件泵在 actions.rs 里只入队，分发在 tick_features）。
    tts_pending_control: Option<TtsControlAction>,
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
    radio_prewarm_attempted_at: Option<Instant>,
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
            // 占位符由书写区自绘（`mood_journal.rs::journal` 的 `journal-writer-placeholder`：
            // ui_font 15px + --muted-ink、aria-hidden），内建占位符置空避免读屏读两遍。
            TextareaState::new(window, cx)
                .placeholder("")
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
                "输入指令，或搜索主题 / 声景 / 导出",
                "Type a command, or search themes / soundscapes / export",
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
                "语音模型名（留空由服务决定；本地 Kokoro 可填 kokoro）",
                "Voice model (blank lets the server decide; Kokoro: kokoro)",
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
        let opds_extra_hosts_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ph(
                "额外下载主机（逗号分隔，如：cdn.example.com, nas.example.com）",
                "Extra download hosts (comma-separated, e.g. cdn.example.com, nas.example.com)",
            ))
        });
        let online_contact = Self::load_online_contact(&store.root);
        let online_contact_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder(ph(
                "如：reader@example.com 或 https://example.org/glow",
                "e.g. reader@example.com or https://example.org/glow",
            ));
            s.set_value(online_contact.clone(), window, cx);
            s
        });
        let online_query_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(ph(
                "书名或关键词（如：静夜思 / 红楼梦）",
                "Title or keyword (e.g. Walden / Hamlet)",
            ))
        });
        // 只认输入框自己发出的 Enter：输入法组合中平台不会投递 keydown，不会误提交。
        cx.subscribe_in(
            &online_query_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. })
                    && this.page == Page::Shelf
                    && this.shelf_tab == ShelfTab::Online
                {
                    this.act(Action::OnlineSearchSubmit, window, cx);
                }
            },
        )
        .detach();
        cx.observe(&online_query_input, |_, _, cx| cx.notify())
            .detach();
        let online_focus = OnlineFocusHandles {
            tabs: (0..ShelfTab::ALL.len())
                .map(|_| cx.focus_handle())
                .collect(),
            rows: Vec::new(),
            source_chip: cx.focus_handle(),
            classics_toggle: cx.focus_handle(),
            detail_title: cx.focus_handle(),
            detail_primary: cx.focus_handle(),
            detail_secondary: cx.focus_handle(),
            detail_close: cx.focus_handle(),
            sheet_title: cx.focus_handle(),
            sheet_sources: (0..ONLINE_SOURCE_SHEET_OPTIONS)
                .map(|_| cx.focus_handle())
                .collect(),
            sheet_copy: cx.focus_handle(),
            sheet_close: cx.focus_handle(),
            dock_primary: cx.focus_handle(),
            dock_secondary: cx.focus_handle(),
        };
        // 书海覆盖层的 Tab / Shift+Tab：比根部的 Root 上下文更深，命中后停住传播。
        let online_layer_keys_bound = cx
            .key_bindings()
            .borrow()
            .bindings_for_action(&OnlineLayerTab)
            .next()
            .is_some();
        if !online_layer_keys_bound {
            cx.bind_keys([
                KeyBinding::new("tab", OnlineLayerTab, Some(ONLINE_LAYER_CONTEXT)),
                KeyBinding::new("shift-tab", OnlineLayerTabPrev, Some(ONLINE_LAYER_CONTEXT)),
            ]);
        }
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
        // Register the embedded reading fonts (assets/fonts) before the family list is read, so
        // editorial text renders the same on every machine instead of whatever the system has.
        // Skipped when the family is already known: every `App` would otherwise re-parse 28 MB.
        if !cx
            .text_system()
            .all_font_names()
            .iter()
            .any(|name| name.eq_ignore_ascii_case(platform::EMBEDDED_EDITORIAL_FAMILY))
        {
            let _ = cx.text_system().add_fonts(
                platform::EMBEDDED_FONTS
                    .iter()
                    .map(|(_, bytes)| std::borrow::Cow::Borrowed(*bytes))
                    .collect(),
            );
        }
        let available_fonts = cx.text_system().all_font_names();
        let editorial_candidates: &[&str] = if cfg!(target_os = "windows") {
            &[
                platform::EMBEDDED_EDITORIAL_FAMILY,
                "LXGW WenKai",
                "Source Han Serif SC",
                "Noto Serif SC",
                "STZhongsong",
                "FangSong",
                "Microsoft YaHei UI",
            ]
        } else if cfg!(target_os = "macos") {
            &[
                platform::EMBEDDED_EDITORIAL_FAMILY,
                "LXGW WenKai",
                "Source Han Serif SC",
                "Noto Serif SC",
                "Songti SC",
                "PingFang SC",
            ]
        } else {
            &[
                platform::EMBEDDED_EDITORIAL_FAMILY,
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
        let themes_scroll = ScrollHandle::new();
        let settings_comfort_anchor = ScrollAnchor::for_handle(themes_scroll.clone());
        let mut app = Self {
            store,
            page: Page::Shelf,
            webview: None,
            #[cfg(all(target_os = "windows", not(test)))]
            reader_shell: None,
            reader_prewarm: None,
            prewarm_last_attempt: None,
            prewarm_last_failure: None,
            hovered_book: None,
            pending_page_report: None,
            session: String::new(),
            session_seq: 0,
            active_book: None,
            request: 0,
            last_event: 0,
            rx: None,
            opened: false,
            last_sent_reader_config: None,
            #[cfg(all(test, feature = "ui-test"))]
            sent_commands: vec![],
            motion_frame_requests: 0,
            perf_render_count: 0,
            perf_tracer: PerfTracer::from_env(),
            event_wakeup: EventWakeup::default(),
            deadline_wakeup_gen: 0,
            last_breathing_sec: None,
            window_visible: true,
            window_active: true,
            _window_subscriptions: Vec::new(),
            radio_return_point: None,
            radio_frozen: false,
            last_radio_sleep_min: None,
            toc: vec![],
            drawer: String::new(),
            focus_mode: false,
            zen_reveal_top: false,
            zen_reveal_bottom: false,
            zen_revealed_at: None,
            search_input,
            search_results: vec![],
            search_query: String::new(),
            searching: false,
            active_search_id: 0,
            echo: None,
            echo_input: String::new(),
            echo_cfi: String::new(),
            echo_saved: false,
            echo_selection_gen: 0,
            echo_ai_req_gen: 0,
            echo_ai_preview: None,
            echo_ai_rx: None,
            echo_ai_rx_lock_epoch: 0,
            echo_ai_worker: mood::generate_passage,
            echo_memories: vec![],
            echo_memory_state: EchoMemoryLookupState::Idle,
            journal_jump_return: None,
            focused_journal_entry_id: None,
            highlight_note_target: None,
            highlight_note_input,
            pending_echo_note_save: None,
            mood_reply: None,
            mood_rx: None,
            mood_rx_lock_epoch: 0,
            mood_unsaved: None,
            mood_worker: mood::generate,
            journal_entry_ai_preview: None,
            journal_entry_ai_req_gen: 0,
            journal_entry_ai_pending: None,
            journal_entry_ai_rx: None,
            journal_entry_ai_error: None,
            journal_lock_epoch: 0,
            completion_letter_req_gen: 0,
            completion_letter_rx_lock_epoch: 0,
            completion_letter_rx_book_id: None,
            completion_ui_state: None,
            pending_journal_deletes: vec![],
            pending_journal_delete_seq: 0,
            last_undo_countdown_snapshot: vec![],
            undo_wakeup_gen: 0,
            gallery_images: HashMap::new(),
            shelf_discover_open: false,
            shelf_search_open: false,
            journal_search_open: false,
            #[cfg(any(test, feature = "ui-test"))]
            test_clock_now: None,
            #[cfg(any(test, feature = "ui-test"))]
            test_utc_now: None,
            quote_card_from_journal: false,
            quote_card_companion_bound: None,
            quote_card_export: QuoteCardExport::Template(QuoteCardTemplate::Classic),
            quote_card_long_draft: None,
            quote_card_preview: None,
            quote_card_preview_error: None,
            quote_card_preview_note: None,
            last_discarded_ai_reason: None,
            mood_scroll: ScrollHandle::new(),
            journey: journey::JourneyState::new(),
            journal_breathing_open: false,
            mood: String::new(),
            mood_input,
            journal_draft_scheduler: mood_journal::DraftScheduler::new(),
            journal_draft_disk: std::cell::RefCell::new(None),
            journal_bootstrap_started: std::cell::Cell::new(false),
            journal_bootstrap_done: std::cell::Cell::new(false),
            journal_prompt_line: std::cell::RefCell::new(None),
            breathing_started: None,
            focus_timer_started: None,
            reader_session_started: None,
            reader_session_carry_secs: 0,
            focus_timer_total_secs: 25 * 60,
            last_focus_timer_sec: None,
            focus_timer_input,
            focus_timer_with_audio: false,
            sleep_chapter_end: None,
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
            opds_extra_hosts_input,
            opds_active_title: String::new(),
            opds_active_url: String::new(),
            opds_entries: vec![],
            opds_fetch_rx: None,
            opds_import_rx: None,
            opds_acknowledged: false,
            online_query_input,
            online_contact_input,
            online_contact,
            online_results: vec![],
            online_classics_only: false,
            online_source_errors: vec![],
            online_search_rx: None,
            online_detail_rx: None,
            online_download_rx: None,
            online_source_id: None,
            online_selected: None,
            online_search_id: 0,
            online_notice_state: OnlineNoticeState::Empty { searched: false },
            online_detail_state: OnlineDetailState::Loading,
            online_detail: None,
            online_dock: None,
            online_detail_open: false,
            online_source_sheet_open: false,
            online_outcome: None,
            online_outcome_entry: None,
            online_retry_target: None,
            online_dock_collapsed: false,
            online_snapshot_note: None,
            online_search_worker: glow_core::online::search_all,
            online_detail_worker: glow_core::online::detail,
            online_download_worker: glow_core::online::resolve_download,
            online_fetch_worker: glow_core::online::fetch_ready_ticket,
            online_focus,
            #[cfg(all(test, feature = "ui-test"))]
            online_gate_override: None,
            #[cfg(all(test, feature = "ui-test"))]
            online_worker_spawns: 0,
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
            pending_locate_pulse: None,
            footnote_term: String::new(),
            footnote_cfi: String::new(),
            footnote_selection_gen: 0,
            footnote_ai_req_gen: 0,
            footnote_ai_preview: None,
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
            modal_return_focus: None,
            mixer_trigger_focus: cx.focus_handle(),
            radio_trigger_focus: cx.focus_handle(),
            modal_error: None,
            settings_tab: SettingsTab::Spaces,
            themes_scroll,
            settings_comfort_anchor,
            comfort_daylight_focus: cx.focus_handle(),
            comfort_warm_focus: cx.focus_handle(),
            comfort_reduced_motion_focus: cx.focus_handle(),
            contact_save_focus: cx.focus_handle(),
            reader_sidebar_open: false,
            sidebar_collapsed: true,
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
            reader_source: None,
            reader_cfi: None,
            reader_load_started: None,
            reader_retry_used: false,
            session_location_confirmed: false,
            session_end_reached_book: None,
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
            #[cfg(feature = "smoke-test")]
            smoke_last_command: String::new(),
            #[cfg(feature = "smoke-test")]
            smoke_step40_drawer_before: String::new(),
            #[cfg(feature = "smoke-test")]
            smoke_step40_cmd_sent: String::new(),
            #[cfg(feature = "smoke-test")]
            smoke_step40_req_id: 0,
            #[cfg(feature = "smoke-test")]
            smoke_step40_pre_cfi: String::new(),
            busy: false,
            editorial_font_family,
            motion: MotionEngine::new(),
            frame_scheduled: false,
            companion_tab: 0,
            companion_selected_char: 0,
            companion_req_gen: 0,
            companion_preview: None,
            companion_runtime_bounds: std::collections::HashMap::new(),
            companion_rx: None,
            tts_player: None,
            tts_status: tts::TtsStatus::default(),
            tts_segments: Vec::new(),
            tts_ducking_applied: false,
            tts_last_synced_segment: None,
            tts_extra: tts::TtsExtra::default(),
            tts_duck_envelope: tts::DuckEnvelope::default(),
            tts_pending_control: None,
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
            radio_prewarm_attempted_at: None,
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
        let contact_focus = app.online_contact_input.read(cx).focus_handle(cx);
        let scroll_focus_handles = [
            app.comfort_daylight_focus.clone(),
            app.comfort_warm_focus.clone(),
            app.comfort_reduced_motion_focus.clone(),
            app.contact_save_focus.clone(),
            contact_focus,
        ];
        for handle in &scroll_focus_handles {
            let anchor = app.settings_comfort_anchor.clone();
            let sub = window.on_focus_in(handle, cx, move |window, cx| {
                anchor.scroll_to(window, cx);
            });
            app._window_subscriptions.push(sub);
        }
        Self::gc_radio_bg(
            &app.store.root,
            app.store.state.radio.custom_bg_file.as_deref(),
        );
        app.install_native_theme(cx);
        // 命令面板的 Home / End / PageUp / PageDown 必须在 keymap 派发之前拦下
        // （搜索框的 `Input` 上下文绑定与根部的翻页绑定都会先吃掉它们）。
        let modal_view = cx.weak_entity();
        let modal_keys = cx.intercept_keystrokes(move |event, _window, cx| {
            let Some(view) = modal_view.upgrade() else {
                return;
            };
            view.update(cx, |this, cx| {
                this.intercept_palette_navigation_key(&event.keystroke, cx);
                this.intercept_quote_card_keys(&event.keystroke, cx);
            });
        });
        app._window_subscriptions.push(modal_keys);
        window.focus(&app.focus, cx);
        if let Some(tracer) = &app.perf_tracer {
            let features = if cfg!(feature = "smoke-test") {
                "smoke-test"
            } else if cfg!(feature = "ui-test") {
                "ui-test"
            } else {
                "default"
            };
            tracer.log(serde_json::json!({
                "ts_ms": tracer.ts_ms(),
                "kind": "boot",
                "features": features,
                "backend": if cfg!(target_os = "windows") { "gpui-windows-d3d11" } else { "gpui" },
                "window_visible": app.window_visible,
                "window_active": app.window_active,
                "clock_base": "std::time::Instant",
            }));
        }
        if !cfg!(test) {
            let vis_sub = cx.observe_window_visibility(window, |this, vis, window, cx| {
                let next_visible = vis.is_visible();
                if this.window_visible != next_visible {
                    this.window_visible = next_visible;
                    this.on_window_visibility_or_activation_changed(window, cx);
                }
            });
            let act_sub = cx.observe_window_activation(window, |this, window, cx| {
                let next_active = window.is_window_active();
                if this.window_active != next_active {
                    this.window_active = next_active;
                    this.on_window_visibility_or_activation_changed(window, cx);
                }
            });
            app._window_subscriptions.push(vis_sub);
            app._window_subscriptions.push(act_sub);

            // Event-driven wakeup loop: zero timer wakeups when idle (replaces legacy 80ms poll & 900ms radio prewarm).
            let wakeup = app.event_wakeup.clone();
            let window_handle = window.window_handle();
            let view = cx.weak_entity();
            cx.spawn(async move |_, cx| {
                loop {
                    wakeup.notified().await;
                    let Some(view) = view.upgrade() else {
                        break;
                    };
                    let _ = window_handle.update(cx, |_, window, cx| {
                        view.update(cx, |app, cx| {
                            app.record_perf_wakeup("event_signal", false);
                            app.tick(window, cx);
                        });
                    });
                }
            })
            .detach();

            // Smoke-test harness driver runs ONLY when explicitly launched with --smoke-test.
            #[cfg(feature = "smoke-test")]
            if app.smoke {
                let smoke_handle = window.window_handle();
                let smoke_view = cx.weak_entity();
                cx.spawn(async move |_, cx| {
                    loop {
                        futures_timer::Delay::new(Duration::from_millis(80)).await;
                        let Some(view) = smoke_view.upgrade() else {
                            break;
                        };
                        let _ = smoke_handle.update(cx, |_, window, cx| {
                            view.update(cx, |app, cx| app.tick(window, cx));
                        });
                    }
                })
                .detach();
            }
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
        #[cfg(feature = "smoke-test")]
        {
            self.smoke_last_command = match &command {
                BridgeCommand::Open { .. } => "open",
                BridgeCommand::Configure { .. } => "configure",
                BridgeCommand::Locate { .. } => "locate",
                BridgeCommand::Prev {} => "prev",
                BridgeCommand::Next {} => "next",
                BridgeCommand::Restore {} => "restore",
                BridgeCommand::Search { .. } => "search",
                BridgeCommand::Highlight { .. } => "highlight",
                BridgeCommand::Unhighlight { .. } => "unhighlight",
                BridgeCommand::TtsHighlight { .. } => "tts_highlight",
                BridgeCommand::TtsClear {} => "tts_clear",
            }
            .into();
        }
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
            // 内建占位符恒为空：书写区自绘（见 `ReadingApp::new` 里的同一条注释）。
            s.set_placeholder("", window, cx);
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
                    "输入指令，或搜索主题 / 声景 / 导出",
                    "Type a command, or search themes / soundscapes / export",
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
                    "语音模型名（留空由服务决定；本地 Kokoro 可填 kokoro）",
                    "Voice model (blank lets the server decide; Kokoro: kokoro)",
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
        self.opds_extra_hosts_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "额外下载主机（逗号分隔，如：cdn.example.com, nas.example.com）",
                    "Extra download hosts (comma-separated, e.g. cdn.example.com, nas.example.com)",
                ),
                window,
                cx,
            );
        });
        self.online_contact_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "如：reader@example.com 或 https://example.org/glow",
                    "e.g. reader@example.com or https://example.org/glow",
                ),
                window,
                cx,
            );
        });
        self.online_query_input.update(cx, |s, cx| {
            s.set_placeholder(
                ph(
                    "书名或关键词（如：静夜思 / 红楼梦）",
                    "Title or keyword (e.g. Walden / Hamlet)",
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
    pub(super) fn effective_reader_font_size(&self) -> f32 {
        self.store
            .state
            .reader_font_size
            .unwrap_or_else(|| self.theme().font_size)
            .clamp(16.0, 32.0)
    }
    pub(super) fn effective_reader_line_height(&self) -> f32 {
        let clamped = self
            .store
            .state
            .reader_line_height
            .unwrap_or_else(|| self.theme().line_height)
            .clamp(1.5, 2.2);
        (clamped * 100.0).round() / 100.0
    }
    pub(super) fn effective_reader_width(&self) -> u32 {
        self.store
            .state
            .reader_width
            .unwrap_or_else(|| self.theme().width)
            .clamp(540, 820)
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
            font_size: self.effective_reader_font_size(),
            line_height: self.effective_reader_line_height(),
            width: self.effective_reader_width(),
            font_url: t
                .font_asset
                .as_ref()
                .map(|font| format!("{}/theme/{}/{}", platform::origin(), t.id, font)),
            reduced_motion: t.reduced_motion,
            warm_filter: Some(self.effective_warm_filter()),
            locale: Some(self.locale().code().into()),
            focus_mode: Some(self.focus_mode),
            book_title,
            book_style: Some(self.store.state.reader_book_style),
        }
    }
    /// Begin counting ordinary reading time once the book is actually visible.
    pub(super) fn begin_reader_session(&mut self) {
        if self.reader_session_started.is_none()
            && self.page == Page::Reader
            && self.opened
            && self.focus_timer_started.is_none()
            && self.is_window_foreground_visible()
        {
            self.reader_session_started = Some(Instant::now());
        }
    }

    /// Flush the current reading session into the same `reading_sessions` table
    /// used by the quiet timer, so the journal calendar reflects everyday reading.
    pub(super) fn flush_reader_session(&mut self) {
        let Some(started) = self.reader_session_started.take() else {
            return;
        };
        let secs = started.elapsed().as_secs();
        self.record_reader_seconds(secs);
    }

    pub(super) fn record_reader_seconds(&mut self, secs: u64) {
        // The explicit focus timer logs its own full span; do not double count.
        if self.focus_timer_started.is_some() || secs == 0 {
            return;
        }
        // DESIGN §3.1 v2.5：示范书在产生真实阅读位置之前不计入阅读史
        // （时间河流 / 月度静读日历 / 阅读记录）；一旦翻开就按普通书处理。
        if self
            .store
            .state
            .last_book
            .as_deref()
            .and_then(|id| self.store.state.books.iter().find(|book| book.id == id))
            .is_some_and(glow_core::journey::demo_book_is_unopened)
        {
            return;
        }
        let total = self.reader_session_carry_secs.saturating_add(secs);
        let mins = (total / 60) as u32;
        self.reader_session_carry_secs = total % 60;
        if mins == 0 {
            return;
        }
        let today = today_ymd();
        if self.store.add_reading_minutes(mins, &today).is_ok() {
            self.save();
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
        let en = self.locale().is_english();
        let recipe_label = mix.recipe.as_deref().and_then(|recipe_id| {
            crate::soundscape::MIXER_RECIPES
                .iter()
                .find(|(id, _, _)| *id == recipe_id)
                .map(|(id, zh, _)| {
                    crate::soundscape::mixer_recipe_text(id, zh, "", en)
                        .0
                        .to_owned()
                })
        });
        let label = recipe_label.unwrap_or_else(|| {
            if en {
                SoundscapePreset::from_id(self.active_soundscape_preset().id())
                    .filter(|_| !mix.is_silent())
                    .map(|p| p.label_for(true).to_owned())
                    .unwrap_or_else(|| mix.summary_label())
            } else {
                mix.summary_label()
            }
        });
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
    pub(super) fn gallery_image_key_for_theme(t: &ReadingTheme) -> Option<String> {
        if let Some(scene) = Self::scene_asset_for(&t.id) {
            Some(format!("asset:{scene}"))
        } else {
            t.image.as_ref().map(|file| format!("file:{}/{file}", t.id))
        }
    }

    #[allow(dead_code)]
    pub(super) fn all_builtin_gallery_images_ready(&self) -> bool {
        let keys = [
            "asset:scene.png",
            "asset:scene-totoro.png",
            "asset:scene-spirited.png",
            "asset:scene-howl.png",
            "asset:scene-kiki.png",
            "asset:scene-lantern.png",
            "asset:scene-night.png",
            "asset:scene-prism.png",
        ];
        keys.iter().all(|k| {
            matches!(
                self.gallery_images.get(*k),
                Some(GalleryImageState::Ready(_))
            )
        })
    }

    pub(super) fn ensure_gallery_images_loaded(&mut self, cx: &mut Context<Self>) {
        let themes = self.all_themes();
        for theme in themes {
            if let Some(scene) = Self::scene_asset_for(&theme.id) {
                let key = format!("asset:{scene}");
                if self.gallery_images.contains_key(&key) {
                    continue;
                }
                self.gallery_images
                    .insert(key.clone(), GalleryImageState::Loading);
                let task = cx.background_executor().spawn(async move {
                    let bytes = AssetSource::load(&platform::Assets, scene)
                        .map_err(|e| e.to_string())?
                        .ok_or_else(|| format!("missing scene asset: {scene}"))?;
                    decode_png_to_render_image(&bytes).map_err(|e| e.to_string())
                });
                cx.spawn(async move |this, cx| {
                    let decoded = task.await;
                    let _ = this.update(cx, |this, cx| {
                        let next = match decoded {
                            Ok(render_img) => GalleryImageState::Ready(render_img),
                            Err(err) => GalleryImageState::Failed(err),
                        };
                        this.gallery_images.insert(key, next);
                        cx.notify();
                    });
                })
                .detach();
            } else if let Some(image_file) = &theme.image {
                let key = format!("file:{}/{image_file}", theme.id);
                if self.gallery_images.contains_key(&key) {
                    continue;
                }
                let path = self
                    .store
                    .root
                    .join("themes")
                    .join(&theme.id)
                    .join(image_file);
                let is_png = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("png"));
                if is_png {
                    self.gallery_images
                        .insert(key.clone(), GalleryImageState::Loading);
                    let task = cx.background_executor().spawn(async move {
                        let bytes = fs::read(&path).map_err(|e| e.to_string())?;
                        decode_png_to_render_image(&bytes).map_err(|e| e.to_string())
                    });
                    cx.spawn(async move |this, cx| {
                        let decoded = task.await;
                        let _ = this.update(cx, |this, cx| {
                            let next = match decoded {
                                Ok(render_img) => GalleryImageState::Ready(render_img),
                                Err(err) => GalleryImageState::Failed(err),
                            };
                            this.gallery_images.insert(key, next);
                            cx.notify();
                        });
                    })
                    .detach();
                } else if !path.exists() {
                    self.gallery_images.insert(
                        key,
                        GalleryImageState::Failed("image file not found".into()),
                    );
                }
            }
        }
    }

    pub(super) fn retry_gallery_image(&mut self, key: &str, cx: &mut Context<Self>) {
        self.gallery_images.remove(key);
        self.ensure_gallery_images_loaded(cx);
        cx.notify();
    }

    pub(super) fn current_study_resume_book(&self) -> Option<(usize, &glow_core::Book)> {
        let has_valid_resume = |book: &glow_core::Book| {
            let valid_loc = book
                .location
                .as_ref()
                .is_some_and(|l| glow_core::model::valid_cfi(&l.cfi));
            let invalid_loc = book
                .location
                .as_ref()
                .is_some_and(|l| !glow_core::model::valid_cfi(&l.cfi));
            if invalid_loc {
                return false;
            }
            valid_loc || book.progress.is_some_and(|p| p > 0.0)
        };
        if let Some(last_id) = self.store.state.last_book.as_ref()
            && let Some((idx, book)) = self
                .store
                .state
                .books
                .iter()
                .enumerate()
                .find(|(_, b)| &b.id == last_id)
            && has_valid_resume(book)
        {
            return Some((idx, book));
        }
        self.store
            .state
            .books
            .iter()
            .enumerate()
            .filter(|(_, b)| has_valid_resume(b))
            .max_by(|(idx_a, a), (idx_b, b)| {
                a.updated_at
                    .as_deref()
                    .unwrap_or("")
                    .cmp(b.updated_at.as_deref().unwrap_or(""))
                    .then_with(|| idx_b.cmp(idx_a))
            })
    }

    /// Detects a book whose saved resume location has a corrupted/invalid CFI so Study can show
    /// a non-destructive recovery prompt (Retry / Open TOC) without losing the old location (D115).
    pub(super) fn invalid_study_resume_book(&self) -> Option<(usize, &glow_core::Book)> {
        if let Some(last_id) = self.store.state.last_book.as_ref()
            && let Some((idx, book)) = self
                .store
                .state
                .books
                .iter()
                .enumerate()
                .find(|(_, b)| &b.id == last_id)
            && book
                .location
                .as_ref()
                .is_some_and(|l| !glow_core::model::valid_cfi(&l.cfi))
        {
            return Some((idx, book));
        }
        self.store.state.books.iter().enumerate().find(|(_, b)| {
            b.location
                .as_ref()
                .is_some_and(|l| !glow_core::model::valid_cfi(&l.cfi))
        })
    }
    fn resume_excerpt(ctx: &glow_core::book_context::SpoilerSafeContext) -> Option<String> {
        if ctx.total_read_chars == 0 || ctx.recent_tail.trim().is_empty() {
            return None;
        }
        let mut picked = Vec::new();
        for para in ctx.recent_tail.lines().rev() {
            let clean = para.trim();
            if clean.is_empty() || clean == ctx.cutoff_chapter_title.trim() {
                continue;
            }
            picked.push(clean);
            if picked.iter().map(|p| p.chars().count()).sum::<usize>() >= 120 || picked.len() >= 2 {
                break;
            }
        }
        picked.reverse();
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
    }
    pub(super) fn reader_available_width(&self, window: &Window) -> f32 {
        let chrome_w = if self.is_sidebar_visible() {
            184.
        } else if self.show_sidebar_edge_trigger() {
            36.
        } else {
            0.
        };
        (f32::from(window.viewport_size().width) - chrome_w).max(0.0)
    }
    pub(super) fn echo_side_by_side(&self, window: &Window) -> bool {
        self.reader_available_width(window) >= 916.0
    }
    fn is_narrow_reader(&self, window: &Window) -> bool {
        self.reader_available_width(window) - 364. < 640.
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
    fn capture_current_focus(&self, window: &Window, cx: &App) -> Option<FocusHandle> {
        let candidates = [
            self.mood_input.read(cx).focus_handle(cx),
            self.search_input.read(cx).focus_handle(cx),
            self.shelf_search.read(cx).focus_handle(cx),
            self.journal_search.read(cx).focus_handle(cx),
            self.highlight_note_input.read(cx).focus_handle(cx),
            self.mixer_trigger_focus.clone(),
            self.focus.clone(),
        ];
        for handle in candidates {
            if handle.is_focused(window) {
                return Some(handle);
            }
        }
        for handle in &self.slider_focuses {
            if handle.is_focused(window) {
                return Some(handle.clone());
            }
        }
        None
    }
    fn open_modal(&mut self, modal: ActiveModal, window: &mut Window, cx: &mut Context<Self>) {
        if self.active_modal.is_none() {
            self.modal_return_focus = self.capture_current_focus(window, cx);
        }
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
        if matches!(self.active_modal, Some(ActiveModal::QuoteCard(_))) {
            self.quote_card_from_journal = false;
            self.quote_card_companion_bound = None;
            self.quote_card_long_draft = None;
            self.quote_card_preview = None;
            self.quote_card_preview_error = None;
            self.quote_card_preview_note = None;
            self.quote_card_export = QuoteCardExport::Template(QuoteCardTemplate::Classic);
        }
        if let Some(modal_err) = self.modal_error.take()
            && self.error.as_deref() == Some(modal_err.as_str())
        {
            self.error = None;
        }
        self.active_modal = None;
        if let Some(prev_focus) = self.modal_return_focus.take() {
            window.focus(&prev_focus, cx);
        } else {
            window.focus(&self.focus, cx);
        }
    }
    pub(super) fn app_now(&self) -> Instant {
        #[cfg(any(test, feature = "ui-test"))]
        if let Some(fixed) = self.test_clock_now {
            return fixed;
        }
        Instant::now()
    }
    pub(super) fn app_utc_now(&self) -> time::OffsetDateTime {
        #[cfg(any(test, feature = "ui-test"))]
        if let Some(fixed) = self.test_utc_now {
            return fixed;
        }
        time::OffsetDateTime::now_utc()
    }
    pub(super) fn invalidate_sensitive_state_on_lock(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.journal_lock_epoch = self.journal_lock_epoch.wrapping_add(1);
        self.echo_ai_req_gen = self.echo_ai_req_gen.wrapping_add(1);
        self.footnote_ai_req_gen = self.footnote_ai_req_gen.wrapping_add(1);
        self.companion_req_gen = self.companion_req_gen.wrapping_add(1);
        self.completion_letter_req_gen = self.completion_letter_req_gen.wrapping_add(1);
        self.close_journal_secondary_layers();
        self.clear_journal_undo();
        self.mood_rx = None;
        self.mood_reply = None;
        self.mood_unsaved = None;
        self.echo_ai_rx = None;
        self.echo_ai_preview = None;
        self.echo_memories.clear();
        self.echo_memory_state = EchoMemoryLookupState::Idle;
        self.focused_journal_entry_id = None;
        self.journal_jump_return = None;
        self.journal_entry_ai_req_gen = self.journal_entry_ai_req_gen.wrapping_add(1);
        self.journal_entry_ai_preview = None;
        self.journal_entry_ai_pending = None;
        self.journal_entry_ai_rx = None;
        self.journal_entry_ai_error = None;
        self.echo = None;
        self.echo_saved = false;
        self.footnote_ai_rx = None;
        self.footnote_ai_preview = None;
        self.footnote_ai_reply = None;
        self.companion_rx = None;
        self.companion_preview = None;
        self.spoilers.remove("__echo_ai_preview");
        self.spoilers.remove("__echo_footnote_open");
        self.spoilers.remove("__footnote_ai_preview");
        if self.drawer == "echo" {
            self.drawer.clear();
        }
        if self.completion_ui_state.is_some() && self.highlight_note_target.is_none() {
            self.highlight_note_input
                .update(cx, |s, cx| s.set_value("", window, cx));
        }
        self.completion_letter_rx_book_id = None;
        self.completion_draft_letter.clear();
        self.close_completion_session(window, cx);
        let should_close_modal = matches!(
            self.active_modal,
            Some(ActiveModal::Confirm(
                ConfirmAction::DeleteJournalEntry(_) | ConfirmAction::ClearJournal
            ))
        ) || (self.quote_card_from_journal
            && matches!(self.active_modal, Some(ActiveModal::QuoteCard(_))));
        if should_close_modal {
            self.close_modal(window, cx);
        }
        self.quote_card_from_journal = false;
        self.last_diagnostics_note = None;
        // 旅程 / 手账派生缓存（DESIGN §5）：上锁即作废，解锁后重新取数。
        self.journey.note_saved = None;
        self.journey.note_input = None;
        *self.journal_prompt_line.borrow_mut() = None;
        *self.journal_draft_disk.borrow_mut() = None;
    }
    pub(super) fn notifying_channel<T>(&self) -> (NotifyingSender<T>, mpsc::Receiver<T>) {
        let (tx, rx) = mpsc::channel();
        (
            NotifyingSender {
                tx,
                wakeup: self.event_wakeup.clone(),
            },
            rx,
        )
    }

    // ───────────────────────────── 书海（M2 · DESIGN §3.4） ─────────────────────────────

    /// UA 联系方式的本机专用文件（纯文本单行）。
    ///
    /// 个人数据：**不进** `state.json` / `SyncSnapshot` / 备份包 / 诊断报告。
    pub(super) fn online_contact_path(root: &std::path::Path) -> std::path::PathBuf {
        root.join("online-contact.txt")
    }

    /// 读入本机联系方式；文件不存在 / 读失败 / 为空 / 超长一律视为「未设置」（用默认 UA，不报错、不编造）。
    pub(super) fn load_online_contact(root: &std::path::Path) -> String {
        std::fs::read_to_string(Self::online_contact_path(root))
            .ok()
            .map(|text| text.trim().to_owned())
            .filter(|text| {
                !text.is_empty() && text.chars().count() <= glow_core::online::MAX_CONTACT_LENGTH
            })
            .unwrap_or_default()
    }

    /// 命令层硬禁用：core 门禁（网络加固完成 ∧ DESIGN 首行 v2.4）；ui-test 可显式关掉做负向断言。
    pub(super) fn online_commands_enabled(&self) -> bool {
        #[cfg(all(test, feature = "ui-test"))]
        if let Some(override_gate) = self.online_gate_override {
            return override_gate;
        }
        glow_core::online::online_enabled()
    }

    /// 硬禁用时**直接**返回 core 的中文文案：不建 rx、不起线程、不发网络。
    pub(super) fn ensure_online_enabled(&self) -> anyhow::Result<()> {
        if self.online_commands_enabled() {
            return Ok(());
        }
        anyhow::bail!(glow_core::online::ONLINE_DISABLED_MESSAGE_ZH)
    }

    pub(super) fn online_now_secs(&self) -> u64 {
        #[cfg(any(test, feature = "ui-test"))]
        if let Some(now) = self.test_utc_now {
            return now.unix_timestamp().max(0) as u64;
        }
        time::OffsetDateTime::now_utc().unix_timestamp().max(0) as u64
    }

    pub(super) fn online_registry(&self) -> glow_core::online::ProviderRegistry {
        glow_core::online::ProviderRegistry::with_user_opds_feeds(
            self.store.state.opds_feeds.clone(),
        )
    }

    /// 书海上下文：在线 provider 永远走 `Production`；只有用户已确认的自建书源主机
    /// （目录主机 ∪ 显式登记的额外下载主机）被放宽。
    pub(super) fn online_context(&self) -> glow_core::online::ProviderContext {
        glow_core::online::ProviderContext::new(
            glow_core::online::default_cache_dir(&self.store.root),
            glow_core::netguard::NetworkPolicy::Production,
            self.online_now_secs(),
        )
        .with_user_feed_hosts(glow_core::online::user_feed_hosts_from_feeds(
            &self.store.state.opds_feeds,
        ))
        // 用户自己提供的联系方式；空 / 非法时 core 保持默认 UA（不报错、不编造）。
        .with_contact(&self.online_contact)
    }

    /// 已登记书源（白名单）展示信息；不联网。
    pub(super) fn online_sources(&self) -> Vec<OnlineSourceInfo> {
        let registry = self.online_registry();
        registry
            .registrations()
            .iter()
            .map(|registration| {
                let capabilities = registration.provider.capabilities();
                OnlineSourceInfo {
                    id: registration.id.clone(),
                    source_name: registration.source_name.clone(),
                    license: registration.license.clone(),
                    docs_url: registration.docs_url.clone(),
                    tos_reviewed_at: registration.tos_reviewed_at.clone(),
                    allowed_hosts: registration.allowed_hosts.clone(),
                    download: capabilities.download,
                    formats: capabilities.formats,
                }
            })
            .collect()
    }

    /// 本地目录快照登记的 provenance（只读本地缓存文件，不联网）。
    pub(super) fn online_snapshot_provenance(&self) -> Option<glow_core::online::ProvenanceRecord> {
        let path = glow_core::online::default_cache_dir(&self.store.root)
            .join(glow_core::online::GUTENBERG_PROVENANCE_FILE);
        let text = std::fs::read_to_string(path).ok()?;
        serde_json::from_str(&text).ok()
    }

    pub(super) fn online_snapshot_recorded_sha(&self) -> Option<String> {
        self.online_snapshot_provenance()
            .map(|record| record.sha256)
            .filter(|sha| !sha.is_empty())
    }

    /// 后台任务：`notifying_channel` + `std::thread::spawn`（与 OPDS / RSS 同一范式）。
    fn spawn_online_worker<T: Send + 'static>(
        &mut self,
        job: impl FnOnce() -> T + Send + 'static,
    ) -> mpsc::Receiver<T> {
        let (tx, rx) = self.notifying_channel();
        #[cfg(all(test, feature = "ui-test"))]
        {
            self.online_worker_spawns = self.online_worker_spawns.wrapping_add(1);
        }
        std::thread::spawn(move || {
            let _ = tx.send(job());
        });
        rx
    }

    /// 当前选中行的下载阶段（主 / 次操作集合）。
    pub(super) fn online_detail_actions(&self) -> OnlineDetailActions {
        let Some(entry) = self.online_selected else {
            return OnlineDetailActions::Download;
        };
        if matches!(
            &self.online_dock,
            Some(OnlineDockState::Downloading { entry: busy, .. }) if *busy == entry
        ) {
            return OnlineDetailActions::Downloading;
        }
        if self.online_outcome_entry != Some(entry) {
            return OnlineDetailActions::Download;
        }
        match self.online_outcome.as_ref() {
            Some(OnlineOutcome::Done { .. }) => OnlineDetailActions::Done,
            Some(OnlineOutcome::Failed {
                retryable: true, ..
            }) => OnlineDetailActions::Retry,
            Some(OnlineOutcome::ExternalBrowser { .. }) => OnlineDetailActions::ExternalBrowser,
            Some(OnlineOutcome::Failed { .. })
            | Some(OnlineOutcome::RateLimited { .. })
            | Some(OnlineOutcome::HumanVerification)
            | Some(OnlineOutcome::AuthRequired)
            | Some(OnlineOutcome::Unavailable { .. })
            | Some(OnlineOutcome::Cancelled) => OnlineDetailActions::Notice,
            None => OnlineDetailActions::Download,
        }
    }

    /// 覆盖层（信笺 / 来源笺）内参与 Tab 循环的焦点句柄，顺序即 Tab 序。
    pub(super) fn online_layer_focus_targets(&self) -> Vec<FocusHandle> {
        if self.online_source_sheet_open {
            // 替代源按钮数 = 已登记书源数 + 本地导入（上限 ONLINE_SOURCE_SHEET_OPTIONS）。
            let options = (self.online_sources().len() + 1).min(ONLINE_SOURCE_SHEET_OPTIONS);
            let mut targets = vec![self.online_focus.sheet_title.clone()];
            targets.extend(
                self.online_focus
                    .sheet_sources
                    .iter()
                    .take(options)
                    .cloned(),
            );
            targets.push(self.online_focus.sheet_copy.clone());
            targets.push(self.online_focus.sheet_close.clone());
            return targets;
        }
        if self.online_detail_open {
            let mut targets = vec![self.online_focus.detail_title.clone()];
            match self.online_detail_actions() {
                OnlineDetailActions::Download | OnlineDetailActions::Notice => {
                    targets.push(self.online_focus.detail_primary.clone());
                }
                OnlineDetailActions::Done
                | OnlineDetailActions::Retry
                | OnlineDetailActions::ExternalBrowser => {
                    targets.push(self.online_focus.detail_primary.clone());
                    targets.push(self.online_focus.detail_secondary.clone());
                }
                OnlineDetailActions::Downloading => {
                    targets.push(self.online_focus.detail_secondary.clone());
                }
            }
            targets.push(self.online_focus.detail_close.clone());
            return targets;
        }
        Vec::new()
    }

    /// 覆盖层内的 Tab / Shift+Tab 循环：只在当前层的句柄里转，不逃到背景。
    pub(super) fn cycle_online_layer_focus(
        &mut self,
        forward: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let targets = self.online_layer_focus_targets();
        if targets.is_empty() {
            return;
        }
        let current = targets.iter().position(|handle| handle.is_focused(window));
        let next = match (current, forward) {
            (Some(idx), true) => (idx + 1) % targets.len(),
            (Some(idx), false) => (idx + targets.len() - 1) % targets.len(),
            (None, true) => 0,
            (None, false) => targets.len() - 1,
        };
        window.focus(&targets[next], cx);
        cx.notify();
    }

    /// 关闭信笺后把焦点还给原行（Esc / 关闭钮 / 遮罩同一路径）。
    pub(super) fn focus_online_row(
        &self,
        entry: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match entry.and_then(|idx| self.online_focus.rows.get(idx).cloned()) {
            Some(handle) => window.focus(&handle, cx),
            None => window.focus(&self.focus, cx),
        }
    }

    pub(super) fn online_layer_visible(&self) -> bool {
        self.page == Page::Shelf
            && self.shelf_tab == ShelfTab::Online
            && (self.online_detail_open || self.online_source_sheet_open)
    }

    pub(super) fn is_window_foreground_visible(&self) -> bool {
        self.window_visible && self.window_active
    }

    pub(super) fn record_perf_wakeup(&self, source: &'static str, notified: bool) {
        if let Some(tracer) = &self.perf_tracer {
            tracer.log(serde_json::json!({
                "ts_ms": tracer.ts_ms(),
                "kind": "wakeup",
                "source": source,
                "notified": notified,
                "page": format!("{:?}", self.page),
            }));
        }
    }

    pub(super) fn record_perf_radio_webview(&self, event: &'static str) {
        if let Some(tracer) = &self.perf_tracer {
            tracer.log(serde_json::json!({
                "ts_ms": tracer.ts_ms(),
                "kind": "radio_webview",
                "event": event,
                "page": format!("{:?}", self.page),
                "radio_wv_created": self.radio_webview.is_some() || self.radio_webview_creating,
                "radio_wv_ready": self.radio_webview_ready,
                "window_visible": self.window_visible,
                "window_active": self.window_active,
            }));
        }
    }

    pub(super) fn record_perf_motion_frame(&self, reason: &'static str) {
        if let Some(tracer) = &self.perf_tracer {
            tracer.log(serde_json::json!({
                "ts_ms": tracer.ts_ms(),
                "kind": "motion_frame_request",
                "count": self.motion_frame_requests,
                "reason": reason,
                "page": format!("{:?}", self.page),
            }));
        }
    }

    /// Book-open timeline for `GLOW_PERF_TRACE_FILE`: click -> bytes -> command -> opened.
    pub(super) fn record_perf_open(&self, event: &'static str, book_id: Option<&str>) {
        if let Some(tracer) = &self.perf_tracer {
            tracer.log(serde_json::json!({
                "ts_ms": tracer.ts_ms(),
                "kind": "book_open",
                "event": event,
                "book_id": book_id,
                "page": format!("{:?}", self.page),
            }));
        }
    }

    /// Page-switch timeline: click -> the first frame of the new page.
    pub(super) fn record_perf_page(&self, event: &'static str, page: &Page) {
        if let Some(tracer) = &self.perf_tracer {
            tracer.log(serde_json::json!({
                "ts_ms": tracer.ts_ms(),
                "kind": "page_switch",
                "event": event,
                "page": format!("{page:?}"),
                "render_count": self.perf_render_count,
            }));
        }
    }

    pub(super) fn on_window_visibility_or_activation_changed(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(tracer) = &self.perf_tracer {
            tracer.log(serde_json::json!({
                "ts_ms": tracer.ts_ms(),
                "kind": "window_state",
                "visible": self.window_visible,
                "active": self.window_active,
                "page": format!("{:?}", self.page),
            }));
        }
        let fg = self.is_window_foreground_visible();
        // Ordinary reading time only accrues while the reader is foreground-visible.
        // Minimizing or switching away flushes the span; returning starts a new one.
        if self.page == Page::Reader {
            if fg {
                self.begin_reader_session();
            } else {
                self.flush_reader_session();
            }
        }
        if self.page == Page::Radio {
            if !fg {
                self.park_radio_webview(cx);
                self.radio_webview_was_visible = false;
                if self.radio_webview_ready {
                    self.record_perf_radio_webview("set_active_false");
                    self.send_radio(RadioBridgeCommand::SetActive { active: false }, cx);
                }
            } else {
                let ready_vis = self.is_radio_webview_ready_visible();
                self.radio_webview_was_visible = ready_vis;
                if ready_vis {
                    if let Some(view) = &self.radio_webview {
                        view.update(cx, |v, _| v.show());
                    }
                    self.record_perf_radio_webview("show");
                    self.record_perf_radio_webview("set_active_true");
                    self.sync_radio_state_if_changed(cx);
                    self.send_radio(RadioBridgeCommand::SetActive { active: true }, cx);
                    self.ensure_radio_telemetry_loop(window, cx);
                }
            }
        }
        self.schedule_next_deadline_wakeup(window, cx);
        cx.notify();
    }

    /// Computes the earliest genuine business deadline requiring a future wakeup.
    /// Returns `None` when the app is idle so zero background timer wakeups occur.
    pub(super) fn next_deadline_wakeup(&self) -> Option<(Duration, &'static str)> {
        let mut best: Option<(Duration, &'static str)> = None;
        let mut consider = |delay: Duration, source: &'static str| {
            let clamped = delay.max(Duration::from_millis(16));
            if best.is_none_or(|(cur, _)| clamped < cur) {
                best = Some((clamped, source));
            }
        };

        let fg = self.is_window_foreground_visible();

        if self.notice.is_some()
            && let Some(set_at) = self.notice_set_at
        {
            let rem = Duration::from_millis(3500).saturating_sub(set_at.elapsed());
            consider(rem, "notice_dismiss");
        }
        if self.page == Page::Radio
            && self.error.is_none()
            && let Some(set_at) = self.radio_toast_at
        {
            let rem = Duration::from_millis(2800).saturating_sub(set_at.elapsed());
            consider(rem, "radio_toast_dismiss");
        }
        if self.dirty {
            let rem = Duration::from_millis(800).saturating_sub(self.last_save.elapsed());
            consider(rem, "debounced_save");
        }
        if let Some(until) = self.radio_tune_debounce_until {
            let rem = until.saturating_duration_since(Instant::now());
            consider(rem, "radio_tune_debounce");
        }
        if self.page == Page::Reader
            && !self.opened
            && !self.reader_retry_used
            && !self.busy
            && self.active_modal.is_none()
            && let Some(started) = self.reader_load_started
        {
            let rem = Duration::from_secs(20).saturating_sub(started.elapsed());
            consider(rem, "reader_stall_recovery");
        }
        if !self.fading_audio.is_empty() || self.chime_audio.is_some() {
            consider(Duration::from_millis(900), "audio_sink_cleanup");
        }
        if let Some(started) = self.breathing_started {
            let elapsed = started.elapsed();
            let total = Duration::from_secs(60);
            if elapsed >= total {
                consider(Duration::ZERO, "breathing_complete");
            } else {
                let rem = total.saturating_sub(elapsed);
                consider(rem, "breathing_complete");
                // In reduced-motion mode on visible Journal, wake only at visible second boundary.
                // In full-motion mode on visible Journal, on_next_frame already drives the orb;
                // off-page or backgrounded, only the single completion deadline wakes the app.
                if fg && self.page == Page::Journal && self.theme().reduced_motion {
                    let sub_ms = (elapsed.as_millis() % 1000) as u64;
                    let to_next_sec = Duration::from_millis((1000 - sub_ms).max(16));
                    consider(to_next_sec.min(rem), "breathing_visible_sec");
                }
            }
        }
        if let Some(started) = self.focus_timer_started {
            let elapsed = started.elapsed();
            let total = Duration::from_secs(self.focus_timer_total_secs as u64);
            if elapsed >= total {
                consider(Duration::ZERO, "focus_timer_complete");
            } else {
                let rem = total.saturating_sub(elapsed);
                consider(rem, "focus_timer_complete");
                let modal_visible =
                    fg && matches!(self.active_modal, Some(ActiveModal::FocusTimer));
                if modal_visible {
                    let sub_ms = (elapsed.as_millis() % 1000) as u64;
                    let to_next_sec = Duration::from_millis((1000 - sub_ms).max(16));
                    consider(to_next_sec.min(rem), "focus_timer_visible_sec");
                } else if self.store.state.tts.sleep_with_timer {
                    if rem > Duration::from_secs(60) {
                        consider(
                            rem.saturating_sub(Duration::from_secs(60)),
                            "focus_timer_fade_start",
                        );
                    } else {
                        let sub_ms = (elapsed.as_millis() % 1000) as u64;
                        let to_next_sec = Duration::from_millis((1000 - sub_ms).max(16));
                        consider(to_next_sec.min(rem), "focus_timer_fade_step");
                    }
                }
            }
        }
        // 「读到本章末」睡眠定时：只有当音频真的在前进时才预约唤醒（暂停时不空转）。
        if let Some(sleep) = self.sleep_chapter_end
            && self.tts_status.active
            && !self.tts_status.paused
        {
            let remaining = sleep.remaining_secs(
                &self.tts_segments,
                self.store.state.tts.rate,
                Instant::now(),
            );
            if self.is_window_foreground_visible()
                && matches!(self.active_modal, Some(ActiveModal::FocusTimer))
            {
                consider(Duration::from_secs(1), "sleep_chapter_end_visible_sec");
            }
            if remaining > tts::SLEEP_FADE_SECS {
                consider(
                    Duration::from_secs((remaining - tts::SLEEP_FADE_SECS) as u64),
                    "sleep_chapter_end_fade_start",
                );
            } else if remaining > 0 {
                consider(Duration::from_secs(1), "sleep_chapter_end_fade_step");
            }
        }
        if let Some(started) = self.radio_sleep_started {
            let elapsed = started.elapsed();
            let total = Duration::from_secs(self.radio_sleep_total_secs as u64);
            if elapsed >= total {
                consider(Duration::ZERO, "radio_sleep_complete");
            } else {
                let rem = total.saturating_sub(elapsed);
                consider(rem, "radio_sleep_complete");
                if rem <= Duration::from_secs(60) {
                    let sub_ms = (elapsed.as_millis() % 1000) as u64;
                    let to_next_sec = Duration::from_millis((1000 - sub_ms).max(16));
                    consider(to_next_sec.min(rem), "radio_sleep_fade_step");
                } else {
                    consider(
                        rem.saturating_sub(Duration::from_secs(60)),
                        "radio_sleep_fade_start",
                    );
                    if fg && self.page == Page::Radio {
                        if self.is_radio_webview_ready_visible() {
                            // WebView radio displays remaining minutes (ceil(rem/60))
                            let rem_ms = rem.as_millis() as u64;
                            let mod_min = rem_ms % 60_000;
                            let to_next_min = if mod_min == 0 { 60_000 } else { mod_min };
                            consider(
                                Duration::from_millis(to_next_min),
                                "radio_sleep_visible_min",
                            );
                        } else {
                            let sub_ms = (elapsed.as_millis() % 1000) as u64;
                            let to_next_sec = Duration::from_millis((1000 - sub_ms).max(16));
                            consider(to_next_sec.min(rem), "radio_sleep_visible_sec");
                        }
                    }
                }
            }
        }
        best
    }

    pub(super) fn schedule_next_deadline_wakeup(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.deadline_wakeup_gen = self.deadline_wakeup_gen.wrapping_add(1);
        if cfg!(test) {
            return;
        }
        let Some((delay, source)) = self.next_deadline_wakeup() else {
            return;
        };
        let expected_gen = self.deadline_wakeup_gen;
        let window_handle = window.window_handle();
        let view = cx.weak_entity();
        cx.spawn(async move |_, cx| {
            futures_timer::Delay::new(delay).await;
            let Some(view) = view.upgrade() else {
                return;
            };
            let _ = window_handle.update(cx, |_, window, cx| {
                view.update(cx, |app, cx| {
                    if app.deadline_wakeup_gen != expected_gen {
                        return;
                    }
                    app.record_perf_wakeup(source, false);
                    app.tick(window, cx);
                });
            });
        })
        .detach();
    }

    pub(super) fn save_radio_return_point(&mut self, window: &Window, cx: &Context<Self>) {
        if self.page == Page::Radio || self.radio_return_point.is_some() {
            return;
        }
        let book_id = self.active_book.clone();
        let book_cfi = book_id.as_deref().and_then(|bid| {
            self.store
                .state
                .books
                .iter()
                .find(|b| b.id == bid)
                .and_then(|b| b.location.as_ref().map(|loc| loc.cfi.clone()))
        });
        self.radio_return_point = Some(RadioReturnPoint {
            origin_page: self.page.clone(),
            book_id,
            book_cfi,
            focus_mode: self.focus_mode,
            shelf_tab: self.shelf_tab,
            shelf_filter: self.shelf_filter,
            shelf_search_open: self.shelf_search_open,
            shelf_discover_open: self.shelf_discover_open,
            journal_filter: self.journal_filter,
            journal_search_open: self.journal_search_open,
            journal_scroll_offset: self.mood_scroll.offset(),
            return_focus: window.focused(cx),
        });
    }

    pub(super) fn return_from_radio(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ret = self.radio_return_point.take();
        self.park_radio_webview(cx);
        self.radio_webview_was_visible = false;
        if self.radio_webview_ready {
            self.record_perf_radio_webview("set_active_false");
            self.send_radio(RadioBridgeCommand::SetActive { active: false }, cx);
        }
        self.radio_pure_glow = false;
        self.radio_dial_dragging = false;
        self.radio_drag_mhz = None;
        self.radio_vol_dragging = false;

        let Some(ret) = ret else {
            self.page = Page::Shelf;
            self.page_transition_at = Instant::now();
            self.install_native_theme(cx);
            window.focus(&self.focus, cx);
            self.schedule_next_deadline_wakeup(window, cx);
            cx.notify();
            return;
        };

        match ret.origin_page {
            Page::Reader => {
                let target_book = ret
                    .book_id
                    .as_deref()
                    .filter(|bid| self.store.state.books.iter().any(|b| b.id == *bid))
                    .map(str::to_owned);
                if let Some(bid) = target_book {
                    self.focus_mode = ret.focus_mode;
                    if self.active_book.as_deref() == Some(bid.as_str()) {
                        self.page = Page::Reader;
                        if let Some(cfi) = ret.book_cfi.as_deref().filter(|c| !c.is_empty())
                            && let Some(b) = self.store.state.books.iter_mut().find(|b| b.id == bid)
                            && b.location.as_ref().map(|l| l.cfi.as_str()) != Some(cfi)
                        {
                            b.location = Some(Location {
                                book_id: bid.clone(),
                                cfi: cfi.to_owned(),
                            });
                        }
                    } else {
                        if let Some(cfi) = ret.book_cfi.as_deref().filter(|c| !c.is_empty())
                            && let Some(b) = self.store.state.books.iter_mut().find(|b| b.id == bid)
                        {
                            b.location = Some(Location {
                                book_id: bid.clone(),
                                cfi: cfi.to_owned(),
                            });
                        }
                        if self.open(&bid, window, cx).is_err() {
                            self.page = Page::Shelf;
                        }
                    }
                } else {
                    self.page = Page::Shelf;
                }
            }
            Page::Journal => {
                self.page = Page::Journal;
                // Re-check privacy lock on return; never leak entries when locked while preserving draft.
                if self.store.state.journal_locked {
                    self.invalidate_sensitive_state_on_lock(window, cx);
                } else {
                    self.journal_filter = ret.journal_filter;
                    self.journal_search_open = ret.journal_search_open;
                    self.mood_scroll.set_offset(ret.journal_scroll_offset);
                }
            }
            Page::Shelf => {
                self.page = Page::Shelf;
                self.shelf_tab = ret.shelf_tab;
                self.shelf_filter = ret.shelf_filter;
                self.shelf_search_open = ret.shelf_search_open;
                self.shelf_discover_open = ret.shelf_discover_open;
            }
            Page::Themes => {
                self.page = Page::Themes;
                self.ensure_gallery_images_loaded(cx);
            }
            Page::Radio => {
                self.page = Page::Shelf;
            }
            Page::Journey => {
                self.page = Page::Shelf;
            }
        }
        self.page_transition_at = Instant::now();
        self.install_native_theme(cx);
        if let Some(focus) = ret.return_focus {
            window.focus(&focus, cx);
        } else {
            window.focus(&self.focus, cx);
        }
        if !self.pending_journal_deletes.is_empty() {
            self.schedule_next_undo_wakeup(window, cx);
        }
        self.schedule_next_deadline_wakeup(window, cx);
        cx.notify();
    }

    #[allow(dead_code)]
    pub(super) fn has_visible_companion(&self) -> bool {
        false
    }
    #[allow(dead_code)]
    pub(super) fn should_track_pointer(&self) -> bool {
        false
    }
    fn handle_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // 旅程页没有子层，Esc 直接原路返回并恢复手账滚动位置。
        if self.page == Page::Journey {
            self.return_from_journey(window, cx);
            return;
        }
        // 书海层（最顶层优先）：来源笺 → 信笺（还焦原行）→ 清搜索 → 才轮到收找书。
        if self.page == Page::Shelf && self.shelf_tab == ShelfTab::Online {
            if self.online_source_sheet_open {
                self.act(Action::OnlineCloseSourceSheet, window, cx);
                return;
            }
            if self.online_detail_open {
                self.act(Action::OnlineCloseDetail, window, cx);
                return;
            }
            if !self.online_query_input.read(cx).value().trim().is_empty()
                || !self.online_results.is_empty()
            {
                self.act(Action::OnlineClear, window, cx);
                return;
            }
        }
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
        } else if self.page == Page::Journal && self.spoilers.remove("__journal_more_open") {
            window.focus(&self.focus, cx);
            cx.notify();
        } else if self.page == Page::Journal
            && (self.journal_breathing_open
                || self.spoilers.contains("__journal_drawer_calendar")
                || self.spoilers.contains("__journal_drawer_postcard")
                || self.journal_search_open)
        {
            self.close_journal_secondary_layers();
            self.journal_search_open = false;
            window.focus(&self.focus, cx);
            cx.notify();
        } else if self.page == Page::Shelf
            && (self.shelf_search_open
                || self.shelf_discover_open
                || self.shelf_tab != ShelfTab::Library)
        {
            if self.shelf_search_open {
                self.shelf_search_open = false;
                self.shelf_filter = ShelfFilter::All;
                self.shelf_search
                    .update(cx, |s, cx| s.set_value("", window, cx));
            } else {
                self.shelf_discover_open = false;
                self.shelf_tab = ShelfTab::Library;
            }
            window.focus(&self.focus, cx);
            cx.notify();
        } else if !matches!(self.page, Page::Reader | Page::Radio) && !self.sidebar_collapsed {
            self.sidebar_collapsed = true;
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
        } else if self.page == Page::Radio {
            self.return_from_radio(window, cx);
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
    fn can_resume_reader(&self, book: &glow_core::Book) -> bool {
        self.opened
            && self.session_location_confirmed
            && self.active_book.as_ref() == Some(&book.id)
            && self.reader_cfi.is_some()
            && self.reader_cfi.as_ref() == book.location.as_ref().map(|loc| &loc.cfi)
            && self.reader_source.is_some()
            && self.reader_source
                == BookSource::read(
                    &self
                        .store
                        .root
                        .join("books")
                        .join(&book.id)
                        .join("book.epub"),
                    &book.id,
                )
    }

    fn open(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        self.record_perf_open("begin", Some(id));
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
        let path = self
            .store
            .root
            .join("books")
            .join(&book.id)
            .join("book.epub");
        let source = BookSource::read(&path, &book.id);
        // A prewarmed session for exactly this file is already open in the background:
        // adopting it makes the click a single frame.
        if self.adopt_prewarm(id, &source, window, cx) {
            self.record_perf_open("saved", Some(id));
            return Ok(());
        }
        let bytes = fs::read(path)?;
        self.record_perf_open("bytes_read", Some(id));
        #[cfg(all(target_os = "windows", not(test)))]
        {
            if self.reader_shell.is_none() {
                self.start_reader_shell(window, cx)?;
            }
            let (payload, rx) = self.reader_shell.take().expect("fresh reader shell");
            payload
                .set(bytes)
                .map_err(|_| anyhow::anyhow!("阅读会话已绑定书籍"))?;
            self.rx = Some(rx);
            // Ready may already be queued while the reader was hidden.
            self.event_wakeup.signal();
        }
        #[cfg(any(not(target_os = "windows"), test))]
        {
            let (tx, rx) = mpsc::sync_channel(128);
            let session = self.next_reader_session();
            let view = platform::create_reader(
                window,
                cx,
                session.clone(),
                bytes,
                self.store.root.clone(),
                self.reader_boot_theme(),
                tx,
                self.event_wakeup.notifier_fn(),
            )?;
            if let Some(old) = self.webview.replace(view) {
                old.update(cx, |v, _| v.hide());
            }
            self.session = session;
            self.rx = Some(rx);
        }
        if self.page == Page::Radio {
            self.park_radio_webview(cx);
            self.radio_webview_was_visible = false;
            if self.radio_webview_ready {
                self.send_radio(RadioBridgeCommand::SetActive { active: false }, cx);
            }
        }
        self.activate_book_session(id, false, window, cx);
        self.reader_source = source;
        self.save();
        self.record_perf_open("saved", Some(id));
        Ok(())
    }

    fn next_reader_session(&mut self) -> String {
        self.session_seq = self.session_seq.wrapping_add(1);
        format!(
            "reader-{}-{}",
            glow_core::model::now().replace([':', '.'], "-"),
            self.session_seq
        )
    }

    fn reader_boot_theme(&self) -> platform::ReaderBootTheme {
        platform::ReaderBootTheme {
            paper_hex: self.theme().paper.clone(),
            text_hex: self.theme().text.clone(),
            dark: self.is_dark(),
        }
    }

    #[cfg(all(target_os = "windows", not(test)))]
    fn start_reader_shell(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        let raw_handle = wry::raw_window_handle::HasWindowHandle::window_handle(window)
            .map_err(|e| anyhow::anyhow!("阅读组件启动失败：{e}"))?
            .as_raw();
        if let Some(view) = self.webview.take() {
            view.update(cx, |v, _| v.hide());
        }
        let root = self.store.root.clone();
        let (tx, rx) = mpsc::sync_channel(128);
        let payload = platform::ReaderPayload::default();
        self.reader_shell = Some((payload.clone(), rx));
        let on_ipc = self.event_wakeup.notifier_fn();
        let boot_theme = self.reader_boot_theme();
        let async_session = self.next_reader_session();
        self.session = async_session.clone();
        cx.spawn_in(window, async move |this, cx| {
            futures_timer::Delay::new(Duration::ZERO).await;
            let should_build = this
                .read_with(cx, |app, _| {
                    app.session == async_session
                        && app.webview.is_none()
                        && (app.reader_shell.is_some() || app.active_book.is_some())
                })
                .unwrap_or(false);
            if !should_build {
                return;
            }
            let built = platform::build_reader_raw(
                raw_handle,
                async_session.clone(),
                payload,
                root,
                boot_theme,
                tx,
                on_ipc,
            )
            .await;
            let _ = this.update_in(cx, |app, window, cx| {
                if app.session != async_session
                    || (app.reader_shell.is_none() && app.active_book.is_none())
                {
                    return;
                }
                match built {
                    Ok(raw_webview) => {
                        let view = cx.new(|cx| WebView::new(raw_webview, window, cx));
                        app.webview = Some(view);
                        if app.reader_shell.is_some() {
                            return;
                        }
                        app.schedule_next_deadline_wakeup(window, cx);
                        cx.notify();
                    }
                    Err(err) => {
                        if app.reader_shell.take().is_some() {
                            return;
                        }
                        app.reader_load_started = None;
                        app.error = Some(err.to_string());
                        cx.notify();
                    }
                }
            });
        })
        .detach();
        Ok(())
    }

    pub(super) fn activate_book_session(
        &mut self,
        id: &str,
        bump_session: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Leaving or switching books ends the previous ordinary reading span.
        self.flush_reader_session();
        if bump_session {
            self.session_seq = self.session_seq.wrapping_add(1);
            self.session = format!(
                "{}-{}-{}",
                id,
                glow_core::model::now().replace([':', '.'], "-"),
                self.session_seq
            );
        }
        self.reader_source = None;
        self.reader_cfi = None;
        self.request = 0;
        self.last_event = 0;
        self.opened = false;
        self.session_location_confirmed = false;
        self.session_end_reached_book = None;
        self.last_sent_reader_config = None;
        self.reader_load_started = Some(Instant::now());
        self.reader_retry_used = false;
        self.active_book = Some(id.into());
        self.page = Page::Reader;
        self.reset_reader_tools(window, cx);
        self.toc.clear();
        self.store.state.last_book = Some(id.into());
        self.invalidate_stale_spoiler_state_for_book(id, cx);
    }

    fn reset_reader_tools(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reader_sidebar_open = false;
        self.drawer.clear();
        self.search_results.clear();
        self.search_query.clear();
        self.searching = false;
        self.echo = None;
        self.echo_input.clear();
        self.echo_cfi.clear();
        self.echo_saved = false;
        self.echo_selection_gen = self.echo_selection_gen.wrapping_add(1);
        self.echo_ai_req_gen = self.echo_ai_req_gen.wrapping_add(1);
        self.echo_ai_preview = None;
        self.echo_ai_rx = None;
        self.echo_memories.clear();
        self.reunion_dismissed = false;
        self.footnote_term.clear();
        self.footnote_cfi.clear();
        self.footnote_selection_gen = self.footnote_selection_gen.wrapping_add(1);
        self.footnote_ai_req_gen = self.footnote_ai_req_gen.wrapping_add(1);
        self.footnote_ai_preview = None;
        self.footnote_dict = None;
        self.footnote_ai_reply = None;
        self.footnote_ai_rx = None;
        self.companion_req_gen = self.companion_req_gen.wrapping_add(1);
        self.companion_preview = None;
        self.companion_rx = None;
        self.completion_letter_req_gen = self.completion_letter_req_gen.wrapping_add(1);
        self.completion_letter_rx = None;
        self.completion_letter_rx_book_id = None;
        self.spoilers.retain(|flag| {
            !flag.starts_with("__reunion_")
                && flag != "__echo_ai_preview"
                && flag != "__echo_footnote_open"
                && flag != "__footnote_ai_preview"
        });
        let now_utc = self.app_utc_now();
        if let Some(opened_book) = self
            .store
            .state
            .books
            .iter()
            .find(|b| Some(&b.id) == self.active_book.as_ref())
        {
            self.spoilers
                .insert(format!("__reunion_checked:{}", opened_book.id));
            if Self::book_away_over_72h_at(opened_book, now_utc) {
                self.spoilers
                    .insert(format!("__reunion_eligible:{}", opened_book.id));
            }
        }
        self.tts_last_synced_segment = None;
        self.highlight_note_target = None;
        self.zen_reveal_top = false;
        self.zen_reveal_bottom = false;
        self.zen_revealed_at = None;
        self.search_input
            .update(cx, |state, cx| state.set_value("", window, cx));
    }
}

impl Render for ReadingApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.perf_render_count = self.perf_render_count.wrapping_add(1);
        #[cfg(all(test, feature = "ui-test"))]
        self.rendered_button_ids.borrow_mut().clear();
        #[cfg(feature = "smoke-test")]
        {
            self.smoke_render_count = self.smoke_render_count.wrapping_add(1);
        }
        let t = self.theme().clone();
        let dark = self.is_dark();
        let fg_visible = self.is_window_foreground_visible();
        let radio_wv_visible = self.is_radio_webview_visible();
        let radio_wv_ready_visible = self.is_radio_webview_ready_visible();
        let radio_live_on_stage = fg_visible
            && !radio_wv_ready_visible
            && self.page == Page::Radio
            && !self.radio_frozen
            && ((self.radio_status.playing && !self.radio_status.paused)
                || self.store.state.radio.lamp_mode == "breathe_478");
        let tts_meter_visible = fg_visible
            && self.page == Page::Reader
            && self.drawer == "tts"
            && self.tts_status.active
            && !self.tts_status.paused
            && !self.tts_status.loading;
        let breathing_visible =
            fg_visible && self.page == Page::Journal && self.breathing_started.is_some();
        // Focus timer modal updates on visible second boundary via deadline wakeup (zero 60fps polling).
        let continuous_flow =
            !t.reduced_motion && (radio_live_on_stage || tts_meter_visible || breathing_visible);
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
        let transition_active = fg_visible
            && !t.reduced_motion
            && !cfg!(test)
            && !self.is_smoke()
            && (page_fade_progress < 0.999 || drawer_fade_progress < 0.999);
        let needs_frame = self.motion.step(t.reduced_motion, continuous_flow, false);
        let radio_needs_frame = fg_visible && self.step_radio_motion(t.reduced_motion);
        if needs_frame || radio_needs_frame || transition_active {
            self.schedule_motion_frame(window, cx);
        }
        if let Some(tracer) = &self.perf_tracer {
            tracer.log(serde_json::json!({
                "ts_ms": tracer.ts_ms(),
                "kind": "render",
                "page": format!("{:?}", self.page),
                "render_count": self.perf_render_count,
                "motion_frame_requests": self.motion_frame_requests,
                "window_visible": self.window_visible,
                "window_active": self.window_active,
                "radio_wv_created": self.radio_webview.is_some() || self.radio_webview_creating,
                "radio_wv_ready": self.radio_webview_ready,
                "radio_wv_visible": radio_wv_ready_visible,
                "reduced_motion": t.reduced_motion,
            }));
        }
        let snap = self.motion_snapshot();
        let narrow = self.is_narrow_reader(window);
        let visible = self.page == Page::Reader
            && !self.busy
            && self.active_modal.is_none()
            && self.store.state.privacy_seen
            && (self.drawer.is_empty()
                || !narrow
                || self.drawer == "type"
                || self.drawer == "echo");
        if let Some(view) = &self.webview {
            if visible {
                view.update(cx, |v, _| v.show());
            } else {
                view.update(cx, |v, _| v.hide());
            }
        }
        if self.radio_webview_was_visible != radio_wv_ready_visible {
            self.radio_webview_was_visible = radio_wv_ready_visible;
            if radio_wv_ready_visible {
                if let Some(view) = &self.radio_webview {
                    view.update(cx, |v, _| v.show());
                    let _ = view.read(cx).raw().focus();
                }
                self.record_perf_radio_webview("show");
                self.record_perf_radio_webview("set_active_true");
                self.send_radio(RadioBridgeCommand::SetActive { active: true }, cx);
                self.ensure_radio_telemetry_loop(window, cx);
            } else {
                self.park_radio_webview(cx);
                if self.radio_webview_ready {
                    self.record_perf_radio_webview("set_active_false");
                    self.send_radio(RadioBridgeCommand::SetActive { active: false }, cx);
                }
            }
        }
        if (self.page == Page::Shelf && self.shelf_tab == ShelfTab::Library)
            || (self.page == Page::Reader && !self.reunion_dismissed && !self.focus_mode)
        {
            self.ensure_resume_preview(cx);
        }
        self.maybe_prewarm_reader(window, cx);
        self.maybe_prewarm_radio(window, cx);
        if self.page == Page::Themes && self.settings_tab == SettingsTab::Spaces {
            self.ensure_gallery_images_loaded(cx);
        }
        let page = match self.page {
            Page::Shelf => self.shelf(window, cx),
            Page::Reader => self.reader(window, cx),
            Page::Radio => self.radio_page(window, cx),
            Page::Journal => self.journal(cx),
            Page::Themes => self.theme_page(cx),
            Page::Journey => self.journey(cx),
        };
        if self.pending_page_report.is_some() {
            let target = self.pending_page_report.take();
            if target.as_ref() == Some(&self.page) {
                self.record_perf_page("first_frame", &self.page);
            } else {
                self.pending_page_report = target;
            }
        }
        let mut main = v_flex().flex_1().h_full().min_w_0().child(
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
        // 收书篓：书房页底部状态条，与内容区同列（不遮内容、不压底栏、不夺焦；空篓隐藏）。
        if self.page == Page::Shelf
            && let Some(dock) = self.online_dock_bar(cx)
        {
            main = main.child(dock);
        }
        let mut root = h_flex()
            .relative()
            .id("glow-app")
            .key_context("GlowReading")
            .track_focus(&self.focus)
            .size_full()
            .bg(rgb(hex(&t.background)))
            .text_color(rgb(hex(&t.text)))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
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
                    // Let the window scene read as a soft watercolour wash rather than
                    // a nearly invisible tint; paper cards still sit opaque above it.
                    .opacity(if dark { 0.13 } else { 0.20 }),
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
        // 首启隐私说明是就地便签（不阻塞）：它排在弹层之下，弹层照常渲染，
        // 所以首启期间命令面板、阅读空间等弹层依然可用。
        if !self.store.state.privacy_seen {
            root = root.child(self.render_welcome(&t, cx));
        }
        if let Some(modal) = &self.active_modal {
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
                ActiveModal::ThemeEditor => self.theme_editor_modal(window, cx),
                ActiveModal::BookMenu(book_id) => self.book_action_menu_modal(book_id, cx),
            };
            root = root.child(modal_el);
        }
        // 书海覆盖层（信笺抽屉 / 来源笺）：模态，阻断背景点击与焦点；Esc 先关它。
        if self.online_layer_visible() {
            root = root.child(if self.online_source_sheet_open {
                self.online_source_sheet(cx)
            } else {
                self.online_detail_drawer(window, cx)
            });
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
        // Closing the window must not lose the current ordinary reading span.
        self.flush_reader_session();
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
