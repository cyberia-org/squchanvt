//! Pure-Rust catalog, watchlist, and Space Cat transmission logic for the @SquChanVT landing page.

pub const CHANNEL_NAME: &str = "SquChanVT";
pub const HANDLE: &str = "@SquChanVT";
pub const TAGLINE: &str = "Space Cat VTuber, digital illustrator & chaotic cozy streams";
pub const CHANNEL_ID: &str = "UC8wHP8rqJ-ZfLCD0o3km16w";
pub const CHANNEL_URL: &str = "https://youtube.com/@squchanvt";
pub const TWITCH_URL: &str = "https://www.twitch.tv/squchan";
pub const TWITTER_URL: &str = "https://twitter.com/SquChanVT";
pub const ASMR_URL: &str = "https://www.youtube.com/@SquChanASMR";
pub const VODS_URL: &str = "https://www.youtube.com/@SquChanTwitchVODs";
pub const GAMERSUPPS_URL: &str = "https://gamersupps.gg/squchan";
pub const GAMERSUPPS_CODE: &str = "SQUCHAN";

pub const CATEGORIES: &[&str] = &[
    "All",
    "Reacts & Commentary",
    "Space Cat Streams & IRL",
    "Shorts & Clips",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoEntry {
    pub id: u32,
    pub video_id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub published: &'static str,
    pub duration_mins: u32,
    pub summary: &'static str,
}

pub const VIDEOS: &[VideoEntry] = &[
    VideoEntry {
        id: 1,
        video_id: "4L8hQm7R2GQ",
        title: "The Legend Of Zelda - This Could Be Huge!",
        category: "Reacts & Commentary",
        published: "2026-12-26",
        duration_mins: 22,
        summary: "Space Cat reacts to the latest Legend of Zelda news and community theories.",
    },
    VideoEntry {
        id: 2,
        video_id: "E0-Oqi9exLg",
        title: "She Wants To Change Twitch",
        category: "Reacts & Commentary",
        published: "2026-12-26",
        duration_mins: 31,
        summary:
            "Deep-dive reaction and spicy commentary on Twitch creator culture and platform shifts.",
    },
    VideoEntry {
        id: 3,
        video_id: "jls3NcppmeE",
        title: "GTA 6 is a FAILURE ??",
        category: "Reacts & Commentary",
        published: "2026-12-25",
        duration_mins: 25,
        summary: "Unpacking the latest GTA 6 takes, hype cycles, and internet reactions with chat.",
    },
    VideoEntry {
        id: 4,
        video_id: "m9bRzgr2v3A",
        title: "Oblivion Review 1080p 60fps - SsethTzeentach React",
        category: "Reacts & Commentary",
        published: "2026-12-25",
        duration_mins: 27,
        summary: "Chaotic Oblivion review watch-along and reactions to SsethTzeentach.",
    },
    VideoEntry {
        id: 5,
        video_id: "2p9B4l711nE",
        title: "IRL CAM COOKING / EXTREME CHRISTMAS DINNER RUSH GOGOGOGO 🐙",
        category: "Space Cat Streams & IRL",
        published: "2026-12-24",
        duration_mins: 295,
        summary: "Full-length IRL cam holiday kitchen rush with Space Cat cooking chaos.",
    },
    VideoEntry {
        id: 6,
        video_id: "9heaA1gItJY",
        title: "AAAA HELLO ITS SPACE CAT YAP AAAA 🐙",
        category: "Space Cat Streams & IRL",
        published: "2026-12-23",
        duration_mins: 383,
        summary: "Marathon Space Cat yap session, art talk, and late-night Twitch hangouts.",
    },
    VideoEntry {
        id: 7,
        video_id: "OIHq7TDngN0",
        title: "Squ's Search History...",
        category: "Shorts & Clips",
        published: "2026-12-26",
        duration_mins: 1,
        summary: "Quick Short exposing Space Cat's questionable search history.",
    },
    VideoEntry {
        id: 8,
        video_id: "7bEEBGjg9n8",
        title: "Squ's ALIEN CONSPIRACY",
        category: "Shorts & Clips",
        published: "2026-12-25",
        duration_mins: 1,
        summary: "Cosmic conspiracy theories straight from the Space Cat orbital station.",
    },
    VideoEntry {
        id: 9,
        video_id: "QlS25WyRm80",
        title: "Average Morning With Space Cat Waifu",
        category: "Shorts & Clips",
        published: "2026-12-22",
        duration_mins: 1,
        summary: "A typical chaotic morning routine in Space Cat orbit.",
    },
];

pub const TRANSMISSIONS: &[&str] = &[
    "Orbital Sketch Check: doodle a tiny space cat in 5 minutes while a VOD plays in the background 🎨",
    "Hydration Ping: mix a cold GamerSupps (code SQUCHAN) or grab water before the next yap marathon 💧",
    "Space Cat Yap Prompt: queue up a 5+ hour IRL or yap stream for cozy late-night company 🌌",
    "IRL Kitchen Alert: try one new recipe today without setting off the smoke alarm 🍳",
    "Illustration Lore: check out SquChan's character design & freelance art roots between streams ✨",
    "ASMR Wind-Down: switch over to @SquChanASMR when it's time to log off and recharge 🎧",
    "VOD Archive Dive: catch any missed gaming marathons over on @SquChanTwitchVODs 🎮",
    "Twitch Orbit Check: drop by twitch.tv/squchan and say hi to chat when Space Cat goes live 📺",
];

/// Filters videos by category ("All" or empty returns all) and case-insensitive substring query.
pub fn filter_videos(category: &str, query: &str) -> Vec<&'static VideoEntry> {
    let q = query.trim().to_ascii_lowercase();
    VIDEOS
        .iter()
        .filter(|v| {
            let cat_ok = category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || v.category.eq_ignore_ascii_case(category);
            if !cat_ok {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            v.title.to_ascii_lowercase().contains(&q)
                || v.category.to_ascii_lowercase().contains(&q)
                || v.summary.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Returns a JSON array of matching videos.
pub fn videos_json(category: &str, query: &str) -> String {
    let rows: Vec<String> = filter_videos(category, query)
        .iter()
        .map(|v| {
            format!(
                "{{\"id\":{},\"video_id\":\"{}\",\"title\":\"{}\",\"category\":\"{}\",\"published\":\"{}\",\"duration_mins\":{},\"summary\":\"{}\"}}",
                v.id,
                esc(v.video_id),
                esc(v.title),
                esc(v.category),
                esc(v.published),
                v.duration_mins,
                esc(v.summary)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

/// Deduplicates valid video IDs from a comma-separated string and sums their durations.
pub fn watchlist_summary(ids_csv: &str) -> (usize, u32) {
    let mut seen: Vec<u32> = Vec::new();
    let mut total_mins: u32 = 0;

    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if !seen.contains(&id) {
                if let Some(video) = VIDEOS.iter().find(|v| v.id == id) {
                    seen.push(id);
                    total_mins += video.duration_mins;
                }
            }
        }
    }
    (seen.len(), total_mins)
}

/// Returns `{"count":N,"total_mins":M}` for the given comma-separated watchlist IDs.
pub fn watchlist_summary_json(ids_csv: &str) -> String {
    let (count, total_mins) = watchlist_summary(ids_csv);
    format!("{{\"count\":{count},\"total_mins\":{total_mins}}}")
}

/// Deterministically selects a Space Cat transmission for the given seed.
pub fn space_cat_transmission(seed: u32) -> &'static str {
    TRANSMISSIONS[(seed as usize) % TRANSMISSIONS.len()]
}

/// Returns the category filter list as a JSON array.
pub fn categories_json() -> String {
    let rows: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", esc(c)))
        .collect();
    format!("[{}]", rows.join(","))
}

/// Maps viewport width in CSS pixels to a responsive screen tier.
pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=379 => "xs",
        380..=767 => "mobile",
        768..=1023 => "tablet",
        1024..=1599 => "desktop",
        _ => "ultrawide",
    }
}

/// Returns channel and social metadata as JSON.
pub fn channel_meta_json() -> String {
    format!(
        "{{\"name\":\"{}\",\"handle\":\"{}\",\"tagline\":\"{}\",\"channel_id\":\"{}\",\"youtube\":\"{}\",\"twitch\":\"{}\",\"twitter\":\"{}\",\"asmr\":\"{}\",\"vods\":\"{}\",\"gamersupps\":\"{}\",\"gamersupps_code\":\"{}\"}}",
        esc(CHANNEL_NAME),
        esc(HANDLE),
        esc(TAGLINE),
        esc(CHANNEL_ID),
        esc(CHANNEL_URL),
        esc(TWITCH_URL),
        esc(TWITTER_URL),
        esc(ASMR_URL),
        esc(VODS_URL),
        esc(GAMERSUPPS_URL),
        esc(GAMERSUPPS_CODE)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_videos_returned_for_all_or_empty() {
        assert_eq!(filter_videos("All", "").len(), VIDEOS.len());
        assert_eq!(filter_videos("", "").len(), VIDEOS.len());
    }

    #[test]
    fn category_and_search_filter_case_insensitive() {
        assert_eq!(filter_videos("reacts & commentary", "").len(), 4);
        assert_eq!(filter_videos("SPACE CAT STREAMS & IRL", "").len(), 2);
        assert_eq!(filter_videos("Shorts & Clips", "").len(), 3);
        assert_eq!(filter_videos("All", "zelda").len(), 1);
        assert_eq!(filter_videos("Space Cat Streams & IRL", "cooking").len(), 1);
        assert!(filter_videos("Shorts & Clips", "oblivion").is_empty());
    }

    #[test]
    fn video_ids_are_unique() {
        for v in VIDEOS {
            assert_eq!(VIDEOS.iter().filter(|x| x.id == v.id).count(), 1);
            assert_eq!(
                VIDEOS.iter().filter(|x| x.video_id == v.video_id).count(),
                1
            );
        }
    }

    #[test]
    fn watchlist_deduplicates_and_sums_minutes() {
        // ID 1 (22m) + ID 5 (295m), duplicate 1 ignored, invalid 999 & "bad" ignored
        assert_eq!(watchlist_summary("1, 5, 1, 999, bad"), (2, 317));
        assert_eq!(watchlist_summary(""), (0, 0));
        assert_eq!(
            watchlist_summary_json("2,7"),
            "{\"count\":2,\"total_mins\":32}"
        );
    }

    #[test]
    fn videos_json_is_valid_shape_and_escaped() {
        let j = videos_json("Reacts & Commentary", "zelda");
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("\"video_id\":\"4L8hQm7R2GQ\""));
        assert_eq!(videos_json("Unknown", ""), "[]");
    }

    #[test]
    fn space_cat_transmission_wraps_deterministically() {
        assert_eq!(space_cat_transmission(0), TRANSMISSIONS[0]);
        assert_eq!(
            space_cat_transmission(TRANSMISSIONS.len() as u32),
            TRANSMISSIONS[0]
        );
        assert_eq!(space_cat_transmission(3), TRANSMISSIONS[3]);
    }

    #[test]
    fn channel_metadata_urls_are_verified() {
        let meta = channel_meta_json();
        assert!(meta.contains("@SquChanVT"));
        assert!(meta.contains("UC8wHP8rqJ-ZfLCD0o3km16w"));
        assert!(CHANNEL_URL.starts_with("https://youtube.com/@squchanvt"));
        assert!(TWITCH_URL.contains("twitch.tv/squchan"));
        assert!(TWITTER_URL.contains("twitter.com/SquChanVT"));
        assert!(ASMR_URL.contains("@SquChanASMR"));
        assert!(VODS_URL.contains("@SquChanTwitchVODs"));
        assert!(GAMERSUPPS_URL.contains("gamersupps.gg/squchan"));
    }

    #[test]
    fn categories_and_viewport_tiers_work() {
        let cats = categories_json();
        assert!(cats.starts_with('[') && cats.contains("Reacts & Commentary"));
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");
    }
}
