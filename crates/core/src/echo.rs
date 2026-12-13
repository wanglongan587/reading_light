use crate::{EchoResult, Quote};

pub const MOODS: &[&str] = &["孤独", "疲惫", "迷茫", "失落", "成长", "希望"];

pub fn quotes() -> Vec<Quote> {
    serde_json::from_str(include_str!("../../../assets/quotes.json"))
        .expect("bundled quote corpus must be validated")
}

/// Initializes a clean, noise-free passage echo result without injecting unrelated
/// classical poems (`quotes.json`) or pre-written first-person template reflections.
/// Preserves the persisted `EchoResult` schema for full archive compatibility.
pub fn passage_echo(_text: &str) -> EchoResult {
    EchoResult {
        quotes: vec![],
        reply: String::new(),
        demo: true,
    }
}

pub fn respond(text: &str, mood: Option<&str>) -> EchoResult {
    // Passage echo (`mood == None`) never stuffs hardcoded classical poems or
    // pre-written first-person template reflections; real recall comes from local FTS5
    // memories and explicit two-click AI deep reading.
    let Some(tag) = mood.filter(|m| MOODS.contains(m)) else {
        return passage_echo(text);
    };
    let quotes = quotes()
        .into_iter()
        .filter(|q| q.tags.iter().any(|t| t == tag))
        .take(3)
        .collect();
    let reply = match tag {
        "孤独" => "有些话，一时找不到可以说给谁听。你可以先把它放在这里，不必急着解释清楚。",
        "疲惫" => "今天走到这里，也许已经用了很多力气。先歇一会儿吧，这一页会等你。",
        "迷茫" => "还看不清方向的时候，不必马上给自己一个答案。我们可以先停在这段文字旁边。",
        "失落" => "难过的感觉，不需要立刻被赶走。给它一点位置，也给自己一点时间。",
        "成长" => "有些变化很轻，只有你自己知道它有多不容易。可以慢一点，按自己的步子走。",
        "希望" => "不必替明天做保证。此刻有一点让你愿意抬头看的微光，就已经很好。",
        _ => "先停在这里歇一会儿，这一页会等你。",
    };
    EchoResult {
        quotes,
        reply: reply.into(),
        demo: true,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corpus_and_matching() {
        let all = quotes();
        assert!(all.len() >= 45);
        let ids: std::collections::HashSet<_> = all.iter().map(|q| &q.id).collect();
        assert_eq!(ids.len(), all.len());
        assert!(all.iter().all(|q| !q.text.is_empty()
            && !q.author.is_empty()
            && q.source.starts_with("https://")));
        for mood in MOODS {
            assert_eq!(respond("", Some(mood)).quotes.len(), 3);
        }
        // Passage echo must NEVER inject unrelated classical poems or pre-written template replies,
        // even when the passage contains single characters like 海/月/书 or mood keywords.
        for sample in [
            "三角形的内角和",
            "今天很疲惫",
            "岁月在回忆里缓慢流动",
            "海风吹过蓝天与白云",
            "深夜窗边的一盏微光与明月",
            "翻开这页书信与诗句",
            "温柔的相遇与告别",
            "春风吹过林间的花树",
        ] {
            let res = respond(sample, None);
            assert!(
                res.quotes.is_empty(),
                "passage echo must not stuff classical poems for: {sample}"
            );
            assert!(
                res.reply.is_empty(),
                "passage echo must not stuff template reflection for: {sample}"
            );
            assert!(res.demo);
            let direct = passage_echo(sample);
            assert!(direct.quotes.is_empty());
            assert!(direct.reply.is_empty());
            assert_eq!(res.demo, direct.demo);
        }
        // Backward compatibility: historical serialized EchoResult archives still deserialize cleanly.
        let legacy_json = r#"{"quotes":[{"id":"q1","text":"旧摘录","author":"作者","work":"书名","edition":"版次","chapter":"一","source":"https://example.com","tags":["时间"],"spoiler":false}],"reply":"旧回复","demo":true}"#;
        let parsed: EchoResult = serde_json::from_str(legacy_json).unwrap();
        assert_eq!(parsed.quotes.len(), 1);
        assert_eq!(parsed.reply, "旧回复");
    }
}
