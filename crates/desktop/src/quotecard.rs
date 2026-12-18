use anyhow::{Context, Result, ensure};
use cosmic_text::{
    Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, SwashCache, Weight, Wrap, fontdb,
};
use std::{
    path::Path,
    sync::{Mutex, OnceLock},
};

const WIDTH: usize = 960;
const HEIGHT: usize = 1240;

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

#[derive(Clone, Copy)]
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

impl<'a> TextStyle<'a> {
    const fn fixed(font_family: &'a str, font_px: i32, weight: i32, color: [u8; 3]) -> Self {
        Self {
            font_family,
            max_font_px: font_px,
            min_font_px: font_px,
            weight,
            color,
            single_line: false,
        }
    }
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

struct TextCtx<'a> {
    font_system: &'a mut FontSystem,
    cache: SwashCache,
    requested_chars: usize,
    drawn_pixels: usize,
}

impl<'a> TextCtx<'a> {
    fn new(font_system: &'a mut FontSystem) -> Self {
        Self {
            font_system,
            cache: SwashCache::new(),
            requested_chars: 0,
            drawn_pixels: 0,
        }
    }
}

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

fn render_png_with_font_system(
    draft: &QuoteCardDraft,
    font_system: &mut FontSystem,
) -> Result<Vec<u8>> {
    ensure!(
        font_system.db().faces().next().is_some(),
        "未找到可用系统字体，无法渲染书摘卡文字，已中止导出以免生成空白图片。"
    );
    let mut text_ctx = TextCtx::new(font_system);
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    let palette = draft.resolved_palette();
    let ink = QuoteCardPalette::rgb_bytes(palette.text_hex);
    let muted = QuoteCardPalette::rgb_bytes(palette.muted_hex);
    let accent = QuoteCardPalette::rgb_bytes(palette.accent_hex);
    let card_bg = QuoteCardPalette::rgb_bytes(palette.paper_hex);
    let bg_rgb = QuoteCardPalette::rgb_bytes(palette.bg_hex);
    let card_border = QuoteCardPalette::rgb_bytes(palette.border_hex);
    let note_bg = QuoteCardPalette::rgb_bytes(palette.note_bg_hex);
    let bg_top = QuoteCardPalette::rgb_bytes(glow_core::theme::blend_over(
        palette.accent_hex,
        if palette.is_dark { 0.08 } else { 0.14 },
        palette.bg_hex,
    ));
    let bg_bot = QuoteCardPalette::rgb_bytes(glow_core::theme::blend_over(
        palette.paper_hex,
        if palette.is_dark { 0.18 } else { 0.35 },
        palette.bg_hex,
    ));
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
        1040.0,
        280.0,
        accent,
        if palette.is_dark { 0.14 } else { 0.12 },
    );
    let card_alpha = if palette.is_dark { 0.96 } else { 0.95 };

    // Soft outer shadow beneath inner stationery card (derived from theme ink/bg, zero pure black)
    let shadow_col = QuoteCardPalette::rgb_bytes(if palette.is_dark {
        glow_core::theme::blend_over(0x080c12, 0.55, palette.bg_hex)
    } else {
        palette.text_hex
    });
    let (cx, cy, cw, ch) = (76, 86, WIDTH as i32 - 152, HEIGHT as i32 - 172);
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

    // Top studio pill badge & decorative quotation accent bar
    let pad_x = cx + 68;
    let content_w = cw - 136;
    canvas.fill_rounded_rect(BoxRect::new(pad_x, cy + 56, 300, 36), 18.0, accent, 0.14);
    canvas.fill_rounded_rect(BoxRect::new(pad_x + 16, cy + 70, 8, 8), 4.0, accent, 0.92);

    let header_tag = palette.header_tag(draft.english);
    draw_text(
        &mut canvas,
        &mut text_ctx,
        &header_tag,
        BoxRect::new(pad_x + 34, cy + 61, 258, 28),
        TextStyle::fixed("Microsoft YaHei UI", 19, 600, accent),
    );

    // Main quote passage (auto-sized & fitted cleanly for both short and long multi-line text)
    let quote_clean = normalize_card_text(&draft.text, 360);
    let char_count = quote_clean.chars().count();
    let max_font_px = if char_count <= 48 {
        44
    } else if char_count <= 110 {
        36
    } else if char_count <= 200 {
        30
    } else {
        26
    };
    let has_note = draft.note.as_deref().is_some_and(|n| !n.trim().is_empty());
    let note_text = draft
        .note
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(|n| normalize_card_text(n, 180));
    let quote_y_top = cy + 198;
    let footer_div_y = cy + ch - 138;
    let attr_y = footer_div_y - 46;
    let region_bottom = attr_y - 30;

    let (quote_px, quote_h) = measure_multiline_fitted(
        &mut text_ctx,
        &quote_clean,
        content_w,
        (region_bottom - quote_y_top - if has_note { 180 } else { 0 }).max(160),
        TextStyle {
            font_family: "KaiTi",
            max_font_px,
            min_font_px: 20,
            weight: 400,
            color: ink,
            single_line: false,
        },
    );
    let note_layout = note_text.as_ref().map(|note_clean| {
        let (_px, text_h) = measure_multiline_fitted(
            &mut text_ctx,
            note_clean,
            content_w - 44,
            120,
            TextStyle {
                font_family: "Microsoft YaHei UI",
                max_font_px: 21,
                min_font_px: 17,
                weight: 400,
                color: ink,
                single_line: false,
            },
        );
        let box_h = (text_h + 64).clamp(108, 184);
        (note_clean.clone(), box_h)
    });
    let block_h = quote_h
        + note_layout
            .as_ref()
            .map(|(_, box_h)| box_h + 28)
            .unwrap_or(0);
    let spare = (region_bottom - quote_y_top - block_h).max(0);
    let quote_y = quote_y_top + (spare / 2).min(188);
    draw_quote_accent(&mut canvas, pad_x, quote_y - 62, accent);

    let max_quote_h = (region_bottom
        - quote_y
        - note_layout
            .as_ref()
            .map(|(_, box_h)| box_h + 28)
            .unwrap_or(0))
    .max(80);
    let _used_h = draw_text_fitted(
        &mut canvas,
        &mut text_ctx,
        &quote_clean,
        BoxRect::new(pad_x, quote_y, content_w, max_quote_h),
        TextStyle {
            font_family: "KaiTi",
            max_font_px: quote_px,
            min_font_px: 20,
            weight: 400,
            color: ink,
            single_line: false,
        },
    );

    // Optional personal note callout box with guaranteed breathing room above attribution
    if let Some((note_clean, note_box_h)) = note_layout.as_ref() {
        let quote_bottom = quote_y + quote_h;
        let box_y = (quote_bottom + 28).min(region_bottom - *note_box_h);
        canvas.fill_rounded_rect(
            BoxRect::new(pad_x, box_y, content_w, *note_box_h),
            18.0,
            note_bg,
            0.92,
        );
        canvas.fill_rounded_rect(
            BoxRect::new(pad_x, box_y + 14, 5, *note_box_h - 28),
            2.5,
            accent,
            0.90,
        );
        draw_text(
            &mut canvas,
            &mut text_ctx,
            if draft.english {
                "Reader Note"
            } else {
                "读时批注"
            },
            BoxRect::new(pad_x + 24, box_y + 16, content_w - 40, 26),
            TextStyle::fixed("Microsoft YaHei UI", 17, 600, accent),
        );
        draw_text_fitted(
            &mut canvas,
            &mut text_ctx,
            note_clean,
            BoxRect::new(
                pad_x + 24,
                box_y + 48,
                content_w - 44,
                (*note_box_h - 62).max(30),
            ),
            TextStyle {
                font_family: "Microsoft YaHei UI",
                max_font_px: 21,
                min_font_px: 17,
                weight: 400,
                color: ink,
                single_line: false,
            },
        );
    }

    // Attribution & signature footer (single-line ellipsis so long titles never collide with divider)
    canvas.fill_rounded_rect(BoxRect::new(pad_x, attr_y + 14, 34, 3), 1.5, accent, 0.85);
    let attr_single = draft
        .attribution
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    draw_text_fitted(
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
    draw_text(
        &mut canvas,
        &mut text_ctx,
        if draft.english { "G" } else { "微" },
        BoxRect::new(pad_x + 10, seal_y + 10, 36, 32),
        TextStyle {
            font_family: "Microsoft YaHei UI",
            max_font_px: 27,
            min_font_px: 22,
            weight: 600,
            color: card_bg,
            single_line: true,
        },
    );
    draw_text(
        &mut canvas,
        &mut text_ctx,
        if draft.english {
            "Glow Reading"
        } else {
            "微光阅读"
        },
        BoxRect::new(pad_x + 68, seal_y + 4, 420, 28),
        TextStyle::fixed("Microsoft YaHei UI", 20, 600, ink),
    );
    draw_text(
        &mut canvas,
        &mut text_ctx,
        if draft.english {
            "A quiet lamp, an open page"
        } else {
            "一盏灯，一本书 · 把触动留给时间"
        },
        BoxRect::new(pad_x + 68, seal_y + 30, 460, 24),
        TextStyle::fixed("Microsoft YaHei UI", 17, 400, muted),
    );

    ensure!(
        text_ctx.requested_chars == 0 || text_ctx.drawn_pixels > 0,
        "系统字体缺少所需字形，未能渲染任何文字像素，已中止导出以免生成空白书摘卡。"
    );

    Ok(encode_png_rgb(WIDTH as u32, HEIGHT as u32, &canvas.rgb))
}

fn normalize_card_text(raw: &str, max_chars: usize) -> String {
    let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = String::new();
    let mut newline_run = 0u8;
    for ch in normalized.trim().chars() {
        if ch == '\n' {
            newline_run = newline_run.saturating_add(1);
            if newline_run <= 2 {
                out.push('\n');
            }
        } else {
            newline_run = 0;
            out.push(ch);
        }
    }
    if out.chars().count() > max_chars {
        let mut truncated: String = out.chars().take(max_chars.saturating_sub(1)).collect();
        truncated = truncated.trim_end().to_owned();
        truncated.push('…');
        truncated
    } else {
        out
    }
}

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
    ensure!(
        font_system.db().faces().next().is_some(),
        "未找到可用系统字体，无法渲染完读票根文字，已中止导出以免生成空白图片。"
    );
    let mut text_ctx = TextCtx::new(font_system);
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    let palette = draft.resolved_palette();
    let ink = QuoteCardPalette::rgb_bytes(palette.text_hex);
    let muted = QuoteCardPalette::rgb_bytes(palette.muted_hex);
    let accent = QuoteCardPalette::rgb_bytes(palette.accent_hex);
    let card_bg = QuoteCardPalette::rgb_bytes(palette.paper_hex);
    let card_border = QuoteCardPalette::rgb_bytes(palette.border_hex);
    let bg_mid = QuoteCardPalette::rgb_bytes(palette.bg_hex);
    let bg_top = QuoteCardPalette::rgb_bytes(glow_core::theme::blend_over(
        palette.accent_hex,
        if palette.is_dark { 0.08 } else { 0.14 },
        palette.bg_hex,
    ));
    let bg_bot = QuoteCardPalette::rgb_bytes(glow_core::theme::blend_over(
        palette.paper_hex,
        if palette.is_dark { 0.16 } else { 0.30 },
        palette.bg_hex,
    ));
    let seal_bg = QuoteCardPalette::rgb_bytes(0xb43d2c);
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
    canvas.fill_radial_glow(770.0, 1020.0, 290.0, accent, 0.16);

    // Ticket body with soft shadow
    let (cx, cy, cw, ch) = (86, 92, WIDTH as i32 - 172, HEIGHT as i32 - 184);
    for layer in 0..5 {
        let spread = (layer + 1) * 5;
        canvas.fill_rounded_rect(
            BoxRect::new(cx - spread / 2, cy + spread, cw + spread, ch + spread / 2),
            28.0,
            [14, 20, 32],
            (0.055 - layer as f32 * 0.009).max(0.006),
        );
    }
    canvas.fill_rounded_rect(BoxRect::new(cx, cy, cw, ch), 26.0, card_bg, 0.96);
    canvas.stroke_rounded_rect(BoxRect::new(cx, cy, cw, ch), 26.0, 2.2, card_border, 0.65);
    canvas.stroke_rounded_rect(
        BoxRect::new(cx + 16, cy + 16, cw - 32, ch - 32),
        18.0,
        1.2,
        accent,
        0.28,
    );

    // Vintage ticket perforation tear line & semicircular side notches
    let tear_y = cy + ch - 300;
    for notch_x in [cx as f32, (cx + cw) as f32] {
        canvas.fill_radial_glow(notch_x, tear_y as f32, 24.0, bg_mid, 1.0);
    }
    let mut dash_x = cx + 38;
    while dash_x < cx + cw - 48 {
        canvas.fill_rounded_rect(BoxRect::new(dash_x, tear_y, 16, 3), 1.5, card_border, 0.65);
        dash_x += 28;
    }

    let pad_x = cx + 62;
    let content_w = cw - 124;

    // Header badge + quiet completion date (zero serial number, zero streak or rank)
    canvas.fill_rounded_rect(BoxRect::new(pad_x, cy + 52, 216, 36), 18.0, accent, 0.14);
    draw_text(
        &mut canvas,
        &mut text_ctx,
        if draft.english {
            "Completion Ticket"
        } else {
            "完读纪念票根"
        },
        BoxRect::new(pad_x + 22, cy + 58, 176, 26),
        TextStyle::fixed("Microsoft YaHei UI", 18, 600, accent),
    );
    let header_date = draft.finished_date.trim();
    if !header_date.is_empty() {
        draw_text_fitted(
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
        );
    }

    // Book title & author
    let title_formatted = if draft.english {
        draft.title.trim().to_owned()
    } else {
        format!("《{}》", draft.title.trim())
    };
    let title_clean = normalize_card_text(&title_formatted, 46);
    draw_text_fitted(
        &mut canvas,
        &mut text_ctx,
        &title_clean,
        BoxRect::new(pad_x, cy + 124, content_w, 108),
        TextStyle {
            font_family: "KaiTi",
            max_font_px: 48,
            min_font_px: 28,
            weight: 700,
            color: ink,
            single_line: false,
        },
    );
    let meta = if draft.english {
        format!(
            "{}  ·  Finished {}",
            draft.author.trim(),
            draft.finished_date.trim()
        )
    } else {
        format!(
            "{}  ·  完读于 {}",
            draft.author.trim(),
            draft.finished_date.trim()
        )
    };
    draw_text_fitted(
        &mut canvas,
        &mut text_ctx,
        &meta,
        BoxRect::new(pad_x, cy + 236, content_w, 34),
        TextStyle {
            font_family: "Microsoft YaHei UI",
            max_font_px: 21,
            min_font_px: 17,
            weight: 500,
            color: muted,
            single_line: true,
        },
    );

    // Optional highlight block
    let mut letter_y = cy + 298;
    if let Some(hl) = draft
        .highlight
        .as_deref()
        .map(str::trim)
        .filter(|h| !h.is_empty())
    {
        let hl_box = BoxRect::new(pad_x, letter_y, content_w, 128);
        canvas.fill_rounded_rect(hl_box, 16.0, accent, 0.08);
        canvas.fill_rounded_rect(
            BoxRect::new(pad_x, letter_y + 14, 5, 100),
            2.5,
            accent,
            0.85,
        );
        draw_text_fitted(
            &mut canvas,
            &mut text_ctx,
            &format!("「{}」", normalize_card_text(hl, 96)),
            BoxRect::new(pad_x + 22, letter_y + 20, content_w - 36, 92),
            TextStyle {
                font_family: "KaiTi",
                max_font_px: 24,
                min_font_px: 18,
                weight: 400,
                color: ink,
                single_line: false,
            },
        );
        letter_y += 152;
    }

    // Completion letter
    let max_letter_h = (tear_y - letter_y - 26).max(160);
    draw_text_fitted(
        &mut canvas,
        &mut text_ctx,
        &normalize_card_text(&draft.letter, 240),
        BoxRect::new(pad_x, letter_y, content_w, max_letter_h),
        TextStyle {
            font_family: "Microsoft YaHei UI",
            max_font_px: 23,
            min_font_px: 18,
            weight: 400,
            color: ink,
            single_line: false,
        },
    );

    // Stub footer + collector seal
    let stub_y = tear_y + 42;
    draw_text(
        &mut canvas,
        &mut text_ctx,
        if draft.english {
            "Glow Reading"
        } else {
            "微光阅读"
        },
        BoxRect::new(pad_x, stub_y + 12, 420, 30),
        TextStyle::fixed("Microsoft YaHei UI", 22, 700, ink),
    );
    draw_text(
        &mut canvas,
        &mut text_ctx,
        if draft.english {
            "Close the cover, keep the quiet · Offline archive"
        } else {
            "合上书页，让余温慢下来 · 离线私密珍藏"
        },
        BoxRect::new(pad_x, stub_y + 52, 480, 28),
        TextStyle::fixed("Microsoft YaHei UI", 18, 400, muted),
    );
    let seal_x = cx + cw - 166;
    let seal_y = stub_y + 6;
    canvas.fill_rounded_rect(BoxRect::new(seal_x, seal_y, 102, 102), 18.0, seal_bg, 0.92);
    canvas.stroke_rounded_rect(
        BoxRect::new(seal_x + 7, seal_y + 7, 88, 88),
        12.0,
        2.0,
        [255, 244, 236],
        0.75,
    );
    draw_text(
        &mut canvas,
        &mut text_ctx,
        if draft.english { "FIN" } else { "完读" },
        BoxRect::new(seal_x + 17, seal_y + 30, 72, 42),
        TextStyle {
            font_family: "Microsoft YaHei UI",
            max_font_px: if draft.english { 28 } else { 34 },
            min_font_px: if draft.english { 24 } else { 28 },
            weight: 600,
            color: [255, 248, 242],
            single_line: true,
        },
    );

    ensure!(
        text_ctx.requested_chars == 0 || text_ctx.drawn_pixels > 0,
        "系统字体缺少所需字形，未能渲染任何文字像素，已中止导出以免生成空白票根。"
    );

    Ok(encode_png_rgb(WIDTH as u32, HEIGHT as u32, &canvas.rgb))
}

pub fn save_ticket_png(draft: &CompletionTicketDraft, path: &Path) -> Result<()> {
    let bytes = render_ticket_png(draft)?;
    glow_core::store::atomic_write(path, &bytes).context("无法保存完读纪念票根 PNG")
}

fn draw_text(
    canvas: &mut Canvas,
    text_ctx: &mut TextCtx<'_>,
    text: &str,
    rect: BoxRect,
    style: TextStyle<'_>,
) -> i32 {
    draw_text_fitted(canvas, text_ctx, text, rect, style)
}

fn resolve_font_family<'a>(db: &fontdb::Database, requested: &'a str) -> Family<'a> {
    let candidates: &[&str] = match requested {
        "KaiTi" => &[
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
        "Microsoft YaHei UI" => &[
            "Microsoft YaHei UI",
            "Microsoft YaHei",
            "PingFang SC",
            "Hiragino Sans GB",
            "Noto Sans CJK SC",
            "Noto Serif CJK SC",
            "WenQuanYi Micro Hei",
            "DejaVu Sans",
        ],
        "Consolas" => &[
            "Consolas",
            "SF Mono",
            "Menlo",
            "JetBrains Mono",
            "DejaVu Sans Mono",
            "Noto Sans Mono",
            "Liberation Mono",
        ],
        _ => &[
            requested,
            "Noto Sans CJK SC",
            "PingFang SC",
            "Microsoft YaHei UI",
            "DejaVu Sans",
        ],
    };
    for &name in candidates {
        let query = fontdb::Query {
            families: &[fontdb::Family::Name(name)],
            ..Default::default()
        };
        if db.query(&query).is_some() {
            return Family::Name(name);
        }
    }
    match requested {
        "KaiTi" => Family::Serif,
        "Consolas" => Family::Monospace,
        _ => Family::SansSerif,
    }
}

fn layout_buffer(
    font_system: &mut FontSystem,
    text: &str,
    font_px: i32,
    line_height_px: f32,
    max_width: Option<f32>,
    attrs: &Attrs<'_>,
) -> Buffer {
    let mut buffer = Buffer::new(font_system, Metrics::new(font_px as f32, line_height_px));
    buffer.set_wrap(Wrap::WordOrGlyph);
    buffer.set_size(max_width, None);
    buffer.set_text(text, attrs, Shaping::Advanced, None);
    buffer.shape_until_scroll(font_system, false);
    buffer
}

fn measure_buffer_height(buffer: &Buffer, line_height_px: f32) -> i32 {
    let lines = buffer.layout_runs().count();
    if lines == 0 {
        0
    } else {
        (lines as f32 * line_height_px).ceil() as i32
    }
}

fn measure_single_line_width(buffer: &Buffer) -> f32 {
    buffer
        .layout_runs()
        .map(|run| run.line_w)
        .fold(0.0f32, f32::max)
}

/// Predict the font size and rendered height used by `draw_text_fitted` for a
/// wrapped text block, so callers can balance a card's vertical composition
/// before drawing a single pixel.
fn measure_multiline_fitted(
    text_ctx: &mut TextCtx<'_>,
    text: &str,
    max_width: i32,
    max_height: i32,
    style: TextStyle<'_>,
) -> (i32, i32) {
    let TextStyle {
        font_family,
        max_font_px,
        min_font_px,
        weight,
        single_line: _,
        color: _,
    } = style;
    let family = resolve_font_family(text_ctx.font_system.db(), font_family);
    let font_weight = Weight(weight.clamp(100, 900) as u16);
    let attrs = Attrs::new().family(family).weight(font_weight);
    let min_px = min_font_px.min(max_font_px).max(12);
    let mut px_try = max_font_px.max(min_px);
    let line_height_for = |px: i32| -> f32 { (px as f32 * 1.32).ceil().max(px as f32 + 4.0) };
    let (chosen_px, chosen_lh, mut chosen_h) = loop {
        let lh = line_height_for(px_try);
        let buf = layout_buffer(
            text_ctx.font_system,
            text,
            px_try,
            lh,
            Some(max_width as f32),
            &attrs,
        );
        let mh = measure_buffer_height(&buf, lh);
        if mh <= max_height || px_try <= min_px {
            break (px_try, lh, mh);
        }
        px_try = (px_try - 2).max(min_px);
    };
    if chosen_h > max_height {
        let chars: Vec<char> = text.chars().collect();
        let mut lo = 1usize;
        let mut hi = chars.len();
        let mut best_h = max_height;
        while lo <= hi {
            let mid = (lo + hi) / 2;
            let mut candidate: String = chars[..mid].iter().collect();
            candidate = candidate.trim_end().to_owned();
            candidate.push('…');
            let b = layout_buffer(
                text_ctx.font_system,
                &candidate,
                chosen_px,
                chosen_lh,
                Some(max_width as f32),
                &attrs,
            );
            let mh = measure_buffer_height(&b, chosen_lh);
            if mh <= max_height {
                best_h = mh;
                lo = mid + 1;
            } else {
                if mid == 0 {
                    break;
                }
                hi = mid - 1;
            }
        }
        chosen_h = best_h;
    }
    (chosen_px, chosen_h)
}

/// Unified cross-platform (Windows / macOS / Linux) text layout & rasterization via `cosmic-text`.
fn draw_text_fitted(
    canvas: &mut Canvas,
    text_ctx: &mut TextCtx<'_>,
    text: &str,
    rect: BoxRect,
    style: TextStyle<'_>,
) -> i32 {
    let BoxRect { x, y, w, h } = rect;
    let TextStyle {
        font_family,
        max_font_px,
        min_font_px,
        weight,
        color,
        single_line,
    } = style;

    if text.is_empty() || w <= 2 || h <= 2 {
        return 0;
    }

    let non_ws = text.chars().filter(|c| !c.is_whitespace()).count();
    text_ctx.requested_chars += non_ws;

    let family = resolve_font_family(text_ctx.font_system.db(), font_family);
    let font_weight = Weight(weight.clamp(100, 900) as u16);
    let attrs = Attrs::new().family(family).weight(font_weight);

    let min_px = min_font_px.min(max_font_px).max(12);
    let mut px_try = max_font_px.max(min_px);
    let line_height_for = |px: i32| -> f32 {
        if single_line {
            (px as f32 * 1.18).ceil().max(px as f32 + 2.0)
        } else {
            (px as f32 * 1.32).ceil().max(px as f32 + 4.0)
        }
    };

    let (chosen_px, chosen_lh, mut buffer, mut chosen_h) = if single_line {
        let lh = line_height_for(px_try);
        let full_buf = layout_buffer(text_ctx.font_system, text, px_try, lh, None, &attrs);
        let full_w = measure_single_line_width(&full_buf);
        if full_w <= w as f32 {
            let mh = measure_buffer_height(&full_buf, lh);
            (px_try, lh, full_buf, mh)
        } else {
            let chars: Vec<char> = text.chars().collect();
            let mut lo = 1usize;
            let mut hi = chars.len();
            let mut best = String::from("…");
            while lo <= hi {
                let mid = (lo + hi) / 2;
                let mut candidate: String = chars[..mid].iter().collect();
                candidate = candidate.trim_end().to_owned();
                candidate.push('…');
                let b = layout_buffer(text_ctx.font_system, &candidate, px_try, lh, None, &attrs);
                if measure_single_line_width(&b) <= w as f32 {
                    best = candidate;
                    lo = mid + 1;
                } else {
                    if mid == 0 {
                        break;
                    }
                    hi = mid - 1;
                }
            }
            let buf = layout_buffer(text_ctx.font_system, &best, px_try, lh, None, &attrs);
            let mh = measure_buffer_height(&buf, lh);
            (px_try, lh, buf, mh)
        }
    } else {
        loop {
            let lh = line_height_for(px_try);
            let buf = layout_buffer(
                text_ctx.font_system,
                text,
                px_try,
                lh,
                Some(w as f32),
                &attrs,
            );
            let mh = measure_buffer_height(&buf, lh);
            if mh <= h || px_try <= min_px {
                break (px_try, lh, buf, mh);
            }
            px_try = (px_try - 2).max(min_px);
        }
    };

    // If multi-line text still exceeds max height at min_font_px, binary-search a clean
    // character-boundary truncation with "…" so glyphs are never sliced mid-line.
    if !single_line && chosen_h > h {
        let chars: Vec<char> = text.chars().collect();
        let mut lo = 1usize;
        let mut hi = chars.len();
        let mut best = String::from("…");
        let mut best_h = h;
        while lo <= hi {
            let mid = (lo + hi) / 2;
            let mut candidate: String = chars[..mid].iter().collect();
            candidate = candidate.trim_end().to_owned();
            candidate.push('…');
            let b = layout_buffer(
                text_ctx.font_system,
                &candidate,
                chosen_px,
                chosen_lh,
                Some(w as f32),
                &attrs,
            );
            let mh = measure_buffer_height(&b, chosen_lh);
            if mh <= h {
                best = candidate;
                best_h = mh;
                lo = mid + 1;
            } else {
                if mid == 0 {
                    break;
                }
                hi = mid - 1;
            }
        }
        buffer = layout_buffer(
            text_ctx.font_system,
            &best,
            chosen_px,
            chosen_lh,
            Some(w as f32),
            &attrs,
        );
        chosen_h = best_h;
    }

    let white = Color::rgb(255, 255, 255);
    let mut drawn = 0usize;
    buffer.draw(
        text_ctx.font_system,
        &mut text_ctx.cache,
        white,
        |gx, gy, gw, gh, px_color| {
            let cov = (px_color.a() as f32) / 255.0;
            if cov <= 0.005 {
                return;
            }
            for dy in 0..(gh as i32) {
                let ly = gy + dy;
                if ly < 0 || ly >= h {
                    continue;
                }
                for dx in 0..(gw as i32) {
                    let lx = gx + dx;
                    if lx < 0 || lx >= w {
                        continue;
                    }
                    canvas.blend_px(x + lx, y + ly, color, cov);
                    if cov > 0.02 {
                        drawn += 1;
                    }
                }
            }
        },
    );
    text_ctx.drawn_pixels += drawn;

    chosen_h.min(h)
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

#[cfg(test)]
mod tests {
    use super::*;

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
            assert_eq!((w, h), (WIDTH as u32, HEIGHT as u32));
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
            assert_eq!((w, h), (WIDTH as u32, HEIGHT as u32));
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
        assert_eq!((tw, th), (WIDTH as u32, HEIGHT as u32));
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
        let bytes = render_png(&draft).unwrap();
        let (w, _, rgb) = decode_rgb(&bytes);
        // Header badge text, quote body, and attribution regions must have non-zero glyph bboxes
        for (name, rect) in [
            ("quote_header", BoxRect::new(150, 125, 250, 42)),
            ("quote_body", BoxRect::new(124, 260, 710, 320)),
            ("quote_attribution", BoxRect::new(124, 960, 710, 80)),
        ] {
            let bbox = region_ink_bbox(w, &rgb, rect)
                .unwrap_or_else(|| panic!("expected rendered glyph bbox in {name}"));
            assert!(
                bbox.0 > 12 && bbox.1 > 8,
                "glyph bbox too small in {name}: {bbox:?}"
            );
        }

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
        let t_bytes = render_ticket_png(&ticket).unwrap();
        let (tw, _, trgb) = decode_rgb(&t_bytes);
        for (name, rect) in [
            ("ticket_header_and_no", BoxRect::new(120, 120, 720, 60)),
            ("ticket_title", BoxRect::new(120, 210, 720, 140)),
            ("ticket_date_meta", BoxRect::new(120, 360, 720, 70)),
            ("ticket_seal", BoxRect::new(720, 1000, 140, 140)),
        ] {
            let bbox = region_ink_bbox(tw, &trgb, rect)
                .unwrap_or_else(|| panic!("expected rendered glyph bbox in {name}"));
            assert!(
                bbox.0 > 10 && bbox.1 > 8,
                "glyph bbox too small in {name}: {bbox:?}"
            );
        }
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
}
