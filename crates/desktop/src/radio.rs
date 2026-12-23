use crate::{
    soundscape::{SoundscapeEventSignals, SoundscapeHandle, SoundscapeSource},
    tts,
};
use anyhow::{Result, anyhow, ensure};
use glow_core::{CustomRadioStation, SoundscapeMix, valid_radio_stream_url};
use rodio::Source;
use std::{
    collections::VecDeque,
    fs,
    io::{self, BufReader, Cursor, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

const SAMPLE_RATE: u32 = 44_100;
const CHANNELS: u16 = 2;

pub const FFT_SIZE: usize = 1024;
pub const FFT_HOP: usize = 512;
pub const BAND_COUNT: usize = 24;
pub const BAND_MIN_HZ: f32 = 45.0;
pub const BAND_MAX_HZ: f32 = 10_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadioStationKind {
    OnlineStream,
    NightHost,
    BookEchoHost,
    AmbientSynth,
    LocalFolder,
}

impl RadioStationKind {
    #[allow(dead_code)]
    pub fn badge_label(self) -> &'static str {
        self.badge_label_for(false)
    }

    pub fn badge_label_for(self, en: bool) -> &'static str {
        match (self, en) {
            (Self::OnlineStream, false) => "在线电台流",
            (Self::NightHost, false) => "深夜主播夜话",
            (Self::BookEchoHost, false) => "书摘回声台",
            (Self::AmbientSynth, false) => "离线微光琴房",
            (Self::LocalFolder, false) => "本地私藏磁带",
            (Self::OnlineStream, true) => "Internet Stream",
            (Self::NightHost, true) => "Night Talk",
            (Self::BookEchoHost, true) => "Book Echoes",
            (Self::AmbientSynth, true) => "Ambient Synth",
            (Self::LocalFolder, true) => "Local Tape Folder",
        }
    }
}

#[derive(Clone, Debug)]
pub struct RadioStation {
    pub id: String,
    pub frequency_mhz: f32,
    pub name: String,
    pub subtitle: String,
    pub mood_line: String,
    pub kind: RadioStationKind,
    pub stream_urls: Vec<String>,
    pub suggested_lamp: &'static str,
    pub tags: Vec<String>,
    pub is_custom: bool,
}

impl RadioStation {
    pub fn display_name(&self, en: bool) -> String {
        if !en || self.is_custom {
            return self.name.clone();
        }
        match self.id.as_str() {
            "lofi-rain" => "Rainy Study Soundscape".into(),
            "midnight-jazz" => "Midnight Hearth Glow".into(),
            "glow-night-talk" => "Late-Night Story Hour".into(),
            "classical-nocturne" => "Moonlit Piano Room".into(),
            "book-echo-fm" => "Book Page Echoes".into(),
            "deep-space-sleep" => "Deep Space Slumber".into(),
            "offline-piano-rain" => "Rainy Window Piano".into(),
            "local-tape-fm" => "Local Tape Collection".into(),
            _ => self.name.clone(),
        }
    }

    pub fn display_subtitle(&self, en: bool) -> String {
        if !en {
            return self.subtitle.clone();
        }
        if self.is_custom {
            return if self.subtitle == "自定义在线电台流" || self.subtitle.trim().is_empty()
            {
                "Custom internet radio stream".into()
            } else {
                self.subtitle.clone()
            };
        }
        match self.id.as_str() {
            "lofi-rain" => "Procedural synth · eaves rain and soft piano".into(),
            "midnight-jazz" => "Procedural synth · hearth crackle and warm chords".into(),
            "glow-night-talk" => "Voice host · late-night reflections with piano".into(),
            "classical-nocturne" => {
                "Procedural synth · gentle pentatonic keys and night wind".into()
            }
            "book-echo-fm" => "Your highlights and journal lines read softly".into(),
            "deep-space-sleep" => "Procedural synth · floating ambient pads for sleep".into(),
            "offline-piano-rain" => "Offline healing synth · rain, hearth, and piano".into(),
            "local-tape-fm" => "Play tracks from your local folder · MP3 / WAV / OGG".into(),
            _ => self.subtitle.clone(),
        }
    }

    pub fn display_mood_line(&self, en: bool) -> String {
        if !en {
            return self.mood_line.clone();
        }
        if self.is_custom {
            return format!(
                "Listening to your saved station \"{}\". Let the night move slowly.",
                self.name
            );
        }
        match self.id.as_str() {
            "lofi-rain" => {
                "Soft rain taps outside the window. Take the night at your own pace.".into()
            }
            "midnight-jazz" => {
                "Under a warm bedside lamp, listen to the hearth crackle and unwind.".into()
            }
            "glow-night-talk" => {
                "Rest your eyes whenever you like; soft company stays right here.".into()
            }
            "classical-nocturne" => {
                "Moonlight settles over the keys, easing tired eyes after long reading.".into()
            }
            "book-echo-fm" => {
                "Sentences that once moved you return softly on tonight's quiet airwaves.".into()
            }
            "deep-space-sleep" => {
                "No hurried beat, just drifting ambient chords across a calm night sea.".into()
            }
            "offline-piano-rain" => {
                "Even offline, this small rainy piano room keeps a warm light waiting.".into()
            }
            "local-tape-fm" => {
                "Turn your saved recordings and melodies into a personal late-night tape.".into()
            }
            _ => self.mood_line.clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct NightSegment {
    pub title: String,
    pub script: String,
    pub source_hint: String,
}

#[derive(Clone, Debug)]
pub struct OnlineStationHit {
    pub id: String,
    pub name: String,
    pub country: String,
    pub tags: Vec<String>,
    pub stream_url: String,
    pub bitrate: u32,
    pub suggested_mhz: f32,
}

#[derive(Clone, Debug, Default)]
pub struct RadioStatus {
    pub playing: bool,
    pub paused: bool,
    pub tuning: bool,
    pub connecting: bool,
    pub fallback_offline: bool,
    pub station_id: String,
    pub station_name: String,
    pub frequency_mhz: f32,
    pub kind_label: String,
    pub now_playing_title: String,
    pub current_line: String,
    pub source_hint: String,
    pub stream_meta: Option<String>,
    pub host_speaking: bool,
    pub local_track_count: usize,
    pub local_track_index: usize,
    pub error: Option<String>,
}

/// Curated, 100% compliant & ad-free healing FM stations spanning 88.6 – 107.6 MHz.
/// Built-in stations rely exclusively on original procedural synthesis, local voice narration,
/// and user-owned local audio folders. Users may optionally add their own licensed stream URLs.
pub fn builtin_stations() -> Vec<RadioStation> {
    vec![
        RadioStation {
            id: "lofi-rain".into(),
            frequency_mhz: 88.6,
            name: "雨夜书房声景".into(),
            subtitle: "100% 原创合成 · 檐下细雨与轻缓琴韵".into(),
            mood_line: "窗外落着细雨，慢一点也没关系，今晚的节拍只陪你放空。".into(),
            kind: RadioStationKind::AmbientSynth,
            stream_urls: vec![],
            suggested_lamp: "amber",
            tags: vec!["lofi".into(), "chill".into(), "rain".into()],
            is_custom: false,
        },
        RadioStation {
            id: "midnight-jazz".into(),
            frequency_mhz: 91.2,
            name: "午夜壁炉微光".into(),
            subtitle: "100% 原创合成 · 炉火轻响与暖色和弦".into(),
            mood_line: "昏黄台灯下，听壁炉里柴火轻轻作响，慢慢把紧绷放下。".into(),
            kind: RadioStationKind::AmbientSynth,
            stream_urls: vec![],
            suggested_lamp: "ember",
            tags: vec!["jazz".into(), "hearth".into(), "night".into()],
            is_custom: false,
        },
        RadioStation {
            id: "glow-night-talk".into(),
            frequency_mhz: 94.2,
            name: "微光深夜夜话".into(),
            subtitle: "合规语音主播 · 雨夜电钢伴读夜话".into(),
            mood_line: "看书累了就闭上眼吧，今晚我在这里，陪你听听风声和几句轻柔的话。".into(),
            kind: RadioStationKind::NightHost,
            stream_urls: vec![],
            suggested_lamp: "amber",
            tags: vec!["夜话".into(), "治愈".into(), "陪伴".into()],
            is_custom: false,
        },
        RadioStation {
            id: "classical-nocturne".into(),
            frequency_mhz: 96.8,
            name: "月光静谧琴房".into(),
            subtitle: "100% 原创合成 · 轻柔五声电钢与晚风".into(),
            mood_line: "月光落在黑白琴键上，让轻柔的余韵替你安抚疲惫的双眼。".into(),
            kind: RadioStationKind::AmbientSynth,
            stream_urls: vec![],
            suggested_lamp: "rose",
            tags: vec!["classical".into(), "piano".into(), "nocturne".into()],
            is_custom: false,
        },
        RadioStation {
            id: "book-echo-fm".into(),
            frequency_mhz: 99.9,
            name: "书页回声私人台".into(),
            subtitle: "你的划线摘录与日记微光 · 深夜轻念".into(),
            mood_line: "那些曾经打动过你的句子，今夜化成电波，轻轻回到耳边。".into(),
            kind: RadioStationKind::BookEchoHost,
            stream_urls: vec![],
            suggested_lamp: "rose",
            tags: vec!["书摘".into(), "划线".into(), "夜读".into()],
            is_custom: false,
        },
        RadioStation {
            id: "deep-space-sleep".into(),
            frequency_mhz: 101.4,
            name: "深空星眠声景".into(),
            subtitle: "100% 原创合成 · 漂浮星尘与助眠和弦".into(),
            mood_line: "没有急促的鼓点，只有缓慢浮动的星尘和弦，像漂在安静的夜海里。".into(),
            kind: RadioStationKind::AmbientSynth,
            stream_urls: vec![],
            suggested_lamp: "starry",
            tags: vec!["ambient".into(), "sleep".into(), "space".into()],
            is_custom: false,
        },
        RadioStation {
            id: "offline-piano-rain".into(),
            frequency_mhz: 104.6,
            name: "灯夜雨窗琴房".into(),
            subtitle: "100% 离线治愈合成台 · 细雨 · 炉火 · 轻琴".into(),
            mood_line: "即使没有网络也不必担心，这间雨夜小琴房永远为你留着一盏暖灯。".into(),
            kind: RadioStationKind::AmbientSynth,
            stream_urls: vec![],
            suggested_lamp: "ember",
            tags: vec!["离线".into(), "钢琴".into(), "雨声".into()],
            is_custom: false,
        },
        RadioStation {
            id: "local-tape-fm".into(),
            frequency_mhz: 107.6,
            name: "本地私藏磁带".into(),
            subtitle: "本机音频目录漫游 · MP3 / WAV / OGG".into(),
            mood_line: "把你珍藏在电脑里的旧歌与播客，变成只属于今晚的私人磁带电台。".into(),
            kind: RadioStationKind::LocalFolder,
            stream_urls: vec![],
            suggested_lamp: "amber",
            tags: vec!["本地".into(), "磁带".into(), "私藏".into()],
            is_custom: false,
        },
    ]
}

pub fn all_stations(custom: &[CustomRadioStation]) -> Vec<RadioStation> {
    let mut list = builtin_stations();
    for st in custom {
        if st.kind == "online" && valid_radio_stream_url(&st.stream_url) {
            list.push(RadioStation {
                id: st.id.clone(),
                frequency_mhz: st.frequency_mhz.clamp(88.0, 108.0),
                name: st.name.clone(),
                subtitle: if st.subtitle.trim().is_empty() {
                    "自定义在线电台流".into()
                } else {
                    st.subtitle.clone()
                },
                mood_line: format!(
                    "正在收听你收藏的深夜频段「{}」，愿此刻被温柔接住。",
                    st.name
                ),
                kind: RadioStationKind::OnlineStream,
                stream_urls: vec![st.stream_url.clone()],
                suggested_lamp: "amber",
                tags: st.tags.clone(),
                is_custom: true,
            });
        }
    }
    list.sort_by(|a, b| {
        a.frequency_mhz
            .total_cmp(&b.frequency_mhz)
            .then_with(|| a.id.cmp(&b.id))
    });
    list
}

pub fn station_by_id(stations: &[RadioStation], id: &str) -> RadioStation {
    stations
        .iter()
        .find(|s| s.id == id)
        .or_else(|| stations.iter().find(|s| s.id == "glow-night-talk"))
        .or_else(|| stations.first())
        .cloned()
        .unwrap_or_else(|| builtin_stations().remove(2))
}

pub fn nearest_station_for_mhz(stations: &[RadioStation], mhz: f32) -> Option<RadioStation> {
    let target = mhz.clamp(88.0, 108.0);
    stations
        .iter()
        .min_by(|a, b| {
            (a.frequency_mhz - target)
                .abs()
                .total_cmp(&(b.frequency_mhz - target).abs())
        })
        .cloned()
}

pub fn stable_fnv1a(s: &str) -> u64 {
    let mut hash: u64 = 14695981039346656037;
    for b in s.bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(1099511628211);
    }
    hash
}

pub fn station_default_scene(station_id: &str) -> &'static str {
    match station_id {
        "lofi-rain" | "offline-piano-rain" => "rain_glass",
        "glow-night-talk" => "rain_glass",
        "deep-space-sleep" => "planet",
        "local-tape-fm" => "vinyl_orbit",
        "midnight-jazz" => "hearth_ember",
        "classical-nocturne" | "book-echo-fm" => "moonlit_caustics",
        other => {
            // Keep this list and its order in sync with SCENE_POOL in web/src/radio/fallback2d.ts
            const SCENES: &[&str] = &[
                "rain_glass",
                "dust_particles",
                "star_river",
                "eclipse_halo",
                "vinyl_orbit",
                "tunnel_drum",
                "planet",
                "hearth_ember",
                "moonlit_caustics",
            ];
            SCENES[(stable_fnv1a(other) as usize) % SCENES.len()]
        }
    }
}

/// Curated atmospheric cover & backdrop artwork per FM station.
/// Custom stations deterministically map onto one of the 8 bundled scenic illustrations.
pub fn station_scene_asset(station_id: &str) -> &'static str {
    match station_id {
        "lofi-rain" => "scene-night.png",
        "midnight-jazz" => "scene-lantern.png",
        "glow-night-talk" => "scene-spirited.png",
        "classical-nocturne" => "scene-howl.png",
        "book-echo-fm" => "scene-kiki.png",
        // 视觉评审 A8：scene-prism 的紫蓝渐变 + 彩虹光束是全套里唯一命中「AI-slop 判据」的
        // 资产，深空星眠改用夜景。
        "deep-space-sleep" => "scene-night.png",
        "offline-piano-rain" => "scene-totoro.png",
        "local-tape-fm" => "scene.png",
        other => {
            const POOL: &[&str] = &[
                "scene-lantern.png",
                "scene-spirited.png",
                "scene-night.png",
                "scene-howl.png",
                "scene-totoro.png",
                "scene-kiki.png",
                "scene-prism.png",
                "scene.png",
            ];
            POOL[(stable_fnv1a(other) as usize) % POOL.len()]
        }
    }
}

/// Computes the exact initial `(now_playing_title, current_line, source_hint)` for a station
/// synchronously so UI and audio worker agree from frame 0 without post-tune text jumps.
pub fn initial_copy_for_station(
    station: &RadioStation,
    book_echoes: &[NightSegment],
) -> (String, String, String) {
    initial_copy_for_station_for(station, book_echoes, false)
}

pub fn initial_copy_for_station_for(
    station: &RadioStation,
    book_echoes: &[NightSegment],
    en: bool,
) -> (String, String, String) {
    match station.kind {
        RadioStationKind::NightHost => {
            if let Some(first) = curated_night_talk_segments_for(en).into_iter().next() {
                return (first.title, first.script, first.source_hint);
            }
        }
        RadioStationKind::BookEchoHost => {
            if let Some(first) = book_echoes
                .first()
                .cloned()
                .or_else(|| default_book_echo_segments_for(en).into_iter().next())
            {
                return (first.title, first.script, first.source_hint);
            }
        }
        _ => {}
    }
    (
        station.display_name(en),
        station.display_mood_line(en),
        station.display_subtitle(en),
    )
}

pub fn curated_night_talk_segments() -> Vec<NightSegment> {
    curated_night_talk_segments_for(false)
}

pub fn curated_night_talk_segments_for(en: bool) -> Vec<NightSegment> {
    const ITEMS_EN: &[(&str, &str, &str)] = &[
        (
            "For Tired Eyes After Reading",
            "Welcome to Glow Late-Night Radio. If you just closed a chapter and your eyes feel tired, let your gaze rest on this gently breathing bedside lamp. Tonight requires finishing nothing else; just stay awhile in calm company.",
            "Glow Night Talk · Letter 01",
        ),
        (
            "Allowing Yourself to Slow Down",
            "Daytime schedules rush everything forward, sometimes even turning reading into a chore. On the late-night dial, time softens. Listen to the rain outside and let your breath slow down.",
            "Glow Night Talk · Letter 02",
        ),
        (
            "A Quiet Lamp at the Window",
            "When the city settles into dark, a few warm amber windows always remain lit. Let this quiet bedside light carry a little comfort at the end of your day.",
            "Glow Night Talk · Letter 03",
        ),
    ];
    if en {
        return ITEMS_EN
            .iter()
            .map(|(title, script, hint)| NightSegment {
                title: (*title).into(),
                script: (*script).into(),
                source_hint: (*hint).into(),
            })
            .collect();
    }
    const ITEMS: &[(&str, &str, &str)] = &[
        (
            "致看书眼睛酸涩的你",
            "欢迎来到微光深夜电台。如果你刚刚合上书页，觉得眼睛有些发酸，现在可以把视线从文字上移开，只看着屏幕里这盏慢慢呼吸的暖灯。今晚不需要再读完哪一章，也不需要记住任何道理，只要安安静静待一会儿就好。",
            "微光深夜夜话 · 第 01 封来信",
        ),
        (
            "关于允许自己慢下来",
            "白天总是被各种提醒和进度催着往前走，连看书有时都会不小心变成一场任务。可在深夜的电波里，时间是软的。允许自己什么也不做，听着窗外若有若无的雨声，让呼吸比刚才慢半拍，这就已经足够温柔了。",
            "微光深夜夜话 · 第 02 封来信",
        ),
        (
            "深夜窗台的一盏微光",
            "有人说，夜晚最动人的地方，并不是万籁俱寂，而是整座城市暗下去之后，依然有几扇窗户亮着橘黄色的光。现在你桌前的这束微光，也是夜色里很安心的一点点暖意。今天辛苦了。",
            "微光深夜夜话 · 第 03 封来信",
        ),
        (
            "把今天没说完的话交给风",
            "也许今天发生了一些让人有点累的小事，或者只是心里空落落的，说不上为什么。不用急着把情绪整理得井井有条，就像翻书时夹进去的一枚银杏叶，先轻轻放着，明天的阳光会替你重新照亮它。",
            "微光深夜夜话 · 第 04 封来信",
        ),
        (
            "月下独酌的轻柔陪伴",
            "李白曾写过：举杯邀明月，对影成三人。孤独并不总是冷清的，有时它只是留给自己的安静角落。在这个角落里，有一首轻柔的钢琴曲，有一盏会呼吸的台灯，还有正在收听这段电波的你。",
            "古典微光 · 李白《月下独酌》",
        ),
        (
            "给肩膀松一口气",
            "趁着下一段旋律响起之前，试着把微微耸起的肩膀往下放一厘米，松开咬紧的牙关，长长地呼出一口气。你看，身体其实一直都在等你对它说一句：好了，可以休息了。",
            "微光深夜夜话 · 第 06 封来信",
        ),
        (
            "山气日夕佳，飞鸟相与还",
            "陶渊明在傍晚看着南山的雾气和归巢的飞鸟，写下：山气日夕佳，飞鸟相与还。万物到了夜晚都要归巢，思绪也一样。把白天四散奔跑的念头轻轻唤回来吧，今晚安心靠岸。",
            "古典微光 · 陶渊明《饮酒》",
        ),
        (
            "睡前不必复盘今天",
            "如果此刻脑海里又开始重播白天的某个瞬间，忍不住想自己哪里做得不够好，不妨把那段画面轻轻关成静音。深夜不是用来审判自己的法庭，它是用来盖好被子、休养生息的避风港。",
            "微光深夜夜话 · 第 08 封来信",
        ),
        (
            "电波里的微弱沙沙声",
            "老式收音机在两个频段之间，总有一小段温柔的沙沙声。生活里也有很多这样的过渡时刻，暂时还不确定下一站去哪里，但只要还在慢慢调频，总会在不经意间听见清晰而温暖的声音。",
            "微光深夜夜话 · 第 09 封来信",
        ),
        (
            "一首没有终点的夜曲",
            "接下来的一小段时间，我先安静一会儿，把麦克风交给细雨和轻柔的电钢。你可以闭上眼睛，跟着光晕吸气四秒、屏息七秒、呼气八秒。晚安，祝你今晚做个柔软的好梦。",
            "微光深夜夜话 · 晚安寄语",
        ),
    ];
    ITEMS
        .iter()
        .map(|(title, script, hint)| NightSegment {
            title: (*title).into(),
            script: (*script).into(),
            source_hint: (*hint).into(),
        })
        .collect()
}

pub fn default_book_echo_segments() -> Vec<NightSegment> {
    default_book_echo_segments_for(false)
}

pub fn default_book_echo_segments_for(en: bool) -> Vec<NightSegment> {
    if en {
        return vec![
            NightSegment {
                title: "Slowly, Among Trees".into(),
                script: "Wind passing through tall branches never hurries, and neither does quiet reading. Pause on any page you like; the words will wait like an old friend.".into(),
                source_hint: "Built-in Sample · Quiet Woods".into(),
            },
            NightSegment {
                title: "A Calm Corner of the Mind".into(),
                script: "Even at the edge of a noisy town, a still mind carries its own forest shade. May this quiet hour keep a serene clearing inside your evening.".into(),
                source_hint: "Classic Echo · Quiet Evening".into(),
            },
        ];
    }
    vec![
        NightSegment {
            title: "在林间，慢慢来".into(),
            script: "书页回声私人台为你轻念：风穿过树梢的时候从不赶路，看书也是。当你觉得累了，停在这一页就好，文字会像旧朋友一样在原地等你回来。".into(),
            source_hint: "内置示例书 · 《在林间，慢慢来》".into(),
        },
        NightSegment {
            title: "心远地自偏".into(),
            script: "结庐在人境，而无车马喧。问君何能尔？心远地自偏。在喧闹的一天结束之后，愿你心里始终留着一小片安静的林荫。".into(),
            source_hint: "微光书摘 · 陶渊明《饮酒》".into(),
        },
        NightSegment {
            title: "山重水复疑无路".into(),
            script: "山重水复疑无路，柳暗花明又一村。暂时看不清前路的时候，先歇一歇脚，转过下一个弯，也许灯火就在不远处亮着。".into(),
            source_hint: "微光书摘 · 陆游《游山西村》".into(),
        },
    ]
}

/// Filter built-in 100% compliant stations and user-added custom stations locally by keyword or tag.
/// Does not scrape or redistribute unauthorized third-party public radio directories.
pub fn search_curated_stations(
    query: &str,
    tag: Option<&str>,
    custom: &[CustomRadioStation],
) -> Result<Vec<OnlineStationHit>> {
    let q = query.trim().to_lowercase();
    let t = tag
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);
    ensure!(
        !q.is_empty() || t.is_some(),
        "请输入频段关键词或选择一个治愈标签"
    );

    let hits = all_stations(custom)
        .into_iter()
        .filter(|st| {
            let haystack = format!(
                "{} {} {} {} {} {} {}",
                st.name.to_lowercase(),
                st.display_name(true).to_lowercase(),
                st.subtitle.to_lowercase(),
                st.display_subtitle(true).to_lowercase(),
                st.mood_line.to_lowercase(),
                st.display_mood_line(true).to_lowercase(),
                st.tags.join(" ").to_lowercase()
            );
            let q_ok = q.is_empty() || haystack.contains(&q);
            let t_ok = t.as_deref().is_none_or(|tv| haystack.contains(tv));
            q_ok && t_ok
        })
        .map(|st| OnlineStationHit {
            id: st.id.clone(),
            name: st.name.clone(),
            country: st.kind.badge_label().to_owned(),
            tags: st.tags.clone(),
            stream_url: st.stream_urls.first().cloned().unwrap_or_default(),
            bitrate: if st.is_custom { 128 } else { 0 },
            suggested_mhz: st.frequency_mhz,
        })
        .collect();
    Ok(hits)
}

pub fn deterministic_mhz(seed: &str) -> f32 {
    let mut hash: u32 = 2166136261;
    for b in seed.bytes() {
        hash ^= b as u32;
        hash = hash.wrapping_mul(16777619);
    }
    // Spread across 88.4 ..= 107.2 in 0.2 MHz steps
    let step = (hash % 95) as f32;
    ((88.4 + step * 0.2) * 10.0).round() / 10.0
}

pub fn scan_local_audio_files(folder: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    collect_audio_files_depth(folder, 0, &mut out);
    out.sort();
    out
}

fn collect_audio_files_depth(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 2 || out.len() >= 400 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= 400 {
            break;
        }
        let path = entry.path();
        if path.is_dir() {
            collect_audio_files_depth(&path, depth + 1, out);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let lower = ext.to_ascii_lowercase();
            if matches!(lower.as_str(), "mp3" | "wav" | "ogg") {
                out.push(path);
            }
        }
    }
}

/// Sliding-window `Read + Seek + Send + Sync` adapter over an infinite HTTP audio stream.
/// Pre-buffers the first probe window so `rodio::Decoder` (symphonia MP3 / lewton Vorbis) can
/// inspect headers and seek freely inside the live window while streaming unbounded audio.
pub struct SeekableStreamReader {
    inner: Mutex<Box<dyn Read + Send>>,
    buf: VecDeque<u8>,
    window_start: u64,
    pos: u64,
    eof: bool,
    stop_flag: Arc<AtomicBool>,
    max_window: usize,
}

impl SeekableStreamReader {
    pub fn new(inner: Box<dyn Read + Send>, stop_flag: Arc<AtomicBool>, max_window: usize) -> Self {
        Self {
            inner: Mutex::new(inner),
            buf: VecDeque::with_capacity(max_window.min(262_144)),
            window_start: 0,
            pos: 0,
            eof: false,
            stop_flag,
            max_window: max_window.max(32_768),
        }
    }

    /// Pre-buffer an initial slice for format header detection before returning `pos` to 0.
    pub fn prebuffer(&mut self, target_bytes: usize) -> io::Result<usize> {
        let cap = target_bytes.min(self.max_window);
        let mut tmp = [0u8; 4096];
        while self.buf.len() < cap && !self.eof {
            if self.stop_flag.load(Ordering::Relaxed) {
                break;
            }
            let want = (cap - self.buf.len()).min(tmp.len());
            let n = {
                let mut guard = self
                    .inner
                    .lock()
                    .map_err(|_| io::Error::other("stream lock poisoned"))?;
                guard.read(&mut tmp[..want])?
            };
            if n == 0 {
                self.eof = true;
                break;
            }
            self.buf.extend(&tmp[..n]);
        }
        self.pos = 0;
        Ok(self.buf.len())
    }

    pub fn peek_magic(&self) -> [u8; 4] {
        let mut out = [0u8; 4];
        for (i, slot) in out.iter_mut().enumerate() {
            if let Some(&b) = self.buf.get(i) {
                *slot = b;
            }
        }
        out
    }

    fn pull_more(&mut self, min_want: usize) -> io::Result<usize> {
        if self.eof || self.stop_flag.load(Ordering::Relaxed) {
            return Ok(0);
        }
        let mut tmp = [0u8; 8192];
        let want = min_want.clamp(1024, tmp.len());
        let n = {
            let mut guard = self
                .inner
                .lock()
                .map_err(|_| io::Error::other("stream lock poisoned"))?;
            guard.read(&mut tmp[..want])?
        };
        if n == 0 {
            self.eof = true;
            return Ok(0);
        }
        self.buf.extend(&tmp[..n]);
        if self.buf.len() > self.max_window {
            let excess = self.buf.len() - self.max_window;
            // Never trim past the current reader position if possible
            let safe_excess = excess.min(self.pos.saturating_sub(self.window_start) as usize);
            if safe_excess > 0 {
                self.buf.drain(..safe_excess);
                self.window_start += safe_excess as u64;
            }
        }
        Ok(n)
    }
}

impl Read for SeekableStreamReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() || self.stop_flag.load(Ordering::Relaxed) {
            return Ok(0);
        }
        let available_end = self.window_start + self.buf.len() as u64;
        if self.pos >= available_end {
            let pulled = self.pull_more(out.len())?;
            if pulled == 0 {
                return Ok(0);
            }
        }
        if self.pos < self.window_start {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "live stream cursor fell behind sliding window",
            ));
        }
        let offset = (self.pos - self.window_start) as usize;
        let avail = self.buf.len().saturating_sub(offset);
        if avail == 0 {
            return Ok(0);
        }
        let take = avail.min(out.len());
        let (first, second) = self.buf.as_slices();
        if offset < first.len() {
            let n1 = (first.len() - offset).min(take);
            out[..n1].copy_from_slice(&first[offset..offset + n1]);
            if take > n1 {
                let n2 = take - n1;
                out[n1..take].copy_from_slice(&second[..n2]);
            }
        } else {
            let s_off = offset - first.len();
            out[..take].copy_from_slice(&second[s_off..s_off + take]);
        }
        self.pos += take as u64;
        Ok(take)
    }
}

impl Seek for SeekableStreamReader {
    fn seek(&mut self, style: SeekFrom) -> io::Result<u64> {
        let target: i128 = match style {
            SeekFrom::Start(p) => p as i128,
            SeekFrom::Current(d) => self.pos as i128 + d as i128,
            SeekFrom::End(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "live radio stream has unknown end",
                ));
            }
        };
        if target < 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "negative seek position",
            ));
        }
        let target_u64 = target as u64;
        if target_u64 < self.window_start {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "cannot seek before sliding window",
            ));
        }
        let mut guard_budget = 256 * 1024usize;
        while target_u64 > self.window_start + self.buf.len() as u64
            && !self.eof
            && guard_budget > 0
            && !self.stop_flag.load(Ordering::Relaxed)
        {
            let pulled = self.pull_more(4096)?;
            if pulled == 0 {
                break;
            }
            guard_budget = guard_budget.saturating_sub(pulled);
        }
        let max_pos = self.window_start + self.buf.len() as u64;
        self.pos = target_u64.min(max_pos);
        Ok(self.pos)
    }
}

/// Gentle ~360ms vintage FM tuning static transition (warm band-passed pink noise + soft sweep).
pub struct TuningStaticSource {
    frame: u64,
    total_frames: u64,
    emit_right: bool,
    pending_right: f32,
    rng: u64,
    lp_l: f32,
    lp_r: f32,
    hp_prev_l: f32,
    hp_prev_r: f32,
}

impl TuningStaticSource {
    pub fn new(duration_ms: u32) -> Self {
        let total = ((SAMPLE_RATE as u64) * duration_ms.clamp(120, 900) as u64) / 1000;
        Self {
            frame: 0,
            total_frames: total,
            emit_right: false,
            pending_right: 0.0,
            rng: 0x9E37_79B9_7F4A_7C15,
            lp_l: 0.0,
            lp_r: 0.0,
            hp_prev_l: 0.0,
            hp_prev_r: 0.0,
        }
    }

    fn next_signed(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        let u = (x >> 40) as f32 / ((1u32 << 24) as f32);
        u * 2.0 - 1.0
    }
}

impl Iterator for TuningStaticSource {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.emit_right {
            self.emit_right = false;
            return Some(self.pending_right);
        }
        if self.frame >= self.total_frames {
            return None;
        }
        let p = self.frame as f32 / self.total_frames.max(1) as f32;
        let t = self.frame as f32 / SAMPLE_RATE as f32;
        self.frame += 1;

        // Smooth raised-cosine bell envelope (soft attack, gentle decay)
        let attack = (p / 0.16).clamp(0.0, 1.0);
        let release = ((1.0 - p) / 0.42).clamp(0.0, 1.0);
        let env = (0.5 - 0.5 * (attack * std::f32::consts::PI).cos())
            * (0.5 - 0.5 * (release * std::f32::consts::PI).cos());

        let wl = self.next_signed();
        let wr = self.next_signed();
        // Warm radio band-pass: low-pass at ~2.2kHz + gentle high-pass to remove sub-rumble
        self.lp_l += (wl - self.lp_l) * 0.22;
        self.lp_r += (wr - self.lp_r) * 0.22;
        let bp_l = self.lp_l - self.hp_prev_l * 0.72;
        let bp_r = self.lp_r - self.hp_prev_r * 0.72;
        self.hp_prev_l = self.lp_l;
        self.hp_prev_r = self.lp_r;

        // Ultra-subtle vintage analog tuning carrier hum sweep
        let sweep_hz = 640.0 + 260.0 * (p * std::f32::consts::PI).sin();
        let carrier = (t * std::f32::consts::TAU * sweep_hz).sin() * 0.018;

        let l = ((bp_l * 0.24 + carrier) * env).clamp(-0.32, 0.32);
        let r = ((bp_r * 0.24 + carrier * 0.92) * env).clamp(-0.32, 0.32);
        self.pending_right = r;
        self.emit_right = true;
        Some(l)
    }
}

impl Source for TuningStaticSource {
    fn current_frame_len(&self) -> Option<usize> {
        Some(1024)
    }

    fn channels(&self) -> u16 {
        CHANNELS
    }

    fn sample_rate(&self) -> u32 {
        SAMPLE_RATE
    }

    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f64(
            self.total_frames as f64 / SAMPLE_RATE as f64,
        ))
    }
}

#[inline]
fn unit_finite(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Lock-free 32-slot atomic audio telemetry buffer (indices 0..32 matching
/// `RADIO_TELEMETRY_INDEX` before host-appended `breath_factor`, `dim_factor`, `playing_bit`).
#[derive(Debug)]
pub struct AtomicTelemetry {
    slots: [AtomicU32; 32],
    seq: AtomicU64,
}

impl Default for AtomicTelemetry {
    fn default() -> Self {
        Self::new()
    }
}

impl AtomicTelemetry {
    pub fn new() -> Self {
        Self {
            slots: std::array::from_fn(|_| AtomicU32::new(0.0_f32.to_bits())),
            seq: AtomicU64::new(0),
        }
    }

    pub fn snapshot(&self) -> ([f32; 32], u64) {
        let seq = self.seq.load(Ordering::Acquire);
        let mut out = [0.0_f32; 32];
        for (dst, src) in out.iter_mut().zip(self.slots.iter()) {
            let v = f32::from_bits(src.load(Ordering::Relaxed));
            *dst = if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
        (out, seq)
    }

    pub fn publish_zero(&self) {
        let zero = 0.0_f32.to_bits();
        for slot in &self.slots {
            slot.store(zero, Ordering::Relaxed);
        }
        self.seq.fetch_add(1, Ordering::Release);
    }

    #[inline]
    pub fn set_voice(&self, level: f32) {
        let v = if level.is_finite() {
            level.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.slots[5].store(v.to_bits(), Ordering::Relaxed);
        self.seq.fetch_add(1, Ordering::Release);
    }

    #[inline]
    pub fn clear_voice(&self) {
        self.slots[5].store(0.0_f32.to_bits(), Ordering::Relaxed);
        self.seq.fetch_add(1, Ordering::Release);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn publish_analysis(
        &self,
        rms: f32,
        bass: f32,
        mid: f32,
        treble: f32,
        onset: f32,
        piano_pulse: f32,
        crackle_pulse: f32,
        bands: &[f32; BAND_COUNT],
    ) {
        self.slots[0].store(unit_finite(rms).to_bits(), Ordering::Relaxed);
        self.slots[1].store(unit_finite(bass).to_bits(), Ordering::Relaxed);
        self.slots[2].store(unit_finite(mid).to_bits(), Ordering::Relaxed);
        self.slots[3].store(unit_finite(treble).to_bits(), Ordering::Relaxed);
        self.slots[4].store(unit_finite(onset).to_bits(), Ordering::Relaxed);
        // slot 5 is owned by VoiceMeterSource
        self.slots[6].store(unit_finite(piano_pulse).to_bits(), Ordering::Relaxed);
        self.slots[7].store(unit_finite(crackle_pulse).to_bits(), Ordering::Relaxed);
        for (i, &b) in bands.iter().enumerate() {
            self.slots[8 + i].store(unit_finite(b).to_bits(), Ordering::Relaxed);
        }
        self.seq.fetch_add(1, Ordering::Release);
    }
}

struct FftFrame {
    bass: f32,
    mid: f32,
    treble: f32,
    onset: f32,
    bands: [f32; BAND_COUNT],
}

/// Zero-allocation 1024-pt Radix-2 Cooley-Tukey FFT & 24-band log-spaced analyzer.
struct RadioFftAnalyzer {
    window: [f32; FFT_SIZE],
    bit_rev: [u16; FFT_SIZE],
    twiddle_re: [f32; FFT_SIZE / 2],
    twiddle_im: [f32; FFT_SIZE / 2],
    band_bounds: [(f32, f32); BAND_COUNT],
    ring: [f32; FFT_SIZE],
    ring_pos: usize,
    hop_count: usize,
    re: [f32; FFT_SIZE],
    im: [f32; FFT_SIZE],
    mag: [f32; FFT_SIZE / 2],
    band_peak: [f32; BAND_COUNT],
    band_env: [f32; BAND_COUNT],
    prev_norm: [f32; BAND_COUNT],
    flux_mean: f32,
    onset_env: f32,
}

impl RadioFftAnalyzer {
    fn new(sample_rate: u32) -> Self {
        let mut window = [0.0_f32; FFT_SIZE];
        for (i, w) in window.iter_mut().enumerate() {
            *w = 0.5 * (1.0 - (std::f32::consts::TAU * i as f32 / FFT_SIZE as f32).cos());
        }

        let mut bit_rev = [0_u16; FFT_SIZE];
        let bits = FFT_SIZE.trailing_zeros();
        for (i, slot) in bit_rev.iter_mut().enumerate() {
            *slot = (i.reverse_bits() >> (usize::BITS - bits)) as u16;
        }

        let mut twiddle_re = [0.0_f32; FFT_SIZE / 2];
        let mut twiddle_im = [0.0_f32; FFT_SIZE / 2];
        for i in 0..(FFT_SIZE / 2) {
            let angle = std::f32::consts::TAU * i as f32 / FFT_SIZE as f32;
            twiddle_re[i] = angle.cos();
            twiddle_im[i] = -angle.sin();
        }

        let sr = sample_rate.max(8_000) as f32;
        let bin_hz = sr / FFT_SIZE as f32;
        let ratio = BAND_MAX_HZ / BAND_MIN_HZ;
        let max_bin = (FFT_SIZE / 2 - 1) as f32;
        let mut band_bounds = [(1.0_f32, 1.0_f32); BAND_COUNT];
        for (i, slot) in band_bounds.iter_mut().enumerate() {
            let f_lo = BAND_MIN_HZ * ratio.powf(i as f32 / BAND_COUNT as f32);
            let f_hi = BAND_MIN_HZ * ratio.powf((i as f32 + 1.0) / BAND_COUNT as f32);
            let b_lo = (f_lo / bin_hz).clamp(1.0, max_bin);
            let b_hi = (f_hi / bin_hz).clamp(b_lo, max_bin);
            *slot = (b_lo, b_hi);
        }

        Self {
            window,
            bit_rev,
            twiddle_re,
            twiddle_im,
            band_bounds,
            ring: [0.0; FFT_SIZE],
            ring_pos: 0,
            hop_count: 0,
            re: [0.0; FFT_SIZE],
            im: [0.0; FFT_SIZE],
            mag: [0.0; FFT_SIZE / 2],
            band_peak: [0.04; BAND_COUNT],
            band_env: [0.0; BAND_COUNT],
            prev_norm: [0.0; BAND_COUNT],
            flux_mean: 0.0,
            onset_env: 0.0,
        }
    }

    fn reset(&mut self) {
        self.ring.fill(0.0);
        self.ring_pos = 0;
        self.hop_count = 0;
        self.band_peak.fill(0.04);
        self.band_env.fill(0.0);
        self.prev_norm.fill(0.0);
        self.flux_mean = 0.0;
        self.onset_env = 0.0;
    }

    fn push_mono_sample(&mut self, sample: f32) -> Option<FftFrame> {
        self.ring[self.ring_pos] = if sample.is_finite() { sample } else { 0.0 };
        self.ring_pos = (self.ring_pos + 1) % FFT_SIZE;
        self.hop_count += 1;
        if self.hop_count < FFT_HOP {
            return None;
        }
        self.hop_count = 0;
        Some(self.analyze_window())
    }

    fn analyze_window(&mut self) -> FftFrame {
        for n in 0..FFT_SIZE {
            let src_idx = (self.ring_pos + n) % FFT_SIZE;
            let dst = self.bit_rev[n] as usize;
            self.re[dst] = self.ring[src_idx] * self.window[n];
            self.im[dst] = 0.0;
        }

        let mut len = 2;
        while len <= FFT_SIZE {
            let half = len / 2;
            let stride = FFT_SIZE / len;
            let mut start = 0;
            while start < FFT_SIZE {
                for k in 0..half {
                    let tw_idx = k * stride;
                    let wr = self.twiddle_re[tw_idx];
                    let wi = self.twiddle_im[tw_idx];
                    let i0 = start + k;
                    let i1 = i0 + half;
                    let tr = self.re[i1] * wr - self.im[i1] * wi;
                    let ti = self.re[i1] * wi + self.im[i1] * wr;
                    let ur = self.re[i0];
                    let ui = self.im[i0];
                    self.re[i0] = ur + tr;
                    self.im[i0] = ui + ti;
                    self.re[i1] = ur - tr;
                    self.im[i1] = ui - ti;
                }
                start += len;
            }
            len *= 2;
        }

        let scale = 4.0 / FFT_SIZE as f32;
        for k in 0..(FFT_SIZE / 2) {
            self.mag[k] = self.re[k].hypot(self.im[k]) * scale;
        }

        let mut norms = [0.0_f32; BAND_COUNT];
        for (i, &(b_lo, b_hi)) in self.band_bounds.iter().enumerate() {
            let raw_i = if (b_hi - b_lo) < 1.0 {
                let b_center = 0.5 * (b_lo + b_hi);
                let k0 = (b_center.floor() as usize).clamp(1, FFT_SIZE / 2 - 2);
                let k1 = k0 + 1;
                let frac = (b_center - k0 as f32).clamp(0.0, 1.0);
                self.mag[k0] * (1.0 - frac) + self.mag[k1] * frac
            } else {
                let k_start = (b_lo.floor() as usize).clamp(1, FFT_SIZE / 2 - 1);
                let k_end = (b_hi.ceil() as usize).clamp(k_start, FFT_SIZE / 2 - 1);
                let mut power = 0.0_f32;
                for k in k_start..=k_end {
                    let bin_left = (k as f32 - 0.5).max(b_lo);
                    let bin_right = (k as f32 + 0.5).min(b_hi);
                    let w = (bin_right - bin_left).max(0.0);
                    let m = self.mag[k];
                    power += m * m * w;
                }
                power.sqrt()
            };

            self.band_peak[i] = raw_i.max(self.band_peak[i] * 0.996).max(0.04);
            let norm_i = (raw_i / self.band_peak[i]).clamp(0.0, 1.0);
            norms[i] = norm_i;
            let coeff = if norm_i > self.band_env[i] {
                0.42
            } else {
                0.14
            };
            self.band_env[i] += (norm_i - self.band_env[i]) * coeff;
        }

        let bass = self.band_env[0..=5].iter().sum::<f32>() / 6.0;
        let mid = self.band_env[6..=16].iter().sum::<f32>() / 11.0;
        let treble = self.band_env[17..=23].iter().sum::<f32>() / 7.0;

        let mut flux = 0.0_f32;
        for (&norm, prev) in norms.iter().zip(self.prev_norm.iter_mut()).take(17) {
            flux += (norm - *prev).max(0.0);
            *prev = norm;
        }
        self.flux_mean = self.flux_mean * 0.92 + flux * 0.08;
        let threshold = (self.flux_mean * 1.45).max(0.06);
        let raw_onset = if flux > threshold {
            ((flux - threshold) / threshold.max(0.01)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let onset_coeff = if raw_onset > self.onset_env {
            0.65
        } else {
            0.18
        };
        self.onset_env += (raw_onset - self.onset_env) * onset_coeff;

        FftFrame {
            bass,
            mid,
            treble,
            onset: self.onset_env,
            bands: self.band_env,
        }
    }
}

/// Real-time audio wrapper that publishes smoothed RMS energy for the breathing lamp,
/// 24-band FFT telemetry for the visual stage, honors sleep-timer fade multipliers,
/// and performs click-free fade-out on stop.
pub struct MeteredRadioSource<S> {
    inner: S,
    audio_level: Arc<AtomicU32>,
    fade_multiplier: Arc<AtomicU32>,
    stop_flag: Arc<AtomicBool>,
    telemetry: Option<Arc<AtomicTelemetry>>,
    event_signals: Option<Arc<SoundscapeEventSignals>>,
    paused: Option<Arc<AtomicBool>>,
    smoothed_fade: f32,
    stop_fade: Option<u32>,
    accum_sq: f32,
    accum_count: u32,
    smoothed_rms: f32,
    channel_accum: f32,
    channel_pos: usize,
    piano_env: f32,
    crackle_env: f32,
    analyzer: RadioFftAnalyzer,
}

impl<S: Source<Item = f32>> MeteredRadioSource<S> {
    #[allow(dead_code)]
    pub fn new(
        inner: S,
        audio_level: Arc<AtomicU32>,
        fade_multiplier: Arc<AtomicU32>,
        stop_flag: Arc<AtomicBool>,
    ) -> Self {
        Self::with_telemetry(
            inner,
            audio_level,
            fade_multiplier,
            stop_flag,
            None,
            None,
            None,
        )
    }

    pub fn with_telemetry(
        inner: S,
        audio_level: Arc<AtomicU32>,
        fade_multiplier: Arc<AtomicU32>,
        stop_flag: Arc<AtomicBool>,
        telemetry: Option<Arc<AtomicTelemetry>>,
        event_signals: Option<Arc<SoundscapeEventSignals>>,
        paused: Option<Arc<AtomicBool>>,
    ) -> Self {
        let sample_rate = inner.sample_rate().max(8_000);
        Self {
            inner,
            audio_level,
            fade_multiplier,
            stop_flag,
            telemetry,
            event_signals,
            paused,
            smoothed_fade: 1.0,
            stop_fade: None,
            accum_sq: 0.0,
            accum_count: 0,
            smoothed_rms: 0.0,
            channel_accum: 0.0,
            channel_pos: 0,
            piano_env: 0.0,
            crackle_env: 0.0,
            analyzer: RadioFftAnalyzer::new(sample_rate),
        }
    }

    fn publish_zero_all(&mut self) {
        self.audio_level.store(0.0_f32.to_bits(), Ordering::Relaxed);
        self.accum_sq = 0.0;
        self.accum_count = 0;
        self.smoothed_rms = 0.0;
        self.piano_env = 0.0;
        self.crackle_env = 0.0;
        self.analyzer.reset();
        if let Some(ref tel) = self.telemetry {
            tel.publish_zero();
        }
    }
}

impl<S: Source<Item = f32>> Iterator for MeteredRadioSource<S> {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if self
            .paused
            .as_ref()
            .is_some_and(|p| p.load(Ordering::Relaxed))
        {
            return Some(0.0);
        }

        let stop_samples =
            (self.inner.sample_rate().max(8_000) * self.inner.channels().max(1) as u32) / 6; // ~166ms smooth stop fade
        if self.stop_fade.is_none() && self.stop_flag.load(Ordering::Relaxed) {
            self.stop_fade = Some(0);
        }
        let stop_gain = if let Some(ref mut step) = self.stop_fade {
            if *step >= stop_samples {
                self.publish_zero_all();
                return None;
            }
            let p = *step as f32 / stop_samples.max(1) as f32;
            *step += 1;
            0.5 + 0.5 * (p * std::f32::consts::PI).cos()
        } else {
            1.0
        };

        let Some(raw) = self.inner.next() else {
            self.publish_zero_all();
            return None;
        };
        let raw = if raw.is_finite() { raw } else { 0.0 };

        let raw_fade = f32::from_bits(self.fade_multiplier.load(Ordering::Relaxed));
        let target_fade = if raw_fade.is_finite() {
            raw_fade.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.smoothed_fade += (target_fade - self.smoothed_fade) * 0.002;
        if !self.smoothed_fade.is_finite() {
            self.smoothed_fade = 1.0;
        }
        let out = (raw * self.smoothed_fade * stop_gain).clamp(-0.98, 0.98);

        self.accum_sq += out * out;
        self.accum_count += 1;
        if self.accum_count >= 512 {
            let rms = (self.accum_sq / self.accum_count as f32).sqrt();
            // Gentle perceptual boost for lamp visual responsiveness
            let norm = unit_finite(rms * 3.1);
            if !self.smoothed_rms.is_finite() {
                self.smoothed_rms = 0.0;
            }
            self.smoothed_rms = unit_finite(self.smoothed_rms + (norm - self.smoothed_rms) * 0.24);
            if !self
                .paused
                .as_ref()
                .is_some_and(|p| p.load(Ordering::Relaxed))
            {
                self.audio_level
                    .store(self.smoothed_rms.to_bits(), Ordering::Relaxed);
            }
            self.accum_sq = 0.0;
            self.accum_count = 0;
        }

        let channels = self.inner.channels().max(1) as usize;
        self.channel_accum += out;
        self.channel_pos += 1;
        if self.channel_pos >= channels {
            let mono = self.channel_accum / channels as f32;
            self.channel_accum = 0.0;
            self.channel_pos = 0;
            if let Some(frame) = self.analyzer.push_mono_sample(mono) {
                if let Some(ref sig) = self.event_signals {
                    let p = sig.take_piano();
                    let c = sig.take_crackle();
                    self.piano_env = p.max(self.piano_env * 0.88);
                    self.crackle_env = c.max(self.crackle_env * 0.84);
                } else {
                    self.piano_env *= 0.88;
                    self.crackle_env *= 0.84;
                }
                if let Some(ref tel) = self.telemetry
                    && !self
                        .paused
                        .as_ref()
                        .is_some_and(|p| p.load(Ordering::Relaxed))
                {
                    tel.publish_analysis(
                        self.smoothed_rms,
                        frame.bass,
                        frame.mid,
                        frame.treble,
                        frame.onset,
                        self.piano_env,
                        self.crackle_env,
                        &frame.bands,
                    );
                }
            }
        }
        Some(out)
    }
}

impl<S: Source<Item = f32>> Source for MeteredRadioSource<S> {
    fn current_frame_len(&self) -> Option<usize> {
        self.inner.current_frame_len()
    }

    fn channels(&self) -> u16 {
        self.inner.channels()
    }

    fn sample_rate(&self) -> u32 {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
}

/// Real-time voice wrapper for TTS host monologues, publishing RMS into `AtomicTelemetry` slot 5.
pub struct VoiceMeterSource<S> {
    inner: S,
    telemetry: Arc<AtomicTelemetry>,
    paused: Arc<AtomicBool>,
    accum_sq: f32,
    accum_count: u32,
    smoothed_voice: f32,
}

impl<S: Source<Item = f32>> VoiceMeterSource<S> {
    pub fn new(inner: S, telemetry: Arc<AtomicTelemetry>, paused: Arc<AtomicBool>) -> Self {
        Self {
            inner,
            telemetry,
            paused,
            accum_sq: 0.0,
            accum_count: 0,
            smoothed_voice: 0.0,
        }
    }
}

impl<S: Source<Item = f32>> Iterator for VoiceMeterSource<S> {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.paused.load(Ordering::Relaxed) {
            return Some(0.0);
        }
        let Some(sample) = self.inner.next() else {
            self.accum_sq = 0.0;
            self.accum_count = 0;
            self.smoothed_voice = 0.0;
            self.telemetry.clear_voice();
            return None;
        };
        let sample = if sample.is_finite() { sample } else { 0.0 };
        self.accum_sq += sample * sample;
        self.accum_count += 1;
        if self.accum_count >= 512 {
            let rms = (self.accum_sq / self.accum_count as f32).sqrt();
            let norm = unit_finite(rms * 3.4);
            if !self.smoothed_voice.is_finite() {
                self.smoothed_voice = 0.0;
            }
            self.smoothed_voice =
                unit_finite(self.smoothed_voice + (norm - self.smoothed_voice) * 0.30);
            if !self.paused.load(Ordering::Relaxed) {
                self.telemetry.set_voice(self.smoothed_voice);
            }
            self.accum_sq = 0.0;
            self.accum_count = 0;
        }
        Some(sample)
    }
}

impl<S: Source<Item = f32>> Source for VoiceMeterSource<S> {
    fn current_frame_len(&self) -> Option<usize> {
        self.inner.current_frame_len()
    }

    fn channels(&self) -> u16 {
        self.inner.channels()
    }

    fn sample_rate(&self) -> u32 {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
}

#[allow(clippy::large_enum_variant)]
enum RadioCommand {
    Tune {
        cmd_gen: u64,
        station: Box<RadioStation>,
        volume: f32,
        host_voice: String,
        book_echoes: Vec<NightSegment>,
        local_folder: Option<PathBuf>,
        with_static: bool,
        tts_config: tts::TtsRuntimeConfig,
    },
    Pause,
    Resume,
    Stop,
    SetVolume(f32),
    SetMuted(bool),
    NextSegment,
}

/// Volume the sinks get: true silence while muted, the remembered level otherwise. Every sink
/// creation site and both setters go through this one rule, so a station change can never undo a
/// mute that was applied while the previous station was playing.
fn effective_radio_volume(volume: f32, muted: bool) -> f32 {
    if muted {
        0.0
    } else {
        volume
    }
}

/// Voice sink level: unchanged (`(vol * 1.12).clamp(0.08, 1.0)`) for every audible volume, and a
/// real 0 when the stage is muted (the clamp floor would leave the host voice at 8 %).
fn voice_sink_volume(vol: f32) -> f32 {
    if vol <= 0.0 {
        0.0
    } else {
        (vol * 1.12).clamp(0.08, 1.0)
    }
}

struct SharedRadioStatus {
    inner: Mutex<RadioStatus>,
    on_change: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl SharedRadioStatus {
    fn new(on_change: Option<Arc<dyn Fn() + Send + Sync>>) -> Self {
        Self {
            inner: Mutex::new(RadioStatus::default()),
            on_change,
        }
    }
}

pub struct RadioPlayer {
    cmd_tx: mpsc::Sender<RadioCommand>,
    status: Arc<SharedRadioStatus>,
    audio_level: Arc<AtomicU32>,
    telemetry: Arc<AtomicTelemetry>,
    fade_multiplier: Arc<AtomicU32>,
    generation: Arc<AtomicU64>,
    stream_stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
}

impl RadioPlayer {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self::new_with_notifier(None)
    }

    pub fn new_with_notifier(on_change: Option<Arc<dyn Fn() + Send + Sync>>) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<RadioCommand>();
        let status = Arc::new(SharedRadioStatus::new(on_change));
        let audio_level = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
        let telemetry = Arc::new(AtomicTelemetry::new());
        let fade_multiplier = Arc::new(AtomicU32::new(1.0_f32.to_bits()));
        let generation = Arc::new(AtomicU64::new(0));
        let stream_stop = Arc::new(AtomicBool::new(false));
        let paused = Arc::new(AtomicBool::new(false));

        let st_bg = Arc::clone(&status);
        let lvl_bg = Arc::clone(&audio_level);
        let tel_bg = Arc::clone(&telemetry);
        let fade_bg = Arc::clone(&fade_multiplier);
        let gen_bg = Arc::clone(&generation);
        let stop_bg = Arc::clone(&stream_stop);
        let paused_bg = Arc::clone(&paused);

        std::thread::Builder::new()
            .name("glow-fm-radio".into())
            .spawn(move || {
                radio_worker_loop(
                    cmd_rx, st_bg, lvl_bg, tel_bg, fade_bg, gen_bg, stop_bg, paused_bg,
                );
            })
            .expect("spawn glow-fm-radio thread");

        Self {
            cmd_tx,
            status,
            audio_level,
            telemetry,
            fade_multiplier,
            generation,
            stream_stop,
            paused,
        }
    }

    pub fn status(&self) -> RadioStatus {
        self.status
            .inner
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn audio_level(&self) -> f32 {
        f32::from_bits(self.audio_level.load(Ordering::Relaxed)).clamp(0.0, 1.0)
    }

    pub fn telemetry_handle(&self) -> Arc<AtomicTelemetry> {
        Arc::clone(&self.telemetry)
    }

    #[allow(dead_code)]
    pub fn telemetry_snapshot(&self) -> ([f32; 32], u64) {
        self.telemetry.snapshot()
    }

    pub fn set_fade_multiplier(&self, factor: f32) {
        self.fade_multiplier
            .store(factor.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tune(
        &self,
        station: RadioStation,
        volume: f32,
        host_voice: String,
        book_echoes: Vec<NightSegment>,
        local_folder: Option<PathBuf>,
        with_static: bool,
        tts_config: tts::TtsRuntimeConfig,
    ) {
        let cmd_gen = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        self.stream_stop.store(true, Ordering::SeqCst);
        self.paused.store(false, Ordering::SeqCst);
        self.audio_level.store(0.0_f32.to_bits(), Ordering::Relaxed);
        self.telemetry.publish_zero();
        self.set_fade_multiplier(1.0);
        // Update shared status synchronously so UI ticks never revert back to the previous station
        // while the audio worker finishes tearing down or connecting.
        let (title, line, hint) = initial_copy_for_station(&station, &book_echoes);
        update_status(&self.status, |s| {
            s.playing = true;
            s.paused = false;
            s.tuning = with_static;
            s.connecting = station.kind == RadioStationKind::OnlineStream;
            s.fallback_offline = false;
            s.station_id = station.id.clone();
            s.station_name = station.name.clone();
            s.frequency_mhz = station.frequency_mhz;
            s.kind_label = station.kind.badge_label().into();
            s.now_playing_title = title;
            s.current_line = line;
            s.source_hint = hint;
            s.stream_meta = None;
            s.host_speaking = false;
            s.error = None;
        });
        let _ = self.cmd_tx.send(RadioCommand::Tune {
            cmd_gen,
            station: Box::new(station),
            volume: volume.clamp(0.05, 1.0),
            host_voice,
            book_echoes,
            local_folder,
            with_static,
            tts_config,
        });
    }

    pub fn pause(&self) {
        self.paused.store(true, Ordering::SeqCst);
        self.audio_level.store(0.0_f32.to_bits(), Ordering::Relaxed);
        self.telemetry.publish_zero();
        update_status(&self.status, |s| {
            if s.playing {
                s.paused = true;
            }
        });
        let _ = self.cmd_tx.send(RadioCommand::Pause);
    }

    pub fn resume(&self) {
        self.paused.store(false, Ordering::SeqCst);
        update_status(&self.status, |s| {
            if s.playing {
                s.paused = false;
            }
        });
        let _ = self.cmd_tx.send(RadioCommand::Resume);
    }

    pub fn stop(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.stream_stop.store(true, Ordering::SeqCst);
        self.paused.store(false, Ordering::SeqCst);
        self.audio_level.store(0.0_f32.to_bits(), Ordering::Relaxed);
        self.telemetry.publish_zero();
        update_status(&self.status, |s| {
            s.playing = false;
            s.paused = false;
            s.tuning = false;
            s.connecting = false;
            s.host_speaking = false;
        });
        let _ = self.cmd_tx.send(RadioCommand::Stop);
    }

    pub fn set_volume(&self, volume: f32) {
        let _ = self
            .cmd_tx
            .send(RadioCommand::SetVolume(volume.clamp(0.05, 1.0)));
    }

    /// True mute: the sinks get 0.0 while the remembered volume stays where it was, so unmuting
    /// restores it. Goes through the same command queue as `set_volume`.
    pub fn set_muted(&self, muted: bool) {
        let _ = self.cmd_tx.send(RadioCommand::SetMuted(muted));
    }

    pub fn next_segment(&self) {
        let _ = self.cmd_tx.send(RadioCommand::NextSegment);
    }
}

impl Drop for RadioPlayer {
    fn drop(&mut self) {
        self.stop();
    }
}

fn update_status(status: &Arc<SharedRadioStatus>, edit: impl FnOnce(&mut RadioStatus)) {
    if let Ok(mut g) = status.inner.lock() {
        edit(&mut g);
    }
    if let Some(cb) = &status.on_change {
        cb();
    }
}

fn update_status_if_current(
    status: &Arc<SharedRadioStatus>,
    generation: &Arc<AtomicU64>,
    expected_gen: u64,
    edit: impl FnOnce(&mut RadioStatus),
) {
    if generation.load(Ordering::SeqCst) == expected_gen {
        update_status(status, edit);
    }
}

struct ActivePlayback {
    _stream: rodio::OutputStream,
    primary_sink: rodio::Sink,
    voice_sink: Option<rodio::Sink>,
    bed_handle: Option<SoundscapeHandle>,
    source_stop: Arc<AtomicBool>,
    telemetry: Arc<AtomicTelemetry>,
}

impl ActivePlayback {
    fn pause(&self) {
        self.primary_sink.pause();
        if let Some(vs) = &self.voice_sink {
            vs.pause();
        }
    }

    fn play(&self) {
        self.primary_sink.play();
        if let Some(vs) = &self.voice_sink {
            vs.play();
        }
    }

    fn set_volume(&self, vol: f32) {
        self.primary_sink.set_volume(vol);
        if let Some(vs) = &self.voice_sink {
            vs.set_volume(voice_sink_volume(vol));
        }
    }

    fn stop_all(self) {
        self.source_stop.store(true, Ordering::Relaxed);
        if let Some(h) = &self.bed_handle {
            h.trigger_fade_out();
        }
        self.primary_sink.stop();
        if let Some(vs) = self.voice_sink {
            vs.stop();
        }
        self.telemetry.publish_zero();
    }
}

fn open_online_stream(
    urls: &[String],
    stop_flag: Arc<AtomicBool>,
) -> Result<(SeekableStreamReader, Option<String>, Option<String>)> {
    let client = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(9))
        .redirect(reqwest::redirect::Policy::limited(6))
        .user_agent(concat!("GlowReadingFM/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| anyhow!("无法创建电台连接：{e}"))?;

    let mut last_err: Option<anyhow::Error> = None;
    for url in urls {
        if stop_flag.load(Ordering::Relaxed) {
            return Err(anyhow!("已切换频段"));
        }
        if !valid_radio_stream_url(url) {
            continue;
        }
        match client.get(url).send() {
            Ok(resp) if resp.status().is_success() => {
                let content_type = resp
                    .headers()
                    .get(reqwest::header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_owned);
                let icy_name = resp
                    .headers()
                    .get("icy-name")
                    .or_else(|| resp.headers().get("icy-description"))
                    .and_then(|v| v.to_str().ok())
                    .map(|s| s.trim().to_owned())
                    .filter(|s| !s.is_empty());
                let mut reader =
                    SeekableStreamReader::new(Box::new(resp), Arc::clone(&stop_flag), 256 * 1024);
                let buffered = reader.prebuffer(20 * 1024)?;
                if buffered >= 1024 {
                    return Ok((reader, content_type, icy_name));
                }
                last_err = Some(anyhow!("电台流暂时没有音频数据"));
            }
            Ok(resp) => {
                last_err = Some(anyhow!("电台节点返回状态 {}", resp.status().as_u16()));
            }
            Err(err) => {
                last_err = Some(anyhow!("无法连接到电台信号：{err}"));
            }
        }
    }
    Err(last_err.unwrap_or_else(|| anyhow!("当前无法连接到在线电台")))
}

#[allow(clippy::too_many_arguments)]
fn start_bed_playback(
    mix: &SoundscapeMix,
    volume: f32,
    audio_level: &Arc<AtomicU32>,
    telemetry: &Arc<AtomicTelemetry>,
    fade_multiplier: &Arc<AtomicU32>,
    paused: &Arc<AtomicBool>,
    with_static: bool,
) -> Result<ActivePlayback> {
    let (stream, handle) = crate::soundscape::try_default_output_stream()
        .map_err(|_| anyhow!("未检测到可用的音频输出设备"))?;
    let primary_sink = rodio::Sink::try_new(&handle)?;
    let voice_sink = rodio::Sink::try_new(&handle)?;
    primary_sink.set_volume(volume);
    voice_sink.set_volume(voice_sink_volume(volume));

    if with_static {
        primary_sink.append(TuningStaticSource::new(340));
    }

    let source_stop = Arc::new(AtomicBool::new(false));
    let event_signals = Arc::new(SoundscapeEventSignals::new());
    let (bed_src, bed_handle) =
        SoundscapeSource::with_mix_handle_and_signals(mix, Some(Arc::clone(&event_signals)));
    let metered = MeteredRadioSource::with_telemetry(
        bed_src,
        Arc::clone(audio_level),
        Arc::clone(fade_multiplier),
        Arc::clone(&source_stop),
        Some(Arc::clone(telemetry)),
        Some(event_signals),
        Some(Arc::clone(paused)),
    );
    primary_sink.append(metered);

    Ok(ActivePlayback {
        _stream: stream,
        primary_sink,
        voice_sink: Some(voice_sink),
        bed_handle: Some(bed_handle),
        source_stop,
        telemetry: Arc::clone(telemetry),
    })
}

#[allow(clippy::too_many_arguments)]
fn radio_worker_loop(
    cmd_rx: mpsc::Receiver<RadioCommand>,
    status: Arc<SharedRadioStatus>,
    audio_level: Arc<AtomicU32>,
    telemetry: Arc<AtomicTelemetry>,
    fade_multiplier: Arc<AtomicU32>,
    generation: Arc<AtomicU64>,
    stream_stop: Arc<AtomicBool>,
    paused_flag: Arc<AtomicBool>,
) {
    let mut active_playback: Option<ActivePlayback> = None;
    let mut current_station: Option<RadioStation> = None;
    let mut volume = 0.72_f32;
    let mut remembered_volume = volume;
    let mut muted = false;
    let mut paused = false;
    let mut host_voice = tts::VOICES[0].id.to_owned();
    let mut tts_config = tts::TtsRuntimeConfig::default();
    let mut night_playlist: Vec<NightSegment> = vec![];
    let mut night_idx = 0usize;
    let mut next_host_speak_at: Option<Instant> = None;
    let mut host_speaking = false;
    let mut local_tracks: Vec<PathBuf> = vec![];
    let mut local_idx = 0usize;

    loop {
        let playing_active = active_playback.is_some() && !paused;
        let recv = if playing_active {
            cmd_rx.recv_timeout(Duration::from_millis(90))
        } else {
            cmd_rx
                .recv()
                .map_err(|_| mpsc::RecvTimeoutError::Disconnected)
        };

        match recv {
            Ok(cmd) => match cmd {
                RadioCommand::Stop => {
                    if let Some(pb) = active_playback.take() {
                        pb.stop_all();
                    }
                    paused = false;
                    paused_flag.store(false, Ordering::SeqCst);
                    host_speaking = false;
                    next_host_speak_at = None;
                    audio_level.store(0.0_f32.to_bits(), Ordering::Relaxed);
                    telemetry.publish_zero();
                    update_status(&status, |s| {
                        s.playing = false;
                        s.paused = false;
                        s.tuning = false;
                        s.connecting = false;
                        s.host_speaking = false;
                    });
                }
                RadioCommand::Pause => {
                    paused = true;
                    paused_flag.store(true, Ordering::SeqCst);
                    if let Some(pb) = &active_playback {
                        pb.pause();
                    }
                    audio_level.store(0.0_f32.to_bits(), Ordering::Relaxed);
                    telemetry.publish_zero();
                    update_status(&status, |s| {
                        s.paused = true;
                    });
                }
                RadioCommand::Resume => {
                    paused = false;
                    paused_flag.store(false, Ordering::SeqCst);
                    if let Some(pb) = &active_playback {
                        pb.play();
                    }
                    update_status(&status, |s| {
                        s.paused = false;
                    });
                }
                RadioCommand::SetVolume(vol) => {
                    remembered_volume = vol;
                    volume = effective_radio_volume(remembered_volume, muted);
                    if let Some(pb) = &active_playback {
                        pb.set_volume(volume);
                    }
                }
                RadioCommand::SetMuted(next_muted) => {
                    muted = next_muted;
                    volume = effective_radio_volume(remembered_volume, muted);
                    if let Some(pb) = &active_playback {
                        pb.set_volume(volume);
                    }
                }
                RadioCommand::NextSegment => {
                    if let Some(st) = &current_station {
                        match st.kind {
                            RadioStationKind::NightHost | RadioStationKind::BookEchoHost => {
                                if !night_playlist.is_empty() {
                                    night_idx = (night_idx + 1) % night_playlist.len();
                                    if let Some(pb) = &active_playback
                                        && let Some(vs) = &pb.voice_sink
                                    {
                                        vs.clear();
                                        vs.play();
                                    }
                                    telemetry.clear_voice();
                                    host_speaking = false;
                                    next_host_speak_at = Some(Instant::now());
                                }
                            }
                            RadioStationKind::LocalFolder if !local_tracks.is_empty() => {
                                local_idx = (local_idx + 1) % local_tracks.len();
                                if let Some(pb) = active_playback.take() {
                                    pb.stop_all();
                                }
                                active_playback = start_local_track_playback(
                                    &local_tracks,
                                    local_idx,
                                    volume,
                                    &audio_level,
                                    &telemetry,
                                    &fade_multiplier,
                                    &paused_flag,
                                    false,
                                    &status,
                                );
                            }
                            _ => {}
                        }
                    }
                }
                RadioCommand::Tune {
                    cmd_gen,
                    station,
                    volume: next_vol,
                    host_voice: next_voice,
                    book_echoes,
                    local_folder,
                    with_static,
                    tts_config: next_tts_config,
                } => {
                    if generation.load(Ordering::SeqCst) != cmd_gen {
                        continue;
                    }
                    if let Some(pb) = active_playback.take() {
                        pb.stop_all();
                    }
                    let my_gen = cmd_gen;
                    if generation.load(Ordering::SeqCst) != my_gen {
                        continue;
                    }
                    stream_stop.store(false, Ordering::SeqCst);
                    paused_flag.store(false, Ordering::SeqCst);
                    audio_level.store(0.0_f32.to_bits(), Ordering::Relaxed);
                    telemetry.publish_zero();
                    remembered_volume = next_vol;
                    volume = effective_radio_volume(remembered_volume, muted);
                    host_voice = next_voice;
                    tts_config = next_tts_config;
                    paused = false;
                    host_speaking = false;
                    next_host_speak_at = None;
                    let station = *station;
                    current_station = Some(station.clone());

                    let (init_title, init_line, init_hint) =
                        initial_copy_for_station(&station, &book_echoes);
                    update_status_if_current(&status, &generation, my_gen, |s| {
                        s.playing = true;
                        s.paused = false;
                        s.tuning = with_static;
                        s.connecting = station.kind == RadioStationKind::OnlineStream;
                        s.fallback_offline = false;
                        s.station_id = station.id.clone();
                        s.station_name = station.name.clone();
                        s.frequency_mhz = station.frequency_mhz;
                        s.kind_label = station.kind.badge_label().into();
                        s.now_playing_title = init_title;
                        s.current_line = init_line;
                        s.source_hint = init_hint;
                        s.stream_meta = None;
                        s.host_speaking = false;
                        s.error = None;
                    });

                    match station.kind {
                        RadioStationKind::OnlineStream => {
                            // Play gentle tuning static immediately while connecting so tuning feels alive
                            let static_stream = if with_static {
                                crate::soundscape::try_default_output_stream()
                                    .ok()
                                    .and_then(|(s, h)| {
                                        rodio::Sink::try_new(&h).ok().map(|sink| {
                                            sink.set_volume(if volume <= 0.0 {
                                                0.0
                                            } else {
                                                (volume * 0.82).clamp(0.08, 0.75)
                                            });
                                            sink.append(TuningStaticSource::new(420));
                                            (s, sink)
                                        })
                                    })
                            } else {
                                None
                            };

                            let per_stream_stop = Arc::new(AtomicBool::new(false));
                            let open_res =
                                open_online_stream(&station.stream_urls, Arc::clone(&stream_stop));
                            drop(static_stream);

                            if generation.load(Ordering::SeqCst) != my_gen {
                                continue;
                            }

                            match open_res {
                                Ok((reader, content_type, icy_name)) => {
                                    let magic = reader.peek_magic();
                                    let is_ogg = magic == *b"OggS"
                                        || content_type.as_deref().is_some_and(|ct| {
                                            ct.to_ascii_lowercase().contains("ogg")
                                        });
                                    let is_wav = magic == *b"RIFF";

                                    let decoded: Result<Box<dyn Source<Item = f32> + Send>> =
                                        if is_ogg {
                                            rodio::Decoder::new_vorbis(reader)
                                                .map(|d| Box::new(d.convert_samples::<f32>()) as _)
                                                .map_err(anyhow::Error::from)
                                        } else if is_wav {
                                            rodio::Decoder::new_wav(reader)
                                                .map(|d| Box::new(d.convert_samples::<f32>()) as _)
                                                .map_err(anyhow::Error::from)
                                        } else {
                                            rodio::Decoder::new_mp3(reader)
                                                .map(|d| Box::new(d.convert_samples::<f32>()) as _)
                                                .map_err(anyhow::Error::from)
                                        };

                                    match decoded.and_then(|src| {
                                        let (stream, handle) =
                                            crate::soundscape::try_default_output_stream()
                                                .map_err(|_| {
                                                    anyhow!("未检测到可用的音频输出设备")
                                                })?;
                                        let sink = rodio::Sink::try_new(&handle)?;
                                        sink.set_volume(volume);
                                        let metered = MeteredRadioSource::with_telemetry(
                                            src,
                                            Arc::clone(&audio_level),
                                            Arc::clone(&fade_multiplier),
                                            Arc::clone(&per_stream_stop),
                                            Some(Arc::clone(&telemetry)),
                                            None,
                                            Some(Arc::clone(&paused_flag)),
                                        );
                                        sink.append(metered);
                                        Ok(ActivePlayback {
                                            _stream: stream,
                                            primary_sink: sink,
                                            voice_sink: None,
                                            bed_handle: None,
                                            source_stop: per_stream_stop,
                                            telemetry: Arc::clone(&telemetry),
                                        })
                                    }) {
                                        Ok(pb) => {
                                            if generation.load(Ordering::SeqCst) != my_gen {
                                                pb.stop_all();
                                                continue;
                                            }
                                            active_playback = Some(pb);
                                            update_status_if_current(
                                                &status,
                                                &generation,
                                                my_gen,
                                                |s| {
                                                    s.tuning = false;
                                                    s.connecting = false;
                                                    s.fallback_offline = false;
                                                    s.stream_meta = icy_name.clone();
                                                    if let Some(meta) = icy_name {
                                                        s.source_hint = meta;
                                                    }
                                                },
                                            );
                                        }
                                        Err(_) => {
                                            if generation.load(Ordering::SeqCst) != my_gen {
                                                continue;
                                            }
                                            // Gentle offline fallback bed instead of harsh silence
                                            let fallback_mix =
                                                fallback_mix_for_station(&station.id);
                                            if let Ok(pb) = start_bed_playback(
                                                &fallback_mix,
                                                volume,
                                                &audio_level,
                                                &telemetry,
                                                &fade_multiplier,
                                                &paused_flag,
                                                false,
                                            ) {
                                                active_playback = Some(pb);
                                            }
                                            update_status_if_current(
                                                &status,
                                                &generation,
                                                my_gen,
                                                |s| {
                                                    s.tuning = false;
                                                    s.connecting = false;
                                                    s.fallback_offline = true;
                                                    s.source_hint =
                                                    "夜色信号穿过云层 · 暂以本地微光旋律温柔代播"
                                                        .into();
                                                },
                                            );
                                        }
                                    }
                                }
                                Err(_) => {
                                    if generation.load(Ordering::SeqCst) != my_gen {
                                        continue;
                                    }
                                    let fallback_mix = fallback_mix_for_station(&station.id);
                                    if let Ok(pb) = start_bed_playback(
                                        &fallback_mix,
                                        volume,
                                        &audio_level,
                                        &telemetry,
                                        &fade_multiplier,
                                        &paused_flag,
                                        false,
                                    ) {
                                        active_playback = Some(pb);
                                    }
                                    update_status_if_current(&status, &generation, my_gen, |s| {
                                        s.tuning = false;
                                        s.connecting = false;
                                        s.fallback_offline = true;
                                        s.source_hint =
                                            "当前网络暂不可达 · 已为你点亮本地微光琴韵代播".into();
                                    });
                                }
                            }
                        }
                        RadioStationKind::NightHost | RadioStationKind::BookEchoHost => {
                            night_playlist = if station.kind == RadioStationKind::BookEchoHost
                                && !book_echoes.is_empty()
                            {
                                book_echoes
                            } else if station.kind == RadioStationKind::BookEchoHost {
                                default_book_echo_segments()
                            } else {
                                curated_night_talk_segments()
                            };
                            night_idx = 0;
                            let mix = if station.kind == RadioStationKind::BookEchoHost {
                                SoundscapeMix {
                                    rain: 0.28,
                                    fireplace: 0.0,
                                    breeze: 0.36,
                                    cosmos: 0.28,
                                    train: 0.0,
                                    piano: 0.72,
                                    recipe: None,
                                }
                            } else {
                                SoundscapeMix {
                                    rain: 0.44,
                                    fireplace: 0.32,
                                    breeze: 0.0,
                                    cosmos: 0.14,
                                    train: 0.0,
                                    piano: 0.66,
                                    recipe: None,
                                }
                            };
                            match start_bed_playback(
                                &mix,
                                volume,
                                &audio_level,
                                &telemetry,
                                &fade_multiplier,
                                &paused_flag,
                                with_static,
                            ) {
                                Ok(pb) => {
                                    if generation.load(Ordering::SeqCst) != my_gen {
                                        pb.stop_all();
                                        continue;
                                    }
                                    active_playback = Some(pb);
                                    next_host_speak_at =
                                        Some(Instant::now() + Duration::from_millis(850));
                                    if let Some(first) = night_playlist.first() {
                                        update_status_if_current(
                                            &status,
                                            &generation,
                                            my_gen,
                                            |s| {
                                                s.tuning = false;
                                                s.connecting = false;
                                                s.now_playing_title = first.title.clone();
                                                s.current_line = first.script.clone();
                                                s.source_hint = first.source_hint.clone();
                                            },
                                        );
                                    }
                                }
                                Err(err) => {
                                    update_status_if_current(&status, &generation, my_gen, |s| {
                                        s.playing = false;
                                        s.tuning = false;
                                        s.error = Some(err.to_string());
                                    });
                                }
                            }
                        }
                        RadioStationKind::AmbientSynth => {
                            let mix = fallback_mix_for_station(&station.id);
                            match start_bed_playback(
                                &mix,
                                volume,
                                &audio_level,
                                &telemetry,
                                &fade_multiplier,
                                &paused_flag,
                                with_static,
                            ) {
                                Ok(pb) => {
                                    if generation.load(Ordering::SeqCst) != my_gen {
                                        pb.stop_all();
                                        continue;
                                    }
                                    active_playback = Some(pb);
                                    update_status_if_current(&status, &generation, my_gen, |s| {
                                        s.tuning = false;
                                        s.connecting = false;
                                    });
                                }
                                Err(err) => {
                                    update_status_if_current(&status, &generation, my_gen, |s| {
                                        s.playing = false;
                                        s.tuning = false;
                                        s.error = Some(err.to_string());
                                    });
                                }
                            }
                        }
                        RadioStationKind::LocalFolder => {
                            local_tracks = local_folder
                                .as_deref()
                                .map(scan_local_audio_files)
                                .unwrap_or_default();
                            local_idx = 0;
                            if local_tracks.is_empty() {
                                let warm_idle = SoundscapeMix::from_recipe("rain_hearth");
                                if let Ok(pb) = start_bed_playback(
                                    &warm_idle,
                                    volume,
                                    &audio_level,
                                    &telemetry,
                                    &fade_multiplier,
                                    &paused_flag,
                                    with_static,
                                ) {
                                    if generation.load(Ordering::SeqCst) != my_gen {
                                        pb.stop_all();
                                        continue;
                                    }
                                    active_playback = Some(pb);
                                }
                                update_status_if_current(&status, &generation, my_gen, |s| {
                                    s.tuning = false;
                                    s.connecting = false;
                                    s.local_track_count = 0;
                                    s.source_hint =
                                        "点击下方「探索频段 → 本地磁带」选择你的音频文件夹，当前暂以雨夜炉火陪伴"
                                            .into();
                                });
                            } else if generation.load(Ordering::SeqCst) == my_gen {
                                active_playback = start_local_track_playback(
                                    &local_tracks,
                                    local_idx,
                                    volume,
                                    &audio_level,
                                    &telemetry,
                                    &fade_multiplier,
                                    &paused_flag,
                                    with_static,
                                    &status,
                                );
                            }
                        }
                    }
                }
            },
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }

        if paused {
            continue;
        }

        // Advance Night-Host / Book-Echo DJ cadence or LocalFolder next track
        if let Some(st) = &current_station {
            match st.kind {
                RadioStationKind::NightHost | RadioStationKind::BookEchoHost => {
                    if let Some(pb) = &active_playback {
                        if host_speaking {
                            let finished = pb.voice_sink.as_ref().is_none_or(|vs| vs.empty());
                            if finished {
                                host_speaking = false;
                                if let Some(h) = &pb.bed_handle {
                                    h.set_ducking(false);
                                }
                                let my_gen = generation.load(Ordering::SeqCst);
                                update_status_if_current(&status, &generation, my_gen, |s| {
                                    s.host_speaking = false
                                });
                                if !night_playlist.is_empty() {
                                    night_idx = (night_idx + 1) % night_playlist.len();
                                }
                                // Peaceful 9-second musical interlude between monologues
                                next_host_speak_at = Some(Instant::now() + Duration::from_secs(9));
                            }
                        } else if let Some(due) = next_host_speak_at
                            && Instant::now() >= due
                            && !night_playlist.is_empty()
                        {
                            next_host_speak_at = None;
                            let seg = night_playlist[night_idx % night_playlist.len()].clone();
                            let my_gen = generation.load(Ordering::SeqCst);
                            update_status_if_current(&status, &generation, my_gen, |s| {
                                s.now_playing_title = seg.title.clone();
                                s.current_line = seg.script.clone();
                                s.source_hint = seg.source_hint.clone();
                            });
                            if let Ok((audio, engine_label)) = tts::synthesize_for_radio(
                                &tts_config,
                                &seg.script,
                                &host_voice,
                                0.90,
                            ) && generation.load(Ordering::SeqCst) == my_gen
                                && !paused
                                && let Some(pb) = &active_playback
                                && let Some(vs) = &pb.voice_sink
                            {
                                let decoded_ok = match audio {
                                    tts::SynthAudio::Mp3(bytes) => {
                                        rodio::Decoder::new_mp3(Cursor::new(bytes))
                                            .map(|src| {
                                                vs.append(VoiceMeterSource::new(
                                                    src.convert_samples::<f32>(),
                                                    Arc::clone(&telemetry),
                                                    Arc::clone(&paused_flag),
                                                ));
                                            })
                                            .is_ok()
                                    }
                                    tts::SynthAudio::Wav(bytes) => {
                                        rodio::Decoder::new_wav(Cursor::new(bytes))
                                            .map(|src| {
                                                vs.append(VoiceMeterSource::new(
                                                    src.convert_samples::<f32>(),
                                                    Arc::clone(&telemetry),
                                                    Arc::clone(&paused_flag),
                                                ));
                                            })
                                            .is_ok()
                                    }
                                };
                                if decoded_ok {
                                    if let Some(h) = &pb.bed_handle {
                                        h.set_ducking(true);
                                    }
                                    host_speaking = true;
                                    update_status_if_current(&status, &generation, my_gen, |s| {
                                        s.host_speaking = true;
                                        s.stream_meta = Some(engine_label.into());
                                    });
                                } else {
                                    next_host_speak_at =
                                        Some(Instant::now() + Duration::from_secs(16));
                                }
                            } else {
                                // Voice synthesis unavailable (e.g. offline without SAPI): keep gentle music + rotate text cards
                                if !night_playlist.is_empty() {
                                    night_idx = (night_idx + 1) % night_playlist.len();
                                }
                                next_host_speak_at = Some(Instant::now() + Duration::from_secs(16));
                            }
                        }
                    }
                }
                RadioStationKind::LocalFolder
                    if !local_tracks.is_empty()
                        && active_playback
                            .as_ref()
                            .is_some_and(|pb| pb.primary_sink.empty()) =>
                {
                    local_idx = (local_idx + 1) % local_tracks.len();
                    if let Some(pb) = active_playback.take() {
                        pb.stop_all();
                    }
                    active_playback = start_local_track_playback(
                        &local_tracks,
                        local_idx,
                        volume,
                        &audio_level,
                        &telemetry,
                        &fade_multiplier,
                        &paused_flag,
                        false,
                        &status,
                    );
                }
                _ => {}
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn start_local_track_playback(
    tracks: &[PathBuf],
    idx: usize,
    volume: f32,
    audio_level: &Arc<AtomicU32>,
    telemetry: &Arc<AtomicTelemetry>,
    fade_multiplier: &Arc<AtomicU32>,
    paused: &Arc<AtomicBool>,
    with_static: bool,
    status: &Arc<SharedRadioStatus>,
) -> Option<ActivePlayback> {
    let path = tracks.get(idx)?;
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("私藏音轨")
        .to_owned();
    let file = fs::File::open(path).ok()?;
    let decoder = rodio::Decoder::new(BufReader::new(file)).ok()?;
    let (stream, handle) = crate::soundscape::try_default_output_stream().ok()?;
    let sink = rodio::Sink::try_new(&handle).ok()?;
    sink.set_volume(volume);
    if with_static {
        sink.append(TuningStaticSource::new(300));
    }
    let source_stop = Arc::new(AtomicBool::new(false));
    let metered = MeteredRadioSource::with_telemetry(
        decoder.convert_samples::<f32>(),
        Arc::clone(audio_level),
        Arc::clone(fade_multiplier),
        Arc::clone(&source_stop),
        Some(Arc::clone(telemetry)),
        None,
        Some(Arc::clone(paused)),
    );
    sink.append(metered);
    update_status(status, |s| {
        s.tuning = false;
        s.connecting = false;
        s.local_track_count = tracks.len();
        s.local_track_index = idx;
        s.now_playing_title = title.clone();
        s.current_line = format!("正在播放本地私藏磁带 ·《{title}》");
        s.source_hint = format!("第 {} / {} 首 · 本地无损陪伴", idx + 1, tracks.len());
    });
    Some(ActivePlayback {
        _stream: stream,
        primary_sink: sink,
        voice_sink: None,
        bed_handle: None,
        source_stop,
        telemetry: Arc::clone(telemetry),
    })
}

fn fallback_mix_for_station(station_id: &str) -> SoundscapeMix {
    match station_id {
        "lofi-rain" => SoundscapeMix {
            rain: 0.68,
            fireplace: 0.12,
            breeze: 0.24,
            cosmos: 0.14,
            train: 0.0,
            piano: 0.52,
            recipe: None,
        },
        "deep-space-sleep" => SoundscapeMix {
            rain: 0.0,
            fireplace: 0.0,
            breeze: 0.28,
            cosmos: 0.78,
            train: 0.0,
            piano: 0.34,
            recipe: None,
        },
        "midnight-jazz" => SoundscapeMix::from_recipe("rain_hearth"),
        "classical-nocturne" => SoundscapeMix::from_recipe("music_box"),
        "offline-piano-rain" => SoundscapeMix {
            rain: 0.56,
            fireplace: 0.42,
            breeze: 0.18,
            cosmos: 0.22,
            train: 0.0,
            piano: 0.74,
            recipe: None,
        },
        _ => SoundscapeMix::from_recipe("camphor_rain"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_stations_contain_no_third_party_stream_urls_and_curated_search_works() {
        let builtins = builtin_stations();
        assert!(!builtins.is_empty());
        for st in &builtins {
            assert!(
                st.stream_urls.is_empty(),
                "built-in station {} must not hardcode unauthorized third-party streams",
                st.id
            );
            assert_ne!(st.kind, RadioStationKind::OnlineStream);
        }
        let hits = search_curated_stations("琴房", None, &[]).unwrap();
        assert!(!hits.is_empty());
        let tag_hits = search_curated_stations("", Some("lofi"), &[]).unwrap();
        assert!(tag_hits.iter().any(|h| h.id == "lofi-rain"));
    }

    #[test]
    fn builtin_and_custom_stations_sort_and_snap_by_frequency() {
        let custom = vec![CustomRadioStation {
            id: "custom-93".into(),
            name: "雨夜爵士".into(),
            subtitle: "自选流".into(),
            frequency_mhz: 93.0,
            kind: "online".into(),
            stream_url: "https://example.com/jazz.mp3".into(),
            tags: vec!["jazz".into()],
        }];
        let stations = all_stations(&custom);
        assert_eq!(stations.len(), builtin_stations().len() + 1);
        for pair in stations.windows(2) {
            assert!(pair[0].frequency_mhz <= pair[1].frequency_mhz);
        }
        let snapped = nearest_station_for_mhz(&stations, 93.1).unwrap();
        assert_eq!(snapped.id, "custom-93");
        let snapped_night = nearest_station_for_mhz(&stations, 94.4).unwrap();
        assert_eq!(snapped_night.id, "glow-night-talk");
    }

    #[test]
    fn tuning_static_source_produces_gentle_finite_stereo_audio() {
        let samples: Vec<f32> = TuningStaticSource::new(240).collect();
        assert!(samples.len() > 16_000);
        assert!(samples.iter().all(|s| s.is_finite() && s.abs() <= 0.35));
        let peak = samples.iter().fold(0.0_f32, |acc, &s| acc.max(s.abs()));
        assert!(peak > 0.02, "static should be softly audible");
    }

    #[test]
    fn seekable_stream_reader_supports_probe_seeks_and_sliding_streaming() {
        let payload: Vec<u8> = (0..120_000usize).map(|i| (i % 251) as u8).collect();
        let stop = Arc::new(AtomicBool::new(false));
        let mut reader = SeekableStreamReader::new(
            Box::new(Cursor::new(payload.clone())),
            Arc::clone(&stop),
            65_536,
        );
        let pre = reader.prebuffer(16_384).unwrap();
        assert_eq!(pre, 16_384);

        // Read first 100 bytes, seek back to 10, verify exact match
        let mut head = [0u8; 100];
        reader.read_exact(&mut head).unwrap();
        assert_eq!(&head[..], &payload[..100]);
        assert_eq!(reader.seek(SeekFrom::Start(10)).unwrap(), 10);
        let mut slice = [0u8; 32];
        reader.read_exact(&mut slice).unwrap();
        assert_eq!(&slice[..], &payload[10..42]);

        // Rewind to 0 and drain entire stream past window limit
        assert_eq!(reader.seek(SeekFrom::Start(0)).unwrap(), 0);
        let mut all = Vec::new();
        reader.read_to_end(&mut all).unwrap();
        assert_eq!(all, payload);
    }

    #[test]
    fn metered_radio_source_updates_energy_and_fades_out_cleanly() {
        let stop = Arc::new(AtomicBool::new(false));
        let level = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
        let fade = Arc::new(AtomicU32::new(1.0_f32.to_bits()));
        let (bed, _handle) =
            SoundscapeSource::with_mix_handle(&SoundscapeMix::from_recipe("music_box"));
        let mut metered = MeteredRadioSource::new(
            bed,
            Arc::clone(&level),
            Arc::clone(&fade),
            Arc::clone(&stop),
        );
        for _ in 0..8_192 {
            assert!(metered.next().is_some());
        }
        let energy = f32::from_bits(level.load(Ordering::Relaxed));
        assert!(energy > 0.01 && energy <= 1.0);

        stop.store(true, Ordering::Relaxed);
        let remaining: Vec<f32> = metered.take(40_000).collect();
        assert!(
            remaining.len() < 40_000,
            "metered source must end after fade-out"
        );
        assert_eq!(f32::from_bits(level.load(Ordering::Relaxed)), 0.0);
    }

    #[test]
    fn station_scene_asset_and_initial_copy_are_deterministic_and_non_empty() {
        for st in builtin_stations() {
            let asset = station_scene_asset(&st.id);
            assert!(asset.ends_with(".png"), "expected png scene for {}", st.id);
            let (title, line, hint) = initial_copy_for_station(&st, &[]);
            assert!(!title.is_empty());
            assert!(!line.is_empty());
            assert!(!hint.is_empty());
        }
        assert_eq!(
            station_scene_asset("custom-my-jazz"),
            station_scene_asset("custom-my-jazz")
        );
        // NightHost resolves directly to its first monologue letter synchronously
        let night = station_by_id(&builtin_stations(), "glow-night-talk");
        let (title, line, _) = initial_copy_for_station(&night, &[]);
        let first = curated_night_talk_segments().remove(0);
        assert_eq!(title, first.title);
        assert_eq!(line, first.script);
    }

    #[test]
    fn radio_player_tune_pause_stop_update_status_synchronously_without_stale_revert() {
        let player = RadioPlayer::new();
        let stations = builtin_stations();
        let synth = station_by_id(&stations, "offline-piano-rain");
        let night = station_by_id(&stations, "glow-night-talk");

        player.tune(
            synth.clone(),
            0.5,
            tts::VOICES[0].id.into(),
            vec![],
            None,
            false,
            tts::TtsRuntimeConfig::default(),
        );
        assert_eq!(player.status().station_id, "offline-piano-rain");
        assert!(player.status().playing);

        // Rapidly switch to another station: status must immediately reflect the new station
        player.tune(
            night.clone(),
            0.5,
            tts::VOICES[0].id.into(),
            vec![],
            None,
            false,
            tts::TtsRuntimeConfig::default(),
        );
        let st = player.status();
        assert_eq!(st.station_id, "glow-night-talk");
        assert!((st.frequency_mhz - 94.2).abs() < 0.05);
        assert!(st.playing);
        assert!(!st.paused);

        player.pause();
        assert!(player.status().paused);
        player.resume();
        assert!(!player.status().paused);
        player.stop();
        assert!(!player.status().playing);
    }

    struct TestSineSource {
        sample_rate: u32,
        channels: u16,
        freq_hz: f32,
        total_frames: usize,
        frame: usize,
        ch: u16,
    }

    impl TestSineSource {
        fn new(sample_rate: u32, channels: u16, freq_hz: f32, total_frames: usize) -> Self {
            Self {
                sample_rate,
                channels,
                freq_hz,
                total_frames,
                frame: 0,
                ch: 0,
            }
        }
    }

    impl Iterator for TestSineSource {
        type Item = f32;

        fn next(&mut self) -> Option<Self::Item> {
            if self.frame >= self.total_frames {
                return None;
            }
            let t = self.frame as f32 / self.sample_rate as f32;
            let sample = (std::f32::consts::TAU * self.freq_hz * t).sin() * 0.5;
            self.ch += 1;
            if self.ch >= self.channels {
                self.ch = 0;
                self.frame += 1;
            }
            Some(sample)
        }
    }

    impl Source for TestSineSource {
        fn current_frame_len(&self) -> Option<usize> {
            Some(1024)
        }
        fn channels(&self) -> u16 {
            self.channels
        }
        fn sample_rate(&self) -> u32 {
            self.sample_rate
        }
        fn total_duration(&self) -> Option<Duration> {
            None
        }
    }

    #[test]
    fn fft_1khz_sine_maps_to_identical_band_across_22k_44k_48k_mono_stereo() {
        let mut peak_bands = Vec::new();
        for (sr, ch) in [(22_050_u32, 1_u16), (44_100, 2), (48_000, 2)] {
            let level = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
            let fade = Arc::new(AtomicU32::new(1.0_f32.to_bits()));
            let stop = Arc::new(AtomicBool::new(false));
            let tel = Arc::new(AtomicTelemetry::new());
            let paused = Arc::new(AtomicBool::new(false));
            let src = TestSineSource::new(sr, ch, 1_000.0, 4_096);
            let mut metered = MeteredRadioSource::with_telemetry(
                src,
                level,
                fade,
                stop,
                Some(Arc::clone(&tel)),
                None,
                Some(paused),
            );
            // Leave at least 512 frames before EOF so publish_zero on EOF hasn't run yet.
            for _ in 0..(3_584 * ch as usize) {
                assert!(metered.next().is_some());
            }
            let (snap, seq) = tel.snapshot();
            assert!(seq > 0);
            let bands = &snap[8..8 + BAND_COUNT];
            let (best_idx, &best_val) = bands
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .unwrap();
            assert!(
                best_val > 0.7,
                "sr={sr} ch={ch} peak band {best_idx} too small: {best_val}"
            );
            assert!(
                snap[1] < 0.15 && snap[3] < 0.15,
                "1 kHz sine should not excite bass ({}) or treble ({}) at sr={sr}",
                snap[1],
                snap[3]
            );
            peak_bands.push(best_idx);
        }
        assert_eq!(peak_bands[0], peak_bands[1]);
        assert_eq!(peak_bands[1], peak_bands[2]);
    }

    #[test]
    fn telemetry_publishes_zero_on_pause_stop_eof_and_retune() {
        // 1. Pause gating + zeroing prevents audio thread race
        let level = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
        let fade = Arc::new(AtomicU32::new(1.0_f32.to_bits()));
        let stop = Arc::new(AtomicBool::new(false));
        let tel = Arc::new(AtomicTelemetry::new());
        let paused = Arc::new(AtomicBool::new(false));
        let mut metered = MeteredRadioSource::with_telemetry(
            TestSineSource::new(44_100, 2, 440.0, 200_000),
            Arc::clone(&level),
            Arc::clone(&fade),
            Arc::clone(&stop),
            Some(Arc::clone(&tel)),
            None,
            Some(Arc::clone(&paused)),
        );
        for _ in 0..8_192 {
            assert!(metered.next().is_some());
        }
        assert!(tel.snapshot().0[0] > 0.1);

        paused.store(true, Ordering::SeqCst);
        tel.publish_zero();
        for _ in 0..2_048 {
            assert_eq!(metered.next(), Some(0.0));
        }
        assert!(tel.snapshot().0.iter().all(|&v| v == 0.0));

        // 2. Resume then stop-fade zeroes all slots
        paused.store(false, Ordering::SeqCst);
        for _ in 0..8_192 {
            assert!(metered.next().is_some());
        }
        assert!(tel.snapshot().0[0] > 0.1);
        stop.store(true, Ordering::SeqCst);
        let drained: Vec<f32> = metered.take(40_000).collect();
        assert!(drained.len() < 40_000);
        assert!(tel.snapshot().0.iter().all(|&v| v == 0.0));

        // 3. Natural EOF zeroes all slots
        let tel_eof = Arc::new(AtomicTelemetry::new());
        let mut eof_src = MeteredRadioSource::with_telemetry(
            TestSineSource::new(44_100, 1, 440.0, 2_048),
            Arc::new(AtomicU32::new(0)),
            Arc::new(AtomicU32::new(1.0_f32.to_bits())),
            Arc::new(AtomicBool::new(false)),
            Some(Arc::clone(&tel_eof)),
            None,
            None,
        );
        for _ in 0..1_536 {
            assert!(eof_src.next().is_some());
        }
        assert!(tel_eof.snapshot().0[0] > 0.1);
        while eof_src.next().is_some() {}
        assert!(tel_eof.snapshot().0.iter().all(|&v| v == 0.0));

        // 4. VoiceMeterSource clears slot 5 on EOF
        let tel_voice = Arc::new(AtomicTelemetry::new());
        let voice_paused = Arc::new(AtomicBool::new(false));
        let mut voice = VoiceMeterSource::new(
            TestSineSource::new(24_000, 1, 300.0, 1_536),
            Arc::clone(&tel_voice),
            Arc::clone(&voice_paused),
        );
        for _ in 0..1_024 {
            assert!(voice.next().is_some());
        }
        assert!(tel_voice.snapshot().0[5] > 0.1);
        while voice.next().is_some() {}
        assert_eq!(tel_voice.snapshot().0[5], 0.0);

        // 5. RadioPlayer handles & scene mapping helpers
        assert_eq!(station_default_scene("lofi-rain"), "rain_glass");
        assert_eq!(station_default_scene("midnight-jazz"), "hearth_ember");
        assert_eq!(
            station_default_scene("classical-nocturne"),
            "moonlit_caustics"
        );
        assert_eq!(station_default_scene("glow-night-talk"), "rain_glass");
        assert_eq!(station_default_scene("deep-space-sleep"), "planet");
        assert_eq!(station_default_scene("local-tape-fm"), "vinyl_orbit");
        for scene in [
            "rain_glass",
            "dust_particles",
            "cover_mosaic",
            "star_river",
            "eclipse_halo",
            "neon_drizzle",
            "prism_flock",
            "abyssal_bloom",
            "sonic_topography",
            "vinyl_orbit",
            "tunnel_drum",
            "planet",
            "pure_glass",
            "hearth_ember",
            "moonlit_caustics",
            "leaf_shadows",
            "tea_steam",
            "candle_screen",
        ] {
            assert!(
                glow_core::valid_radio_scene(scene),
                "{scene} must be a valid scene"
            );
        }
        assert_eq!(stable_fnv1a("custom-a"), stable_fnv1a("custom-a"));
        let player = RadioPlayer::new();
        let (_, seq0) = player.telemetry_snapshot();
        player.pause();
        let (snap_p, seq1) = player.telemetry_snapshot();
        assert!(seq1 > seq0);
        assert!(snap_p.iter().all(|&v| v == 0.0));
        player.stop();
        let (snap_s, seq2) = player.telemetry_snapshot();
        assert!(seq2 > seq1);
        assert!(snap_s.iter().all(|&v| v == 0.0));
    }

    #[test]
    fn soundscape_native_events_emit_piano_and_crackle_pulses() {
        let mix = SoundscapeMix {
            rain: 0.0,
            fireplace: 0.85,
            breeze: 0.0,
            cosmos: 0.0,
            train: 0.0,
            piano: 0.85,
            recipe: None,
        };
        let signals = Arc::new(SoundscapeEventSignals::new());
        let (bed, _handle) =
            SoundscapeSource::with_mix_handle_and_signals(&mix, Some(Arc::clone(&signals)));
        let tel = Arc::new(AtomicTelemetry::new());
        let mut metered = MeteredRadioSource::with_telemetry(
            bed,
            Arc::new(AtomicU32::new(0)),
            Arc::new(AtomicU32::new(1.0_f32.to_bits())),
            Arc::new(AtomicBool::new(false)),
            Some(Arc::clone(&tel)),
            Some(signals),
            None,
        );

        let mut max_piano = 0.0_f32;
        let mut max_crackle = 0.0_f32;
        for step in 0..(44_100 * 2 * 2) {
            assert!(metered.next().is_some());
            if step % 1024 == 0 {
                let (snap, _) = tel.snapshot();
                max_piano = max_piano.max(snap[6]);
                max_crackle = max_crackle.max(snap[7]);
            }
        }
        assert!(
            max_piano > 0.15,
            "expected piano_pulse > 0.15, got {max_piano}"
        );
        assert!(
            max_crackle > 0.15,
            "expected crackle_pulse > 0.15, got {max_crackle}"
        );
    }

    struct NonFiniteSampleSource {
        remaining: usize,
    }

    impl Iterator for NonFiniteSampleSource {
        type Item = f32;
        fn next(&mut self) -> Option<Self::Item> {
            if self.remaining == 0 {
                return None;
            }
            self.remaining -= 1;
            Some(if self.remaining.is_multiple_of(3) {
                f32::NAN
            } else if self.remaining % 3 == 1 {
                f32::INFINITY
            } else {
                0.25
            })
        }
    }

    impl Source for NonFiniteSampleSource {
        fn current_frame_len(&self) -> Option<usize> {
            Some(512)
        }
        fn channels(&self) -> u16 {
            1
        }
        fn sample_rate(&self) -> u32 {
            44_100
        }
        fn total_duration(&self) -> Option<Duration> {
            None
        }
    }

    #[test]
    fn non_finite_upstream_samples_never_latch_telemetry_or_audio_level_to_nan() {
        let level = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
        let fade = Arc::new(AtomicU32::new(f32::NAN.to_bits()));
        let stop = Arc::new(AtomicBool::new(false));
        let tel = Arc::new(AtomicTelemetry::new());
        let mut metered = MeteredRadioSource::with_telemetry(
            NonFiniteSampleSource { remaining: 2_048 },
            Arc::clone(&level),
            fade,
            stop,
            Some(Arc::clone(&tel)),
            None,
            None,
        );
        for _ in 0..1_536 {
            let s = metered.next().unwrap();
            assert!(s.is_finite());
        }
        let lvl = f32::from_bits(level.load(Ordering::Relaxed));
        assert!(lvl.is_finite() && (0.0..=1.0).contains(&lvl));
        let (snap, _) = tel.snapshot();
        assert!(
            snap.iter()
                .all(|v| v.is_finite() && (0.0..=1.0).contains(v))
        );

        let mut voice = VoiceMeterSource::new(
            NonFiniteSampleSource { remaining: 1_024 },
            Arc::clone(&tel),
            Arc::new(AtomicBool::new(false)),
        );
        for _ in 0..600 {
            let s = voice.next().unwrap();
            assert!(s.is_finite());
        }
        let (snap_v, _) = tel.snapshot();
        assert!(snap_v[5].is_finite() && (0.0..=1.0).contains(&snap_v[5]));
    }

    /// 真静音（DESIGN §7.1 可选变体 `set_muted`）：muted 时每个 sink 拿到 0.0，取消静音后恢复
    /// 记住的音量；muted=false 的路径与改动前逐字一致。
    #[test]
    fn muted_sinks_get_zero_and_unmuting_restores_the_remembered_volume() {
        assert_eq!(effective_radio_volume(0.72, true), 0.0);
        assert_eq!(effective_radio_volume(0.72, false), 0.72);

        // 语音 sink：静音必须是真正的 0，而不是 clamp 下限 0.08（那正是第五轮拒绝的假静音）。
        assert_eq!(voice_sink_volume(0.0), 0.0);

        // 回归：非静音路径与改动前完全一致。
        assert_eq!(voice_sink_volume(0.72), (0.72_f32 * 1.12).clamp(0.08, 1.0));
        assert_eq!(voice_sink_volume(0.05), 0.08);
        assert_eq!(voice_sink_volume(1.0), 1.0);
    }
}
