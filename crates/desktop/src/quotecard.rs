use anyhow::{Context, Result, ensure};
use cosmic_text::{
    Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, SwashCache, Weight, Wrap, fontdb,
};
use std::{
    path::Path,
    sync::{Mutex, OnceLock},
};

const WIDTH: usize = 960;
/// 画布最大高度（长摘录 / 长完读信）。
const HEIGHT: usize = 1240;
/// 短摘录（正文 ≤ `SHORT_EXCERPT_MAX_LINES` 行）的画布高度：固定画布 + 居中在短内容下
/// 会在页眉→引号、批注→出处各留一段约 215px 的空洞，画布随内容收缩即可消掉。
const SHORT_HEIGHT: usize = 960;
/// 判定为短摘录的正文行数上限。
const SHORT_EXCERPT_MAX_LINES: usize = 3;

// ── 版式纪律（DESIGN.md §2.3 版心与行长；clreq 行首行尾禁则与中西文间距）──

/// 光学安全边距：任何文字墨迹都不得越过这条线（@960 宽）。
const SAFE_MARGIN_X: i32 = 72;
/// 垂直方向的光学安全边距：与 `SAFE_MARGIN_X` 同为 72px，参数化的版式闸门
/// `ensure_safe_area_in` 只收一个边距参数，故此常量暂时只作文档用途。
#[allow(dead_code)]
const SAFE_MARGIN_Y: i32 = 72;

/// 中文正文与标题的最大行长（clreq 横排上限 48 字；书摘卡取更克制的 26 字）。
const MAX_CJK_CHARS_PER_LINE: usize = 26;

/// 拟合/断行的显式迭代上限：二分搜索最多 64 步（覆盖 2^64 个断点），
/// 缩字号最多 64 步（每次 2px）。触顶即退化为已算出的安全值，绝不无界循环。
const BREAK_SEARCH_STEPS: usize = 64;
const FIT_SHRINK_STEPS: usize = 64;

/// 中西文之间插入的 1/4 字宽间隙（clreq；对应 CSS `text-autospace: normal`）。
const CJK_LATIN_GAP_EM: f32 = 0.25;

/// 多行正文行高（中文正文落在 clreq 1.5–2.0 区间内）。
const MULTILINE_HEIGHT_RATIO: f32 = 1.6;
/// 单行标签行高。
const SINGLE_LINE_HEIGHT_RATIO: f32 = 1.18;

/// 统一省略号：截断与原文省略一律写作 `……`。
const ELLIPSIS: &str = "……";

/// 行首禁则：这些标点不得出现在一行的开头。
const LINE_START_FORBIDDEN: &[char] = &[
    '。', '，', '、', '；', '：', '？', '！', '）', '」', '』', '”', '’', '》', '〉', '】', '｝',
    '…', '—', '·', ',', '.', ';', ':', '?', '!', ')', ']', '}',
];

/// 行尾禁则：这些标点不得出现在一行的末尾。
const LINE_END_FORBIDDEN: &[char] = &['「', '『', '“', '‘', '《', '〈', '【', '｛', '(', '[', '{'];

/// 对比度门槛（DESIGN.md §2.2）：正文 AAA，辅助信息 AA。
const BODY_CONTRAST_MIN: f32 = 7.0;
const AUX_CONTRAST_MIN: f32 = 4.5;
/// 必要图形（票根印章）对纸面的对比度门槛（DESIGN.md §2.2「必要图形 ≥ 3:1」）。
const GRAPHIC_CONTRAST_MIN: f32 = 3.0;

/// 书摘卡正文起始字号：DESIGN.md §2.3 正文 16–32px 区间的上限，
/// 672px 版心下约 21 个全角字一行（clreq 横排建议 24–48 字，书摘卡取更克制的一档）。
const BODY_MAX_FONT_PX: i32 = 32;
const BODY_MIN_FONT_PX: i32 = 20;

/// 页眉胶囊的几何：装饰圆点 + 文字左缩进 34px，文字右侧留白 24px。
/// 胶囊宽度按实测文字宽度取值，不再是固定 300/216px 的空胶囊。
const PILL_TEXT_INSET: i32 = 34;
const PILL_TRAILING_PAD: i32 = 24;
const PILL_HEIGHT: i32 = 36;

/// 票根撕线与票根下半部分的垂直节奏（撕线 → 印章下沿 150px → 卡片下缘再留 66px）。
const TICKET_TEAR_GAP: i32 = 48;
const TICKET_STUB_OFFSET: i32 = 42;
const TICKET_SEAL_SIZE: i32 = 102;
const TICKET_BOTTOM_PAD: i32 = 66;
/// 撕线到印章下沿的高度（票根下半部分：撕线 → 票根区 42px → 印章上沿再让 6px → 印章 102px）。
const TICKET_STUB_H: i32 = TICKET_STUB_OFFSET + 6 + TICKET_SEAL_SIZE;
/// 印章填色不透明度（与书摘卡页脚徽标一致）。
const TICKET_SEAL_ALPHA: f32 = 0.92;
/// 票根画布的外边距（与顶部 `cy` 对称）。
const TICKET_OUTER_MARGIN: i32 = 92;
/// 撕线位置的最小值：保证极短完读信时票根仍有最小高度（600px）。
const TICKET_MIN_TEAR_OFFSET: i32 = 300;

/// 汉字、假名与全角标点：与西文/数字相邻时需要 1/4 字宽间隙。
fn is_cjk_wide(c: char) -> bool {
    matches!(
        c as u32,
        0x1100..=0x115F
            | 0x2E80..=0x303E
            | 0x3041..=0x33FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xA000..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE30..=0xFE4F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6
    )
}

/// 西文字母与数字：两侧与汉字相邻时需要 1/4 字宽间隙。
fn is_latin_or_digit(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c as u32, 0x00C0..=0x024F)
}

/// 同一词内的字符：不允许在两者之间断行（避免把西文单词劈成两半）。
fn is_word_char(c: char) -> bool {
    !is_cjk_wide(c)
        && (c.is_alphanumeric() || matches!(c, '\'' | '-' | '.' | '_' | '/' | '@' | '&'))
}

fn needs_cjk_latin_gap(a: char, b: char) -> bool {
    (is_cjk_wide(a) && is_latin_or_digit(b)) || (is_latin_or_digit(a) && is_cjk_wide(b))
}

/// 断行合法性：遵守行首/行尾禁则，且不拆开西文单词与 `……`。
fn can_break_between(a: char, b: char) -> bool {
    if LINE_START_FORBIDDEN.contains(&b) || LINE_END_FORBIDDEN.contains(&a) {
        return false;
    }
    if a == '…' && b == '…' {
        return false;
    }
    if a.is_whitespace() && b.is_whitespace() {
        return false;
    }
    if is_word_char(a) && is_word_char(b) {
        return false;
    }
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuoteCardStyle {
    /// Inherit the active reading space (including custom light/dark themes).
    Active,
    Sky,
    Paper,
    Totoro,
    Spirited,
    Howl,
    Kiki,
    Night,
    Lantern,
    Prism,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuoteCardPalette {
    pub bg_hex: u32,
    pub paper_hex: u32,
    pub text_hex: u32,
    pub muted_hex: u32,
    pub accent_hex: u32,
    pub border_hex: u32,
    pub note_bg_hex: u32,
    pub is_dark: bool,
    pub space_name_zh: String,
    pub space_name_en: String,
}

impl QuoteCardPalette {
    pub fn from_theme(theme: &glow_core::Theme) -> Self {
        let bg_hex = glow_core::theme::color(&theme.background).unwrap_or(0xdcebf8);
        let paper_hex = glow_core::theme::color(&theme.paper).unwrap_or(0xf8fcff);
        let text_hex = glow_core::theme::color(&theme.text).unwrap_or(0x1a324c);
        let muted_hex = glow_core::theme::color(&theme.muted).unwrap_or(0x425f7d);
        let accent_hex = glow_core::theme::color(&theme.accent).unwrap_or(0x1f66a6);
        let is_dark = glow_core::theme::is_dark_hex(&theme.paper);
        let border_hex =
            glow_core::theme::blend_over(accent_hex, if is_dark { 0.42 } else { 0.34 }, paper_hex);
        let note_bg_hex =
            glow_core::theme::blend_over(bg_hex, if is_dark { 0.45 } else { 0.52 }, paper_hex);
        let space_name_zh = theme.name.clone();
        let space_name_en = match theme.id.as_str() {
            "forest" => "Sunlit Study".into(),
            "paper" => "Morning Paper".into(),
            "totoro" => "Camphor Shade".into(),
            "spirited" => "Evening Tide".into(),
            "howl" => "Meadow Breeze".into(),
            "kiki" => "Harbor Bakery".into(),
            "night" => "Night Lamp".into(),
            "lantern" => "Lantern Alley".into(),
            "prism" => "Moonlit Slate".into(),
            _ => theme.name.clone(),
        };
        Self {
            bg_hex,
            paper_hex,
            text_hex,
            muted_hex,
            accent_hex,
            border_hex,
            note_bg_hex,
            is_dark,
            space_name_zh,
            space_name_en,
        }
    }

    pub fn from_style(style: QuoteCardStyle) -> Self {
        let id = match style {
            QuoteCardStyle::Active | QuoteCardStyle::Sky => "forest",
            QuoteCardStyle::Paper => "paper",
            QuoteCardStyle::Totoro => "totoro",
            QuoteCardStyle::Spirited => "spirited",
            QuoteCardStyle::Howl => "howl",
            QuoteCardStyle::Kiki => "kiki",
            QuoteCardStyle::Night => "night",
            QuoteCardStyle::Lantern => "lantern",
            QuoteCardStyle::Prism => "prism",
        };
        let themes = glow_core::model::themes();
        let theme = themes.iter().find(|t| t.id == id).unwrap_or(&themes[0]);
        Self::from_theme(theme)
    }

    pub fn header_tag(&self, english: bool) -> String {
        if english {
            format!("{} · Excerpt", self.space_name_en)
        } else {
            format!("{} · 书摘", self.space_name_zh)
        }
    }

    /// 页眉胶囊文案；带墨色时追加墨色文字标签（颜色与文字同时保留）。
    pub fn header_tag_with_ink(&self, english: bool, ink: Option<&CardInk>) -> String {
        let base = self.header_tag(english);
        match ink.and_then(|ink| ink.label(english)) {
            Some(label) => format!("{base} · {label}"),
            None => base,
        }
    }

    #[inline]
    pub fn rgb_bytes(hex_color: u32) -> [u8; 3] {
        [
            ((hex_color >> 16) & 255) as u8,
            ((hex_color >> 8) & 255) as u8,
            (hex_color & 255) as u8,
        ]
    }
}

impl QuoteCardStyle {
    pub const ALL: [Self; 9] = [
        Self::Sky,
        Self::Paper,
        Self::Totoro,
        Self::Spirited,
        Self::Howl,
        Self::Kiki,
        Self::Night,
        Self::Lantern,
        Self::Prism,
    ];

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        self.label_for(false)
    }

    pub fn label_for(self, en: bool) -> &'static str {
        match (self, en) {
            (Self::Active, false) => "当前空间",
            (Self::Sky, false) => "晴空旧书房",
            (Self::Paper, false) => "素纸晨光",
            (Self::Totoro, false) => "夏风樟树下",
            (Self::Spirited, false) => "浅海晚风号",
            (Self::Howl, false) => "山谷秘密花园",
            (Self::Kiki, false) => "海港烘焙屋",
            (Self::Night, false) => "静夜台灯",
            (Self::Lantern, false) => "雨夜灯笼巷",
            (Self::Prism, false) => "月夜星砂",
            (Self::Active, true) => "Active Space",
            (Self::Sky, true) => "Sunlit Study",
            (Self::Paper, true) => "Morning Paper",
            (Self::Totoro, true) => "Camphor Shade",
            (Self::Spirited, true) => "Evening Tide",
            (Self::Howl, true) => "Meadow Breeze",
            (Self::Kiki, true) => "Harbor Bakery",
            (Self::Night, true) => "Night Lamp",
            (Self::Lantern, true) => "Lantern Alley",
            (Self::Prism, true) => "Moonlit Slate",
        }
    }

    pub fn from_theme_id(id: &str) -> Self {
        match id {
            "forest" => Self::Sky,
            "paper" => Self::Paper,
            "totoro" => Self::Totoro,
            "spirited" => Self::Spirited,
            "howl" => Self::Howl,
            "kiki" => Self::Kiki,
            "night" => Self::Night,
            "lantern" => Self::Lantern,
            "prism" => Self::Prism,
            _ => Self::Active,
        }
    }
}

/// 划线墨色：颜色与文字标签成对出现（R07 §E-5：导出与分享普遍丢颜色，标签让语义存活）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardInk {
    /// 墨色 id（`amber` / `sage` / `rose` / `prism`）。
    pub color_id: String,
    /// 墨色 RGB：由宿主按当前明暗从令牌推导，本模块不写死颜色。
    pub hex: u32,
}

impl CardInk {
    /// 四色墨痕的文字标签；未知 id 不写标签。
    pub fn label(&self, en: bool) -> Option<&'static str> {
        match (self.color_id.as_str(), en) {
            ("amber", false) => Some("琥珀"),
            ("sage", false) => Some("苔藓"),
            ("rose", false) => Some("干玫"),
            ("prism", false) => Some("暮蓝"),
            ("amber", true) => Some("Amber"),
            ("sage", true) => Some("Sage"),
            ("rose", true) => Some("Rose"),
            ("prism", true) => Some("Dusk"),
            _ => None,
        }
    }
}

/// 渲染选项：墨色标签与续页模式。
#[derive(Clone, Copy, Debug, Default)]
pub struct CardRenderOptions<'a> {
    /// 划线墨色：页眉胶囊里同时画墨点与文字标签。
    pub ink: Option<&'a CardInk>,
    /// 续页模式：正文装不下时不截断成省略号，余下文字交给下一页。
    pub paged: bool,
}

#[derive(Clone, Debug)]
pub struct QuoteCardDraft {
    pub text: String,
    pub attribution: String,
    pub note: Option<String>,
    pub style: QuoteCardStyle,
    pub inherited_palette: Option<QuoteCardPalette>,
    pub english: bool,
}

impl QuoteCardDraft {
    pub fn from_active_theme(
        theme: &glow_core::Theme,
        text: String,
        attribution: String,
        note: Option<String>,
        english: bool,
    ) -> Self {
        Self {
            text,
            attribution,
            note,
            style: QuoteCardStyle::Active,
            inherited_palette: Some(QuoteCardPalette::from_theme(theme)),
            english,
        }
    }

    pub fn resolved_palette(&self) -> QuoteCardPalette {
        if self.style == QuoteCardStyle::Active
            && let Some(palette) = &self.inherited_palette
        {
            return palette.clone();
        }
        QuoteCardPalette::from_style(self.style)
    }
}

#[derive(Clone, Debug)]
pub struct CompletionTicketDraft {
    /// Retained for data-contract compatibility; intentionally never rendered on the ticket PNG.
    #[allow(dead_code)]
    pub ticket_no: u32,
    pub title: String,
    pub author: String,
    pub finished_date: String,
    /// Retained for data-contract compatibility; intentionally never rendered on the ticket PNG.
    #[allow(dead_code)]
    pub reading_minutes: u32,
    pub highlight: Option<String>,
    pub letter: String,
    pub style: QuoteCardStyle,
    pub palette: Option<QuoteCardPalette>,
    pub english: bool,
}

impl CompletionTicketDraft {
    pub fn resolved_palette(&self) -> QuoteCardPalette {
        if let Some(palette) = &self.palette {
            return palette.clone();
        }
        QuoteCardPalette::from_style(self.style)
    }
}

#[derive(Clone, Copy, Debug)]
struct BoxRect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl BoxRect {
    const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }
}

#[derive(Clone, Copy)]
struct TextStyle<'a> {
    font_family: &'a str,
    max_font_px: i32,
    min_font_px: i32,
    weight: i32,
    color: [u8; 3],
    single_line: bool,
}

struct Canvas {
    w: usize,
    h: usize,
    rgb: Vec<u8>,
}

impl Canvas {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            rgb: vec![0; w * h * 3],
        }
    }

    #[inline]
    fn blend_px(&mut self, x: i32, y: i32, color: [u8; 3], alpha: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 || alpha <= 0.001 {
            return;
        }
        let a = alpha.clamp(0.0, 1.0);
        let idx = (y as usize * self.w + x as usize) * 3;
        let inv = 1.0 - a;
        self.rgb[idx] = (self.rgb[idx] as f32 * inv + color[0] as f32 * a).round() as u8;
        self.rgb[idx + 1] = (self.rgb[idx + 1] as f32 * inv + color[1] as f32 * a).round() as u8;
        self.rgb[idx + 2] = (self.rgb[idx + 2] as f32 * inv + color[2] as f32 * a).round() as u8;
    }

    fn fill_vertical_gradient(&mut self, stops: &[(f32, [u8; 3])]) {
        for y in 0..self.h {
            let t = y as f32 / (self.h - 1).max(1) as f32;
            let c = sample_stops(stops, t);
            let row = y * self.w * 3;
            for x in 0..self.w {
                let idx = row + x * 3;
                self.rgb[idx] = c[0];
                self.rgb[idx + 1] = c[1];
                self.rgb[idx + 2] = c[2];
            }
        }
    }

    fn fill_radial_glow(&mut self, cx: f32, cy: f32, radius: f32, color: [u8; 3], max_alpha: f32) {
        let x0 = ((cx - radius).floor() as i32).max(0);
        let x1 = ((cx + radius).ceil() as i32).min(self.w as i32 - 1);
        let y0 = ((cy - radius).floor() as i32).max(0);
        let y1 = ((cy + radius).ceil() as i32).min(self.h as i32 - 1);
        let r2 = (radius * radius).max(1.0);
        for y in y0..=y1 {
            let dy = y as f32 - cy;
            for x in x0..=x1 {
                let dx = x as f32 - cx;
                let d2 = dx * dx + dy * dy;
                if d2 < r2 {
                    let norm = 1.0 - (d2 / r2).sqrt();
                    let a = norm * norm * max_alpha;
                    self.blend_px(x, y, color, a);
                }
            }
        }
    }

    fn fill_rounded_rect(&mut self, rect: BoxRect, radius: f32, color: [u8; 3], alpha: f32) {
        let BoxRect {
            x: rx,
            y: ry,
            w: rw,
            h: rh,
        } = rect;
        let x0 = rx.max(0);
        let y0 = ry.max(0);
        let x1 = (rx + rw).min(self.w as i32);
        let y1 = (ry + rh).min(self.h as i32);
        let r = radius.max(0.0);
        for y in y0..y1 {
            for x in x0..x1 {
                let cov = rounded_rect_coverage(
                    x as f32 + 0.5,
                    y as f32 + 0.5,
                    rx as f32,
                    ry as f32,
                    rw as f32,
                    rh as f32,
                    r,
                );
                if cov > 0.001 {
                    self.blend_px(x, y, color, alpha * cov);
                }
            }
        }
    }

    fn stroke_rounded_rect(
        &mut self,
        rect: BoxRect,
        radius: f32,
        thickness: f32,
        color: [u8; 3],
        alpha: f32,
    ) {
        let BoxRect {
            x: rx,
            y: ry,
            w: rw,
            h: rh,
        } = rect;
        let pad = thickness.ceil() as i32 + 2;
        let x0 = (rx - pad).max(0);
        let y0 = (ry - pad).max(0);
        let x1 = (rx + rw + pad).min(self.w as i32);
        let y1 = (ry + rh + pad).min(self.h as i32);
        for y in y0..y1 {
            for x in x0..x1 {
                let d = rounded_rect_sdf(
                    x as f32 + 0.5,
                    y as f32 + 0.5,
                    rx as f32,
                    ry as f32,
                    rw as f32,
                    rh as f32,
                    radius,
                );
                let dist_to_edge = (d + thickness * 0.5).abs();
                if dist_to_edge <= thickness * 0.5 + 1.0 {
                    let cov = (thickness * 0.5 + 1.0 - dist_to_edge).clamp(0.0, 1.0);
                    self.blend_px(x, y, color, alpha * cov);
                }
            }
        }
    }

    /// 实心圆（纸签打孔、印章圆点），按距离场抗锯齿。
    #[allow(dead_code)]
    fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, color: [u8; 3], alpha: f32) {
        let x0 = ((cx - r - 1.0).floor() as i32).max(0);
        let x1 = ((cx + r + 1.0).ceil() as i32).min(self.w as i32 - 1);
        let y0 = ((cy - r - 1.0).floor() as i32).max(0);
        let y1 = ((cy + r + 1.0).ceil() as i32).min(self.h as i32 - 1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
                let cov = (0.5 - (d - r)).clamp(0.0, 1.0);
                if cov > 0.001 {
                    self.blend_px(x, y, color, alpha * cov);
                }
            }
        }
    }

    /// 圆环描边（邮戳的双圈）。
    #[allow(dead_code)]
    fn stroke_circle(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        thickness: f32,
        color: [u8; 3],
        alpha: f32,
    ) {
        let reach = r + thickness + 2.0;
        let x0 = ((cx - reach).floor() as i32).max(0);
        let x1 = ((cx + reach).ceil() as i32).min(self.w as i32 - 1);
        let y0 = ((cy - reach).floor() as i32).max(0);
        let y1 = ((cy + reach).ceil() as i32).min(self.h as i32 - 1);
        let half = thickness * 0.5 + 1.0;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
                let cov = (half - (d - r).abs()).clamp(0.0, 1.0);
                if cov > 0.001 {
                    self.blend_px(x, y, color, alpha * cov);
                }
            }
        }
    }

    /// 正弦波纹线（邮戳的销票波浪线）：逐列按波高取覆盖，不写任何文字。
    #[allow(dead_code, clippy::too_many_arguments)]
    fn stroke_wave(
        &mut self,
        x0: f32,
        x1: f32,
        y: f32,
        amp: f32,
        wavelength: f32,
        thickness: f32,
        color: [u8; 3],
        alpha: f32,
    ) {
        let half = thickness * 0.5 + 1.0;
        let xi0 = (x0.floor() as i32).max(0);
        let xi1 = (x1.ceil() as i32).min(self.w as i32 - 1);
        for x in xi0..=xi1 {
            let px = x as f32 + 0.5;
            let phase = (px - x0) / wavelength.max(1.0) * std::f32::consts::TAU;
            let yy = y + amp * phase.sin();
            let y_lo = ((yy - half).floor() as i32).max(0);
            let y_hi = ((yy + half).ceil() as i32).min(self.h as i32 - 1);
            for py in y_lo..=y_hi {
                let cov = (half - (py as f32 + 0.5 - yy).abs()).clamp(0.0, 1.0);
                if cov > 0.001 {
                    self.blend_px(x, py, color, alpha * cov);
                }
            }
        }
    }

    fn fill_horizontal_gradient_bar(
        &mut self,
        rx: i32,
        ry: i32,
        rw: i32,
        rh: i32,
        stops: &[(f32, [u8; 3])],
        alpha: f32,
    ) {
        for y in ry.max(0)..(ry + rh).min(self.h as i32) {
            for x in rx.max(0)..(rx + rw).min(self.w as i32) {
                let t = (x - rx) as f32 / rw.max(1) as f32;
                let c = sample_stops(stops, t);
                self.blend_px(x, y, c, alpha);
            }
        }
    }
}

fn sample_stops(stops: &[(f32, [u8; 3])], t: f32) -> [u8; 3] {
    let p = t.clamp(0.0, 1.0);
    for w in stops.windows(2) {
        let (t0, c0) = w[0];
        let (t1, c1) = w[1];
        if p >= t0 && p <= t1 {
            let local = ((p - t0) / (t1 - t0).max(0.0001)).clamp(0.0, 1.0);
            return [
                (c0[0] as f32 + (c1[0] as f32 - c0[0] as f32) * local).round() as u8,
                (c0[1] as f32 + (c1[1] as f32 - c0[1] as f32) * local).round() as u8,
                (c0[2] as f32 + (c1[2] as f32 - c0[2] as f32) * local).round() as u8,
            ];
        }
    }
    stops.last().map(|s| s.1).unwrap_or([255, 255, 255])
}

fn rounded_rect_sdf(px: f32, py: f32, rx: f32, ry: f32, rw: f32, rh: f32, r: f32) -> f32 {
    let cx = rx + rw * 0.5;
    let cy = ry + rh * 0.5;
    let hx = rw * 0.5 - r;
    let hy = rh * 0.5 - r;
    let qx = (px - cx).abs() - hx;
    let qy = (py - cy).abs() - hy;
    let out = (qx.max(0.0).hypot(qy.max(0.0))) - r;
    let inside = qx.max(qy).min(0.0);
    out + inside
}

fn rounded_rect_coverage(px: f32, py: f32, rx: f32, ry: f32, rw: f32, rh: f32, r: f32) -> f32 {
    let d = rounded_rect_sdf(px, py, rx, ry, rw, rh, r);
    (0.5 - d).clamp(0.0, 1.0)
}

fn shared_font_system() -> &'static Mutex<FontSystem> {
    static FONT_SYSTEM: OnceLock<Mutex<FontSystem>> = OnceLock::new();
    FONT_SYSTEM.get_or_init(|| Mutex::new(FontSystem::new()))
}

/// 一段真实光栅化过的文字：供回归测试核对版式纪律（安全区、禁则、行长、字族）。
#[derive(Clone, Debug)]
pub struct TracedText {
    pub role: &'static str,
    pub lines: Vec<String>,
    pub font_px: i32,
    /// 实际用于成形的字族（`resolve_font_family` 解析后的结果，不是请求值）。
    #[allow(dead_code)]
    pub font_family: String,
    /// 实际用于成形的字重。
    #[allow(dead_code)]
    pub weight: i32,
    pub box_x: i32,
    pub box_y: i32,
    pub box_w: i32,
    pub box_h: i32,
    /// 真实墨迹包围盒（画布坐标，闭区间 x0,y0,x1,y1）。
    pub ink: Option<(i32, i32, i32, i32)>,
}

/// 渲染结果里与版式有关的坐标（供回归测试按真实几何取样，而不是写死像素）。
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
struct CardLayout {
    /// 实际画布高度（短摘录 / 短完读信会随内容收缩）。
    height: usize,
    /// 卡片本体。
    card: BoxRect,
    /// 出处短横的 y（票根无出处，为 0）。
    attr_y: i32,
    /// 页脚分隔线的 y（票根为撕线 y）。
    footer_div_y: i32,
    /// 票根撕线的 y（书摘卡无撕线）。
    tear_y: Option<i32>,
    /// 票根印章框（书摘卡无印章）。
    seal: Option<BoxRect>,
}

struct TextCtx<'a> {
    font_system: &'a mut FontSystem,
    cache: SwashCache,
    requested_chars: usize,
    drawn_pixels: usize,
    trace: Vec<TracedText>,
    /// 续页模式：正文装不下时不截断成省略号，余下文字记进 `overflow` 交给下一页。
    paged: bool,
    /// 续页模式下正文装不下的余下文字（已去掉前导空白）。
    overflow: Option<String>,
}

impl<'a> TextCtx<'a> {
    fn new(font_system: &'a mut FontSystem) -> Self {
        Self {
            font_system,
            cache: SwashCache::new(),
            requested_chars: 0,
            drawn_pixels: 0,
            trace: Vec::new(),
            paged: false,
            overflow: None,
        }
    }
}

/// 墨迹包围盒累加器（只统计真正写入画布的文字像素）。
#[derive(Clone, Copy)]
struct InkBox {
    min_x: i32,
    min_y: i32,
    max_x: i32,
    max_y: i32,
}

impl InkBox {
    fn new() -> Self {
        Self {
            min_x: i32::MAX,
            min_y: i32::MAX,
            max_x: i32::MIN,
            max_y: i32::MIN,
        }
    }

    fn add(&mut self, x: i32, y: i32) {
        self.min_x = self.min_x.min(x);
        self.max_x = self.max_x.max(x);
        self.min_y = self.min_y.min(y);
        self.max_y = self.max_y.max(y);
    }

    fn finish(self) -> Option<(i32, i32, i32, i32)> {
        if self.min_x <= self.max_x && self.min_y <= self.max_y {
            Some((self.min_x, self.min_y, self.max_x, self.max_y))
        } else {
            None
        }
    }
}

// ── 对比度（DESIGN.md §2.2）──

/// 一张卡上实际使用的墨色（已按实际合成表面回退到门槛之上）。
struct Inks {
    body: u32,
    muted: u32,
    accent_text: u32,
    on_accent: u32,
}

fn worst_contrast(fg: u32, surfaces: &[u32]) -> f32 {
    surfaces
        .iter()
        .map(|s| glow_core::theme::contrast_u32(fg, *s))
        .fold(f32::MAX, f32::min)
}

/// 逐级把前景色推离表面，直到在所有合成表面上都达到 `min`。
fn contrast_safe(fg: u32, surfaces: &[u32], min: f32) -> u32 {
    if worst_contrast(fg, surfaces) >= min {
        return fg;
    }
    let darkest = surfaces
        .iter()
        .map(|s| glow_core::theme::relative_luminance(*s))
        .fold(f32::MAX, f32::min);
    let pole = if darkest < 0.179 { 0xFFFFFF } else { 0x000000 };
    for step in 1..=100 {
        let cand = glow_core::theme::blend_over(pole, step as f32 / 100.0, fg);
        if worst_contrast(cand, surfaces) >= min {
            return cand;
        }
    }
    pole
}

/// 纸卡半透明地盖在渐变背景上，按最不利的合成表面推导墨色。
fn card_surfaces(
    palette: &QuoteCardPalette,
    card_alpha: f32,
    bg_top: u32,
    bg_bot: u32,
) -> [u32; 3] {
    [
        glow_core::theme::blend_over(palette.paper_hex, card_alpha, palette.bg_hex),
        glow_core::theme::blend_over(palette.paper_hex, card_alpha, bg_top),
        glow_core::theme::blend_over(palette.paper_hex, card_alpha, bg_bot),
    ]
}

/// 书摘卡背景渐变的顶/底色（供合成表面计算与实际绘制共用）。
fn quote_card_bg_stops(palette: &QuoteCardPalette) -> (u32, u32) {
    (
        glow_core::theme::blend_over(
            palette.accent_hex,
            if palette.is_dark { 0.08 } else { 0.14 },
            palette.bg_hex,
        ),
        glow_core::theme::blend_over(
            palette.paper_hex,
            if palette.is_dark { 0.18 } else { 0.35 },
            palette.bg_hex,
        ),
    )
}

/// 完读票根背景渐变的顶/底色。
fn ticket_bg_stops(palette: &QuoteCardPalette) -> (u32, u32) {
    (
        glow_core::theme::blend_over(
            palette.accent_hex,
            if palette.is_dark { 0.08 } else { 0.14 },
            palette.bg_hex,
        ),
        glow_core::theme::blend_over(
            palette.paper_hex,
            if palette.is_dark { 0.16 } else { 0.30 },
            palette.bg_hex,
        ),
    )
}

fn resolve_inks(palette: &QuoteCardPalette, card_alpha: f32, bg_top: u32, bg_bot: u32) -> Inks {
    let card_surfaces = card_surfaces(palette, card_alpha, bg_top, bg_bot);
    let note_surface = glow_core::theme::blend_over(palette.note_bg_hex, 0.92, card_surfaces[0]);
    let pill_surface = glow_core::theme::blend_over(palette.accent_hex, 0.14, card_surfaces[0]);
    let seal_surface = glow_core::theme::blend_over(palette.accent_hex, 0.92, card_surfaces[0]);

    let mut body_surfaces = card_surfaces.to_vec();
    body_surfaces.push(note_surface);
    let mut accent_surfaces = body_surfaces.clone();
    accent_surfaces.push(pill_surface);

    Inks {
        body: contrast_safe(palette.text_hex, &body_surfaces, BODY_CONTRAST_MIN),
        muted: contrast_safe(palette.muted_hex, &card_surfaces, AUX_CONTRAST_MIN),
        accent_text: contrast_safe(palette.accent_hex, &accent_surfaces, AUX_CONTRAST_MIN),
        on_accent: contrast_safe(palette.paper_hex, &[seal_surface], AUX_CONTRAST_MIN),
    }
}

// ── 排版引擎：自建断行 + 分段成形（cosmic-text 只负责字形）──

struct Segment<'a> {
    text: &'a str,
    gap_before: bool,
}

/// 按「汉字 ↔ 西文/数字」边界切段，段间补 1/4 字宽间隙。
fn split_segments(text: &str) -> Vec<Segment<'_>> {
    let mut out: Vec<Segment<'_>> = Vec::new();
    let mut start = 0usize;
    let mut prev: Option<char> = None;
    let mut gap = false;
    for (idx, ch) in text.char_indices() {
        if let Some(p) = prev
            && needs_cjk_latin_gap(p, ch)
        {
            out.push(Segment {
                text: &text[start..idx],
                gap_before: gap,
            });
            start = idx;
            gap = true;
        }
        prev = Some(ch);
    }
    if start < text.len() {
        out.push(Segment {
            text: &text[start..],
            gap_before: gap,
        });
    }
    out
}

fn line_height_for(px: i32, single_line: bool) -> f32 {
    let ratio = if single_line {
        SINGLE_LINE_HEIGHT_RATIO
    } else {
        MULTILINE_HEIGHT_RATIO
    };
    (px as f32 * ratio).ceil().max(px as f32 + 2.0)
}

fn attrs_for<'a>(font_system: &FontSystem, style: &TextStyle<'a>) -> Attrs<'a> {
    let family = resolve_font_family(font_system.db(), style.font_family);
    Attrs::new()
        .family(family)
        .weight(Weight(style.weight.clamp(100, 900) as u16))
}

/// 实际用于成形的字族名（与 `attrs_for` 走同一条解析路径）。
fn resolved_family_name(font_system: &FontSystem, requested: &str) -> String {
    match resolve_font_family(font_system.db(), requested) {
        Family::Name(name) => name.to_owned(),
        Family::Serif => "serif".to_owned(),
        Family::SansSerif => "sans-serif".to_owned(),
        Family::Monospace => "monospace".to_owned(),
        Family::Cursive => "cursive".to_owned(),
        Family::Fantasy => "fantasy".to_owned(),
    }
}

/// 一行的排版宽度上限：版心与 `MAX_CJK_CHARS_PER_LINE` 共同约束，取更紧的一个。
/// 断行与字号回退都只认这个宽度，所以行长上限是真正的断行约束而不只是事后断言。
fn line_measure_px(box_w: i32, font_px: i32) -> f32 {
    (MAX_CJK_CHARS_PER_LINE as f32 * font_px as f32).min(box_w as f32)
}

fn layout_single_line(
    font_system: &mut FontSystem,
    text: &str,
    font_px: i32,
    line_height_px: f32,
    attrs: &Attrs<'_>,
) -> Buffer {
    let mut buffer = Buffer::new(font_system, Metrics::new(font_px as f32, line_height_px));
    buffer.set_wrap(Wrap::None);
    buffer.set_size(None, None);
    buffer.set_text(text, attrs, Shaping::Advanced, None);
    buffer.shape_until_scroll(font_system, false);
    buffer
}

fn measure_single_line_width(buffer: &Buffer) -> f32 {
    buffer
        .layout_runs()
        .map(|run| run.line_w)
        .fold(0.0f32, f32::max)
}

/// 一段文字的排版宽度：各分段宽度之和，加上段间 1/4 字宽间隙。
fn measure_text_width(
    font_system: &mut FontSystem,
    text: &str,
    font_px: i32,
    attrs: &Attrs<'_>,
) -> f32 {
    let lh = line_height_for(font_px, true);
    let mut total = 0.0f32;
    for seg in split_segments(text) {
        if seg.gap_before {
            total += font_px as f32 * CJK_LATIN_GAP_EM;
        }
        if seg.text.is_empty() {
            continue;
        }
        let buf = layout_single_line(font_system, seg.text, font_px, lh, attrs);
        total += measure_single_line_width(&buf);
    }
    total
}

fn measure_span(
    font_system: &mut FontSystem,
    chars: &[char],
    font_px: i32,
    attrs: &Attrs<'_>,
) -> f32 {
    let s: String = chars.iter().collect();
    measure_text_width(font_system, &s, font_px, attrs)
}

/// 贪心断行：只允许在 `can_break_between` 成立处换行，因此行首行尾禁则天然成立；
/// 同时硬性保证一行不超过 `MAX_CJK_CHARS_PER_LINE` 个全角字（不依赖字体实际字宽）。
fn wrap_paragraph(
    font_system: &mut FontSystem,
    para: &str,
    max_w: f32,
    font_px: i32,
    attrs: &Attrs<'_>,
) -> Vec<String> {
    let chars: Vec<char> = para.chars().collect();
    let n = chars.len();
    let mut breaks: Vec<usize> = Vec::with_capacity(n + 1);
    for i in 1..n {
        if can_break_between(chars[i - 1], chars[i]) {
            breaks.push(i);
        }
    }
    breaks.push(n);

    let fits = |font_system: &mut FontSystem, span: &[char]| -> bool {
        span.iter().filter(|c| is_cjk_wide(**c)).count() <= MAX_CJK_CHARS_PER_LINE
            && measure_span(font_system, span, font_px, attrs) <= max_w
    };

    let mut out: Vec<String> = Vec::new();
    let mut start = 0usize;
    // 显式迭代上限：每行至少前进一个字符，最多 n 行；触顶直接停，绝不无限循环。
    for _ in 0..n.max(1) {
        if start >= n {
            break;
        }
        while start < n && chars[start].is_whitespace() {
            start += 1;
        }
        if start >= n {
            break;
        }
        let lo = breaks.partition_point(|&b| b <= start);
        let (mut lo_i, mut hi_i) = (lo, breaks.len());
        let mut best: Option<usize> = None;
        for _ in 0..BREAK_SEARCH_STEPS {
            if lo_i >= hi_i {
                break;
            }
            let mid = (lo_i + hi_i) / 2;
            let cand = breaks[mid];
            if fits(font_system, &chars[start..cand]) {
                best = Some(cand);
                lo_i = mid + 1;
            } else {
                hi_i = mid;
            }
        }
        let end = match best {
            Some(e) => e,
            None => {
                // 第一个合法断点就超宽（超长不可断词）：退化为逐字断行，仍守禁则与行长上限。
                let mut e = start + 1;
                let mut last_ok = start + 1;
                for _ in 0..n {
                    if e >= n {
                        break;
                    }
                    if !can_break_between(chars[e - 1], chars[e]) {
                        e += 1;
                        continue;
                    }
                    if fits(font_system, &chars[start..e]) {
                        last_ok = e;
                        e += 1;
                    } else {
                        break;
                    }
                }
                last_ok.min(n)
            }
        };
        // 不前进就强制收尾并截断，避免任何死循环。
        let end = if end > start { end } else { n };
        let line: String = chars[start..end]
            .iter()
            .collect::<String>()
            .trim_end()
            .to_owned();
        out.push(line);
        start = end;
    }
    out
}

struct FittedLine {
    text: String,
    height: f32,
}

struct Fitted {
    px: i32,
    lines: Vec<FittedLine>,
    height: i32,
}

fn wrap_text(
    font_system: &mut FontSystem,
    text: &str,
    max_w: f32,
    font_px: i32,
    attrs: &Attrs<'_>,
    lh: f32,
) -> Vec<FittedLine> {
    let mut out = Vec::new();
    for para in text.split('\n') {
        if para.trim().is_empty() {
            out.push(FittedLine {
                text: String::new(),
                height: lh * 0.5,
            });
            continue;
        }
        for line in wrap_paragraph(font_system, para, max_w, font_px, attrs) {
            out.push(FittedLine {
                text: line,
                height: lh,
            });
        }
    }
    out
}

fn fitted_height(lines: &[FittedLine]) -> i32 {
    lines.iter().map(|l| l.height).sum::<f32>().ceil() as i32
}

fn truncated_candidate(chars: &[char], take: usize) -> String {
    let mut cand: String = chars[..take].iter().collect();
    cand = cand.trim_end().to_owned();
    while cand.ends_with('…') {
        cand.pop();
        cand = cand.trim_end().to_owned();
    }
    cand.push_str(ELLIPSIS);
    cand
}

/// 在给定盒子里求字号与断行；装不下时先按比例缩字号，再截断并保留 `……`。
fn fit_block(
    font_system: &mut FontSystem,
    text: &str,
    box_w: i32,
    box_h: i32,
    style: &TextStyle<'_>,
) -> Fitted {
    let attrs = attrs_for(font_system, style);
    let min_px = style.min_font_px.min(style.max_font_px).max(12);
    let max_px = style.max_font_px.max(min_px);

    if style.single_line {
        let px = max_px;
        let lh = line_height_for(px, true);
        let mut chosen = text.to_owned();
        if measure_text_width(font_system, text, px, &attrs) > box_w as f32 {
            let chars: Vec<char> = text.chars().collect();
            let (mut lo, mut hi) = (1usize, chars.len());
            let mut best = String::from(ELLIPSIS);
            for _ in 0..BREAK_SEARCH_STEPS {
                if lo > hi {
                    break;
                }
                let mid = (lo + hi) / 2;
                let cand = truncated_candidate(&chars, mid);
                if measure_text_width(font_system, &cand, px, &attrs) <= box_w as f32 {
                    best = cand;
                    lo = mid + 1;
                } else {
                    if mid == 0 {
                        break;
                    }
                    hi = mid - 1;
                }
            }
            chosen = best;
        }
        return Fitted {
            px,
            lines: vec![FittedLine {
                text: chosen,
                height: lh,
            }],
            height: lh.ceil() as i32,
        };
    }

    let mut px = max_px;
    let mut lines;
    let mut height;
    // 显式迭代上限：每次把字号降 2px，64 步足够从任何起始字号降到 min_px。
    for _ in 0..FIT_SHRINK_STEPS {
        let lh = line_height_for(px, false);
        let wrap_w = line_measure_px(box_w, px);
        lines = wrap_text(font_system, text, wrap_w, px, &attrs, lh);
        height = fitted_height(&lines);
        if height <= box_h || px <= min_px {
            break;
        }
        px = (px - 2).max(min_px);
    }
    let lh = line_height_for(px, false);
    lines = wrap_text(
        font_system,
        text,
        line_measure_px(box_w, px),
        px,
        &attrs,
        lh,
    );
    height = fitted_height(&lines);

    if height > box_h {
        let chars: Vec<char> = text.chars().collect();
        let lh = line_height_for(px, false);
        let wrap_w = line_measure_px(box_w, px);
        let (mut lo, mut hi) = (1usize, chars.len());
        let mut best_lines = wrap_text(font_system, ELLIPSIS, wrap_w, px, &attrs, lh);
        let mut best_h = fitted_height(&best_lines);
        for _ in 0..BREAK_SEARCH_STEPS {
            if lo > hi {
                break;
            }
            let mid = (lo + hi) / 2;
            let cand = truncated_candidate(&chars, mid);
            let cl = wrap_text(font_system, &cand, wrap_w, px, &attrs, lh);
            let ch = fitted_height(&cl);
            if ch <= box_h {
                best_lines = cl;
                best_h = ch;
                lo = mid + 1;
            } else {
                if mid == 0 {
                    break;
                }
                hi = mid - 1;
            }
        }
        lines = best_lines;
        height = best_h;
    }

    Fitted { px, lines, height }
}

fn fit_text(ctx: &mut TextCtx<'_>, text: &str, rect: BoxRect, style: &TextStyle<'_>) -> Fitted {
    ctx.requested_chars += text.chars().filter(|c| !c.is_whitespace()).count();
    fit_block(&mut *ctx.font_system, text, rect.w, rect.h, style)
}

/// 续页断点：优先落在句读 / 空白之后，并把行首禁则标点留在上一页。
fn snap_page_break(chars: &[char], take: usize) -> usize {
    const BOUNDARY: &[char] = &[
        '。', '！', '？', '；', '，', '、', '：', '\n', ' ', '.', '!', '?', ';', ',',
    ];
    let mut at = take.min(chars.len());
    // 最多回退 24 字找句读，避免把词或句子劈成两页。
    let floor = at.saturating_sub(24).max(1);
    while at > floor && !BOUNDARY.contains(&chars[at - 1]) {
        at -= 1;
    }
    while at < chars.len() && LINE_START_FORBIDDEN.contains(&chars[at]) {
        at += 1;
    }
    at
}

/// 续页版排版：缩字号步骤与 `fit_block` 相同；仍然装不下时**不**截断成省略号，
/// 而是返回「装得下的最大前缀」与余下文字（交给下一页）。
fn fit_block_paged(
    font_system: &mut FontSystem,
    text: &str,
    box_w: i32,
    box_h: i32,
    style: &TextStyle<'_>,
) -> (Fitted, Option<String>) {
    let attrs = attrs_for(font_system, style);
    let min_px = style.min_font_px.min(style.max_font_px).max(12);
    let max_px = style.max_font_px.max(min_px);
    let mut px = max_px;
    for _ in 0..FIT_SHRINK_STEPS {
        let lh = line_height_for(px, false);
        let lines = wrap_text(
            font_system,
            text,
            line_measure_px(box_w, px),
            px,
            &attrs,
            lh,
        );
        if fitted_height(&lines) <= box_h || px <= min_px {
            break;
        }
        px = (px - 2).max(min_px);
    }
    let lh = line_height_for(px, false);
    let wrap_w = line_measure_px(box_w, px);
    let lines = wrap_text(font_system, text, wrap_w, px, &attrs, lh);
    let height = fitted_height(&lines);
    if height <= box_h {
        return (Fitted { px, lines, height }, None);
    }

    let chars: Vec<char> = text.chars().collect();
    let (mut lo, mut hi) = (1usize, chars.len());
    let mut best_take = 0usize;
    for _ in 0..BREAK_SEARCH_STEPS {
        if lo > hi {
            break;
        }
        let mid = (lo + hi) / 2;
        let cand: String = chars[..mid].iter().collect();
        let cl = wrap_text(font_system, &cand, wrap_w, px, &attrs, lh);
        if fitted_height(&cl) <= box_h {
            best_take = mid;
            lo = mid + 1;
        } else {
            if mid == 0 {
                break;
            }
            hi = mid - 1;
        }
    }
    // 至少前进一个字，保证续页循环一定会结束；页数上限由调用方把关。
    let snapped = snap_page_break(&chars, best_take).max(1);
    let mut take = snapped;
    let mut page_lines = wrap_text(
        font_system,
        &chars[..take].iter().collect::<String>(),
        wrap_w,
        px,
        &attrs,
        lh,
    );
    let mut page_height = fitted_height(&page_lines);
    if page_height > box_h && best_take >= 1 {
        // 禁则前移后装不下：退回纯二分断点。
        take = best_take;
        page_lines = wrap_text(
            font_system,
            &chars[..take].iter().collect::<String>(),
            wrap_w,
            px,
            &attrs,
            lh,
        );
        page_height = fitted_height(&page_lines);
    }
    let rest: String = chars[take..].iter().collect();
    let rest = rest.trim_start().to_owned();
    let overflow = (!rest.is_empty()).then_some(rest);
    (
        Fitted {
            px,
            lines: page_lines,
            height: page_height,
        },
        overflow,
    )
}

/// 正文专用排版：续页模式下把装不下的余下文字记进 `ctx.overflow`（不追加省略号）。
fn fit_body_text(
    ctx: &mut TextCtx<'_>,
    text: &str,
    rect: BoxRect,
    style: &TextStyle<'_>,
) -> Fitted {
    ctx.requested_chars += text.chars().filter(|c| !c.is_whitespace()).count();
    if !ctx.paged {
        return fit_block(&mut *ctx.font_system, text, rect.w, rect.h, style);
    }
    let (fitted, rest) = fit_block_paged(&mut *ctx.font_system, text, rect.w, rect.h, style);
    if rest.is_some() {
        ctx.overflow = rest;
    }
    fitted
}

/// 逐行逐段绘制，段间补 1/4 字宽间隙，并记录真实墨迹包围盒。
#[allow(clippy::too_many_arguments)]
fn paint_line(
    canvas: &mut Canvas,
    ctx: &mut TextCtx<'_>,
    text: &str,
    x: f32,
    y: i32,
    font_px: i32,
    attrs: &Attrs<'_>,
    color: [u8; 3],
    ink: &mut InkBox,
) {
    let lh = line_height_for(font_px, false);
    let mut cursor = x;
    let mut drawn = 0usize;
    let white = Color::rgb(255, 255, 255);
    for seg in split_segments(text) {
        if seg.gap_before {
            cursor += font_px as f32 * CJK_LATIN_GAP_EM;
        }
        if seg.text.is_empty() {
            continue;
        }
        let mut buf = layout_single_line(ctx.font_system, seg.text, font_px, lh, attrs);
        let seg_w = measure_single_line_width(&buf);
        let ox = cursor.round() as i32;
        buf.draw(
            &mut *ctx.font_system,
            &mut ctx.cache,
            white,
            |gx, gy, gw, gh, px_color| {
                let cov = px_color.a() as f32 / 255.0;
                if cov <= 0.005 {
                    return;
                }
                for dy in 0..(gh as i32) {
                    let ay = y + gy + dy;
                    if ay < 0 || ay >= canvas.h as i32 {
                        continue;
                    }
                    for dx in 0..(gw as i32) {
                        let ax = ox + gx + dx;
                        if ax < 0 || ax >= canvas.w as i32 {
                            continue;
                        }
                        canvas.blend_px(ax, ay, color, cov);
                        if cov > 0.02 {
                            ink.add(ax, ay);
                            drawn += 1;
                        }
                    }
                }
            },
        );
        cursor += seg_w;
    }
    ctx.drawn_pixels += drawn;
}

fn paint_fitted(
    canvas: &mut Canvas,
    ctx: &mut TextCtx<'_>,
    fitted: &Fitted,
    rect: BoxRect,
    style: &TextStyle<'_>,
    role: &'static str,
) -> i32 {
    let attrs = attrs_for(ctx.font_system, style);
    let mut ink = InkBox::new();
    let mut cursor_y = rect.y as f32;
    let mut lines = Vec::with_capacity(fitted.lines.len());
    for line in &fitted.lines {
        if !line.text.is_empty() {
            paint_line(
                canvas,
                ctx,
                &line.text,
                rect.x as f32,
                cursor_y.round() as i32,
                fitted.px,
                &attrs,
                style.color,
                &mut ink,
            );
        }
        lines.push(line.text.clone());
        cursor_y += line.height;
    }
    ctx.trace.push(TracedText {
        role,
        lines,
        font_px: fitted.px,
        font_family: resolved_family_name(ctx.font_system, style.font_family),
        weight: style.weight,
        box_x: rect.x,
        box_y: rect.y,
        box_w: rect.w,
        // 记录实际占用的高度而不是可用高度，安全区闸门才能反映真实版心
        box_h: fitted.height,
        ink: ink.finish(),
    });
    fitted.height
}

/// 排版 + 绘制一步完成（单行标签与短文本用）。
fn draw_text_block(
    canvas: &mut Canvas,
    ctx: &mut TextCtx<'_>,
    text: &str,
    rect: BoxRect,
    style: TextStyle<'_>,
    role: &'static str,
) -> i32 {
    let fitted = fit_text(ctx, text, rect, &style);
    paint_fitted(canvas, ctx, &fitted, rect, &style, role)
}

/// 导出前的版式闸门（按画布尺寸与光学边距参数化：新模板的画布不再是 960 宽）。
fn ensure_safe_area_in(
    trace: &[TracedText],
    label: &str,
    width: usize,
    height: usize,
    margin: i32,
) -> Result<()> {
    for t in trace {
        ensure!(
            t.font_px >= 12,
            "{label} 的 {} 字号 {}px 低于 12px 下限",
            t.role,
            t.font_px
        );
        ensure!(
            t.box_x >= margin
                && t.box_x + t.box_w <= width as i32 - margin
                && t.box_y >= margin
                && t.box_y + t.box_h <= height as i32 - margin,
            "{label} 的 {} 排版盒越出光学安全区",
            t.role
        );
        if t.lines.iter().any(|l| !l.is_empty()) {
            let (x0, y0, x1, y1) = t
                .ink
                .with_context(|| format!("{label} 的 {} 未能落下任何文字像素", t.role))?;
            ensure!(
                x0 >= margin
                    && x1 <= width as i32 - margin
                    && y0 >= margin
                    && y1 <= height as i32 - margin,
                "{label} 的 {} 墨迹越出光学安全区",
                t.role
            );
        }
    }
    Ok(())
}

/// 既有 960 宽卡片的版式闸门（保持原判定口径不变）。
fn ensure_safe_area(trace: &[TracedText], label: &str, height: usize) -> Result<()> {
    ensure_safe_area_in(trace, label, WIDTH, height, SAFE_MARGIN_X)
}

/// 旧入口：UI 导出已改走 `save_template_pages`（续页不截断），本函数只剩测试与既有回归在用。
#[allow(dead_code)]
pub fn render_png(draft: &QuoteCardDraft) -> Result<Vec<u8>> {
    let mut font_system = shared_font_system()
        .lock()
        .map_err(|_| anyhow::anyhow!("字体渲染系统锁已损坏"))?;
    render_png_with_font_system(draft, &mut font_system)
}

fn draw_quote_accent(canvas: &mut Canvas, x: i32, y: i32, color: [u8; 3]) {
    // Drawn geometrically instead of relying on a decorative U+201C glyph, which
    // some CJK fonts map to a missing-glyph placeholder in headless shaping.
    for i in 0..2 {
        let qx = x + i * 48;
        canvas.fill_rounded_rect(BoxRect::new(qx, y, 36, 36), 18.0, color, 0.90);
        canvas.fill_rounded_rect(BoxRect::new(qx + 3, y + 22, 22, 28), 11.0, color, 0.90);
    }
}

/// 引号装饰的占位高度与它到正文的间距（统一的垂直节奏）。
const QUOTE_ACCENT_H: i32 = 50;
const QUOTE_ACCENT_GAP: i32 = 24;
const NOTE_GAP: i32 = 32;

/// 书摘卡的垂直节奏：全部由画布高度推导，短画布与长画布共用同一套比例。
struct QuoteGeometry {
    height: usize,
    cx: i32,
    cy: i32,
    cw: i32,
    ch: i32,
    pad_x: i32,
    content_w: i32,
    footer_div_y: i32,
    attr_y: i32,
    region_top: i32,
    region_bottom: i32,
}

fn quote_geometry(height: usize) -> QuoteGeometry {
    let cx = 76;
    let cy = 86;
    let cw = WIDTH as i32 - 152;
    let ch = height as i32 - 172;
    let footer_div_y = cy + ch - 138;
    let attr_y = footer_div_y - 46;
    QuoteGeometry {
        height,
        cx,
        cy,
        cw,
        ch,
        pad_x: cx + 68,
        content_w: cw - 136,
        footer_div_y,
        attr_y,
        region_top: cy + 150,
        region_bottom: attr_y - 40,
    }
}

/// 正文可用高度：引号装饰 + 批注框之外的剩余区域。
fn quote_body_box_h(geo: &QuoteGeometry, note_block_h: i32) -> i32 {
    (geo.region_bottom - geo.region_top - QUOTE_ACCENT_H - QUOTE_ACCENT_GAP - note_block_h).max(120)
}

#[allow(dead_code)]
fn render_png_with_font_system(
    draft: &QuoteCardDraft,
    font_system: &mut FontSystem,
) -> Result<Vec<u8>> {
    let (png, _, _, _) = render_quote_traced(draft, CardRenderOptions::default(), font_system)?;
    Ok(png)
}

/// `render_quote_traced` 的返回：PNG 字节、文字描迹、版式几何、溢出余字（续页用）。
type TracedCard = (Vec<u8>, Vec<TracedText>, CardLayout, Option<String>);
/// 模板版式（纸签 / 明信片 / 夜色）的同一份返回。
type TracedTemplate = (Vec<u8>, Vec<TracedText>, TemplateLayout, Option<String>);

fn render_quote_traced(
    draft: &QuoteCardDraft,
    opts: CardRenderOptions<'_>,
    font_system: &mut FontSystem,
) -> Result<TracedCard> {
    ensure!(
        font_system.db().faces().next().is_some(),
        "未找到可用系统字体，无法渲染书摘卡文字，已中止导出以免生成空白图片。"
    );
    let mut text_ctx = TextCtx::new(font_system);
    text_ctx.paged = opts.paged;
    let palette = draft.resolved_palette();
    let card_bg = QuoteCardPalette::rgb_bytes(palette.paper_hex);
    let bg_rgb = QuoteCardPalette::rgb_bytes(palette.bg_hex);
    let accent = QuoteCardPalette::rgb_bytes(palette.accent_hex);
    let card_border = QuoteCardPalette::rgb_bytes(palette.border_hex);
    let note_bg = QuoteCardPalette::rgb_bytes(palette.note_bg_hex);
    let (bg_top_hex, bg_bot_hex) = quote_card_bg_stops(&palette);
    let bg_top = QuoteCardPalette::rgb_bytes(bg_top_hex);
    let bg_bot = QuoteCardPalette::rgb_bytes(bg_bot_hex);
    let card_alpha = if palette.is_dark { 0.96 } else { 0.95 };
    let inks = resolve_inks(&palette, card_alpha, bg_top_hex, bg_bot_hex);
    let ink = QuoteCardPalette::rgb_bytes(inks.body);
    let muted = QuoteCardPalette::rgb_bytes(inks.muted);
    let accent_text = QuoteCardPalette::rgb_bytes(inks.accent_text);
    let on_accent = QuoteCardPalette::rgb_bytes(inks.on_accent);

    // ── 先求正文与批注的版式，再决定画布高度 ──
    // 固定画布 + 居中在短内容下会在页眉→引号、批注→出处各留约 215px 空洞，
    // 所以正文不超过 SHORT_EXCERPT_MAX_LINES 行时改用短画布。
    let long_geo = quote_geometry(HEIGHT);
    let short_geo = quote_geometry(SHORT_HEIGHT);
    let pad_x = long_geo.pad_x;
    let content_w = long_geo.content_w;

    let quote_clean = normalize_card_text(&draft.text, if opts.paged { usize::MAX } else { 360 });
    let note_text = draft
        .note
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(|n| normalize_card_text(n, 180));
    let note_style = TextStyle {
        font_family: "Microsoft YaHei UI",
        max_font_px: 21,
        min_font_px: 17,
        weight: 400,
        color: ink,
        single_line: false,
    };
    let note_fitted = note_text.as_ref().map(|n| {
        fit_text(
            &mut text_ctx,
            n,
            BoxRect::new(pad_x + 24, 0, content_w - 48, 120),
            &note_style,
        )
    });
    let note_box_h = note_fitted
        .as_ref()
        .map(|f| (f.height + 64).clamp(108, 184))
        .unwrap_or(0);
    let note_block_h = if note_fitted.is_some() {
        NOTE_GAP + note_box_h
    } else {
        0
    };

    let body_style = TextStyle {
        font_family: "KaiTi",
        max_font_px: BODY_MAX_FONT_PX,
        min_font_px: BODY_MIN_FONT_PX,
        weight: 400,
        color: ink,
        single_line: false,
    };
    let short_probe = fit_block(
        &mut *text_ctx.font_system,
        &quote_clean,
        content_w,
        quote_body_box_h(&short_geo, note_block_h),
        &body_style,
    );
    let geo = if short_probe.lines.len() <= SHORT_EXCERPT_MAX_LINES {
        short_geo
    } else {
        long_geo
    };
    let max_body_h = quote_body_box_h(&geo, note_block_h);

    let mut canvas = Canvas::new(WIDTH, geo.height);
    let (cx, cy, cw, ch) = (geo.cx, geo.cy, geo.cw, geo.ch);
    let footer_div_y = geo.footer_div_y;
    let attr_y = geo.attr_y;
    let region_top = geo.region_top;
    let region_bottom = geo.region_bottom;

    canvas.fill_vertical_gradient(&[(0.0, bg_top), (0.50, bg_rgb), (1.0, bg_bot)]);
    let glow_a = QuoteCardPalette::rgb_bytes(glow_core::theme::blend_over(
        palette.paper_hex,
        0.55,
        palette.bg_hex,
    ));
    canvas.fill_radial_glow(
        210.0,
        200.0,
        260.0,
        glow_a,
        if palette.is_dark { 0.16 } else { 0.38 },
    );
    canvas.fill_radial_glow(
        760.0,
        geo.height as f32 - 200.0,
        280.0,
        accent,
        if palette.is_dark { 0.14 } else { 0.12 },
    );

    // Soft outer shadow beneath inner stationery card (derived from theme ink/bg, zero pure black)
    let shadow_col = QuoteCardPalette::rgb_bytes(if palette.is_dark {
        glow_core::theme::blend_over(0x080c12, 0.55, palette.bg_hex)
    } else {
        palette.text_hex
    });
    for layer in 0..6 {
        let spread = (layer + 1) * 5;
        let shadow_alpha = if palette.is_dark {
            0.09 - layer as f32 * 0.012
        } else {
            0.042 - layer as f32 * 0.0055
        };
        canvas.fill_rounded_rect(
            BoxRect::new(cx - spread / 2, cy + spread, cw + spread, ch + spread / 2),
            34.0,
            shadow_col,
            shadow_alpha.max(0.005),
        );
    }

    // Inner stationery card body & crisp border
    let card_rect = BoxRect::new(cx, cy, cw, ch);
    canvas.fill_rounded_rect(card_rect, 30.0, card_bg, card_alpha);
    canvas.stroke_rounded_rect(card_rect, 30.0, 2.0, card_border, 0.55);

    if draft.style == QuoteCardStyle::Paper {
        canvas.stroke_rounded_rect(
            BoxRect::new(cx + 18, cy + 18, cw - 36, ch - 36),
            20.0,
            1.2,
            accent,
            0.25,
        );
    }

    // Top & bottom signature light beams derived from resolved palette
    let beam_edge = QuoteCardPalette::rgb_bytes(glow_core::theme::blend_over(
        palette.accent_hex,
        0.42,
        palette.paper_hex,
    ));
    let beam_stops: &[(f32, [u8; 3])] = &[(0.0, beam_edge), (0.5, accent), (1.0, beam_edge)];
    canvas.fill_horizontal_gradient_bar(cx + 42, cy + 2, cw - 84, 5, beam_stops, 0.92);
    canvas.fill_horizontal_gradient_bar(cx + 42, cy + ch - 7, cw - 84, 4, beam_stops, 0.68);

    // 页眉胶囊：宽度取实测文字宽度 + 左缩进 + 右留白，不再是固定 300px 的空胶囊
    let header_tag = palette.header_tag_with_ink(draft.english, opts.ink);
    let header_style = TextStyle {
        font_family: "Microsoft YaHei UI",
        max_font_px: 19,
        min_font_px: 19,
        weight: 600,
        color: accent_text,
        single_line: true,
    };
    let header_attrs = attrs_for(text_ctx.font_system, &header_style);
    let header_w = measure_text_width(&mut *text_ctx.font_system, &header_tag, 19, &header_attrs)
        .ceil() as i32;
    let pill_w = header_w + PILL_TEXT_INSET + PILL_TRAILING_PAD;
    canvas.fill_rounded_rect(
        BoxRect::new(pad_x, cy + 56, pill_w, PILL_HEIGHT),
        18.0,
        accent,
        0.14,
    );
    canvas.fill_rounded_rect(
        BoxRect::new(pad_x + 16, cy + 70, 8, 8),
        4.0,
        header_dot_color(
            &card_surfaces(&palette, card_alpha, bg_top_hex, bg_bot_hex),
            accent,
            opts.ink,
        ),
        0.92,
    );
    draw_text_block(
        &mut canvas,
        &mut text_ctx,
        &header_tag,
        BoxRect::new(pad_x + PILL_TEXT_INSET, cy + 61, header_w, 28),
        header_style,
        "header_tag",
    );

    // 垂直节奏：正文组在页眉与出处之间居中，短摘录不顶部堆叠
    let body_fitted = fit_body_text(
        &mut text_ctx,
        &quote_clean,
        BoxRect::new(pad_x, 0, content_w, max_body_h),
        &body_style,
    );

    let group_h = QUOTE_ACCENT_H + QUOTE_ACCENT_GAP + body_fitted.height + note_block_h;
    let region_h = region_bottom - region_top;
    let group_y = region_top + ((region_h - group_h).max(0)) / 2;

    draw_quote_accent(&mut canvas, pad_x, group_y, accent);
    let body_y = group_y + QUOTE_ACCENT_H + QUOTE_ACCENT_GAP;
    paint_fitted(
        &mut canvas,
        &mut text_ctx,
        &body_fitted,
        BoxRect::new(pad_x, body_y, content_w, max_body_h),
        &body_style,
        "quote_body",
    );

    // Optional personal note callout box with guaranteed breathing room above attribution
    if let Some(fitted) = note_fitted.as_ref() {
        let box_y = body_y + body_fitted.height + NOTE_GAP;
        canvas.fill_rounded_rect(
            BoxRect::new(pad_x, box_y, content_w, note_box_h),
            18.0,
            note_bg,
            0.92,
        );
        canvas.fill_rounded_rect(
            BoxRect::new(pad_x, box_y + 14, 5, note_box_h - 28),
            2.5,
            accent,
            0.90,
        );
        draw_text_block(
            &mut canvas,
            &mut text_ctx,
            if draft.english {
                "Reader Note"
            } else {
                "读时批注"
            },
            BoxRect::new(pad_x + 24, box_y + 16, content_w - 48, 26),
            TextStyle {
                font_family: "Microsoft YaHei UI",
                max_font_px: 17,
                min_font_px: 17,
                weight: 600,
                color: accent_text,
                single_line: true,
            },
            "note_label",
        );
        paint_fitted(
            &mut canvas,
            &mut text_ctx,
            fitted,
            BoxRect::new(pad_x + 24, box_y + 48, content_w - 48, note_box_h - 62),
            &note_style,
            "note_body",
        );
    }

    // Attribution & signature footer (single-line ellipsis so long titles never collide with divider)
    canvas.fill_rounded_rect(BoxRect::new(pad_x, attr_y + 14, 34, 3), 1.5, accent, 0.85);
    let attr_single = draft
        .attribution
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    draw_text_block(
        &mut canvas,
        &mut text_ctx,
        &attr_single,
        BoxRect::new(pad_x + 48, attr_y, content_w - 48, 34),
        TextStyle {
            font_family: "Microsoft YaHei UI",
            max_font_px: 23,
            min_font_px: 23,
            weight: 500,
            color: muted,
            single_line: true,
        },
        "attribution",
    );

    // Hairline divider
    canvas.fill_rounded_rect(
        BoxRect::new(pad_x, footer_div_y, content_w, 2),
        1.0,
        card_border,
        0.45,
    );

    // Footer emblem + tagline
    let seal_y = footer_div_y + 30;
    canvas.fill_rounded_rect(BoxRect::new(pad_x, seal_y, 50, 50), 14.0, accent, 0.92);
    draw_text_block(
        &mut canvas,
        &mut text_ctx,
        if draft.english { "G" } else { "微" },
        BoxRect::new(pad_x + 10, seal_y + 10, 36, 32),
        TextStyle {
            font_family: "Microsoft YaHei UI",
            max_font_px: 27,
            min_font_px: 22,
            weight: 600,
            color: on_accent,
            single_line: true,
        },
        "seal_glyph",
    );
    draw_text_block(
        &mut canvas,
        &mut text_ctx,
        if draft.english {
            "Glow Reading"
        } else {
            "微光阅读"
        },
        BoxRect::new(pad_x + 68, seal_y + 4, 420, 28),
        TextStyle {
            font_family: "Microsoft YaHei UI",
            max_font_px: 20,
            min_font_px: 20,
            weight: 600,
            color: ink,
            single_line: true,
        },
        "brand",
    );
    draw_text_block(
        &mut canvas,
        &mut text_ctx,
        if draft.english {
            "A quiet lamp, an open page"
        } else {
            "一盏灯，一本书 · 把触动留给时间"
        },
        BoxRect::new(pad_x + 68, seal_y + 30, 460, 24),
        TextStyle {
            font_family: "Microsoft YaHei UI",
            max_font_px: 17,
            min_font_px: 17,
            weight: 400,
            color: muted,
            single_line: true,
        },
        "tagline",
    );

    ensure!(
        text_ctx.requested_chars == 0 || text_ctx.drawn_pixels > 0,
        "系统字体缺少所需字形，未能渲染任何文字像素，已中止导出以免生成空白书摘卡。"
    );
    ensure_safe_area(&text_ctx.trace, "书摘卡", geo.height)?;

    let layout = CardLayout {
        height: geo.height,
        card: card_rect,
        attr_y,
        footer_div_y,
        tear_y: None,
        seal: None,
    };
    Ok((
        encode_png_rgb(WIDTH as u32, geo.height as u32, &canvas.rgb),
        text_ctx.trace,
        layout,
        text_ctx.overflow,
    ))
}

fn normalize_card_text(raw: &str, max_chars: usize) -> String {
    let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = String::new();
    let mut newline_run = 0u8;
    let mut chars = normalized.trim().chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\n' {
            newline_run = newline_run.saturating_add(1);
            if newline_run <= 2 {
                out.push('\n');
            }
        } else if ch == '…' || ch == '.' || ch == '．' {
            // 省略号统一为 `……`：任意个 `…`、三个及以上句点都折叠成一次。
            let mut run = 1usize;
            while let Some(&next) = chars.peek() {
                if next == '…' || next == '.' || next == '．' {
                    run += 1;
                    chars.next();
                } else {
                    break;
                }
            }
            newline_run = 0;
            if ch == '…' || run >= 3 {
                if !out.ends_with(ELLIPSIS) {
                    out.push_str(ELLIPSIS);
                }
            } else {
                for _ in 0..run {
                    out.push('.');
                }
            }
        } else {
            newline_run = 0;
            out.push(ch);
        }
    }
    if out.chars().count() > max_chars {
        let keep = max_chars.saturating_sub(ELLIPSIS.chars().count());
        let chars: Vec<char> = out.chars().collect();
        truncated_candidate(&chars, keep)
    } else {
        out
    }
}

/// 旧入口：UI 导出已改走 `save_template_pages`（续页不截断），本函数只剩测试在用。
#[allow(dead_code)]
pub fn save_png(draft: &QuoteCardDraft, path: &Path) -> Result<()> {
    let bytes = render_png(draft)?;
    glow_core::store::atomic_write(path, &bytes).context("无法保存微光书摘卡 PNG")
}

/// Renders a collectible vintage completion ticket stub PNG ("完读纪念票根").
pub fn render_ticket_png(draft: &CompletionTicketDraft) -> Result<Vec<u8>> {
    let mut font_system = shared_font_system()
        .lock()
        .map_err(|_| anyhow::anyhow!("字体渲染系统锁已损坏"))?;
    render_ticket_png_with_font_system(draft, &mut font_system)
}

fn render_ticket_png_with_font_system(
    draft: &CompletionTicketDraft,
    font_system: &mut FontSystem,
) -> Result<Vec<u8>> {
    let (png, _, _) = render_ticket_traced(draft, font_system)?;
    Ok(png)
}

fn render_ticket_traced(
    draft: &CompletionTicketDraft,
    font_system: &mut FontSystem,
) -> Result<(Vec<u8>, Vec<TracedText>, CardLayout)> {
    ensure!(
        font_system.db().faces().next().is_some(),
        "未找到可用系统字体，无法渲染完读票根文字，已中止导出以免生成空白图片。"
    );
    let mut text_ctx = TextCtx::new(font_system);
    let palette = draft.resolved_palette();
    let card_bg = QuoteCardPalette::rgb_bytes(palette.paper_hex);
    let card_border = QuoteCardPalette::rgb_bytes(palette.border_hex);
    let accent = QuoteCardPalette::rgb_bytes(palette.accent_hex);
    let bg_mid = QuoteCardPalette::rgb_bytes(palette.bg_hex);
    let (bg_top_hex, bg_bot_hex) = ticket_bg_stops(&palette);
    let bg_top = QuoteCardPalette::rgb_bytes(bg_top_hex);
    let bg_bot = QuoteCardPalette::rgb_bytes(bg_bot_hex);
    let card_alpha = 0.96;
    let inks = resolve_inks(&palette, card_alpha, bg_top_hex, bg_bot_hex);
    let ink = QuoteCardPalette::rgb_bytes(inks.body);
    let muted = QuoteCardPalette::rgb_bytes(inks.muted);
    let accent_text = QuoteCardPalette::rgb_bytes(inks.accent_text);

    // 印章：与整卡同色系（palette.accent_hex），不新增令牌、不写死色值；
    // 对当前纸面不足 3:1 时向远离纸面的方向推，而不是换一个写死的红。
    let surfaces = card_surfaces(&palette, card_alpha, bg_top_hex, bg_bot_hex);
    let seal_hex = contrast_safe(palette.accent_hex, &surfaces, GRAPHIC_CONTRAST_MIN);
    let seal_bg = QuoteCardPalette::rgb_bytes(seal_hex);
    let seal_surface = glow_core::theme::blend_over(seal_hex, TICKET_SEAL_ALPHA, surfaces[0]);
    let seal_text = QuoteCardPalette::rgb_bytes(contrast_safe(
        palette.paper_hex,
        &[seal_surface],
        AUX_CONTRAST_MIN,
    ));

    let cx = 86;
    let cy = TICKET_OUTER_MARGIN;
    let cw = WIDTH as i32 - 172;
    let pad_x = cx + 62;
    let content_w = cw - 124;

    // ── 先排完读信，再定撕线与票根高度：票根随内容收缩，底部内边距恒为 66px ──
    let highlight_text = draft
        .highlight
        .as_deref()
        .map(str::trim)
        .filter(|h| !h.is_empty())
        .map(|h| format!("「{}」", normalize_card_text(h, 96)));
    let letter_y = cy + 298 + if highlight_text.is_some() { 152 } else { 0 };
    let tear_y_max = HEIGHT as i32 - TICKET_OUTER_MARGIN - TICKET_STUB_H - TICKET_BOTTOM_PAD;
    let max_letter_h = (tear_y_max - TICKET_TEAR_GAP - letter_y).max(160);
    let letter_style = TextStyle {
        font_family: "Microsoft YaHei UI",
        max_font_px: 23,
        min_font_px: 18,
        weight: 400,
        color: ink,
        single_line: false,
    };
    let letter_fitted = fit_text(
        &mut text_ctx,
        &normalize_card_text(&draft.letter, 240),
        BoxRect::new(pad_x, letter_y, content_w, max_letter_h),
        &letter_style,
    );
    let content_bottom = letter_y + letter_fitted.height;
    let tear_y = (content_bottom + TICKET_TEAR_GAP)
        .max(cy + TICKET_MIN_TEAR_OFFSET)
        .min(tear_y_max);
    let card_bottom = tear_y + TICKET_STUB_H + TICKET_BOTTOM_PAD;
    let ch = card_bottom - cy;
    let height = (card_bottom + TICKET_OUTER_MARGIN) as usize;

    let mut canvas = Canvas::new(WIDTH, height);
    canvas.fill_vertical_gradient(&[(0.0, bg_top), (0.52, bg_mid), (1.0, bg_bot)]);
    let glow_tint = QuoteCardPalette::rgb_bytes(glow_core::theme::blend_over(
        palette.paper_hex,
        0.55,
        palette.bg_hex,
    ));
    canvas.fill_radial_glow(
        220.0,
        210.0,
        280.0,
        glow_tint,
        if palette.is_dark { 0.16 } else { 0.30 },
    );
    canvas.fill_radial_glow(770.0, height as f32 - 220.0, 290.0, accent, 0.16);

    // Ticket body with soft shadow
    for layer in 0..5 {
        let spread = (layer + 1) * 5;
        canvas.fill_rounded_rect(
            BoxRect::new(cx - spread / 2, cy + spread, cw + spread, ch + spread / 2),
            28.0,
            [14, 20, 32],
            (0.055 - layer as f32 * 0.009).max(0.006),
        );
    }
    let card_rect = BoxRect::new(cx, cy, cw, ch);
    canvas.fill_rounded_rect(card_rect, 26.0, card_bg, card_alpha);
    canvas.stroke_rounded_rect(card_rect, 26.0, 2.2, card_border, 0.65);
    canvas.stroke_rounded_rect(
        BoxRect::new(cx + 16, cy + 16, cw - 32, ch - 32),
        18.0,
        1.2,
        accent,
        0.28,
    );

    // Vintage ticket perforation tear line & semicircular side notches
    for notch_x in [cx as f32, (cx + cw) as f32] {
        canvas.fill_radial_glow(notch_x, tear_y as f32, 24.0, bg_mid, 1.0);
    }
    let mut dash_x = cx + 38;
    while dash_x < cx + cw - 48 {
        canvas.fill_rounded_rect(BoxRect::new(dash_x, tear_y, 16, 3), 1.5, card_border, 0.65);
        dash_x += 28;
    }

    // 页眉胶囊：宽度取实测文字宽度 + 左缩进 + 右留白（与书摘卡同款）
    let header_text = if draft.english {
        "Completion Ticket"
    } else {
        "完读纪念票根"
    };
    let header_style = TextStyle {
        font_family: "Microsoft YaHei UI",
        max_font_px: 18,
        min_font_px: 18,
        weight: 600,
        color: accent_text,
        single_line: true,
    };
    let header_attrs = attrs_for(text_ctx.font_system, &header_style);
    let header_w = measure_text_width(&mut *text_ctx.font_system, header_text, 18, &header_attrs)
        .ceil() as i32;
    let pill_w = header_w + PILL_TEXT_INSET + PILL_TRAILING_PAD;
    canvas.fill_rounded_rect(
        BoxRect::new(pad_x, cy + 52, pill_w, PILL_HEIGHT),
        18.0,
        accent,
        0.14,
    );
    canvas.fill_rounded_rect(BoxRect::new(pad_x + 16, cy + 66, 8, 8), 4.0, accent, 0.92);
    draw_text_block(
        &mut canvas,
        &mut text_ctx,
        header_text,
        BoxRect::new(pad_x + PILL_TEXT_INSET, cy + 58, header_w, 26),
        header_style,
        "ticket_header",
    );
    // 完成日期只出现在右上角这一处（票根上不再重复）
    let header_date = draft.finished_date.trim();
    if !header_date.is_empty() {
        draw_text_block(
            &mut canvas,
            &mut text_ctx,
            header_date,
            BoxRect::new(cx + cw - 224, cy + 58, 162, 28),
            TextStyle {
                font_family: "Microsoft YaHei UI",
                max_font_px: 20,
                min_font_px: 16,
                weight: 500,
                color: muted,
                single_line: true,
            },
            "ticket_date",
        );
    }

    // Book title & author
    let title_formatted = if draft.english {
        draft.title.trim().to_owned()
    } else {
        format!("《{}》", draft.title.trim())
    };
    let title_clean = normalize_card_text(&title_formatted, 46);
    draw_text_block(
        &mut canvas,
        &mut text_ctx,
        &title_clean,
        BoxRect::new(pad_x, cy + 124, content_w, 108),
        TextStyle {
            font_family: "KaiTi",
            max_font_px: 48,
            min_font_px: 28,
            // 400：KaiTi 没有真粗体字面，700 会被回退到通用无衬线（与同卡引文不同字族）
            weight: 400,
            color: ink,
            single_line: false,
        },
        "ticket_title",
    );
    draw_text_block(
        &mut canvas,
        &mut text_ctx,
        draft.author.trim(),
        BoxRect::new(pad_x, cy + 236, content_w, 34),
        TextStyle {
            font_family: "Microsoft YaHei UI",
            max_font_px: 21,
            min_font_px: 17,
            weight: 500,
            color: muted,
            single_line: true,
        },
        "ticket_meta",
    );

    // Optional highlight block
    if let Some(hl) = highlight_text.as_deref() {
        let hl_box = BoxRect::new(pad_x, cy + 298, content_w, 128);
        canvas.fill_rounded_rect(hl_box, 16.0, accent, 0.08);
        canvas.fill_rounded_rect(
            BoxRect::new(pad_x, cy + 298 + 14, 5, 100),
            2.5,
            accent,
            0.85,
        );
        draw_text_block(
            &mut canvas,
            &mut text_ctx,
            hl,
            BoxRect::new(pad_x + 22, cy + 298 + 20, content_w - 36, 92),
            TextStyle {
                font_family: "KaiTi",
                max_font_px: 24,
                min_font_px: 18,
                weight: 400,
                color: ink,
                single_line: false,
            },
            "ticket_highlight",
        );
    }

    // Completion letter（版式已在定高度前排好）
    paint_fitted(
        &mut canvas,
        &mut text_ctx,
        &letter_fitted,
        BoxRect::new(pad_x, letter_y, content_w, max_letter_h),
        &letter_style,
        "ticket_letter",
    );

    // Stub footer + collector seal
    let stub_y = tear_y + TICKET_STUB_OFFSET;
    draw_text_block(
        &mut canvas,
        &mut text_ctx,
        if draft.english {
            "Glow Reading"
        } else {
            "微光阅读"
        },
        BoxRect::new(pad_x, stub_y + 12, 420, 30),
        TextStyle {
            font_family: "Microsoft YaHei UI",
            max_font_px: 22,
            min_font_px: 22,
            weight: 700,
            color: ink,
            single_line: true,
        },
        "ticket_brand",
    );
    draw_text_block(
        &mut canvas,
        &mut text_ctx,
        if draft.english {
            "Close the cover, keep the quiet · Offline archive"
        } else {
            "合上书页，让余温慢下来 · 离线私密珍藏"
        },
        BoxRect::new(pad_x, stub_y + 52, 480, 28),
        TextStyle {
            font_family: "Microsoft YaHei UI",
            max_font_px: 18,
            min_font_px: 18,
            weight: 400,
            color: muted,
            single_line: true,
        },
        "ticket_tagline",
    );
    let seal_rect = BoxRect::new(
        cx + cw - 166,
        stub_y + 6,
        TICKET_SEAL_SIZE,
        TICKET_SEAL_SIZE,
    );
    canvas.fill_rounded_rect(seal_rect, 18.0, seal_bg, TICKET_SEAL_ALPHA);
    canvas.stroke_rounded_rect(
        BoxRect::new(seal_rect.x + 7, seal_rect.y + 7, 88, 88),
        12.0,
        2.0,
        seal_text,
        0.75,
    );
    draw_text_block(
        &mut canvas,
        &mut text_ctx,
        if draft.english { "FIN" } else { "完读" },
        BoxRect::new(seal_rect.x + 17, seal_rect.y + 30, 72, 42),
        TextStyle {
            font_family: "Microsoft YaHei UI",
            max_font_px: if draft.english { 28 } else { 34 },
            min_font_px: if draft.english { 24 } else { 28 },
            weight: 600,
            color: seal_text,
            single_line: true,
        },
        "ticket_seal",
    );

    ensure!(
        text_ctx.requested_chars == 0 || text_ctx.drawn_pixels > 0,
        "系统字体缺少所需字形，未能渲染任何文字像素，已中止导出以免生成空白票根。"
    );
    ensure_safe_area(&text_ctx.trace, "完读票根", height)?;

    let layout = CardLayout {
        height,
        card: card_rect,
        attr_y: 0,
        footer_div_y: tear_y,
        tear_y: Some(tear_y),
        seal: Some(seal_rect),
    };
    Ok((
        encode_png_rgb(WIDTH as u32, height as u32, &canvas.rgb),
        text_ctx.trace,
        layout,
    ))
}

pub fn save_ticket_png(draft: &CompletionTicketDraft, path: &Path) -> Result<()> {
    let bytes = render_ticket_png(draft)?;
    glow_core::store::atomic_write(path, &bytes).context("无法保存完读纪念票根 PNG")
}

/// 正文字族角色（DESIGN §2.3 正文/摘录角色）：优先内嵌或已安装的霞鹜文楷与思源宋体，
/// 缺失时回退到既有书摘卡的 KaiTi 链——「已内嵌」与「未内嵌」两种情况都能正确解析。
const BODY_FONT_ROLE: &str = "GlowBody";
/// 界面字族角色（与既有卡片同一条解析路径）。
const UI_FONT_ROLE: &str = "Microsoft YaHei UI";

/// 字族候选链：按顺序取第一个在字体库里真实存在的字族。
fn font_candidates(requested: &str) -> Vec<&str> {
    match requested {
        "KaiTi" => vec![
            "KaiTi",
            "STKaiti",
            "Kaiti SC",
            "Songti SC",
            "Noto Serif CJK SC",
            "Noto Sans CJK SC",
            "PingFang SC",
            "Microsoft YaHei UI",
            "Microsoft YaHei",
            "WenQuanYi Micro Hei",
            "AR PL UKai CN",
            "DejaVu Serif",
        ],
        BODY_FONT_ROLE => vec![
            "LXGW WenKai",
            "LXGW WenKai GB",
            "霞鹜文楷",
            "Source Han Serif SC",
            "Source Han Serif CN",
            "KaiTi",
            "STKaiti",
            "Kaiti SC",
            "Songti SC",
            "STZhongsong",
            "Noto Serif CJK SC",
            "Noto Sans CJK SC",
            "PingFang SC",
            "Microsoft YaHei UI",
            "Microsoft YaHei",
            "WenQuanYi Micro Hei",
            "AR PL UKai CN",
            "DejaVu Serif",
        ],
        UI_FONT_ROLE => vec![
            "Microsoft YaHei UI",
            "Microsoft YaHei",
            "PingFang SC",
            "Hiragino Sans GB",
            "Noto Sans CJK SC",
            "Noto Serif CJK SC",
            "WenQuanYi Micro Hei",
            "DejaVu Sans",
        ],
        "Consolas" => vec![
            "Consolas",
            "SF Mono",
            "Menlo",
            "JetBrains Mono",
            "DejaVu Sans Mono",
            "Noto Sans Mono",
            "Liberation Mono",
        ],
        _ => vec![
            requested,
            "Noto Sans CJK SC",
            "PingFang SC",
            "Microsoft YaHei UI",
            "DejaVu Sans",
        ],
    }
}

/// 按候选顺序取第一个可用字族；可用性由 `is_available` 判定（生产路径查 fontdb，
/// 回归测试传合成字族表，覆盖「已内嵌 / 未内嵌」两条分支）。
fn first_available<'a, F>(candidates: &[&'a str], is_available: F) -> Option<&'a str>
where
    F: Fn(&str) -> bool,
{
    candidates.iter().copied().find(|name| is_available(name))
}

fn resolve_font_family<'a>(db: &fontdb::Database, requested: &'a str) -> Family<'a> {
    let picked = first_available(&font_candidates(requested), |name| {
        let query = fontdb::Query {
            families: &[fontdb::Family::Name(name)],
            ..Default::default()
        };
        db.query(&query).is_some()
    });
    if let Some(name) = picked {
        return Family::Name(name);
    }
    match requested {
        "KaiTi" | BODY_FONT_ROLE => Family::Serif,
        "Consolas" => Family::Monospace,
        _ => Family::SansSerif,
    }
}

/// Pure-Rust RFC 2083 + RFC 1950/1951 PNG encoder (RGB8, PNG Sub filter + Fixed-Huffman RLE deflate).
fn encode_png_rgb(width: u32, height: u32, rgb: &[u8]) -> Vec<u8> {
    let stride = (width as usize) * 3;
    let mut filtered = Vec::with_capacity((stride + 1) * (height as usize));
    for y in 0..height as usize {
        // Filter type 1 (Sub) turns smooth gradients & solid areas into long runs of small/zero bytes
        filtered.push(1);
        let row = &rgb[y * stride..(y + 1) * stride];
        for i in 0..stride {
            let left = if i >= 3 { row[i - 3] } else { 0 };
            filtered.push(row[i].wrapping_sub(left));
        }
    }
    let zlib = zlib_compress_fixed_rle(&filtered);

    let mut out = Vec::with_capacity(zlib.len() + 128);
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(2); // color type: Truecolor RGB
    ihdr.push(0); // compression
    ihdr.push(0); // filter
    ihdr.push(0); // interlace
    write_png_chunk(&mut out, b"IHDR", &ihdr);
    write_png_chunk(&mut out, b"IDAT", &zlib);
    write_png_chunk(&mut out, b"IEND", &[]);
    out
}

fn write_png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = crc32(kind, data);
    out.extend_from_slice(&crc.to_be_bytes());
}

fn crc32(kind: &[u8; 4], data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in kind.iter().chain(data.iter()) {
        c ^= b as u32;
        for _ in 0..8 {
            if (c & 1) != 0 {
                c = (c >> 1) ^ 0xEDB8_8320;
            } else {
                c >>= 1;
            }
        }
    }
    !c
}

fn adler32(data: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

struct BitWriter {
    buf: Vec<u8>,
    acc: u32,
    bits: u8,
}

impl BitWriter {
    fn new(cap: usize) -> Self {
        Self {
            buf: Vec::with_capacity(cap),
            acc: 0,
            bits: 0,
        }
    }

    fn write_bits_lsb(&mut self, value: u32, count: u8) {
        self.acc |= (value & ((1u32 << count) - 1)) << self.bits;
        self.bits += count;
        while self.bits >= 8 {
            self.buf.push((self.acc & 0xFF) as u8);
            self.acc >>= 8;
            self.bits -= 8;
        }
    }

    /// Huffman symbols in DEFLATE are written MSB-first.
    fn write_bits_msb(&mut self, value: u32, count: u8) {
        let mut rev = 0u32;
        for i in 0..count {
            if (value & (1u32 << (count - 1 - i))) != 0 {
                rev |= 1u32 << i;
            }
        }
        self.write_bits_lsb(rev, count);
    }

    fn emit_fixed_litlen(&mut self, sym: u16) {
        match sym {
            0..=143 => self.write_bits_msb(0x30 + sym as u32, 8),
            144..=255 => self.write_bits_msb(0x190 + (sym as u32 - 144), 9),
            256..=279 => self.write_bits_msb(sym as u32 - 256, 7),
            280..=287 => self.write_bits_msb(0xC0 + (sym as u32 - 280), 8),
            _ => unreachable!(),
        }
    }

    fn emit_length_dist(&mut self, length: usize, dist_code: u32) {
        // RFC 1951 length table (lengths 3..=258)
        const LEN_BASE: &[(u16, usize, u8)] = &[
            (257, 3, 0),
            (258, 4, 0),
            (259, 5, 0),
            (260, 6, 0),
            (261, 7, 0),
            (262, 8, 0),
            (263, 9, 0),
            (264, 10, 0),
            (265, 11, 1),
            (266, 13, 1),
            (267, 15, 1),
            (268, 17, 1),
            (269, 19, 2),
            (270, 23, 2),
            (271, 27, 2),
            (272, 31, 2),
            (273, 35, 3),
            (274, 43, 3),
            (275, 51, 3),
            (276, 59, 3),
            (277, 67, 4),
            (278, 83, 4),
            (279, 99, 4),
            (280, 115, 4),
            (281, 131, 5),
            (282, 163, 5),
            (283, 195, 5),
            (284, 227, 5),
            (285, 258, 0),
        ];
        let mut chosen = LEN_BASE[0];
        for &entry in LEN_BASE {
            if length >= entry.1 {
                chosen = entry;
            } else {
                break;
            }
        }
        self.emit_fixed_litlen(chosen.0);
        if chosen.2 > 0 {
            self.write_bits_lsb((length - chosen.1) as u32, chosen.2);
        }
        // Fixed distance codes are 5 bits MSB-first; dist_code 0 = dist 1, dist_code 2 = dist 3
        self.write_bits_msb(dist_code, 5);
    }

    fn finish(mut self) -> Vec<u8> {
        if self.bits > 0 {
            self.buf.push((self.acc & 0xFF) as u8);
        }
        self.buf
    }
}

fn zlib_compress_fixed_rle(data: &[u8]) -> Vec<u8> {
    let mut bw = BitWriter::new(data.len() / 4 + 64);
    // Zlib header: CMF=0x78 (deflate, 32K window), FLG=0x01 (check bits valid, no dict)
    bw.buf.push(0x78);
    bw.buf.push(0x01);
    // BFINAL=1, BTYPE=01 (fixed Huffman)
    bw.write_bits_lsb(1, 1);
    bw.write_bits_lsb(1, 2);

    let mut i = 0usize;
    let n = data.len();
    while i < n {
        // Check distance-1 run (repeated identical byte) and distance-3 run (repeated RGB delta)
        let mut best_len = 0usize;
        let mut best_dist_code = 0u32;
        if i >= 1 {
            let prev = data[i - 1];
            let mut l = 0usize;
            while l < 258 && i + l < n && data[i + l] == prev {
                l += 1;
            }
            if l >= 3 {
                best_len = l;
                best_dist_code = 0; // distance 1
            }
        }
        if i >= 3 && best_len < 258 {
            let mut l = 0usize;
            while l < 258 && i + l < n && data[i + l] == data[i + l - 3] {
                l += 1;
            }
            if l > best_len && l >= 3 {
                best_len = l;
                best_dist_code = 2; // distance 3
            }
        }
        if best_len >= 3 {
            bw.emit_length_dist(best_len, best_dist_code);
            i += best_len;
        } else {
            bw.emit_fixed_litlen(data[i] as u16);
            i += 1;
        }
    }
    bw.emit_fixed_litlen(256); // End-of-block
    let mut out = bw.finish();
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

// ── 书摘卡模板（纸签 / 明信片 / 夜色）与长图（R13 S3：一手验证的分享与付费点）──
//
// 本节是导出 API：UI 入口（模板选择、长图导出）属于别的 lane 的文件，接线前在 bin 目标里
// 全部是 dead_code，因此逐项标 `#[allow(dead_code)]`；接线完成后可整体移除。

/// 新模板共用的光学安全边距（与既有 960 宽卡片的 72px 同值）。
#[allow(dead_code)]
const TEMPLATE_SAFE_MARGIN: i32 = 72;
/// 单卡摘录字数上限（R13 S3：单卡默认 ≤ 300 字，超出改走长图）。
#[allow(dead_code)]
const TEMPLATE_EXCERPT_MAX_CHARS: usize = 300;
/// 批注字数上限（与既有信笺版式一致）。
#[allow(dead_code)]
const TEMPLATE_NOTE_MAX_CHARS: usize = 180;

/// 纸签画布：竖长书签比例 9:16。
#[allow(dead_code)]
const SLIP_WIDTH: usize = 1080;
#[allow(dead_code)]
const SLIP_HEIGHT: usize = 1920;
/// 明信片画布：横版 5:4（把 R13 S3 的 4:5 竖版尺寸转 90°）。
#[allow(dead_code)]
const POSTCARD_WIDTH: usize = 1350;
#[allow(dead_code)]
const POSTCARD_HEIGHT: usize = 1080;
/// 夜色画布：4:5。
#[allow(dead_code)]
const NIGHT_WIDTH: usize = 1080;
#[allow(dead_code)]
const NIGHT_HEIGHT: usize = 1350;
/// 宽幅画布：16:9（R07 S3 第 5 套：Readwise 2026-12-11 新增 Landscape 16:9）。
#[allow(dead_code)]
const WIDE_WIDTH: usize = 1920;
#[allow(dead_code)]
const WIDE_HEIGHT: usize = 1080;

/// 长图固定宽度（R13 S3：宽度固定 1080，按段落数纵向拼接）。
#[allow(dead_code)]
pub const LONG_IMAGE_WIDTH: usize = 1080;
/// 长图允许的划线条数下限 / 上限。
#[allow(dead_code)]
pub const LONG_IMAGE_MIN_HIGHLIGHTS: usize = 3;
#[allow(dead_code)]
pub const LONG_IMAGE_MAX_HIGHLIGHTS: usize = 8;
#[allow(dead_code)]
const LONG_CARD_X: i32 = 90;
#[allow(dead_code)]
const LONG_CARD_W: i32 = 900;
#[allow(dead_code)]
const LONG_CARD_PAD: i32 = 56;
/// 卡片之间的呼吸留白。
#[allow(dead_code)]
const LONG_CARD_GAP: i32 = 48;
/// 单条划线在长图卡片里的最大正文高度（超出则缩字号、再截断为 `……`）。
#[allow(dead_code)]
const LONG_BODY_MAX_H: i32 = 520;
#[allow(dead_code)]
const LONG_OUTER_PAD: i32 = 96;
#[allow(dead_code)]
const LONG_BLOCK_GAP: i32 = 56;

/// 书摘卡模板：`Classic` 是既有 960 宽信笺版式（行为不变），其余三套是新增版式。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum QuoteCardTemplate {
    /// 既有版式：960×(960|1240) 竖版信笺。
    Classic,
    /// 纸签：竖长书签式，带打孔与书签带。
    PaperSlip,
    /// 明信片：横版，带邮戳区与地址线隐喻。
    Postcard,
    /// 夜色：深色卡，暗色纸 + 暖光边。
    Nightfall,
    /// 宽幅：16:9 横版，左栏摘录 + 右栏出处与品牌。
    Wide,
}

#[allow(dead_code)]
impl QuoteCardTemplate {
    pub const ALL: [Self; 5] = [
        Self::Classic,
        Self::PaperSlip,
        Self::Postcard,
        Self::Nightfall,
        Self::Wide,
    ];

    pub fn label_for(self, en: bool) -> &'static str {
        match (self, en) {
            (Self::Classic, false) => "信笺",
            (Self::PaperSlip, false) => "纸签",
            (Self::Postcard, false) => "明信片",
            (Self::Nightfall, false) => "夜色",
            (Self::Wide, false) => "宽幅",
            (Self::Classic, true) => "Stationery",
            (Self::PaperSlip, true) => "Paper Slip",
            (Self::Postcard, true) => "Postcard",
            (Self::Nightfall, true) => "Nightfall",
            (Self::Wide, true) => "Wide",
        }
    }
}

/// 模板导出结果的画布尺寸（供调用方与回归测试核对，不写死像素）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub struct TemplateLayout {
    pub width: usize,
    pub height: usize,
}

/// 长图草稿：同一本书的 3–8 条划线 + 书名与作者页眉。
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct QuoteLongImageDraft {
    pub book_title: String,
    pub author: String,
    pub highlights: Vec<String>,
    pub style: QuoteCardStyle,
    pub inherited_palette: Option<QuoteCardPalette>,
    pub english: bool,
}

#[allow(dead_code)]
impl QuoteLongImageDraft {
    pub fn resolved_palette(&self) -> QuoteCardPalette {
        if self.style == QuoteCardStyle::Active
            && let Some(palette) = &self.inherited_palette
        {
            return palette.clone();
        }
        QuoteCardPalette::from_style(self.style)
    }
}

/// 夜色模板的调色板：草稿空间本身是暗色时沿用其令牌；亮色空间改用「雨夜灯笼巷」
/// （现有九套空间之一，暗色纸 + 暖琥珀强调色）。不新造颜色、不写死单主题色（DESIGN §2.2）。
#[allow(dead_code)]
fn nightfall_palette(card: &QuoteCardDraft) -> QuoteCardPalette {
    let palette = card.resolved_palette();
    if palette.is_dark {
        palette
    } else {
        QuoteCardPalette::from_style(QuoteCardStyle::Lantern)
    }
}

/// 按模板渲染书摘卡 PNG。
#[allow(dead_code)]
pub fn render_template_png(card: &QuoteCardDraft, template: QuoteCardTemplate) -> Result<Vec<u8>> {
    let mut font_system = shared_font_system()
        .lock()
        .map_err(|_| anyhow::anyhow!("字体渲染系统锁已损坏"))?;
    let (png, _, _, _) = render_template_traced(
        card,
        template,
        CardRenderOptions::default(),
        &mut font_system,
    )?;
    Ok(png)
}

/// 书摘卡导出选择：四套版式 + 长图（同一本书的 3–8 条划线）。
// 书摘卡 UI 入口尚未接线：导出选择组保留待接线，删掉会丢掉本轮已实现的导出能力。
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuoteCardExport {
    Template(QuoteCardTemplate),
    LongImage,
}

#[allow(dead_code)]
impl QuoteCardExport {
    pub const ALL: [Self; 6] = [
        Self::Template(QuoteCardTemplate::Classic),
        Self::Template(QuoteCardTemplate::PaperSlip),
        Self::Template(QuoteCardTemplate::Postcard),
        Self::Template(QuoteCardTemplate::Nightfall),
        Self::Template(QuoteCardTemplate::Wide),
        Self::LongImage,
    ];

    pub fn label_for(self, en: bool) -> &'static str {
        match self {
            Self::Template(template) => template.label_for(en),
            Self::LongImage => {
                if en {
                    "Long Image"
                } else {
                    "长图"
                }
            }
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|o| *o == self).unwrap_or(0)
    }

    /// 单选组里的前 / 后一项（循环）。
    pub fn step(self, forward: bool) -> Self {
        let len = Self::ALL.len();
        let next = if forward {
            (self.index() + 1) % len
        } else {
            (self.index() + len - 1) % len
        };
        Self::ALL[next]
    }
}

/// 续页上限：超出直接报错，不静默丢字。
// 以下续页导出 API 同样待 UI 入口接线（见 `QuoteCardExport` 的同一条理由）。
#[allow(dead_code)]
pub const TEMPLATE_MAX_PAGES: usize = 24;

/// 续页渲染：正文装不下时把余下文字交给下一页，**不截断成省略号**。
/// 批注只属于第一页；超过 `TEMPLATE_MAX_PAGES` 页直接报错。
#[allow(dead_code)]
pub fn render_template_pages(
    card: &QuoteCardDraft,
    template: QuoteCardTemplate,
    opts: CardRenderOptions<'_>,
) -> Result<Vec<Vec<u8>>> {
    let mut font_system = shared_font_system()
        .lock()
        .map_err(|_| anyhow::anyhow!("字体渲染系统锁已损坏"))?;
    let paged = CardRenderOptions {
        paged: true,
        ..opts
    };
    let mut pages = Vec::new();
    let mut current = card.clone();
    for page in 0..TEMPLATE_MAX_PAGES {
        let (png, _, _, overflow) =
            render_template_traced(&current, template, paged, &mut font_system)?;
        pages.push(png);
        match overflow {
            Some(rest) if !rest.trim().is_empty() => {
                ensure!(
                    page + 1 < TEMPLATE_MAX_PAGES,
                    "摘录过长：续页超过 {TEMPLATE_MAX_PAGES} 页上限，已中止导出以免丢字。"
                );
                current.text = rest;
                current.note = None;
            }
            _ => return Ok(pages),
        }
    }
    Ok(pages)
}

/// 续页导出：第一页写 `path`，后续页写同目录的 `<stem>-<页码>.<ext>`；返回实际写出的路径。
#[allow(dead_code)]
pub fn save_template_pages(
    card: &QuoteCardDraft,
    template: QuoteCardTemplate,
    opts: CardRenderOptions<'_>,
    path: &Path,
) -> Result<Vec<std::path::PathBuf>> {
    let pages = render_template_pages(card, template, opts)?;
    let mut written = Vec::with_capacity(pages.len());
    for (idx, bytes) in pages.iter().enumerate() {
        let target = if idx == 0 {
            path.to_path_buf()
        } else {
            page_path(path, idx + 1)
        };
        glow_core::store::atomic_write(&target, bytes).context("无法保存微光书摘卡模板 PNG")?;
        written.push(target);
    }
    Ok(written)
}

/// 续页文件名：`<stem>-<页码>.<ext>`（页码从 2 起）。
#[allow(dead_code)]
fn page_path(base: &Path, page: usize) -> std::path::PathBuf {
    let stem = base
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("glow-quote-card");
    let ext = base.extension().and_then(|s| s.to_str()).unwrap_or("png");
    base.with_file_name(format!("{stem}-{page}.{ext}"))
}

#[allow(dead_code)]
pub fn save_template_png(
    card: &QuoteCardDraft,
    template: QuoteCardTemplate,
    path: &Path,
) -> Result<()> {
    let bytes = render_template_png(card, template)?;
    glow_core::store::atomic_write(path, &bytes).context("无法保存微光书摘卡模板 PNG")
}

/// 渲染长图 PNG（同一本书的 3–8 条划线，页眉书名与作者，页脚「微光阅读」）。
#[allow(dead_code)]
pub fn render_long_png(draft: &QuoteLongImageDraft) -> Result<Vec<u8>> {
    let mut font_system = shared_font_system()
        .lock()
        .map_err(|_| anyhow::anyhow!("字体渲染系统锁已损坏"))?;
    let (png, _, _) = render_long_traced(draft, &mut font_system)?;
    Ok(png)
}

#[allow(dead_code)]
pub fn save_long_png(draft: &QuoteLongImageDraft, path: &Path) -> Result<()> {
    let bytes = render_long_png(draft)?;
    glow_core::store::atomic_write(path, &bytes).context("无法保存微光书摘长图 PNG")
}

#[allow(dead_code)]
fn render_template_traced(
    card: &QuoteCardDraft,
    template: QuoteCardTemplate,
    opts: CardRenderOptions<'_>,
    font_system: &mut FontSystem,
) -> Result<TracedTemplate> {
    match template {
        QuoteCardTemplate::Classic => {
            let (png, trace, layout, overflow) = render_quote_traced(card, opts, font_system)?;
            Ok((
                png,
                trace,
                TemplateLayout {
                    width: WIDTH,
                    height: layout.height,
                },
                overflow,
            ))
        }
        QuoteCardTemplate::PaperSlip => render_slip_traced(card, opts, font_system),
        QuoteCardTemplate::Postcard => render_postcard_traced(card, opts, font_system),
        QuoteCardTemplate::Nightfall => render_nightfall_traced(card, opts, font_system),
        QuoteCardTemplate::Wide => render_wide_traced(card, opts, font_system),
    }
}

/// 纸面卡片：外侧软阴影 + 纸面 + 结构边线。颜色全部来自 palette，不写死单主题色。
#[allow(dead_code)]
fn paint_paper_card(
    canvas: &mut Canvas,
    rect: BoxRect,
    radius: f32,
    palette: &QuoteCardPalette,
    card_alpha: f32,
) {
    let paper = QuoteCardPalette::rgb_bytes(palette.paper_hex);
    let border = QuoteCardPalette::rgb_bytes(palette.border_hex);
    let shadow = QuoteCardPalette::rgb_bytes(if palette.is_dark {
        glow_core::theme::blend_over(0x080c12, 0.55, palette.bg_hex)
    } else {
        palette.text_hex
    });
    for layer in 0..6 {
        let spread = (layer + 1) * 5;
        let shadow_alpha = if palette.is_dark {
            0.09 - layer as f32 * 0.012
        } else {
            0.042 - layer as f32 * 0.0055
        };
        canvas.fill_rounded_rect(
            BoxRect::new(
                rect.x - spread / 2,
                rect.y + spread,
                rect.w + spread,
                rect.h + spread / 2,
            ),
            radius + 4.0,
            shadow,
            shadow_alpha.max(0.005),
        );
    }
    canvas.fill_rounded_rect(rect, radius, paper, card_alpha);
    canvas.stroke_rounded_rect(rect, radius, 2.0, border, 0.55);
}

/// 页眉胶囊的装饰圆点颜色：有墨色时用墨色（对当前纸面 ≥ 3:1），否则用 accent。
fn header_dot_color(surfaces: &[u32], accent: [u8; 3], ink: Option<&CardInk>) -> [u8; 3] {
    match ink {
        Some(ink) => {
            QuoteCardPalette::rgb_bytes(contrast_safe(ink.hex, surfaces, GRAPHIC_CONTRAST_MIN))
        }
        None => accent,
    }
}

/// 页眉胶囊：装饰圆点 + 实测文字宽度（与既有信笺版式同一套几何）。
// 与下方 `draw_quote_group` 同一处理：参数逐个对应版式几何与颜色，收成结构体会把调用处的
// 版式读法拆散，保留逐参形式并按仓库惯例放行。
#[allow(clippy::too_many_arguments)]
#[allow(dead_code)]
fn draw_header_pill(
    canvas: &mut Canvas,
    ctx: &mut TextCtx<'_>,
    text: &str,
    x: i32,
    y: i32,
    accent: [u8; 3],
    accent_text: [u8; 3],
    dot: [u8; 3],
) -> i32 {
    let style = TextStyle {
        font_family: UI_FONT_ROLE,
        max_font_px: 19,
        min_font_px: 19,
        weight: 600,
        color: accent_text,
        single_line: true,
    };
    let attrs = attrs_for(ctx.font_system, &style);
    let text_w = measure_text_width(&mut *ctx.font_system, text, 19, &attrs).ceil() as i32;
    let pill_w = text_w + PILL_TEXT_INSET + PILL_TRAILING_PAD;
    canvas.fill_rounded_rect(BoxRect::new(x, y, pill_w, PILL_HEIGHT), 18.0, accent, 0.14);
    canvas.fill_rounded_rect(BoxRect::new(x + 16, y + 14, 8, 8), 4.0, dot, 0.92);
    draw_text_block(
        canvas,
        ctx,
        text,
        BoxRect::new(x + PILL_TEXT_INSET, y + 5, text_w, 28),
        style,
        "header_tag",
    );
    pill_w
}

/// 引号装饰 + 正文 + 可选批注：整组在给定区域内垂直居中（与既有信笺版式同一套节奏）。
#[allow(clippy::too_many_arguments)]
#[allow(dead_code)]
fn draw_quote_group(
    canvas: &mut Canvas,
    ctx: &mut TextCtx<'_>,
    region: BoxRect,
    quote: &str,
    note: Option<&str>,
    body_style: TextStyle<'_>,
    note_style: TextStyle<'_>,
    accent: [u8; 3],
    accent_text: [u8; 3],
    note_bg: [u8; 3],
    english: bool,
) -> i32 {
    let note_text = note
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(|n| normalize_card_text(n, TEMPLATE_NOTE_MAX_CHARS));
    let note_fitted = note_text.as_ref().map(|n| {
        fit_text(
            ctx,
            n,
            BoxRect::new(region.x + 24, 0, region.w - 48, 120),
            &note_style,
        )
    });
    let note_box_h = note_fitted
        .as_ref()
        .map(|f| (f.height + 64).clamp(108, 184))
        .unwrap_or(0);
    let note_block_h = if note_fitted.is_some() {
        NOTE_GAP + note_box_h
    } else {
        0
    };
    let body_box_h = (region.h - QUOTE_ACCENT_H - QUOTE_ACCENT_GAP - note_block_h).max(120);
    let body_fitted = fit_body_text(
        ctx,
        quote,
        BoxRect::new(region.x, 0, region.w, body_box_h),
        &body_style,
    );
    let group_h = QUOTE_ACCENT_H + QUOTE_ACCENT_GAP + body_fitted.height + note_block_h;
    let group_y = region.y + ((region.h - group_h).max(0)) / 2;

    draw_quote_accent(canvas, region.x, group_y, accent);
    let body_y = group_y + QUOTE_ACCENT_H + QUOTE_ACCENT_GAP;
    paint_fitted(
        canvas,
        ctx,
        &body_fitted,
        BoxRect::new(region.x, body_y, region.w, body_box_h),
        &body_style,
        "quote_body",
    );

    if let Some(fitted) = note_fitted.as_ref() {
        let box_y = body_y + body_fitted.height + NOTE_GAP;
        canvas.fill_rounded_rect(
            BoxRect::new(region.x, box_y, region.w, note_box_h),
            18.0,
            note_bg,
            0.92,
        );
        canvas.fill_rounded_rect(
            BoxRect::new(region.x, box_y + 14, 5, note_box_h - 28),
            2.5,
            accent,
            0.90,
        );
        draw_text_block(
            canvas,
            ctx,
            if english {
                "Reader Note"
            } else {
                "读时批注"
            },
            BoxRect::new(region.x + 24, box_y + 16, region.w - 48, 26),
            TextStyle {
                font_family: UI_FONT_ROLE,
                max_font_px: 17,
                min_font_px: 17,
                weight: 600,
                color: accent_text,
                single_line: true,
            },
            "note_label",
        );
        paint_fitted(
            canvas,
            ctx,
            fitted,
            BoxRect::new(region.x + 24, box_y + 48, region.w - 48, note_box_h - 62),
            &note_style,
            "note_body",
        );
    }
    group_h
}

/// 出处：短横 + 单行省略（长书名不与分隔线相撞）。
#[allow(dead_code, clippy::too_many_arguments)]
fn draw_attribution(
    canvas: &mut Canvas,
    ctx: &mut TextCtx<'_>,
    text: &str,
    x: i32,
    y: i32,
    w: i32,
    muted: [u8; 3],
    accent: [u8; 3],
) {
    let single = text.split_whitespace().collect::<Vec<_>>().join(" ");
    canvas.fill_rounded_rect(BoxRect::new(x, y + 14, 34, 3), 1.5, accent, 0.85);
    draw_text_block(
        canvas,
        ctx,
        &single,
        BoxRect::new(x + 48, y, w - 48, 34),
        TextStyle {
            font_family: UI_FONT_ROLE,
            max_font_px: 23,
            min_font_px: 23,
            weight: 500,
            color: muted,
            single_line: true,
        },
        "attribution",
    );
}

/// 页脚：印章 + 「微光阅读」+ 一句说明（不含任何编号、统计或排名）。
#[allow(dead_code, clippy::too_many_arguments)]
fn draw_brand(
    canvas: &mut Canvas,
    ctx: &mut TextCtx<'_>,
    x: i32,
    y: i32,
    w: i32,
    ink: [u8; 3],
    muted: [u8; 3],
    accent: [u8; 3],
    on_accent: [u8; 3],
    english: bool,
) {
    canvas.fill_rounded_rect(BoxRect::new(x, y, 46, 46), 13.0, accent, 0.92);
    draw_text_block(
        canvas,
        ctx,
        if english { "G" } else { "微" },
        BoxRect::new(x + 8, y + 8, 30, 30),
        TextStyle {
            font_family: UI_FONT_ROLE,
            max_font_px: 24,
            min_font_px: 20,
            weight: 600,
            color: on_accent,
            single_line: true,
        },
        "seal_glyph",
    );
    draw_text_block(
        canvas,
        ctx,
        if english {
            "Glow Reading"
        } else {
            "微光阅读"
        },
        BoxRect::new(x + 60, y + 2, w - 60, 28),
        TextStyle {
            font_family: UI_FONT_ROLE,
            max_font_px: 21,
            min_font_px: 21,
            weight: 600,
            color: ink,
            single_line: true,
        },
        "brand",
    );
    draw_text_block(
        canvas,
        ctx,
        if english {
            "A quiet lamp, an open page"
        } else {
            "一盏灯，一本书 · 把触动留给时间"
        },
        BoxRect::new(x + 60, y + 27, w - 60, 24),
        TextStyle {
            font_family: UI_FONT_ROLE,
            max_font_px: 16,
            min_font_px: 16,
            weight: 400,
            color: muted,
            single_line: true,
        },
        "tagline",
    );
}

#[allow(dead_code)]
fn template_body_style(ink: [u8; 3]) -> TextStyle<'static> {
    TextStyle {
        font_family: BODY_FONT_ROLE,
        max_font_px: BODY_MAX_FONT_PX,
        min_font_px: BODY_MIN_FONT_PX,
        weight: 400,
        color: ink,
        single_line: false,
    }
}

#[allow(dead_code)]
fn template_note_style(ink: [u8; 3]) -> TextStyle<'static> {
    TextStyle {
        font_family: UI_FONT_ROLE,
        max_font_px: 21,
        min_font_px: 17,
        weight: 400,
        color: ink,
        single_line: false,
    }
}

/// 纸签：竖长书签式，顶部打孔 + 书签带（带子从画布上缘穿过纸签，从打孔处透出）。
#[allow(dead_code)]
fn render_slip_traced(
    card: &QuoteCardDraft,
    opts: CardRenderOptions<'_>,
    font_system: &mut FontSystem,
) -> Result<TracedTemplate> {
    ensure!(
        font_system.db().faces().next().is_some(),
        "未找到可用系统字体，无法渲染纸签文字，已中止导出以免生成空白图片。"
    );
    let mut ctx = TextCtx::new(font_system);
    ctx.paged = opts.paged;
    let palette = card.resolved_palette();
    let (bg_top_hex, bg_bot_hex) = quote_card_bg_stops(&palette);
    let card_alpha = if palette.is_dark { 0.96 } else { 0.95 };
    let inks = resolve_inks(&palette, card_alpha, bg_top_hex, bg_bot_hex);
    let surfaces = card_surfaces(&palette, card_alpha, bg_top_hex, bg_bot_hex);
    let bg_top = QuoteCardPalette::rgb_bytes(bg_top_hex);
    let bg_mid = QuoteCardPalette::rgb_bytes(palette.bg_hex);
    let bg_bot = QuoteCardPalette::rgb_bytes(bg_bot_hex);
    let accent = QuoteCardPalette::rgb_bytes(palette.accent_hex);
    let card_border = QuoteCardPalette::rgb_bytes(palette.border_hex);
    let note_bg = QuoteCardPalette::rgb_bytes(palette.note_bg_hex);
    let ink = QuoteCardPalette::rgb_bytes(inks.body);
    let muted = QuoteCardPalette::rgb_bytes(inks.muted);
    let accent_text = QuoteCardPalette::rgb_bytes(inks.accent_text);
    let on_accent = QuoteCardPalette::rgb_bytes(inks.on_accent);
    // 书签带与装饰线：对纸面 ≥ 3:1（必要图形门槛），颜色仍由 palette.accent 推导。
    let ribbon = QuoteCardPalette::rgb_bytes(contrast_safe(
        palette.accent_hex,
        &surfaces,
        GRAPHIC_CONTRAST_MIN,
    ));

    let mut canvas = Canvas::new(SLIP_WIDTH, SLIP_HEIGHT);
    canvas.fill_vertical_gradient(&[(0.0, bg_top), (0.50, bg_mid), (1.0, bg_bot)]);
    canvas.fill_radial_glow(
        240.0,
        240.0,
        300.0,
        QuoteCardPalette::rgb_bytes(glow_core::theme::blend_over(
            palette.paper_hex,
            0.55,
            palette.bg_hex,
        )),
        if palette.is_dark { 0.16 } else { 0.34 },
    );
    canvas.fill_radial_glow(
        840.0,
        SLIP_HEIGHT as f32 - 260.0,
        320.0,
        accent,
        if palette.is_dark { 0.14 } else { 0.12 },
    );

    let slip = BoxRect::new(200, 170, 680, 1580);
    let hole_cx = 540.0f32;
    let hole_cy = 268.0f32;
    let hole_r = 26.0f32;
    // 书签带：画在纸签之下，打孔处透出。
    canvas.fill_rounded_rect(
        BoxRect::new(hole_cx as i32 - 23, 0, 46, hole_cy as i32 + 40),
        0.0,
        ribbon,
        1.0,
    );
    paint_paper_card(&mut canvas, slip, 12.0, &palette, card_alpha);
    canvas.stroke_rounded_rect(
        BoxRect::new(slip.x + 16, slip.y + 16, slip.w - 32, slip.h - 32),
        8.0,
        1.2,
        accent,
        0.25,
    );
    canvas.fill_circle(hole_cx, hole_cy, hole_r, ribbon, 1.0);
    canvas.stroke_circle(hole_cx, hole_cy, hole_r, 2.0, card_border, 0.75);

    let pad_x = slip.x + 60;
    let content_w = slip.w - 120;
    let pill_y = slip.y + 128;
    draw_header_pill(
        &mut canvas,
        &mut ctx,
        &palette.header_tag_with_ink(card.english, opts.ink),
        pad_x,
        pill_y,
        accent,
        accent_text,
        header_dot_color(&surfaces, accent, opts.ink),
    );

    let attr_y = slip.y + slip.h - 196;
    let region_top = pill_y + PILL_HEIGHT + 56;
    let region = BoxRect::new(pad_x, region_top, content_w, attr_y - 40 - region_top);
    let quote = normalize_card_text(
        &card.text,
        if opts.paged {
            usize::MAX
        } else {
            TEMPLATE_EXCERPT_MAX_CHARS
        },
    );
    draw_quote_group(
        &mut canvas,
        &mut ctx,
        region,
        &quote,
        card.note.as_deref(),
        template_body_style(ink),
        template_note_style(ink),
        accent,
        accent_text,
        note_bg,
        card.english,
    );

    draw_attribution(
        &mut canvas,
        &mut ctx,
        &card.attribution,
        pad_x,
        attr_y,
        content_w,
        muted,
        accent,
    );
    draw_brand(
        &mut canvas,
        &mut ctx,
        pad_x,
        slip.y + slip.h - 118,
        content_w,
        ink,
        muted,
        accent,
        on_accent,
        card.english,
    );

    ensure!(
        ctx.requested_chars == 0 || ctx.drawn_pixels > 0,
        "系统字体缺少所需字形，未能渲染任何文字像素，已中止导出以免生成空白纸签。"
    );
    ensure_safe_area_in(
        &ctx.trace,
        "纸签",
        SLIP_WIDTH,
        SLIP_HEIGHT,
        TEMPLATE_SAFE_MARGIN,
    )?;
    Ok((
        encode_png_rgb(SLIP_WIDTH as u32, SLIP_HEIGHT as u32, &canvas.rgb),
        ctx.trace,
        TemplateLayout {
            width: SLIP_WIDTH,
            height: SLIP_HEIGHT,
        },
        ctx.overflow,
    ))
}

/// 明信片：横版；左半是留言区（摘录），右半是邮票位 + 邮戳 + 地址线隐喻。
/// 邮戳与邮票位只画几何，**不写日期、编号、面值等任何数据**（零绩效）。
#[allow(dead_code)]
fn render_postcard_traced(
    card: &QuoteCardDraft,
    opts: CardRenderOptions<'_>,
    font_system: &mut FontSystem,
) -> Result<TracedTemplate> {
    ensure!(
        font_system.db().faces().next().is_some(),
        "未找到可用系统字体，无法渲染明信片文字，已中止导出以免生成空白图片。"
    );
    let mut ctx = TextCtx::new(font_system);
    ctx.paged = opts.paged;
    let palette = card.resolved_palette();
    let (bg_top_hex, bg_bot_hex) = quote_card_bg_stops(&palette);
    let card_alpha = if palette.is_dark { 0.96 } else { 0.95 };
    let inks = resolve_inks(&palette, card_alpha, bg_top_hex, bg_bot_hex);
    let surfaces = card_surfaces(&palette, card_alpha, bg_top_hex, bg_bot_hex);
    let bg_top = QuoteCardPalette::rgb_bytes(bg_top_hex);
    let bg_mid = QuoteCardPalette::rgb_bytes(palette.bg_hex);
    let bg_bot = QuoteCardPalette::rgb_bytes(bg_bot_hex);
    let accent = QuoteCardPalette::rgb_bytes(palette.accent_hex);
    let card_border = QuoteCardPalette::rgb_bytes(palette.border_hex);
    let note_bg = QuoteCardPalette::rgb_bytes(palette.note_bg_hex);
    let ink = QuoteCardPalette::rgb_bytes(inks.body);
    let muted = QuoteCardPalette::rgb_bytes(inks.muted);
    let accent_text = QuoteCardPalette::rgb_bytes(inks.accent_text);
    let on_accent = QuoteCardPalette::rgb_bytes(inks.on_accent);
    let decor = QuoteCardPalette::rgb_bytes(contrast_safe(
        palette.accent_hex,
        &surfaces,
        GRAPHIC_CONTRAST_MIN,
    ));

    let mut canvas = Canvas::new(POSTCARD_WIDTH, POSTCARD_HEIGHT);
    canvas.fill_vertical_gradient(&[(0.0, bg_top), (0.50, bg_mid), (1.0, bg_bot)]);
    canvas.fill_radial_glow(
        240.0,
        200.0,
        300.0,
        QuoteCardPalette::rgb_bytes(glow_core::theme::blend_over(
            palette.paper_hex,
            0.55,
            palette.bg_hex,
        )),
        if palette.is_dark { 0.16 } else { 0.32 },
    );
    canvas.fill_radial_glow(
        POSTCARD_WIDTH as f32 - 240.0,
        POSTCARD_HEIGHT as f32 - 220.0,
        320.0,
        accent,
        if palette.is_dark { 0.14 } else { 0.12 },
    );

    let card_rect = BoxRect::new(70, 70, 1210, 940);
    paint_paper_card(&mut canvas, card_rect, 18.0, &palette, card_alpha);
    canvas.stroke_rounded_rect(
        BoxRect::new(
            card_rect.x + 16,
            card_rect.y + 16,
            card_rect.w - 32,
            card_rect.h - 32,
        ),
        12.0,
        1.2,
        accent,
        0.28,
    );

    // 左右分栏线
    let divider_x = 760;
    canvas.fill_rounded_rect(
        BoxRect::new(divider_x, card_rect.y + 72, 2, card_rect.h - 144),
        1.0,
        card_border,
        0.45,
    );

    // 左：留言区
    let pad_x = card_rect.x + 68;
    let content_w = divider_x - 56 - pad_x;
    let pill_y = card_rect.y + 56;
    draw_header_pill(
        &mut canvas,
        &mut ctx,
        &palette.header_tag_with_ink(card.english, opts.ink),
        pad_x,
        pill_y,
        accent,
        accent_text,
        header_dot_color(&surfaces, accent, opts.ink),
    );
    let attr_y = card_rect.y + card_rect.h - 130;
    let region_top = pill_y + PILL_HEIGHT + 48;
    let region = BoxRect::new(pad_x, region_top, content_w, attr_y - 40 - region_top);
    let quote = normalize_card_text(
        &card.text,
        if opts.paged {
            usize::MAX
        } else {
            TEMPLATE_EXCERPT_MAX_CHARS
        },
    );
    draw_quote_group(
        &mut canvas,
        &mut ctx,
        region,
        &quote,
        card.note.as_deref(),
        template_body_style(ink),
        template_note_style(ink),
        accent,
        accent_text,
        note_bg,
        card.english,
    );
    draw_attribution(
        &mut canvas,
        &mut ctx,
        &card.attribution,
        pad_x,
        attr_y,
        content_w,
        muted,
        accent,
    );

    // 右：邮票位 + 邮戳（纯几何，不含日期与编号）+ 地址线
    let right_x = divider_x + 56;
    let right_w = card_rect.x + card_rect.w - 68 - right_x;
    let stamp = BoxRect::new(right_x + right_w - 150, card_rect.y + 64, 150, 184);
    canvas.stroke_rounded_rect(stamp, 6.0, 2.0, decor, 0.85);
    canvas.stroke_rounded_rect(
        BoxRect::new(stamp.x + 12, stamp.y + 12, stamp.w - 24, stamp.h - 24),
        4.0,
        1.2,
        decor,
        0.45,
    );
    let pm_cx = stamp.x as f32 - 30.0;
    let pm_cy = stamp.y as f32 + 92.0;
    canvas.stroke_circle(pm_cx, pm_cy, 58.0, 3.0, decor, 0.85);
    canvas.stroke_circle(pm_cx, pm_cy, 42.0, 1.5, decor, 0.65);
    for k in 0..4 {
        let wave_y = pm_cy - 30.0 + k as f32 * 20.0;
        canvas.stroke_wave(
            pm_cx - 190.0,
            pm_cx - 66.0,
            wave_y,
            4.0,
            44.0,
            2.0,
            decor,
            0.7,
        );
    }
    for k in 0..4 {
        let line_y = card_rect.y + 400 + k * 78;
        canvas.fill_rounded_rect(
            BoxRect::new(right_x, line_y, right_w, 2),
            1.0,
            card_border,
            0.5,
        );
    }

    draw_brand(
        &mut canvas,
        &mut ctx,
        right_x,
        card_rect.y + card_rect.h - 116,
        right_w,
        ink,
        muted,
        accent,
        on_accent,
        card.english,
    );

    ensure!(
        ctx.requested_chars == 0 || ctx.drawn_pixels > 0,
        "系统字体缺少所需字形，未能渲染任何文字像素，已中止导出以免生成空白明信片。"
    );
    ensure_safe_area_in(
        &ctx.trace,
        "明信片",
        POSTCARD_WIDTH,
        POSTCARD_HEIGHT,
        TEMPLATE_SAFE_MARGIN,
    )?;
    Ok((
        encode_png_rgb(POSTCARD_WIDTH as u32, POSTCARD_HEIGHT as u32, &canvas.rgb),
        ctx.trace,
        TemplateLayout {
            width: POSTCARD_WIDTH,
            height: POSTCARD_HEIGHT,
        },
        ctx.overflow,
    ))
}

/// 夜色：深色纸 + 暖光边（描边与上下光带都由该空间的 accent 推导，不写死颜色）。
#[allow(dead_code)]
fn render_nightfall_traced(
    card: &QuoteCardDraft,
    opts: CardRenderOptions<'_>,
    font_system: &mut FontSystem,
) -> Result<TracedTemplate> {
    ensure!(
        font_system.db().faces().next().is_some(),
        "未找到可用系统字体，无法渲染夜色卡文字，已中止导出以免生成空白图片。"
    );
    let mut ctx = TextCtx::new(font_system);
    ctx.paged = opts.paged;
    let palette = nightfall_palette(card);
    let (bg_top_hex, bg_bot_hex) = quote_card_bg_stops(&palette);
    let card_alpha = 0.96;
    let inks = resolve_inks(&palette, card_alpha, bg_top_hex, bg_bot_hex);
    let surfaces = card_surfaces(&palette, card_alpha, bg_top_hex, bg_bot_hex);
    let bg_top = QuoteCardPalette::rgb_bytes(bg_top_hex);
    let bg_mid = QuoteCardPalette::rgb_bytes(palette.bg_hex);
    let bg_bot = QuoteCardPalette::rgb_bytes(bg_bot_hex);
    let accent = QuoteCardPalette::rgb_bytes(palette.accent_hex);
    let card_border = QuoteCardPalette::rgb_bytes(palette.border_hex);
    let note_bg = QuoteCardPalette::rgb_bytes(palette.note_bg_hex);
    let ink = QuoteCardPalette::rgb_bytes(inks.body);
    let muted = QuoteCardPalette::rgb_bytes(inks.muted);
    let accent_text = QuoteCardPalette::rgb_bytes(inks.accent_text);
    let on_accent = QuoteCardPalette::rgb_bytes(inks.on_accent);
    let edge = QuoteCardPalette::rgb_bytes(contrast_safe(
        palette.accent_hex,
        &surfaces,
        GRAPHIC_CONTRAST_MIN,
    ));

    let mut canvas = Canvas::new(NIGHT_WIDTH, NIGHT_HEIGHT);
    canvas.fill_vertical_gradient(&[(0.0, bg_top), (0.50, bg_mid), (1.0, bg_bot)]);
    // 背景上的光晕强度 ≤ 4%（DESIGN §2.2：外侧页角静态暖晕，强度 ≤ 4%）。
    canvas.fill_radial_glow(210.0, 190.0, 320.0, edge, 0.04);
    canvas.fill_radial_glow(
        NIGHT_WIDTH as f32 - 210.0,
        NIGHT_HEIGHT as f32 - 200.0,
        340.0,
        edge,
        0.04,
    );

    let card_rect = BoxRect::new(70, 70, 940, 1210);
    paint_paper_card(&mut canvas, card_rect, 26.0, &palette, card_alpha);
    // 暖光边：三层由实到虚的描边（外两层落在背景上，形成光晕）+ 上下两道光带。
    canvas.stroke_rounded_rect(card_rect, 26.0, 2.5, edge, 0.92);
    canvas.stroke_rounded_rect(
        BoxRect::new(
            card_rect.x - 7,
            card_rect.y - 7,
            card_rect.w + 14,
            card_rect.h + 14,
        ),
        32.0,
        2.0,
        edge,
        0.42,
    );
    canvas.stroke_rounded_rect(
        BoxRect::new(
            card_rect.x - 14,
            card_rect.y - 14,
            card_rect.w + 28,
            card_rect.h + 28,
        ),
        38.0,
        1.5,
        edge,
        0.20,
    );
    let beam_edge = QuoteCardPalette::rgb_bytes(glow_core::theme::blend_over(
        palette.accent_hex,
        0.42,
        palette.paper_hex,
    ));
    let beam_stops: &[(f32, [u8; 3])] = &[(0.0, beam_edge), (0.5, accent), (1.0, beam_edge)];
    canvas.fill_horizontal_gradient_bar(
        card_rect.x + 42,
        card_rect.y + 2,
        card_rect.w - 84,
        5,
        beam_stops,
        0.92,
    );
    canvas.fill_horizontal_gradient_bar(
        card_rect.x + 42,
        card_rect.y + card_rect.h - 7,
        card_rect.w - 84,
        4,
        beam_stops,
        0.68,
    );

    let pad_x = card_rect.x + 68;
    let content_w = card_rect.w - 136;
    let pill_y = card_rect.y + 56;
    draw_header_pill(
        &mut canvas,
        &mut ctx,
        &palette.header_tag_with_ink(card.english, opts.ink),
        pad_x,
        pill_y,
        accent,
        accent_text,
        header_dot_color(&surfaces, accent, opts.ink),
    );
    let footer_div_y = card_rect.y + card_rect.h - 138;
    let attr_y = footer_div_y - 46;
    let region_top = card_rect.y + 150;
    let region = BoxRect::new(pad_x, region_top, content_w, attr_y - 40 - region_top);
    let quote = normalize_card_text(
        &card.text,
        if opts.paged {
            usize::MAX
        } else {
            TEMPLATE_EXCERPT_MAX_CHARS
        },
    );
    draw_quote_group(
        &mut canvas,
        &mut ctx,
        region,
        &quote,
        card.note.as_deref(),
        template_body_style(ink),
        template_note_style(ink),
        accent,
        accent_text,
        note_bg,
        card.english,
    );
    draw_attribution(
        &mut canvas,
        &mut ctx,
        &card.attribution,
        pad_x,
        attr_y,
        content_w,
        muted,
        accent,
    );
    canvas.fill_rounded_rect(
        BoxRect::new(pad_x, footer_div_y, content_w, 2),
        1.0,
        card_border,
        0.45,
    );
    draw_brand(
        &mut canvas,
        &mut ctx,
        pad_x,
        footer_div_y + 30,
        content_w,
        ink,
        muted,
        accent,
        on_accent,
        card.english,
    );

    ensure!(
        ctx.requested_chars == 0 || ctx.drawn_pixels > 0,
        "系统字体缺少所需字形，未能渲染任何文字像素，已中止导出以免生成空白夜色卡。"
    );
    ensure_safe_area_in(
        &ctx.trace,
        "夜色",
        NIGHT_WIDTH,
        NIGHT_HEIGHT,
        TEMPLATE_SAFE_MARGIN,
    )?;
    Ok((
        encode_png_rgb(NIGHT_WIDTH as u32, NIGHT_HEIGHT as u32, &canvas.rgb),
        ctx.trace,
        TemplateLayout {
            width: NIGHT_WIDTH,
            height: NIGHT_HEIGHT,
        },
        ctx.overflow,
    ))
}

/// 宽幅 16:9（R07 S3 第 5 套）：左栏摘录 + 批注，右栏出处与品牌，中间一道竖分隔线。
/// 数值取自 R07 S3 表格：卡片 (96,96,1728,888)、左栏 168/1040、右栏 1296/456、分隔线 x=1248。
#[allow(dead_code)]
fn render_wide_traced(
    card: &QuoteCardDraft,
    opts: CardRenderOptions<'_>,
    font_system: &mut FontSystem,
) -> Result<TracedTemplate> {
    ensure!(
        font_system.db().faces().next().is_some(),
        "未找到可用系统字体，无法渲染宽幅书摘卡文字，已中止导出以免生成空白图片。"
    );
    let mut ctx = TextCtx::new(font_system);
    ctx.paged = opts.paged;
    let palette = card.resolved_palette();
    let (bg_top_hex, bg_bot_hex) = quote_card_bg_stops(&palette);
    let card_alpha = if palette.is_dark { 0.96 } else { 0.95 };
    let inks = resolve_inks(&palette, card_alpha, bg_top_hex, bg_bot_hex);
    let surfaces = card_surfaces(&palette, card_alpha, bg_top_hex, bg_bot_hex);
    let bg_top = QuoteCardPalette::rgb_bytes(bg_top_hex);
    let bg_mid = QuoteCardPalette::rgb_bytes(palette.bg_hex);
    let bg_bot = QuoteCardPalette::rgb_bytes(bg_bot_hex);
    let accent = QuoteCardPalette::rgb_bytes(palette.accent_hex);
    let note_bg = QuoteCardPalette::rgb_bytes(palette.note_bg_hex);
    let ink = QuoteCardPalette::rgb_bytes(inks.body);
    let muted = QuoteCardPalette::rgb_bytes(inks.muted);
    let accent_text = QuoteCardPalette::rgb_bytes(inks.accent_text);
    let on_accent = QuoteCardPalette::rgb_bytes(inks.on_accent);
    let decor = QuoteCardPalette::rgb_bytes(contrast_safe(
        palette.accent_hex,
        &surfaces,
        GRAPHIC_CONTRAST_MIN,
    ));

    let mut canvas = Canvas::new(WIDE_WIDTH, WIDE_HEIGHT);
    canvas.fill_vertical_gradient(&[(0.0, bg_top), (0.50, bg_mid), (1.0, bg_bot)]);
    canvas.fill_radial_glow(
        320.0,
        240.0,
        380.0,
        QuoteCardPalette::rgb_bytes(glow_core::theme::blend_over(
            palette.paper_hex,
            0.55,
            palette.bg_hex,
        )),
        if palette.is_dark { 0.16 } else { 0.32 },
    );
    canvas.fill_radial_glow(
        WIDE_WIDTH as f32 - 320.0,
        WIDE_HEIGHT as f32 - 240.0,
        400.0,
        accent,
        if palette.is_dark { 0.14 } else { 0.12 },
    );

    let card_rect = BoxRect::new(96, 96, 1728, 888);
    paint_paper_card(&mut canvas, card_rect, 30.0, &palette, card_alpha);

    // 竖分隔线：用对比度安全的 decor 色（必要图形 ≥ 3:1），不用低透明度的 border。
    let divider_x = 1248;
    canvas.fill_rounded_rect(BoxRect::new(divider_x, 168, 2, 744), 1.0, decor, 0.85);

    // 左栏：页眉胶囊 + 摘录 / 批注（整组垂直居中）。
    let pad_x = 168;
    let content_w = 1040;
    let pill_y = 152;
    draw_header_pill(
        &mut canvas,
        &mut ctx,
        &palette.header_tag_with_ink(card.english, opts.ink),
        pad_x,
        pill_y,
        accent,
        accent_text,
        header_dot_color(&surfaces, accent, opts.ink),
    );
    let region = BoxRect::new(pad_x, 236, content_w, 820 - 236);
    let quote = normalize_card_text(
        &card.text,
        if opts.paged {
            usize::MAX
        } else {
            TEMPLATE_EXCERPT_MAX_CHARS
        },
    );
    draw_quote_group(
        &mut canvas,
        &mut ctx,
        region,
        &quote,
        card.note.as_deref(),
        template_body_style(ink),
        template_note_style(ink),
        accent,
        accent_text,
        note_bg,
        card.english,
    );

    // 右栏：出处 + 品牌（不含任何编号、条数、日期或统计）。
    let right_x = 1296;
    let right_w = 456;
    draw_attribution(
        &mut canvas,
        &mut ctx,
        &card.attribution,
        right_x,
        236,
        right_w,
        muted,
        accent,
    );
    draw_brand(
        &mut canvas,
        &mut ctx,
        right_x,
        868,
        right_w,
        ink,
        muted,
        accent,
        on_accent,
        card.english,
    );

    ensure!(
        ctx.requested_chars == 0 || ctx.drawn_pixels > 0,
        "系统字体缺少所需字形，未能渲染任何文字像素，已中止导出以免生成空白宽幅卡。"
    );
    ensure_safe_area_in(
        &ctx.trace,
        "宽幅",
        WIDE_WIDTH,
        WIDE_HEIGHT,
        TEMPLATE_SAFE_MARGIN,
    )?;
    Ok((
        encode_png_rgb(WIDE_WIDTH as u32, WIDE_HEIGHT as u32, &canvas.rgb),
        ctx.trace,
        TemplateLayout {
            width: WIDE_WIDTH,
            height: WIDE_HEIGHT,
        },
        ctx.overflow,
    ))
}

/// 长图：页眉（书名 + 作者）→ 3–8 张划线卡（卡间呼吸留白）→ 页脚「微光阅读」。
/// 全文不出现编号、条数、时长、排名或任何统计（零绩效）。
#[allow(dead_code)]
fn render_long_traced(
    draft: &QuoteLongImageDraft,
    font_system: &mut FontSystem,
) -> Result<(Vec<u8>, Vec<TracedText>, TemplateLayout)> {
    ensure!(
        font_system.db().faces().next().is_some(),
        "未找到可用系统字体，无法渲染长图文字，已中止导出以免生成空白图片。"
    );
    let highlights: Vec<String> = draft
        .highlights
        .iter()
        .map(|h| normalize_card_text(h, TEMPLATE_EXCERPT_MAX_CHARS))
        .filter(|h| !h.is_empty())
        .collect();
    ensure!(
        (LONG_IMAGE_MIN_HIGHLIGHTS..=LONG_IMAGE_MAX_HIGHLIGHTS).contains(&highlights.len()),
        "长图需要 {LONG_IMAGE_MIN_HIGHLIGHTS}–{LONG_IMAGE_MAX_HIGHLIGHTS} 条划线，当前 {} 条",
        highlights.len()
    );

    let mut ctx = TextCtx::new(font_system);
    let palette = draft.resolved_palette();
    let (bg_top_hex, bg_bot_hex) = quote_card_bg_stops(&palette);
    let card_alpha = if palette.is_dark { 0.96 } else { 0.95 };
    let inks = resolve_inks(&palette, card_alpha, bg_top_hex, bg_bot_hex);
    // 页眉与页脚直接落在背景上（不在纸卡里），墨色按背景合成面重新推导。
    let bg_surfaces = [bg_top_hex, palette.bg_hex, bg_bot_hex];
    let header_ink = QuoteCardPalette::rgb_bytes(contrast_safe(
        palette.text_hex,
        &bg_surfaces,
        BODY_CONTRAST_MIN,
    ));
    let header_muted = QuoteCardPalette::rgb_bytes(contrast_safe(
        palette.muted_hex,
        &bg_surfaces,
        AUX_CONTRAST_MIN,
    ));
    let bg_top = QuoteCardPalette::rgb_bytes(bg_top_hex);
    let bg_mid = QuoteCardPalette::rgb_bytes(palette.bg_hex);
    let bg_bot = QuoteCardPalette::rgb_bytes(bg_bot_hex);
    let accent = QuoteCardPalette::rgb_bytes(palette.accent_hex);
    let ink = QuoteCardPalette::rgb_bytes(inks.body);
    let on_accent = QuoteCardPalette::rgb_bytes(inks.on_accent);

    let pad_x = LONG_CARD_X + LONG_CARD_PAD;
    let content_w = LONG_CARD_W - LONG_CARD_PAD * 2;

    let title = if draft.english {
        draft.book_title.trim().to_owned()
    } else {
        format!("《{}》", draft.book_title.trim())
    };
    let title_style = TextStyle {
        font_family: BODY_FONT_ROLE,
        max_font_px: 44,
        min_font_px: 28,
        weight: 400,
        color: header_ink,
        single_line: false,
    };
    let title_fitted = fit_text(
        &mut ctx,
        &normalize_card_text(&title, 60),
        BoxRect::new(pad_x, 0, content_w, 132),
        &title_style,
    );
    let author_style = TextStyle {
        font_family: UI_FONT_ROLE,
        max_font_px: 22,
        min_font_px: 18,
        weight: 500,
        color: header_muted,
        single_line: true,
    };
    let author_fitted = fit_text(
        &mut ctx,
        draft.author.trim(),
        BoxRect::new(pad_x, 0, content_w, 34),
        &author_style,
    );

    let body_style = TextStyle {
        font_family: BODY_FONT_ROLE,
        max_font_px: 30,
        min_font_px: 20,
        weight: 400,
        color: ink,
        single_line: false,
    };
    let bodies: Vec<Fitted> = highlights
        .iter()
        .map(|h| {
            fit_text(
                &mut ctx,
                h,
                BoxRect::new(pad_x, 0, content_w, LONG_BODY_MAX_H),
                &body_style,
            )
        })
        .collect();
    let card_heights: Vec<i32> = bodies
        .iter()
        .map(|f| (f.height + LONG_CARD_PAD * 2).max(200))
        .collect();

    let header_top = LONG_OUTER_PAD;
    let header_h = title_fitted.height + 16 + author_fitted.height;
    let cards_top = header_top + header_h + LONG_BLOCK_GAP;
    let cards_h: i32 =
        card_heights.iter().sum::<i32>() + LONG_CARD_GAP * (card_heights.len() as i32 - 1).max(0);
    let footer_top = cards_top + cards_h + LONG_BLOCK_GAP;
    let footer_h = 46;
    let height = (footer_top + footer_h + LONG_OUTER_PAD) as usize;

    let mut canvas = Canvas::new(LONG_IMAGE_WIDTH, height);
    canvas.fill_vertical_gradient(&[(0.0, bg_top), (0.50, bg_mid), (1.0, bg_bot)]);

    // 页眉：短横 + 书名 + 作者
    canvas.fill_rounded_rect(
        BoxRect::new(pad_x, header_top - 26, 34, 3),
        1.5,
        accent,
        0.85,
    );
    paint_fitted(
        &mut canvas,
        &mut ctx,
        &title_fitted,
        BoxRect::new(pad_x, header_top, content_w, title_fitted.height),
        &title_style,
        "long_header_title",
    );
    paint_fitted(
        &mut canvas,
        &mut ctx,
        &author_fitted,
        BoxRect::new(pad_x, header_top + title_fitted.height + 16, content_w, 34),
        &author_style,
        "long_header_author",
    );

    // 划线卡：卡间留白 = LONG_CARD_GAP；卡内左侧一道 accent 竖线，无编号。
    let mut y = cards_top;
    for (fitted, card_h) in bodies.iter().zip(card_heights.iter()) {
        let rect = BoxRect::new(LONG_CARD_X, y, LONG_CARD_W, *card_h);
        paint_paper_card(&mut canvas, rect, 20.0, &palette, card_alpha);
        canvas.fill_rounded_rect(
            BoxRect::new(LONG_CARD_X + 28, y + 28, 4, *card_h - 56),
            2.0,
            accent,
            0.85,
        );
        paint_fitted(
            &mut canvas,
            &mut ctx,
            fitted,
            BoxRect::new(pad_x, y + LONG_CARD_PAD, content_w, fitted.height),
            &body_style,
            "long_body",
        );
        y += *card_h + LONG_CARD_GAP;
    }

    // 页脚：印章 + 「微光阅读」字样
    canvas.fill_rounded_rect(BoxRect::new(pad_x, footer_top, 46, 46), 13.0, accent, 0.92);
    draw_text_block(
        &mut canvas,
        &mut ctx,
        if draft.english { "G" } else { "微" },
        BoxRect::new(pad_x + 8, footer_top + 8, 30, 30),
        TextStyle {
            font_family: UI_FONT_ROLE,
            max_font_px: 24,
            min_font_px: 20,
            weight: 600,
            color: on_accent,
            single_line: true,
        },
        "long_footer_seal",
    );
    draw_text_block(
        &mut canvas,
        &mut ctx,
        if draft.english {
            "Glow Reading"
        } else {
            "微光阅读"
        },
        BoxRect::new(pad_x + 60, footer_top + 8, content_w - 60, 30),
        TextStyle {
            font_family: UI_FONT_ROLE,
            max_font_px: 22,
            min_font_px: 22,
            weight: 600,
            color: header_ink,
            single_line: true,
        },
        "long_footer_brand",
    );

    ensure!(
        ctx.requested_chars == 0 || ctx.drawn_pixels > 0,
        "系统字体缺少所需字形，未能渲染任何文字像素，已中止导出以免生成空白长图。"
    );
    ensure_safe_area_in(
        &ctx.trace,
        "长图",
        LONG_IMAGE_WIDTH,
        height,
        TEMPLATE_SAFE_MARGIN,
    )?;
    Ok((
        encode_png_rgb(LONG_IMAGE_WIDTH as u32, height as u32, &canvas.rgb),
        ctx.trace,
        TemplateLayout {
            width: LONG_IMAGE_WIDTH,
            height,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 字形侧边/下伸部允许越过排版盒的像素（cosmic-text 以字形前进宽度排版）。
    const INK_BOX_TOLERANCE: i32 = 6;

    fn font_system() -> std::sync::MutexGuard<'static, FontSystem> {
        shared_font_system()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn quote_render(draft: &QuoteCardDraft) -> (Vec<u8>, Vec<TracedText>, CardLayout) {
        let mut fs = font_system();
        let (png, trace, layout, _) =
            render_quote_traced(draft, CardRenderOptions::default(), &mut fs)
                .expect("render quote card png");
        (png, trace, layout)
    }

    fn ticket_render(draft: &CompletionTicketDraft) -> (Vec<u8>, Vec<TracedText>, CardLayout) {
        let mut fs = font_system();
        render_ticket_traced(draft, &mut fs).expect("render ticket png")
    }

    fn role<'a>(trace: &'a [TracedText], role: &str) -> &'a TracedText {
        trace
            .iter()
            .find(|t| t.role == role)
            .unwrap_or_else(|| panic!("missing traced role {role}"))
    }

    /// 真实光栅化后的墨迹必须落在光学安全区内，且不溢出排版盒。
    fn assert_inside_safe_area(trace: &[TracedText], label: &str, height: usize) {
        for t in trace {
            assert!(
                t.box_x >= SAFE_MARGIN_X
                    && t.box_x + t.box_w <= WIDTH as i32 - SAFE_MARGIN_X
                    && t.box_y >= SAFE_MARGIN_Y
                    && t.box_y + t.box_h <= height as i32 - SAFE_MARGIN_Y,
                "{label}/{}: 排版盒 {:?} 越出安全区",
                t.role,
                (t.box_x, t.box_y, t.box_w, t.box_h)
            );
            if let Some((x0, y0, x1, y1)) = t.ink {
                assert!(
                    x0 >= SAFE_MARGIN_X
                        && x1 <= WIDTH as i32 - SAFE_MARGIN_X
                        && y0 >= SAFE_MARGIN_Y
                        && y1 <= height as i32 - SAFE_MARGIN_Y,
                    "{label}/{}: 墨迹 {:?} 越出安全区",
                    t.role,
                    (x0, y0, x1, y1)
                );
                assert!(
                    x0 >= t.box_x - INK_BOX_TOLERANCE
                        && x1 < t.box_x + t.box_w + INK_BOX_TOLERANCE
                        && y0 >= t.box_y - INK_BOX_TOLERANCE
                        && y1 < t.box_y + t.box_h + INK_BOX_TOLERANCE,
                    "{label}/{}: 墨迹 {:?} 溢出排版盒 {:?}",
                    t.role,
                    (x0, y0, x1, y1),
                    (t.box_x, t.box_y, t.box_w, t.box_h)
                );
            }
        }
    }

    /// 行首行尾禁则 + 中文行长上限。
    fn assert_kinsoku_and_line_length(trace: &[TracedText], roles: &[&str], label: &str) {
        for name in roles {
            let t = role(trace, name);
            for line in &t.lines {
                let chars: Vec<char> = line.chars().collect();
                if chars.is_empty() {
                    continue;
                }
                assert!(
                    !LINE_START_FORBIDDEN.contains(&chars[0]),
                    "{label}/{name}: 行首出现禁则标点 {line:?}"
                );
                assert!(
                    !LINE_END_FORBIDDEN.contains(&chars[chars.len() - 1]),
                    "{label}/{name}: 行尾出现禁则标点 {line:?}"
                );
                let wide = chars.iter().filter(|c| is_cjk_wide(**c)).count();
                assert!(
                    wide <= MAX_CJK_CHARS_PER_LINE,
                    "{label}/{name}: 一行 {wide} 个全角字，超过上限 {MAX_CJK_CHARS_PER_LINE}：{line:?}"
                );
            }
        }
    }

    #[test]
    fn renders_valid_png_for_all_styles_and_maps_glow_space_themes() {
        assert_eq!(QuoteCardStyle::ALL.len(), 9);
        assert_eq!(QuoteCardStyle::from_theme_id("forest"), QuoteCardStyle::Sky);
        assert_eq!(
            QuoteCardStyle::from_theme_id("paper"),
            QuoteCardStyle::Paper
        );
        assert_eq!(
            QuoteCardStyle::from_theme_id("night"),
            QuoteCardStyle::Night
        );
        assert_eq!(
            QuoteCardStyle::from_theme_id("prism"),
            QuoteCardStyle::Prism
        );
        assert_eq!(
            QuoteCardStyle::from_theme_id("custom-midnight"),
            QuoteCardStyle::Active
        );
        assert_eq!(
            QuoteCardStyle::from_theme_id("totoro"),
            QuoteCardStyle::Totoro
        );
        assert_eq!(
            QuoteCardStyle::from_theme_id("spirited"),
            QuoteCardStyle::Spirited
        );
        assert_eq!(QuoteCardStyle::from_theme_id("howl"), QuoteCardStyle::Howl);
        assert_eq!(QuoteCardStyle::from_theme_id("kiki"), QuoteCardStyle::Kiki);
        assert_eq!(
            QuoteCardStyle::from_theme_id("lantern"),
            QuoteCardStyle::Lantern
        );
        for style in QuoteCardStyle::ALL {
            let draft = QuoteCardDraft {
                text: "傍晚的风从树梢滑下来，把白天的喧嚣留在林子外面。".into(),
                attribution: "《在林间，慢慢来》 · 微光阅读".into(),
                note: Some("这一句读着很安静。".into()),
                style,
                inherited_palette: None,
                english: false,
            };
            let bytes = render_png(&draft).unwrap();
            assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
            assert!(bytes.len() > 10_000, "PNG should contain real image data");
            assert_eq!(&bytes[12..16], b"IHDR");
            let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
            let h = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
            assert_eq!(w, WIDTH as u32);
            assert!(
                h == HEIGHT as u32 || h == SHORT_HEIGHT as u32,
                "画布高度只能是 {HEIGHT} 或 {SHORT_HEIGHT}，实际 {h}"
            );
            assert_eq!(&bytes[bytes.len() - 8..bytes.len() - 4], b"IEND");
        }
    }

    #[test]
    fn stress_long_multiline_cjk_ascii_and_long_attribution_render_cleanly() {
        let long_quote = "云层在蓝天之上缓慢堆叠，像一座安静漂浮的岛屿。\n\n\n\
            Even in a busy world, a quiet page with soft light & warm breeze makes room for breath. \
            窗外的树影摇曳，手边的书页翻过一章又一章；那些被轻轻划下来的句子，\
            会在往后许多个平常的午后重新与你相逢。".repeat(3);
        let long_note = "读到这一段突然想停下来泡一杯茶。\n\n\
            如果文字能像晴空里的流云一样托住疲惫，那每天二十分钟静读就已经非常珍贵。"
            .repeat(2);
        let draft = QuoteCardDraft {
            text: long_quote,
            attribution: "《一座漂浮在蓝天白云之间的超长书名测试示例合集》 · 微光空间原创典藏版"
                .into(),
            note: Some(long_note),
            style: QuoteCardStyle::Sky,
            inherited_palette: None,
            english: false,
        };
        let bytes = render_png(&draft).unwrap();
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(bytes.len() > 20_000);
        if let Ok(path) = std::env::var("GLOW_DUMP_CARD") {
            let _ = std::fs::write(path, &bytes);
        }
        // Empty note & empty text edge cases must not panic
        let empty = QuoteCardDraft {
            text: "   ".into(),
            attribution: "".into(),
            note: Some("   \n  ".into()),
            style: QuoteCardStyle::Prism,
            inherited_palette: None,
            english: false,
        };
        assert!(
            render_png(&empty)
                .unwrap()
                .starts_with(b"\x89PNG\r\n\x1a\n")
        );
    }

    #[test]
    fn renders_completion_ticket_png_cleanly() {
        for style in [
            QuoteCardStyle::Sky,
            QuoteCardStyle::Paper,
            QuoteCardStyle::Lantern,
        ] {
            let draft = CompletionTicketDraft {
                ticket_no: 7,
                title: "赤壁夜游集".into(),
                author: "苏轼".into(),
                finished_date: "2026-11-28".into(),
                reading_minutes: 65,
                highlight: Some("惟江上之清风，与山间之明月，耳得之而为声，目遇之而成色。".into()),
                letter: "恭喜你安静地走完了这本书的最后一页。".into(),
                style,
                palette: None,
                english: false,
            };
            let bytes = render_ticket_png(&draft).unwrap();
            assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
            assert!(bytes.len() > 10_000);
            assert_eq!(&bytes[bytes.len() - 8..bytes.len() - 4], b"IEND");
        }
    }

    fn decode_rgb(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
        let img = image::load_from_memory(bytes).expect("valid PNG").to_rgb8();
        let (w, h) = img.dimensions();
        (w, h, img.into_raw())
    }

    fn measure_edge_px_and_colors(w: u32, h: u32, rgb: &[u8]) -> (usize, usize) {
        let w = w as usize;
        let h = h as usize;
        let mut edge_px = 0usize;
        let mut colors = std::collections::HashSet::new();
        for y in 0..h {
            for x in 0..w {
                let idx = (y * w + x) * 3;
                let (r, g, b) = (rgb[idx], rgb[idx + 1], rgb[idx + 2]);
                if x % 4 == 0 && y % 4 == 0 {
                    colors.insert(((r as u32) << 16) | ((g as u32) << 8) | (b as u32));
                }
                if x + 1 < w && y + 1 < h {
                    let rx = (y * w + x + 1) * 3;
                    let dy = ((y + 1) * w + x) * 3;
                    let diff_x = (r as i32 - rgb[rx] as i32).abs()
                        + (g as i32 - rgb[rx + 1] as i32).abs()
                        + (b as i32 - rgb[rx + 2] as i32).abs();
                    let diff_y = (r as i32 - rgb[dy] as i32).abs()
                        + (g as i32 - rgb[dy + 1] as i32).abs()
                        + (b as i32 - rgb[dy + 2] as i32).abs();
                    if diff_x + diff_y > 48 {
                        edge_px += 1;
                    }
                }
            }
        }
        (edge_px, colors.len())
    }

    fn region_ink_bbox(w: u32, rgb: &[u8], rect: BoxRect) -> Option<(i32, i32)> {
        let w = w as usize;
        // Sample border median/corner background color of the region to detect glyph pixels
        let corner = ((rect.y.max(0) as usize) * w + (rect.x.max(0) as usize)) * 3;
        let bg = [rgb[corner], rgb[corner + 1], rgb[corner + 2]];
        let mut min_x = i32::MAX;
        let mut max_x = i32::MIN;
        let mut min_y = i32::MAX;
        let mut max_y = i32::MIN;
        for py in rect.y.max(0)..(rect.y + rect.h).min(HEIGHT as i32) {
            for px in rect.x.max(0)..(rect.x + rect.w).min(WIDTH as i32) {
                let idx = (py as usize * w + px as usize) * 3;
                let dist = (rgb[idx] as i32 - bg[0] as i32).abs()
                    + (rgb[idx + 1] as i32 - bg[1] as i32).abs()
                    + (rgb[idx + 2] as i32 - bg[2] as i32).abs();
                if dist > 40 {
                    min_x = min_x.min(px);
                    max_x = max_x.max(px);
                    min_y = min_y.min(py);
                    max_y = max_y.max(py);
                }
            }
        }
        if min_x <= max_x && min_y <= max_y {
            Some((max_x - min_x + 1, max_y - min_y + 1))
        } else {
            None
        }
    }

    /// 独立于绘制路径、直接从解码后的 PNG 反推墨迹包围盒（与纸面合成色比较）。
    fn png_ink_bbox(
        w: u32,
        rgb: &[u8],
        rect: BoxRect,
        bg: [u8; 3],
    ) -> Option<(i32, i32, i32, i32)> {
        let w = w as usize;
        let mut box_ = InkBox::new();
        for py in rect.y.max(0)..(rect.y + rect.h).min(HEIGHT as i32) {
            for px in rect.x.max(0)..(rect.x + rect.w).min(WIDTH as i32) {
                let idx = (py as usize * w + px as usize) * 3;
                let dist = (rgb[idx] as i32 - bg[0] as i32).abs()
                    + (rgb[idx + 1] as i32 - bg[1] as i32).abs()
                    + (rgb[idx + 2] as i32 - bg[2] as i32).abs();
                if dist > 40 {
                    box_.add(px, py);
                }
            }
        }
        box_.finish()
    }

    #[test]
    fn quotecard_has_no_noop_non_windows_text_stub() {
        let src = include_str!("quotecard.rs");
        let prod_src = src.split("#[cfg(test)]").next().unwrap_or(src);
        assert!(
            !prod_src.contains("fn draw_text_fitted(_canvas: &mut Canvas"),
            "non-Windows draw_text_fitted must render real text pixels, not be a no-op stub"
        );
        assert!(
            !prod_src.contains("not(target_os = \"windows\")"),
            "quotecard text rendering must be unified cross-platform without a non-Windows stub"
        );
    }

    #[test]
    fn quotecard_render_contains_text_pixels() {
        for style in QuoteCardStyle::ALL {
            let draft = QuoteCardDraft {
                text: "傍晚的风从树梢滑下来，把白天的喧嚣留在林子外面。Every quiet page holds a lantern.".into(),
                attribution: "《在林间，慢慢来》 · 微光阅读".into(),
                note: Some("这一句读着很安静，值得留在书摘里。".into()),
                style,
                inherited_palette: None,
                english: false,
            };
            let bytes = render_png(&draft).expect("render quote card png");
            if style == QuoteCardStyle::Sky
                && let Ok(path) = std::env::var("GLOW_DUMP_SHORT_CARD")
            {
                let _ = std::fs::write(path, &bytes);
            }
            let (w, h, rgb) = decode_rgb(&bytes);
            assert_eq!(w, WIDTH as u32);
            assert!(
                h == HEIGHT as u32 || h == SHORT_HEIGHT as u32,
                "画布高度只能是 {HEIGHT} 或 {SHORT_HEIGHT}，实际 {h}"
            );
            let (edge_px, distinct_colors) = measure_edge_px_and_colors(w, h, &rgb);
            assert!(
                edge_px >= 15_000,
                "style {style:?} edge_px={edge_px} below 15000 (blank text?)"
            );
            assert!(
                distinct_colors >= 200,
                "style {style:?} distinct_sampled_colors={distinct_colors} below 200"
            );
        }

        let ticket = CompletionTicketDraft {
            ticket_no: 42,
            title: "瓦尔登湖 · 夜读全本".into(),
            author: "梭罗".into(),
            finished_date: "2026-12-07".into(),
            reading_minutes: 95,
            highlight: Some("我步入丛林，因为我希望生活得有意义。".into()),
            letter: "你已经安静地走完这本书的最后一页，愿微光继续陪着你。".into(),
            style: QuoteCardStyle::Lantern,
            palette: None,
            english: false,
        };
        let t_bytes = render_ticket_png(&ticket).expect("render ticket png");
        if let Ok(path) = std::env::var("GLOW_DUMP_TICKET") {
            let _ = std::fs::write(path, &t_bytes);
        }
        let (tw, th, trgb) = decode_rgb(&t_bytes);
        assert_eq!(tw, WIDTH as u32);
        assert!(th <= HEIGHT as u32, "票根画布不得高于 {HEIGHT}，实际 {th}");
        let (t_edge_px, t_colors) = measure_edge_px_and_colors(tw, th, &trgb);
        assert!(
            t_edge_px >= 15_000,
            "ticket edge_px={t_edge_px} below 15000 (blank text?)"
        );
        assert!(
            t_colors >= 200,
            "ticket distinct_sampled_colors={t_colors} below 200"
        );
    }

    #[test]
    fn quotecard_render_golden_text_bbox() {
        let draft = QuoteCardDraft {
            text: "山中何所有，岭上多白云。只可自怡悦，不堪持赠君。".into(),
            attribution: "《诏问山中何所有赋诗以答》 · 陶弘景".into(),
            note: Some("云朵在纸页之间慢慢舒展。".into()),
            style: QuoteCardStyle::Paper,
            inherited_palette: None,
            english: false,
        };
        let (bytes, trace, layout) = quote_render(&draft);
        let (w, h, rgb) = decode_rgb(&bytes);
        assert_eq!(h as usize, layout.height);
        let palette = draft.resolved_palette();
        let (bg_top, bg_bot) = quote_card_bg_stops(&palette);
        let surfaces = card_surfaces(&palette, 0.95, bg_top, bg_bot);
        let paper = QuoteCardPalette::rgb_bytes(surfaces[0]);

        // 页眉、正文、出处三个区域都必须有非零字形包围盒（区域按真实版式取，不写死像素）
        let header = role(&trace, "header_tag");
        let body = role(&trace, "quote_body");
        let attr = role(&trace, "attribution");
        for (name, t) in [("quote_header", header), ("quote_body", body)] {
            let rect = BoxRect::new(t.box_x - 4, t.box_y - 16, t.box_w + 8, t.box_h + 32);
            let bbox = region_ink_bbox(w, &rgb, rect)
                .unwrap_or_else(|| panic!("expected rendered glyph bbox in {name}"));
            assert!(
                bbox.0 > 12 && bbox.1 > 8,
                "glyph bbox too small in {name}: {bbox:?}"
            );
        }
        let attr_rect = BoxRect::new(
            attr.box_x - 4,
            attr.box_y - 16,
            attr.box_w + 8,
            attr.box_h + 32,
        );
        assert_eq!(attr.box_y, layout.attr_y);
        assert!(
            region_ink_bbox(w, &rgb, attr_rect).is_some_and(|bbox| bbox.0 > 12 && bbox.1 > 8),
            "出处区域必须落下字形"
        );

        // 绘制期记录的墨迹包围盒必须与解码后的 PNG 一致（真实光栅化，非版式估算）
        for t in &trace {
            let rect = BoxRect::new(t.box_x, t.box_y, t.box_w, t.box_h);
            let from_png = png_ink_bbox(w, &rgb, rect, paper);
            assert_eq!(
                from_png.is_some(),
                t.ink.is_some(),
                "role {} 的墨迹在 PNG 中与绘制记录不一致",
                t.role
            );
        }
        let body = role(&trace, "quote_body");
        let body_ink = body.ink.expect("quote body must paint ink");
        assert!(
            body_ink.0 >= SAFE_MARGIN_X && body_ink.2 <= WIDTH as i32 - SAFE_MARGIN_X,
            "正文墨迹 {:?} 越出左右安全边距",
            body_ink
        );
        assert_inside_safe_area(&trace, "quote_card", layout.height);

        let ticket = CompletionTicketDraft {
            ticket_no: 8,
            title: "赤壁赋".into(),
            author: "苏轼".into(),
            finished_date: "2026-12-07".into(),
            reading_minutes: 45,
            highlight: Some("惟江上之清风，与山间之明月。".into()),
            letter: "合上最后一页，晚风正好。".into(),
            style: QuoteCardStyle::Sky,
            palette: None,
            english: false,
        };
        let (t_bytes, t_trace, t_layout) = ticket_render(&ticket);
        let (tw, th, trgb) = decode_rgb(&t_bytes);
        assert_eq!(th as usize, t_layout.height);
        let seal = t_layout.seal.expect("票根必须有印章框");
        for (name, rect) in [
            ("ticket_header_and_no", BoxRect::new(120, 120, 720, 60)),
            ("ticket_title", BoxRect::new(120, 210, 720, 140)),
            ("ticket_date_meta", BoxRect::new(120, 320, 720, 70)),
            (
                "ticket_seal",
                BoxRect::new(seal.x - 8, seal.y - 8, seal.w + 16, seal.h + 16),
            ),
        ] {
            let bbox = region_ink_bbox(tw, &trgb, rect)
                .unwrap_or_else(|| panic!("expected rendered glyph bbox in {name}"));
            assert!(
                bbox.0 > 10 && bbox.1 > 8,
                "glyph bbox too small in {name}: {bbox:?}"
            );
        }
        assert_inside_safe_area(&t_trace, "ticket", t_layout.height);
    }

    #[test]
    fn quotecard_save_fails_on_unwritable_path() {
        let dir = tempfile::tempdir().unwrap();
        let draft = QuoteCardDraft {
            text: "测试写入失败路径".into(),
            attribution: "微光阅读".into(),
            note: None,
            style: QuoteCardStyle::Sky,
            inherited_palette: None,
            english: false,
        };
        // Writing to an existing directory path must fail cleanly without panicking
        assert!(save_png(&draft, dir.path()).is_err());
        let ticket = CompletionTicketDraft {
            ticket_no: 1,
            title: "测试书".into(),
            author: "作者".into(),
            finished_date: "2026-12-07".into(),
            reading_minutes: 10,
            highlight: None,
            letter: "晚安".into(),
            style: QuoteCardStyle::Sky,
            palette: None,
            english: false,
        };
        assert!(save_ticket_png(&ticket, dir.path()).is_err());
    }

    #[test]
    fn quotecard_render_fails_when_no_fonts_available() {
        let mut empty_fs =
            FontSystem::new_with_locale_and_db("zh-CN".to_owned(), fontdb::Database::new());
        let draft = QuoteCardDraft {
            text: "无字体时不得写出空白书摘卡".into(),
            attribution: "微光阅读".into(),
            note: None,
            style: QuoteCardStyle::Sky,
            inherited_palette: None,
            english: false,
        };
        assert!(
            render_png_with_font_system(&draft, &mut empty_fs).is_err(),
            "rendering quote card with zero fonts must return Err"
        );
        let ticket = CompletionTicketDraft {
            ticket_no: 1,
            title: "测试书".into(),
            author: "作者".into(),
            finished_date: "2026-12-07".into(),
            reading_minutes: 10,
            highlight: None,
            letter: "晚安".into(),
            style: QuoteCardStyle::Lantern,
            palette: None,
            english: false,
        };
        assert!(
            render_ticket_png_with_font_system(&ticket, &mut empty_fs).is_err(),
            "rendering completion ticket with zero fonts must return Err"
        );
    }

    #[test]
    fn ticket_and_quote_card_omit_serial_numbers_and_bilingual_prefixes() {
        let src = include_str!("quotecard.rs");
        let prod_src = src.split("#[cfg(test)]").next().unwrap_or(src);
        assert!(
            !prod_src.contains("NO. {:04}"),
            "completion ticket PNG must never render performance serial numbers"
        );
        assert!(
            !prod_src.contains("GLOW ·"),
            "PNG cards must not render decorative bilingual GLOW prefixes"
        );
        assert!(
            !prod_src.contains("MARGINALIA"),
            "quote card PNG must not render decorative bilingual MARGINALIA suffix"
        );
        assert!(
            !prod_src.contains("共静读"),
            "completion ticket PNG must not render reading-minute stats"
        );
    }

    #[test]
    fn ticket_png_carries_zero_performance_markers() {
        let draft = CompletionTicketDraft {
            ticket_no: 4242,
            title: "赤壁夜游集".into(),
            author: "苏轼".into(),
            finished_date: "2026-11-28".into(),
            reading_minutes: 987,
            highlight: Some("惟江上之清风，与山间之明月。".into()),
            letter: "合上最后一页，晚风正好。".into(),
            style: QuoteCardStyle::Sky,
            palette: None,
            english: false,
        };
        let (_, trace, _layout) = ticket_render(&draft);
        assert!(!trace.is_empty());
        for t in &trace {
            for line in &t.lines {
                for banned in [
                    "4242", "987", "NO.", "No.", "#", "打卡", "连续", "排行", "分钟", "小时", "第",
                ] {
                    assert!(
                        !line.contains(banned),
                        "票根出现绩效信息 {banned:?}（role {}）：{line:?}",
                        t.role
                    );
                }
            }
        }
        // 印章不得压在正文上：印章框与任何文字墨迹都不相交
        let seal = role(&trace, "ticket_seal");
        let seal_rect = (
            seal.box_x - INK_BOX_TOLERANCE,
            seal.box_y - INK_BOX_TOLERANCE,
            seal.box_x + seal.box_w + INK_BOX_TOLERANCE,
            seal.box_y + seal.box_h + INK_BOX_TOLERANCE,
        );
        for t in &trace {
            if t.role == "ticket_seal" {
                continue;
            }
            if let Some((x0, y0, x1, y1)) = t.ink {
                let overlap = x0 <= seal_rect.2
                    && x1 >= seal_rect.0
                    && y0 <= seal_rect.3
                    && y1 >= seal_rect.1;
                assert!(!overlap, "印章压住了 {} 的正文墨迹", t.role);
            }
        }
    }

    #[test]
    fn ellipsis_is_normalized_to_chinese_double_ellipsis() {
        assert_eq!(normalize_card_text("等等…", 100), "等等……");
        assert_eq!(normalize_card_text("wait...", 100), "wait……");
        assert_eq!(normalize_card_text("wait……", 100), "wait……");
        assert_eq!(normalize_card_text("等等…………", 100), "等等……");
        // 两个句点不是省略号，保持原样
        assert_eq!(normalize_card_text("a..b", 100), "a..b");
        let truncated = normalize_card_text(&"字".repeat(50), 20);
        assert!(truncated.ends_with(ELLIPSIS), "{truncated}");
        assert_eq!(truncated.chars().count(), 20);
        assert!(!truncated.contains('…') || truncated.ends_with(ELLIPSIS));
    }

    #[test]
    fn cjk_latin_boundaries_get_quarter_em_gaps() {
        let mut fs = font_system();
        let style = TextStyle {
            font_family: "Microsoft YaHei UI",
            max_font_px: 40,
            min_font_px: 40,
            weight: 400,
            color: [0, 0, 0],
            single_line: true,
        };
        let attrs = attrs_for(&fs, &style);
        let gap = 40.0 * CJK_LATIN_GAP_EM;

        let w_wide = measure_text_width(&mut fs, "春", 40, &attrs);
        let w_latin = measure_text_width(&mut fs, "abc", 40, &attrs);
        let w_mixed = measure_text_width(&mut fs, "春abc", 40, &attrs);
        assert!(
            (w_mixed - (w_wide + w_latin + gap)).abs() < 0.5,
            "汉字后接西文应补 1/4 字宽：{w_mixed} vs {}",
            w_wide + w_latin + gap
        );

        let w_digits = measure_text_width(&mut fs, "2026", 40, &attrs);
        let w_mixed_digits = measure_text_width(&mut fs, "2026春", 40, &attrs);
        assert!(
            (w_mixed_digits - (w_digits + w_wide + gap)).abs() < 0.5,
            "数字后接汉字应补 1/4 字宽"
        );

        // 已有空格时不再叠加间隙
        let w_spaced = measure_text_width(&mut fs, "春 abc", 40, &attrs);
        let w_parts = w_wide + measure_text_width(&mut fs, " abc", 40, &attrs);
        assert!((w_spaced - w_parts).abs() < 0.5, "空格处不应重复补间隙");

        // 分段只在汉字与西文/数字直接相邻处产生（空格不触发）
        let segs = split_segments("春abc");
        assert_eq!(segs.len(), 2);
        assert!(!segs[0].gap_before);
        assert!(segs[1].gap_before);
        assert_eq!(split_segments("春 abc").len(), 1);
        assert_eq!(split_segments("2026年").len(), 2);
    }

    #[test]
    fn short_excerpt_is_vertically_centered_and_long_excerpt_truncates() {
        let short = QuoteCardDraft {
            text: "只可自怡悦，不堪持赠君。".into(),
            attribution: "《诏问山中何所有赋诗以答》 · 陶弘景".into(),
            note: None,
            style: QuoteCardStyle::Paper,
            inherited_palette: None,
            english: false,
        };
        let (_, short_trace, short_layout) = quote_render(&short);
        let short_body = role(&short_trace, "quote_body");
        assert!(
            !short_body
                .lines
                .last()
                .is_some_and(|l| l.ends_with(ELLIPSIS)),
            "短摘录不得被截断"
        );
        assert!(
            short_body.box_y > 400,
            "短摘录应垂直居中而不是顶部堆叠，实际 box_y={}",
            short_body.box_y
        );
        assert_inside_safe_area(&short_trace, "short_quote", short_layout.height);
        assert_kinsoku_and_line_length(&short_trace, &["quote_body"], "short_quote");

        let long = QuoteCardDraft {
            text: "云层在蓝天之上缓慢堆叠，像一座安静漂浮的岛屿；窗外的树影摇曳，\
                手边的书页翻过一章又一章，那些被轻轻划下来的句子，会在往后许多个平常的午后重新与你相逢。"
                .repeat(8),
            attribution: "《一座漂浮在蓝天白云之间的超长书名测试示例合集》 · 微光空间原创典藏版"
                .into(),
            note: Some("读到这一段突然想停下来泡一杯茶。".repeat(4)),
            style: QuoteCardStyle::Sky,
            inherited_palette: None,
            english: false,
        };
        let (_, long_trace, long_layout) = quote_render(&long);
        let long_body = role(&long_trace, "quote_body");
        let last = long_body.lines.last().expect("body has lines");
        assert!(
            last.ends_with(ELLIPSIS),
            "超长摘录必须截断并保留 ……：{last:?}"
        );
        assert_inside_safe_area(&long_trace, "long_quote", long_layout.height);
        assert_kinsoku_and_line_length(&long_trace, &["quote_body", "note_body"], "long_quote");
    }

    #[test]
    fn body_and_auxiliary_text_meet_contrast_thresholds_in_light_and_dark() {
        let mut saw_dark = false;
        for style in QuoteCardStyle::ALL {
            let palette = QuoteCardPalette::from_style(style);
            let alpha = if palette.is_dark { 0.96 } else { 0.95 };
            let (bg_top, bg_bot) = quote_card_bg_stops(&palette);
            let surfaces = card_surfaces(&palette, alpha, bg_top, bg_bot);
            let note_surface = glow_core::theme::blend_over(palette.note_bg_hex, 0.92, surfaces[0]);
            let inks = resolve_inks(&palette, alpha, bg_top, bg_bot);

            let mut body_surfaces = surfaces.to_vec();
            body_surfaces.push(note_surface);
            assert!(
                worst_contrast(inks.body, &body_surfaces) >= BODY_CONTRAST_MIN,
                "{style:?}: 正文对纸面/批注底对比度不足"
            );
            assert!(
                worst_contrast(inks.muted, &surfaces) >= AUX_CONTRAST_MIN,
                "{style:?}: 辅助信息对比度不足"
            );
            let pill_surface = glow_core::theme::blend_over(palette.accent_hex, 0.14, surfaces[0]);
            let mut accent_surfaces = body_surfaces.clone();
            accent_surfaces.push(pill_surface);
            assert!(
                worst_contrast(inks.accent_text, &accent_surfaces) >= AUX_CONTRAST_MIN,
                "{style:?}: 强调字对比度不足"
            );
            if palette.is_dark {
                saw_dark = true;
            }
        }
        assert!(saw_dark, "回归必须覆盖深色主题");
    }

    #[test]
    fn quote_card_lines_never_start_or_end_with_forbidden_punctuation() {
        let draft = QuoteCardDraft {
            text: "「山中何所有，岭上多白云。」只可自怡悦，不堪持赠君。\n\n\
                他说：“慢慢来，比较快。”——于是我把 2026 年的第一本书读完了，\
                读完的那一刻，窗外正好下起了小雨……"
                .into(),
            attribution: "《诏问山中何所有赋诗以答》 · 陶弘景".into(),
            note: Some("「批注」里也有引号，与正文一样要守禁则。".into()),
            style: QuoteCardStyle::Paper,
            inherited_palette: None,
            english: false,
        };
        let (_, trace, layout) = quote_render(&draft);
        assert_kinsoku_and_line_length(&trace, &["quote_body", "note_body"], "kinsoku_quote");
        assert_inside_safe_area(&trace, "kinsoku_quote", layout.height);

        let ticket = CompletionTicketDraft {
            ticket_no: 3,
            title: "赤壁赋".into(),
            author: "苏轼".into(),
            finished_date: "2026-12-07".into(),
            reading_minutes: 45,
            highlight: Some("惟江上之清风，与山间之明月；耳得之而为声，目遇之而成色。".into()),
            letter: "合上最后一页，晚风正好；愿这盏灯继续陪着你。".into(),
            style: QuoteCardStyle::Lantern,
            palette: None,
            english: false,
        };
        let (_, t_trace, t_layout) = ticket_render(&ticket);
        assert_kinsoku_and_line_length(
            &t_trace,
            &["ticket_title", "ticket_highlight", "ticket_letter"],
            "kinsoku_ticket",
        );
        assert_inside_safe_area(&t_trace, "kinsoku_ticket", t_layout.height);
    }

    // ── 视觉评审修复的渲染级回归（M6 / M7 / M8 / M9 / A1 / A2）──

    fn px_at(w: u32, rgb: &[u8], x: i32, y: i32) -> u32 {
        let idx = (y as usize * w as usize + x as usize) * 3;
        ((rgb[idx] as u32) << 16) | ((rgb[idx + 1] as u32) << 8) | rgb[idx + 2] as u32
    }

    /// 在一行上找出与参考底色不同的最右像素（页眉胶囊的右缘）。
    fn tinted_right_edge(
        w: u32,
        rgb: &[u8],
        y: i32,
        x_from: i32,
        x_to: i32,
        bg: [u8; 3],
    ) -> Option<i32> {
        let mut last = None;
        for px in x_from..x_to {
            let c = px_at(w, rgb, px, y);
            let dr = ((c >> 16) & 255) as i32 - bg[0] as i32;
            let dg = ((c >> 8) & 255) as i32 - bg[1] as i32;
            let db = (c & 255) as i32 - bg[2] as i32;
            if dr.abs() + dg.abs() + db.abs() > 24 {
                last = Some(px);
            }
        }
        last
    }

    /// M6：页眉胶囊宽度取实测文字宽度 + 左缩进 34 + 右留白 24，不再是固定 300/216px。
    #[test]
    fn header_pill_width_follows_measured_text_width() {
        // 注意：shared_font_system() 的锁不可重入，测量与渲染必须分开加锁，
        // 否则 quote_render 内部再次加锁会死锁。
        let mut fs = font_system();
        let measured_by_en: Vec<f32> = [false, true]
            .iter()
            .map(|&en| {
                let style = TextStyle {
                    font_family: "Microsoft YaHei UI",
                    max_font_px: 19,
                    min_font_px: 19,
                    weight: 600,
                    color: [0, 0, 0],
                    single_line: true,
                };
                let attrs = attrs_for(&fs, &style);
                let tag = QuoteCardPalette::from_style(QuoteCardStyle::Sky).header_tag(en);
                measure_text_width(&mut fs, &tag, 19, &attrs)
            })
            .collect();
        let t_measured = {
            let t_style = TextStyle {
                font_family: "Microsoft YaHei UI",
                max_font_px: 18,
                min_font_px: 18,
                weight: 600,
                color: [0, 0, 0],
                single_line: true,
            };
            let t_attrs = attrs_for(&fs, &t_style);
            measure_text_width(&mut fs, "完读纪念票根", 18, &t_attrs)
        };
        drop(fs);

        for (idx, english) in [false, true].into_iter().enumerate() {
            let draft = QuoteCardDraft {
                text: "只可自怡悦，不堪持赠君。".into(),
                attribution: "《诏问山中何所有赋诗以答》 · 陶弘景".into(),
                note: None,
                style: QuoteCardStyle::Sky,
                inherited_palette: None,
                english,
            };
            let (bytes, trace, _) = quote_render(&draft);
            let (w, _, rgb) = decode_rgb(&bytes);
            let header = role(&trace, "header_tag");
            let measured = measured_by_en[idx];
            let pad_x = header.box_x - PILL_TEXT_INSET;
            let pill_w = measured.ceil() as i32 + PILL_TEXT_INSET + PILL_TRAILING_PAD;
            // 排版盒宽度就是实测文字宽度（单行不得被截断）
            assert_eq!(header.box_w, measured.ceil() as i32);
            assert!(
                !header.lines[0].ends_with(ELLIPSIS),
                "页眉标签不得被截断：{:?}",
                header.lines
            );
            // 真实光栅化：胶囊右缘必须落在 pad_x + pill_w，且文字墨迹右侧只剩右留白
            let bg = {
                let c = px_at(w, &rgb, pad_x - 8, header.box_y + 12);
                [(c >> 16) as u8, ((c >> 8) & 255) as u8, (c & 255) as u8]
            };
            let edge = tinted_right_edge(w, &rgb, header.box_y + 12, pad_x, pad_x + 420, bg)
                .expect("页眉胶囊必须在 PNG 上可见");
            assert!(
                (edge - (pad_x + pill_w - 1)).abs() <= 2,
                "胶囊右缘 {edge} 与实测宽度推算的 {} 不一致",
                pad_x + pill_w - 1
            );
            let ink_right = header.ink.expect("页眉必须落墨").2;
            assert!(
                ink_right < edge && edge - ink_right <= PILL_TRAILING_PAD + INK_BOX_TOLERANCE,
                "胶囊内文字右侧空档 {}px 应不超过右留白 {PILL_TRAILING_PAD}px",
                edge - ink_right
            );
        }

        let ticket = CompletionTicketDraft {
            ticket_no: 1,
            title: "赤壁赋".into(),
            author: "苏轼".into(),
            finished_date: "2026-12-07".into(),
            reading_minutes: 10,
            highlight: None,
            letter: "合上最后一页，晚风正好。".into(),
            style: QuoteCardStyle::Sky,
            palette: None,
            english: false,
        };
        let (t_bytes, t_trace, _) = ticket_render(&ticket);
        let (tw, _, trgb) = decode_rgb(&t_bytes);
        let t_header = role(&t_trace, "ticket_header");
        let t_pad_x = t_header.box_x - PILL_TEXT_INSET;
        let t_pill_w = t_measured.ceil() as i32 + PILL_TEXT_INSET + PILL_TRAILING_PAD;
        let t_bg = {
            let c = px_at(tw, &trgb, t_pad_x - 8, t_header.box_y + 12);
            [(c >> 16) as u8, ((c >> 8) & 255) as u8, (c & 255) as u8]
        };
        let t_edge =
            tinted_right_edge(tw, &trgb, t_header.box_y + 12, t_pad_x, t_pad_x + 420, t_bg)
                .expect("票根页眉胶囊必须在 PNG 上可见");
        assert!(
            (t_edge - (t_pad_x + t_pill_w - 1)).abs() <= 2,
            "票根胶囊右缘 {t_edge} 与实测宽度推算的 {} 不一致",
            t_pad_x + t_pill_w - 1
        );
        assert!(t_pill_w < 216, "票根胶囊不再固定 216px，实际 {t_pill_w}");
    }

    /// M7：票根书名标题与同卡引文必须是同一字族，且不得请求 KaiTi 不存在的粗体字面。
    #[test]
    fn ticket_title_shares_font_family_with_quote_and_stays_regular_weight() {
        let ticket = CompletionTicketDraft {
            ticket_no: 1,
            title: "赤壁赋".into(),
            author: "苏轼".into(),
            finished_date: "2026-12-07".into(),
            reading_minutes: 10,
            highlight: Some("惟江上之清风，与山间之明月。".into()),
            letter: "合上最后一页，晚风正好。".into(),
            style: QuoteCardStyle::Lantern,
            palette: None,
            english: false,
        };
        let (_, trace, _) = ticket_render(&ticket);
        let title = role(&trace, "ticket_title");
        let quote = role(&trace, "ticket_highlight");
        assert_eq!(
            title.font_family, quote.font_family,
            "书名标题与引文必须同字族（实际 {} vs {}）",
            title.font_family, quote.font_family
        );
        assert_eq!(quote.weight, 400);
        assert!(
            title.weight <= 500,
            "标题字重 {} 会让 KaiTi 回退到通用无衬线粗体",
            title.weight
        );
        assert_eq!(title.font_px, 48, "标题字号保持 48px");
        assert!(title.ink.is_some(), "标题必须真实落墨");
    }

    /// M8：印章填色走 palette.accent_hex（不新增令牌、不写死色值），对当前纸面 ≥ 3:1。
    #[test]
    fn ticket_seal_fill_derives_from_palette_accent_and_meets_graphical_contrast() {
        let src = include_str!("quotecard.rs");
        let prod_src = src.split("#[cfg(test)]").next().unwrap_or(src);
        assert!(
            !prod_src.contains("0xb43d2c"),
            "印章不得再写死 §2.2 的 Danger 令牌色"
        );

        let mut saw_dark = false;
        for style in QuoteCardStyle::ALL {
            let ticket = CompletionTicketDraft {
                ticket_no: 1,
                title: "赤壁赋".into(),
                author: "苏轼".into(),
                finished_date: "2026-12-07".into(),
                reading_minutes: 10,
                highlight: None,
                letter: "合上最后一页，晚风正好。".into(),
                style,
                palette: None,
                english: false,
            };
            let (bytes, _, layout) = ticket_render(&ticket);
            let (w, _, rgb) = decode_rgb(&bytes);
            let seal = layout.seal.expect("票根必须有印章");
            // 印章内框里、印文上方的一点 vs 印章左侧的纸面
            let seal_px = px_at(w, &rgb, seal.x + 50, seal.y + 18);
            let paper_px = px_at(w, &rgb, seal.x - 30, seal.y + 18);
            let contrast = glow_core::theme::contrast_u32(seal_px, paper_px);
            assert!(
                contrast >= GRAPHIC_CONTRAST_MIN,
                "{style:?}: 印章对纸面只有 {contrast:.2}:1，低于 {GRAPHIC_CONTRAST_MIN}:1"
            );

            // 印章填色必须由 palette.accent_hex 推导（必要时向远离纸面的方向推）
            let palette = QuoteCardPalette::from_style(style);
            let (bg_top, bg_bot) = ticket_bg_stops(&palette);
            let surfaces = card_surfaces(&palette, 0.96, bg_top, bg_bot);
            let seal_hex = contrast_safe(palette.accent_hex, &surfaces, GRAPHIC_CONTRAST_MIN);
            let expected = glow_core::theme::blend_over(seal_hex, TICKET_SEAL_ALPHA, surfaces[0]);
            let dist = ((seal_px >> 16) as i32 - ((expected >> 16) & 255) as i32).abs()
                + (((seal_px >> 8) & 255) as i32 - ((expected >> 8) & 255) as i32).abs()
                + ((seal_px & 255) as i32 - (expected & 255) as i32).abs();
            assert!(
                dist <= 6,
                "{style:?}: 印章实拍色 {seal_px:#08x} 与 accent 推导色 {expected:#08x} 不符"
            );
            if palette.is_dark {
                saw_dark = true;
            }
        }
        assert!(saw_dark, "回归必须覆盖深色主题");
    }

    /// M9：日期只出现一次；撕线紧跟正文，票根随内容收缩，底部内边距回到 66px。
    #[test]
    fn ticket_date_appears_once_and_bottom_padding_is_balanced() {
        for (letter, highlight) in [
            ("合上最后一页，晚风正好。".to_owned(), None),
            (
                "你已经安静地走完这本书的最后一页，愿微光继续陪着你。".to_owned(),
                Some("我步入丛林，因为我希望生活得有意义。".to_owned()),
            ),
        ] {
            let ticket = CompletionTicketDraft {
                ticket_no: 1,
                title: "赤壁赋".into(),
                author: "苏轼".into(),
                finished_date: "2026-12-07".into(),
                reading_minutes: 10,
                highlight,
                letter,
                style: QuoteCardStyle::Sky,
                palette: None,
                english: false,
            };
            let (_, trace, layout) = ticket_render(&ticket);
            let hits: Vec<&str> = trace
                .iter()
                .flat_map(|t| t.lines.iter())
                .filter(|l| l.contains("2026-12-07"))
                .map(String::as_str)
                .collect();
            assert_eq!(hits.len(), 1, "完成日期只能出现一次，实际 {hits:?}");

            let letter_t = role(&trace, "ticket_letter");
            let seal = layout.seal.expect("票根必须有印章");
            let tear_y = layout.tear_y.expect("票根必须有撕线");
            assert_eq!(
                tear_y,
                (letter_t.box_y + letter_t.box_h + TICKET_TEAR_GAP)
                    .max(TICKET_OUTER_MARGIN + TICKET_MIN_TEAR_OFFSET),
                "撕线必须紧跟完读信下沿 {TICKET_TEAR_GAP}px"
            );
            let card_bottom = layout.card.y + layout.card.h;
            assert_eq!(
                card_bottom - (seal.y + seal.h),
                TICKET_BOTTOM_PAD,
                "印章下沿到卡片下缘必须是 {TICKET_BOTTOM_PAD}px"
            );
            assert_eq!(
                layout.height as i32,
                card_bottom + TICKET_OUTER_MARGIN,
                "画布高度随票根收缩，外边距与顶部对称"
            );
            assert!(layout.height <= HEIGHT);
        }
    }

    /// A1：短摘录用 960 画布，页眉→引号与批注→出处两段空洞消失。
    #[test]
    fn short_excerpt_shrinks_canvas_and_removes_blank_bands() {
        let draft = QuoteCardDraft {
            text: "傍晚的风从树梢滑下来，把白天的喧嚣留在林子外面。".into(),
            attribution: "《在林间，慢慢来》 · 微光阅读".into(),
            note: Some("这一句读着很安静，值得留在书摘里。".into()),
            style: QuoteCardStyle::Sky,
            inherited_palette: None,
            english: false,
        };
        let (_, trace, layout) = quote_render(&draft);
        assert_eq!(layout.height, SHORT_HEIGHT, "短摘录必须用短画布");
        let header = role(&trace, "header_tag");
        let body = role(&trace, "quote_body");
        let note = role(&trace, "note_body");
        let attr = role(&trace, "attribution");

        // 空白带按评审口径量：页眉下沿→引号装饰上沿、批注框下沿→出处上沿
        let accent_top = body.box_y - QUOTE_ACCENT_H - QUOTE_ACCENT_GAP;
        let header_gap = accent_top - (header.box_y + header.box_h);
        let note_box_h = (note.box_h + 64).clamp(108, 184);
        let attr_gap = attr.box_y - (note.box_y - 48 + note_box_h);
        assert!(
            header_gap < 160 && attr_gap < 160,
            "短摘录的两段空白带必须收窄：页眉→引号 {header_gap}px、批注→出处 {attr_gap}px"
        );
        let blank = header_gap + attr_gap;
        let blank_ratio = blank as f32 / layout.height as f32;
        assert!(
            blank_ratio < 0.25,
            "短摘录空白带合计 {blank}px，占画布 {:.0}%",
            blank_ratio * 100.0
        );

        // 长摘录仍用满画布
        let long = QuoteCardDraft {
            text: "云层在蓝天之上缓慢堆叠，像一座安静漂浮的岛屿；窗外的树影摇曳，\
                手边的书页翻过一章又一章，那些被轻轻划下来的句子，会在往后许多个平常的午后重新与你相逢。"
                .repeat(4),
            attribution: "《在林间，慢慢来》 · 微光阅读".into(),
            note: Some("读到这一段突然想停下来泡一杯茶。".repeat(2)),
            style: QuoteCardStyle::Sky,
            inherited_palette: None,
            english: false,
        };
        let (_, long_trace, long_layout) = quote_render(&long);
        assert_eq!(long_layout.height, HEIGHT, "长摘录必须用满画布");
        assert!(role(&long_trace, "quote_body").lines.len() > SHORT_EXCERPT_MAX_LINES);
    }

    /// A2：正文降到 32px（版心 672px → 21 字/行），且 MAX_CJK_CHARS_PER_LINE 是真正的断行约束。
    #[test]
    fn body_line_length_is_21_chars_and_the_cap_is_a_real_break_constraint() {
        let draft = QuoteCardDraft {
            text: "云层在蓝天之上缓慢堆叠，像一座安静漂浮的岛屿；窗外的树影摇曳，\
                手边的书页翻过一章又一章，那些被轻轻划下来的句子，会在往后许多个平常的午后重新与你相逢。"
                .into(),
            attribution: "《在林间，慢慢来》 · 微光阅读".into(),
            note: None,
            style: QuoteCardStyle::Sky,
            inherited_palette: None,
            english: false,
        };
        let (_, trace, _) = quote_render(&draft);
        let body = role(&trace, "quote_body");
        assert_eq!(body.font_px, BODY_MAX_FONT_PX, "正文起始字号应为 32px");
        let widest = body
            .lines
            .iter()
            .map(|l| l.chars().filter(|c| is_cjk_wide(*c)).count())
            .max()
            .expect("body has lines");
        assert!(
            (21..=22).contains(&widest),
            "正文每行应为 21–22 个全角字，实际 {widest}：{:?}",
            body.lines
        );
        assert!(widest <= MAX_CJK_CHARS_PER_LINE);

        // 版心比「上限 × 字号」宽时，上限仍然必须真的截断行长
        let mut fs = font_system();
        // 本段不再调用任何渲染函数（渲染会再次加锁），锁在作用域结束时释放。
        let style = TextStyle {
            font_family: "KaiTi",
            max_font_px: 40,
            min_font_px: 40,
            weight: 400,
            color: [0, 0, 0],
            single_line: false,
        };
        let attrs = attrs_for(&fs, &style);
        let para = "字".repeat(80);
        let lines = wrap_paragraph(&mut fs, &para, 4000.0, 40, &attrs);
        assert!(lines.len() >= 4, "80 字在 26 字上限下至少 4 行");
        for line in &lines {
            assert!(
                line.chars().count() <= MAX_CJK_CHARS_PER_LINE,
                "超宽版心下仍不得超过 {MAX_CJK_CHARS_PER_LINE} 字：{line:?}"
            );
        }
        assert_eq!(
            line_measure_px(4000, 40),
            MAX_CJK_CHARS_PER_LINE as f32 * 40.0,
            "排版宽度必须被行长上限截断"
        );
    }

    // ── lane/quotecard：三模板 + 长图的尺寸、安全区、零绩效、实拍对比度与样张 ──

    fn template_render(
        card: &QuoteCardDraft,
        template: QuoteCardTemplate,
    ) -> (Vec<u8>, Vec<TracedText>, TemplateLayout) {
        let mut fs = font_system();
        let (png, trace, layout, _) =
            render_template_traced(card, template, CardRenderOptions::default(), &mut fs)
                .expect("render template png");
        (png, trace, layout)
    }

    fn long_render(draft: &QuoteLongImageDraft) -> (Vec<u8>, Vec<TracedText>, TemplateLayout) {
        let mut fs = font_system();
        render_long_traced(draft, &mut fs).expect("render long image png")
    }

    /// 样张与回归共用的草稿：摘录与批注都不含数字或绩效符号，便于断言模板自身不添加任何标记。
    fn template_card(style: QuoteCardStyle) -> QuoteCardDraft {
        QuoteCardDraft {
            text: "傍晚的风从树梢滑下来，把白天的喧嚣留在林子外面；\
                那些被轻轻划下来的句子，会在往后许多个平常的午后重新与你相逢。"
                .into(),
            attribution: "《在林间，慢慢来》 · 微光阅读".into(),
            note: Some("这一句读着很安静，值得留在书摘里。".into()),
            style,
            inherited_palette: None,
            english: false,
        }
    }

    fn long_draft(count: usize) -> QuoteLongImageDraft {
        let pool = [
            "傍晚的风从树梢滑下来，把白天的喧嚣留在林子外面。",
            "只可自怡悦，不堪持赠君。",
            "窗外的树影摇曳，手边的书页翻过一章又一章。",
            "Even in a busy world, a quiet page with soft light makes room for breath.",
            "合上书页，让余温慢下来。",
            "云层在蓝天之上缓慢堆叠，像一座安静漂浮的岛屿。",
            "慢慢来，比较快。",
            "把触动留给时间。",
        ];
        QuoteLongImageDraft {
            book_title: "在林间，慢慢来".into(),
            author: "微光空间".into(),
            // 池子只有 8 条，循环取用以便构造 9 条（>8 必须被拒）的边界用例。
            highlights: pool
                .iter()
                .cycle()
                .take(count)
                .map(|s| (*s).to_owned())
                .collect(),
            style: QuoteCardStyle::Sky,
            inherited_palette: None,
            english: false,
        }
    }

    fn color_dist(a: u32, b: u32) -> i32 {
        let (ar, ag, ab) = ((a >> 16) & 255, (a >> 8) & 255, a & 255);
        let (br, bg, bb) = ((b >> 16) & 255, (b >> 8) & 255, b & 255);
        (ar as i32 - br as i32).abs()
            + (ag as i32 - bg as i32).abs()
            + (ab as i32 - bb as i32).abs()
    }

    /// 在矩形内取与参考底色差异最大的像素（字形核心 / 装饰线芯），用于实拍对比度。
    fn most_different_px(w: u32, h: u32, rgb: &[u8], rect: BoxRect, reference: u32) -> u32 {
        let mut best = reference;
        let mut best_d = -1;
        for y in rect.y.max(0)..(rect.y + rect.h).min(h as i32) {
            for x in rect.x.max(0)..(rect.x + rect.w).min(w as i32) {
                let px = px_at(w, rgb, x, y);
                let d = color_dist(px, reference);
                if d > best_d {
                    best_d = d;
                    best = px;
                }
            }
        }
        best
    }

    fn ink_rect(t: &TracedText) -> BoxRect {
        let (x0, y0, x1, y1) = t.ink.expect("文字必须真实落墨");
        BoxRect::new(x0, y0, x1 - x0 + 1, y1 - y0 + 1)
    }

    #[test]
    fn new_templates_match_declared_layout_and_stay_inside_safe_area() {
        for (template, expect) in [
            (QuoteCardTemplate::PaperSlip, (SLIP_WIDTH, SLIP_HEIGHT)),
            (
                QuoteCardTemplate::Postcard,
                (POSTCARD_WIDTH, POSTCARD_HEIGHT),
            ),
            (QuoteCardTemplate::Nightfall, (NIGHT_WIDTH, NIGHT_HEIGHT)),
            (QuoteCardTemplate::Wide, (WIDE_WIDTH, WIDE_HEIGHT)),
        ] {
            let card = template_card(QuoteCardStyle::Sky);
            let (bytes, trace, layout) = template_render(&card, template);
            assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "{template:?}");
            let (w, h, _) = decode_rgb(&bytes);
            assert_eq!(
                (w as usize, h as usize),
                (layout.width, layout.height),
                "{template:?}: 真实画布尺寸必须等于 TemplateLayout"
            );
            assert_eq!(
                (layout.width, layout.height),
                expect,
                "{template:?}: 画布尺寸"
            );
            ensure_safe_area_in(
                &trace,
                "模板",
                layout.width,
                layout.height,
                TEMPLATE_SAFE_MARGIN,
            )
            .expect("模板文字必须落在光学安全区内");
            assert_kinsoku_and_line_length(&trace, &["quote_body", "note_body"], "模板");
            for name in ["header_tag", "quote_body", "attribution", "brand"] {
                assert!(
                    role(&trace, name).ink.is_some(),
                    "{template:?}/{name} 必须落墨"
                );
            }
        }

        // Classic 仍走既有 960 宽路径，行为不变。
        let (bytes, trace, layout) = template_render(
            &template_card(QuoteCardStyle::Sky),
            QuoteCardTemplate::Classic,
        );
        let (w, h, _) = decode_rgb(&bytes);
        assert_eq!((w as usize, h as usize), (layout.width, layout.height));
        assert_eq!(layout.width, WIDTH);
        assert!(h as usize == HEIGHT || h as usize == SHORT_HEIGHT);
        ensure_safe_area(&trace, "信笺", layout.height).expect("既有信笺安全区不变");
    }

    #[test]
    fn long_image_rejects_out_of_range_counts_and_renders_boundaries() {
        // 锁不可重入：这段自己持锁，下面的 long_render 也要加锁，所以先把它收进作用域。
        {
            let mut fs = font_system();
            for count in [0usize, 2, 9] {
                let err = render_long_traced(&long_draft(count), &mut fs)
                    .err()
                    .unwrap_or_else(|| panic!("{count} 条划线必须被拒"));
                assert!(
                    err.to_string().contains("条划线"),
                    "{count} 条的报错要说明条数约束：{err}"
                );
            }
        }

        let mut heights = Vec::new();
        for count in [LONG_IMAGE_MIN_HIGHLIGHTS, LONG_IMAGE_MAX_HIGHLIGHTS] {
            let (bytes, trace, layout) = long_render(&long_draft(count));
            assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
            let (w, h, _) = decode_rgb(&bytes);
            assert_eq!(w as usize, LONG_IMAGE_WIDTH, "长图宽度固定 1080");
            assert_eq!(h as usize, layout.height);
            ensure_safe_area_in(
                &trace,
                "长图",
                layout.width,
                layout.height,
                TEMPLATE_SAFE_MARGIN,
            )
            .expect("长图文字必须落在光学安全区内");
            let bodies = trace.iter().filter(|t| t.role == "long_body").count();
            assert_eq!(bodies, count, "一张卡对应一条划线");
            assert!(role(&trace, "long_header_title").ink.is_some());
            assert!(role(&trace, "long_header_author").ink.is_some());
            assert!(role(&trace, "long_footer_brand").ink.is_some());
            heights.push(layout.height);
        }
        assert!(
            heights[1] > heights[0],
            "8 条的长图必须比 3 条更高：{heights:?}"
        );
    }

    #[test]
    fn rendered_text_carries_no_performance_markers() {
        const FORBIDDEN: &[&str] = &[
            "#", "No.", "NO.", "连续", "打卡", "排名", "分钟", "%", "第", "共",
        ];
        let mut lines: Vec<String> = Vec::new();
        for style in [QuoteCardStyle::Sky, QuoteCardStyle::Night] {
            for template in QuoteCardTemplate::ALL {
                let (_, trace, _) = template_render(&template_card(style), template);
                lines.extend(trace.iter().flat_map(|t| t.lines.iter().cloned()));
            }
        }
        let (_, trace, _) = long_render(&long_draft(4));
        lines.extend(trace.iter().flat_map(|t| t.lines.iter().cloned()));
        assert!(lines.len() > 20, "回归必须覆盖真实渲染文本");
        for line in &lines {
            for marker in FORBIDDEN {
                assert!(
                    !line.contains(marker),
                    "渲染文本出现绩效符号 {marker:?}：{line:?}"
                );
            }
            assert!(
                !line.chars().any(|c| c.is_ascii_digit()),
                "渲染文本出现数字（疑似编号 / 统计）：{line:?}"
            );
        }
    }

    /// 正文 / 辅助 / 装饰的对比度按**解码后 PNG 的真实合成像素**计算（不是只比变量名）。
    #[test]
    fn template_text_and_decoration_meet_contrast_on_real_pixels() {
        for style in [
            QuoteCardStyle::Sky,
            QuoteCardStyle::Paper,
            QuoteCardStyle::Night,
        ] {
            for template in QuoteCardTemplate::ALL {
                let (bytes, trace, _) = template_render(&template_card(style), template);
                let (w, h, rgb) = decode_rgb(&bytes);
                let body = role(&trace, "quote_body");
                let paper = px_at(w, &rgb, body.box_x - 8, body.box_y + body.box_h / 2);
                let body_px = most_different_px(w, h, &rgb, ink_rect(body), paper);
                let body_c = glow_core::theme::contrast_u32(body_px, paper);
                assert!(
                    body_c >= BODY_CONTRAST_MIN,
                    "{style:?}/{template:?}: 正文实拍 {body_c:.2}:1 < {BODY_CONTRAST_MIN}:1"
                );

                let attr = role(&trace, "attribution");
                let attr_paper = px_at(w, &rgb, attr.box_x - 8, attr.box_y + attr.box_h / 2);
                let attr_px = most_different_px(w, h, &rgb, ink_rect(attr), attr_paper);
                let attr_c = glow_core::theme::contrast_u32(attr_px, attr_paper);
                assert!(
                    attr_c >= AUX_CONTRAST_MIN,
                    "{style:?}/{template:?}: 出处实拍 {attr_c:.2}:1 < {AUX_CONTRAST_MIN}:1"
                );

                // 装饰图形：按模板取一处真实装饰像素与其相邻纸面比较。
                let (decor_rect, decor_paper) = match template {
                    QuoteCardTemplate::Classic => {
                        let group_y = body.box_y - QUOTE_ACCENT_H - QUOTE_ACCENT_GAP;
                        (
                            BoxRect::new(body.box_x + 10, group_y + 10, 16, 16),
                            px_at(w, &rgb, body.box_x - 8, group_y + 18),
                        )
                    }
                    // 纸签：打孔里透出的书签带 vs 孔上方的纸面。
                    QuoteCardTemplate::PaperSlip => {
                        (BoxRect::new(530, 258, 20, 20), px_at(w, &rgb, 540, 215))
                    }
                    // 明信片：邮戳外圈左缘 vs 其下方的纸面。
                    QuoteCardTemplate::Postcard => {
                        (BoxRect::new(968, 220, 12, 12), px_at(w, &rgb, 974, 300))
                    }
                    // 夜色：卡片左缘的暖光描边 vs 卡内纸面。
                    QuoteCardTemplate::Nightfall => {
                        (BoxRect::new(66, 670, 8, 10), px_at(w, &rgb, 110, 675))
                    }
                    // 宽幅：竖分隔线 vs 其右侧的卡内纸面。
                    QuoteCardTemplate::Wide => {
                        (BoxRect::new(1246, 400, 6, 12), px_at(w, &rgb, 1300, 406))
                    }
                };
                let decor_px = most_different_px(w, h, &rgb, decor_rect, decor_paper);
                let decor_c = glow_core::theme::contrast_u32(decor_px, decor_paper);
                assert!(
                    decor_c >= GRAPHIC_CONTRAST_MIN,
                    "{style:?}/{template:?}: 装饰实拍 {decor_c:.2}:1 < {GRAPHIC_CONTRAST_MIN}:1"
                );
            }
        }
    }

    #[test]
    fn long_image_header_body_and_decoration_meet_contrast_on_real_pixels() {
        let (bytes, trace, _) = long_render(&long_draft(4));
        let (w, h, rgb) = decode_rgb(&bytes);

        let title = role(&trace, "long_header_title");
        let title_bg = px_at(w, &rgb, title.box_x - 8, title.box_y + title.box_h / 2);
        let title_px = most_different_px(w, h, &rgb, ink_rect(title), title_bg);
        let title_c = glow_core::theme::contrast_u32(title_px, title_bg);
        assert!(
            title_c >= BODY_CONTRAST_MIN,
            "长图页眉书名实拍 {title_c:.2}:1 < {BODY_CONTRAST_MIN}:1"
        );

        let author = role(&trace, "long_header_author");
        let author_bg = px_at(w, &rgb, author.box_x - 8, author.box_y + author.box_h / 2);
        let author_px = most_different_px(w, h, &rgb, ink_rect(author), author_bg);
        let author_c = glow_core::theme::contrast_u32(author_px, author_bg);
        assert!(
            author_c >= AUX_CONTRAST_MIN,
            "长图页眉作者实拍 {author_c:.2}:1 < {AUX_CONTRAST_MIN}:1"
        );

        let body = trace
            .iter()
            .find(|t| t.role == "long_body")
            .expect("长图必须有划线卡正文");
        let paper = px_at(w, &rgb, body.box_x - 8, body.box_y + body.box_h / 2);
        let body_px = most_different_px(w, h, &rgb, ink_rect(body), paper);
        let body_c = glow_core::theme::contrast_u32(body_px, paper);
        assert!(
            body_c >= BODY_CONTRAST_MIN,
            "长图卡片正文实拍 {body_c:.2}:1 < {BODY_CONTRAST_MIN}:1"
        );

        // 卡片左侧的 accent 竖线 vs 卡内纸面。
        let bar_rect = BoxRect::new(116, body.box_y - 24, 8, 8);
        let bar_px = most_different_px(w, h, &rgb, bar_rect, paper);
        let bar_c = glow_core::theme::contrast_u32(bar_px, paper);
        assert!(
            bar_c >= GRAPHIC_CONTRAST_MIN,
            "长图卡片装饰线实拍 {bar_c:.2}:1 < {GRAPHIC_CONTRAST_MIN}:1"
        );
    }

    /// ③：墨色写成文字标签（颜色与文字同时保留）。
    #[test]
    fn ink_label_is_written_as_text_next_to_the_ink_dot() {
        let ink = CardInk {
            color_id: "sage".into(),
            hex: 0x2c7352,
        };
        assert_eq!(ink.label(false), Some("苔藓"));
        assert_eq!(ink.label(true), Some("Sage"));
        assert_eq!(
            CardInk {
                color_id: "unknown".into(),
                hex: 0
            }
            .label(false),
            None
        );

        let card = template_card(QuoteCardStyle::Sky);
        let palette = card.resolved_palette();
        assert_eq!(
            palette.header_tag_with_ink(false, Some(&ink)),
            format!("{} · 书摘 · 苔藓", palette.space_name_zh)
        );
        assert_eq!(
            palette.header_tag_with_ink(false, None),
            palette.header_tag(false)
        );

        // 真实渲染：四套版式的页眉胶囊里都能读到墨色文字。
        for template in QuoteCardTemplate::ALL {
            let mut fs = font_system();
            let opts = CardRenderOptions {
                ink: Some(&ink),
                paged: false,
            };
            let (_, trace, _, _) =
                render_template_traced(&card, template, opts, &mut fs).expect("render template");
            let header = role(&trace, "header_tag");
            assert!(
                header.lines.iter().any(|l| l.contains("苔藓")),
                "{template:?}: 页眉必须写出墨色文字标签，实际 {:?}",
                header.lines
            );
        }
    }

    /// ④：单卡装不下时改走续页，**不**静默截断成省略号，也不丢字。
    #[test]
    fn long_excerpt_becomes_continuation_pages_without_ellipsis() {
        let long_text = "傍晚的风从树梢滑下来，把白天的喧嚣留在林子外面。".repeat(60);
        let card = QuoteCardDraft {
            text: long_text.clone(),
            attribution: "《在林间，慢慢来》 · 微光阅读".into(),
            note: Some("这一句读着很安静。".into()),
            style: QuoteCardStyle::Sky,
            inherited_palette: None,
            english: false,
        };
        let expected: String = normalize_card_text(&long_text, usize::MAX)
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();

        for template in QuoteCardTemplate::ALL {
            let mut fs = font_system();
            let paged = CardRenderOptions {
                ink: None,
                paged: true,
            };
            let mut current = card.clone();
            let mut seen = String::new();
            let mut pages = 0usize;
            loop {
                let (_, trace, _, overflow) =
                    render_template_traced(&current, template, paged, &mut fs)
                        .expect("render paged template");
                pages += 1;
                let body = role(&trace, "quote_body");
                for line in &body.lines {
                    assert!(
                        !line.ends_with(ELLIPSIS),
                        "{template:?} 第 {pages} 页仍以省略号截断：{line}"
                    );
                }
                seen.push_str(&body.lines.concat());
                match overflow {
                    Some(rest) if !rest.trim().is_empty() => {
                        assert!(pages < TEMPLATE_MAX_PAGES, "{template:?}: 续页超过上限");
                        current.text = rest;
                        current.note = None;
                    }
                    _ => break,
                }
            }
            assert!(pages >= 2, "{template:?}: 长摘录必须分页");
            let got: String = seen.chars().filter(|c| !c.is_whitespace()).collect();
            assert_eq!(got, expected, "{template:?}: 续页必须完整保留原文");
        }

        // 短摘录仍然只有一页（行为不变）。
        let pages = render_template_pages(
            &template_card(QuoteCardStyle::Sky),
            QuoteCardTemplate::Classic,
            CardRenderOptions::default(),
        )
        .expect("render short pages");
        assert_eq!(pages.len(), 1);
    }

    /// 样张导出：`cargo test -p glow-reading --features ui-test --locked quotecard -- --ignored dump_quotecard_shots`
    #[test]
    #[ignore = "需要时手动导出样张到 <worktree>/target/quotecard-shots/"]
    fn dump_quotecard_shots() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/quotecard-shots");
        std::fs::create_dir_all(&dir).expect("创建样张目录");
        for (template, name) in [
            (QuoteCardTemplate::Classic, "classic"),
            (QuoteCardTemplate::PaperSlip, "paper-slip"),
            (QuoteCardTemplate::Postcard, "postcard"),
            (QuoteCardTemplate::Nightfall, "nightfall"),
            (QuoteCardTemplate::Wide, "wide"),
        ] {
            let (bytes, _, _) = template_render(&template_card(QuoteCardStyle::Sky), template);
            std::fs::write(dir.join(format!("{name}.png")), &bytes).expect("写样张");
        }
        let (bytes, _, _) = long_render(&long_draft(4));
        std::fs::write(dir.join("long-4.png"), &bytes).expect("写长图样张");
        println!("shots written to {}", dir.display());
    }
}
