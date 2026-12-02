use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const BRIDGE_PROTOCOL_VERSION: u32 = 1;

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
    },
    TtsClear {},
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

pub fn render_typescript_bindings() -> String {
    let cfg = ts_rs::Config::new().with_large_int("number");
    let declarations = [
        ReaderMode::decl(&cfg),
        EdgePosition::decl(&cfg),
        ZenAction::decl(&cfg),
        BridgeTheme::decl(&cfg),
        BridgeHighlight::decl(&cfg),
        TocEntry::decl(&cfg),
        SearchHit::decl(&cfg),
        BridgeCommand::decl(&cfg),
        BridgeCommandEnvelope::decl(&cfg),
        BridgeEvent::decl(&cfg),
        BridgeEventEnvelope::decl(&cfg),
    ];
    let mut out =
        String::from("// GENERATED FILE — DO NOT EDIT\n// Source: crates/core/src/bridge.rs\n\n");
    for decl in declarations {
        out.push_str("export ");
        out.push_str(decl.trim());
        out.push_str("\n\n");
    }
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
    }

    Ok(BridgeEventEnvelope {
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
        ];
        assert_eq!(events.len(), 15);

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
}
