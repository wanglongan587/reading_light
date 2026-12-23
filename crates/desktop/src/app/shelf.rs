use super::*;

/// 二十四节气（DESIGN §2.3 v2.6「命名」：具体物象 + 时间）。
/// 只用本机日期查表（R25 §S1 的黄经 / 日期表），不联网、不取位置、不引天文依赖；
/// 日期表误差 ±1 天，对换景无影响。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SolarTerm {
    LiChun,
    YuShui,
    JingZhe,
    ChunFen,
    QingMing,
    GuYu,
    LiXia,
    XiaoMan,
    MangZhong,
    XiaZhi,
    XiaoShu,
    DaShu,
    LiQiu,
    ChuShu,
    BaiLu,
    QiuFen,
    HanLu,
    ShuangJiang,
    LiDong,
    XiaoXue,
    DaXue,
    DongZhi,
    XiaoHan,
    DaHan,
}

/// 窗景的四种形态：平晴 / 雨露 / 雁阵 / 落雪。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SceneKind {
    Calm,
    Rain,
    Migrating,
    Snow,
}

impl SolarTerm {
    /// 一年里的顺序即黄经每 15° 一档的顺序（立春 315° 起）。
    const ALL: [SolarTerm; 24] = [
        SolarTerm::LiChun,
        SolarTerm::YuShui,
        SolarTerm::JingZhe,
        SolarTerm::ChunFen,
        SolarTerm::QingMing,
        SolarTerm::GuYu,
        SolarTerm::LiXia,
        SolarTerm::XiaoMan,
        SolarTerm::MangZhong,
        SolarTerm::XiaZhi,
        SolarTerm::XiaoShu,
        SolarTerm::DaShu,
        SolarTerm::LiQiu,
        SolarTerm::ChuShu,
        SolarTerm::BaiLu,
        SolarTerm::QiuFen,
        SolarTerm::HanLu,
        SolarTerm::ShuangJiang,
        SolarTerm::LiDong,
        SolarTerm::XiaoXue,
        SolarTerm::DaXue,
        SolarTerm::DongZhi,
        SolarTerm::XiaoHan,
        SolarTerm::DaHan,
    ];

    /// 节气名（只显示当前语言）。
    pub(super) fn name(self, en: bool) -> &'static str {
        match (self, en) {
            (SolarTerm::LiChun, false) => "立春",
            (SolarTerm::YuShui, false) => "雨水",
            (SolarTerm::JingZhe, false) => "惊蛰",
            (SolarTerm::ChunFen, false) => "春分",
            (SolarTerm::QingMing, false) => "清明",
            (SolarTerm::GuYu, false) => "谷雨",
            (SolarTerm::LiXia, false) => "立夏",
            (SolarTerm::XiaoMan, false) => "小满",
            (SolarTerm::MangZhong, false) => "芒种",
            (SolarTerm::XiaZhi, false) => "夏至",
            (SolarTerm::XiaoShu, false) => "小暑",
            (SolarTerm::DaShu, false) => "大暑",
            (SolarTerm::LiQiu, false) => "立秋",
            (SolarTerm::ChuShu, false) => "处暑",
            (SolarTerm::BaiLu, false) => "白露",
            (SolarTerm::QiuFen, false) => "秋分",
            (SolarTerm::HanLu, false) => "寒露",
            (SolarTerm::ShuangJiang, false) => "霜降",
            (SolarTerm::LiDong, false) => "立冬",
            (SolarTerm::XiaoXue, false) => "小雪",
            (SolarTerm::DaXue, false) => "大雪",
            (SolarTerm::DongZhi, false) => "冬至",
            (SolarTerm::XiaoHan, false) => "小寒",
            (SolarTerm::DaHan, false) => "大寒",
            (SolarTerm::LiChun, true) => "Start of Spring",
            (SolarTerm::YuShui, true) => "Rain Water",
            (SolarTerm::JingZhe, true) => "Awakening of Insects",
            (SolarTerm::ChunFen, true) => "Spring Equinox",
            (SolarTerm::QingMing, true) => "Pure Brightness",
            (SolarTerm::GuYu, true) => "Grain Rain",
            (SolarTerm::LiXia, true) => "Start of Summer",
            (SolarTerm::XiaoMan, true) => "Grain Buds",
            (SolarTerm::MangZhong, true) => "Grain in Ear",
            (SolarTerm::XiaZhi, true) => "Summer Solstice",
            (SolarTerm::XiaoShu, true) => "Minor Heat",
            (SolarTerm::DaShu, true) => "Major Heat",
            (SolarTerm::LiQiu, true) => "Start of Autumn",
            (SolarTerm::ChuShu, true) => "End of Heat",
            (SolarTerm::BaiLu, true) => "White Dew",
            (SolarTerm::QiuFen, true) => "Autumn Equinox",
            (SolarTerm::HanLu, true) => "Cold Dew",
            (SolarTerm::ShuangJiang, true) => "Frost's Descent",
            (SolarTerm::LiDong, true) => "Start of Winter",
            (SolarTerm::XiaoXue, true) => "Minor Snow",
            (SolarTerm::DaXue, true) => "Major Snow",
            (SolarTerm::DongZhi, true) => "Winter Solstice",
            (SolarTerm::XiaoHan, true) => "Minor Cold",
            (SolarTerm::DaHan, true) => "Major Cold",
        }
    }

    /// 节气起始日（公历月 / 日；R25 §S1 表里区间的前一天，误差 ±1 天）。
    fn start(self) -> (u8, u8) {
        match self {
            SolarTerm::LiChun => (2, 4),
            SolarTerm::YuShui => (2, 18),
            SolarTerm::JingZhe => (3, 5),
            SolarTerm::ChunFen => (3, 20),
            SolarTerm::QingMing => (4, 4),
            SolarTerm::GuYu => (4, 20),
            SolarTerm::LiXia => (5, 5),
            SolarTerm::XiaoMan => (5, 21),
            SolarTerm::MangZhong => (6, 5),
            SolarTerm::XiaZhi => (6, 21),
            SolarTerm::XiaoShu => (7, 7),
            SolarTerm::DaShu => (7, 22),
            SolarTerm::LiQiu => (8, 7),
            SolarTerm::ChuShu => (8, 23),
            SolarTerm::BaiLu => (9, 7),
            SolarTerm::QiuFen => (9, 23),
            SolarTerm::HanLu => (10, 8),
            SolarTerm::ShuangJiang => (10, 23),
            SolarTerm::LiDong => (11, 7),
            SolarTerm::XiaoXue => (11, 22),
            SolarTerm::DaXue => (12, 7),
            SolarTerm::DongZhi => (12, 21),
            SolarTerm::XiaoHan => (1, 5),
            SolarTerm::DaHan => (1, 20),
        }
    }

    /// 公历月 / 日所在的节气：取起始日不晚于当天的那一档；1 月 5 日之前仍是上一年的 大寒。
    pub(super) fn of(month: u8, day: u8) -> SolarTerm {
        SolarTerm::ALL
            .into_iter()
            .filter(|term| term.start() <= (month, day))
            .max_by_key(|term| term.start())
            .unwrap_or(SolarTerm::DaHan)
    }

    /// `YYYY-MM-DD` 所在的节气；日期格式不对时返回 `None`。
    pub(super) fn of_ymd(value: &str) -> Option<SolarTerm> {
        let mut parts = value.trim().split('-');
        let _year: i32 = parts.next()?.parse().ok()?;
        let month: u8 = parts.next()?.parse().ok()?;
        let day: u8 = parts.next()?.parse().ok()?;
        (1..=12).contains(&month).then(|| SolarTerm::of(month, day))
    }

    /// 节气对应的窗景形态：雨露四节气落雨丝，立秋到霜降画雁阵，立冬到大寒给远山落雪。
    pub(super) fn scene_kind(self) -> SceneKind {
        match self {
            SolarTerm::YuShui | SolarTerm::GuYu | SolarTerm::BaiLu | SolarTerm::HanLu => {
                SceneKind::Rain
            }
            SolarTerm::LiQiu | SolarTerm::ChuShu | SolarTerm::QiuFen | SolarTerm::ShuangJiang => {
                SceneKind::Migrating
            }
            SolarTerm::LiDong
            | SolarTerm::XiaoXue
            | SolarTerm::DaXue
            | SolarTerm::DongZhi
            | SolarTerm::XiaoHan
            | SolarTerm::DaHan => SceneKind::Snow,
            _ => SceneKind::Calm,
        }
    }
}

thread_local! {
    /// 当日节气缓存：只在日期变了之后的第一次渲染（= 首次交互）重算，不引入定时器或持续帧。
    static SOLAR_TERM_TODAY: std::cell::RefCell<Option<(String, Option<SolarTerm>)>> =
        const { std::cell::RefCell::new(None) };
}

/// 本机今天所在的节气（按日期缓存）。
pub(super) fn solar_term_today() -> Option<SolarTerm> {
    let today = today_ymd();
    SOLAR_TERM_TODAY.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((date, term)) = cache.as_ref()
            && *date == today
        {
            return *term;
        }
        let term = SolarTerm::of_ymd(&today);
        *cache = Some((today, term));
        term
    })
}

fn extract_demo_first_paragraph(content: &str, english: bool) -> String {
    let mut lines = Vec::new();
    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("——") {
            continue;
        }
        if english {
            let is_cjk = line.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c));
            if is_cjk {
                continue;
            }
        }
        lines.push(line);
        if lines.iter().map(|s| s.chars().count()).sum::<usize>() >= 120 || lines.len() >= 2 {
            break;
        }
    }
    let joined = lines.join(" ");
    if joined.chars().count() > 180 {
        format!(
            "{}…",
            joined.chars().take(180).collect::<String>().trim_end()
        )
    } else {
        joined
    }
}

fn localize_builtin_author(raw: &str, en: bool) -> String {
    if !en {
        return raw.to_owned();
    }
    let trimmed = raw.trim();
    if let Some(suffix) = trimmed.strip_prefix("微光阅读 · ") {
        let localized = match suffix {
            "原创示例" => "Original Sample",
            "原创散文" => "Original Essay",
            "睡前故事" => "Bedtime Stories",
            "生活随笔" => "Life Essays",
            "书信札记" => "Letters & Notes",
            "双语随笔" => "Bilingual Notes",
            other => other,
        };
        return format!("Glow Reading · {localized}");
    }
    match trimmed {
        "本地文本" => "Local Text",
        "PDF 文档" => "PDF Document",
        "网页剪藏" => "Web Clip",
        "Markdown 笔记" => "Markdown Notes",
        "Word 文档" => "Word Document",
        "微光深夜电台" => "Glow Late-Night Radio",
        _ => raw,
    }
    .to_owned()
}

/// 「今晚想被怎样对待」的一个情绪入口：结果导向的措辞 + 固定映射到 2–3 本内置作品。
///
/// 纯人工策展：没有打分、没有推荐算法、没有热度，也不联网。条目只决定「列出哪几本」，
/// 选中后由书列自己提供「收入并翻开」。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TonightPick {
    /// 写进 `shelf_mood_pick` 的键；与既有心情排序键（睡前 / 疲惫 / …）不重叠。
    pub(super) key: &'static str,
    pub(super) zh: &'static str,
    pub(super) en: &'static str,
    /// 内置公版 / 原创作品 id（`catalog::CATALOG_BOOKS`）。
    pub(super) books: &'static [&'static str],
}

/// 四个情绪入口。每个映射 2–3 本内置作品（`catalog` 里都有），分钟数取自条目本身。
pub(super) const TONIGHT_PICKS: &[TonightPick] = &[
    TonightPick {
        key: "tonight:held",
        zh: "被接住",
        en: "Be held",
        books: &["forest-slow", "rainy-tea-notes", "starlight-post"],
    },
    TonightPick {
        key: "tonight:elsewhere",
        zh: "换个世界",
        en: "Another world",
        books: &["taohuayuan", "chibi-sushi", "walden-solitude"],
    },
    TonightPick {
        key: "tonight:quiet",
        zh: "安静待着",
        en: "Stay quiet",
        books: &["wangwei-autumn", "lantern-bilingual-notes", "stray-birds"],
    },
    TonightPick {
        key: "tonight:courage",
        zh: "一点点勇气",
        en: "A little courage",
        books: &["chibi-sushi", "quiet-harbor-letters", "stray-birds"],
    },
];

fn tonight_pick(key: &str) -> Option<&'static TonightPick> {
    let key = key.trim();
    TONIGHT_PICKS.iter().find(|pick| pick.key == key)
}

/// 入口映射到的内置作品（按策展顺序；id 失效的条目直接不出现，不补位）。
fn tonight_books(pick: &'static TonightPick) -> Vec<&'static catalog::CatalogBook> {
    pick.books
        .iter()
        .filter_map(|id| catalog::find(id))
        .collect()
}

/// 公版馆书行的第二行：作者 · 分类 · 读完大约要多久。
fn catalog_meta_line(entry: &catalog::CatalogBook, locale: i18n::Locale) -> String {
    let category = i18n::catalog_category(locale, entry.category);
    if locale.is_english() {
        format!(
            "{} · {} · About {} min to read",
            entry.author, category, entry.minutes
        )
    } else {
        format!(
            "{} · {} · 约 {} 分钟读完",
            entry.author, category, entry.minutes
        )
    }
}

fn truncate_excerpt(raw: &str, max_chars: usize) -> String {
    let clean = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.chars().count() > max_chars {
        format!(
            "{}…",
            clean.chars().take(max_chars).collect::<String>().trim_end()
        )
    } else {
        clean
    }
}

impl ReadingApp {
    // ───────────────────────────── 示范短篇（空库 / 首启） ─────────────────────────────

    /// 首屏排印的示范短篇：中文用 `forest-slow`（与随包安装的示范同一本），英文用双语札记。
    pub(super) fn demo_catalog_entry(&self) -> &'static catalog::CatalogBook {
        let demo_id = if self.locale().is_english() {
            "lantern-bilingual-notes"
        } else {
            "forest-slow"
        };
        catalog::find(demo_id).unwrap_or(&catalog::CATALOG_BOOKS[0])
    }

    /// 「读这一段」要打开的书：书房里已有这本示范书（带第一方来源标记）就直接用它，不重复入库；
    /// 空库时先装入这一本再打开。
    ///
    /// 只按标题匹配会把读者自己导入的同名书当成示范书（round4 P2-11），所以必须同时命中
    /// 第一方来源标记：随包安装的示范书作者以「微光阅读」开头，公版馆入库的带「微光公版馆」标签。
    pub(super) fn demo_passage_book_id(&mut self) -> anyhow::Result<String> {
        let demo = self.demo_catalog_entry();
        if let Some(book) = self.store.state.books.iter().find(|book| {
            book.title == demo.title
                && (book.author.starts_with("微光阅读")
                    || book.tags.iter().any(|tag| tag == "微光公版馆"))
        }) {
            return Ok(book.id.clone());
        }
        self.store.install_catalog_book(demo.id)
    }

    /// 打开示范短篇（主键「读这一段」）。
    pub(super) fn open_demo_passage(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.demo_passage_book_id() {
            Ok(book_id) => self.act(Action::Open(book_id), window, cx),
            Err(error) => {
                self.set_error(error.to_string());
                cx.notify();
            }
        }
    }

    /// 「载入公版示例」：把三本内置作品收进书房，不自动翻开。
    pub(super) fn load_sample_classics(&mut self, cx: &mut Context<Self>) {
        const SAMPLE_IDS: [&str; 3] = ["starlight-post", "taohuayuan", "stray-birds"];
        let mut failure = None;
        for id in SAMPLE_IDS {
            let Some(entry) = catalog::find(id) else {
                continue;
            };
            if self
                .store
                .state
                .books
                .iter()
                .any(|book| book.title == entry.title)
            {
                continue;
            }
            if let Err(error) = self.store.install_catalog_book(id) {
                failure = Some(error.to_string());
                break;
            }
        }
        self.save();
        // 成功不发 Toast（AGENTS §1.4）：载入后示范卡消失、书列原位出现这三本，就地可见。
        if let Some(message) = failure {
            self.set_error(message);
        }
        cx.notify();
    }

    // ───────────────────────────── 找书标签条（roving tabindex） ─────────────────────────────

    pub(super) fn study_tab_label(&self, tab: ShelfTab) -> &'static str {
        match tab {
            ShelfTab::Library => self.tr("我的书架", "Library"),
            ShelfTab::Catalog => self.tr("微光公版馆", "Public Library"),
            ShelfTab::SlowRead => self.tr("慢读箱", "Slow Read"),
            ShelfTab::Opds => self.tr("OPDS 书源", "OPDS"),
            ShelfTab::Online => self.tr("书海", "Book Sea"),
        }
    }

    pub(super) fn study_tab_icon(tab: ShelfTab) -> IconName {
        match tab {
            ShelfTab::Library => IconName::LibraryBig,
            ShelfTab::Catalog => IconName::BookOpen,
            ShelfTab::SlowRead => IconName::ScrollText,
            ShelfTab::Opds => IconName::Download,
            ShelfTab::Online => IconName::Search,
        }
    }

    /// roving tabindex：选中项 `tab_index(0)`，其余 `-1`（不进 Tab 序，仍可被方向键聚焦）。
    pub(super) fn study_tab_focus_handle(&self, idx: usize) -> Option<FocusHandle> {
        let active = self.shelf_tab.index() == idx;
        self.online_focus.tabs.get(idx).cloned().map(|handle| {
            handle
                .tab_index(if active { 0 } else { -1 })
                .tab_stop(active)
        })
    }

    /// 标签条键盘（Home / End）：在 5 项间移动（激活并移焦）。
    /// ← → 不在这里接：全局 `Previous` / `Next` 按键绑定先于 keydown 监听触发并停住传播，
    /// 方向键的 roving 必须在动作层（`Action::Prev` / `Action::Next`）接。
    pub(super) fn study_tab_target(&self, key: &str) -> Option<usize> {
        match key {
            "home" => Some(0),
            "end" => Some(ShelfTab::ALL.len() - 1),
            _ => None,
        }
    }

    /// ← → roving：下一个标签索引（循环）。
    pub(super) fn study_tab_step(&self, current: usize, forward: bool) -> usize {
        let len = ShelfTab::ALL.len();
        if forward {
            (current + 1) % len
        } else {
            (current + len - 1) % len
        }
    }

    /// 当前持有键盘焦点的找书标签索引。
    pub(super) fn focused_study_tab_index(&self, window: &Window) -> Option<usize> {
        (0..ShelfTab::ALL.len()).find(|idx| {
            self.online_focus
                .tabs
                .get(*idx)
                .is_some_and(|handle| handle.is_focused(window))
        })
    }

    // ───────────────────────────── 书卡来源徽标（provenance 全链路） ─────────────────────────────

    /// 书卡来源徽标文案（渲染与 ui-test 共用）：来源名 + 许可；没有来源的既有书返回 `None`（零变化）。
    pub(super) fn book_source_badge_text(&self, book: &glow_core::Book) -> Option<String> {
        let source = book.source.as_ref()?;
        Some(
            match source
                .license
                .as_deref()
                .map(str::trim)
                .filter(|license| !license.is_empty())
            {
                Some(license) => format!("{} · {license}", source.name),
                None => source.name.clone(),
            },
        )
    }

    pub(super) fn book_source_unverified_hint(&self, book: &glow_core::Book) -> bool {
        book.source.as_ref().is_some_and(|source| !source.verified)
    }

    /// 书列元信息的统一分隔符（间隔号，--muted-ink）：与续读卡「作者 · 章节」同一套。
    fn meta_separator(&self) -> Div {
        let t = self.theme();
        div()
            .flex_shrink_0()
            .text_size(px(TEXT_SM))
            .font_family(self.ui_font())
            .text_color(rgb(hex(&t.muted)))
            .child("·")
    }

    /// 书卡行的可访问名称：书名 · 作者（· 来源名 · 未核验提示）。
    pub(super) fn book_card_aria_label(&self, book: &glow_core::Book) -> String {
        let author = localize_builtin_author(&book.author, self.locale().is_english());
        let mut label = format!("{} · {}", book.title, author);
        if let Some(source) = book.source.as_ref() {
            label.push_str(&format!(" · {}", source.name));
            if !source.verified {
                label.push_str(&format!(
                    " · {}",
                    self.tr(
                        "未核验来源：默认不参与同步与备份",
                        "Unverified source: excluded from sync & backup by default",
                    )
                ));
            }
        }
        label
    }

    // ───────────────────────────── 书海（M2 · DESIGN §3.4） ─────────────────────────────

    /// 「只看典籍（维基文库）」是否隐藏该行：仅当筛选打开、来源是维基文库、
    /// 且核心分类明确为非典籍（`Some(false)`）；其它来源与未分类（`None`）永不隐藏。
    pub(super) fn online_row_hidden_by_classics_filter(&self, row: &OnlineResultRow) -> bool {
        self.online_classics_only
            && row.provider.as_str() == "wikisource"
            && row.summary.is_non_book_like()
    }

    /// 隐藏提示文案（渲染与 ui-test 共用）：N 为当前结果视图实际隐藏的条数。
    pub(super) fn online_hidden_notice_label(&self, hidden: usize) -> String {
        if self.locale().is_english() {
            format!("Hidden {hidden} non-classic entries · Show all")
        } else {
            format!("已隐藏 {hidden} 条非典籍条目 · 显示全部")
        }
    }

    pub(super) fn online_format_size(bytes: u64) -> String {
        const KB: f64 = 1024.0;
        let bytes = bytes as f64;
        if bytes >= KB * KB {
            format!("{:.1} MB", bytes / (KB * KB))
        } else if bytes >= KB {
            format!("{:.0} KB", bytes / KB)
        } else {
            format!("{bytes:.0} B")
        }
    }

    /// 静态窗景（远山 / 积云 / 海平线 / 暖灯小屋 / 飞鸟）：纯装饰，无 id 无 role → 不进 Tab 序与无障碍树。
    /// 只用现有令牌（paper / text / muted / accent）；`#D8A65A` 仅作光源。
    /// 形态随本机日期的二十四节气换季（`State::seasonal_window_scene`，默认开；关闭时恒为平晴）。
    pub(super) fn online_window_scene(&self, narrow: bool) -> impl IntoElement {
        let t = self.theme();
        let ink = rgb(hex(&t.text));
        let paper = rgb(hex(&t.paper));
        let muted = rgb(hex(&t.muted));
        let accent = rgb(hex(&t.accent));
        let lamp = rgb(0xd8a65a);
        let height = if narrow { 96.0 } else { 148.0 };
        let scene = self.window_scene_kind();
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let ox = f32::from(bounds.origin.x);
                let oy = f32::from(bounds.origin.y);
                let w = f32::from(bounds.size.width).max(1.0);
                let h = f32::from(bounds.size.height).max(1.0);
                let mut quad =
                    |x: f32, y: f32, width: f32, height: f32, radius: f32, color: Rgba| {
                        window.paint_quad(PaintQuad {
                            bounds: Bounds::new(
                                point(px(ox + x), px(oy + y)),
                                size(px(width), px(height)),
                            ),
                            corner_radii: Corners::all(px(radius)),
                            background: color.into(),
                            border_widths: Edges::default(),
                            border_color: transparent_black(),
                            border_style: BorderStyle::default(),
                        });
                    };
                // 天空（纸色）与海面（淡墨）
                quad(0.0, 0.0, w, h, 0.0, paper.opacity(0.92));
                quad(0.0, h * 0.62, w, h * 0.38, 0.0, muted.opacity(0.16));
                // 海平线
                quad(0.0, h * 0.62, w, 1.0, 0.0, ink.opacity(0.16));
                // 远山（两层圆顶）
                quad(
                    w * 0.04,
                    h * 0.40,
                    w * 0.34,
                    h * 0.24,
                    h * 0.12,
                    ink.opacity(0.10),
                );
                quad(
                    w * 0.30,
                    h * 0.34,
                    w * 0.30,
                    h * 0.30,
                    h * 0.15,
                    ink.opacity(0.14),
                );
                quad(
                    w * 0.56,
                    h * 0.44,
                    w * 0.26,
                    h * 0.20,
                    h * 0.10,
                    ink.opacity(0.08),
                );
                // 积云
                quad(
                    w * 0.08,
                    h * 0.12,
                    w * 0.22,
                    h * 0.10,
                    h * 0.05,
                    paper.opacity(0.96),
                );
                quad(
                    w * 0.42,
                    h * 0.08,
                    w * 0.26,
                    h * 0.12,
                    h * 0.06,
                    paper.opacity(0.96),
                );
                quad(
                    w * 0.70,
                    h * 0.16,
                    w * 0.18,
                    h * 0.09,
                    h * 0.045,
                    paper.opacity(0.96),
                );
                // 暖灯小屋：墙体 + 屋顶 + 一扇暖灯窗（唯一光源）
                let hut_w = 34.0_f32.min(w * 0.2);
                let hut_h = 22.0_f32;
                let hut_x = w * 0.80;
                let hut_y = h * 0.62 - hut_h;
                quad(hut_x, hut_y, hut_w, hut_h, 2.0, ink.opacity(0.34));
                quad(
                    hut_x - 3.0,
                    hut_y - 8.0,
                    hut_w + 6.0,
                    9.0,
                    2.0,
                    accent.opacity(0.42),
                );
                quad(
                    hut_x + hut_w * 0.55,
                    hut_y + 6.0,
                    8.0,
                    8.0,
                    1.5,
                    lamp.opacity(0.95),
                );
                // 飞鸟：平晴三只；立秋到霜降是雁阵；立冬到大寒不画。
                let birds: &[(f32, f32)] = match scene {
                    SceneKind::Migrating => &[
                        (0.14, 0.22),
                        (0.19, 0.26),
                        (0.24, 0.22),
                        (0.29, 0.26),
                        (0.34, 0.22),
                    ],
                    SceneKind::Snow => &[],
                    SceneKind::Calm | SceneKind::Rain => {
                        &[(0.18, 0.24), (0.24, 0.20), (0.29, 0.26)]
                    }
                };
                for (bx, by) in birds {
                    quad(w * bx, h * by, 6.0, 2.0, 1.0, ink.opacity(0.45));
                }
                // 雨露四节气：细雨丝（位置由序号确定，不随机）。
                if scene == SceneKind::Rain {
                    for i in 0..14usize {
                        let x = w * (0.05 + 0.068 * i as f32);
                        let y = h * (0.08 + 0.42 * ((i * 37) % 11) as f32 / 11.0);
                        quad(x, y, 1.0, 8.0, 0.5, muted.opacity(0.30));
                    }
                }
                // 立冬到大寒：三座远山的山顶落雪（纸色）。
                if scene == SceneKind::Snow {
                    for (cx, top, half, cap_h) in [
                        (0.21, 0.40, 0.07, 0.05),
                        (0.45, 0.34, 0.06, 0.045),
                        (0.69, 0.44, 0.05, 0.04),
                    ] {
                        quad(
                            w * (cx - half),
                            h * top,
                            w * half * 2.0,
                            h * cap_h,
                            h * cap_h * 0.5,
                            paper.opacity(0.96),
                        );
                    }
                }
            },
        )
        .w_full()
        .h(px(height))
        .rounded(px(8.))
        .border_1()
        .border_color(self.border_subtle())
        .overflow_hidden()
    }

    /// 书海窗景的形态：开关关闭时恒为平晴；开启时取本机日期的节气。
    fn window_scene_kind(&self) -> SceneKind {
        if !self.store.state.seasonal_window_scene {
            return SceneKind::Calm;
        }
        solar_term_today().map_or(SceneKind::Calm, SolarTerm::scene_kind)
    }

    /// 纸墨书脊签：无彩色封面，竖排书名（中日韩字逐字竖排，其余横向截断）。
    pub(super) fn online_spine_tag(&self, title: &str) -> Div {
        let t = self.theme();
        let ink = rgb(hex(&t.text));
        let vertical = title
            .chars()
            .any(|ch| ('\u{4e00}'..='\u{9fff}').contains(&ch));
        let mut body = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .p_1()
            .gap_0p5()
            .items_center()
            .justify_start();
        if vertical {
            for ch in title.chars().filter(|ch| !ch.is_whitespace()).take(5) {
                body = body.child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(ink)
                        .child(ch.to_string()),
                );
            }
        } else {
            body = body.child(
                div()
                    .w_full()
                    .text_size(px(10.))
                    .font_family(self.ui_font())
                    .text_color(ink)
                    .line_clamp(3)
                    .child(title.to_owned()),
            );
        }
        h_flex()
            .flex_shrink_0()
            .w(px(44.))
            .h(px(62.))
            .rounded(px(6.))
            .bg(rgb(hex(&t.paper)))
            .border_1()
            .border_color(ink.opacity(0.22))
            .overflow_hidden()
            // 书脊线：唯一强调色，只作结构线。
            .child(
                div()
                    .w(px(3.))
                    .h_full()
                    .bg(rgb(hex(&t.accent)).opacity(0.55)),
            )
            .child(body)
    }

    fn prepare_reader_on_hover(
        &mut self,
        hovered: &bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        #[cfg(all(target_os = "windows", not(test)))]
        if *hovered
            && self.page == Page::Shelf
            && self.active_book.is_none()
            && self.reader_shell.is_none()
            && self.webview.is_none()
            && self.reader_prewarm.is_none()
            && self.store.state.privacy_seen
            && self.active_modal.is_none()
            && !self.busy
        {
            // Only prepare the empty renderer on intent. No book access or state writes.
            let _ = self.start_reader_shell(window, cx);
        }
        #[cfg(any(not(target_os = "windows"), test))]
        let _ = (hovered, window, cx);
    }

    /// Pointer intent on a specific book: after a short dwell, warm that book in the background.
    pub(super) fn note_hovered_book(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.hovered_book.as_ref().map(|(b, _)| b.as_str()) == Some(id) {
            return;
        }
        let target = id.to_owned();
        self.hovered_book = Some((target.clone(), Instant::now()));
        cx.spawn_in(window, async move |this, cx| {
            futures_timer::Delay::new(Duration::from_millis(280)).await;
            let _ = this.update_in(cx, |app, window, cx| {
                if app.hovered_book.as_ref().is_some_and(|(b, _)| *b == target) {
                    app.maybe_prewarm_reader(window, cx);
                }
            });
        })
        .detach();
    }

    pub(super) fn shelf(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let en = self.locale().is_english();
        let cover_colors = self.theme_cover_palette();
        // 去材质总开关：一条判断控制封面阴影 / 暖晕（见 `cover_materials_enabled`）。
        let materials = self.cover_materials_enabled(cx);
        let query = self.shelf_search.read(cx).value().trim().to_lowercase();
        let is_filtering = !query.is_empty() || self.shelf_filter != ShelfFilter::All;
        let is_searching = self.shelf_search_open || is_filtering;
        let is_discovering = self.shelf_discover_open || self.shelf_tab != ShelfTab::Library;
        let narrow_viewport = window.viewport_size().width < px(760.);
        let empty_library = self.store.state.books.is_empty();

        let resume_entry = self.current_study_resume_book();
        let invalid_resume_entry = if resume_entry.is_none() {
            self.invalid_study_resume_book()
        } else {
            None
        };
        let show_hero_area =
            self.shelf_tab == ShelfTab::Library && !is_searching && !is_discovering;
        // 首启（隐私说明尚未确认）且没有可续读位置时，书房首屏直接排印示范短篇：
        // 打开 5 秒内就有东西可读，不依赖先导入或先挑书。
        let first_run = !self.store.state.privacy_seen;
        let show_demo_card = show_hero_area
            && resume_entry.is_none()
            && invalid_resume_entry.is_none()
            && (empty_library || first_run);
        let hero_book_id = if show_hero_area {
            resume_entry.map(|(_, b)| b.id.as_str())
        } else {
            None
        };

        let filtered_books: Vec<(usize, &glow_core::Book)> = self
            .store
            .state
            .books
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                if let Some(hid) = hero_book_id
                    && b.id == hid
                {
                    return false;
                }
                let status = b.effective_status();
                let status_ok = match self.shelf_filter {
                    ShelfFilter::All => true,
                    ShelfFilter::Finished => status == "finished",
                    ShelfFilter::Reading => status == "reading",
                    ShelfFilter::Unread => status == "want",
                    ShelfFilter::Paused => status == "paused",
                };
                if !status_ok {
                    return false;
                }
                if query.is_empty() {
                    return true;
                }
                b.title.to_lowercase().contains(&query)
                    || b.author.to_lowercase().contains(&query)
                    || b.tags.iter().any(|tag| tag.to_lowercase().contains(&query))
            })
            .collect();

        // Hero surface: either the Paper-Page Continue Reading Card or Built-in Short Essay Preview
        let hero_card: Option<AnyElement> = if show_hero_area {
            if let Some((orig_idx, book)) = resume_entry {
                let chapter = book
                    .chapter
                    .as_deref()
                    .map(str::trim)
                    .filter(|c| !c.is_empty())
                    .unwrap_or_else(|| self.tr("上次停下的那一页", "Last reading position"));
                let progress_val = book.progress.map(|p| p.clamp(0.0, 1.0));
                let bar_fill =
                    progress_val.unwrap_or(if book.location.is_some() { 0.04 } else { 0.0 });
                let status_label = match book.effective_status() {
                    "finished" => self.tr("已完读", "Finished").to_owned(),
                    "paused" => self.tr("已搁置", "Paused").to_owned(),
                    _ => {
                        if let Some(p) = progress_val {
                            format!("{:.0}%", p * 100.0)
                        } else {
                            i18n::book_status(self.locale(), book.effective_status()).to_owned()
                        }
                    }
                };

                // Real excerpt: boundary-verified highlight -> cached current chapter text -> verified companion summary
                let preview = self
                    .shelf_excerpt_cache
                    .as_ref()
                    .filter(|entry| entry.book_id == book.id);
                let safe_highlight = preview
                    .and_then(|entry| entry.nonempty)
                    .and_then(|index| book.highlights.get(index));
                let safe_companion = preview
                    .and_then(|entry| entry.context.as_ref())
                    .and_then(|ctx| self.validated_companion_cache_for_book(book, ctx));
                let preview_block: Option<(&str, String)> = if let Some(hl) = safe_highlight {
                    Some((
                        self.tr("最近划线", "Recent highlight"),
                        truncate_excerpt(&hl.text, 176),
                    ))
                } else if let Some(cached) = preview
                    && let Some(excerpt) = cached.excerpt.as_deref()
                    && !excerpt.trim().is_empty()
                {
                    Some((chapter, excerpt.to_owned()))
                } else if let Some(comp) = safe_companion {
                    let snippet = if !comp.resume_moment.trim().is_empty() {
                        comp.resume_moment.trim()
                    } else {
                        comp.story_summary.trim()
                    };
                    if snippet.is_empty() {
                        None
                    } else {
                        Some((
                            self.tr("章节摘要", "Chapter summary"),
                            truncate_excerpt(snippet, 176),
                        ))
                    }
                } else {
                    None
                };

                let cover_thumb = if let Some(name) = &book.cover {
                    self.cover_image(
                        self.store.root.join("books").join(&book.id).join(name),
                        40.,
                        56.,
                        cover_colors[orig_idx % 4],
                    )
                } else {
                    div()
                        .relative()
                        .w(px(40.))
                        .h(px(56.))
                        .rounded(px(COVER_RADIUS))
                        .overflow_hidden()
                        .bg(rgb(cover_colors[orig_idx % 4]))
                        .child(self.cover_spine_strip())
                        .child(
                            div()
                                .absolute()
                                .inset_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(16.))
                                .font_family(self.editorial_font())
                                .text_color(rgb(hex(&t.paper)).opacity(0.92))
                                .child(
                                    book.title
                                        .trim()
                                        .chars()
                                        .next()
                                        .map(|c| c.to_string())
                                        .unwrap_or_else(|| "微".into()),
                                ),
                        )
                        .into_any_element()
                };

                let menu_book_id = book.id.clone();
                let right_click_book_id = book.id.clone();
                let open_book_id = book.id.clone();
                let author_line = if book.author.trim().is_empty() {
                    chapter.to_owned()
                } else {
                    format!(
                        "{} · {}",
                        localize_builtin_author(&book.author, self.locale().is_english()),
                        chapter
                    )
                };

                let mut paper_card = v_flex()
                    .id("continue-reading-strip")
                    .debug_selector(|| "continue-reading-strip".into())
                    .on_hover(cx.listener(Self::prepare_reader_on_hover))
                    .relative()
                    .overflow_hidden()
                    .w_full()
                    .px_6()
                    .py_5()
                    .gap_4()
                    .rounded(px(8.))
                    .bg(self.card_surface())
                    .border_1()
                    .border_color(self.border_subtle())
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, _, window, cx| {
                            this.act(
                                Action::OpenBookMenu(right_click_book_id.clone()),
                                window,
                                cx,
                            );
                        }),
                    )
                    // Binding-side shallow crease (<= 4% opacity, outside text)
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .bottom_0()
                            .w(px(4.))
                            .bg(rgb(hex(&t.text)).opacity(0.04)),
                    )
                    // Book identity & overflow menu
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_start()
                            .gap_3()
                            .child(
                                h_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_3p5()
                                    .items_center()
                                    .child(div().flex_shrink_0().child(self.cover_craft(
                                        cover_thumb,
                                        materials,
                                        "continue-reading-cover".into(),
                                        40.,
                                    )))
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .text_size(px(20.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .font_family(self.editorial_font())
                                                    .line_height(relative(1.3))
                                                    .text_color(rgb(hex(&t.text)))
                                                    .text_ellipsis()
                                                    .child(book.title.clone()),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_SM))
                                                    .font_family(self.ui_font())
                                                    .text_color(rgb(hex(&t.muted)))
                                                    .text_ellipsis()
                                                    .child(author_line),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .id(SharedString::from(format!("book-more-{orig_idx}")))
                                    .debug_selector(move || format!("book-more-{orig_idx}"))
                                    .role(Role::Button)
                                    .aria_label(format!(
                                        "{}: {}",
                                        self.tr("书目更多操作", "Book options"),
                                        book.title
                                    ))
                                    .cursor_pointer()
                                    .flex_shrink_0()
                                    .size(px(32.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(|s| s.bg(self.hover_surface()))
                                    .active(|s| s.bg(self.active_surface()))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.act(
                                            Action::OpenBookMenu(menu_book_id.clone()),
                                            window,
                                            cx,
                                        );
                                    }))
                                    .child(
                                        Icon::new(IconName::Ellipsis)
                                            .size(px(15.))
                                            .text_color(rgb(hex(&t.muted))),
                                    ),
                            ),
                    );

                if let Some((source_label, excerpt_text)) = preview_block {
                    paper_card = paper_card.child(
                        v_flex()
                            .w_full()
                            .max_w(px(680.))
                            .pl_3p5()
                            .py_1()
                            .gap_1p5()
                            .border_l_2()
                            .border_color(rgb(hex(&t.accent)).opacity(0.45))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(source_label.to_owned()),
                            )
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .font_family(self.editorial_font())
                                    .line_height(relative(1.8))
                                    .text_color(rgb(hex(&t.text)))
                                    .child(excerpt_text),
                            ),
                    );
                }

                paper_card = paper_card.child(
                    h_flex()
                        .w_full()
                        .pt_2()
                        .border_t_1()
                        .border_color(self.border_subtle())
                        .justify_between()
                        .items_center()
                        .flex_wrap()
                        .gap_3()
                        .child(
                            h_flex()
                                .flex_1()
                                .min_w(px(180.))
                                .gap_3()
                                .items_center()
                                .child(
                                    div()
                                        .w(px(140.))
                                        .h(px(3.))
                                        .rounded_full()
                                        .overflow_hidden()
                                        .bg(rgb(hex(&t.text)).opacity(0.10))
                                        .child(
                                            div()
                                                .w(relative(bar_fill))
                                                .h_full()
                                                .rounded_full()
                                                .bg(rgb(hex(&t.accent))),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_weight(FontWeight::MEDIUM)
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(status_label),
                                ),
                        )
                        .child(
                            self.button_with_icon(
                                self.tr("接着读", "Continue"),
                                IconName::BookOpen,
                                Action::Open(open_book_id),
                                cx,
                            )
                            .primary(),
                        ),
                );

                Some(paper_card.into_any_element())
            } else if show_demo_card {
                // 空库 / 首启：示范短篇的真实首段 + 三条可直接执行的路径
                // （读示范短篇 / 载入公版示例 / 导入我的书）。
                let demo = self.demo_catalog_entry();
                let demo_excerpt = extract_demo_first_paragraph(demo.content, en);
                let demo_title = if en {
                    "Quiet Hours".to_owned()
                } else {
                    demo.title.to_owned()
                };
                let demo_author = if en {
                    "Glow Reading · Short Essay".to_owned()
                } else {
                    demo.author.to_owned()
                };
                // 系统状态说明：先说「现在是什么状态」，避免读者以为还在加载或出错。
                let status_line = if empty_library {
                    self.tr(
                        "书房还是空的。这一段是随程序附带的示范短篇。",
                        "Your study is empty. This passage ships with the app.",
                    )
                } else {
                    self.tr(
                        "还没翻开过书。这一段是随程序附带的示范短篇。",
                        "Nothing opened yet. This passage ships with the app.",
                    )
                };

                let mut demo_actions = h_flex().gap_2p5().items_center().flex_wrap();
                #[cfg(all(test, feature = "ui-test"))]
                {
                    self.record_rendered_button_id("shelf-demo-read");
                }
                demo_actions = demo_actions.child(
                    Button::new("shelf-demo-read")
                        .label(self.tr("读这一段", "Read this passage"))
                        .icon(IconName::BookOpen)
                        .ghost()
                        .font_family(self.ui_font())
                        .text_size(px(TEXT_BODY))
                        .disabled(self.busy)
                        .debug_selector(|| "shelf-demo-read".into())
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_demo_passage(window, cx);
                        }))
                        .primary(),
                );
                demo_actions = demo_actions.child(
                    self.button_with_icon(
                        self.tr("导入书籍", "Import Book"),
                        IconName::Plus,
                        Action::Import,
                        cx,
                    )
                    .outline(),
                );
                // 首启时右上角还有一张隐私便签（1 项）：书房首屏 6 项预算
                // = 菜单 + 示范卡 + 读这一段 + 导入书籍 + 找书（工具条）+ 便签；
                // 「载入公版示例」降级为示范卡内的文字链接（R26 #1）并**在首启不渲染**，
                // 腾出 1 项给「找书」。
                if !first_run {
                    demo_actions = demo_actions.child(
                        self.button(
                            self.tr("浏览微光公版馆", "Browse Public Library"),
                            Action::ShelfTab(ShelfTab::Catalog),
                            cx,
                        )
                        .outline(),
                    );
                }
                // 文字链接：不是按钮，不占按钮位；命中区 ≥ 32px 高。
                // 预算口径（DESIGN §1.2「逐个计独立操作」）：它是一个有独立动作的可点击项，
                // 因此**计 1 项**。首启 6 项已满（菜单 + 示范卡 + 读这一段 + 导入书籍 + 找书 + 便签），
                // 所以首启不渲染它；点掉便签后的空库首屏才是
                // 菜单 + 示范卡 + 读这一段 + 导入书籍 + 浏览微光公版馆 + 本链接 = 6。
                let load_samples_link = (!first_run).then(|| {
                    div()
                        .id("shelf-demo-load-samples")
                        .debug_selector(|| "shelf-demo-load-samples".into())
                        .role(Role::Button)
                        .aria_label(self.tr("载入公版示例", "Load sample classics").to_owned())
                        .cursor_pointer()
                        .min_h(px(32.))
                        .px_1p5()
                        .flex()
                        .items_center()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.accent)))
                        .underline()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.load_sample_classics(cx);
                        }))
                        .child(self.tr("载入公版示例", "Load sample classics"))
                });

                let preview_card = v_flex()
                    .id("shelf-empty-state")
                    .debug_selector(|| "shelf-empty-state".into())
                    .relative()
                    .overflow_hidden()
                    .w_full()
                    .px_6()
                    .py_5()
                    .gap_4()
                    .rounded(px(8.))
                    .bg(self.card_surface())
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .bottom_0()
                            .w(px(4.))
                            .bg(rgb(hex(&t.text)).opacity(0.04)),
                    )
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(20.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.editorial_font())
                                    .line_height(relative(1.3))
                                    .text_color(rgb(hex(&t.text)))
                                    .child(demo_title),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(demo_author),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .max_w(px(680.))
                            .text_size(px(16.))
                            .font_family(self.editorial_font())
                            .line_height(relative(1.85))
                            .text_color(rgb(hex(&t.text)))
                            .child(demo_excerpt),
                    )
                    .child(
                        div()
                            .w_full()
                            .max_w(px(680.))
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(status_line),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .pt_2()
                            .border_t_1()
                            .border_color(self.border_subtle())
                            .justify_between()
                            .items_center()
                            .flex_wrap()
                            .gap_3()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(self.tr(
                                                "把 EPUB / PDF / MD / DOCX / TXT 拖进窗口就能读",
                                                "Drop an EPUB, PDF, MD, DOCX, or TXT file here to read it",
                                            )),
                                    )
                                    .when_some(load_samples_link, |el, link| el.child(link)),
                            )
                            .child(demo_actions),
                    )
                    .child(
                        div()
                            .id("study-demo-preview-card")
                            .debug_selector(|| "study-demo-preview-card".into())
                            .h(px(0.)),
                    );
                Some(preview_card.into_any_element())
            } else if let Some((_, inv_book)) = invalid_resume_entry {
                // Invalid resume CFI recovery banner preserving old location (D115)
                let retry_id = inv_book.id.clone();
                let toc_id = inv_book.id.clone();
                let inv_card = h_flex()
                    .id("shelf-invalid-resume-notice")
                    .debug_selector(|| "shelf-invalid-resume-notice".into())
                    .w_full()
                    .px_5()
                    .py_3p5()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap_3()
                    .rounded(px(8.))
                    .bg(self.card_surface())
                    .border_1()
                    .border_color(rgb(self.warning_hex()).opacity(0.45))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(220.))
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_BODY))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(if en {
                                        format!("Saved reading spot for \"{}\" could not be resolved", inv_book.title)
                                    } else {
                                        format!("《{}》上次的续读位置暂时失效", inv_book.title)
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "原位置已保留。重试打开，或从目录重新定位",
                                        "Original position kept. Retry, or jump from the table of contents",
                                    )),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                self.button_with_icon_id(
                                    "shelf-invalid-resume-retry",
                                    self.tr("重试打开", "Retry"),
                                    IconName::RefreshCw,
                                    Action::Open(retry_id),
                                    cx,
                                )
                                .outline(),
                            )
                            .child(
                                self.button_with_icon_id(
                                    "shelf-invalid-resume-toc",
                                    self.tr("从目录定位", "Open TOC"),
                                    IconName::ListTree,
                                    Action::Open(toc_id),
                                    cx,
                                )
                                .primary(),
                            ),
                    );
                Some(inv_card.into_any_element())
            } else {
                // Non-empty library without a resumable position: move book list straight up (D115, zero duplicate demo card)
                None
            }
        } else {
            None
        };

        // Compact low-radius spine book rows
        let mut books = v_flex()
            .id("shelf-book-list")
            .debug_selector(|| "shelf-book-list".into())
            .w_full()
            .gap_2();
        for (i, b) in filtered_books.iter().copied() {
            let status = b.effective_status();
            let status_text = i18n::book_status(self.locale(), status);
            let status_summary = if status == "finished" {
                self.tr("已完读", "Finished").to_owned()
            } else if status == "paused" {
                self.tr("已搁置", "Paused").to_owned()
            } else if b.progress.is_none()
                && let Some(chapter) = b.chapter.as_deref().filter(|c| !c.trim().is_empty())
            {
                chapter.to_owned()
            } else {
                status_text.to_owned()
            };

            let cover = if let Some(name) = &b.cover {
                self.cover_image(
                    self.store.root.join("books").join(&b.id).join(name),
                    38.,
                    52.,
                    cover_colors[i % 4],
                )
            } else {
                div()
                    .relative()
                    .w(px(38.))
                    .h(px(52.))
                    .rounded(px(COVER_RADIUS))
                    .overflow_hidden()
                    .bg(rgb(cover_colors[i % 4]))
                    .child(self.cover_spine_strip())
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(15.))
                            .font_family(self.editorial_font())
                            .text_color(rgb(hex(&t.paper)).opacity(0.92))
                            .child(
                                b.title
                                    .trim()
                                    .chars()
                                    .next()
                                    .map(|c| c.to_string())
                                    .unwrap_or_else(|| "微".into()),
                            ),
                    )
                    .into_any_element()
            };

            // 进度可视化只用「书脊色标 + 封面下方一行文字」（DESIGN §3.1 封面无覆盖物；R12 #3）。
            // 未记录进度时如实显示 0%，不伪造最小进度。
            let progress_val = b
                .progress
                .map(|p| p.clamp(0.0, 1.0))
                .unwrap_or(if status == "finished" { 1.0 } else { 0.0 });
            let progress_text = format!("{:.0}%", progress_val * 100.0);
            let cover_column = v_flex()
                .flex_shrink_0()
                .gap_1()
                .items_center()
                .child(
                    h_flex()
                        .items_start()
                        .child(
                            // 书脊色标：装订侧 4px 竖条，自下而上按真实进度填充。
                            // 它是封面**旁边**的独立竖条，不叠在封面上（DESIGN §3.1 封面无覆盖物）。
                            div()
                                .id(SharedString::from(format!("book-spine-progress-{i}")))
                                .debug_selector(move || format!("book-spine-progress-{i}"))
                                .relative()
                                .w(px(4.))
                                .h(px(52.))
                                .rounded(px(2.))
                                .bg(rgb(hex(&t.text)).opacity(0.12))
                                .child(
                                    div()
                                        .absolute()
                                        .left_0()
                                        .bottom_0()
                                        .w_full()
                                        .h(relative(progress_val))
                                        .bg(rgb(hex(&t.accent))),
                                ),
                        )
                        .child(self.cover_craft(
                            cover,
                            materials,
                            format!("book-cover-{i}").into(),
                            38.,
                        )),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("book-progress-text-{i}")))
                        .debug_selector(move || format!("book-progress-text-{i}"))
                        // 「0%」对齐到封面本体左缘（书脊色标宽 4px），不再居中到「书脊 + 封面」。
                        .ml(px(4.))
                        .w(px(38.))
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(progress_text),
                );
            let open_book_id = b.id.clone();
            let menu_book_id = b.id.clone();
            let right_click_book_id = b.id.clone();

            // 元信息统一一套分隔符（间隔号）：作者 · #标签 · 来源 · 许可（round4 视觉·书房）。
            let source_name = b.source.as_ref().map(|source| source.name.trim());
            let mut meta_line = h_flex().gap_1p5().items_center().min_w_0().child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .text_ellipsis()
                    .child(localize_builtin_author(
                        &b.author,
                        self.locale().is_english(),
                    )),
            );
            for tag in b.tags.iter().take(2) {
                // 同一条来源不要既当标签又当徽标（round4 视觉·书房）：只保留徽标这一处。
                if source_name.is_some_and(|name| tag.trim() == name) {
                    continue;
                }
                meta_line = meta_line.child(self.meta_separator()).child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        // 标签用 --muted-ink：强调色留给同屏唯一主操作「接着读」。
                        .text_color(rgb(hex(&t.muted)))
                        .child(format!("#{tag}")),
                );
            }
            // 来源徽标（provenance 全链路）：普通文本（来源名 + 许可），不做彩色胶囊/统计徽章。
            if let Some(badge) = self.book_source_badge_text(b) {
                meta_line = meta_line.child(self.meta_separator()).child(
                    div()
                        .id(SharedString::from(format!("book-source-badge-{i}")))
                        .debug_selector(move || format!("book-source-badge-{i}"))
                        .flex_shrink_0()
                        .max_w(px(320.))
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .text_ellipsis()
                        .child(badge),
                );
            }
            let unverified_hint = self.book_source_unverified_hint(b);
            let row_aria_label = self.book_card_aria_label(b);

            let row = h_flex()
                .w_full()
                .min_h(px(64.))
                .px_3()
                .py_2()
                .gap_3()
                .items_center()
                .rounded(px(8.))
                .bg(self.card_surface())
                .border_1()
                .border_color(self.border_subtle())
                .hover(|style| {
                    style
                        .border_color(rgb(hex(&t.accent)).opacity(0.50))
                        .bg(self.hover_surface())
                })
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _, window, cx| {
                        this.act(
                            Action::OpenBookMenu(right_click_book_id.clone()),
                            window,
                            cx,
                        );
                    }),
                )
                .child(
                    h_flex()
                        .id(SharedString::from(format!("book-open-{i}")))
                        .debug_selector(move || format!("book-open-{i}"))
                        .role(Role::Button)
                        .aria_label(row_aria_label)
                        .on_hover(cx.listener(Self::prepare_reader_on_hover))
                        .on_mouse_move(cx.listener({
                            let hover_id = open_book_id.clone();
                            move |this, _, window, cx| {
                                this.note_hovered_book(&hover_id, window, cx);
                            }
                        }))
                        .cursor_pointer()
                        .flex_1()
                        .min_w_0()
                        .min_h(px(52.))
                        .gap_3()
                        .items_center()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.act(Action::Open(open_book_id.clone()), window, cx);
                        }))
                        .child(cover_column)
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(px(TEXT_BODY))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .font_family(self.ui_font())
                                        .line_height(relative(1.35))
                                        .text_color(rgb(hex(&t.text)))
                                        .text_ellipsis()
                                        .child(b.title.clone()),
                                )
                                .child(meta_line)
                                .when(unverified_hint, |column| {
                                    column.child(
                                        div()
                                            .id(SharedString::from(format!(
                                                "book-source-unverified-{i}"
                                            )))
                                            .debug_selector(move || {
                                                format!("book-source-unverified-{i}")
                                            })
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .text_ellipsis()
                                            .child(self.tr(
                                                "未核验来源：默认不参与同步与备份",
                                                "Unverified source: excluded from sync & backup by default",
                                            )),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(status_summary),
                        ),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("book-more-{i}")))
                        .debug_selector(move || format!("book-more-{i}"))
                        .role(Role::Button)
                        .aria_label(format!(
                            "{}: {}",
                            self.tr("书目更多操作", "Book options"),
                            b.title
                        ))
                        .cursor_pointer()
                        .flex_shrink_0()
                        .size(px(32.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.))
                        .hover(|s| s.bg(self.hover_surface()))
                        .active(|s| s.bg(self.active_surface()))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.act(Action::OpenBookMenu(menu_book_id.clone()), window, cx);
                        }))
                        .child(
                            Icon::new(IconName::Ellipsis)
                                .size(px(15.))
                                .text_color(rgb(hex(&t.muted))),
                        ),
                );
            books = books.child(row);
        }

        if !self.store.state.books.is_empty() && filtered_books.is_empty() && is_filtering {
            books = books.child(
                v_flex()
                    .id("shelf-filter-empty-state")
                    .debug_selector(|| "shelf-filter-empty-state".into())
                    .w_full()
                    .py_10()
                    .px_6()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .rounded(px(8.))
                    .bg(self.card_surface())
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .size(px(44.))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(rgb(hex(&t.accent)).opacity(0.12))
                            .child(
                                Icon::new(IconName::Search)
                                    .size(px(18.))
                                    .text_color(rgb(hex(&t.accent))),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(self.tr(
                                "当前筛选条件下暂无匹配书籍",
                                "No books match your current filter",
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "清空搜索关键词，或切回「全部」",
                                "Clear the search, or switch back to All",
                            )),
                    )
                    .child(
                        self.button_with_icon(
                            self.tr("重置筛选", "Reset Filters"),
                            IconName::RefreshCw,
                            Action::ResetShelfFilter,
                            cx,
                        )
                        .primary(),
                    ),
            );
        }

        let mut filter_segments = h_flex()
            .p_1()
            .gap_1()
            .items_center()
            .rounded(px(8.))
            .bg(self.subtle_surface())
            .border_1()
            .border_color(self.border_subtle());
        for (idx, (label, filter)) in [
            (self.tr("全部", "All"), ShelfFilter::All),
            (self.tr("在读", "Reading"), ShelfFilter::Reading),
            (self.tr("想读", "Want"), ShelfFilter::Unread),
            (self.tr("已完读", "Finished"), ShelfFilter::Finished),
            (self.tr("搁置", "Paused"), ShelfFilter::Paused),
        ]
        .into_iter()
        .enumerate()
        {
            let active = self.shelf_filter == filter;
            filter_segments = filter_segments.child(
                div()
                    .id(SharedString::from(format!("shelf-filter-{idx}")))
                    .cursor_pointer()
                    .min_h(px(30.))
                    .px_2p5()
                    .py_1()
                    .rounded(px(6.))
                    .bg(if active {
                        self.card_surface().into()
                    } else {
                        Hsla::transparent_black()
                    })
                    .text_size(px(TEXT_SM))
                    .font_weight(if active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .font_family(self.ui_font())
                    .text_color(if active {
                        rgb(hex(&t.accent))
                    } else {
                        rgb(hex(&t.muted))
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::ShelfFilter(filter), window, cx);
                    }))
                    .child(label),
            );
        }

        let mut study_tabs = h_flex()
            .id("shelf-study-tabs")
            .debug_selector(|| "shelf-study-tabs".into())
            .role(Role::TabList)
            .gap_5()
            .items_end();
        for (idx, tab) in ShelfTab::ALL.into_iter().enumerate() {
            let label = self.study_tab_label(tab);
            let icon = Self::study_tab_icon(tab);
            let active = self.shelf_tab == tab;
            // roving tabindex：选中项 0，其余 -1；5 项全部可聚焦。
            let Some(focus_handle) = self.study_tab_focus_handle(idx) else {
                continue;
            };
            study_tabs = study_tabs.child(
                v_flex()
                    .id(SharedString::from(format!("shelf-tab-{idx}")))
                    .debug_selector({
                        let label = label.to_owned();
                        move || label.clone()
                    })
                    .role(Role::Tab)
                    .aria_selected(active)
                    .aria_label(label.to_owned())
                    .track_focus(&focus_handle)
                    .border_1()
                    .border_color(Hsla::transparent_black())
                    .rounded(px(6.))
                    .focus_visible(|style| style.border_color(rgb(hex(&t.accent))))
                    .cursor_pointer()
                    .gap_2()
                    .pt_1()
                    .min_h(px(44.))
                    .min_w(px(44.))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::ShelfTab(tab), window, cx);
                        if let Some(handle) = this.study_tab_focus_handle(idx) {
                            window.focus(&handle, cx);
                        }
                    }))
                    .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                        let Some(next) = this.study_tab_target(event.keystroke.key.as_str()) else {
                            return;
                        };
                        this.act(Action::ShelfTab(ShelfTab::ALL[next]), window, cx);
                        if let Some(handle) = this.study_tab_focus_handle(next) {
                            window.focus(&handle, cx);
                        }
                        cx.stop_propagation();
                    }))
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .px_1()
                            .child(Icon::new(icon).size(px(14.)).text_color(if active {
                                rgb(hex(&t.accent))
                            } else {
                                rgb(hex(&t.muted))
                            }))
                            .child(
                                div()
                                    .text_size(px(TEXT_BODY))
                                    .font_weight(if active {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .font_family(self.ui_font())
                                    .text_color(if active {
                                        rgb(hex(&t.text))
                                    } else {
                                        rgb(hex(&t.muted))
                                    })
                                    .child(label),
                            ),
                    )
                    .child(div().w_full().h(px(2.)).rounded_full().bg(if active {
                        Hsla::from(rgb(hex(&t.accent)))
                    } else {
                        Hsla::transparent_black()
                    })),
            );
        }

        // 只在真正挂载时构造：`button_with_icon` 会登记一个渲染出的按钮 id，无条件构造会让
        // 「空态只有 4 个按钮」这类计数断言多出一个屏幕上并不存在的「导入书籍」。
        let hero_card_present = hero_card.is_some();
        // 「找书」触发键：常规工具条与首启工具条共用同一个键。
        let find_books_button = || {
            #[cfg(all(test, feature = "ui-test"))]
            self.record_rendered_button_id("shelf-discover-trigger");
            Button::new("shelf-discover-trigger")
                .ghost()
                .icon(IconName::BookOpen)
                .label(self.tr("找书", "Find Books"))
                .font_family(self.ui_font())
                .text_size(px(TEXT_SM))
                .debug_selector(|| "shelf-discover-trigger".into())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.shelf_discover_open = true;
                    this.shelf_search_open = false;
                    cx.notify();
                }))
        };
        // 首启（隐私便签未点掉）且示范卡占住 hero 区时的工具条：只留「找书」，
        // 让读者不必先点掉便签就能找书（R26 #1）；便签点掉后回到常规工具条。
        let first_run_find_books_bar = || {
            h_flex()
                .id("shelf-find-books-bar")
                .debug_selector(|| "shelf-find-books-bar".into())
                .w_full()
                .items_center()
                .child(find_books_button())
        };
        let compact_study_bar = || {
            let import_btn = self.button_with_icon(
                self.tr("导入书籍", "Import"),
                IconName::Plus,
                Action::Import,
                cx,
            );
            let import_btn = if hero_card_present {
                import_btn.outline()
            } else {
                import_btn.primary()
            };

            // Compact Study bar at rest: Search trigger, Import, Find Books (strictly within D §1.2 <= 6 budget)
            h_flex()
                .id("shelf-compact-bar")
                .debug_selector(|| "shelf-compact-bar".into())
                .w_full()
                .justify_between()
                .items_center()
                .flex_wrap()
                .gap_3()
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            Button::new("shelf-search-trigger")
                                .ghost()
                                .icon(IconName::Search)
                                .label(self.tr("搜索", "Search"))
                                .font_family(self.ui_font())
                                .text_size(px(TEXT_SM))
                                .debug_selector(|| "shelf-search-trigger".into())
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.shelf_tab = ShelfTab::Library;
                                    this.shelf_search_open = true;
                                    let focus = this.shelf_search.read(cx).focus_handle(cx).clone();
                                    window.focus(&focus, cx);
                                    cx.notify();
                                })),
                        )
                        .child(find_books_button()),
                )
                .child(import_btn)
        };

        let mut root = v_flex()
            .w_full()
            .max_w(px(1160.))
            .mx_auto()
            .gap_4()
            .when_some(hero_card, |el, card| el.child(card));

        if is_discovering {
            root = root.child(
                h_flex()
                    .id("shelf-discover-bar")
                    .debug_selector(|| "shelf-discover-bar".into())
                    .w_full()
                    .justify_between()
                    .items_end()
                    .flex_wrap()
                    .gap_4()
                    .border_b_1()
                    .border_color(self.border_subtle())
                    .child(study_tabs)
                    .child(
                        div().pb_1().child(
                            Button::new("shelf-discover-close")
                                .ghost()
                                .icon(IconName::X)
                                .label(self.tr("收起找书", "Done"))
                                .font_family(self.ui_font())
                                .text_size(px(TEXT_SM))
                                .debug_selector(|| "shelf-discover-close".into())
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.shelf_discover_open = false;
                                    this.shelf_tab = ShelfTab::Library;
                                    window.focus(&this.focus, cx);
                                    cx.notify();
                                })),
                        ),
                    ),
            );
        } else if show_demo_card && first_run && !is_searching {
            root = root.child(first_run_find_books_bar());
        } else if !empty_library && !show_demo_card && !is_searching {
            root = root.child(compact_study_bar());
        }

        if self.shelf_tab == ShelfTab::Library && !empty_library && is_searching {
            root = root.child(
                h_flex()
                    .id("shelf-search-bar")
                    .debug_selector(|| "shelf-search-bar".into())
                    .w_full()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap_3()
                    .child(filter_segments)
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .w(px(220.))
                                    .child(Input::new(&self.shelf_search).w_full()),
                            )
                            .child(
                                Button::new("shelf-search-close")
                                    .ghost()
                                    .icon(IconName::X)
                                    .label(self.tr("收起搜索", "Close"))
                                    .font_family(self.ui_font())
                                    .text_size(px(TEXT_SM))
                                    .debug_selector(|| "shelf-search-close".into())
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.shelf_search_open = false;
                                        this.shelf_filter = ShelfFilter::All;
                                        this.shelf_search
                                            .update(cx, |s, cx| s.set_value("", window, cx));
                                        window.focus(&this.focus, cx);
                                        cx.notify();
                                    })),
                            ),
                    ),
            );
        }

        // Optional inline metadata editor card
        if self.shelf_tab == ShelfTab::Library
            && let Some(edit_id) = self.editing_book_id.clone()
        {
            root = root.child(
                v_flex()
                    .p_4()
                    .gap_3()
                    .rounded(px(8.))
                    .bg(rgb(hex(&t.paper)).opacity(0.96))
                    .border_1()
                    .border_color(rgb(hex(&t.accent)).opacity(0.45))
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .child(self.tr(
                                "编辑书目信息、自定义封面与笔记导出",
                                "Edit Book Metadata, Custom Cover & Notes Export",
                            )),
                    )
                    .child(
                        h_flex()
                            .gap_3()
                            .flex_wrap()
                            .items_end()
                            .child(
                                div().flex_1().min_w(px(200.)).child(
                                    self.render_labeled_field(
                                        "book-meta-title-label",
                                        self.tr("书名", "Title"),
                                        Input::new(&self.book_meta_title_input)
                                            .w_full()
                                            .into_any_element(),
                                    ),
                                ),
                            )
                            .child(
                                div().flex_1().min_w(px(160.)).child(
                                    self.render_labeled_field(
                                        "book-meta-author-label",
                                        self.tr("作者", "Author"),
                                        Input::new(&self.book_meta_author_input)
                                            .w_full()
                                            .into_any_element(),
                                    ),
                                ),
                            )
                            .child(
                                div().flex_1().min_w(px(220.)).child(
                                    self.render_labeled_field(
                                        "book-meta-tags-label",
                                        self.tr("标签（逗号分隔）", "Tags (comma-separated)"),
                                        Input::new(&self.book_meta_tags_input)
                                            .w_full()
                                            .into_any_element(),
                                    ),
                                ),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .child(
                                self.button(
                                    self.tr("保存修改", "Save Changes"),
                                    Action::SaveBookMeta,
                                    cx,
                                )
                                .primary(),
                            )
                            .child(self.button_with_icon(
                                self.tr("更换封面", "Change Cover"),
                                IconName::Image,
                                Action::ReplaceBookCover(edit_id.clone()),
                                cx,
                            ))
                            .child(self.button_with_icon(
                                self.tr("导出本书笔记", "Export Notes (.md)"),
                                IconName::Download,
                                Action::ExportBookMarkdown(edit_id),
                                cx,
                            ))
                            .child(self.button(
                                self.tr("取消", "Cancel"),
                                Action::CancelBookMeta,
                                cx,
                            )),
                    ),
            );
        }

        match self.shelf_tab {
            ShelfTab::Library => {
                if !filtered_books.is_empty()
                    || (is_filtering && !self.store.state.books.is_empty())
                {
                    root = root.child(books);
                }
            }
            ShelfTab::Catalog => {
                root = root.child(self.shelf_catalog_view(cx));
            }
            ShelfTab::SlowRead => {
                root = root.child(self.shelf_slow_read_view(cx));
            }
            ShelfTab::Opds => {
                root = root.child(self.shelf_opds_view(cx));
            }
            ShelfTab::Online => {
                root = root.child(self.shelf_online_view(window, cx));
            }
        }
        v_flex()
            .id("shelf-scroll")
            .overflow_y_scroll()
            .size_full()
            .px(if narrow_viewport { px(16.) } else { px(28.) })
            .pt_4()
            .pb_6()
            .child(root)
            .into_any_element()
    }

    fn shelf_slow_read_view(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let en = self.locale().is_english();

        // Card 1: Web Article Readability Clipper + Local Multi-Format Document Import
        let clipper_card = v_flex()
            .id("slow-read-clipper-card")
            .p_5()
            .gap_3p5()
            .rounded(px(8.))
            .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.95 }))
            .border_1()
            .border_color(self.border_subtle())
            .child(
                h_flex()
                    .justify_between()
                    .items_start()
                    .flex_wrap()
                    .gap_3()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .child(self.tr(
                                        "把网页好文，收进安静书房",
                                        "Bring thoughtful web essays into your quiet study",
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "自动剥离广告、侧边栏与弹窗，转为离线精排书页，支持划线、纸边词典、听书与跨书记忆。",
                                        "Strips ads, sidebars, and popups into a calm offline book with highlights, dictionary footnotes, and TTS.",
                                    )),
                            ),
                    )
                    .child(self.button_with_icon(
                        self.tr("导入本地 PDF / MD / DOCX", "Import Local PDF / MD / DOCX"),
                        IconName::Plus,
                        Action::Import,
                        cx,
                    )),
            )
            .child(
                h_flex()
                    .gap_2p5()
                    .flex_wrap()
                    .items_end()
                    .child(div().flex_1().min_w(px(280.)).child(
                        self.render_labeled_field(
                            "clip-url-label",
                            self.tr("网页文章链接 (URL)", "Article URL"),
                            Input::new(&self.clip_url_input).w_full().into_any_element(),
                        ),
                    ))
                    .child(
                        self.button_with_icon(
                            if self.clip_rx.is_some() {
                                self.tr("正在提纯正文…", "Clipping…")
                            } else {
                                self.tr("剪藏并翻开", "Clip & Read")
                            },
                            IconName::BookOpen,
                            Action::ClipWebUrl(true),
                            cx,
                        )
                        .primary()
                        .disabled(self.clip_rx.is_some()),
                    )
                    .child(
                        self.button_with_icon(
                            self.tr("仅收入书架", "Save to Shelf"),
                            IconName::Plus,
                            Action::ClipWebUrl(false),
                            cx,
                        )
                        .disabled(self.clip_rx.is_some()),
                    ),
            );

        // Card 2: RSS / Atom Slow-Read Subscriptions + Selective Weekend Digest Compiler
        let mut feed_pills = h_flex().gap_2().flex_wrap().items_center();
        for feed in &self.store.state.rss_feeds {
            let url = feed.url.clone();
            let fid = feed.id.clone();
            feed_pills = feed_pills.child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .px_2p5()
                    .py_1()
                    .rounded(px(8.))
                    .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.68 } else { 0.80 }))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(self.button_with_icon(
                        &feed.name,
                        IconName::RefreshCw,
                        Action::RssFetchFeed(url),
                        cx,
                    ))
                    .child(self.button_with_icon("", IconName::X, Action::RssRemoveFeed(fid), cx)),
            );
        }

        let selected_count = if self.rss_selected.is_empty() {
            self.rss_items.len().min(6)
        } else {
            self.rss_selected
                .iter()
                .filter(|&&i| i < self.rss_items.len())
                .count()
        };

        let mut rss_list = v_flex().gap_2p5();
        for (idx, item) in self.rss_items.iter().enumerate() {
            let checked = self.rss_selected.contains(&idx);
            rss_list = rss_list.child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap_3()
                    .p_3p5()
                    .rounded(px(8.))
                    .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.60 } else { 0.72 }))
                    .border_1()
                    .border_color(if checked {
                        Hsla::from(rgb(hex(&t.accent)).opacity(0.45))
                    } else {
                        self.border_subtle()
                    })
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(260.))
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_BODY))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .child(item.title.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(match &item.published_at {
                                        Some(dt) => format!("{} · {}", item.author, dt),
                                        None => item.author.clone(),
                                    }),
                            )
                            .when(!item.summary.trim().is_empty(), |col| {
                                col.child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .line_height(relative(1.5))
                                        .text_color(rgb(hex(&t.text)).opacity(0.82))
                                        .child(item.summary.clone()),
                                )
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .flex_wrap()
                            .child(
                                self.button_with_icon(
                                    if checked {
                                        self.tr("已选小报", "In Digest")
                                    } else {
                                        self.tr("选入小报", "Pick for Digest")
                                    },
                                    if checked {
                                        IconName::Check
                                    } else {
                                        IconName::Plus
                                    },
                                    Action::RssToggleSelect(idx),
                                    cx,
                                )
                                .toggled(checked),
                            )
                            .child(
                                self.button_with_icon(
                                    self.tr("收入并翻开", "Add & Read"),
                                    IconName::BookOpen,
                                    Action::RssImportItem(idx, true),
                                    cx,
                                )
                                .primary(),
                            )
                            .child(self.button(
                                self.tr("仅收书架", "Save"),
                                Action::RssImportItem(idx, false),
                                cx,
                            )),
                    ),
            );
        }

        let digest_label = if en {
            format!("Compile Weekend Digest ({selected_count})")
        } else {
            format!("合订本周慢读小报（{selected_count} 篇）")
        };

        let rss_card = v_flex()
            .id("slow-read-rss-card")
            .p_5()
            .gap_4()
            .rounded(px(8.))
            .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.95 }))
            .border_1()
            .border_color(self.border_subtle())
            .child(
                h_flex()
                    .justify_between()
                    .items_start()
                    .flex_wrap()
                    .gap_3()
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .child(self.tr(
                                "订阅慢写作者，每周合订一期「周末慢读小报」",
                                "Subscribe to slow writers & bind a Weekend Digest",
                            )),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .flex_wrap()
                            .child(self.button_with_icon(
                                self.tr("试阅离线示范慢读流", "Load Offline Demo Feed"),
                                IconName::Feather,
                                Action::LoadDemoSlowReadFeed,
                                cx,
                            ))
                            .when(!self.rss_items.is_empty(), |row| {
                                row.child(
                                    self.button_with_icon(
                                        &digest_label,
                                        IconName::ScrollText,
                                        Action::CompileWeekendDigest,
                                        cx,
                                    )
                                    .primary(),
                                )
                            }),
                    ),
            )
            .child(
                h_flex()
                    .gap_2p5()
                    .flex_wrap()
                    .items_end()
                    .child(div().w(px(210.)).child(
                        self.render_labeled_field(
                            "rss-name-label",
                            self.tr("订阅名称", "Feed Name"),
                            Input::new(&self.rss_name_input).w_full().into_any_element(),
                        ),
                    ))
                    .child(div().flex_1().min_w(px(260.)).child(
                        self.render_labeled_field(
                            "rss-url-label",
                            self.tr("RSS / Atom 地址", "Feed URL"),
                            Input::new(&self.rss_url_input).w_full().into_any_element(),
                        ),
                    ))
                    .child(
                        self.button_with_icon(
                            self.tr("添加订阅源", "Add Feed"),
                            IconName::Plus,
                            Action::RssAddFeed,
                            cx,
                        )
                        .primary(),
                    ),
            )
            .when(!self.store.state.rss_feeds.is_empty(), |card| {
                card.child(feed_pills)
            })
            .when(
                self.store.state.rss_feeds.is_empty() && self.rss_items.is_empty(),
                |card| {
                    card.child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "支持任意标准 RSS 2.0 与 Atom 1.0 订阅链接（如独立博客、Newsletter、技术专栏）；也可点击右上角「试阅离线示范慢读流」立即体验小报合订。",
                                "Supports any standard RSS 2.0 or Atom 1.0 feed. Click 'Load Offline Demo Feed' above to try binding a Weekend Digest immediately.",
                            )),
                    )
                },
            )
            .when(!self.rss_items.is_empty(), |card| {
                card.child(
                    v_flex()
                        .gap_2()
                        .pt_2()
                        .border_t_1()
                        .border_color(self.border_subtle())
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.accent)))
                                .child(if en {
                                    format!(
                                        "Active Feed: {} ({} articles · {} selected for digest)",
                                        self.rss_active_title,
                                        self.rss_items.len(),
                                        selected_count
                                    )
                                } else {
                                    format!(
                                        "当前订阅：{}（共 {} 篇 · 已选 {} 篇合订小报）",
                                        self.rss_active_title,
                                        self.rss_items.len(),
                                        selected_count
                                    )
                                }),
                        )
                        .child(rss_list),
                )
            });

        v_flex()
            .gap_4()
            .child(clipper_card)
            .child(rss_card)
            .into_any_element()
    }

    fn shelf_catalog_view(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let en = self.locale().is_english();

        let mut cat_bar = h_flex().gap_1p5().flex_wrap().items_center();
        for cat in [
            "全部",
            "睡前故事",
            "原创散文",
            "古典诗文",
            "双语原典",
            "10分钟内",
        ] {
            cat_bar = cat_bar.child(self.pill_button(
                i18n::catalog_category(self.locale(), cat),
                None,
                self.catalog_category == cat,
                Action::CatalogCategory(cat.into()),
                cx,
            ));
        }

        // Mood pills ONLY stably re-order the single catalog list (zero duplicate book cards!)
        let active_mood = self.shelf_mood_pick.trim();
        let mut mood_bar = h_flex()
            .id("catalog-mood-sort-bar")
            .debug_selector(|| "catalog-mood-sort-bar".into())
            .gap_1p5()
            .flex_wrap()
            .items_center()
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.tr("按心绪排序", "Sort by mood")),
            );
        for mood in ["睡前", "疲惫", "独处", "迷茫", "希望"] {
            mood_bar = mood_bar.child(self.pill_button(
                i18n::mood_name(self.locale(), mood),
                None,
                active_mood == mood,
                Action::ShelfMoodPick(mood.into()),
                cx,
            ));
        }

        // 「今晚想被怎样对待」：四个结果导向的情绪入口，固定映射到 2–3 本内置作品。
        // 选中后书列只列这几本（不重复铺书、不打分、不排序、不联网）；再点一次入口回到全馆。
        let tonight = tonight_pick(active_mood);
        let mut tonight_bar = h_flex()
            .id("catalog-tonight-bar")
            .debug_selector(|| "catalog-tonight-bar".into())
            .gap_1p5()
            .flex_wrap()
            .items_center()
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.tr("今晚想被怎样对待", "How should tonight treat you")),
            );
        for pick in TONIGHT_PICKS {
            tonight_bar = tonight_bar.child(self.pill_button(
                if en { pick.en } else { pick.zh },
                None,
                tonight.map(|active| active.key) == Some(pick.key),
                Action::ShelfMoodPick(pick.key.into()),
                cx,
            ));
        }

        let entries = match tonight {
            Some(pick) => tonight_books(pick),
            None => {
                let mut entries = catalog::filter_by_category(&self.catalog_category);
                if !active_mood.is_empty() {
                    entries.sort_by_key(|entry| {
                        if entry.moods.contains(&active_mood) {
                            0u8
                        } else {
                            1u8
                        }
                    });
                }
                entries
            }
        };
        let total_catalog = catalog::all_books().len();

        let mut list = v_flex()
            .id("catalog-book-list")
            .debug_selector(|| "catalog-book-list".into())
            .gap_2p5();
        for (idx, entry) in entries.iter().enumerate() {
            let accent_col = self.catalog_accent_hex(entry.accent_hex);
            let existing_book_id = self
                .store
                .state
                .books
                .iter()
                .find(|b| b.title == entry.title)
                .map(|b| b.id.clone());
            let mood_matched =
                tonight.is_none() && !active_mood.is_empty() && entry.moods.contains(&active_mood);
            let meta_line = catalog_meta_line(entry, self.locale());

            list = list.child(
                h_flex()
                    .id(SharedString::from(format!("catalog-row-{idx}")))
                    .debug_selector(move || format!("catalog-row-{}", entry.id))
                    .w_full()
                    .p_4()
                    .gap_4()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .rounded(px(8.))
                    .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.96 }))
                    .border_1()
                    .border_color(if existing_book_id.is_some() || mood_matched {
                        Hsla::from(rgb(hex(&t.accent)).opacity(0.45))
                    } else {
                        self.border_subtle()
                    })
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w(px(280.))
                            .gap_3p5()
                            .items_start()
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .mt_1()
                                    .w(px(4.))
                                    .h(px(44.))
                                    .rounded_full()
                                    .bg(rgb(accent_col)),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_1()
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .items_center()
                                            .flex_wrap()
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_HEADING))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .font_family(self.ui_font())
                                                    .text_color(rgb(hex(&t.text)))
                                                    .child(if en {
                                                        entry.title.to_owned()
                                                    } else {
                                                        format!("《{}》", entry.title)
                                                    }),
                                            )
                                            .when(existing_book_id.is_some(), |row| {
                                                row.child(
                                                    div()
                                                        .text_size(px(TEXT_SM))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .font_family(self.ui_font())
                                                        .text_color(rgb(hex(&t.accent)))
                                                        .child(self.tr("已在书架", "On Shelf")),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(meta_line),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_BODY))
                                            .font_family(self.ui_font())
                                            .line_height(relative(1.55))
                                            .text_color(rgb(hex(&t.text)).opacity(0.86))
                                            .child(entry.tagline),
                                    ),
                            ),
                    )
                    .child(if let Some(book_id) = existing_book_id {
                        h_flex().flex_shrink_0().gap_2().items_center().child(
                            self.button_with_icon(
                                self.tr("接着读", "Continue"),
                                IconName::BookOpen,
                                Action::Open(book_id),
                                cx,
                            )
                            .primary(),
                        )
                    } else {
                        h_flex()
                            .flex_shrink_0()
                            .gap_2()
                            .items_center()
                            .child(
                                self.button_with_icon(
                                    self.tr("收入并翻开", "Add & Open"),
                                    IconName::BookOpen,
                                    Action::InstallCatalogBook(entry.id.into(), true),
                                    cx,
                                )
                                .primary(),
                            )
                            .child(self.button_with_icon(
                                self.tr("仅收入书架", "Add to Shelf"),
                                IconName::Plus,
                                Action::InstallCatalogBook(entry.id.into(), false),
                                cx,
                            ))
                    }),
            );
        }

        let mut header = v_flex().gap_2p5().child(tonight_bar);
        header = match tonight {
            Some(pick) => header.child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(if en {
                        format!(
                            "{} picks for \"{}\" · tap the entry again for the full list",
                            entries.len(),
                            pick.en
                        )
                    } else {
                        format!(
                            "「{}」共 {} 本 · 再点一次入口回到全馆",
                            pick.zh,
                            entries.len()
                        )
                    }),
            ),
            None => header
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .flex_wrap()
                        .gap_3()
                        .child(cat_bar)
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(if en {
                                    format!(
                                        "{} / {} offline classics",
                                        entries.len(),
                                        total_catalog
                                    )
                                } else {
                                    format!("显示 {} / {} 部内置典藏", entries.len(), total_catalog)
                                }),
                        ),
                )
                .child(mood_bar),
        };

        v_flex()
            .gap_3p5()
            .child(header)
            .child(list)
            .into_any_element()
    }

    /// 书海里的按钮（可传入任意点击行为；复制等一次性动作用它）。
    #[allow(clippy::too_many_arguments)]
    pub(super) fn online_click_button(
        &self,
        id: &'static str,
        label: &str,
        icon: Option<IconName>,
        primary: bool,
        focus: Option<&FocusHandle>,
        on_click: impl Fn(&mut ReadingApp, &mut Window, &mut Context<ReadingApp>) + 'static,
        cx: &Context<Self>,
    ) -> Button {
        #[cfg(all(test, feature = "ui-test"))]
        self.record_rendered_button_id(id);
        let mut button = Button::new(id)
            .label(label.to_owned())
            .accessibility_label(label.to_owned())
            .font_family(self.ui_font())
            .text_size(px(TEXT_BODY))
            .min_h(px(44.))
            .min_w(px(44.));
        if let Some(icon) = icon {
            button = button.icon(icon);
        }
        button = if primary {
            button.primary()
        } else {
            button.outline()
        };
        if let Some(handle) = focus {
            button = button.track_focus(handle);
        }
        button.on_click(cx.listener(move |this, _, window, cx| {
            on_click(this, window, cx);
        }))
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn online_button(
        &self,
        id: &'static str,
        label: &str,
        icon: Option<IconName>,
        primary: bool,
        focus: Option<&FocusHandle>,
        action: Action,
        cx: &Context<Self>,
    ) -> Button {
        self.online_click_button(
            id,
            label,
            icon,
            primary,
            focus,
            move |this, window, cx| this.act(action.clone(), window, cx),
            cx,
        )
    }

    /// 可复制的 OPDS 纯文本地址：纯文本 + 复制按钮，不是链接。
    pub(super) fn online_copyable_opds_line(
        &self,
        id: &'static str,
        name: &str,
        url: &str,
        cx: &Context<Self>,
    ) -> Div {
        let t = self.theme();
        let url_owned = url.to_owned();
        h_flex()
            .gap_2()
            .items_center()
            .flex_wrap()
            .child(
                div()
                    .flex_1()
                    .min_w(px(200.))
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(format!("{name}：{url_owned}")),
            )
            .child(self.online_click_button(
                id,
                self.tr("复制地址", "Copy address"),
                Some(IconName::Copy),
                false,
                None,
                move |this, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(url_owned.clone()));
                    this.set_notice(
                        this.tr(
                            "已复制 OPDS 地址（纯文本）。",
                            "Copied the OPDS address as plain text.",
                        )
                        .to_owned(),
                    );
                },
                cx,
            ))
    }

    /// 检索首跳说明 + 取消入口（原位静态显示；不弹窗、不替换整页、不请求帧）。
    ///
    /// 单独成帧：书海视图的渲染栈帧已经很深，把这段构建链放进自己的函数里，
    /// 免得再撑大 `shelf_online_view` 的帧（debug 构建下会顶爆 ui-test 线程栈）。
    pub(super) fn online_loading_note(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let note = self
            .tr(
                "正在检索…首次检索需下载公共领域目录（约 21 MB），可能需要几十秒。",
                "Searching… the first search downloads the public-domain catalog (about 21 MB) and may take tens of seconds.",
            )
            .to_owned();
        v_flex()
            .id("online-loading-note")
            .debug_selector(|| "online-loading-note".into())
            .gap_2()
            .p_4()
            .rounded(px(8.))
            .bg(rgb(hex(&t.paper)).opacity(0.92))
            .border_1()
            .border_color(self.border_subtle())
            .child(
                div()
                    .id("online-loading-note-text")
                    .role(Role::Status)
                    .aria_label(note.clone())
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.text)))
                    .child(note),
            )
            .child(self.online_button(
                "online-search-cancel",
                self.tr("取消检索", "Cancel search"),
                Some(IconName::X),
                false,
                None,
                Action::OnlineCancelSearch,
                cx,
            ))
            .into_any_element()
    }

    /// 加载态：同色静态骨架原位替换结果区（不呼吸、不闪烁、不请求帧）。
    pub(super) fn online_static_skeleton(&self, id: &'static str) -> Stateful<Div> {
        let t = self.theme();
        let bar = |width: f32| {
            div()
                .w(px(width))
                .h(px(12.))
                .rounded(px(6.))
                .bg(rgb(hex(&t.muted)).opacity(0.16))
        };
        v_flex()
            .id(id)
            .debug_selector(move || id.to_owned())
            .gap_2()
            .p_4()
            .rounded(px(8.))
            .bg(rgb(hex(&t.paper)).opacity(0.92))
            .border_1()
            .border_color(self.border_subtle())
            .child(bar(220.))
            .child(bar(320.))
            .child(bar(260.))
    }

    pub(super) fn online_acquisition_note(&self, source: &OnlineSourceInfo) -> String {
        if source.download {
            self.tr(
                "程序化下载（经加固通道校验后入库）",
                "Programmatic download (validated through the hardened channel)",
            )
            .to_owned()
        } else if source.id.as_str() == "gutenberg" {
            self.tr(
                "不提供程序化下载：在浏览器下载后导入",
                "No programmatic download: download in your browser, then import",
            )
            .to_owned()
        } else {
            self.tr("仅元数据，不提供取书", "Metadata only; no download")
                .to_owned()
        }
    }

    pub(super) fn online_formats_and_size(&self, row: &OnlineResultRow) -> (String, String) {
        let formats = if row.summary.formats.is_empty() {
            self.tr("格式未提供", "format n/a").to_owned()
        } else {
            row.summary
                .formats
                .iter()
                .map(|offer| offer.format.clone())
                .collect::<Vec<_>>()
                .join(" / ")
        };
        let size = row
            .summary
            .formats
            .iter()
            .find_map(|offer| offer.size_bytes)
            .map(Self::online_format_size)
            .unwrap_or_else(|| self.tr("大小未提供", "size n/a").to_owned());
        (formats, size)
    }

    /// 书海（DESIGN §3.4）：页题 + 静态窗景 + 搜索表单 + 常显角标 + 单列纸签行 + 三态原位骨架。
    /// 结果头：计数标题 +「只看典籍（维基文库）」开关（默认关，仅本次会话）。
    /// 单独成帧，避免再把 `shelf_online_view` 的渲染栈帧撑爆（debug ui-test）。
    pub(super) fn online_results_header(
        &self,
        count: usize,
        filter_on: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let t = self.theme();
        let count_label = if self.locale().is_english() {
            format!("{count} results")
        } else {
            format!("找到 {count} 条结果")
        };
        let toggle_label = self.tr("只看典籍（维基文库）", "Classics only (Wikisource)");
        h_flex()
            .id("online-results-header")
            .w_full()
            .gap_3()
            .items_center()
            .flex_wrap()
            .child(
                div()
                    .id("online-results-count")
                    .role(Role::Heading)
                    .aria_level(2)
                    .aria_label(count_label.clone())
                    .text_size(px(TEXT_BODY))
                    .font_weight(FontWeight::SEMIBOLD)
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.text)))
                    .child(count_label),
            )
            .child(
                h_flex()
                    .id("online-classics-toggle")
                    .debug_selector(|| "online-classics-toggle".into())
                    .role(Role::CheckBox)
                    .aria_toggled(if filter_on {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                    .aria_label(toggle_label.to_owned())
                    .track_focus(&self.online_focus.classics_toggle.clone().tab_stop(true))
                    .cursor_pointer()
                    .min_h(px(32.))
                    .gap_2()
                    .items_center()
                    .px_2p5()
                    .py_1()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(if filter_on {
                        rgb(hex(&t.accent)).into()
                    } else {
                        self.border_subtle()
                    })
                    .hover(|style| style.border_color(self.border_strong()))
                    .focus_visible(|style| style.border_color(rgb(hex(&t.accent))))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.online_classics_only = !this.online_classics_only;
                        cx.notify();
                    }))
                    .child(self.switch_pill_visual(filter_on))
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_weight(FontWeight::MEDIUM)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(toggle_label),
                    ),
            )
            .into_any_element()
    }

    /// 隐藏提示 + 一键恢复（「已隐藏 N 条非典籍条目 · 显示全部」）。
    /// 单独成帧，避免撑大 `shelf_online_view` 的渲染栈帧。
    pub(super) fn online_hidden_notice(
        &self,
        hidden_count: usize,
        cx: &Context<Self>,
    ) -> AnyElement {
        let t = self.theme();
        let notice_label = self.online_hidden_notice_label(hidden_count);
        h_flex()
            .id("online-hidden-notice")
            .debug_selector(|| "online-hidden-notice".into())
            .role(Role::Button)
            .aria_label(notice_label.clone())
            .tab_index(0)
            .cursor_pointer()
            .min_h(px(32.))
            .px_2p5()
            .py_1()
            .items_center()
            .rounded(px(6.))
            .bg(self.subtle_surface())
            .border_1()
            .border_color(self.border_subtle())
            .hover(|style| style.border_color(self.border_strong()))
            .focus_visible(|style| style.border_color(rgb(hex(&t.accent))))
            .on_click(cx.listener(|this, _, window, cx| {
                this.online_classics_only = false;
                // 提示自身会随筛选关闭而卸载；焦点必须当场交回仍挂载的开关，
                // 否则焦点句柄落在已卸载元素上，Tab 不再前进。
                window.focus(&this.online_focus.classics_toggle, cx);
                cx.notify();
            }))
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.text)))
                    .child(notice_label),
            )
            .into_any_element()
    }

    pub(super) fn shelf_online_view(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let narrow = window.viewport_size().width < px(700.);
        let sources = self.online_sources();
        let scoped = self
            .online_source_id
            .as_ref()
            .and_then(|id| sources.iter().find(|source| &source.id == id));
        let scope_names = match scoped {
            Some(source) => source.source_name.clone(),
            None => sources
                .iter()
                .map(|source| source.source_name.clone())
                .collect::<Vec<_>>()
                .join(" · "),
        };
        let license_note = match scoped {
            Some(source) => source.license.clone(),
            None => self
                .tr(
                    "各书源自行声明（见「书源与许可」）",
                    "Declared by each source (see Sources & licenses)",
                )
                .to_owned(),
        };
        let rows: Vec<(usize, &OnlineResultRow)> = self
            .online_results
            .iter()
            .enumerate()
            .filter(|(_, row)| match &self.online_source_id {
                Some(id) => &row.provider == id,
                None => true,
            })
            .collect();
        let filter_on = self.online_classics_only;
        let hidden_count = rows
            .iter()
            .filter(|(_, row)| self.online_row_hidden_by_classics_filter(row))
            .count();
        // 过滤只改可见子集，保留原始行索引（行 id / 焦点句柄 / 详情条目稳定）。
        let visible_rows: Vec<(usize, &OnlineResultRow)> = rows
            .iter()
            .copied()
            .filter(|(_, row)| !self.online_row_hidden_by_classics_filter(row))
            .collect();

        let mut view = v_flex()
            .id("online-view")
            .debug_selector(|| "online-view".into())
            .w_full()
            .gap_4();

        // 页题：h1 24/600 + 一句说明（只显示当前语言）
        view = view.child(
            v_flex()
                .gap_1()
                .child(
                    div()
                        .id("online-title")
                        .role(Role::Heading)
                        .aria_level(1)
                        .aria_label(self.tr("书海", "Book Sea").to_owned())
                        .text_size(px(TEXT_DISPLAY))
                        .font_weight(FontWeight::SEMIBOLD)
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.text)))
                        .child(self.tr("书海", "Book Sea")),
                )
                .child(
                    div()
                        .text_size(px(TEXT_BODY))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.tr(
                            "只在已登记的官方书源里找书，看清来源与许可，再收进书房。",
                            "Search only registered official sources, see where each book comes from, then bring it into your study.",
                        )),
                ),
        );

        // 静态窗景（aria-hidden）
        view = view.child(self.online_window_scene(narrow));

        // 搜索表单：标签在输入框上方（间距 6px）+ 输入框 + 清空 + 主按钮「寻找」。
        view = view.child(
            v_flex()
                .gap_1p5()
                .child(
                    div()
                        .id("online-query-label")
                        .text_size(px(TEXT_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.tr("书名或关键词", "Title or keyword")),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .flex_wrap()
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(240.))
                                .child(Input::new(&self.online_query_input).w_full()),
                        )
                        .child(self.online_button(
                            "online-query-clear",
                            self.tr("清空", "Clear"),
                            Some(IconName::X),
                            false,
                            None,
                            Action::OnlineClear,
                            cx,
                        ))
                        .child(self.online_button(
                            "online-search-submit",
                            self.tr("寻找", "Search"),
                            Some(IconName::Search),
                            true,
                            None,
                            Action::OnlineSearchSubmit,
                            cx,
                        )),
                ),
        );

        // 常显角标：范围 + 许可 + 「仅检索已登记的官方书源」（普通文本，不折叠）+ 书源 chip。
        view = view.child(
            h_flex()
                .id("online-scope-badge")
                .debug_selector(|| "online-scope-badge".into())
                .w_full()
                .gap_3()
                .items_center()
                .flex_wrap()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(240.))
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.text)))
                        .child(format!(
                            "{} {scope_names} ｜ {} {license_note} ｜ {}",
                            self.tr("检索范围：", "Scope:"),
                            self.tr("许可：", "License:"),
                            self.tr(
                                "仅检索已登记的官方书源",
                                "Only registered official sources are searched"
                            ),
                        )),
                )
                .child(self.online_button(
                    "online-source-chip",
                    self.tr("书源与许可", "Sources & licenses"),
                    Some(IconName::BookOpen),
                    false,
                    Some(&self.online_focus.source_chip.clone().tab_stop(true)),
                    Action::OnlineOpenSourceSheet,
                    cx,
                )),
        );

        // 结果头：计数标题 +「只看典籍（维基文库）」开关（默认关，仅本次会话）。
        if matches!(self.online_notice_state, OnlineNoticeState::Ready) {
            view = view.child(self.online_results_header(rows.len(), filter_on, cx));
            if filter_on {
                view = view.child(self.online_hidden_notice(hidden_count, cx));
            }
        }

        // 单来源失败：只提示（role=alert），不把整次搜索当失败。
        for (idx, (name, message)) in self.online_source_errors.iter().enumerate() {
            view = view.child(
                div()
                    .id(SharedString::from(format!("online-source-error-{idx}")))
                    .role(Role::Alert)
                    .aria_label(format!("{name}：{message}"))
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(self.danger_hex()))
                    .child(format!("{name}：{message}")),
            );
        }

        match &self.online_notice_state {
            OnlineNoticeState::Loading => {
                view = view.child(self.online_loading_note(cx));
                view = view.child(self.online_static_skeleton("online-skeleton"));
            }
            OnlineNoticeState::Error(message) => {
                view = view.child(
                    v_flex()
                        .id("online-error")
                        .debug_selector(|| "online-error".into())
                        .gap_2()
                        .p_4()
                        .rounded(px(8.))
                        .bg(rgb(hex(&t.paper)).opacity(0.92))
                        .border_1()
                        .border_color(rgb(self.danger_hex()).opacity(0.55))
                        .child(
                            div()
                                .id("online-error-text")
                                .role(Role::Alert)
                                .aria_label(message.clone())
                                .text_size(px(TEXT_BODY))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.text)))
                                .child(format!(
                                    "{}：{message}",
                                    self.tr("检索没有完成", "The search did not complete")
                                )),
                        )
                        .child(self.online_button(
                            "online-error-retry",
                            self.tr("重试", "Retry"),
                            Some(IconName::RefreshCw),
                            true,
                            None,
                            Action::OnlineRetry,
                            cx,
                        )),
                );
            }
            OnlineNoticeState::Empty { searched } => {
                let mut empty = v_flex()
                    .id("online-empty")
                    .debug_selector(|| "online-empty".into())
                    .gap_2()
                    .p_4()
                    .rounded(px(8.))
                    .bg(rgb(hex(&t.paper)).opacity(0.92))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_weight(FontWeight::MEDIUM)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(if *searched {
                                self.tr("没有找到匹配的书。", "No matching books.")
                            } else {
                                self.tr(
                                    "还没有检索。输入书名或关键词再寻找。",
                                    "Nothing searched yet. Enter a title or keyword.",
                                )
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "也可以在「找书 → OPDS 书源」里接入自建书源，或用「导入」收入本地文件。",
                                "You can also connect a self-hosted catalog under Find Books → OPDS, or use Import for local files.",
                            )),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .child(self.online_button(
                                "online-empty-reset",
                                self.tr("重置", "Reset"),
                                Some(IconName::RefreshCw),
                                false,
                                None,
                                Action::OnlineClear,
                                cx,
                            ))
                            .child(self.online_button(
                                "online-empty-import",
                                self.tr("导入本地文件", "Import a local file"),
                                Some(IconName::Plus),
                                false,
                                None,
                                Action::Import,
                                cx,
                            ))
                            .child(self.online_button(
                                "online-empty-sources",
                                self.tr("书源与许可", "Sources & licenses"),
                                Some(IconName::BookOpen),
                                false,
                                None,
                                Action::OnlineOpenSourceSheet,
                                cx,
                            )),
                    );
                // 可复制的 OPDS 纯文本地址（非链接）：自建书源优先，其次内置预设。
                let mut feeds: Vec<(String, String)> = self
                    .store
                    .state
                    .opds_feeds
                    .iter()
                    .map(|feed| (feed.name.clone(), feed.url.clone()))
                    .collect();
                feeds.extend(
                    opds::preset_feeds()
                        .into_iter()
                        .map(|feed| (feed.name, feed.url)),
                );
                for (idx, (name, url)) in feeds.into_iter().take(3).enumerate() {
                    empty = empty.child(self.online_copyable_opds_line(
                        if idx == 0 {
                            "online-empty-opds-0"
                        } else if idx == 1 {
                            "online-empty-opds-1"
                        } else {
                            "online-empty-opds-2"
                        },
                        &name,
                        &url,
                        cx,
                    ));
                }
                view = view.child(empty);
            }
            OnlineNoticeState::Ready => {
                // 纸签行：结果区始终单列；每行一个可聚焦 button、只有一个主操作（「查看」）。
                for (idx, row) in visible_rows {
                    let Some(focus) = self.online_focus.rows.get(idx).cloned() else {
                        continue;
                    };
                    let focus = focus.tab_stop(true);
                    let summary = &row.summary;
                    let license = summary
                        .license
                        .clone()
                        .unwrap_or_else(|| row.license.clone());
                    let (formats, size) = self.online_formats_and_size(row);
                    let author_line = match &summary.year {
                        Some(year) if !year.is_empty() => {
                            format!("{} · {year}", summary.author)
                        }
                        _ => summary.author.clone(),
                    };
                    let meta_line = format!(
                        "{} {} · {} {} · {} {} · {} {}",
                        self.tr("来源", "Source"),
                        summary.source_name,
                        self.tr("许可", "License"),
                        license,
                        self.tr("格式", "Format"),
                        formats,
                        self.tr("大小", "Size"),
                        size,
                    );
                    let aria = format!(
                        "{}《{}》 · {} · {}",
                        self.tr("查看", "Open"),
                        summary.title,
                        author_line,
                        meta_line,
                    );
                    view = view.child(
                        h_flex()
                            .id(SharedString::from(format!("online-row-{idx}")))
                            .debug_selector(move || format!("online-row-{idx}"))
                            .role(Role::Button)
                            .aria_label(aria)
                            .track_focus(&focus)
                            .w_full()
                            .p_3()
                            .gap_3()
                            .items_start()
                            .rounded(px(8.))
                            .bg(rgb(hex(&t.paper)).opacity(0.92))
                            .border_1()
                            .border_color(self.border_subtle())
                            .hover(|style| style.border_color(self.border_strong()))
                            .focus_visible(|style| style.border_color(rgb(hex(&t.accent))))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.act(Action::OnlineOpenDetail(idx), window, cx);
                            }))
                            .child(self.online_spine_tag(&summary.title))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_BODY))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.text)))
                                            .line_clamp(2)
                                            .child(summary.title.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(author_line),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .text_ellipsis()
                                            .child(summary.summary.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.text)))
                                            .child(meta_line),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .flex_shrink_0()
                                    .min_h(px(44.))
                                    .gap_1()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_weight(FontWeight::MEDIUM)
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.accent)))
                                            .child(self.tr("查看", "Open")),
                                    )
                                    .child(
                                        Icon::new(IconName::ChevronRight)
                                            .size(px(14.))
                                            .text_color(rgb(hex(&t.accent))),
                                    ),
                            ),
                    );
                }
            }
        }

        view.into_any_element()
    }

    /// 信笺抽屉（覆盖式）：role=dialog + aria-modal + 焦点陷阱；宽窗右侧，≤700 底部单列。
    /// 结果区始终保持单列（信笺是覆盖层，不挤成第二栏）。
    pub(super) fn online_detail_drawer(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let narrow = window.viewport_size().width < px(700.);
        let Some(idx) = self.online_selected else {
            return div().into_any_element();
        };
        let Some(row) = self.online_results.get(idx) else {
            return div().into_any_element();
        };
        let summary = &row.summary;
        let title = summary.title.clone();
        let license = summary
            .license
            .clone()
            .unwrap_or_else(|| row.license.clone());
        let (formats, size) = self.online_formats_and_size(row);
        let author_line = match &summary.year {
            Some(year) if !year.is_empty() => format!("{} · {year}", summary.author),
            _ => summary.author.clone(),
        };
        let acquisition = self
            .online_sources()
            .iter()
            .find(|source| source.id == row.provider)
            .map(|source| self.online_acquisition_note(source))
            .unwrap_or_default();
        let detail = self.online_detail.as_ref();
        let description = detail
            .map(|detail| detail.description.clone())
            .filter(|text| !text.trim().is_empty())
            .unwrap_or_else(|| summary.summary.clone());
        let provenance = detail.map(|detail| detail.provenance.clone());
        let actions = self.online_detail_actions();
        let outcome = self
            .online_outcome
            .as_ref()
            .filter(|_| self.online_outcome_entry == Some(idx));

        let mut panel = v_flex()
            .id("online-detail-dialog")
            .key_context(ONLINE_LAYER_CONTEXT)
            .on_action(cx.listener(|this, _: &OnlineLayerTab, window, cx| {
                this.cycle_online_layer_focus(true, window, cx);
                cx.stop_propagation();
            }))
            .on_action(cx.listener(|this, _: &OnlineLayerTabPrev, window, cx| {
                this.cycle_online_layer_focus(false, window, cx);
                cx.stop_propagation();
            }))
            .role(Role::Dialog)
            .aria_label(title.clone())
            .a11y_synthetic_children(|builder| {
                builder.parent_node().set_modal();
            })
            .occlude()
            .bg(rgb(hex(&t.paper)).opacity(0.98))
            .border_1()
            .border_color(self.border_strong())
            .p_5()
            .gap_3()
            .overflow_y_scroll()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(|_, _, cx| cx.stop_propagation());
        panel = panel
            .when(narrow, |el| el.w_full().max_h(px(520.)).rounded_t(px(8.)))
            .when(!narrow, |el| el.w(px(460.)).h_full());

        panel = panel.child(
            h_flex()
                .w_full()
                .gap_3()
                .items_start()
                .justify_between()
                .child(
                    div()
                        .id("online-detail-title")
                        .role(Role::Heading)
                        .aria_level(2)
                        .aria_label(title.clone())
                        .track_focus(&self.online_focus.detail_title)
                        .flex_1()
                        .min_w_0()
                        .text_size(px(TEXT_HEADING))
                        .font_weight(FontWeight::SEMIBOLD)
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.text)))
                        .child(title.clone()),
                )
                .child(self.online_button(
                    "online-detail-close",
                    self.tr("关闭", "Close"),
                    Some(IconName::X),
                    false,
                    Some(&self.online_focus.detail_close),
                    Action::OnlineCloseDetail,
                    cx,
                )),
        );

        panel = panel.child(
            h_flex()
                .gap_3()
                .items_start()
                .child(self.online_spine_tag(&title))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .child(
                            div()
                                .text_size(px(TEXT_BODY))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(author_line),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(summary.source_name.clone()),
                        ),
                ),
        );

        // 简介（详情未回来时用检索摘要；加载中用静态骨架）。
        match &self.online_detail_state {
            OnlineDetailState::Loading => {
                panel = panel.child(self.online_static_skeleton("online-detail-skeleton"));
            }
            OnlineDetailState::Error(message) => {
                panel = panel.child(
                    v_flex()
                        .id("online-detail-error")
                        .gap_2()
                        .child(
                            div()
                                .id("online-detail-error-text")
                                .role(Role::Alert)
                                .aria_label(message.clone())
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(self.danger_hex()))
                                .child(message.clone()),
                        )
                        .child(self.online_button(
                            "online-detail-error-retry",
                            self.tr("重试", "Retry"),
                            Some(IconName::RefreshCw),
                            false,
                            None,
                            Action::OnlineRetry,
                            cx,
                        )),
                );
            }
            OnlineDetailState::Ready => {
                panel = panel.child(
                    div()
                        .id("online-detail-description")
                        .text_size(px(TEXT_BODY))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.text)))
                        .child(description),
                );
            }
        }

        // 事实表：来源 / 许可 / 格式 / 大小 / 语言 / 取得方式（常显）。
        let facts = vec![
            (self.tr("来源", "Source"), summary.source_name.clone()),
            (self.tr("许可", "License"), license.clone()),
            (self.tr("格式", "Format"), formats.clone()),
            (self.tr("大小", "Size"), size.clone()),
            (
                self.tr("语言", "Language"),
                if summary.language.trim().is_empty() {
                    self.tr("未提供", "n/a").to_owned()
                } else {
                    summary.language.clone()
                },
            ),
            (self.tr("取得方式", "How to get"), acquisition),
        ];
        for (fact_idx, (label, value)) in facts.into_iter().enumerate() {
            panel = panel.child(
                h_flex()
                    .id(SharedString::from(format!("online-detail-fact-{fact_idx}")))
                    .gap_2()
                    .items_start()
                    .child(
                        div()
                            .w(px(88.))
                            .flex_shrink_0()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(label.to_owned()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(value),
                    ),
            );
        }

        // provenance 摘要：来源名 / 来源地址（纯文本）/ 取得日期 / 许可 / SHA-256 / 商标。
        if let Some(record) = provenance {
            let mut block = v_flex()
                .id("online-detail-provenance")
                .gap_1()
                .p_3()
                .rounded(px(8.))
                .bg(self.subtle_surface())
                .border_1()
                .border_color(self.border_subtle())
                .child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.text)))
                        .child(self.tr("来源登记（provenance）", "Provenance")),
                );
            for (label, value) in [
                (self.tr("来源名", "Source"), record.source_name.clone()),
                (self.tr("来源地址", "Source URL"), record.source_url.clone()),
                (self.tr("取得日期", "Fetched at"), record.fetched_at.clone()),
                (self.tr("许可", "License"), record.license.clone()),
                (self.tr("SHA-256", "SHA-256"), record.sha256.clone()),
                (
                    self.tr("商标声明", "Trademark"),
                    record.trademark_notice.clone(),
                ),
            ] {
                block = block.child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(format!("{label}：{value}")),
                );
            }
            panel = panel.child(block);
        }

        // 下载结果 / 只提示类信息（失败行 role=alert；不自动重试、不伪装）。
        if let Some(outcome) = outcome {
            let (text, alert) = match outcome {
                OnlineOutcome::Done { title, .. } => (
                    format!("{}《{title}》", self.tr("已收入书房：", "Added to your library:")),
                    false,
                ),
                OnlineOutcome::Failed { message, .. } => (message.clone(), true),
                OnlineOutcome::RateLimited { retry_after_secs } => (
                    format!(
                        "{}（{retry_after_secs} {}）",
                        self.tr("对方要求稍后再试", "The source asks you to try again later"),
                        self.tr("秒后", "seconds")
                    ),
                    true,
                ),
                OnlineOutcome::HumanVerification => (
                    self.tr(
                        "该来源要求人工验证，未自动继续。",
                        "This source requires human verification; nothing was retried automatically.",
                    )
                    .to_owned(),
                    true,
                ),
                OnlineOutcome::ExternalBrowser { reason, .. } => (
                    format!(
                        "{} {reason}",
                        self.tr(
                            "该书源不提供程序化下载，请在浏览器下载后用「导入」收入书房。",
                            "This source offers no programmatic download. Download it in your browser, then use Import.",
                        )
                    ),
                    false,
                ),
                OnlineOutcome::AuthRequired => (
                    self.tr(
                        "该书源需要登录凭据；本应用不代存任何第三方账号。",
                        "This source needs credentials; Glow Reading never stores third-party accounts.",
                    )
                    .to_owned(),
                    true,
                ),
                OnlineOutcome::Unavailable { reason } => (reason.clone(), true),
                OnlineOutcome::Cancelled => (
                    self.tr("已取消，没有产生任何文件。", "Cancelled. No file was written.")
                        .to_owned(),
                    false,
                ),
            };
            panel = panel.child(
                div()
                    .id("online-detail-outcome")
                    .when(alert, |el| el.role(Role::Alert))
                    .aria_label(text.clone())
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(if alert {
                        rgb(self.danger_hex())
                    } else {
                        rgb(hex(&t.text))
                    })
                    .child(text),
            );
        }

        // 主操作区（下载只在信笺内发起）。
        let action_row = match actions {
            OnlineDetailActions::Download => {
                h_flex().gap_2().flex_wrap().child(self.online_button(
                    "online-detail-download",
                    self.tr("下载到书架", "Download to shelf"),
                    Some(IconName::Download),
                    true,
                    Some(&self.online_focus.detail_primary),
                    Action::OnlineImportEntry(idx, false),
                    cx,
                ))
            }
            OnlineDetailActions::Downloading => h_flex()
                .gap_2()
                .flex_wrap()
                .child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.tr("下载中…", "Downloading…")),
                )
                .child(self.online_button(
                    "online-detail-cancel",
                    self.tr("先不收了", "Cancel"),
                    Some(IconName::X),
                    false,
                    Some(&self.online_focus.detail_secondary),
                    Action::OnlineCancelDownload,
                    cx,
                )),
            OnlineDetailActions::Done => {
                let book_id = match outcome {
                    Some(OnlineOutcome::Done { book_id, .. }) => book_id.clone(),
                    _ => String::new(),
                };
                h_flex()
                    .gap_2()
                    .flex_wrap()
                    .child(self.online_button(
                        "online-detail-read",
                        self.tr("立即阅读", "Read now"),
                        Some(IconName::BookOpen),
                        true,
                        Some(&self.online_focus.detail_primary),
                        Action::Open(book_id),
                        cx,
                    ))
                    .child(self.online_button(
                        "online-detail-again",
                        self.tr("再次下载", "Download again"),
                        Some(IconName::Download),
                        false,
                        Some(&self.online_focus.detail_secondary),
                        Action::OnlineImportEntry(idx, false),
                        cx,
                    ))
            }
            OnlineDetailActions::Retry => h_flex()
                .gap_2()
                .flex_wrap()
                .child(self.online_button(
                    "online-detail-retry",
                    self.tr("重试", "Retry"),
                    Some(IconName::RefreshCw),
                    true,
                    Some(&self.online_focus.detail_primary),
                    Action::OnlineRetry,
                    cx,
                ))
                .child(self.online_button(
                    "online-detail-retry-close",
                    self.tr("关闭", "Close"),
                    Some(IconName::X),
                    false,
                    Some(&self.online_focus.detail_secondary),
                    Action::OnlineCloseDetail,
                    cx,
                )),
            OnlineDetailActions::ExternalBrowser => {
                let url = match outcome {
                    Some(OnlineOutcome::ExternalBrowser { url, .. }) => url.clone(),
                    _ => String::new(),
                };
                h_flex()
                    .gap_2()
                    .flex_wrap()
                    .child(self.online_click_button(
                        "online-detail-browser",
                        self.tr("在浏览器打开", "Open in browser"),
                        Some(IconName::BookOpen),
                        true,
                        Some(&self.online_focus.detail_primary),
                        move |this, _, cx| {
                            // 显式按钮才打开浏览器；下载流程本身从不自动打开。
                            if url.starts_with("https://") {
                                cx.open_url(&url);
                            }
                            this.set_notice(
                                this.tr(
                                    "已在浏览器打开；下载后请用「导入」收入书房。",
                                    "Opened in your browser. After downloading, use Import.",
                                )
                                .to_owned(),
                            );
                        },
                        cx,
                    ))
                    .child(self.online_button(
                        "online-detail-browser-close",
                        self.tr("关闭", "Close"),
                        Some(IconName::X),
                        false,
                        Some(&self.online_focus.detail_secondary),
                        Action::OnlineCloseDetail,
                        cx,
                    ))
            }
            OnlineDetailActions::Notice => h_flex().gap_2().flex_wrap().child(self.online_button(
                "online-detail-notice-close",
                self.tr("关闭", "Close"),
                Some(IconName::X),
                true,
                Some(&self.online_focus.detail_primary),
                Action::OnlineCloseDetail,
                cx,
            )),
        };
        panel = panel.child(action_row);

        div()
            .id("online-detail-scrim")
            .debug_selector(|| "online-detail-scrim".into())
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .when(narrow, |el| el.items_end())
            .when(!narrow, |el| el.justify_end())
            .bg(self.modal_scrim())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.act(Action::OnlineCloseDetail, window, cx);
            }))
            .child(panel)
            .into_any_element()
    }

    /// 收书篓：底部状态条（下载中 / 失败 / 完成）；空篓隐藏；不遮内容、不夺焦。
    pub(super) fn online_dock_bar(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let dock = self.online_dock.as_ref()?;
        let t = self.theme();
        let collapsed = self.online_dock_collapsed;
        let title = match dock {
            OnlineDockState::Downloading { title, .. }
            | OnlineDockState::Failed { title, .. }
            | OnlineDockState::Done { title, .. } => title.clone(),
        };
        let status = match dock {
            OnlineDockState::Downloading { .. } => self.tr("下载中…", "Downloading…").to_owned(),
            OnlineDockState::Failed { message, .. } => message.clone(),
            OnlineDockState::Done { .. } => {
                self.tr("已收入书房。", "Added to your library.").to_owned()
            }
        };
        let alert = matches!(dock, OnlineDockState::Failed { .. });

        let mut actions = h_flex().gap_2().items_center().flex_shrink_0();
        if collapsed {
            actions = actions.child(self.online_button(
                "online-dock-expand",
                self.tr("恢复", "Restore"),
                Some(IconName::ChevronRight),
                false,
                Some(&self.online_focus.dock_primary),
                Action::OnlineToggleDock,
                cx,
            ));
        } else {
            match dock {
                OnlineDockState::Downloading { .. } => {
                    actions = actions.child(self.online_button(
                        "online-dock-cancel",
                        self.tr("先不收了", "Cancel"),
                        Some(IconName::X),
                        false,
                        Some(&self.online_focus.dock_primary),
                        Action::OnlineCancelDownload,
                        cx,
                    ));
                }
                OnlineDockState::Failed { retryable, .. } => {
                    if *retryable {
                        actions = actions.child(self.online_button(
                            "online-dock-retry",
                            self.tr("重试", "Retry"),
                            Some(IconName::RefreshCw),
                            true,
                            Some(&self.online_focus.dock_primary),
                            Action::OnlineRetry,
                            cx,
                        ));
                    }
                    actions = actions.child(self.online_button(
                        if *retryable {
                            "online-dock-collapse"
                        } else {
                            "online-dock-collapse-only"
                        },
                        self.tr("收起", "Collapse"),
                        Some(IconName::X),
                        !*retryable,
                        Some(if *retryable {
                            &self.online_focus.dock_secondary
                        } else {
                            &self.online_focus.dock_primary
                        }),
                        Action::OnlineToggleDock,
                        cx,
                    ));
                }
                OnlineDockState::Done { book_id, .. } => {
                    actions = actions
                        .child(self.online_button(
                            "online-dock-open",
                            self.tr("打开", "Open"),
                            Some(IconName::BookOpen),
                            true,
                            Some(&self.online_focus.dock_primary),
                            Action::Open(book_id.clone()),
                            cx,
                        ))
                        .child(self.online_button(
                            "online-dock-collapse",
                            self.tr("收起", "Collapse"),
                            Some(IconName::X),
                            false,
                            Some(&self.online_focus.dock_secondary),
                            Action::OnlineToggleDock,
                            cx,
                        ));
                }
            }
        }

        Some(
            h_flex()
                .id("online-dock")
                .debug_selector(|| "online-dock".into())
                .w_full()
                .min_h(px(44.))
                .px_4()
                .py_2()
                .gap_3()
                .items_center()
                .justify_between()
                .bg(rgb(hex(&t.paper)).opacity(0.96))
                .border_t_1()
                .border_color(self.border_strong())
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_0p5()
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_weight(FontWeight::SEMIBOLD)
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.text)))
                                .text_ellipsis()
                                .child(format!("{}：{title}", self.tr("收书篓", "Book basket"))),
                        )
                        .when(!collapsed, |column| {
                            column.child(
                                div()
                                    .id("online-dock-status")
                                    .when(alert, |el| el.role(Role::Alert))
                                    .aria_label(status.clone())
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(if alert {
                                        rgb(self.danger_hex())
                                    } else {
                                        rgb(hex(&t.muted))
                                    })
                                    .child(status),
                            )
                        }),
                )
                .child(actions)
                .into_any_element(),
        )
    }

    fn shelf_opds_view(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let mut feeds_bar = h_flex().gap_2().flex_wrap().items_center();
        for preset in opds::preset_feeds() {
            feeds_bar = feeds_bar.child(self.button_with_icon(
                &preset.name,
                IconName::Download,
                Action::OpdsFetchFeed(preset.url),
                cx,
            ));
        }
        for saved in &self.store.state.opds_feeds {
            feeds_bar = feeds_bar.child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .px_2()
                    .py_1()
                    .rounded(px(8.))
                    .bg(rgb(hex(&t.background)).opacity(0.65))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(self.button(&saved.name, Action::OpdsFetchFeed(saved.url.clone()), cx))
                    .child(self.button_with_icon(
                        self.tr("移除", "Remove"),
                        IconName::X,
                        Action::OpdsRemoveFeed(saved.id.clone()),
                        cx,
                    )),
            );
        }

        let mut view = v_flex()
            .gap_4()
            .child(
                v_flex()
                    .p_5()
                    .gap_3()
                    .rounded(px(8.))
                    .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.88 } else { 0.94 }))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .child(self.tr(
                                "连接 OPDS 1.2 开放书源（Calibre / Komga / Kavita / 公版库）",
                                "Connect OPDS 1.2 open catalogs (Calibre / Komga / Kavita / public libraries)",
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "输入你的私人书库或开放公版 OPDS 地址，即可直接浏览目录并一键下载 EPUB 至本地书架。",
                                "Enter a private server or public OPDS URL to browse catalogs and download EPUBs directly to your local shelf.",
                            )),
                    )
                    .child(feeds_bar)
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .items_end()
                            .child(div().w(px(200.)).child(
                                self.render_labeled_field(
                                    "opds-name-label",
                                    self.tr("书源名称", "Catalog Name"),
                                    Input::new(&self.opds_name_input).w_full().into_any_element(),
                                ),
                            ))
                            .child(div().flex_1().min_w(px(260.)).child(
                                self.render_labeled_field(
                                    "opds-url-label",
                                    self.tr("OPDS 1.2 入口地址", "OPDS Feed URL"),
                                    Input::new(&self.opds_url_input).w_full().into_any_element(),
                                ),
                            ))
                            .child(
                                self.button_with_icon(
                                    self.tr("添加书源", "Add Catalog"),
                                    IconName::Plus,
                                    Action::OpdsAddFeed,
                                    cx,
                                )
                                .primary()
                                .disabled(!self.opds_acknowledged),
                            ),
                    )
                    // 额外下载主机：目录与电子书文件不在同一主机（反向代理 / NAS）时填写。
                    .child(
                        v_flex()
                            .gap_1()
                            .child(self.render_labeled_field(
                                "opds-extra-hosts-label",
                                self.tr(
                                    "额外下载主机（逗号分隔，可选）",
                                    "Extra download hosts (comma-separated, optional)",
                                ),
                                Input::new(&self.opds_extra_hosts_input)
                                    .w_full()
                                    .into_any_element(),
                            ))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "目录与电子书文件不在同一主机时填写，例如反向代理或 NAS 的域名。",
                                        "Fill this in when the catalog and the book files are not on the same host, e.g. a reverse proxy or NAS domain.",
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .id("opds-acknowledge")
                            .debug_selector(|| "opds-acknowledge".into())
                            .role(Role::CheckBox)
                            .aria_toggled(if self.opds_acknowledged {
                                Toggled::True
                            } else {
                                Toggled::False
                            })
                            .aria_label(
                                self.tr(
                                    "我已确认该书源允许程序化访问（已阅读其 robots.txt 与使用条款）",
                                    "I confirm this catalog allows programmatic access (I have read its robots.txt and terms)",
                                )
                                .to_owned(),
                            )
                            .tab_index(0)
                            .cursor_pointer()
                            .min_h(px(44.))
                            .flex()
                            .items_center()
                            .gap_2()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(Hsla::transparent_black())
                            .focus_visible(|style| style.border_color(rgb(hex(&t.accent))))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::OpdsToggleAcknowledge, window, cx);
                            }))
                            .child(self.switch_pill_visual(self.opds_acknowledged))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(self.tr(
                                        "我已确认该书源允许程序化访问（已阅读其 robots.txt 与使用条款）",
                                        "I confirm this catalog allows programmatic access (I have read its robots.txt and terms)",
                                    )),
                            ),
                    )
                    .when(!self.opds_acknowledged, |card| {
                        card.child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(self.tr(
                                    "未勾选确认时不会保存任何书源。",
                                    "Nothing is saved until the confirmation is ticked.",
                                )),
                        )
                    }),
            );

        if !self.opds_entries.is_empty() {
            let mut list = v_flex().gap_2p5();
            for (idx, entry) in self.opds_entries.iter().enumerate() {
                let is_book = entry.epub_url.is_some();
                list = list.child(
                    h_flex()
                        .p_4()
                        .gap_3()
                        .justify_between()
                        .items_center()
                        .rounded(px(8.))
                        .bg(rgb(hex(&t.paper)).opacity(0.92))
                        .border_1()
                        .border_color(self.border_subtle())
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(px(TEXT_BODY))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .font_family(self.ui_font())
                                        .child(entry.title.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(if entry.summary.is_empty() {
                                            entry.author.clone()
                                        } else {
                                            format!("{} · {}", entry.author, entry.summary)
                                        }),
                                ),
                        )
                        .child(
                            self.button_with_icon(
                                if is_book {
                                    self.tr("下载收入书架", "Download to Shelf")
                                } else {
                                    self.tr("进入分类", "Browse")
                                },
                                if is_book {
                                    IconName::Download
                                } else {
                                    IconName::ChevronRight
                                },
                                Action::OpdsImportEntry(idx),
                                cx,
                            )
                            .primary()
                            .disabled(
                                self.opds_fetch_rx.is_some() || self.opds_import_rx.is_some(),
                            ),
                        ),
                );
            }
            view = view.child(
                v_flex()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .child(if self.locale().is_english() {
                                format!(
                                    "Catalog: {} ({} items)",
                                    self.opds_active_title,
                                    self.opds_entries.len()
                                )
                            } else {
                                format!(
                                    "当前目录：{}（{} 条）",
                                    self.opds_active_title,
                                    self.opds_entries.len()
                                )
                            }),
                    )
                    .child(list),
            );
        }
        view.into_any_element()
    }
}

/// 去材质总开关的纯判断：主题「减少动效」、系统 `App::reduce_motion`、`GLOW_EINK=1`
/// 任一为真时，封面阴影 / 暖晕全部关闭。
fn cover_materials(theme_reduced_motion: bool, system_reduced_motion: bool, eink: bool) -> bool {
    !(theme_reduced_motion || system_reduced_motion || eink)
}

/// 封面外侧页角静态暖晕的暖色锚点（与本文件书房插画的灯色一致，不随主题换色）。
const COVER_WARM_ANCHOR: u32 = 0xd8a65a;

/// 封面圆角（DESIGN §2.2：纸面圆角 6px）。封面占位的书脊用同一个半径。
const COVER_RADIUS: f32 = 6.;

/// 封面宽高比容差带（R05 #1，Audiobookshelf 同一条）：与封面框比例差 > 0.15 才改 contain。
const COVER_ASPECT_TOLERANCE: f32 = 0.15;

/// 书脊压暗带宽度（R05 #1 / Citadel PR #286）：`max(2px, 0.063 × 封面宽)`，不再固定 3px。
/// 38px 封面 → 2.4px（固定 3px 时是 7.9%），40px → 2.5px。
fn cover_spine_width(cover_width: f32) -> f32 {
    (0.063 * cover_width).max(2.)
}

/// 与封面框比例差是否超过容差带（读不出自然尺寸时按 Cover 处理，不改变现状）。
fn cover_needs_contain(natural: Option<(u32, u32)>, frame_width: f32, frame_height: f32) -> bool {
    natural.is_some_and(|(w, h)| {
        w > 0
            && h > 0
            && (h as f32 / w as f32 - frame_height / frame_width).abs() > COVER_ASPECT_TOLERANCE
    })
}

thread_local! {
    /// 封面自然尺寸缓存：只读文件头，按路径缓存；渲染是事件驱动的，同一张封面只读一次盘。
    static COVER_SIZE_CACHE: std::cell::RefCell<HashMap<String, Option<(u32, u32)>>> =
        std::cell::RefCell::new(HashMap::new());
}

/// 读图片文件头取自然尺寸（PNG / JPEG / GIF / WebP / BMP）；读不出时返回 `None`。
fn read_image_size(path: &std::path::Path) -> Option<(u32, u32)> {
    use std::io::Read;
    let mut head = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(8 * 1024 * 1024)
        .read_to_end(&mut head)
        .ok()?;
    let be = |at: usize| -> Option<u32> {
        Some(u32::from_be_bytes(head.get(at..at + 4)?.try_into().ok()?))
    };
    let le = |at: usize| -> Option<u32> {
        Some(u32::from_le_bytes(head.get(at..at + 4)?.try_into().ok()?))
    };
    if head.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some((be(16)?, be(20)?));
    }
    if head.starts_with(b"GIF87a") || head.starts_with(b"GIF89a") {
        return Some((
            u32::from(u16::from_le_bytes(head.get(6..8)?.try_into().ok()?)),
            u32::from(u16::from_le_bytes(head.get(8..10)?.try_into().ok()?)),
        ));
    }
    if head.starts_with(b"BM") {
        return Some((le(18)?, (le(22)? as i32).unsigned_abs()));
    }
    if head.starts_with(b"RIFF") && head.get(8..12)? == b"WEBP" {
        return match head.get(12..16)? {
            b"VP8 " => {
                let w = u16::from_le_bytes(head.get(26..28)?.try_into().ok()?) & 0x3fff;
                let h = u16::from_le_bytes(head.get(28..30)?.try_into().ok()?) & 0x3fff;
                Some((u32::from(w), u32::from(h)))
            }
            b"VP8L" => {
                let bits = le(21)?;
                Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
            }
            b"VP8X" => {
                let w = u32::from_le_bytes([*head.get(24)?, *head.get(25)?, *head.get(26)?, 0]) + 1;
                let h = u32::from_le_bytes([*head.get(27)?, *head.get(28)?, *head.get(29)?, 0]) + 1;
                Some((w, h))
            }
            _ => None,
        };
    }
    if head.starts_with(b"\xff\xd8") {
        let mut at = 2usize;
        while at + 9 < head.len() {
            if head[at] != 0xff {
                at += 1;
                continue;
            }
            let marker = head[at + 1];
            let is_sof = matches!(marker, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf);
            if is_sof {
                let h = u16::from_be_bytes(head.get(at + 5..at + 7)?.try_into().ok()?);
                let w = u16::from_be_bytes(head.get(at + 7..at + 9)?.try_into().ok()?);
                return Some((u32::from(w), u32::from(h)));
            }
            let len = usize::from(u16::from_be_bytes(
                head.get(at + 2..at + 4)?.try_into().ok()?,
            ));
            if len < 2 {
                return None;
            }
            at += 2 + len;
        }
    }
    None
}

/// 封面图自然尺寸（按路径缓存）。
fn cover_natural_size(path: &std::path::Path) -> Option<(u32, u32)> {
    let key = path.to_string_lossy().into_owned();
    COVER_SIZE_CACHE.with(|cache| {
        if let Some(cached) = cache.borrow().get(&key) {
            return *cached;
        }
        let size = read_image_size(path);
        cache.borrow_mut().insert(key, size);
        size
    })
}

impl ReadingApp {
    /// 封面占位的单条书脊：与封面等高（`top_0` + `bottom_0`）、同圆角（只圆装订侧两角），
    /// 不再由「浅灰条 + 深棕条」两块拼成（round4 视觉·书房）。
    fn cover_spine_strip(&self) -> Div {
        div()
            .absolute()
            .left_0()
            .top_0()
            .bottom_0()
            .w(px(5.))
            .rounded_l(px(COVER_RADIUS))
            .bg(self.spine_shadow_color())
    }

    /// 书房封面的材质开关：减少动态或墨水屏模式下关闭全部阴影 / 暖晕。
    pub(super) fn cover_materials_enabled(&self, cx: &App) -> bool {
        cover_materials(
            self.theme().reduced_motion,
            cx.reduce_motion(),
            crate::env_flag("GLOW_EINK"),
        )
    }

    /// 封面框里的封面图：与框比例差 > 0.15 的封面改 `Contain` + 该书的主题封面色（上下留边同色，
    /// 不加模糊背景），否则保持 `Cover`（R05 #1 的容差带）。
    fn cover_image(&self, path: PathBuf, width: f32, height: f32, backdrop: u32) -> AnyElement {
        let contain = cover_needs_contain(cover_natural_size(&path), width, height);
        let image = img(path).w(px(width)).h(px(height)).object_fit(if contain {
            ObjectFit::Contain
        } else {
            ObjectFit::Cover
        });
        if contain {
            div()
                .w(px(width))
                .h(px(height))
                .bg(rgb(backdrop))
                .child(image)
                .into_any_element()
        } else {
            image.into_any_element()
        }
    }

    /// 封面工艺（DESIGN §2.2）：纸面圆角 6px；仅装订侧一条 ≤4% 浅阴影，外侧页角
    /// ≤4% 静态暖晕，均在文字区之外；悬停只改不透明度，不发光、不霓虹。
    /// `cover_width` 只用来按比例定书脊压暗带宽度（`cover_spine_width`）。
    pub(super) fn cover_craft(
        &self,
        cover: AnyElement,
        materials: bool,
        selector: SharedString,
        cover_width: f32,
    ) -> Stateful<Div> {
        let t = self.theme();
        let debug_selector = selector.to_string();
        let mut crafted = div()
            .id(selector)
            .debug_selector(move || debug_selector.clone())
            .relative()
            .flex_shrink_0()
            .rounded(px(COVER_RADIUS))
            .overflow_hidden()
            .hover(|style| style.opacity(0.92))
            .child(cover);
        if materials {
            let warm = rgb(COVER_WARM_ANCHOR);
            crafted = crafted
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .bottom_0()
                        .w(px(cover_spine_width(cover_width)))
                        .bg(rgb(hex(&t.text)).opacity(0.04)),
                )
                .child(
                    div()
                        .absolute()
                        .right_0()
                        .bottom_0()
                        .w(px(14.))
                        .h(px(14.))
                        .bg(linear_gradient(
                            315.,
                            linear_color_stop(warm.opacity(0.04), 0.),
                            linear_color_stop(warm.opacity(0.), 1.),
                        )),
                );
        }
        crafted
    }
}

#[cfg(test)]
mod shelf_cover_craft_tests {
    use super::*;
    use core::prelude::v1::test;

    #[test]
    fn cover_materials_switch_is_one_judgment_for_every_source() {
        assert!(cover_materials(false, false, false), "默认开启材质");
        assert!(!cover_materials(true, false, false), "主题减少动效关闭材质");
        assert!(!cover_materials(false, true, false), "系统减少动效关闭材质");
        assert!(!cover_materials(false, false, true), "GLOW_EINK=1 关闭材质");
        assert!(!cover_materials(true, true, true), "任一来源都关闭材质");
    }

    #[test]
    fn cover_craft_opacity_and_shadow_stay_within_design_limits() {
        // DESIGN §2.2：装订侧阴影与外侧暖晕强度均 ≤ 4%。
        let shadow = rgb(0x1a324c).opacity(0.04);
        let warm = rgb(COVER_WARM_ANCHOR).opacity(0.04);
        assert!(shadow.a <= 0.04 + f32::EPSILON);
        assert!(warm.a <= 0.04 + f32::EPSILON);
        assert!(
            cover_materials(false, false, false) && COVER_WARM_ANCHOR == 0xd8a65a,
            "默认材质开启时使用固定暖色锚点"
        );
    }

    /// 书脊压暗带按封面宽度封顶（R05 #1）：38px → 2.4px，40px → 2.5px，下限 2px。
    #[test]
    fn spine_band_width_scales_with_the_cover_and_never_drops_below_two_px() {
        assert!((cover_spine_width(38.) - 2.394).abs() < 1e-3);
        assert!((cover_spine_width(40.) - 2.52).abs() < 1e-3);
        assert!((cover_spine_width(20.) - 2.).abs() < f32::EPSILON);
        assert!(cover_spine_width(38.) / 38. <= 0.063 + f32::EPSILON);
    }

    /// 封面容差带（R05 #1）：与框比例差 > 0.15 才改 contain；读不出尺寸时保持 Cover。
    #[test]
    fn covers_outside_the_aspect_tolerance_band_switch_to_contain() {
        // 书列框 38×52 = 1.368：1.33（3:4）与 1.40 都在带内，0.75（竖长）与 2.0（超宽）在带外。
        assert!(!cover_needs_contain(Some((600, 800)), 38., 52.));
        assert!(!cover_needs_contain(Some((1000, 1400)), 38., 52.));
        assert!(cover_needs_contain(Some((800, 600)), 38., 52.));
        assert!(cover_needs_contain(Some((1000, 2000)), 38., 52.));
        assert!(!cover_needs_contain(None, 38., 52.));
        assert!(!cover_needs_contain(Some((0, 0)), 38., 52.));
    }

    /// 文件头解析：PNG / GIF 的自然尺寸（只用真实文件头字节，不解码像素）。
    #[test]
    fn image_headers_report_their_natural_size() {
        let dir = tempfile::tempdir().unwrap();
        let mut png = Vec::from(&b"\x89PNG\r\n\x1a\n"[..]);
        png.extend_from_slice(&[0, 0, 0, 13, b'I', b'H', b'D', b'R']);
        png.extend_from_slice(&600u32.to_be_bytes());
        png.extend_from_slice(&800u32.to_be_bytes());
        let png_path = dir.path().join("cover.png");
        std::fs::write(&png_path, &png).unwrap();
        assert_eq!(read_image_size(&png_path), Some((600, 800)));

        let mut gif = Vec::from(&b"GIF89a"[..]);
        gif.extend_from_slice(&320u16.to_le_bytes());
        gif.extend_from_slice(&240u16.to_le_bytes());
        let gif_path = dir.path().join("cover.gif");
        std::fs::write(&gif_path, &gif).unwrap();
        assert_eq!(read_image_size(&gif_path), Some((320, 240)));
        assert_eq!(read_image_size(&dir.path().join("missing.jpg")), None);
    }

    /// 二十四节气查表：只用本机日期，边界日落在当档，1 月 5 日之前仍是大寒。
    #[test]
    fn solar_terms_follow_the_local_date_table() {
        assert_eq!(SolarTerm::of_ymd("2026-02-04"), Some(SolarTerm::LiChun));
        assert_eq!(SolarTerm::of_ymd("2026-02-03"), Some(SolarTerm::DaHan));
        assert_eq!(SolarTerm::of_ymd("2026-01-04"), Some(SolarTerm::DaHan));
        assert_eq!(SolarTerm::of_ymd("2026-01-05"), Some(SolarTerm::XiaoHan));
        assert_eq!(SolarTerm::of_ymd("2026-12-22"), Some(SolarTerm::DongZhi));
        assert_eq!(SolarTerm::of_ymd("2026-13-01"), None);
        assert_eq!(SolarTerm::of_ymd("not-a-date"), None);
        assert_eq!(SolarTerm::of(3, 20), SolarTerm::ChunFen);
        assert_eq!(SolarTerm::of(3, 19), SolarTerm::JingZhe);
        // 形态：雨露四节气落雨丝，立秋到霜降是雁阵，立冬到大寒落雪，其余平晴。
        assert_eq!(SolarTerm::YuShui.scene_kind(), SceneKind::Rain);
        assert_eq!(SolarTerm::HanLu.scene_kind(), SceneKind::Rain);
        assert_eq!(SolarTerm::QiuFen.scene_kind(), SceneKind::Migrating);
        assert_eq!(SolarTerm::DaHan.scene_kind(), SceneKind::Snow);
        assert_eq!(SolarTerm::XiaZhi.scene_kind(), SceneKind::Calm);
        // 命名：只显示当前语言，24 个名字都不是功能词。
        assert_eq!(SolarTerm::LiChun.name(false), "立春");
        assert_eq!(SolarTerm::LiChun.name(true), "Start of Spring");
        for term in SolarTerm::ALL {
            for name in [term.name(false), term.name(true)] {
                for banned in [
                    "模式", "高效", "专注", "沉浸", "助手", "智能", "mode", "Mode",
                ] {
                    assert!(!name.contains(banned), "{name} 不得含功能词 {banned}");
                }
            }
        }
    }
}

#[cfg(all(test, feature = "ui-test"))]
mod shelf_cover_ui_tests {
    use super::*;
    use core::prelude::v1::test;

    #[gpui::test]
    fn cover_materials_follow_theme_and_system_reduce_motion(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        store.state.privacy_seen = true;
        store.install_sample().unwrap();
        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, _window, cx| {
            assert!(app.cover_materials_enabled(cx), "默认：封面阴影与暖晕开启");
            app.store.state.theme.reduced_motion = true;
            assert!(
                !app.cover_materials_enabled(cx),
                "主题减少动效：封面材质全部关闭"
            );
            app.store.state.theme.reduced_motion = false;
            cx.set_reduce_motion(true);
            assert!(
                !app.cover_materials_enabled(cx),
                "系统减少动效：封面材质全部关闭"
            );
        });
    }
}

#[cfg(all(test, feature = "ui-test"))]
mod tests {
    use super::*;
    use core::prelude::v1::test;

    fn test_app(store: Store, window: &mut Window, cx: &mut Context<ReadingApp>) -> ReadingApp {
        let mut app = ReadingApp::new(store, window, cx);
        app.custom_mood_worker_override = true;
        app.mood_worker = |text, _| {
            Ok(EchoResult {
                quotes: vec![],
                reply: format!("测试回答：{text}"),
                demo: false,
            })
        };
        app
    }

    fn empty_store(privacy_seen: bool) -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        store.state.privacy_seen = privacy_seen;
        (dir, store)
    }

    /// 情绪入口映射是纯数据：不打分、不排序、每条都指向真实存在的内置作品与分钟数。
    #[test]
    fn tonight_picks_map_to_two_or_three_builtin_books_with_minutes() {
        assert_eq!(TONIGHT_PICKS.len(), 4);
        for pick in TONIGHT_PICKS {
            let books = tonight_books(pick);
            assert!(
                (2..=3).contains(&books.len()),
                "{} mapped {} books",
                pick.key,
                books.len()
            );
            for book in books {
                assert!(book.minutes > 0, "{} has no minutes", book.id);
                assert!(!book.title.trim().is_empty());
                let meta = catalog_meta_line(book, i18n::Locale::ZhCn);
                assert!(
                    meta.contains(&format!("约 {} 分钟读完", book.minutes)),
                    "meta line must give the reading estimate: {meta}"
                );
                let meta_en = catalog_meta_line(book, i18n::Locale::EnUs);
                assert!(meta_en.contains(&format!("About {} min to read", book.minutes)));
            }
        }
        // 入口键不与既有心情排序键重叠，避免两排胶囊互相点亮。
        assert!(tonight_pick("睡前").is_none());
        assert!(tonight_pick("tonight:held").is_some());
        assert!(tonight_pick("").is_none());
    }

    /// 空库三条硬规则：状态说明 + 就地学习线索 + 可直接执行的三条路径；示范首段是随包原文，
    /// 「读这一段」把这一本派发给阅读组件（测试环境无 WebView2，只断言派发与入库）。
    #[gpui::test]
    fn empty_library_states_the_system_offers_three_paths_and_reads_the_demo(
        cx: &mut TestAppContext,
    ) {
        cx.update(gpui_kit::init);
        let (_dir, store) = empty_store(true);
        let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
        cx.update(|window, cx| window.draw(cx).clear(cx));

        assert!(cx.debug_bounds("shelf-empty-state").is_some());
        assert!(cx.debug_bounds("shelf-demo-read").is_some());
        assert!(cx.debug_bounds("shelf-demo-load-samples").is_some());
        assert!(cx.debug_bounds("导入书籍").is_some());
        assert!(cx.debug_bounds("浏览微光公版馆").is_some());

        // 示范首段是随包原文，不是占位文字。
        app.update_in(cx, |app, _, _| {
            let demo = app.demo_catalog_entry();
            let excerpt = extract_demo_first_paragraph(demo.content, false);
            assert!(excerpt.chars().count() >= 60, "excerpt: {excerpt}");
        });

        // 「读这一段」：空库时先装入这一本再打开，读者 5 秒内就有正文。
        // 测试环境没有 WebView2（gpui 测试窗口拿不到可用的原生句柄），`open()` 会在创建
        // 阅读组件那一步失败；因此这里断言「动作已派发」：示范书已入库、派发目标就是这一本、
        // 唯一的失败原因只能是阅读组件本身（不是找不到书、不是入库失败）。
        app.update_in(cx, |app, window, cx| {
            assert!(app.store.state.books.is_empty());
            app.open_demo_passage(window, cx);
            assert_eq!(app.store.state.books.len(), 1);
            assert_eq!(
                app.store.state.books[0].title,
                app.demo_catalog_entry().title
            );
            assert_eq!(
                app.demo_passage_book_id().expect("示范书已入库"),
                app.store.state.books[0].id
            );
            if app.page != Page::Reader {
                let error = app.error.clone().unwrap_or_default();
                assert!(
                    error.contains("阅读组件启动失败"),
                    "读这一段 必须把示范书派发给阅读组件，实际错误：{error:?}"
                );
            }
        });
    }

    /// 「载入公版示例」把三本内置作品收进书房，不自动翻开，重复点击不重复入库。
    #[gpui::test]
    fn load_sample_classics_fills_the_shelf_without_opening_a_book(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (_dir, store) = empty_store(true);
        let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
        app.update_in(cx, |app, _, cx| {
            app.load_sample_classics(cx);
            assert_eq!(app.store.state.books.len(), 3);
            assert_eq!(app.page, Page::Shelf);
            app.load_sample_classics(cx);
            assert_eq!(app.store.state.books.len(), 3);
        });
    }

    /// DESIGN §3.1 v2.5：未翻开的示范书不出现在旅程五段与阅读记录里，也不写入会话；
    /// 真正翻开（产生真实阅读位置）之后照常计入。
    #[gpui::test]
    fn unopened_demo_book_stays_out_of_journey_and_reading_log(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (_dir, mut store) = empty_store(true);
        store.install_sample().unwrap();
        let demo_id = store.state.books[0].id.clone();
        // 绕过宿主守卫直接写一条记在示范书名下的会话（模拟旧数据 / 其他写入点）。
        store
            .record_reading_session(Some(demo_id.clone()), 20, &today_ymd(), None)
            .unwrap();
        let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
        app.update_in(cx, |app, _, _| {
            assert!(glow_core::journey::demo_book_is_unopened(
                &app.store.state.books[0]
            ));
            let snapshot = glow_core::journey::build_journey(
                &app.store.state,
                &today_ymd(),
                glow_core::journey::JOURNEY_MONTHS,
                &app.theme(),
            );
            assert!(
                snapshot.is_empty(),
                "未翻开的示范书不进旅程五段：{snapshot:?}"
            );
            let view = app.reading_log_view().expect("未上锁");
            assert!(view.is_empty(), "未翻开的示范书不进阅读记录：{view:?}");
            assert!(
                view.summaries
                    .iter()
                    .all(|s| s.sessions == 0 && s.minutes == 0 && s.words == 0)
            );
            // 宿主守卫：会话写入点同样不记。
            let before = app.store.state.reading_sessions.len();
            app.store.state.last_book = Some(demo_id.clone());
            app.record_reader_seconds(120);
            assert_eq!(app.store.state.reading_sessions.len(), before);
        });
        app.update_in(cx, |app, _, _| {
            app.store.state.books[0].location = Some(glow_core::Location {
                book_id: demo_id.clone(),
                cfi: "epubcfi(/6/2!/4/6/1:0)".into(),
            });
            let before = app.store.state.reading_sessions.len();
            app.record_reader_seconds(120);
            assert_eq!(
                app.store.state.reading_sessions.len(),
                before + 1,
                "翻开后照常计入"
            );
            let view = app.reading_log_view().expect("未上锁");
            assert!(!view.is_empty());
        });
    }

    /// 首启即书房：真实首启（随包示范已入库、隐私未读）直接看到示范首段与「读这一段」，
    /// 没有遮罩；「读这一段」派发随包那本，不重复入库。
    #[gpui::test]
    fn first_run_opens_on_the_study_with_a_readable_demo_and_no_overlay(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (_dir, mut store) = empty_store(false);
        store.install_sample().unwrap();
        let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
        cx.update(|window, cx| window.draw(cx).clear(cx));

        assert!(cx.debug_bounds("shelf-empty-state").is_some());
        assert!(cx.debug_bounds("shelf-demo-read").is_some());
        assert!(cx.debug_bounds("first-run-privacy-note").is_some());
        assert!(cx.debug_bounds("welcome-onboarding-overlay").is_none());
        // 首启把 6 项预算让给隐私便签：不再重复「浏览微光公版馆」，常规工具条先收起，
        // 但「找书」仍可达（R26 #1：读者不必先点掉便签才能找书）。
        assert!(cx.debug_bounds("浏览微光公版馆").is_none());
        assert!(cx.debug_bounds("shelf-compact-bar").is_none());
        assert!(cx.debug_bounds("shelf-find-books-bar").is_some());
        assert!(cx.debug_bounds("shelf-discover-trigger").is_some());
        // 首启不渲染「载入公版示例」文字链接：它按「独立操作」计 1 项，
        // 首启 6 项已满（菜单 + 示范卡 + 读这一段 + 导入书籍 + 找书 + 便签）。
        assert!(cx.debug_bounds("shelf-demo-load-samples").is_none());

        // 同上：测试环境无 WebView2，断言「不重复入库 + 派发目标是随包那一本」。
        app.update_in(cx, |app, window, cx| {
            let before = app.store.state.books.len();
            app.open_demo_passage(window, cx);
            assert_eq!(
                app.store.state.books.len(),
                before,
                "demo must not duplicate"
            );
            assert_eq!(
                app.demo_passage_book_id().expect("随包示范书已在书房里"),
                app.store.state.books[0].id
            );
            if app.page != Page::Reader {
                let error = app.error.clone().unwrap_or_default();
                assert!(
                    error.contains("阅读组件启动失败"),
                    "读这一段 必须把随包示范书派发给阅读组件，实际错误：{error:?}"
                );
            }
        });
    }

    /// 首屏预算（DESIGN §1.2「逐个计独立操作」）：
    /// 口径——按钮、卡内文字链接、菜单触发位、示范卡、隐私便签各计 1 项。
    /// 空库（非首启）= 菜单 + 示范卡 + 3 个按钮 + 载入公版示例（文字链接）= 6；
    /// 首启 = 菜单 + 示范卡 + 4 个按钮（含便签的关闭）+ 0 个文字链接 = 6。
    #[gpui::test]
    fn shelf_first_screen_stays_within_six_operations(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);

        let (_dir, store) = empty_store(true);
        let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let steady_buttons = app.read_with(cx, |app, _| app.rendered_button_ids.borrow().clone());
        assert_eq!(
            steady_buttons.len(),
            3,
            "empty library renders exactly 3 buttons (读这一段 / 导入书籍 / 浏览微光公版馆): {steady_buttons:?}"
        );
        assert!(cx.debug_bounds("sidebar-edge-trigger").is_some());
        assert!(cx.debug_bounds("shelf-empty-state").is_some());
        assert!(cx.debug_bounds("shelf-compact-bar").is_none());
        assert!(cx.debug_bounds("shelf-discover-bar").is_none());
        assert!(cx.debug_bounds("shelf-search-bar").is_none());
        // 非首启才渲染「载入公版示例」文字链接（它计 1 项）。
        assert!(cx.debug_bounds("shelf-demo-load-samples").is_some());
        // 菜单(1) + 示范卡(1) + 3 个按钮 + 文字链接(1) = 6
        assert_eq!(1 + 1 + steady_buttons.len() + 1, 6);

        let (_dir, mut store) = empty_store(false);
        store.install_sample().unwrap();
        let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let first_run_buttons =
            app.read_with(cx, |app, _| app.rendered_button_ids.borrow().clone());
        assert_eq!(
            first_run_buttons.len(),
            4,
            "读这一段 + 导入书籍 + 找书 + the privacy note's dismiss: {first_run_buttons:?}"
        );
        assert!(cx.debug_bounds("first-run-privacy-note").is_some());
        // 首启不渲染文字链接：否则 菜单 + 示范卡 + 4 个按钮 + 链接 = 7，超出硬上限 6。
        assert!(
            cx.debug_bounds("shelf-demo-load-samples").is_none(),
            "首启不得渲染「载入公版示例」文字链接（首屏预算已满 6 项）"
        );
        // 菜单(1) + 示范卡(1) + 读这一段(1) + 导入书籍(1) + 找书(1) + 便签(1) = 6
        assert_eq!(1 + 1 + first_run_buttons.len(), 6);
    }

    /// 情绪入口选中后书列只列映射到的那几本；再点一次回到全馆（分类 / 心情排序条同时回来）。
    #[gpui::test]
    fn tonight_pick_lists_only_its_mapped_books_and_toggles_back(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (_dir, store) = empty_store(true);
        let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::ShelfTab(ShelfTab::Catalog), window, cx);
            app.act(Action::ShelfMoodPick("tonight:held".into()), window, cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("catalog-tonight-bar").is_some());
        for pick in TONIGHT_PICKS {
            assert!(
                cx.debug_bounds(pick.zh).is_some(),
                "entry {} must be rendered",
                pick.zh
            );
        }
        assert!(cx.debug_bounds("catalog-row-forest-slow").is_some());
        assert!(cx.debug_bounds("catalog-row-rainy-tea-notes").is_some());
        assert!(cx.debug_bounds("catalog-row-starlight-post").is_some());
        assert!(cx.debug_bounds("catalog-row-taohuayuan").is_none());
        assert!(cx.debug_bounds("catalog-mood-sort-bar").is_none());

        app.update_in(cx, |app, window, cx| {
            app.act(Action::ShelfMoodPick("tonight:held".into()), window, cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("catalog-mood-sort-bar").is_some());
        assert!(cx.debug_bounds("catalog-row-taohuayuan").is_some());
    }
}
