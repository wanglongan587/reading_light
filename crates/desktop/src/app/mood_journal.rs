use super::*;

#[derive(Clone, Debug)]
pub(super) struct PendingJournalDelete {
    pub token: String,
    pub entry_ids: Vec<String>,
    pub is_clear_batch: bool,
    pub deadline: Instant,
    pub commit_error: Option<String>,
    pub lock_epoch: u64,
}

pub(super) const JOURNAL_UNDO_WINDOW: Duration = Duration::from_secs(5);

// ── Breathing room cadence (docs/research/round2/R11-healing-psychology.md §D3 / §S2) ──
// Default is 6 breaths per minute (4 s in, 6 s out, no hold); 4-7-8 stays available as an
// option labelled with weaker evidence. Copy may only promise "helps you slow your breathing
// down" — no blood-pressure, mood, or treatment claims.

/// One guided session is exactly 60 s; `app::next_deadline_wakeup` schedules the completion
/// deadline from the same 60 s, so the visible countdown must not drift away from it.
pub(super) const BREATH_SESSION_SECS: f32 = 60.0;

/// Spoiler-flag prefix holding the reader's chosen cadence.
pub(super) const BREATH_PATTERN_FLAG_PREFIX: &str = "__journal_breath_pattern:";
/// Set once a session has run and cleared when the room is closed, so the idle card can tell
/// "not started yet" from "just finished".
pub(super) const BREATH_SESSION_RAN_FLAG: &str = "__journal_breath_session_ran";
/// Set when the reader dismisses the blank-state writing prompt.
pub(super) const WRITER_PROMPT_HIDDEN_FLAG: &str = "__journal_writer_prompt_hidden";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BreathPatternId {
    SixBpm,
    FourSevenEight,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct BreathPattern {
    pub id: BreathPatternId,
    pub inhale_secs: f32,
    pub hold_secs: f32,
    pub exhale_secs: f32,
}

impl BreathPattern {
    pub(super) fn cycle_secs(&self) -> f32 {
        self.inhale_secs + self.hold_secs + self.exhale_secs
    }

    pub(super) fn stage_secs(&self, stage: BreathStage) -> f32 {
        match stage {
            BreathStage::Inhale => self.inhale_secs,
            BreathStage::Hold => self.hold_secs,
            BreathStage::Exhale => self.exhale_secs,
        }
    }
}

pub(super) const BREATH_PATTERN_SIX_BPM: BreathPattern = BreathPattern {
    id: BreathPatternId::SixBpm,
    inhale_secs: 4.0,
    hold_secs: 0.0,
    exhale_secs: 6.0,
};

pub(super) const BREATH_PATTERN_FOUR_SEVEN_EIGHT: BreathPattern = BreathPattern {
    id: BreathPatternId::FourSevenEight,
    inhale_secs: 4.0,
    hold_secs: 7.0,
    exhale_secs: 8.0,
};

pub(super) const BREATH_PATTERNS: [BreathPattern; 2] =
    [BREATH_PATTERN_SIX_BPM, BREATH_PATTERN_FOUR_SEVEN_EIGHT];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BreathStage {
    Inhale,
    Hold,
    Exhale,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct BreathTick {
    pub stage: BreathStage,
    /// `0.0..=1.0` progress inside the current stage.
    pub progress: f32,
    /// Visible whole seconds left in the current stage; never 0 while a stage is running.
    pub seconds_left: u32,
}

pub(super) fn breath_pattern_key(id: BreathPatternId) -> &'static str {
    match id {
        BreathPatternId::SixBpm => "six_bpm",
        BreathPatternId::FourSevenEight => "four_seven_eight",
    }
}

pub(super) fn breath_pattern_flag(id: BreathPatternId) -> String {
    format!("{BREATH_PATTERN_FLAG_PREFIX}{}", breath_pattern_key(id))
}

pub(super) fn breath_pattern_id_from_flag(flag: &str) -> Option<BreathPatternId> {
    let key = flag.strip_prefix(BREATH_PATTERN_FLAG_PREFIX)?;
    BREATH_PATTERNS
        .iter()
        .map(|pattern| pattern.id)
        .find(|id| breath_pattern_key(*id) == key)
}

/// Unknown or missing flags fall back to the 6 breaths/min default.
pub(super) fn breath_pattern_from_flags<'a>(
    flags: impl IntoIterator<Item = &'a str>,
) -> BreathPattern {
    for flag in flags {
        if let Some(id) = breath_pattern_id_from_flag(flag) {
            return BREATH_PATTERNS
                .iter()
                .copied()
                .find(|pattern| pattern.id == id)
                .unwrap_or(BREATH_PATTERN_SIX_BPM);
        }
    }
    BREATH_PATTERN_SIX_BPM
}

/// Resolves the stage, in-stage progress, and visible countdown for an elapsed session time.
pub(super) fn breath_tick(pattern: &BreathPattern, elapsed_secs: f32) -> BreathTick {
    let in_cycle = elapsed_secs.max(0.0) % pattern.cycle_secs();
    let (stage, into_stage) = if in_cycle < pattern.inhale_secs {
        (BreathStage::Inhale, in_cycle)
    } else if in_cycle < pattern.inhale_secs + pattern.hold_secs {
        (BreathStage::Hold, in_cycle - pattern.inhale_secs)
    } else {
        (
            BreathStage::Exhale,
            in_cycle - pattern.inhale_secs - pattern.hold_secs,
        )
    };
    let stage_secs = pattern.stage_secs(stage);
    let progress = if stage_secs > 0.0 {
        (into_stage / stage_secs).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let seconds_left = (stage_secs - into_stage)
        .ceil()
        .clamp(1.0, stage_secs.max(1.0)) as u32;
    BreathTick {
        stage,
        progress,
        seconds_left,
    }
}

/// Visible seconds left in the 60 s session; reaches 0 exactly when the session is over.
pub(super) fn breath_session_secs_left(elapsed_secs: f32) -> u32 {
    (BREATH_SESSION_SECS - elapsed_secs.max(0.0))
        .max(0.0)
        .ceil() as u32
}

pub(super) fn breath_session_ratio(elapsed_secs: f32) -> f32 {
    (elapsed_secs.max(0.0) / BREATH_SESSION_SECS).clamp(0.0, 1.0)
}

/// `prism::breathing_orb_canvas` only knows the fixed 4/7/8 radius curve, so a stage is
/// re-expressed as the equivalent position on that curve (inhale 0–4 s, hold 4–11 s, exhale 11–19 s).
pub(super) fn breath_orb_elapsed(tick: &BreathTick) -> f32 {
    match tick.stage {
        BreathStage::Inhale => tick.progress * 4.0,
        BreathStage::Hold => 4.0 + tick.progress * 7.0,
        BreathStage::Exhale => 11.0 + tick.progress * 8.0,
    }
}

pub(super) fn breath_stage_label(stage: BreathStage) -> (&'static str, &'static str) {
    match stage {
        BreathStage::Inhale => ("慢慢吸气", "Breathe In"),
        BreathStage::Hold => ("轻轻屏息", "Hold Gently"),
        BreathStage::Exhale => ("缓缓呼出", "Breathe Out"),
    }
}

pub(super) fn breath_stage_cue(pattern: &BreathPattern, stage: BreathStage) -> (String, String) {
    let secs = pattern.stage_secs(stage).round() as u32;
    match stage {
        BreathStage::Inhale => (
            format!("吸气 · {secs} 秒 · 让呼吸慢下来"),
            format!("Inhale · {secs}s · Let your breath slow down"),
        ),
        BreathStage::Hold => (
            format!("屏息 · {secs} 秒 · 停一停就好"),
            format!("Hold · {secs}s · Just pause here"),
        ),
        BreathStage::Exhale => (
            format!("呼气 · {secs} 秒 · 把气慢慢吐尽"),
            format!("Exhale · {secs}s · Breathe out slowly"),
        ),
    }
}

pub(super) fn breath_pattern_label(id: BreathPatternId) -> (&'static str, &'static str) {
    match id {
        BreathPatternId::SixBpm => ("放慢呼吸 · 每分钟 6 次", "Slow breathing · 6 per minute"),
        BreathPatternId::FourSevenEight => ("4-7-8 · 证据较弱", "4-7-8 · weaker evidence"),
    }
}

pub(super) fn breath_pattern_evidence(id: BreathPatternId) -> (&'static str, &'static str) {
    match id {
        BreathPatternId::SixBpm => (
            "研究中验证最多的频率（约每分钟 6 次）",
            "The most-studied rate in the research (about 6 breaths per minute)",
        ),
        BreathPatternId::FourSevenEight => (
            "证据较弱：对照研究里，它的效果弱于每分钟 6 次",
            "Weaker evidence: in comparative studies it worked less well than 6 breaths per minute",
        ),
    }
}

pub(super) fn breath_pattern_cadence(pattern: &BreathPattern) -> (String, String) {
    let inhale = pattern.inhale_secs.round() as u32;
    let exhale = pattern.exhale_secs.round() as u32;
    if pattern.hold_secs > 0.0 {
        let hold = pattern.hold_secs.round() as u32;
        (
            format!("吸气 {inhale} 秒 · 屏息 {hold} 秒 · 呼气 {exhale} 秒"),
            format!("Inhale {inhale}s · Hold {hold}s · Exhale {exhale}s"),
        )
    } else {
        (
            format!("吸气 {inhale} 秒 · 呼气 {exhale} 秒"),
            format!("Inhale {inhale}s · Exhale {exhale}s"),
        )
    }
}

pub(super) fn breath_room_intro() -> (&'static str, &'static str) {
    (
        "坐下来一分钟，只帮你把呼吸放慢。",
        "Sit for a minute. It only helps you slow your breathing down.",
    )
}

pub(super) fn breath_room_ending() -> (&'static str, &'static str) {
    (
        "呼吸放慢了。要不要把屏幕放下？",
        "Your breathing has slowed. Want to put the screen down?",
    )
}

pub(super) fn breath_room_safety_note() -> (&'static str, &'static str) {
    (
        "如果头晕或不舒服，请停下来，正常呼吸。",
        "If you feel dizzy or unwell, stop and breathe normally.",
    )
}

// ── Blank-state writing prompt (R14 §S2) ──
// 空态提示只来自读者自己手边的材料：本机 FTS5 索引里最近的一条真实划线（见
// `glow_core::journal_prompts`）。没有划线就不显示任何提示——不再投放通用问题，
// 不预写安慰，不调用模型。

/// 机制说明的两行（round4 视觉·手账 / R12 #3）：
/// 隐私承诺常驻；写法建议单独成行、降到 `--muted-ink`，且只在写下第一篇随笔之前出现，之后收起。
pub(super) fn writer_privacy_note() -> (&'static str, &'static str) {
    (
        "只保存在本机，不上传。",
        "Saved on this device only, never uploaded.",
    )
}

/// 书写区自绘占位符的文案（round4 视觉·手账 / R12 #3）。
/// 内建 `Textarea` 占位符已置空（见 `mod.rs`），占位文案只由这一层承担；
/// 渲染与测试共用这一处，避免两层各写一份而漂移。
pub(super) fn writer_placeholder() -> (&'static str, &'static str) {
    ("写下随笔后可以保存", "Write a note to save it")
}

/// 不带研究主张的写法建议（评审：原文「研究里的做法是…」无可查证来源）。
pub(super) fn writer_pace_note() -> (&'static str, &'static str) {
    (
        "建议一次写满 15 分钟，至少写三次。",
        "Try writing for 15 minutes at a time, at least three times.",
    )
}

// ── Draft autosave (R14 §S1、DESIGN §3.3「已有草稿原样续写」) ──

/// 草稿只落在数据目录的这一个纯文本文件里：不进 `state.json`、不进同步快照、
/// 不进 `.glowbackup`、不进任何导出；不联网。
pub(super) const JOURNAL_DRAFT_FILE_NAME: &str = "journal-draft.txt";

/// 输入停顿多久后落盘。
pub(super) const JOURNAL_DRAFT_AUTOSAVE_DELAY: Duration = Duration::from_millis(800);

/// 草稿去抖的纯状态机（不依赖 `cx.spawn`，ui-test 可直接驱动）：`on_input` 顶掉上一次
/// 未到期的任务并重新计时，`due` 判定某一代是否到期，`settle` 立刻作废全部待办。
/// 生产与 ui-test 共用同一份逻辑。
pub(super) struct DraftScheduler {
    generation: std::cell::Cell<u64>,
    due_at: std::cell::Cell<Option<Instant>>,
}

impl DraftScheduler {
    pub(super) fn new() -> Self {
        Self {
            generation: std::cell::Cell::new(0),
            due_at: std::cell::Cell::new(None),
        }
    }

    /// 内容变化：顶掉未到期任务，从 `now` 起重新计 `delay`；返回本次代数。
    pub(super) fn on_input(&self, now: Instant, delay: Duration) -> u64 {
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        self.due_at.set(Some(now + delay));
        generation
    }

    /// `generation` 这一代是否已到期（被顶掉或已 `settle` 的一律为 `false`）。
    pub(super) fn due(&self, now: Instant, generation: u64) -> bool {
        self.generation.get() == generation && self.due_at.get().is_some_and(|at| now >= at)
    }

    /// 保存成条目 / 清空输入：顶掉未到期任务。
    pub(super) fn settle(&self) {
        self.generation.set(self.generation.get().wrapping_add(1));
        self.due_at.set(None);
    }
}

pub(super) fn journal_draft_path(root: &std::path::Path) -> PathBuf {
    root.join(JOURNAL_DRAFT_FILE_NAME)
}

/// 提示去重文件（与草稿同口径）：一行一条已提示过的划线原文（折叠空白），
/// 不进 `state.json`、不进同步快照、不进 `.glowbackup`、不进任何导出；锁态不读不写。
pub(super) const JOURNAL_PROMPT_SEEN_FILE_NAME: &str = "journal-prompt-seen.txt";

/// 去重文件最多保留多少条（超出按先进先出截断）。
pub(super) const JOURNAL_PROMPT_SEEN_LIMIT: usize = 30;

pub(super) fn journal_prompt_seen_path(root: &std::path::Path) -> PathBuf {
    root.join(JOURNAL_PROMPT_SEEN_FILE_NAME)
}

/// 读回已提示过的划线（按写入顺序）；文件不存在时为空。
pub(super) fn read_prompt_seen(root: &std::path::Path) -> Vec<String> {
    fs::read_to_string(journal_prompt_seen_path(root))
        .map(|text| {
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// 记下这一条已提示过（已存在则不重复写）；超过上限时丢掉最早的。
pub(super) fn append_prompt_seen(root: &std::path::Path, excerpt: &str) {
    let key = excerpt.split_whitespace().collect::<Vec<_>>().join(" ");
    if key.is_empty() {
        return;
    }
    let mut seen = read_prompt_seen(root);
    if seen.contains(&key) {
        return;
    }
    seen.push(key);
    if seen.len() > JOURNAL_PROMPT_SEEN_LIMIT {
        seen.drain(..seen.len() - JOURNAL_PROMPT_SEEN_LIMIT);
    }
    let _ =
        glow_core::store::atomic_write(&journal_prompt_seen_path(root), seen.join("\n").as_bytes());
}

/// 清空去重文件（所有候选都提示过之后从头再来）。
pub(super) fn clear_prompt_seen(root: &std::path::Path) {
    let _ = fs::remove_file(journal_prompt_seen_path(root));
}

/// 取一条未提示过的划线并记进 seen 文件；所有候选都提示过就清空去重文件从头再来
/// （提示不会因为去重而永久消失）。
pub(super) fn pick_unseen_prompt_line(
    root: &std::path::Path,
    candidates: &[glow_core::journal_prompts::PromptLine],
) -> Option<glow_core::journal_prompts::PromptLine> {
    let seen = read_prompt_seen(root);
    let line = glow_core::journal_prompts::pick_prompt_line(candidates, &seen).or_else(|| {
        clear_prompt_seen(root);
        glow_core::journal_prompts::pick_prompt_line(candidates, &[])
    });
    if let Some(line) = &line {
        append_prompt_seen(root, &line.excerpt);
    }
    line
}

/// 读回草稿；文件不存在或只有空白时返回 `None`。
pub(super) fn read_journal_draft(root: &std::path::Path) -> Option<String> {
    let text = fs::read_to_string(journal_draft_path(root)).ok()?;
    (!text.trim().is_empty()).then_some(text)
}

/// 原子写入草稿；空文本等价于清除。
pub(super) fn write_journal_draft(root: &std::path::Path, text: &str) -> anyhow::Result<()> {
    if text.is_empty() {
        return clear_journal_draft(root);
    }
    glow_core::store::atomic_write(&journal_draft_path(root), text.as_bytes())
}

/// 删除草稿文件；文件本就不存在不算失败。
pub(super) fn clear_journal_draft(root: &std::path::Path) -> anyhow::Result<()> {
    match fs::remove_file(journal_draft_path(root)) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err.into()),
    }
}

/// Returns visible countdown seconds `1..=5` while `now < deadline`, or `None` once expired.
/// Uses ceiling milliseconds so t=0..999ms displays 5, t=1000..1999ms displays 4, ..., t=4999ms displays 1.
pub(super) fn pending_delete_visible_secs(deadline: Instant, now: Instant) -> Option<u64> {
    if now >= deadline {
        return None;
    }
    let rem_ms = deadline.saturating_duration_since(now).as_millis();
    Some(rem_ms.div_ceil(1000).clamp(1, 5) as u64)
}

pub(super) fn clean_ticket_display_title(
    entry: &JournalEntry,
    en: bool,
) -> (String, Option<String>) {
    echo::clean_ticket_title_parts(entry, en)
}

fn real_entry_reply(entry: &JournalEntry) -> Option<&str> {
    echo::real_journal_reply(entry)
}

// ── Reading sessions as a look-back narrative (docs/research/round2/R02 §S1) ──
// 「阅读记录」除了月历，再给一段可回望的会话叙事：每次会话的起止章节、时长、字数与速度，
// 外加近 7 天 / 近 30 天的轻量汇总。数值全部取自 core 的 `recent_session_window` 聚合，
// desktop 侧不重算、不补签，也不产出连续天数、目标、排名或任何催促式文案（R11 §S5 / §S6）。

/// 最近会话列表的条数上限：只做回望，不做流水账。
pub(super) const READING_LOG_ROW_LIMIT: usize = 20;

/// 列表取自近 30 天窗口，与下方汇总同源同口径。
pub(super) const READING_LOG_LIST_DAYS: u32 = 30;

/// 两个轻量汇总窗口（天）：近 7 天 / 近 30 天。
pub(super) const READING_LOG_SUMMARY_DAYS: [u32; 2] = [7, 30];

/// DESIGN §2.3：时长、字数、速度等数字在 GPUI 用等宽数字特性（`tnum`），位数变化不抖动。
fn tabular_numeral_features() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".to_owned(), 1)]))
}

/// 汇总块：会话次数 / 累计分钟 / 累计字数，全部来自 core 聚合结果。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct ReadingLogSummary {
    pub sessions: usize,
    pub minutes: u64,
    pub words: u64,
}

impl ReadingLogSummary {
    fn from_window(window: &glow_core::SessionWindow) -> Self {
        Self {
            sessions: window.sessions.len(),
            minutes: window.total_minutes,
            words: window.total_words,
        }
    }
}

/// 单次会话的行数据。字段保留 core 给出的原值：旧数据没有章节 / 字数时即为 `None` / `0`，
/// 由渲染层回退，desktop 侧不估算。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ReadingLogRow {
    pub id: String,
    pub when: String,
    pub start_chapter: Option<String>,
    pub end_chapter: Option<String>,
    pub minutes: u32,
    pub words: u32,
    pub wpm: u32,
}

/// 「最近的阅读」视图：两个汇总 + 最近会话（时间倒序，最多 20 条）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ReadingLogView {
    pub summaries: [ReadingLogSummary; 2],
    pub rows: Vec<ReadingLogRow>,
}

impl ReadingLogView {
    pub(super) fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// 去掉「尚未翻开」的示范书名下的会话（DESIGN §3.1 v2.5），日 / 周汇总按剩下的会话重算。
fn window_without_unopened_demo(
    window: glow_core::SessionWindow,
    unopened: &HashSet<String>,
) -> glow_core::SessionWindow {
    if unopened.is_empty() {
        return window;
    }
    let sessions: Vec<glow_core::SessionEntry> = window
        .sessions
        .into_iter()
        .filter(|session| {
            !session
                .book_id
                .as_deref()
                .is_some_and(|id| unopened.contains(id))
        })
        .collect();
    let mut daily: std::collections::BTreeMap<String, (usize, u64, u64)> =
        std::collections::BTreeMap::new();
    let mut weekly: std::collections::BTreeMap<String, (usize, u64, u64)> =
        std::collections::BTreeMap::new();
    let mut total_minutes = 0u64;
    let mut total_words = 0u64;
    for session in &sessions {
        let minutes = u64::from(session.minutes);
        let words = u64::from(session.words);
        total_minutes = total_minutes.saturating_add(minutes);
        total_words = total_words.saturating_add(words);
        let week = glow_core::parse_ymd(&session.date)
            .map(|date| glow_core::format_ymd(glow_core::week_start(date)))
            .unwrap_or_else(|| session.date.clone());
        for (map, key) in [(&mut daily, session.date.clone()), (&mut weekly, week)] {
            let bucket = map.entry(key).or_insert((0, 0, 0));
            bucket.0 += 1;
            bucket.1 = bucket.1.saturating_add(minutes);
            bucket.2 = bucket.2.saturating_add(words);
        }
    }
    let into_buckets = |map: std::collections::BTreeMap<String, (usize, u64, u64)>| {
        map.into_iter()
            .map(|(key, (count, minutes, words))| glow_core::SessionBucket {
                key,
                sessions: count,
                minutes,
                words,
                average_wpm: glow_core::words_per_minute(words, minutes),
            })
            .collect()
    };
    glow_core::SessionWindow {
        from: window.from,
        to: window.to,
        sessions,
        daily: into_buckets(daily),
        weekly: into_buckets(weekly),
        total_minutes,
        total_words,
        average_wpm: glow_core::words_per_minute(total_words, total_minutes),
    }
}

fn empty_session_window(today: &str) -> glow_core::SessionWindow {
    glow_core::SessionWindow {
        from: today.to_owned(),
        to: today.to_owned(),
        sessions: Vec::new(),
        daily: Vec::new(),
        weekly: Vec::new(),
        total_minutes: 0,
        total_words: 0,
        average_wpm: 0,
    }
}

/// core 按时间升序给出窗口内的会话；这里倒序即「最近优先」，并截到 20 条。
pub(super) fn reading_log_rows(window: &glow_core::SessionWindow) -> Vec<ReadingLogRow> {
    window
        .sessions
        .iter()
        .rev()
        .take(READING_LOG_ROW_LIMIT)
        .map(|entry| ReadingLogRow {
            id: entry.id.clone(),
            when: session_when(entry),
            start_chapter: entry.start_chapter.clone(),
            end_chapter: entry.end_chapter.clone(),
            minutes: entry.minutes,
            words: entry.words,
            wpm: entry.wpm,
        })
        .collect()
}

fn session_when(entry: &glow_core::SessionEntry) -> String {
    let stamp = entry.recorded_at.trim();
    if stamp.is_empty() {
        entry.date.clone()
    } else {
        display_time(stamp)
    }
}

/// 起止章节。旧数据没有章节时给中性回退，不追问、不留空。
pub(super) fn reading_log_span(start: Option<&str>, end: Option<&str>, en: bool) -> String {
    let start = start.map(str::trim).filter(|chapter| !chapter.is_empty());
    let end = end.map(str::trim).filter(|chapter| !chapter.is_empty());
    match (start, end) {
        (Some(from), Some(to)) if from == to => from.to_owned(),
        (Some(from), Some(to)) => format!("{from} → {to}"),
        (Some(only), None) | (None, Some(only)) => only.to_owned(),
        (None, None) => {
            if en {
                "Chapters not recorded".to_owned()
            } else {
                "章节未记录".to_owned()
            }
        }
    }
}

/// 时长；0 分钟（导入 / 同步进来的异常行）返回 `None`，不显示、不估算。
pub(super) fn reading_log_duration(minutes: u64, en: bool) -> Option<String> {
    if minutes == 0 {
        return None;
    }
    let hours = minutes / 60;
    let mins = minutes % 60;
    Some(match (hours, mins) {
        (0, m) if en => format!("{m} min"),
        (0, m) => format!("{m} 分钟"),
        (h, 0) if en => format!("{h} h"),
        (h, 0) => format!("{h} 小时"),
        (h, m) if en => format!("{h} h {m} min"),
        (h, m) => format!("{h} 小时 {m} 分钟"),
    })
}

/// 千分位分组，只改排版不改数值。
fn group_digits(value: u64) -> String {
    let digits = value.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    grouped
}

/// 字数；旧数据为 0（未记录），不估算、不显示。
pub(super) fn reading_log_words(words: u64, en: bool) -> Option<String> {
    if words == 0 {
        return None;
    }
    let digits = group_digits(words);
    Some(if en {
        format!("{digits} words")
    } else {
        format!("{digits} 字")
    })
}

/// 平均速度（字 / 分钟）；未记录时返回 `None`。
pub(super) fn reading_log_pace(wpm: u32, en: bool) -> Option<String> {
    if wpm == 0 {
        return None;
    }
    Some(if en {
        format!("{wpm} wpm")
    } else {
        format!("{wpm} 字/分钟")
    })
}

/// 单行度量：时长 · 字数 · 速度；缺哪项就不显示哪项，全部缺失时给出中性占位。
/// 字数 / 速度由开关控制（R01 #2：逐项可关，速度默认关）。
pub(super) fn reading_log_metrics(row: &ReadingLogRow, en: bool, show: MetricVisibility) -> String {
    let mut parts = Vec::with_capacity(3);
    parts.extend(reading_log_duration(u64::from(row.minutes), en));
    if show.word_count {
        parts.extend(reading_log_words(u64::from(row.words), en));
    }
    if show.reading_pace {
        parts.extend(reading_log_pace(row.wpm, en));
    }
    if parts.is_empty() {
        if en {
            "Not recorded".to_owned()
        } else {
            "未记录".to_owned()
        }
    } else {
        parts.join(" · ")
    }
}

/// 汇总行：会话次数 · 累计时长 · 累计字数。旧数据没有字数时只省略字数，不显示「0 字」。
pub(super) fn reading_log_summary_line(
    summary: &ReadingLogSummary,
    en: bool,
    show: MetricVisibility,
) -> String {
    let sessions = summary.sessions;
    let count = if en {
        if sessions == 1 {
            "1 session".to_owned()
        } else {
            format!("{sessions} sessions")
        }
    } else {
        format!("{sessions} 次会话")
    };
    let mut parts = Vec::with_capacity(3);
    parts.push(count);
    parts.extend(reading_log_duration(summary.minutes, en));
    if show.word_count {
        parts.extend(reading_log_words(summary.words, en));
    }
    parts.join(" · ")
}

/// 阅读记录三项指标的可见性（R01 #2：周快照 / 字数 / 阅读速度逐项可关，速度默认关）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct MetricVisibility {
    pub weekly_snapshot: bool,
    pub word_count: bool,
    pub reading_pace: bool,
}

/// 关闭某项后的中性说明（不留空白）。
pub(super) fn reading_log_off_note() -> (&'static str, &'static str) {
    ("这一项已关闭", "This one is off")
}

pub(super) fn reading_log_summary_label(days: u32, en: bool) -> String {
    if en {
        format!("Last {days} days")
    } else {
        format!("近 {days} 天")
    }
}

pub(super) fn reading_log_empty_note() -> (&'static str, &'static str) {
    ("还没有记录，慢慢来", "No sessions yet. Take your time.")
}

impl ReadingApp {
    pub(super) fn is_journal_entry_pending_delete(&self, entry_id: &str) -> bool {
        self.pending_journal_deletes
            .iter()
            .any(|pending| pending.entry_ids.iter().any(|id| id == entry_id))
    }

    pub(super) fn has_visible_journal_entries(&self) -> bool {
        self.store
            .state
            .journal
            .iter()
            .any(|entry| !self.is_journal_entry_pending_delete(&entry.id))
    }

    /// 「阅读记录」里的会话叙事：近 7 天 / 近 30 天汇总 + 最近会话列表。
    /// DESIGN §5「锁先于渲染和查询」：锁态下直接返回 `None`，不查询、不缓存、不泄露任何计数。
    pub(super) fn reading_log_view(&self) -> Option<ReadingLogView> {
        if self.store.state.journal_locked {
            return None;
        }
        let today = today_ymd();
        // DESIGN §3.1 v2.5：尚未翻开的示范书不进阅读记录。
        let unopened = glow_core::journey::unopened_demo_book_ids(&self.store.state);
        let mut summaries = [ReadingLogSummary::default(); 2];
        for (slot, days) in summaries.iter_mut().zip(READING_LOG_SUMMARY_DAYS) {
            // 查询失败（日期异常等）时退化为空窗口，不显示假数据。
            let window = self
                .store
                .recent_session_window(days, &today)
                .unwrap_or_else(|_| empty_session_window(&today));
            *slot =
                ReadingLogSummary::from_window(&window_without_unopened_demo(window, &unopened));
        }
        let list_window = self
            .store
            .recent_session_window(READING_LOG_LIST_DAYS, &today)
            .unwrap_or_else(|_| empty_session_window(&today));
        Some(ReadingLogView {
            summaries,
            rows: reading_log_rows(&window_without_unopened_demo(list_window, &unopened)),
        })
    }

    fn undo_countdown_snapshot(&self, now: Instant) -> Vec<(String, u64)> {
        self.pending_journal_deletes
            .iter()
            .map(|item| {
                let secs = if item.commit_error.is_some() {
                    0
                } else {
                    pending_delete_visible_secs(item.deadline, now).unwrap_or(0)
                };
                (item.token.clone(), secs)
            })
            .collect()
    }

    /// Computes exact delay until the next visible second change (when Journal banner is visible)
    /// or until the earliest expiry deadline (when Journal is hidden — zero intermediate wakeups).
    pub(super) fn next_undo_wakeup_delay(&self, now: Instant) -> Option<Duration> {
        if self.store.state.journal_locked || self.pending_journal_deletes.is_empty() {
            return None;
        }
        let banner_visible = self.page == Page::Journal;
        let mut min_wait: Option<Duration> = None;
        for item in &self.pending_journal_deletes {
            if item.commit_error.is_some() {
                continue;
            }
            let wait = if now >= item.deadline {
                Duration::ZERO
            } else if banner_visible {
                let rem_ms = item.deadline.saturating_duration_since(now).as_millis() as u64;
                let secs = rem_ms.div_ceil(1000).clamp(1, 5);
                let next_boundary_rem_ms = (secs - 1) * 1000;
                let delta_ms = rem_ms.saturating_sub(next_boundary_rem_ms);
                Duration::from_millis(delta_ms.max(1))
            } else {
                item.deadline.saturating_duration_since(now)
            };
            min_wait = Some(match min_wait {
                Some(prev) => prev.min(wait),
                None => wait,
            });
        }
        min_wait
    }

    pub(super) fn schedule_next_undo_wakeup(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.undo_wakeup_gen = self.undo_wakeup_gen.wrapping_add(1);
        let wakeup_gen = self.undo_wakeup_gen;
        if cfg!(test) {
            return;
        }
        let now = self.app_now();
        let Some(wait) = self.next_undo_wakeup_delay(now) else {
            return;
        };
        cx.spawn_in(window, async move |this, cx| {
            futures_timer::Delay::new(wait).await;
            let _ = this.update_in(cx, |this, window, cx| {
                if this.undo_wakeup_gen != wakeup_gen {
                    return;
                }
                if this.commit_due_journal_deletes() {
                    cx.notify();
                }
                if !this.pending_journal_deletes.is_empty() && !this.store.state.journal_locked {
                    this.schedule_next_undo_wakeup(window, cx);
                }
            });
        })
        .detach();
    }

    pub(super) fn queue_journal_delete_entry(
        &mut self,
        entry_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<bool> {
        anyhow::ensure!(
            !self.store.state.journal_locked,
            "{}",
            self.tr(
                "手账私密锁已开启，请先解锁手账后再删除。",
                "Journal Privacy Lock is active. Unlock your journal first."
            )
        );
        if self.is_journal_entry_pending_delete(&entry_id)
            || !self.store.state.journal.iter().any(|e| e.id == entry_id)
        {
            return Ok(false);
        }
        let now = self.app_now();
        self.spoilers
            .remove(&format!("__journal_entry_expanded:{entry_id}"));
        self.pending_journal_deletes.push(PendingJournalDelete {
            token: entry_id.clone(),
            entry_ids: vec![entry_id],
            is_clear_batch: false,
            deadline: now + JOURNAL_UNDO_WINDOW,
            commit_error: None,
            lock_epoch: self.journal_lock_epoch,
        });
        self.last_undo_countdown_snapshot = self.undo_countdown_snapshot(now);
        self.schedule_next_undo_wakeup(window, cx);
        Ok(true)
    }

    pub(super) fn queue_journal_clear_all(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<bool> {
        anyhow::ensure!(
            !self.store.state.journal_locked,
            "{}",
            self.tr(
                "手账私密锁已开启，请先解锁手账后再删除。",
                "Journal Privacy Lock is active. Unlock your journal first."
            )
        );
        let ids: Vec<String> = self
            .store
            .state
            .journal
            .iter()
            .filter(|e| !self.is_journal_entry_pending_delete(&e.id))
            .map(|e| e.id.clone())
            .collect();
        if ids.is_empty() {
            return Ok(false);
        }
        let now = self.app_now();
        self.pending_journal_delete_seq = self.pending_journal_delete_seq.wrapping_add(1);
        for id in &ids {
            self.spoilers
                .remove(&format!("__journal_entry_expanded:{id}"));
        }
        self.pending_journal_deletes.push(PendingJournalDelete {
            token: format!("clear-{}", self.pending_journal_delete_seq),
            entry_ids: ids,
            is_clear_batch: true,
            deadline: now + JOURNAL_UNDO_WINDOW,
            commit_error: None,
            lock_epoch: self.journal_lock_epoch,
        });
        self.last_undo_countdown_snapshot = self.undo_countdown_snapshot(now);
        self.schedule_next_undo_wakeup(window, cx);
        Ok(true)
    }

    pub(super) fn confirm_journal_delete_action(
        &mut self,
        confirm: &ConfirmAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        match confirm {
            ConfirmAction::DeleteJournalEntry(id) => {
                self.queue_journal_delete_entry(id.clone(), window, cx)?;
            }
            ConfirmAction::ClearJournal => {
                self.queue_journal_clear_all(window, cx)?;
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn clear_journal_undo(&mut self) {
        self.pending_journal_deletes.clear();
        self.last_undo_countdown_snapshot.clear();
        self.undo_wakeup_gen = self.undo_wakeup_gen.wrapping_add(1);
    }

    pub(super) fn prune_pending_journal_deletes_after_sync(&mut self) {
        if self.pending_journal_deletes.is_empty() {
            return;
        }
        let existing_ids: std::collections::HashSet<&str> = self
            .store
            .state
            .journal
            .iter()
            .map(|e| e.id.as_str())
            .collect();
        for item in &mut self.pending_journal_deletes {
            item.entry_ids
                .retain(|id| existing_ids.contains(id.as_str()));
        }
        self.pending_journal_deletes
            .retain(|item| !item.entry_ids.is_empty());
        let now = self.app_now();
        self.last_undo_countdown_snapshot = self.undo_countdown_snapshot(now);
    }

    /// Commits any pending journal deletions whose 5-second undo deadline has elapsed.
    /// Returns `true` when state or visible countdown seconds changed and UI should redraw.
    pub(super) fn commit_due_journal_deletes(&mut self) -> bool {
        if self.pending_journal_deletes.is_empty() {
            return false;
        }
        if self.store.state.journal_locked {
            self.clear_journal_undo();
            return true;
        }
        let now = self.app_now();
        let mut changed = false;
        let mut remaining = Vec::with_capacity(self.pending_journal_deletes.len());
        let pending = std::mem::take(&mut self.pending_journal_deletes);
        for mut item in pending {
            if item.lock_epoch != self.journal_lock_epoch {
                changed = true;
                continue;
            }
            if item.commit_error.is_none() && now >= item.deadline {
                match self.store.delete_journal_entries(&item.entry_ids) {
                    Ok(_) => {
                        changed = true;
                        continue;
                    }
                    Err(err) => {
                        let msg = err.to_string();
                        item.commit_error = Some(msg.clone());
                        self.set_error(msg);
                        changed = true;
                    }
                }
            }
            remaining.push(item);
        }
        self.pending_journal_deletes = remaining;
        let next_snapshot = self.undo_countdown_snapshot(now);
        if next_snapshot != self.last_undo_countdown_snapshot {
            self.last_undo_countdown_snapshot = next_snapshot;
            changed = true;
        }
        changed
    }

    pub(super) fn undo_pending_journal_delete(&mut self, token: &str) -> anyhow::Result<bool> {
        anyhow::ensure!(
            !self.store.state.journal_locked,
            "{}",
            self.tr(
                "手账私密锁已开启，请先解锁手账。",
                "Journal Privacy Lock is active. Unlock your journal first."
            )
        );
        // First settle any already-expired items so an expired item cannot be undone past 5.000s.
        self.commit_due_journal_deletes();
        let now = self.app_now();
        let Some(pos) = self
            .pending_journal_deletes
            .iter()
            .position(|item| item.token == token)
        else {
            return Ok(false);
        };
        let item = &self.pending_journal_deletes[pos];
        if item.commit_error.is_none() && now >= item.deadline {
            self.commit_due_journal_deletes();
            return Ok(false);
        }
        self.pending_journal_deletes.remove(pos);
        self.last_undo_countdown_snapshot = self.undo_countdown_snapshot(now);
        Ok(true)
    }

    pub(super) fn retry_failed_journal_delete(&mut self, token: &str) -> anyhow::Result<bool> {
        anyhow::ensure!(
            !self.store.state.journal_locked,
            "{}",
            self.tr(
                "手账私密锁已开启，请先解锁手账。",
                "Journal Privacy Lock is active. Unlock your journal first."
            )
        );
        let Some(pos) = self
            .pending_journal_deletes
            .iter()
            .position(|item| item.token == token)
        else {
            return Ok(false);
        };
        let ids = self.pending_journal_deletes[pos].entry_ids.clone();
        match self.store.delete_journal_entries(&ids) {
            Ok(_) => {
                self.pending_journal_deletes.remove(pos);
                let now = self.app_now();
                self.last_undo_countdown_snapshot = self.undo_countdown_snapshot(now);
                self.error = None;
                Ok(true)
            }
            Err(err) => {
                let msg = err.to_string();
                self.pending_journal_deletes[pos].commit_error = Some(msg.clone());
                self.set_error(msg);
                Err(err)
            }
        }
    }

    // ── 草稿自动保存（R14 §S1）──

    /// 磁盘上的草稿；锁态下不读（DESIGN §5「锁先于渲染和查询」）。
    #[cfg(all(test, feature = "ui-test"))]
    pub(super) fn journal_draft_on_disk(&self) -> Option<String> {
        if self.store.state.journal_locked {
            return None;
        }
        read_journal_draft(&self.store.root)
    }

    /// 把给定文本落盘或清除；与已知磁盘内容一致时不重复写。锁态下不写。
    fn persist_journal_draft(&self, text: &str) -> bool {
        if self.store.state.journal_locked {
            return false;
        }
        let mut known = self.journal_draft_disk.borrow_mut();
        if known.as_deref() == Some(text) {
            return false;
        }
        if write_journal_draft(&self.store.root, text).is_err() {
            return false;
        }
        *known = Some(text.to_owned());
        true
    }

    /// 把输入框当前内容落盘；锁态下不写。
    pub(super) fn flush_journal_draft(&self, cx: &App) -> bool {
        if self.store.state.journal_locked {
            return false;
        }
        let draft = self.mood_input.read(cx).value().to_string();
        self.persist_journal_draft(&draft)
    }

    /// 保存成条目或清空输入时调用：顶掉未到期的去抖任务，并按给定文本落盘（空串即清除）。
    pub(super) fn settle_journal_draft(&self, text: &str) {
        self.journal_draft_scheduler.settle();
        let _ = self.persist_journal_draft(text);
    }

    /// 重新打开手账时把磁盘草稿读回输入框：锁态不读，输入框已有内容时不覆盖。
    pub(super) fn restore_journal_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.store.state.journal_locked {
            return;
        }
        if !self.mood_input.read(cx).value().is_empty() {
            return;
        }
        let Some(text) = read_journal_draft(&self.store.root) else {
            return;
        };
        *self.journal_draft_disk.borrow_mut() = Some(text.clone());
        self.mood_input
            .update(cx, |state, cx| state.set_value(text, window, cx));
    }

    /// 输入停顿 800ms 后落盘；每次内容变化都会顶掉上一次未到期的任务。
    fn schedule_journal_draft_autosave(&self, cx: &Context<Self>) {
        if self.store.state.journal_locked || !self.journal_bootstrap_done.get() {
            return;
        }
        let draft = self.mood_input.read(cx).value().to_string();
        if self.journal_draft_disk.borrow().as_deref() == Some(draft.as_str()) {
            return;
        }
        let draft_gen = self
            .journal_draft_scheduler
            .on_input(self.app_now(), JOURNAL_DRAFT_AUTOSAVE_DELAY);
        if cfg!(test) {
            return;
        }
        cx.spawn(async move |this, cx| {
            futures_timer::Delay::new(JOURNAL_DRAFT_AUTOSAVE_DELAY).await;
            let _ = this.update(cx, |this, cx| {
                if !this.journal_draft_scheduler.due(this.app_now(), draft_gen) {
                    return;
                }
                this.flush_journal_draft(cx);
            });
        })
        .detach();
    }

    /// 每次会话首次进入未上锁的手账时跑一次：读回草稿，并从本机 FTS5 取一条派生提示。
    /// 锁态下既不读草稿也不查询；查询结果在落地前再复查一次锁。
    fn schedule_journal_bootstrap(&self, cx: &Context<Self>) {
        if self.journal_bootstrap_started.get() || self.store.state.journal_locked {
            return;
        }
        self.journal_bootstrap_started.set(true);
        if cfg!(test) {
            self.journal_bootstrap_done.set(true);
            return;
        }
        let Some(handle) = cx
            .active_window()
            .or_else(|| cx.windows().into_iter().next())
        else {
            self.journal_bootstrap_done.set(true);
            return;
        };
        let db_path = self.store.root.join("glow.db");
        let root = self.store.root.clone();
        cx.spawn(async move |this, cx| {
            let locked = this
                .read_with(cx, |app, _| app.store.state.journal_locked)
                .unwrap_or(true);
            if locked {
                // 锁态不读草稿、不派生；解锁后的下一次渲染再跑一次。
                let _ = this.update(cx, |app, _| app.journal_bootstrap_started.set(false));
                return;
            }
            let line = glow_core::journal_prompts::recent_highlight_lines(
                &db_path,
                glow_core::journal_prompts::RECENT_HIGHLIGHT_LIMIT,
            )
            .ok()
            .and_then(|candidates| pick_unseen_prompt_line(&root, &candidates));
            let _ = handle.update(cx, |_, window, cx| {
                let _ = this.update(cx, |app, cx| {
                    if app.store.state.journal_locked {
                        app.journal_bootstrap_started.set(false);
                        return;
                    }
                    *app.journal_prompt_line.borrow_mut() = Some(line);
                    app.restore_journal_draft(window, cx);
                    app.journal_bootstrap_done.set(true);
                    cx.notify();
                });
            });
        })
        .detach();
    }

    /// 本次会话取到的那一条派生提示；尚未查询或锁态下为 `None`。
    fn journal_prompt_line_text(&self, en: bool) -> Option<String> {
        if self.store.state.journal_locked {
            return None;
        }
        let borrowed = self.journal_prompt_line.borrow();
        let line = borrowed.as_ref()?.as_ref()?;
        Some(glow_core::journal_prompts::prompt_line_text(
            line,
            &today_ymd(),
            en,
        ))
    }

    /// 「换一个」：把当前这一句记进 seen 文件，再取下一条未提示过的划线；锁态下不读不写。
    pub(super) fn cycle_journal_prompt(&mut self, cx: &mut Context<Self>) {
        if self.store.state.journal_locked {
            return;
        }
        let next = glow_core::journal_prompts::recent_highlight_lines(
            &self.store.root.join("glow.db"),
            glow_core::journal_prompts::RECENT_HIGHLIGHT_LIMIT,
        )
        .ok()
        .and_then(|candidates| pick_unseen_prompt_line(&self.store.root, &candidates));
        *self.journal_prompt_line.borrow_mut() = Some(next);
        cx.notify();
    }

    pub(super) fn close_journal_secondary_layers(&mut self) {
        self.spoilers.retain(|flag| {
            !matches!(
                flag.as_str(),
                "__journal_drawer_calendar"
                    | "__journal_drawer_postcard"
                    | "__journal_more_open"
                    | "__journal_mood_picker_open"
                    | BREATH_SESSION_RAN_FLAG
            ) && !flag.starts_with("__journal_entry_expanded:")
        });
        self.journal_breathing_open = false;
        self.breathing_started = None;
    }

    fn breath_pattern(&self) -> BreathPattern {
        breath_pattern_from_flags(self.spoilers.iter().map(String::as_str))
    }

    fn set_breath_pattern(&mut self, id: BreathPatternId, cx: &mut Context<Self>) {
        // Cadence is fixed for a whole session; switching mid-session would desync the countdown.
        if self.breathing_started.is_some() {
            return;
        }
        self.spoilers
            .retain(|flag| !flag.starts_with(BREATH_PATTERN_FLAG_PREFIX));
        self.spoilers.insert(breath_pattern_flag(id));
        cx.notify();
    }

    fn start_breathing_session(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.journal_breathing_open = true;
        self.breathing_started = Some(Instant::now());
        self.last_breathing_sec = None;
        self.spoilers.insert(BREATH_SESSION_RAN_FLAG.to_owned());
        self.schedule_motion_frame(window, cx);
        // 成功不发 Toast（AGENTS §1.4）：呼吸室自身已有就地文案（`breath_room_intro`）。
        cx.notify();
    }

    fn end_breathing_session(&mut self, cx: &mut Context<Self>) {
        self.breathing_started = None;
        self.last_breathing_sec = None;
        self.spoilers.insert(BREATH_SESSION_RAN_FLAG.to_owned());
        // 同上：结束也不发 Toast，就地文案由呼吸室自己给。
        cx.notify();
    }

    fn journal_inline_button(
        &self,
        id: impl Into<SharedString>,
        selector: impl Into<String>,
        label: impl Into<String>,
        icon: Option<IconName>,
        on_click: impl Fn(&mut Self, &ClickEvent, &mut Window, &mut Context<Self>) + 'static,
        cx: &Context<Self>,
    ) -> Button {
        let id = id.into();
        let selector = selector.into();
        #[cfg(all(test, feature = "ui-test"))]
        self.record_rendered_button_id(id.as_ref());
        let mut btn = Button::new(id)
            .label(label.into())
            .ghost()
            .font_family(self.ui_font())
            .text_size(px(TEXT_SM))
            .disabled(self.busy)
            .debug_selector(move || selector.clone())
            .on_click(cx.listener(on_click));
        if let Some(ic) = icon {
            btn = btn.icon(ic);
        }
        btn
    }

    /// 「最近的阅读」：两个轻量汇总 + 最近会话（起止章节、时长、字数、速度）。
    /// 全部取自 core 聚合；锁态下不查询、不构建、不显示任何计数。
    fn render_journal_reading_log(&self) -> AnyElement {
        let t = self.theme();
        let en = self.locale().is_english();
        let Some(view) = self.reading_log_view() else {
            return v_flex()
                .id("journal-reading-log-locked")
                .debug_selector(|| "journal-reading-log-locked".into())
                .w_full()
                .into_any_element();
        };

        let show = MetricVisibility {
            weekly_snapshot: self.store.state.show_weekly_snapshot,
            word_count: self.store.state.show_word_count,
            reading_pace: self.store.state.show_reading_pace,
        };
        let (off_zh, off_en) = reading_log_off_note();
        let off_line = |selector: &'static str, zh: &'static str, en_text: &'static str| {
            let label = self.tr(zh, en_text);
            let note = self.tr(off_zh, off_en);
            div()
                .debug_selector(move || selector.into())
                .w_full()
                .text_size(px(TEXT_SM))
                .font_family(self.ui_font())
                .text_color(rgb(hex(&t.muted)))
                .child(if en {
                    format!("{label}: {note}")
                } else {
                    format!("{label}：{note}")
                })
        };

        let mut section = v_flex()
            .id("journal-reading-log")
            .debug_selector(|| "journal-reading-log".into())
            .w_full()
            .gap_3()
            .child(
                div()
                    .text_size(px(TEXT_HEADING))
                    .font_family(self.display_font())
                    .text_color(rgb(hex(&t.text)))
                    .child(self.tr("最近的阅读", "Recent Reading")),
            )
            // 关闭的指标给中性说明，不留空白（R01 #2）。
            .when(!show.word_count, |el| {
                el.child(off_line(
                    "journal-reading-log-off-words",
                    "字数",
                    "Word count",
                ))
            })
            .when(!show.reading_pace, |el| {
                el.child(off_line(
                    "journal-reading-log-off-pace",
                    "阅读速度",
                    "Reading pace",
                ))
            });

        if view.is_empty() {
            let (empty_zh, empty_en) = reading_log_empty_note();
            return section
                .child(
                    div()
                        .id("journal-reading-log-empty")
                        .debug_selector(|| "journal-reading-log-empty".into())
                        .w_full()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.tr(empty_zh, empty_en)),
                )
                .into_any_element();
        }

        if show.weekly_snapshot {
            let mut summary_row = h_flex().gap_5().flex_wrap().items_start();
            for (index, summary) in view.summaries.iter().enumerate() {
                let selector = format!("journal-reading-log-summary-{index}");
                summary_row = summary_row.child(
                    v_flex()
                        .id(SharedString::from(selector.clone()))
                        .debug_selector(move || selector.clone())
                        .gap_0p5()
                        .min_w(px(180.))
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(reading_log_summary_label(
                                    READING_LOG_SUMMARY_DAYS[index],
                                    en,
                                )),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_BODY))
                                .font_family(self.ui_font())
                                .font_features(tabular_numeral_features())
                                .text_color(rgb(hex(&t.text)))
                                .child(reading_log_summary_line(summary, en, show)),
                        ),
                );
            }
            section = section.child(summary_row);
        }

        let mut list = v_flex()
            .id("journal-reading-log-list")
            .debug_selector(|| "journal-reading-log-list".into())
            .w_full();
        for (index, row) in view.rows.iter().enumerate() {
            let selector = format!("journal-session-row-{index}");
            list = list.child(
                h_flex()
                    .id(SharedString::from(selector.clone()))
                    .debug_selector(move || selector.clone())
                    .w_full()
                    .justify_between()
                    .items_baseline()
                    .gap_3()
                    .py_2()
                    .when(index > 0, |el| {
                        el.border_t_1().border_color(self.border_subtle())
                    })
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_size(px(TEXT_BODY))
                                    .font_family(self.editorial_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(reading_log_span(
                                        row.start_chapter.as_deref(),
                                        row.end_chapter.as_deref(),
                                        en,
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(row.when.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .font_features(tabular_numeral_features())
                            .text_color(rgb(hex(&t.muted)))
                            .child(reading_log_metrics(row, en, show)),
                    ),
            );
        }
        section = section.child(list);

        section.into_any_element()
    }

    fn render_journal_calendar_drawer(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let en = self.locale().is_english();
        // DESIGN §5「锁先于渲染和查询」：锁态下不查询会话，也不构建任何汇总。
        if self.store.state.journal_locked {
            return v_flex()
                .id("journal-reading-log-locked")
                .debug_selector(|| "journal-reading-log-locked".into())
                .w_full()
                .p_5()
                .rounded_lg()
                .bg(rgb(hex(&t.paper)))
                .border_1()
                .border_color(self.border_subtle())
                .child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.tr("手账已上锁", "Journal is Locked")),
                )
                .into_any_element();
        }
        let (ym, year, month) = current_ym();
        // 周快照关闭：不查询月历、不渲染日格，只给中性说明（R01 #2）；阅读记录本身照常显示。
        let show_weekly = self.store.state.show_weekly_snapshot;
        let monthly = if show_weekly {
            self.store
                .monthly_reading_summary(&ym)
                .unwrap_or(glow_core::MonthlyReadingSummary {
                    year_month: ym.clone(),
                    total_minutes: 0,
                    active_days: 0,
                    daily_minutes: vec![],
                })
        } else {
            glow_core::MonthlyReadingSummary {
                year_month: ym.clone(),
                total_minutes: 0,
                active_days: 0,
                daily_minutes: vec![],
            }
        };
        let total_days = days_in_month(year, month);
        let mut day_cells = h_flex().gap_1p5().flex_wrap().items_center();
        for day in 1..=total_days {
            if !show_weekly {
                break;
            }
            let key = format!("{year:04}-{month:02}-{day:02}");
            let mins = monthly
                .daily_minutes
                .iter()
                .find(|(d, _)| d == &key)
                .map(|(_, m)| *m)
                .unwrap_or(0);
            let opacity = if mins >= 40 {
                0.88
            } else if mins >= 15 {
                0.58
            } else if mins > 0 {
                0.30
            } else {
                0.06
            };
            day_cells = day_cells.child(
                div()
                    .w(px(24.))
                    .h(px(24.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(if mins > 0 {
                        rgb(hex(&t.accent)).opacity(opacity)
                    } else {
                        rgb(hex(&t.text)).opacity(0.05)
                    })
                    .border_1()
                    .border_color(if mins > 0 {
                        Hsla::from(rgb(hex(&t.accent)).opacity(0.38))
                    } else {
                        self.border_subtle()
                    })
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(if mins >= 40 {
                        rgb(hex(&t.paper))
                    } else if mins > 0 {
                        rgb(hex(&t.text))
                    } else {
                        rgb(hex(&t.muted))
                    })
                    .child(format!("{day}")),
            );
        }
        let finished_books_count = self
            .store
            .state
            .books
            .iter()
            .filter(|b| b.effective_status() == "finished")
            .count();

        let mut spectrum_dots = h_flex().gap_1p5().items_center().flex_wrap();
        let recent_with_mood: Vec<&JournalEntry> = self
            .store
            .state
            .journal
            .iter()
            .filter(|e| e.mood.is_some())
            .take(14)
            .collect();
        for entry in recent_with_mood.iter().rev() {
            let dot_hex = mood_spectrum_color(entry.mood.as_deref());
            spectrum_dots = spectrum_dots.child(
                div()
                    .w(px(12.))
                    .h(px(7.))
                    .rounded_full()
                    .bg(rgb(dot_hex).opacity(0.86)),
            );
        }

        v_flex()
            .id("monthly-glow-calendar")
            .debug_selector(|| "monthly-glow-calendar".into())
            .w_full()
            .p_5()
            .gap_3p5()
            .rounded_lg()
            .bg(rgb(hex(&t.paper)))
            .border_1()
            .border_color(self.border_subtle())
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        v_flex()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.display_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(if en {
                                        format!("{year}-{month:02} · Quiet Reading Log")
                                    } else {
                                        format!("{year} 年 {month} 月 · 静读月历")
                                    }),
                            )
                            .child(
                                div()
                                    .when(!show_weekly, |el| {
                                        el.debug_selector(|| "journal-calendar-weekly-off".into())
                                    })
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(if !show_weekly {
                                        let (off_zh, off_en) = reading_log_off_note();
                                        let label = self.tr("周快照", "Weekly snapshot");
                                        let note = self.tr(off_zh, off_en);
                                        if en {
                                            format!("{label}: {note}")
                                        } else {
                                            format!("{label}：{note}")
                                        }
                                    } else if en {
                                        format!(
                                            "{} reading days this month · {} min total · {} finished in library",
                                            monthly.active_days,
                                            monthly.total_minutes,
                                            finished_books_count
                                        )
                                    } else {
                                        format!(
                                            "本月静读 {} 天 · 共 {} 分钟 · 全库已完读 {} 本",
                                            monthly.active_days,
                                            monthly.total_minutes,
                                            finished_books_count
                                        )
                                    }),
                            ),
                    )
                    .child(self.journal_inline_button(
                        "journal-calendar-close",
                        "journal-calendar-close",
                        self.tr("收起", "Close"),
                        Some(IconName::X),
                        |this, _, _, cx| {
                            this.spoilers.remove("__journal_drawer_calendar");
                            cx.notify();
                        },
                        cx,
                    )),
            )
            .child(self.render_journal_reading_log())
            .when(show_weekly, |el| el.child(day_cells))
            .when(!recent_with_mood.is_empty(), |el| {
                el.child(
                    h_flex()
                        .pt_2p5()
                        .border_t_1()
                        .border_color(self.border_subtle())
                        .gap_3()
                        .items_center()
                        .flex_wrap()
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(self.tr("近期心境回顾", "Recent Mood Notes")),
                        )
                        .child(spectrum_dots),
                )
            })
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)).opacity(if is_dark { 0.88 } else { 0.92 }))
                    .child(self.tr(
                        "无连续打卡要求 · 空白的日子同样属于你。",
                        "No streaks or penalties · Quiet days belong here too.",
                    )),
            )
            .into_any_element()
    }

    fn render_journal_breathing_drawer(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let t = self.theme();
        let en = self.locale().is_english();
        let snap = self.motion_snapshot();
        let pattern = self.breath_pattern();
        let (safety_zh, safety_en) = breath_room_safety_note();

        if let Some(started) = self.breathing_started {
            let elapsed = started.elapsed().as_secs_f32();
            let tick = breath_tick(&pattern, elapsed);
            let (label_zh, label_en) = breath_stage_label(tick.stage);
            let (cue_zh, cue_en) = breath_stage_cue(&pattern, tick.stage);
            let (title_zh, title_en) = breath_pattern_label(pattern.id);
            let session_left = breath_session_secs_left(elapsed);
            let session_ratio = breath_session_ratio(elapsed);
            Some(
                v_flex()
                    .id("journal-breathing-card")
                    .debug_selector(|| "journal-breathing-card".into())
                    .w_full()
                    .p_5()
                    .gap_3p5()
                    .rounded_lg()
                    .bg(rgb(hex(&t.paper)))
                    .border_1()
                    .border_color(rgb(hex(&t.accent)).opacity(0.42))
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_size(px(TEXT_BODY))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(self.tr(title_zh, title_en)),
                            )
                            .child(self.journal_inline_button(
                                "journal-breathing-card-end",
                                "结束呼吸",
                                self.tr("结束呼吸", "End Breathing"),
                                Some(IconName::X),
                                |this, _, _, cx| this.end_breathing_session(cx),
                                cx,
                            )),
                    )
                    .child(
                        h_flex()
                            .gap_5()
                            .items_center()
                            .when(!t.reduced_motion, |el| {
                                el.child(prism::breathing_orb_canvas(
                                    snap.clone(),
                                    breath_orb_elapsed(&tick),
                                ))
                            })
                            .child(
                                v_flex()
                                    .flex_1()
                                    .gap_1p5()
                                    .child(
                                        h_flex()
                                            .gap_2p5()
                                            .items_baseline()
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_DISPLAY))
                                                    .font_family(self.display_font())
                                                    .text_color(rgb(hex(&t.text)))
                                                    .child(self.tr(label_zh, label_en)),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_HEADING))
                                                    .font_family(self.ui_font())
                                                    .text_color(rgb(hex(&t.accent)))
                                                    .child(format!("{} s", tick.seconds_left)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(if en { cue_en } else { cue_zh }),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .items_center()
                                            .pt_1()
                                            .child(
                                                div()
                                                    .w(px(140.))
                                                    .h(px(4.))
                                                    .rounded_full()
                                                    .overflow_hidden()
                                                    .bg(rgb(hex(&t.text)).opacity(0.10))
                                                    .child(
                                                        div()
                                                            .w(relative(session_ratio.max(0.03)))
                                                            .h_full()
                                                            .rounded_full()
                                                            .bg(rgb(hex(&t.accent))),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_SM))
                                                    .font_family(self.ui_font())
                                                    .text_color(rgb(hex(&t.muted)))
                                                    .child(if en {
                                                        format!("{session_left}s left")
                                                    } else {
                                                        format!("还剩 {session_left} 秒")
                                                    }),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(safety_zh, safety_en)),
                    )
                    .into_any_element(),
            )
        } else if self.journal_breathing_open {
            let (intro_zh, intro_en) = if self.spoilers.contains(BREATH_SESSION_RAN_FLAG) {
                breath_room_ending()
            } else {
                breath_room_intro()
            };
            let (cadence_zh, cadence_en) = breath_pattern_cadence(&pattern);
            let (evidence_zh, evidence_en) = breath_pattern_evidence(pattern.id);
            let mut pattern_row = h_flex().gap_2().items_center().flex_wrap();
            for option in BREATH_PATTERNS {
                let option_id = option.id;
                let key = breath_pattern_key(option_id);
                let (option_zh, option_en) = breath_pattern_label(option_id);
                pattern_row = pattern_row.child(
                    self.journal_inline_button(
                        format!("journal-breathing-pattern-{key}"),
                        format!("journal-breathing-pattern-{key}"),
                        self.tr(option_zh, option_en),
                        None,
                        move |this, _, _, cx| this.set_breath_pattern(option_id, cx),
                        cx,
                    )
                    .toggled(pattern.id == option_id),
                );
            }
            Some(
                v_flex()
                    .id("journal-breathing-card")
                    .debug_selector(|| "journal-breathing-card".into())
                    .w_full()
                    .p_5()
                    .gap_3()
                    .rounded_lg()
                    .bg(rgb(hex(&t.paper)))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.display_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(self.tr("呼吸室", "Breathing Room")),
                            )
                            .child(self.journal_inline_button(
                                "journal-breathing-card-close",
                                "journal-breathing-card-close",
                                self.tr("收起", "Close"),
                                Some(IconName::X),
                                |this, _, _, cx| {
                                    this.close_journal_secondary_layers();
                                    cx.notify();
                                },
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.text)).opacity(0.86))
                            .child(self.tr(intro_zh, intro_en)),
                    )
                    .child(pattern_row)
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(if en {
                                format!("{cadence_en} · {evidence_en}")
                            } else {
                                format!("{cadence_zh} · {evidence_zh}")
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .flex_wrap()
                            .child(
                                self.journal_inline_button(
                                    "journal-breathing-card-start",
                                    "journal-breathing-card-start",
                                    self.tr("开始 1 分钟呼吸", "Start 1-Min Breathe"),
                                    Some(IconName::Wind),
                                    |this, _, window, cx| this.start_breathing_session(window, cx),
                                    cx,
                                )
                                .primary(),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(200.))
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(safety_zh, safety_en)),
                            ),
                    )
                    .into_any_element(),
            )
        } else {
            None
        }
    }

    fn render_journal_postcard_drawer(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let en = self.locale().is_english();
        let rediscovery = self.daily_rediscovery();
        let mut card = v_flex()
            .id("journal-rediscovery-postcard")
            .debug_selector(|| "journal-rediscovery-postcard".into())
            .w_full()
            .p_5()
            .gap_3()
            .rounded_lg()
            .bg(rgb(hex(&t.paper)))
            .border_1()
            .border_color(self.border_subtle())
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                Icon::new(IconName::Feather)
                                    .size(px(14.))
                                    .text_color(rgb(hex(&t.accent))),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.display_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(
                                        self.tr("跨时空重逢明信片", "Postcard from Past Reading"),
                                    ),
                            ),
                    )
                    .child(self.journal_inline_button(
                        "journal-postcard-close",
                        "journal-postcard-close",
                        self.tr("收起", "Close"),
                        Some(IconName::X),
                        |this, _, _, cx| {
                            this.spoilers.remove("__journal_drawer_postcard");
                            cx.notify();
                        },
                        cx,
                    )),
            );

        if let Some((quote, source, target, total)) = rediscovery {
            let mut actions = h_flex().gap_2().items_center().flex_wrap();
            if let Some(loc) = target {
                actions = actions.child(
                    self.button_with_icon_id(
                        "journal-rediscovery-jump",
                        self.tr("回到书中这一段", "Jump to Passage"),
                        IconName::ArrowUpRight,
                        Action::OpenAt(Box::new(loc)),
                        cx,
                    )
                    .primary(),
                );
            }
            if total > 1 {
                actions = actions.child(self.button_with_icon_id(
                    "journal-rediscovery-next",
                    self.tr("换一封", "Another"),
                    IconName::RefreshCw,
                    Action::NextRediscovery,
                    cx,
                ));
            }
            card = card
                .child(
                    div()
                        .pl_3p5()
                        .border_l_2()
                        .border_color(rgb(hex(&t.accent)))
                        .text_size(px(TEXT_BODY))
                        .font_family(self.editorial_font())
                        .line_height(relative(1.7))
                        .text_color(rgb(hex(&t.text)))
                        .child(if en {
                            format!("“{quote}”")
                        } else {
                            format!("「{quote}」")
                        }),
                )
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .flex_wrap()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(source),
                        )
                        .child(actions),
                );
        } else {
            card = card.child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.tr(
                        "书页里划下的句子或收藏的手账，会在往后的某一天寄来一封重逢明信片。",
                        "Highlights or starred journal notes will return here later as a quiet postcard.",
                    )),
            );
        }

        card.into_any_element()
    }

    fn render_journal_more_menu(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let locked = self.store.state.journal_locked;
        let calendar_open = self.spoilers.contains("__journal_drawer_calendar");
        let postcard_open = self.spoilers.contains("__journal_drawer_postcard");
        let breathing_open = self.breathing_started.is_some() || self.journal_breathing_open;
        let export_book_id = self
            .active_book
            .clone()
            .filter(|id| self.store.state.books.iter().any(|b| &b.id == id))
            .or_else(|| {
                self.store
                    .state
                    .last_book
                    .clone()
                    .filter(|id| self.store.state.books.iter().any(|b| &b.id == id))
            })
            .or_else(|| self.store.state.books.first().map(|b| b.id.clone()));

        // D135 Row 1: Strictly two labeled linear-icon entries (Reading Log / Calendar & Breathing Room)
        let primary_drawers_row = h_flex()
            .id("journal-more-primary-row")
            .debug_selector(|| "journal-more-primary-row".into())
            .gap_2()
            .flex_wrap()
            .items_center()
            .child(
                self.journal_inline_button(
                    "journal-toggle-calendar",
                    "journal-toggle-calendar",
                    self.tr("阅读记录", "Reading Log"),
                    Some(IconName::Sun),
                    |this, _, _, cx| {
                        let open = !this.spoilers.remove("__journal_drawer_calendar");
                        this.spoilers.remove("__journal_more_open");
                        if open {
                            this.spoilers.remove("__journal_drawer_postcard");
                            this.journal_breathing_open = false;
                            this.spoilers.insert("__journal_drawer_calendar".into());
                        }
                        cx.notify();
                    },
                    cx,
                )
                .toggled(calendar_open),
            )
            .child(
                self.journal_inline_button(
                    "journal-header-breathing",
                    "journal-header-breathing",
                    if self.breathing_started.is_some() {
                        self.tr("结束呼吸", "End Breathing")
                    } else {
                        self.tr("呼吸室", "Breathing Room")
                    },
                    Some(IconName::Wind),
                    |this, _, _, cx| {
                        this.spoilers.remove("__journal_more_open");
                        if this.breathing_started.is_some() {
                            this.end_breathing_session(cx);
                        } else if this.journal_breathing_open {
                            this.close_journal_secondary_layers();
                            cx.notify();
                        } else {
                            this.spoilers.remove("__journal_drawer_calendar");
                            this.spoilers.remove("__journal_drawer_postcard");
                            this.spoilers.remove(BREATH_SESSION_RAN_FLAG);
                            this.journal_breathing_open = true;
                            cx.notify();
                        }
                    },
                    cx,
                )
                .toggled(breathing_open),
            );

        // D135 Row 2: Search & Filter, Rediscovery Postcard
        let discovery_row = h_flex()
            .gap_2()
            .flex_wrap()
            .items_center()
            .child(
                self.journal_inline_button(
                    "journal-toggle-search-filter",
                    "journal-toggle-search-filter",
                    self.tr("搜索与筛选", "Search & Filter"),
                    Some(IconName::Search),
                    |this, _, window, cx| {
                        this.journal_search_open = !this.journal_search_open;
                        this.spoilers.remove("__journal_more_open");
                        if this.journal_search_open {
                            let focus = this.journal_search.read(cx).focus_handle(cx).clone();
                            window.focus(&focus, cx);
                        }
                        cx.notify();
                    },
                    cx,
                )
                .toggled(self.journal_search_open),
            )
            .child(
                self.journal_inline_button(
                    "journal-toggle-postcard",
                    "journal-toggle-postcard",
                    self.tr("重逢明信片", "Postcard"),
                    Some(IconName::Feather),
                    |this, _, _, cx| {
                        let open = !this.spoilers.remove("__journal_drawer_postcard");
                        this.spoilers.remove("__journal_more_open");
                        if open {
                            this.spoilers.remove("__journal_drawer_calendar");
                            this.journal_breathing_open = false;
                            this.spoilers.insert("__journal_drawer_postcard".into());
                        }
                        cx.notify();
                    },
                    cx,
                )
                .toggled(postcard_open),
            )
            .child(self.journal_inline_button(
                "journal-open-journey",
                "journal-open-journey",
                self.tr("阅读旅程", "Reading Journey"),
                Some(IconName::BookOpen),
                |this, _, window, cx| {
                    this.spoilers.remove("__journal_more_open");
                    this.close_journal_secondary_layers();
                    this.journal_search_open = false;
                    this.open_journey(window, cx);
                },
                cx,
            ));

        let mut actions = h_flex()
            .gap_2()
            .flex_wrap()
            .items_center()
            .child(
                self.button_with_icon_id(
                    "journal-more-lock",
                    if locked {
                        self.tr("解锁手账", "Unlock Journal")
                    } else {
                        self.tr("手账隐私锁", "Privacy Lock")
                    },
                    IconName::Focus,
                    Action::ToggleJournalLock,
                    cx,
                )
                .toggled(locked),
            )
            .child(
                self.button_with_icon_id(
                    "journal-more-export-md",
                    self.tr("导出手账 Markdown", "Export Journal MD"),
                    IconName::Download,
                    Action::ExportJournalMarkdown,
                    cx,
                )
                .disabled(locked),
            )
            .child(
                self.button_with_icon_id(
                    "journal-more-export-obsidian",
                    self.tr("导出 Obsidian Vault", "Obsidian Vault"),
                    IconName::ArrowUpRight,
                    Action::ExportObsidianVault,
                    cx,
                )
                .disabled(locked),
            );

        if let Some(book_id) = export_book_id {
            actions = actions.child(self.button_with_icon_id(
                "journal-more-export-book",
                self.tr("导出单书 Markdown", "Export Book MD"),
                IconName::BookOpen,
                Action::ExportBookMarkdown(book_id),
                cx,
            ));
        }

        actions = actions
            .child(self.button_with_icon_id(
                "journal-more-export-notion",
                self.tr("导出 Notion CSV", "Notion CSV"),
                IconName::FileText,
                Action::ExportNotionCsv,
                cx,
            ))
            .child(
                self.button_with_icon_id(
                    "journal-more-clear",
                    self.tr("清空日记", "Clear Journal"),
                    IconName::Trash,
                    Action::ClearJournal,
                    cx,
                )
                .disabled(locked || !self.has_visible_journal_entries()),
            );

        v_flex()
            .id("journal-more-menu")
            .debug_selector(|| "journal-more-menu".into())
            .w_full()
            .p_4()
            .gap_3()
            .rounded_lg()
            .bg(rgb(hex(&t.paper)))
            .border_1()
            .border_color(self.border_subtle())
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_weight(FontWeight::MEDIUM)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr("更多工具与管理", "More Tools & Management")),
                    )
                    .child(self.journal_inline_button(
                        "journal-more-close",
                        "journal-more-close",
                        self.tr("收起", "Close"),
                        Some(IconName::X),
                        |this, _, _, cx| {
                            this.spoilers.remove("__journal_more_open");
                            cx.notify();
                        },
                        cx,
                    )),
            )
            .child(primary_drawers_row)
            .child(
                div()
                    .pt_2()
                    .border_t_1()
                    .border_color(self.border_subtle())
                    .child(discovery_row),
            )
            .child(
                div()
                    .pt_2()
                    .border_t_1()
                    .border_color(self.border_subtle())
                    .child(actions),
            )
            .into_any_element()
    }

    pub(super) fn journal(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let en = self.locale().is_english();
        let locked = self.store.state.journal_locked;

        // Locked state covers BOTH empty and non-empty journal: reveals zero counts, dates, or content
        if locked {
            let locked_content = v_flex()
                .w_full()
                .max_w(px(1160.))
                .mx_auto()
                .gap_6()
                .child(
                    div()
                        .text_size(px(TEXT_DISPLAY))
                        .font_weight(FontWeight::SEMIBOLD)
                        .font_family(self.display_font())
                        .text_color(rgb(hex(&t.text)))
                        .child(self.tr("手账", "Journal")),
                )
                .child(
                    v_flex()
                        .id("journal-locked-veil-bar")
                        .debug_selector(|| "journal-locked-veil-bar".into())
                        .w_full()
                        .py_12()
                        .px_6()
                        .items_center()
                        .gap_4()
                        .rounded_lg()
                        .bg(rgb(hex(&t.paper)))
                        .border_1()
                        .border_color(self.border_subtle())
                        .child(
                            Icon::new(IconName::Focus)
                                .size(px(24.))
                                .text_color(rgb(hex(&t.accent))),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_HEADING))
                                .font_family(self.display_font())
                                .text_color(rgb(hex(&t.text)))
                                .child(self.tr("手账已上锁", "Journal is Locked")),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_BODY))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(self.tr(
                                    "私密锁开启期间，随笔、检索、书摘卡、明信片与导出均已隐藏保护。",
                                    "Entries, search, quote cards, postcards, and exports stay concealed while locked.",
                                )),
                        )
                        .child(
                            self.button_with_icon_id(
                                "journal-overlay-unlock",
                                self.tr("解锁手账", "Unlock Journal"),
                                IconName::Focus,
                                Action::ToggleJournalLock,
                                cx,
                            )
                            .primary()
                            .debug_selector(|| "journal-overlay-unlock".into()),
                        ),
                );
            return v_flex()
                .id("journal-scroll")
                .track_scroll(&self.mood_scroll)
                .overflow_y_scroll()
                .size_full()
                .px_7()
                .py_6()
                .child(locked_content)
                .into_any_element();
        }

        let calendar_open = self.spoilers.contains("__journal_drawer_calendar");
        let postcard_open = self.spoilers.contains("__journal_drawer_postcard");
        let more_open = self.spoilers.contains("__journal_more_open");

        // 每次会话首次进入未上锁的手账：读回草稿 + 取一条派生提示；之后按去抖落盘。
        self.schedule_journal_bootstrap(cx);
        self.schedule_journal_draft_autosave(cx);

        // 50px 页眉栏（与书房 / 书页一致）：左对齐标题 + 右上「更多」（仍在 D §1.2 <= 5 预算内）。
        let header = h_flex()
            .w_full()
            .h(px(50.))
            .flex_shrink_0()
            .justify_between()
            .items_center()
            .gap_3()
            .border_b_1()
            .border_color(self.border_subtle())
            .child(
                div()
                    .text_size(px(TEXT_DISPLAY))
                    .font_weight(FontWeight::SEMIBOLD)
                    .font_family(self.display_font())
                    .text_color(rgb(hex(&t.text)))
                    .child(self.tr("手账", "Journal")),
            )
            .child(
                self.journal_inline_button(
                    "journal-more-trigger",
                    "journal-more-trigger",
                    self.tr("更多", "More"),
                    Some(IconName::Ellipsis),
                    |this, _, _, cx| {
                        let open = !this.spoilers.remove("__journal_more_open");
                        if open {
                            this.spoilers.insert("__journal_more_open".into());
                        }
                        cx.notify();
                    },
                    cx,
                )
                .toggled(more_open),
            );

        // Left Pane: Uncoated-Paper Direct Writer (zero mandatory mood wall, zero pet)
        let raw_draft = self.mood_input.read(cx).value().to_string();
        let trimmed_draft = raw_draft.trim();
        let input_count = trimmed_draft.chars().count();
        let is_editing = input_count > 0;
        let (privacy_zh, privacy_en) = writer_privacy_note();
        let (pace_zh, pace_en) = writer_pace_note();
        // 写法建议只在写下第一篇随笔之前出现，之后收起（R12 #3）；隐私承诺常驻。
        let show_pace_note = !self
            .store
            .state
            .journal
            .iter()
            .any(|entry| entry.kind == "mood");
        // 空态提示只来自读者自己的划线；没有划线（或已关闭）时不显示任何提示。
        let derived_prompt = self.journal_prompt_line_text(en);
        let writer_prompt_hidden = self.spoilers.contains(WRITER_PROMPT_HIDDEN_FLAG);
        // 查完本机划线、一条也没有：只说明「还没有划线」这件事本身，不做任何情绪引导、
        // 不预写安慰（DESIGN §3.3「不伪造真诚」）。查询未完成或锁态时不显示，避免说错。
        let no_highlight_note = !is_editing
            && !writer_prompt_hidden
            && derived_prompt.is_none()
            && self.journal_bootstrap_done.get()
            && !self.store.state.journal_locked;
        let mood_picker_open = self.spoilers.contains("__journal_mood_picker_open");
        let mood_chosen = !self.mood.trim().is_empty();
        let retry_pending = self
            .mood_unsaved
            .as_ref()
            .is_some_and(|pending| pending.input == trimmed_draft && pending.mood == self.mood);

        let mood_micro_label = if mood_chosen {
            i18n::mood_name(self.locale(), &self.mood).to_owned()
        } else {
            self.tr("心境（可选）", "Mood (optional)").to_owned()
        };

        let mut writer_pane = v_flex()
            .id("journal-writer-pane")
            .debug_selector(|| "journal-writer-pane".into())
            .flex_1()
            .min_w(px(300.))
            .gap_4()
            .child(
                v_flex()
                    .w_full()
                    .p_5()
                    .gap_3p5()
                    .rounded_lg()
                    .bg(rgb(hex(&t.paper)))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .debug_selector(|| "journal-writer-privacy-note".into())
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(privacy_zh, privacy_en)),
                    )
                    .when(show_pace_note, |el| {
                        el.child(
                            div()
                                .debug_selector(|| "journal-writer-pace-note".into())
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(self.tr(pace_zh, pace_en)),
                        )
                    })
                    .when_some(
                        (!is_editing && !writer_prompt_hidden)
                            .then(|| derived_prompt.clone())
                            .flatten(),
                        |el, prompt| {
                            el.child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.editorial_font())
                                            .text_color(rgb(hex(&t.text)).opacity(0.86))
                                            .child(prompt),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_1()
                                            .items_center()
                                            .flex_shrink_0()
                                            .child(self.journal_inline_button(
                                                "journal-writer-prompt-next",
                                                "journal-writer-prompt-next",
                                                self.tr("换一个", "Another"),
                                                None,
                                                |this, _, _, cx| {
                                                    this.cycle_journal_prompt(cx);
                                                },
                                                cx,
                                            ))
                                            .child(self.journal_inline_button(
                                                "journal-writer-prompt-hide",
                                                "journal-writer-prompt-hide",
                                                self.tr("不再提示", "Don't show again"),
                                                None,
                                                |this, _, _, cx| {
                                                    this.spoilers
                                                        .insert(WRITER_PROMPT_HIDDEN_FLAG.to_owned());
                                                    cx.notify();
                                                },
                                                cx,
                                            )),
                                    ),
                            )
                        },
                    )
                    .when(no_highlight_note, |el| {
                        el.child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.editorial_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(self.tr(
                                    "还没有划线。读到想留下的一句，选中它，划线。",
                                    "No highlights yet. When a line stays with you, select it and highlight it.",
                                )),
                        )
                    })
                    .child({
                        // 占位符自绘（round4 视觉·手账）：UI 字体 15px + --muted-ink。
                        // 读屏口径 = aria-hidden="true"：GPUI 没有 aria-hidden setter，元素必须同时
                        // 具备 id 与 a11y_role 才进无障碍树；本层刻意不给 role、不给任何 aria_* 属性，
                        // 文本用无 id 的 `SharedString`（不是自带 id 的 `text!` 宏），因此不产生无障碍节点。
                        // 内建占位符已在 `mod.rs` 置空，读屏不会读两遍。
                        // ui-test 用 `test_support()` 观测本层的无障碍快照并断言 role 为 None。
                        // 叠在透明底的输入框下层，不拦截点击，也不遮住光标与已输入的字。
                        let (placeholder_zh, placeholder_en) = writer_placeholder();
                        div()
                            .relative()
                            .w_full()
                            .when(!is_editing, |el| {
                                el.child(
                                    div()
                                        .id("journal-writer-placeholder")
                                        .debug_selector(|| "journal-writer-placeholder".into())
                                        .absolute()
                                        .left(px(10.))
                                        .top(px(8.))
                                        .text_size(px(15.))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(self.tr(placeholder_zh, placeholder_en))
                                        // 只观测、不改语义：test-support 关闭时原样返回。
                                        .test_support(),
                                )
                            })
                            .child(
                                Textarea::new(&self.mood_input)
                                    .aria_label(self.tr("手账随笔", "Journal note"))
                                    // 与时间线卡片同一套正文字体角色（DESIGN §2.3），中英回退一致：
                                    // 写的字与回看的字是同一种。
                                    .font_family(self.editorial_font())
                                    .text_size(px(TEXT_HEADING))
                                    .bg(Hsla::transparent_black())
                                    .w_full(),
                            )
                    })
                    .when(mood_picker_open, |el| {
                        let mut chips = h_flex().gap_1p5().flex_wrap().items_center();
                        chips = chips.child(
                            self.journal_inline_button(
                                "journal-mood-none",
                                "journal-mood-none",
                                self.tr("不标记", "None"),
                                None,
                                |this, _, _, cx| {
                                    this.mood.clear();
                                    this.spoilers.remove("__journal_mood_chosen");
                                    this.spoilers.remove("__journal_mood_picker_open");
                                    cx.notify();
                                },
                                cx,
                            )
                            .toggled(!mood_chosen),
                        );
                        for &m in echo::MOODS {
                            let m_owned = m.to_owned();
                            let active = mood_chosen && self.mood == m;
                            chips = chips.child(
                                self.journal_inline_button(
                                    format!("journal-mood-opt-{m}"),
                                    format!("journal-mood-opt-{m}"),
                                    i18n::mood_name(self.locale(), m),
                                    None,
                                    move |this, _, window, cx| {
                                        this.act(Action::Mood(m_owned.clone()), window, cx);
                                        this.spoilers.insert("__journal_mood_chosen".into());
                                        this.spoilers.remove("__journal_mood_picker_open");
                                        cx.notify();
                                    },
                                    cx,
                                )
                                .toggled(active),
                            );
                        }
                        el.child(
                            div()
                                .pt_2()
                                .border_t_1()
                                .border_color(self.border_subtle())
                                .child(chips),
                        )
                    })
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .flex_wrap()
                            .gap_2()
                            .pt_1()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .flex_wrap()
                                    .when(is_editing || mood_chosen || mood_picker_open, |el| {
                                        el.child(
                                            self.journal_inline_button(
                                                "journal-mood-toggle",
                                                "journal-mood-toggle",
                                                mood_micro_label,
                                                Some(IconName::Feather),
                                                |this, _, _, cx| {
                                                    if !this
                                                        .spoilers
                                                        .remove("__journal_mood_picker_open")
                                                    {
                                                        this.spoilers.insert(
                                                            "__journal_mood_picker_open".into(),
                                                        );
                                                    }
                                                    cx.notify();
                                                },
                                                cx,
                                            )
                                            .toggled(mood_chosen || mood_picker_open),
                                        )
                                    })
                                    .when(is_editing, |el| {
                                        el.child(
                                            div()
                                                .text_size(px(TEXT_SM))
                                                .font_family(self.ui_font())
                                                .text_color(rgb(hex(&t.muted)))
                                                .child(format!("{input_count}/1000")),
                                        )
                                        .child(self.journal_inline_button(
                                            "journal-draft-cancel",
                                            "journal-draft-cancel",
                                            self.tr("取消", "Clear"),
                                            None,
                                            |this, _, window, cx| {
                                                this.mood_input.update(cx, |s, cx| {
                                                    s.set_value("", window, cx)
                                                });
                                                this.mood.clear();
                                                this.spoilers.remove("__journal_mood_chosen");
                                                this.spoilers.remove("__journal_mood_picker_open");
                                                this.settle_journal_draft("");
                                                cx.notify();
                                            },
                                            cx,
                                        ))
                                    }),
                            )
                            .child(
                                h_flex()
                                    .gap_1p5()
                                    .items_center()
                                    .flex_wrap()
                                    .when(retry_pending || self.mood_rx.is_some(), |el| {
                                        el.child(
                                            self.button_with_icon_id(
                                                "journal-ask-ai-reply",
                                                if self.mood_rx.is_some() {
                                                    self.tr("正在回应…", "Listening…")
                                                } else {
                                                    self.tr("重试保存回答", "Retry Save")
                                                },
                                                IconName::WandSparkles,
                                                Action::SubmitMood,
                                                cx,
                                            )
                                            .disabled(self.mood_rx.is_some()),
                                        )
                                    })
                                    .when(self.mood_rx.is_some(), |el| {
                                        el.child(self.button_with_id(
                                            "journal-cancel-ai-reply",
                                            self.tr("停止等待", "Stop"),
                                            Action::CancelMood,
                                            cx,
                                        ))
                                    })
                                    .child(
                                        self.journal_inline_button(
                                            "journal-save-note",
                                            "journal-save-note",
                                            self.tr("保存随笔", "Save Note"),
                                            Some(IconName::PenLine),
                                            |this, _, window, cx| {
                                                if this.store.state.journal_locked {
                                                    this.set_error(this.tr(
                                                        "手账已上锁，请先解锁后再保存。",
                                                        "Journal is locked. Unlock before saving.",
                                                    ));
                                                    cx.notify();
                                                    return;
                                                }
                                                let text = this
                                                    .mood_input
                                                    .read(cx)
                                                    .value()
                                                    .trim()
                                                    .to_owned();
                                                if text.is_empty() {
                                                    return;
                                                }
                                                if text.chars().count() > 1000 {
                                                    this.set_error(this.tr(
                                                        "随笔请控制在 1000 字以内",
                                                        "Journal note must be 1000 characters or less",
                                                    ));
                                                    cx.notify();
                                                    return;
                                                }
                                                let optional_mood = (!this.mood.trim().is_empty())
                                                    .then(|| this.mood.clone());
                                                let pure_echo = EchoResult {
                                                    quotes: vec![],
                                                    reply: String::new(),
                                                    demo: false,
                                                };
                                                match this.store.record(
                                                    "mood",
                                                    text,
                                                    optional_mood,
                                                    pure_echo,
                                                    None,
                                                ) {
                                                    Ok(()) => {
                                                        this.mood_input.update(cx, |s, cx| {
                                                            s.set_value("", window, cx)
                                                        });
                                                        this.mood.clear();
                                                        this.spoilers
                                                            .remove("__journal_mood_chosen");
                                                        this.spoilers
                                                            .remove("__journal_mood_picker_open");
                                                        // 保存成条目后清空磁盘草稿。
                                                        this.settle_journal_draft("");
                                                        this.error = None;
                                                    }
                                                    Err(err) => {
                                                        this.set_error(err.to_string());
                                                    }
                                                }
                                                cx.notify();
                                            },
                                            cx,
                                        )
                                        .primary()
                                        .disabled(!is_editing || self.mood_rx.is_some()),
                                    ),
                            ),
                    ),
            );

        // Render real AI mood reply only when explicitly generated (never demo template)
        if let Some((input, echo)) = self.mood_reply.as_ref()
            && !echo.demo
            && !echo.reply.trim().is_empty()
        {
            writer_pane = writer_pane.child(
                v_flex()
                    .id("journal-mood-reply")
                    .debug_selector(|| "journal-mood-reply".into())
                    .w_full()
                    .p_5()
                    .gap_3()
                    .rounded_lg()
                    .bg(rgb(hex(&t.paper)))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.accent)))
                            .child(self.tr("AI 回应", "AI Reflection")),
                    )
                    .child(self.echo_card(echo, input, false, cx)),
            );
        }

        // Right Pane: Pure Memory Timeline (unified notes, quotes/echoes, completion slips)
        let query = self.journal_search.read(cx).value().trim().to_lowercase();
        let filtered: Vec<&JournalEntry> = self
            .store
            .state
            .journal
            .iter()
            .filter(|entry| {
                if self.is_journal_entry_pending_delete(&entry.id) {
                    return false;
                }
                let kind_ok = match self.journal_filter {
                    JournalFilter::All => true,
                    JournalFilter::Favorite => entry.favorite,
                    JournalFilter::Mood => entry.kind == "mood",
                    JournalFilter::Selection => entry.kind == "selection",
                    JournalFilter::Ticket => entry.kind == "ticket",
                };
                if !kind_ok {
                    return false;
                }
                if query.is_empty() {
                    return true;
                }
                let input_match = if entry.kind == "ticket" {
                    let (title, author) = clean_ticket_display_title(entry, en);
                    title.to_lowercase().contains(&query)
                        || author.is_some_and(|a| a.to_lowercase().contains(&query))
                        || entry
                            .echo
                            .quotes
                            .first()
                            .is_some_and(|q| q.text.to_lowercase().contains(&query))
                } else {
                    entry.input.to_lowercase().contains(&query)
                };
                let reply_match =
                    real_entry_reply(entry).is_some_and(|r| r.to_lowercase().contains(&query));
                let mood_match = entry
                    .mood
                    .as_deref()
                    .is_some_and(|m| m.to_lowercase().contains(&query));
                input_match || reply_match || mood_match
            })
            .collect();

        let filter_bar = self.render_segmented_control(
            "journal-filter",
            vec![
                SegmentedOption {
                    label: self.tr("全部", "All"),
                    selector: "journal-filter-all",
                    value: JournalFilter::All,
                },
                SegmentedOption {
                    label: self.tr("句子", "Quotes"),
                    selector: "journal-filter-echo",
                    value: JournalFilter::Selection,
                },
                SegmentedOption {
                    label: self.tr("随笔", "Notes"),
                    selector: "journal-filter-mood",
                    value: JournalFilter::Mood,
                },
                SegmentedOption {
                    label: self.tr("完读", "Finished"),
                    selector: "journal-filter-ticket",
                    value: JournalFilter::Ticket,
                },
            ],
            &self.journal_filter,
            Action::JournalFilter,
            cx,
        );

        let fav_active = self.journal_filter == JournalFilter::Favorite;
        let show_timeline_toolbar = self.journal_search_open
            || self.journal_filter != JournalFilter::All
            || !query.is_empty();
        let timeline_toolbar = h_flex()
            .id("journal-search-filter-bar")
            .debug_selector(|| "journal-search-filter-bar".into())
            .w_full()
            .justify_between()
            .items_center()
            .flex_wrap()
            .gap_2p5()
            .child(
                h_flex()
                    .gap_1p5()
                    .items_center()
                    .flex_wrap()
                    .child(filter_bar)
                    .child(
                        self.journal_inline_button(
                            "journal-filter-fav",
                            "journal-filter-fav",
                            self.tr("收藏", "Starred"),
                            Some(IconName::Heart),
                            |this, _, window, cx| {
                                let next = if this.journal_filter == JournalFilter::Favorite {
                                    JournalFilter::All
                                } else {
                                    JournalFilter::Favorite
                                };
                                this.act(Action::JournalFilter(next), window, cx);
                            },
                            cx,
                        )
                        .toggled(fav_active),
                    ),
            )
            .child(
                h_flex()
                    .gap_1p5()
                    .items_center()
                    .child(
                        div()
                            .w(px(200.))
                            .min_w(px(160.))
                            .child(Input::new(&self.journal_search).w_full()),
                    )
                    .child(self.journal_inline_button(
                        "journal-search-filter-close",
                        "journal-search-filter-close",
                        self.tr("收起", "Close"),
                        Some(IconName::X),
                        |this, _, window, cx| {
                            this.journal_search_open = false;
                            this.journal_filter = JournalFilter::All;
                            this.journal_search
                                .update(cx, |s, cx| s.set_value("", window, cx));
                            window.focus(&this.focus, cx);
                            cx.notify();
                        },
                        cx,
                    )),
            );

        let mut timeline_pane = v_flex()
            .id("journal-timeline-pane")
            .debug_selector(|| "journal-timeline-pane".into())
            .flex_1()
            .min_w(px(460.))
            .gap_3p5()
            .when(show_timeline_toolbar, |pane| pane.child(timeline_toolbar));

        // Return banner when arrived via Echo "View in Journal" jump (restores filter, scroll, and reader anchor)
        if let Some(jump_ret) = self.journal_jump_return.as_ref() {
            let banner_msg = if jump_ret.lifted_filter {
                self.tr(
                    "已临时解除冲突筛选以定位原条目，返回后将自动恢复原筛选与书页位置。",
                    "Temporarily lifted conflicting filter to show this entry. Returning restores your filter and reading spot.",
                )
            } else {
                self.tr(
                    "已定位到原手账条目，可随时返回阅读位置。",
                    "Located the original journal entry. Return to your reading spot anytime.",
                )
            };
            timeline_pane = timeline_pane.child(
                h_flex()
                    .id("journal-return-banner")
                    .debug_selector(|| "journal-return-banner".into())
                    .w_full()
                    .px_4()
                    .py_2p5()
                    .justify_between()
                    .items_center()
                    .gap_3()
                    .rounded_lg()
                    .bg(rgb(hex(&t.accent)).opacity(if is_dark { 0.16 } else { 0.10 }))
                    .border_1()
                    .border_color(rgb(hex(&t.accent)).opacity(0.45))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(banner_msg),
                    )
                    .child(
                        self.button_with_icon_id(
                            "journal-return-btn",
                            self.tr("返回并恢复", "Return & Restore"),
                            IconName::ChevronLeft,
                            Action::ReturnFromJournalEntry,
                            cx,
                        )
                        .primary()
                        .debug_selector(|| "journal-return-btn".into()),
                    ),
            );
        }

        // In-place per-item 5-second deferred-delete Undo banners (each entry has an independent deadline)
        if !self.store.state.journal_locked && !self.pending_journal_deletes.is_empty() {
            let now = self.app_now();
            let mut undo_stack = v_flex()
                .id("journal-undo-bar")
                .debug_selector(|| "journal-undo-bar".into())
                .w_full()
                .gap_2();
            for (idx, item) in self.pending_journal_deletes.iter().enumerate() {
                let count = item.entry_ids.len();
                let token = item.token.clone();
                let token_for_undo = token.clone();
                let token_for_retry = token.clone();
                let token_sel = token.clone();
                let is_failed = item.commit_error.is_some();
                let undo_msg = if is_failed {
                    if en {
                        if !item.is_clear_batch && count == 1 {
                            "Could not save deletion · Retry or undo to keep this entry".into()
                        } else {
                            format!("Could not save deletion of {count} entries · Retry or undo")
                        }
                    } else if !item.is_clear_batch && count == 1 {
                        "删除未能保存 · 可重试或撤销以保留这篇手账".into()
                    } else {
                        format!("清空 {count} 篇手账未能保存 · 可重试或撤销")
                    }
                } else {
                    let secs_left = pending_delete_visible_secs(item.deadline, now).unwrap_or(1);
                    if en {
                        if !item.is_clear_batch && count == 1 {
                            format!("Entry deleted · Undo available for {secs_left}s")
                        } else {
                            format!("{count} entries cleared · Undo available for {secs_left}s")
                        }
                    } else if !item.is_clear_batch && count == 1 {
                        format!("已删除这篇手账 · {secs_left} 秒内可撤销")
                    } else {
                        format!("已清空 {count} 篇手账 · {secs_left} 秒内可撤销")
                    }
                };
                let primary_undo_selector = if idx == 0 {
                    "journal-undo-delete".to_owned()
                } else {
                    format!("journal-undo-delete-{token}")
                };
                let mut actions_box = h_flex().gap_2().items_center();
                if is_failed {
                    let retry_sel = format!("journal-retry-delete-{token}");
                    actions_box = actions_box.child(
                        self.journal_inline_button(
                            format!("journal-retry-delete-{token}"),
                            retry_sel,
                            self.tr("重试删除", "Retry Delete"),
                            Some(IconName::Trash),
                            move |this, _, _, cx| {
                                // 成功不发 Toast（AGENTS §1.4）：重试成功后撤销条消失、条目已不在时间线里，就地可见。
                                if let Err(err) = this.retry_failed_journal_delete(&token_for_retry)
                                {
                                    this.set_error(err.to_string());
                                }
                                cx.notify();
                            },
                            cx,
                        )
                        .danger(),
                    );
                }
                let undo_btn_wrap_sel = format!("journal-undo-btn-{token}");
                actions_box = actions_box.child(
                    div()
                        .debug_selector(move || undo_btn_wrap_sel.clone())
                        .child(
                            self.journal_inline_button(
                                format!("journal-undo-delete-{token}"),
                                primary_undo_selector,
                                self.tr("撤销", "Undo"),
                                Some(IconName::RefreshCw),
                                move |this, _, _, cx| {
                                    // 成功不发 Toast（AGENTS §1.4）：撤销成功后条目原位回到时间线。
                                    if let Err(err) =
                                        this.undo_pending_journal_delete(&token_for_undo)
                                    {
                                        this.set_error(err.to_string());
                                    }
                                    cx.notify();
                                },
                                cx,
                            )
                            .primary(),
                        ),
                );
                undo_stack = undo_stack.child(
                    h_flex()
                        .id(SharedString::from(format!("journal-undo-item-{token}")))
                        .debug_selector(move || format!("journal-undo-item-{token_sel}"))
                        .w_full()
                        .px_4()
                        .py_2p5()
                        .justify_between()
                        .items_center()
                        .gap_3()
                        .rounded_lg()
                        .bg(rgb(hex(&t.paper)))
                        .border_1()
                        .border_color(rgb(hex(&t.accent)).opacity(0.45))
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.text)))
                                .child(undo_msg),
                        )
                        .child(actions_box),
                );
            }
            timeline_pane = timeline_pane.child(undo_stack);
        }

        if !self.has_visible_journal_entries() {
            timeline_pane = timeline_pane.child(
                v_flex()
                    .id("journal-empty-state")
                    .debug_selector(|| "journal-empty-state".into())
                    .w_full()
                    .flex_1()
                    .justify_center()
                    .py_12()
                    .px_6()
                    .items_center()
                    .gap_3()
                    .rounded_lg()
                    .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.86 } else { 0.92 }))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        Icon::new(IconName::NotebookPen)
                            .size(px(22.))
                            .text_color(rgb(hex(&t.muted))),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_family(self.display_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(self.tr("这里还很安静。", "Still quiet here.")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "在这里写下随笔，或在书页中存下句子与完读纸签，都会沉淀在这里。",
                                "Notes you write, book passages, and closing slips will gather quietly here.",
                            )),
                    ),
            );
        } else if filtered.is_empty() {
            timeline_pane = timeline_pane.child(
                v_flex()
                    .id("journal-filter-empty")
                    .debug_selector(|| "journal-filter-empty".into())
                    .w_full()
                    .py_10()
                    .px_5()
                    .items_center()
                    .gap_3()
                    .rounded_lg()
                    .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.86 } else { 0.92 }))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_family(self.display_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(
                                self.tr("没有符合当前筛选的记录", "No entries match this filter"),
                            ),
                    )
                    .child(self.journal_inline_button(
                        "journal-filter-reset",
                        "journal-filter-reset",
                        self.tr("重置筛选", "Reset Filter"),
                        Some(IconName::RefreshCw),
                        |this, _, window, cx| {
                            this.journal_filter = JournalFilter::All;
                            this.journal_search
                                .update(cx, |s, cx| s.set_value("", window, cx));
                            cx.notify();
                        },
                        cx,
                    )),
            );
        } else {
            for (entry_idx, entry) in filtered.into_iter().enumerate() {
                let expanded_key = format!("__journal_entry_expanded:{}", entry.id);
                let is_expanded = self.spoilers.contains(&expanded_key);
                let localized_mood = entry
                    .mood
                    .as_deref()
                    .filter(|m| !m.trim().is_empty())
                    .map(|m| i18n::mood_name(self.locale(), m));
                let real_reply = real_entry_reply(entry);

                let (quote_text, quote_attribution, body_el) = if entry.kind == "ticket" {
                    let (book_title, book_author) = clean_ticket_display_title(entry, en);
                    let chosen_line = entry
                        .echo
                        .quotes
                        .first()
                        .map(|q| q.text.trim().to_owned())
                        .filter(|s| !s.is_empty());
                    let mut ticket_body = v_flex().gap_2p5().child(
                        h_flex()
                            .gap_2()
                            .items_baseline()
                            .flex_wrap()
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.editorial_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(book_title.clone()),
                            )
                            .when_some(book_author.clone(), |el, author| {
                                el.child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(author),
                                )
                            }),
                    );
                    if let Some(line) = &chosen_line {
                        ticket_body = ticket_body.child(
                            div()
                                .pl_3()
                                .border_l_2()
                                .border_color(rgb(hex(&t.accent)))
                                .text_size(px(TEXT_BODY))
                                .font_family(self.editorial_font())
                                .line_height(relative(1.65))
                                .text_color(rgb(hex(&t.text)))
                                .child(if en {
                                    format!("“{line}”")
                                } else {
                                    format!("「{line}」")
                                }),
                        );
                    }
                    if let Some(letter) = real_reply {
                        ticket_body = ticket_body.child(
                            div()
                                .text_size(px(TEXT_BODY))
                                .font_family(self.ui_font())
                                .line_height(relative(1.7))
                                .text_color(rgb(hex(&t.text)).opacity(0.90))
                                .child(letter.to_owned()),
                        );
                    }
                    let card_text = chosen_line.unwrap_or_else(|| book_title.clone());
                    let attr = match book_author {
                        Some(a) => format!("{book_title} · {a}"),
                        None => book_title,
                    };
                    (card_text, attr, ticket_body.into_any_element())
                } else if entry.kind == "selection" {
                    let book_name = entry.location.as_ref().and_then(|loc| {
                        self.store
                            .state
                            .books
                            .iter()
                            .find(|b| b.id == loc.book_id)
                            .map(|b| b.title.clone())
                    });
                    let mut sel_body = v_flex().gap_2p5().child(
                        div()
                            .pl_3()
                            .border_l_2()
                            .border_color(rgb(hex(&t.accent)))
                            .text_size(px(TEXT_BODY))
                            .font_family(self.editorial_font())
                            .line_height(relative(1.68))
                            .text_color(rgb(hex(&t.text)))
                            .child(entry.input.clone()),
                    );
                    if let Some(reply) = real_reply {
                        sel_body = sel_body.child(
                            div()
                                .pt_1()
                                .text_size(px(TEXT_BODY))
                                .font_family(self.ui_font())
                                .line_height(relative(1.68))
                                .text_color(rgb(hex(&t.muted)))
                                .child(reply.to_owned()),
                        );
                    }
                    let attr = match book_name {
                        Some(title) if !en => {
                            format!("《{title}》 · {}", display_time(&entry.created_at))
                        }
                        Some(title) => format!("{title} · {}", display_time(&entry.created_at)),
                        None => format!(
                            "{} · {}",
                            self.tr("句子", "Excerpt"),
                            display_time(&entry.created_at)
                        ),
                    };
                    (entry.input.clone(), attr, sel_body.into_any_element())
                } else {
                    let note_text = if entry.input.trim().is_empty() {
                        localized_mood
                            .map(|m| m.to_owned())
                            .unwrap_or_else(|| self.tr("随笔", "Note").to_owned())
                    } else {
                        entry.input.clone()
                    };
                    let mut mood_body = v_flex().gap_2p5().child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_family(self.editorial_font())
                            .line_height(relative(1.72))
                            .text_color(rgb(hex(&t.text)))
                            .child(note_text.clone()),
                    );
                    if let Some(reply) = real_reply {
                        mood_body = mood_body.child(
                            div()
                                .pl_3()
                                .border_l_2()
                                .border_color(self.border_subtle())
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .line_height(relative(1.65))
                                .text_color(rgb(hex(&t.muted)))
                                .child(reply.to_owned()),
                        );
                    }
                    let attr = format!(
                        "{} · {}",
                        localized_mood.unwrap_or_else(|| self.tr("随笔", "Note")),
                        display_time(&entry.created_at)
                    );
                    (note_text, attr, mood_body.into_any_element())
                };

                let kind_label = if entry.kind == "ticket" {
                    self.tr("完读纸签", "Closing Slip").to_owned()
                } else if entry.kind == "selection" {
                    entry
                        .location
                        .as_ref()
                        .and_then(|loc| {
                            self.store
                                .state
                                .books
                                .iter()
                                .find(|b| b.id == loc.book_id)
                                .map(|b| {
                                    if en {
                                        b.title.clone()
                                    } else {
                                        format!("《{}》", b.title)
                                    }
                                })
                        })
                        .unwrap_or_else(|| self.tr("句子", "Quote").to_owned())
                } else if let Some(mood) = localized_mood {
                    format!("{} · {mood}", self.tr("随笔", "Note"))
                } else {
                    self.tr("随笔", "Note").to_owned()
                };

                // QuoteCardDraft NEVER includes demo templates and inherits active reading space by default
                let card_draft = QuoteCardDraft::from_active_theme(
                    t,
                    quote_text,
                    quote_attribution,
                    real_reply.map(str::to_owned),
                    en,
                );

                let entry_id_for_toggle = entry.id.clone();
                let meta_row = h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap_2()
                    .pt_2()
                    .border_t_1()
                    .border_color(self.border_subtle())
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .flex_wrap()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(display_time(&entry.created_at)),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(if entry.kind == "mood" && entry.mood.is_some() {
                                        rgb(mood_badge_text_color(entry.mood.as_deref(), is_dark))
                                    } else {
                                        rgb(hex(&t.accent))
                                    })
                                    .child(kind_label),
                            )
                            .when(entry.favorite, |el| {
                                el.child(
                                    Icon::new(IconName::Heart)
                                        .size(px(12.))
                                        .text_color(rgb(hex(&t.accent))),
                                )
                            }),
                    )
                    .child(self.journal_inline_button(
                        format!("journal-entry-toggle-{}", entry.id),
                        format!("journal-entry-toggle-{entry_idx}"),
                        if is_expanded {
                            self.tr("收起", "Less")
                        } else {
                            self.tr("操作", "Actions")
                        },
                        Some(if is_expanded {
                            IconName::X
                        } else {
                            IconName::Ellipsis
                        }),
                        move |this, _, _, cx| {
                            let key = format!("__journal_entry_expanded:{entry_id_for_toggle}");
                            if !this.spoilers.remove(&key) {
                                this.spoilers.insert(key);
                            }
                            cx.notify();
                        },
                        cx,
                    ));

                let is_focused_jump =
                    self.focused_journal_entry_id.as_deref() == Some(entry.id.as_str());
                let mut entry_card = v_flex()
                    .id(SharedString::from(format!("journal-entry-{}", entry.id)))
                    .debug_selector({
                        let eid = entry.id.clone();
                        let focused = is_focused_jump;
                        move || {
                            if focused {
                                "journal-entry-focused".to_owned()
                            } else {
                                format!("journal-entry-{eid}")
                            }
                        }
                    })
                    .w_full()
                    .p_5()
                    .gap_3()
                    .rounded_lg()
                    .bg(rgb(hex(&t.paper)))
                    .when(is_focused_jump, |card| {
                        card.border_2().border_color(rgb(hex(&t.accent)))
                    })
                    .when(!is_focused_jump, |card| {
                        card.border_1().border_color(self.border_subtle())
                    })
                    .child(body_el);

                if is_expanded {
                    let mut actions_row = h_flex().gap_1p5().flex_wrap().items_center().pt_1();
                    actions_row = actions_row.child(self.button_with_icon_id(
                        format!("journal-entry-fav-{}", entry.id),
                        if entry.favorite {
                            self.tr("已收藏", "Starred")
                        } else {
                            self.tr("收藏", "Star")
                        },
                        IconName::Heart,
                        Action::Favorite(entry.id.clone()),
                        cx,
                    ));
                    if entry.kind == "mood" && !entry.input.trim().is_empty() {
                        let this_pending = self
                            .journal_entry_ai_pending
                            .as_ref()
                            .is_some_and(|p| p.entry_id == entry.id);
                        let this_has_error = self
                            .journal_entry_ai_error
                            .as_ref()
                            .is_some_and(|(eid, _)| eid == &entry.id);
                        if this_pending {
                            actions_row = actions_row
                                .child(
                                    self.button_with_icon_id(
                                        format!("journal-entry-ask-ai-{}", entry.id),
                                        self.tr("正在回应…", "Listening…"),
                                        IconName::WandSparkles,
                                        Action::OpenJournalEntryAiPreview(entry.id.clone()),
                                        cx,
                                    )
                                    .disabled(true),
                                )
                                .child(
                                    self.button_with_id(
                                        format!("journal-entry-cancel-ai-{}", entry.id),
                                        self.tr("停止等待", "Stop"),
                                        Action::CancelJournalEntryAiReply,
                                        cx,
                                    )
                                    .debug_selector(|| "journal-entry-cancel-ai".into()),
                                );
                        } else {
                            actions_row = actions_row.child(
                                self.button_with_icon_id(
                                    format!("journal-entry-ask-ai-{}", entry.id),
                                    if this_has_error {
                                        self.tr("重试心情回复", "Retry AI Reply")
                                    } else {
                                        self.tr("请求心情回复", "Ask AI Reply")
                                    },
                                    IconName::WandSparkles,
                                    Action::OpenJournalEntryAiPreview(entry.id.clone()),
                                    cx,
                                )
                                .disabled(self.journal_entry_ai_pending.is_some())
                                .debug_selector(move || {
                                    format!("journal-entry-ask-ai-{entry_idx}")
                                }),
                            );
                        }
                    }
                    if let Some(loc) = &entry.location
                        && glow_core::model::valid_cfi(&loc.cfi)
                        && self.store.state.books.iter().any(|b| b.id == loc.book_id)
                    {
                        let loc = loc.clone();
                        let ret_id = format!("return-{}", entry.id);
                        #[cfg(all(test, feature = "ui-test"))]
                        self.record_rendered_button_id(&ret_id);
                        actions_row = actions_row.child(
                            Button::new(SharedString::from(ret_id))
                                .ghost()
                                .icon(IconName::BookOpen)
                                .font_family(self.ui_font())
                                .text_size(px(TEXT_SM))
                                .text_color(rgb(hex(&t.accent)))
                                .label(self.tr("回到书中", "Return to Book"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    if this.store.state.journal_locked {
                                        this.set_error(this.tr(
                                            "手账私密锁已开启，请先解锁手账后再跳转。",
                                            "Journal Privacy Lock is active. Unlock your journal first.",
                                        ));
                                        cx.notify();
                                        return;
                                    }
                                    if let Some(book) = this
                                        .store
                                        .state
                                        .books
                                        .iter_mut()
                                        .find(|b| b.id == loc.book_id)
                                    {
                                        book.location = Some(loc.clone());
                                    }
                                    this.act(Action::Open(loc.book_id.clone()), window, cx);
                                })),
                        );
                    }
                    if entry.kind == "ticket" {
                        actions_row = actions_row.child(self.button_with_icon_id(
                            format!("journal-entry-ticket-{}", entry.id),
                            self.tr("保存票根 PNG", "Save Ticket PNG"),
                            IconName::ImageDown,
                            Action::SaveJournalTicketPng(entry.id.clone()),
                            cx,
                        ));
                    }
                    actions_row = actions_row
                        .child(self.button_with_icon_id(
                            format!("journal-entry-quote-{}", entry.id),
                            self.tr("生成书摘卡", "Quote Card"),
                            IconName::ImageDown,
                            Action::OpenQuoteCard(Box::new(card_draft)),
                            cx,
                        ))
                        .child(self.button_with_icon_id(
                            format!("journal-entry-del-{}", entry.id),
                            self.tr("删除", "Delete"),
                            IconName::Trash,
                            Action::DeleteEntry(entry.id.clone()),
                            cx,
                        ));
                    entry_card = entry_card.child(meta_row).child(actions_row);
                    if let Some(preview) = self
                        .journal_entry_ai_preview
                        .as_ref()
                        .filter(|p| p.entry_id == entry.id)
                    {
                        let mood_display = if preview.entry_mood.trim().is_empty() {
                            self.tr("未选心情（空）", "No mood selected (empty)")
                                .to_owned()
                        } else {
                            i18n::mood_name(self.locale(), &preview.entry_mood).to_owned()
                        };
                        let preview_snippet: String =
                            preview.entry_input.chars().take(120).collect();
                        entry_card = entry_card.child(
                            v_flex()
                                .id(SharedString::from(format!(
                                    "journal-entry-ai-preview-{}",
                                    entry.id
                                )))
                                .debug_selector(|| "journal-entry-ai-scope-preview".into())
                                .p_3()
                                .gap_2()
                                .rounded_lg()
                                .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.56 } else { 0.62 }))
                                .border_1()
                                .border_color(rgb(hex(&t.accent)).opacity(0.45))
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_weight(FontWeight::MEDIUM)
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.accent)))
                                        .child(self.tr(
                                            "确认仅发送此条手账（不夹带其他记录、书籍或草稿）",
                                            "Confirm sending only this entry (no other notes, books, or drafts)",
                                        )),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(if en {
                                            format!("Mood: {mood_display} · Text: “{preview_snippet}”")
                                        } else {
                                            format!("心情：{mood_display} · 正文：「{preview_snippet}」")
                                        }),
                                )
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .items_center()
                                        .child(
                                            self.button_with_icon_id(
                                                format!("journal-entry-confirm-ai-{}", entry.id),
                                                self.tr("确认发送此条", "Confirm & Send"),
                                                IconName::WandSparkles,
                                                Action::ConfirmJournalEntryAiReply(
                                                    entry.id.clone(),
                                                ),
                                                cx,
                                            )
                                            .primary()
                                            .debug_selector(|| "journal-entry-confirm-ai".into()),
                                        )
                                        .child(
                                            self.button_with_id(
                                                format!("journal-entry-cancel-preview-{}", entry.id),
                                                self.tr("取消", "Cancel"),
                                                Action::CloseJournalEntryAiPreview,
                                                cx,
                                            )
                                            .debug_selector(|| "journal-entry-cancel-preview".into()),
                                        ),
                                ),
                        );
                    }
                    if let Some((_, err_msg)) = self
                        .journal_entry_ai_error
                        .as_ref()
                        .filter(|(eid, _)| eid == &entry.id)
                    {
                        entry_card = entry_card.child(
                            h_flex()
                                .id(SharedString::from(format!(
                                    "journal-entry-ai-err-{}",
                                    entry.id
                                )))
                                .debug_selector(|| "journal-entry-ai-error".into())
                                .p_2p5()
                                .gap_2()
                                .justify_between()
                                .items_center()
                                .rounded_lg()
                                .bg(rgb(self.danger_hex()).opacity(0.10))
                                .border_1()
                                .border_color(rgb(self.danger_hex()).opacity(0.42))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.text)))
                                        .child(err_msg.clone()),
                                )
                                .child(
                                    self.button_with_icon_id(
                                        format!("journal-entry-retry-ai-{}", entry.id),
                                        self.tr("重试", "Retry"),
                                        IconName::RefreshCw,
                                        Action::OpenJournalEntryAiPreview(entry.id.clone()),
                                        cx,
                                    )
                                    .debug_selector(|| "journal-entry-retry-ai".into()),
                                ),
                        );
                    }
                } else {
                    entry_card = entry_card.child(meta_row);
                }

                timeline_pane = timeline_pane.child(entry_card);
            }
        }

        // Responsive 4:6 two-column layout on wide screens, auto-stacks to single column on narrow screens
        let two_column_body = h_flex()
            .w_full()
            .flex_wrap()
            .gap_6()
            .items_stretch()
            .child(writer_pane)
            .child(timeline_pane);

        let mut content = v_flex()
            .w_full()
            .max_w(px(1160.))
            .mx_auto()
            .gap_5()
            .child(header);

        if let Some(breathing) = self.render_journal_breathing_drawer(cx) {
            content = content.child(breathing);
        } else if calendar_open {
            content = content.child(self.render_journal_calendar_drawer(cx));
        } else if postcard_open {
            content = content.child(self.render_journal_postcard_drawer(cx));
        }
        if more_open {
            content = content.child(self.render_journal_more_menu(cx));
        }
        content = content.child(two_column_body);

        v_flex()
            .id("journal-scroll")
            .track_scroll(&self.mood_scroll)
            .overflow_y_scroll()
            .size_full()
            .px_7()
            .py_6()
            .child(content)
            .into_any_element()
    }
}

#[cfg(test)]
mod mood_journal_breathing_and_prompt_tests {
    use super::*;
    use core::prelude::v1::test;

    /// R11 §S1 negative list: no treatment / blood-pressure / mood / sleep claims in any copy.
    const FORBIDDEN_ZH: [&str; 14] = [
        "治疗",
        "疗愈",
        "治愈",
        "降压",
        "血压",
        "焦虑",
        "抑郁",
        "压力",
        "改善",
        "缓解",
        "睡眠",
        "助眠",
        "情绪管理",
        "提高共情",
    ];
    const FORBIDDEN_EN: [&str; 13] = [
        "treat",
        "heal",
        "cure",
        "blood pressure",
        "anxiety",
        "depress",
        "stress",
        "therapy",
        "sleep",
        "insomnia",
        "calm you",
        "relax",
        "mood",
    ];

    fn assert_clean_bilingual(zh: &str, en: &str, what: &str) {
        assert!(!zh.trim().is_empty(), "{what}: empty zh copy");
        assert!(!en.trim().is_empty(), "{what}: empty en copy");
        for word in FORBIDDEN_ZH {
            assert!(
                !zh.contains(word),
                "{what}: zh copy contains `{word}`: {zh}"
            );
        }
        let en_lower = en.to_lowercase();
        for word in FORBIDDEN_EN {
            assert!(
                !en_lower.contains(word),
                "{what}: en copy contains `{word}`: {en}"
            );
        }
    }

    #[test]
    fn default_breath_pattern_is_six_breaths_per_minute() {
        let pattern = breath_pattern_from_flags(std::iter::empty());
        assert_eq!(pattern.id, BreathPatternId::SixBpm);
        assert_eq!(pattern.inhale_secs, 4.0);
        assert_eq!(pattern.hold_secs, 0.0, "default must not hold its breath");
        assert_eq!(pattern.exhale_secs, 6.0);
        assert_eq!(pattern.cycle_secs(), 10.0);
        assert!((60.0 / pattern.cycle_secs() - 6.0).abs() < f32::EPSILON);
    }

    #[test]
    fn four_seven_eight_stays_an_option_labelled_weaker_evidence() {
        let (zh, en) = breath_pattern_label(BreathPatternId::FourSevenEight);
        assert!(zh.contains("证据较弱"), "zh option label: {zh}");
        assert!(
            en.to_lowercase().contains("weaker evidence"),
            "en label: {en}"
        );
        let (note_zh, note_en) = breath_pattern_evidence(BreathPatternId::FourSevenEight);
        assert!(note_zh.contains("证据较弱"), "zh evidence note: {note_zh}");
        assert!(note_en.to_lowercase().contains("weaker evidence"));
        assert_eq!(
            BREATH_PATTERNS.len(),
            2,
            "4-7-8 is an option, not the default"
        );
    }

    #[test]
    fn breath_pattern_switches_through_spoiler_flags_and_falls_back_to_default() {
        let six = breath_pattern_flag(BreathPatternId::SixBpm);
        let four = breath_pattern_flag(BreathPatternId::FourSevenEight);
        assert_ne!(six, four);
        assert_eq!(
            breath_pattern_from_flags([four.as_str()]).id,
            BreathPatternId::FourSevenEight
        );
        assert_eq!(
            breath_pattern_from_flags([six.as_str(), four.as_str()]).id,
            BreathPatternId::SixBpm
        );
        assert_eq!(
            breath_pattern_from_flags(["__journal_mood_picker_open"]).id,
            BreathPatternId::SixBpm
        );
        assert!(breath_pattern_id_from_flag("__journal_breath_pattern:nope").is_none());
    }

    #[test]
    fn six_bpm_stage_progression_has_no_hold_and_wraps_every_ten_seconds() {
        let pattern = BREATH_PATTERN_SIX_BPM;
        assert_eq!(breath_tick(&pattern, 0.0).stage, BreathStage::Inhale);
        assert_eq!(breath_tick(&pattern, 3.9).stage, BreathStage::Inhale);
        assert_eq!(breath_tick(&pattern, 4.0).stage, BreathStage::Exhale);
        assert_eq!(breath_tick(&pattern, 9.9).stage, BreathStage::Exhale);
        assert_eq!(breath_tick(&pattern, 10.0).stage, BreathStage::Inhale);
        assert_eq!(breath_tick(&pattern, 59.0).stage, BreathStage::Exhale);
        for step in 0..600 {
            let elapsed = step as f32 * 0.1;
            assert_ne!(
                breath_tick(&pattern, elapsed).stage,
                BreathStage::Hold,
                "default cadence must never hold at {elapsed}s"
            );
        }
    }

    #[test]
    fn four_seven_eight_stage_progression_keeps_hold() {
        let pattern = BREATH_PATTERN_FOUR_SEVEN_EIGHT;
        assert_eq!(pattern.cycle_secs(), 19.0);
        assert_eq!(breath_tick(&pattern, 0.0).stage, BreathStage::Inhale);
        assert_eq!(breath_tick(&pattern, 4.0).stage, BreathStage::Hold);
        assert_eq!(breath_tick(&pattern, 10.9).stage, BreathStage::Hold);
        assert_eq!(breath_tick(&pattern, 11.0).stage, BreathStage::Exhale);
        assert_eq!(breath_tick(&pattern, 18.9).stage, BreathStage::Exhale);
        assert_eq!(breath_tick(&pattern, 19.0).stage, BreathStage::Inhale);
    }

    #[test]
    fn stage_countdown_never_shows_zero_and_session_countdown_reaches_zero() {
        for pattern in BREATH_PATTERNS {
            for step in 0..1200 {
                let tick = breath_tick(&pattern, step as f32 * 0.05);
                assert!(
                    tick.seconds_left >= 1,
                    "stage countdown must stay visible at {}s",
                    step as f32 * 0.05
                );
                assert!((0.0..=1.0).contains(&tick.progress));
            }
        }
        assert_eq!(breath_tick(&BREATH_PATTERN_SIX_BPM, 0.0).seconds_left, 4);
        assert_eq!(breath_tick(&BREATH_PATTERN_SIX_BPM, 3.99).seconds_left, 1);
        assert_eq!(breath_tick(&BREATH_PATTERN_SIX_BPM, 4.0).seconds_left, 6);

        assert_eq!(breath_session_secs_left(0.0), 60);
        assert_eq!(breath_session_secs_left(59.5), 1);
        assert_eq!(breath_session_secs_left(60.0), 0);
        assert_eq!(breath_session_secs_left(75.0), 0);
        assert!((breath_session_ratio(30.0) - 0.5).abs() < f32::EPSILON);
        assert_eq!(breath_session_ratio(90.0), 1.0);
    }

    #[test]
    fn orb_elapsed_mapping_stays_on_the_prism_curve() {
        for pattern in BREATH_PATTERNS {
            for step in 0..400 {
                let tick = breath_tick(&pattern, step as f32 * 0.05);
                let orb = breath_orb_elapsed(&tick);
                let expected = match tick.stage {
                    BreathStage::Inhale => (0.0..4.0).contains(&orb),
                    BreathStage::Hold => (4.0..11.0).contains(&orb),
                    BreathStage::Exhale => (11.0..19.0).contains(&orb),
                };
                assert!(expected, "orb position {orb} out of stage range");
            }
        }
    }

    #[test]
    fn breathing_copy_is_bilingual_and_free_of_therapeutic_claims() {
        for pattern in BREATH_PATTERNS {
            let (label_zh, label_en) = breath_pattern_label(pattern.id);
            assert_clean_bilingual(label_zh, label_en, "pattern label");
            let (evidence_zh, evidence_en) = breath_pattern_evidence(pattern.id);
            assert_clean_bilingual(evidence_zh, evidence_en, "pattern evidence");
            let (cadence_zh, cadence_en) = breath_pattern_cadence(&pattern);
            assert_clean_bilingual(&cadence_zh, &cadence_en, "pattern cadence");
            for stage in [BreathStage::Inhale, BreathStage::Hold, BreathStage::Exhale] {
                let (stage_zh, stage_en) = breath_stage_label(stage);
                assert_clean_bilingual(stage_zh, stage_en, "stage label");
                let (cue_zh, cue_en) = breath_stage_cue(&pattern, stage);
                assert_clean_bilingual(&cue_zh, &cue_en, "stage cue");
            }
        }
        let (intro_zh, intro_en) = breath_room_intro();
        assert_clean_bilingual(intro_zh, intro_en, "intro");
        assert!(
            intro_zh.contains("放慢"),
            "intro may only promise slowing down"
        );
        assert!(intro_en.to_lowercase().contains("slow"));
        let (ending_zh, ending_en) = breath_room_ending();
        assert_clean_bilingual(ending_zh, ending_en, "ending");
        let (safety_zh, safety_en) = breath_room_safety_note();
        assert_clean_bilingual(safety_zh, safety_en, "safety note");
        assert!(safety_zh.contains("头晕") && safety_en.to_lowercase().contains("dizzy"));
    }

    #[test]
    fn writer_notes_state_privacy_and_a_pace_suggestion_without_a_research_claim() {
        let (privacy_zh, privacy_en) = writer_privacy_note();
        assert_clean_bilingual(privacy_zh, privacy_en, "writer privacy note");
        assert!(
            privacy_zh.contains("不上传"),
            "must state nothing is uploaded"
        );
        assert!(privacy_en.to_lowercase().contains("never uploaded"));

        let (pace_zh, pace_en) = writer_pace_note();
        assert_clean_bilingual(pace_zh, pace_en, "writer pace note");
        assert!(pace_zh.contains("15 分钟"));
        assert!(pace_zh.contains("三次"));
        assert!(pace_en.contains("15 minutes"));
        assert!(pace_en.to_lowercase().contains("three times"));
        // 不带研究主张（DESIGN §9.4 禁用「研究表明」）。
        for banned in ["研究", "表明", "research", "Research", "study", "Study"] {
            assert!(
                !pace_zh.contains(banned) && !pace_en.contains(banned),
                "pace note must not claim research: {banned}"
            );
        }
    }

    /// 提示去重文件：与草稿同口径（数据目录纯文本），超出上限按先进先出截断。
    #[test]
    fn prompt_seen_file_round_trips_and_caps_at_the_limit() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(read_prompt_seen(root).is_empty());
        append_prompt_seen(root, "第一句  划线。");
        append_prompt_seen(root, "第一句 划线。");
        assert_eq!(read_prompt_seen(root), vec!["第一句 划线。".to_owned()]);
        for index in 0..JOURNAL_PROMPT_SEEN_LIMIT {
            append_prompt_seen(root, &format!("第 {index} 句。"));
        }
        let seen = read_prompt_seen(root);
        assert_eq!(seen.len(), JOURNAL_PROMPT_SEEN_LIMIT);
        assert!(!seen.iter().any(|line| line == "第一句 划线。"));
        assert_eq!(
            seen.last().unwrap(),
            &format!("第 {} 句。", JOURNAL_PROMPT_SEEN_LIMIT - 1)
        );
        clear_prompt_seen(root);
        assert!(read_prompt_seen(root).is_empty());
    }

    /// 同一个候选集：先取最近一条；把它记进 seen 之后取到下一条；全部提示过则从头再来。
    #[test]
    fn picking_a_prompt_line_skips_lines_already_seen() {
        use glow_core::journal_prompts::PromptLine;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let candidates = vec![
            PromptLine {
                entry_id: "h2".into(),
                excerpt: "今天划下的这一句。".into(),
                book_title: "书".into(),
                created_at: "2026-12-19T09:00:00Z".into(),
            },
            PromptLine {
                entry_id: "h1".into(),
                excerpt: "昨天划下的那一句。".into(),
                book_title: "书".into(),
                created_at: "2026-12-18T09:00:00Z".into(),
            },
        ];
        let first = pick_unseen_prompt_line(root, &candidates).unwrap();
        assert_eq!(first.entry_id, "h2");
        let second = pick_unseen_prompt_line(root, &candidates).unwrap();
        assert_eq!(second.entry_id, "h1", "第二次会话不得重复同一句");
        // 两条都提示过：清空 seen 文件后回到最近一条，提示不会永久消失。
        let again = pick_unseen_prompt_line(root, &candidates).unwrap();
        assert_eq!(again.entry_id, "h2");
        assert_eq!(
            read_prompt_seen(root),
            vec!["今天划下的这一句。".to_owned()]
        );
    }
}

#[cfg(all(test, feature = "ui-test"))]
mod reading_log_tests {
    use super::*;
    use core::prelude::v1::test;
    use glow_core::{SessionDraft, SessionEntry, SessionWindow};

    const ALL_METRICS: MetricVisibility = MetricVisibility {
        weekly_snapshot: true,
        word_count: true,
        reading_pace: true,
    };
    /// 默认口径：速度关闭（R01 #2）。
    const DEFAULT_METRICS: MetricVisibility = MetricVisibility {
        weekly_snapshot: true,
        word_count: true,
        reading_pace: false,
    };

    /// R11 §S1 / §S5：会话叙事只做回望，不得出现疗效宣称或任何绩效化、催促式文案。
    const FORBIDDEN_ZH: [&str; 20] = [
        "治疗",
        "疗愈",
        "治愈",
        "降压",
        "血压",
        "焦虑",
        "抑郁",
        "压力",
        "改善",
        "缓解",
        "睡眠",
        "助眠",
        "情绪管理",
        "提高共情",
        "连续",
        "打卡",
        "排行",
        "徽章",
        "目标",
        "坚持",
    ];
    const FORBIDDEN_EN: [&str; 20] = [
        "treat",
        "heal",
        "cure",
        "blood pressure",
        "anxiety",
        "depress",
        "stress",
        "therapy",
        "sleep",
        "insomnia",
        "calm you",
        "relax",
        "mood",
        "streak",
        "goal",
        "rank",
        "badge",
        "leaderboard",
        "keep it up",
        "don’t miss",
    ];

    fn assert_quiet_copy(zh: &str, en: &str, what: &str) {
        assert!(!zh.trim().is_empty(), "{what}: empty zh copy");
        assert!(!en.trim().is_empty(), "{what}: empty en copy");
        for word in FORBIDDEN_ZH {
            assert!(
                !zh.contains(word),
                "{what}: zh copy contains `{word}`: {zh}"
            );
        }
        let en_lower = en.to_lowercase();
        for word in FORBIDDEN_EN {
            assert!(
                !en_lower.contains(&word.to_lowercase()),
                "{what}: en copy contains `{word}`: {en}"
            );
        }
    }

    fn entry(id: &str, date: &str, minutes: u32, words: u32) -> SessionEntry {
        SessionEntry {
            id: id.to_owned(),
            book_id: None,
            date: date.to_owned(),
            recorded_at: format!("{date}T10:00:00Z"),
            minutes,
            words,
            wpm: glow_core::words_per_minute(u64::from(words), u64::from(minutes)),
            start_cfi: None,
            end_cfi: None,
            start_chapter: None,
            end_chapter: None,
            source: "local".to_owned(),
            session_kind: "read".to_owned(),
            theme_id: None,
        }
    }

    fn window(sessions: Vec<SessionEntry>) -> SessionWindow {
        let total_minutes = sessions.iter().map(|s| u64::from(s.minutes)).sum();
        let total_words = sessions.iter().map(|s| u64::from(s.words)).sum();
        SessionWindow {
            from: "2026-12-01".to_owned(),
            to: "2026-12-19".to_owned(),
            sessions,
            daily: Vec::new(),
            weekly: Vec::new(),
            total_minutes,
            total_words,
            average_wpm: glow_core::words_per_minute(total_words, total_minutes),
        }
    }

    fn row(minutes: u32, words: u32, start: Option<&str>, end: Option<&str>) -> ReadingLogRow {
        ReadingLogRow {
            id: "session".to_owned(),
            when: "2026.12.19 21:30".to_owned(),
            start_chapter: start.map(str::to_owned),
            end_chapter: end.map(str::to_owned),
            minutes,
            words,
            wpm: glow_core::words_per_minute(u64::from(words), u64::from(minutes)),
        }
    }

    #[test]
    fn rows_are_newest_first_and_capped_at_twenty() {
        let sessions = (0..25)
            .map(|index| {
                entry(
                    &format!("s{index:02}"),
                    "2026-12-19",
                    10 + index,
                    100 * (index + 1),
                )
            })
            .collect();
        let rows = reading_log_rows(&window(sessions));
        assert_eq!(rows.len(), READING_LOG_ROW_LIMIT);
        assert_eq!(rows[0].id, "s24", "newest session must come first");
        assert_eq!(rows[READING_LOG_ROW_LIMIT - 1].id, "s05");
        let minutes: Vec<u32> = rows.iter().map(|r| r.minutes).collect();
        let mut sorted = minutes.clone();
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        assert_eq!(
            minutes, sorted,
            "rows must be in reverse chronological order"
        );
    }

    #[test]
    fn legacy_rows_without_chapters_or_words_fall_back_gracefully() {
        // 旧数据：只有分钟数，没有章节、字数与速度。
        let legacy = row(25, 0, None, None);
        assert_eq!(reading_log_span(None, None, false), "章节未记录");
        assert_eq!(reading_log_span(None, None, true), "Chapters not recorded");
        let metrics = reading_log_metrics(&legacy, false, ALL_METRICS);
        assert_eq!(metrics, "25 分钟");
        assert!(!metrics.contains("字"), "unknown words must not be shown");
        assert_eq!(reading_log_metrics(&legacy, true, ALL_METRICS), "25 min");

        // 0 分钟 + 0 字（导入 / 同步的异常行）也只给中性占位，不估算。
        let degenerate = row(0, 0, None, None);
        assert_eq!(
            reading_log_metrics(&degenerate, false, ALL_METRICS),
            "未记录"
        );
        assert_eq!(
            reading_log_metrics(&degenerate, true, ALL_METRICS),
            "Not recorded"
        );
    }

    #[test]
    fn span_and_metrics_render_start_end_chapters_words_and_pace() {
        assert_eq!(
            reading_log_span(Some("第三章"), Some("第五章"), false),
            "第三章 → 第五章"
        );
        assert_eq!(
            reading_log_span(Some("第三章"), Some("第三章"), false),
            "第三章",
            "same chapter must not be repeated"
        );
        assert_eq!(reading_log_span(Some("  第三章  "), None, false), "第三章");
        assert_eq!(reading_log_span(None, Some("第五章"), false), "第五章");
        assert_eq!(reading_log_span(Some(""), Some("   "), false), "章节未记录");

        let rich = row(90, 12_345, Some("第三章"), Some("第五章"));
        assert_eq!(
            reading_log_metrics(&rich, false, ALL_METRICS),
            "1 小时 30 分钟 · 12,345 字 · 137 字/分钟"
        );
        assert_eq!(
            reading_log_metrics(&rich, true, ALL_METRICS),
            "1 h 30 min · 12,345 words · 137 wpm"
        );
        // 默认：速度关闭（R01 #2），行内不再出现速度。
        assert_eq!(
            reading_log_metrics(&rich, false, DEFAULT_METRICS),
            "1 小时 30 分钟 · 12,345 字"
        );
        // 字数也关闭：只剩时长。
        assert_eq!(
            reading_log_metrics(
                &rich,
                false,
                MetricVisibility {
                    weekly_snapshot: true,
                    word_count: false,
                    reading_pace: false,
                }
            ),
            "1 小时 30 分钟"
        );
        assert_eq!(reading_log_duration(0, false), None);
        assert_eq!(reading_log_duration(45, false).unwrap(), "45 分钟");
        assert_eq!(reading_log_duration(120, false).unwrap(), "2 小时");
        assert_eq!(reading_log_words(0, false), None);
        assert_eq!(reading_log_words(3_200, false).unwrap(), "3,200 字");
        assert_eq!(reading_log_pace(0, false), None);
        assert_eq!(reading_log_pace(128, false).unwrap(), "128 字/分钟");
    }

    #[test]
    fn summary_line_counts_sessions_minutes_and_words_without_pressure() {
        let summary = ReadingLogSummary {
            sessions: 3,
            minutes: 95,
            words: 12_345,
        };
        assert_eq!(
            reading_log_summary_line(&summary, false, ALL_METRICS),
            "3 次会话 · 1 小时 35 分钟 · 12,345 字"
        );
        assert_eq!(
            reading_log_summary_line(&summary, true, ALL_METRICS),
            "3 sessions · 1 h 35 min · 12,345 words"
        );
        // 字数关闭：汇总行不再出现字数。
        assert_eq!(
            reading_log_summary_line(
                &summary,
                false,
                MetricVisibility {
                    weekly_snapshot: true,
                    word_count: false,
                    reading_pace: false,
                }
            ),
            "3 次会话 · 1 小时 35 分钟"
        );
        let single = ReadingLogSummary {
            sessions: 1,
            minutes: 20,
            words: 0,
        };
        assert_eq!(
            reading_log_summary_line(&single, false, ALL_METRICS),
            "1 次会话 · 20 分钟",
            "legacy windows without words must not print `0 字`"
        );
        assert_eq!(
            reading_log_summary_line(&single, true, ALL_METRICS),
            "1 session · 20 min"
        );
        let (off_zh, off_en) = reading_log_off_note();
        assert_eq!(off_zh, "这一项已关闭");
        assert_eq!(off_en, "This one is off");
    }

    #[test]
    fn reading_log_copy_is_bilingual_and_free_of_streak_goal_or_treatment_claims() {
        assert_quiet_copy("最近的阅读", "Recent Reading", "section title");
        let (empty_zh, empty_en) = reading_log_empty_note();
        assert_quiet_copy(empty_zh, empty_en, "empty state");
        assert!(
            empty_zh.contains("慢慢来"),
            "empty state must invite without pressure: {empty_zh}"
        );
        for days in READING_LOG_SUMMARY_DAYS {
            let zh = reading_log_summary_label(days, false);
            let en = reading_log_summary_label(days, true);
            assert_quiet_copy(&zh, &en, "summary label");
            assert!(zh.contains(&days.to_string()) && en.contains(&days.to_string()));
        }
        assert_quiet_copy(
            &reading_log_span(None, None, false),
            &reading_log_span(None, None, true),
            "chapter fallback",
        );
        assert_quiet_copy("未记录", "Not recorded", "metrics fallback");
    }

    #[test]
    fn summaries_come_from_core_aggregation_without_desktop_recomputation() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        let today = today_ymd();
        let earlier = glow_core::format_ymd(
            glow_core::parse_ymd(&today)
                .unwrap()
                .checked_sub(time::Duration::days(20))
                .unwrap(),
        );
        store
            .record_session(SessionDraft {
                date: today.clone(),
                minutes: 30,
                words: 3_000,
                ..SessionDraft::default()
            })
            .unwrap();
        store
            .record_session(SessionDraft {
                date: today.clone(),
                minutes: 12,
                words: 600,
                ..SessionDraft::default()
            })
            .unwrap();
        store
            .record_session(SessionDraft {
                date: earlier,
                minutes: 45,
                words: 4_500,
                ..SessionDraft::default()
            })
            .unwrap();

        let week = store.recent_session_window(7, &today).unwrap();
        let month = store.recent_session_window(30, &today).unwrap();
        let week_summary = ReadingLogSummary::from_window(&week);
        let month_summary = ReadingLogSummary::from_window(&month);
        assert_eq!(
            week_summary,
            ReadingLogSummary {
                sessions: week.sessions.len(),
                minutes: week.total_minutes,
                words: week.total_words,
            }
        );
        assert_eq!(week_summary.sessions, 2);
        assert_eq!(week_summary.minutes, 42);
        assert_eq!(week_summary.words, 3_600);
        assert_eq!(month_summary.sessions, 3);
        assert_eq!(month_summary.minutes, 87);
        assert_eq!(month_summary.words, 8_100);

        let rows = reading_log_rows(&month);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].minutes, 12, "newest session first");
        assert_eq!(rows[1].minutes, 30);
        assert_eq!(rows[2].minutes, 45);
    }

    #[gpui::test]
    fn reading_log_renders_rows_and_summaries_when_unlocked(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        store.state.privacy_seen = true;
        let today = today_ymd();
        store
            .record_session(SessionDraft {
                date: today.clone(),
                minutes: 30,
                words: 3_000,
                start_chapter: Some("第三章".into()),
                end_chapter: Some("第五章".into()),
                ..SessionDraft::default()
            })
            .unwrap();
        store
            .record_session(SessionDraft {
                date: today.clone(),
                minutes: 12,
                words: 600,
                start_chapter: Some("第一章".into()),
                end_chapter: Some("第一章".into()),
                ..SessionDraft::default()
            })
            .unwrap();
        // Legacy-shaped row: minutes only, no chapters / words / pace.
        store
            .record_reading_session(None, 25, &today, None)
            .unwrap();

        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::Page(Page::Journal), window, cx);
            app.spoilers.insert("__journal_drawer_calendar".into());
            cx.notify();
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));

        assert!(cx.debug_bounds("monthly-glow-calendar").is_some());
        assert!(cx.debug_bounds("journal-reading-log").is_some());
        assert!(cx.debug_bounds("journal-reading-log-list").is_some());
        assert!(cx.debug_bounds("journal-reading-log-summary-0").is_some());
        assert!(cx.debug_bounds("journal-reading-log-summary-1").is_some());
        assert!(cx.debug_bounds("journal-session-row-0").is_some());
        assert!(cx.debug_bounds("journal-session-row-1").is_some());
        assert!(cx.debug_bounds("journal-session-row-2").is_some());
        assert!(cx.debug_bounds("journal-session-row-3").is_none());
        assert!(cx.debug_bounds("journal-reading-log-empty").is_none());

        app.read_with(cx, |app, _| {
            let view = app
                .reading_log_view()
                .expect("unlocked journal must expose the reading log");
            assert_eq!(view.rows.len(), 3);
            assert_eq!(view.rows[0].minutes, 25);
            assert_eq!(view.rows[0].start_chapter, None);
            assert_eq!(view.rows[1].start_chapter.as_deref(), Some("第一章"));
            assert_eq!(view.rows[2].end_chapter.as_deref(), Some("第五章"));
            assert_eq!(
                view.summaries[0],
                ReadingLogSummary {
                    sessions: 3,
                    minutes: 67,
                    words: 3_600,
                }
            );
            assert_eq!(view.summaries[1], view.summaries[0]);
        });
    }

    #[gpui::test]
    fn reading_log_shows_empty_state_without_numbers_when_there_are_no_sessions(
        cx: &mut TestAppContext,
    ) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        store.state.privacy_seen = true;
        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::Page(Page::Journal), window, cx);
            app.spoilers.insert("__journal_drawer_calendar".into());
            cx.notify();
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));

        assert!(cx.debug_bounds("journal-reading-log-empty").is_some());
        assert!(cx.debug_bounds("journal-reading-log-list").is_none());
        assert!(cx.debug_bounds("journal-reading-log-summary-0").is_none());
        assert!(cx.debug_bounds("journal-reading-log-summary-1").is_none());
    }

    #[gpui::test]
    fn reading_log_is_concealed_while_the_journal_lock_is_on(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        store.state.privacy_seen = true;
        let today = today_ymd();
        store
            .record_session(SessionDraft {
                date: today.clone(),
                minutes: 30,
                words: 3_000,
                start_chapter: Some("第三章".into()),
                end_chapter: Some("第五章".into()),
                ..SessionDraft::default()
            })
            .unwrap();

        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::Page(Page::Journal), window, cx);
            app.spoilers.insert("__journal_drawer_calendar".into());
            app.store.state.journal_locked = true;
            cx.notify();
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));

        // 锁态下不查询、不渲染：汇总与列表都不出现，连计数也不泄露。
        assert!(cx.debug_bounds("journal-locked-veil-bar").is_some());
        assert!(cx.debug_bounds("journal-reading-log").is_none());
        assert!(cx.debug_bounds("journal-reading-log-list").is_none());
        assert!(cx.debug_bounds("journal-reading-log-summary-0").is_none());
        assert!(cx.debug_bounds("journal-reading-log-summary-1").is_none());
        assert!(cx.debug_bounds("journal-session-row-0").is_none());
        assert!(cx.debug_bounds("monthly-glow-calendar").is_none());
        app.read_with(cx, |app, _| {
            assert!(
                app.reading_log_view().is_none(),
                "locked journal must not query or expose sessions"
            );
        });
    }
}

#[cfg(test)]
mod journal_draft_and_prompt_tests {
    use super::*;
    use core::prelude::v1::test;
    use glow_core::journal_prompts::{
        PROMPT_LINE_MAX_CHARS, PromptLine, clip_line, pick_prompt_line, prompt_line_text,
        recent_highlight_lines, usable_lines,
    };

    fn line(id: &str, excerpt: &str, created_at: &str) -> PromptLine {
        PromptLine {
            entry_id: id.to_owned(),
            excerpt: excerpt.to_owned(),
            book_title: "在林间，慢慢来".to_owned(),
            created_at: created_at.to_owned(),
        }
    }

    #[test]
    fn draft_round_trips_and_clears() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(
            read_journal_draft(root).is_none(),
            "没有草稿文件时不得凭空恢复"
        );

        write_journal_draft(root, "今天读到的一句。").unwrap();
        assert_eq!(
            read_journal_draft(root).as_deref(),
            Some("今天读到的一句。")
        );
        assert!(journal_draft_path(root).ends_with(JOURNAL_DRAFT_FILE_NAME));
        assert!(
            !root.join("state.json").exists(),
            "草稿不得进 state.json（也就不会进同步快照与备份）"
        );

        clear_journal_draft(root).unwrap();
        assert!(read_journal_draft(root).is_none());
        clear_journal_draft(root).unwrap();

        write_journal_draft(root, "   \n").unwrap();
        assert!(read_journal_draft(root).is_none(), "空白草稿等价于没有草稿");

        write_journal_draft(root, "还有下半句。").unwrap();
        write_journal_draft(root, "").unwrap();
        assert!(read_journal_draft(root).is_none(), "空文本写入即清除");
    }

    #[test]
    fn prompt_takes_the_most_recent_usable_line_once_and_dedupes() {
        let candidates = vec![
            line("a", "的", "2026-12-18T10:00:00Z"),
            line("b", "他把灯留在窗台上。", "2026-12-17T10:00:00Z"),
            line("c", "他把灯留在窗台上。", "2026-12-16T10:00:00Z"),
            line("d", "雪落在没有人的长椅上。", "2026-12-15T10:00:00Z"),
        ];

        let usable = usable_lines(&candidates, &[]);
        assert_eq!(usable.len(), 2, "重复与不成句的候选都要去掉：{usable:?}");
        assert_eq!(usable[0].entry_id, "b");
        assert_eq!(usable[1].entry_id, "d");

        let picked = pick_prompt_line(&candidates, &[]).expect("有划线就必须能取到一句");
        assert_eq!(picked.entry_id, "b", "一次一条，取时间上最近的一条");

        let seen = vec!["他把灯留在窗台上。".to_owned()];
        assert_eq!(
            pick_prompt_line(&candidates, &seen).unwrap().entry_id,
            "d",
            "已提示过的句子不再出现"
        );

        assert!(
            pick_prompt_line(&[], &[]).is_none(),
            "没有划线时不显示任何提示"
        );
        // 中文短句不得被字符数阈值误杀（R15 §A8）。
        assert_eq!(
            usable_lines(&[line("s", "灯还亮着。", "2026-12-18T10:00:00Z")], &[]).len(),
            1
        );
    }

    #[test]
    fn prompt_text_says_yesterday_only_when_it_was_yesterday() {
        let yesterday = line("b", "他把灯留在窗台上。", "2026-12-18T10:00:00Z");

        let zh = prompt_line_text(&yesterday, "2026-12-19", false);
        assert!(zh.starts_with("你昨天划的那一句："), "{zh}");
        assert!(zh.contains("「他把灯留在窗台上。」"), "{zh}");
        let en = prompt_line_text(&yesterday, "2026-12-19", true);
        assert!(
            en.starts_with("The line you highlighted yesterday: "),
            "{en}"
        );

        let today = prompt_line_text(&yesterday, "2026-12-18", false);
        assert!(today.starts_with("你今天划的那一句："), "{today}");

        let older = prompt_line_text(&yesterday, "2026-12-25", false);
        assert!(older.starts_with("你在 12 月 18 日划的那一句："), "{older}");

        let broken = line("z", "他把灯留在窗台上。", "not-a-date");
        assert!(
            prompt_line_text(&broken, "2026-12-19", false).starts_with("你划过的这一句："),
            "日期不可解析时不得编造「昨天」"
        );
    }

    #[test]
    fn prompt_clip_keeps_a_whole_sentence_and_never_fabricates() {
        assert_eq!(
            clip_line("  他   把灯  留在窗台上。 "),
            "他 把灯 留在窗台上。"
        );
        let long = format!("{}{}", "很长的一句话，".repeat(20), "结尾。");
        let clipped = clip_line(&long);
        assert!(
            clipped.chars().count() <= PROMPT_LINE_MAX_CHARS + 2,
            "{clipped}"
        );
        assert!(
            clipped.ends_with('。') || clipped.ends_with("……"),
            "{clipped}"
        );
    }

    #[test]
    fn prompt_lines_come_from_real_local_highlights_only() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("data");
        let mut store = Store::open(root.clone()).unwrap();
        store.install_sample().unwrap();
        let db_path = root.join("glow.db");
        assert!(
            recent_highlight_lines(&db_path, 8).unwrap().is_empty(),
            "没有划线时不显示任何提示"
        );

        let book_id = store.state.books[0].id.clone();
        store
            .add_highlight(
                &book_id,
                "他把灯留在窗台上。".into(),
                "epubcfi(/6/4!/4/2,/1:0,/1:8)".into(),
            )
            .unwrap();

        let lines = recent_highlight_lines(&db_path, 8).unwrap();
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].excerpt, "他把灯留在窗台上。");
        assert!(!lines[0].book_title.is_empty());

        let missing = dir.path().join("nope").join("glow.db");
        assert!(recent_highlight_lines(&missing, 8).unwrap().is_empty());
        assert!(!missing.exists(), "查询不得创建数据库");
    }
}

#[cfg(all(test, feature = "ui-test"))]
mod journal_draft_lock_tests {
    use super::*;
    use core::prelude::v1::test;

    #[test]
    fn draft_scheduler_debounces_input_and_settle_cancels_pending_writes() {
        let scheduler = DraftScheduler::new();
        let delay = JOURNAL_DRAFT_AUTOSAVE_DELAY;
        let t0 = Instant::now();

        let first = scheduler.on_input(t0, delay);
        assert!(!scheduler.due(t0 + Duration::from_millis(799), first));
        assert!(scheduler.due(t0 + delay, first));

        // 第二次输入顶掉第一次：两代不会同时到期。
        let second = scheduler.on_input(t0 + Duration::from_millis(400), delay);
        assert!(!scheduler.due(t0 + delay, first), "被顶掉的代数不得再落盘");
        assert!(!scheduler.due(t0 + Duration::from_millis(1199), second));
        assert!(scheduler.due(t0 + Duration::from_millis(1200), second));

        // 保存成条目 / 清空输入：未到期任务立即作废。
        scheduler.settle();
        assert!(!scheduler.due(t0 + Duration::from_millis(5000), second));
        assert!(!scheduler.due(t0 + Duration::from_millis(5000), first));
    }

    #[gpui::test]
    fn settling_the_draft_cancels_a_pending_autosave(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        store.state.privacy_seen = true;
        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, _window, _cx| {
            let now = app.app_now();
            let pending = app
                .journal_draft_scheduler
                .on_input(now, JOURNAL_DRAFT_AUTOSAVE_DELAY);
            app.settle_journal_draft("");
            assert!(
                !app.journal_draft_scheduler
                    .due(now + Duration::from_secs(5), pending),
                "保存 / 清空后未到期的去抖任务必须被顶掉"
            );
        });
    }

    #[gpui::test]
    fn locked_journal_neither_reads_nor_writes_the_draft(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        store.state.privacy_seen = true;
        write_journal_draft(dir.path(), "锁着的时候不许读。").unwrap();

        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.store.state.journal_locked = true;
            assert!(app.journal_draft_on_disk().is_none(), "锁态下不读草稿");
            app.restore_journal_draft(window, cx);
            assert!(
                app.mood_input.read(cx).value().is_empty(),
                "锁态下不得把草稿恢复进输入框"
            );
            assert!(!app.flush_journal_draft(cx), "锁态下不写草稿");
        });
        assert_eq!(
            read_journal_draft(dir.path()).as_deref(),
            Some("锁着的时候不许读。"),
            "锁态下磁盘草稿原样保留"
        );
    }

    #[gpui::test]
    fn unlocked_journal_restores_the_draft_and_clears_it_after_saving(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        store.state.privacy_seen = true;
        write_journal_draft(dir.path(), "写了一半的话").unwrap();

        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.restore_journal_draft(window, cx);
            assert_eq!(
                app.mood_input.read(cx).value().as_str(),
                "写了一半的话",
                "重新打开手账时恢复草稿"
            );

            app.mood_input.update(cx, |state, cx| {
                state.set_value("写了一半的话，还有下半。", window, cx)
            });
            assert!(app.flush_journal_draft(cx), "输入变化后落盘");
            assert_eq!(
                read_journal_draft(&app.store.root).as_deref(),
                Some("写了一半的话，还有下半。")
            );

            app.settle_journal_draft("");
            assert!(
                read_journal_draft(&app.store.root).is_none(),
                "保存成条目后清空草稿"
            );
        });
    }

    /// 书写区（round4 视觉·手账 / R12 #3）：占位符是自绘的 UI 字体层（内建占位符为空、
    /// 不带 role）；写法建议只在写下第一篇随笔之前出现；成功事件不发 Toast。
    #[gpui::test]
    fn writer_pane_placeholder_pace_note_and_quiet_successes(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        store.state.privacy_seen = true;
        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::Page(Page::Journal), window, cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        // 自绘占位符在；内建占位符已在 `mod.rs` 置空（读屏不会读两遍）。
        assert!(cx.debug_bounds("journal-writer-placeholder").is_some());
        assert!(cx.debug_bounds("journal-writer-privacy-note").is_some());
        assert!(cx.debug_bounds("journal-writer-pace-note").is_some());

        // 有字时占位符收起（不遮挡输入），清空后回来。
        app.update_in(cx, |app, window, cx| {
            app.mood_input
                .update(cx, |state, cx| state.set_value("写下一句。", window, cx));
            cx.notify();
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("journal-writer-placeholder").is_none());

        // 写下第一篇随笔之后：写法建议收起，隐私承诺常驻。
        app.update_in(cx, |app, window, cx| {
            app.mood_input
                .update(cx, |state, cx| state.set_value("", window, cx));
            app.store
                .record(
                    "mood",
                    "第一篇随笔。".to_owned(),
                    None,
                    EchoResult {
                        quotes: vec![],
                        reply: String::new(),
                        demo: false,
                    },
                    None,
                )
                .unwrap();
            cx.notify();
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("journal-writer-placeholder").is_some());
        assert!(cx.debug_bounds("journal-writer-pace-note").is_none());
        assert!(cx.debug_bounds("journal-writer-privacy-note").is_some());
        // 没有划线时不显示任何提示行，也没有「换一个」。
        assert!(cx.debug_bounds("journal-writer-prompt-next").is_none());
        assert!(app.update_in(cx, |app, _, _| app.notice.is_none()));
    }

    /// 自绘占位符层必须等价于 `aria-hidden="true"`：它可被 ui-test 观测到，但无障碍快照里
    /// 没有角色、也没有任何可读名称（GPUI 只把「有 id 且有 a11y_role」的节点报给 AccessKit），
    /// 所以读屏不会把它和输入框读两遍。
    #[cfg(feature = "ui-test")]
    #[gpui::test]
    fn writer_placeholder_layer_stays_out_of_the_accessibility_tree(cx: &mut TestAppContext) {
        use gpui_kit::test::TestWindowExt as _;

        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        store.state.privacy_seen = true;
        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::Page(Page::Journal), window, cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));

        let snapshot = cx
            .update(|window, _cx| window.try_find("journal-writer-placeholder"))
            .expect("占位符层必须已挂上 test_support 观测");
        assert!(
            snapshot.role().is_none(),
            "占位符层不得带无障碍角色（等价于 aria-hidden）：{:?}",
            snapshot.role()
        );
        assert_eq!(snapshot.label(), None, "占位符层不得暴露可访问名称");
        assert_eq!(snapshot.value(), None, "占位符层不得把文案当值报给读屏");
        assert_eq!(snapshot.description(), None);
        assert!(
            snapshot.bounds().size.width > px(0.),
            "占位符层仍然真实绘制（只是不进无障碍树）：{:?}",
            snapshot.bounds()
        );
    }

    /// 指标三开关（R01 #2）：关闭后阅读记录显示中性说明而不是空白；速度默认关。
    #[gpui::test]
    fn reading_log_metric_switches_show_a_neutral_note_when_off(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        store.state.privacy_seen = true;
        store
            .record_session(glow_core::SessionDraft {
                book_id: None,
                date: today_ymd(),
                minutes: 30,
                words: 3_000,
                ..glow_core::SessionDraft::default()
            })
            .unwrap();
        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::Page(Page::Journal), window, cx);
            // 阅读记录在「更多 → 阅读记录」抽屉里。
            app.spoilers.insert("__journal_drawer_calendar".into());
            cx.notify();
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        // 默认：速度关（显示中性说明），周快照与字数开。
        assert!(cx.debug_bounds("journal-reading-log-off-pace").is_some());
        assert!(cx.debug_bounds("journal-reading-log-off-words").is_none());
        assert!(cx.debug_bounds("journal-reading-log-summary-0").is_some());

        // 关掉周快照与字数：两处都给中性说明。
        app.update_in(cx, |app, window, cx| {
            app.act(
                Action::ToggleReadingMetric(ReadingMetric::WeeklySnapshot),
                window,
                cx,
            );
            app.act(
                Action::ToggleReadingMetric(ReadingMetric::WordCount),
                window,
                cx,
            );
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        // 周快照关闭：月历日格与近 7 / 30 天汇总都不再渲染，改为中性说明；阅读记录本身照常。
        assert!(cx.debug_bounds("journal-calendar-weekly-off").is_some());
        assert!(cx.debug_bounds("journal-reading-log-off-words").is_some());
        assert!(cx.debug_bounds("journal-reading-log-summary-0").is_none());
        assert!(cx.debug_bounds("journal-reading-log-list").is_some());
        // 开关写进 state.json。
        assert!(
            app.update_in(cx, |app, _, _| !app.store.state.show_weekly_snapshot
                && !app.store.state.show_word_count
                && !app.store.state.show_reading_pace)
        );
    }
}
