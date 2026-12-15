use crate::{
    Store, Theme,
    library::{pack, safe_path, unpack},
    store::atomic_write,
};
use anyhow::{Context, Result, ensure};
use std::{collections::BTreeMap, fs, path::Path};

fn valid_image(bytes: &[u8]) -> bool {
    bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        || bytes.starts_with(&[0xff, 0xd8, 0xff])
        || (bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP")
}

fn font_family(bytes: &[u8]) -> Result<String> {
    let face = ttf_parser::Face::parse(bytes, 0)
        .map_err(|_| anyhow::anyhow!("无法读取字体，请选择有效 TTF 或 OTF"))?;
    face.names()
        .into_iter()
        .find(|name| name.name_id == ttf_parser::name_id::FAMILY && name.is_unicode())
        .and_then(|name| name.to_string())
        .context("字体缺少家族名称")
}

fn valid_audio(bytes: &[u8]) -> bool {
    (bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE")
        || bytes.starts_with(b"OggS")
        || bytes.starts_with(b"ID3")
        || (bytes.len() >= 2 && bytes[0] == 0xff && bytes[1] & 0xe0 == 0xe0)
}

pub fn color(value: &str) -> Option<u32> {
    if value.len() != 7 || !value.starts_with('#') {
        return None;
    }
    u32::from_str_radix(&value[1..], 16).ok()
}

pub fn relative_luminance(hex_color: u32) -> f32 {
    let channel = |v: u32| {
        let f = v as f32 / 255.0;
        if f <= 0.04045 {
            f / 12.92
        } else {
            ((f + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel((hex_color >> 16) & 255)
        + 0.7152 * channel((hex_color >> 8) & 255)
        + 0.0722 * channel(hex_color & 255)
}

/// Returns `true` when `#RRGGBB` has WCAG relative luminance `L < 0.179` (dark surface).
pub fn is_dark_hex(value: &str) -> bool {
    color(value).is_some_and(|c| relative_luminance(c) < 0.179)
}

/// Unrounded WCAG contrast ratio between two `0xRRGGBB` sRGB colors.
pub fn contrast_u32(a: u32, b: u32) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

pub fn contrast(a: &str, b: &str) -> f32 {
    contrast_u32(color(a).unwrap_or(0), color(b).unwrap_or(0))
}

/// Exact HSL saturation in `[0.0, 1.0]` for `0xRRGGBB`.
pub fn hsl_saturation(hex_color: u32) -> f32 {
    let r = ((hex_color >> 16) & 255) as f32 / 255.0;
    let g = ((hex_color >> 8) & 255) as f32 / 255.0;
    let b = (hex_color & 255) as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    if delta <= f32::EPSILON {
        return 0.0;
    }
    let l = (max + min) * 0.5;
    let denom = 1.0 - (2.0 * l - 1.0).abs();
    if denom <= f32::EPSILON {
        0.0
    } else {
        (delta / denom).clamp(0.0, 1.0)
    }
}

/// Standard sRGB source-over alpha composite of `fg` at `alpha` over opaque `bg`.
pub fn blend_over(fg: u32, alpha: f32, bg: u32) -> u32 {
    let a = alpha.clamp(0.0, 1.0);
    let inv = 1.0 - a;
    let mix = |f: u32, b: u32| -> u32 {
        ((f as f32 * a + b as f32 * inv).round() as i32).clamp(0, 255) as u32
    };
    let r = mix((fg >> 16) & 255, (bg >> 16) & 255);
    let g = mix((fg >> 8) & 255, (bg >> 8) & 255);
    let b = mix(fg & 255, bg & 255);
    (r << 16) | (g << 8) | b
}

/// CSS `mix-blend-mode: multiply` composited with `alpha` over opaque `base`.
pub fn blend_multiply(overlay: u32, alpha: f32, base: u32) -> u32 {
    let a = alpha.clamp(0.0, 1.0);
    let ch = |o: u32, b: u32| -> u32 {
        let of = o as f32 / 255.0;
        let bf = b as f32 / 255.0;
        let multiplied = of * bf;
        let out = bf * (1.0 - a) + multiplied * a;
        ((out * 255.0).round() as i32).clamp(0, 255) as u32
    };
    let r = ch((overlay >> 16) & 255, (base >> 16) & 255);
    let g = ch((overlay >> 8) & 255, (base >> 8) & 255);
    let b = ch(overlay & 255, base & 255);
    (r << 16) | (g << 8) | b
}

/// CSS `mix-blend-mode: screen` composited with `alpha` over opaque `base`.
pub fn blend_screen(overlay: u32, alpha: f32, base: u32) -> u32 {
    let a = alpha.clamp(0.0, 1.0);
    let ch = |o: u32, b: u32| -> u32 {
        let of = o as f32 / 255.0;
        let bf = b as f32 / 255.0;
        let screened = 1.0 - (1.0 - of) * (1.0 - bf);
        let out = bf * (1.0 - a) + screened * a;
        ((out * 255.0).round() as i32).clamp(0, 255) as u32
    };
    let r = ch((overlay >> 16) & 255, (base >> 16) & 255);
    let g = ch((overlay >> 8) & 255, (base >> 8) & 255);
    let b = ch(overlay & 255, base & 255);
    (r << 16) | (g << 8) | b
}

/// Derives an interactive boundary color that meets `>= 3.0:1` contrast against `surface`.
/// Uses `preferred` when compliant, otherwise blends `surface` toward `ink` until `>= 3.2:1`.
pub fn derive_functional_border(surface: u32, ink: u32, preferred: u32) -> u32 {
    if contrast_u32(preferred, surface) >= 3.0 {
        return preferred;
    }
    for step in 20..=100 {
        let cand = blend_over(ink, step as f32 / 100.0, surface);
        if contrast_u32(cand, surface) >= 3.2 {
            return cand;
        }
    }
    ink
}

/// Steps highlight fill opacity down from `base_alpha` (0.24 light / 0.30 dark) so `text`
/// over the composited highlight surface remains `>= 7.0:1` (AAA, DESIGN.md §2.2).
pub fn derive_compliant_highlight_alpha(ink: u32, paper: u32, text: u32, base_alpha: f32) -> f32 {
    let mut a = base_alpha.clamp(0.06, 0.40);
    while a > 0.08 {
        let surface = blend_over(ink, a, paper);
        if contrast_u32(text, surface) >= 7.0 {
            return a;
        }
        a = (a - 0.02).max(0.08);
    }
    a
}

#[derive(Debug, Clone)]
pub struct ThemeContrastReport {
    pub text_on_paper: f32,
    pub muted_on_paper: f32,
    pub accent_on_paper: f32,
    pub accent_on_background: f32,
    pub accent_saturation: f32,
}

impl ThemeContrastReport {
    pub fn is_passing(&self) -> bool {
        self.text_on_paper >= 7.0
            && self.muted_on_paper >= 4.5
            && self.accent_on_paper >= 4.5
            && self.accent_on_background >= 4.5
            && self.accent_saturation < 0.80
    }

    pub fn failing_pairs(&self, english: bool) -> Vec<String> {
        let mut issues = Vec::new();
        if self.text_on_paper < 7.0 {
            issues.push(if english {
                format!("Text/Paper {:.2}:1 (requires >= 7.0:1)", self.text_on_paper)
            } else {
                format!("正文/纸面 {:.2}:1（要求 >= 7.0:1）", self.text_on_paper)
            });
        }
        if self.muted_on_paper < 4.5 {
            issues.push(if english {
                format!(
                    "Muted/Paper {:.2}:1 (requires >= 4.5:1)",
                    self.muted_on_paper
                )
            } else {
                format!(
                    "次要文字/纸面 {:.2}:1（要求 >= 4.5:1）",
                    self.muted_on_paper
                )
            });
        }
        if self.accent_on_paper < 4.5 {
            issues.push(if english {
                format!(
                    "Accent/Paper {:.2}:1 (requires >= 4.5:1)",
                    self.accent_on_paper
                )
            } else {
                format!("强调色/纸面 {:.2}:1（要求 >= 4.5:1）", self.accent_on_paper)
            });
        }
        if self.accent_on_background < 4.5 {
            issues.push(if english {
                format!(
                    "Accent/Backdrop {:.2}:1 (requires >= 4.5:1)",
                    self.accent_on_background
                )
            } else {
                format!(
                    "强调色/底色 {:.2}:1（要求 >= 4.5:1）",
                    self.accent_on_background
                )
            });
        }
        if self.accent_saturation >= 0.80 {
            issues.push(if english {
                format!(
                    "Accent saturation {:.1}% (requires < 80%)",
                    self.accent_saturation * 100.0
                )
            } else {
                format!(
                    "强调色饱和度 {:.1}%（要求 < 80%）",
                    self.accent_saturation * 100.0
                )
            });
        }
        issues
    }
}

pub fn audit_theme(theme: &Theme) -> ThemeContrastReport {
    let accent_u32 = color(&theme.accent).unwrap_or(0);
    ThemeContrastReport {
        text_on_paper: contrast(&theme.text, &theme.paper),
        muted_on_paper: contrast(&theme.muted, &theme.paper),
        accent_on_paper: contrast(&theme.accent, &theme.paper),
        accent_on_background: contrast(&theme.accent, &theme.background),
        accent_saturation: hsl_saturation(accent_u32),
    }
}

pub fn validate(theme: &Theme) -> Result<()> {
    ensure!(theme.version == 1, "不支持的主题包版本");
    ensure!(
        !theme.name.trim().is_empty() && theme.name.len() <= 120,
        "主题名称需为 1—40 个汉字"
    );
    ensure!(
        !theme.id.is_empty()
            && theme.id.len() <= 80
            && theme
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-'),
        "主题标识无效"
    );
    for c in [
        &theme.background,
        &theme.paper,
        &theme.text,
        &theme.muted,
        &theme.accent,
    ] {
        ensure!(color(c).is_some(), "颜色必须使用 #RRGGBB 格式");
    }
    ensure!(
        (14.0..=36.0).contains(&theme.font_size)
            && (1.3..=2.6).contains(&theme.line_height)
            && (400..=1100).contains(&theme.width),
        "阅读排版参数超出范围"
    );
    ensure!(
        (0.0..=1.0).contains(&theme.overlay) && (0.0..=1.0).contains(&theme.volume),
        "遮罩或音量超出范围"
    );
    ensure!(
        theme.font.len() <= 300 && !theme.font.contains([';', '{', '}', '\n', '"', '\\']),
        "字体名称无效"
    );
    for (asset, extensions) in [
        (&theme.image, &["png", "jpg", "jpeg", "webp"][..]),
        (&theme.font_asset, &["ttf", "otf"][..]),
        (&theme.audio, &["wav", "ogg", "mp3"][..]),
    ] {
        if let Some(name) = asset {
            ensure!(safe_path(name), "主题素材路径无效");
            ensure!(
                extensions.contains(
                    &Path::new(name)
                        .extension()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                ),
                "不支持的素材类型"
            );
        }
    }
    ensure!(
        contrast(&theme.text, &theme.paper) >= 4.5,
        "正文对比度不足 4.5:1，请调整文字或纸面颜色"
    );
    Ok(())
}

/// Strict DESIGN.md §2.2 validation for applying, saving, or importing custom themes.
/// Enforces unrounded WCAG AAA body text (>=7:1), AA muted & accent (>=4.5:1 on paper & backdrop),
/// and accent HSL saturation (<80%). Legacy persisted archives use `validate()` to preserve compatibility.
pub fn validate_strict(theme: &Theme) -> Result<()> {
    validate(theme)?;
    let report = audit_theme(theme);
    let failures = report.failing_pairs(false);
    ensure!(
        failures.is_empty(),
        "配色未通过对比度或饱和度校验：{}",
        failures.join("；")
    );
    Ok(())
}

#[derive(Debug, Clone)]
pub struct ThemePackagePreview {
    pub theme: Theme,
    pub text_contrast: f32,
    pub accent_contrast: f32,
    pub has_image: bool,
    pub has_font: bool,
    pub has_audio: bool,
    pub archive_bytes: u64,
}

/// Validates and inspects a `.glowtheme` archive without mutating `Store` or writing to disk.
pub fn inspect_theme_package(path: &Path) -> Result<ThemePackagePreview> {
    let archive_bytes = fs::metadata(path)?.len();
    ensure!(archive_bytes <= crate::library::MAX_ARCHIVE, "主题包过大");
    let files = unpack(&fs::read(path)?)?;
    let mut theme: Theme =
        serde_json::from_slice(files.get("theme.json").context("主题包缺少 theme.json")?)?;
    validate_strict(&theme)?;
    for name in [&theme.image, &theme.font_asset, &theme.audio]
        .into_iter()
        .flatten()
    {
        ensure!(files.contains_key(name), "主题包缺少引用的素材");
    }
    if let Some(name) = &theme.image {
        ensure!(valid_image(&files[name]), "主题背景图片已损坏或格式不符");
    }
    if let Some(name) = &theme.font_asset {
        theme.font = font_family(&files[name])?;
    }
    if let Some(name) = &theme.audio {
        ensure!(valid_audio(&files[name]), "主题环境音已损坏或格式不符");
    }
    for name in files.keys() {
        if name != "theme.json" {
            ensure!(
                [&theme.image, &theme.font_asset, &theme.audio]
                    .into_iter()
                    .flatten()
                    .any(|n| n == name),
                "主题包包含未声明文件"
            );
        }
    }
    let text_contrast = contrast(&theme.text, &theme.paper);
    let accent_contrast = contrast(&theme.accent, &theme.paper);
    Ok(ThemePackagePreview {
        has_image: theme.image.is_some(),
        has_font: theme.font_asset.is_some(),
        has_audio: theme.audio.is_some(),
        text_contrast,
        accent_contrast,
        archive_bytes,
        theme,
    })
}

impl Store {
    pub fn save_theme(&mut self, theme: Theme) -> Result<()> {
        validate_strict(&theme)?;
        self.state.custom_themes.retain(|t| t.id != theme.id);
        self.state.custom_themes.push(theme.clone());
        self.state.theme = theme;
        self.save()
    }
    pub fn delete_custom_theme(&mut self, id: &str) -> Result<bool> {
        let existed = self.state.custom_themes.iter().any(|t| t.id == id);
        if !existed {
            return Ok(false);
        }
        let prev_custom = self.state.custom_themes.clone();
        let prev_active = self.state.theme.clone();
        self.state.custom_themes.retain(|t| t.id != id);
        if self.state.theme.id == id {
            self.state.theme = Theme::default();
        }
        if let Err(err) = self.save() {
            self.state.custom_themes = prev_custom;
            self.state.theme = prev_active;
            return Err(err);
        }
        if crate::library::safe_path(id) {
            let dir = self.root.join("themes").join(id);
            if dir.exists() {
                let _ = fs::remove_dir_all(dir);
            }
        }
        Ok(true)
    }
    pub fn import_theme(&mut self, path: &Path) -> Result<Theme> {
        let preview = inspect_theme_package(path)?;
        let files = unpack(&fs::read(path)?)?;
        let mut theme = preview.theme;
        theme.id = format!("custom-{}", uuid::Uuid::new_v4());
        let dir = self.root.join("themes").join(&theme.id);
        for (name, bytes) in &files {
            atomic_write(&dir.join(name), bytes)?;
        }
        self.save_theme(theme.clone())?;
        Ok(theme)
    }
    pub fn export_theme(&self, theme: &Theme, path: &Path) -> Result<()> {
        validate(theme)?;
        let mut files = BTreeMap::new();
        files.insert("theme.json".into(), serde_json::to_vec_pretty(theme)?);
        for name in [&theme.image, &theme.font_asset, &theme.audio]
            .into_iter()
            .flatten()
        {
            files.insert(
                name.clone(),
                fs::read(self.root.join("themes").join(&theme.id).join(name))?,
            );
        }
        atomic_write(path, &pack(&files)?)
    }
    pub fn copy_theme_asset(&self, theme: &mut Theme, kind: &str, path: &Path) -> Result<()> {
        ensure!(
            fs::metadata(path)?.len() <= 25 * 1024 * 1024,
            "单个素材不能超过 25 MB"
        );
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        let name = format!("{kind}.{ext}");
        let mut next = theme.clone();
        match kind {
            "background" => {
                ensure!(valid_image(&fs::read(path)?), "背景图片已损坏或格式不符");
                next.image = Some(name.clone());
            }
            "font" => {
                let bytes = fs::read(path)?;
                next.font = font_family(&bytes)?;
                next.font_asset = Some(name.clone());
            }
            "audio" => {
                ensure!(valid_audio(&fs::read(path)?), "环境音已损坏或格式不符");
                next.audio = Some(name.clone());
            }
            _ => anyhow::bail!("未知素材类型"),
        }
        validate(&next)?;
        atomic_write(
            &self.root.join("themes").join(&theme.id).join(&name),
            &fs::read(path)?,
        )?;
        *theme = next;
        Ok(())
    }
    pub fn duplicate_theme(&self, original: &Theme) -> Result<Theme> {
        let mut theme = original.clone();
        theme.id = format!("custom-{}", uuid::Uuid::new_v4());
        for asset in [&theme.image, &theme.font_asset, &theme.audio]
            .into_iter()
            .flatten()
        {
            let bytes = fs::read(self.root.join("themes").join(&original.id).join(asset))?;
            atomic_write(
                &self.root.join("themes").join(&theme.id).join(asset),
                &bytes,
            )?;
        }
        Ok(theme)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_are_readable() {
        let all = crate::model::themes();
        let ids: Vec<&str> = all.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(
            ids,
            vec![
                "forest", "paper", "night", "prism", "totoro", "spirited", "howl", "kiki",
                "lantern"
            ]
        );
        for theme in all {
            validate(&theme).unwrap();
            assert!(
                contrast(&theme.text, &theme.paper) >= 7.0,
                "{} text contrast should be comfortable for long reading",
                theme.id
            );
            assert!(
                contrast(&theme.muted, &theme.paper) >= 4.5,
                "{} muted text contrast should pass WCAG AA",
                theme.id
            );
            assert!(
                contrast(&theme.accent, &theme.paper) >= 4.5,
                "{} accent button contrast on paper should pass WCAG AA",
                theme.id
            );
            assert!(
                contrast(&theme.accent, &theme.background) >= 4.5,
                "{} accent contrast on background should pass WCAG AA",
                theme.id
            );
            let expected_dark = matches!(theme.id.as_str(), "night" | "lantern" | "prism");
            assert_eq!(
                is_dark_hex(&theme.paper),
                expected_dark,
                "{} paper polarity mismatch",
                theme.id
            );
            assert_eq!(
                is_dark_hex(&theme.background),
                expected_dark,
                "{} background polarity mismatch",
                theme.id
            );
        }
    }

    #[test]
    fn wcag_luminance_polarity_handles_boundary_and_invalid_hex() {
        assert!(is_dark_hex("#0F151E"));
        assert!(is_dark_hex("#161F2B"));
        assert!(is_dark_hex("#757575")); // L ≈ 0.178 < 0.179
        assert!(!is_dark_hex("#767676")); // L ≈ 0.181 >= 0.179
        assert!(!is_dark_hex("#F8FCFF"));
        assert!(!is_dark_hex("invalid"));
    }
    #[test]
    fn package_roundtrip_and_rejection() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Store::open(dir.path().join("data")).unwrap();
        let p = dir.path().join("a.glowtheme");
        let t = Theme::default();
        s.export_theme(&t, &p).unwrap();
        let got = s.import_theme(&p).unwrap();
        assert_eq!(got.name, t.name);
        assert_eq!(got.paper, t.paper);
        let before = s.state.theme.clone();
        fs::write(&p, b"broken").unwrap();
        assert!(s.import_theme(&p).is_err());
        assert_eq!(s.state.theme, before);
        let mut t = Theme {
            image: Some("../x.png".into()),
            ..Theme::default()
        };
        assert!(validate(&t).is_err());
        t.image = None;
        t.text = t.paper.clone();
        assert!(validate(&t).is_err());
    }

    #[test]
    fn packaged_background_asset_round_trips_and_bad_assets_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().join("data")).unwrap();
        let mut theme = store.duplicate_theme(&Theme::default()).unwrap();
        let image = dir.path().join("background.png");
        fs::write(&image, include_bytes!("../../../assets/scene.png")).unwrap();
        store
            .copy_theme_asset(&mut theme, "background", &image)
            .unwrap();
        let package = dir.path().join("scene.glowtheme");
        store.export_theme(&theme, &package).unwrap();
        let imported = store.import_theme(&package).unwrap();
        assert!(imported.image.is_some());
        assert!(
            store
                .root
                .join("themes")
                .join(imported.id)
                .join(imported.image.unwrap())
                .exists()
        );

        let broken = dir.path().join("background.png");
        fs::write(&broken, b"not an image").unwrap();
        assert!(
            store
                .copy_theme_asset(&mut theme, "background", &broken)
                .is_err()
        );
        let broken_font = dir.path().join("font.ttf");
        fs::write(&broken_font, b"not a font").unwrap();
        assert!(
            store
                .copy_theme_asset(&mut theme, "font", &broken_font)
                .is_err()
        );
    }

    #[test]
    fn inspects_theme_package_without_mutating_store_and_deletes_custom_theme() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().join("data")).unwrap();
        let mut draft = store.duplicate_theme(&Theme::default()).unwrap();
        draft.name = "暮雪茶寮".into();
        let image = dir.path().join("scene.png");
        fs::write(&image, include_bytes!("../../../assets/scene.png")).unwrap();
        store
            .copy_theme_asset(&mut draft, "background", &image)
            .unwrap();
        let package = dir.path().join("tea.glowtheme");
        store.export_theme(&draft, &package).unwrap();

        let preview = inspect_theme_package(&package).unwrap();
        assert_eq!(preview.theme.name, "暮雪茶寮");
        assert!(preview.text_contrast >= 7.0);
        assert!(preview.accent_contrast >= 4.5);
        assert!(preview.has_image);
        assert!(!preview.has_font);
        assert!(!preview.has_audio);
        assert!(preview.archive_bytes > 100);
        assert!(
            store.state.custom_themes.is_empty(),
            "inspect_theme_package must not mutate store state"
        );

        let imported = store.import_theme(&package).unwrap();
        assert_eq!(store.state.custom_themes.len(), 1);
        assert_eq!(store.state.theme.id, imported.id);
        let asset_dir = store.root.join("themes").join(&imported.id);
        assert!(asset_dir.exists());

        assert!(store.delete_custom_theme(&imported.id).unwrap());
        assert!(store.state.custom_themes.is_empty());
        assert_eq!(store.state.theme.id, Theme::default().id);
        assert!(!asset_dir.exists());
        assert!(!store.delete_custom_theme("non-existent-id").unwrap());
    }
}
