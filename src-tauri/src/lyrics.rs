use crate::config::get_app_dir;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use tauri::AppHandle;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LyricLine {
    pub time_ms: i64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LyricsResult {
    pub found: bool,
    pub lines: Vec<LyricLine>,
    pub sanitized_title: String,
    pub sanitized_artist: String,
}

#[derive(Debug, Deserialize)]
struct LrclibRecord {
    #[serde(rename = "syncedLyrics")]
    synced_lyrics: Option<String>,
    duration: Option<f64>,
}

static NEGATIVE_CACHE: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
static FILE_CACHE_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

fn negative_cache() -> &'static Mutex<HashSet<String>> {
    NEGATIVE_CACHE.get_or_init(|| Mutex::new(HashSet::new()))
}

fn file_cache_lock() -> &'static Mutex<()> {
    FILE_CACHE_LOCK.get_or_init(|| Mutex::new(()))
}

fn cache_path(app: &AppHandle) -> PathBuf {
    get_app_dir(app).join("lyrics_cache.json")
}

fn load_file_cache(app: &AppHandle) -> HashMap<String, Vec<LyricLine>> {
    let _guard = file_cache_lock().lock();
    let path = cache_path(app);
    match fs::read_to_string(path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => HashMap::new(),
    }
}

fn save_to_file_cache(app: &AppHandle, key: &str, lines: &[LyricLine]) {
    let _guard = file_cache_lock().lock();
    let path = cache_path(app);
    let mut map: HashMap<String, Vec<LyricLine>> = match fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => HashMap::new(),
    };
    map.insert(key.to_string(), lines.to_vec());
    if let Ok(json) = serde_json::to_string(&map) {
        let _ = fs::write(path, json);
    }
}

fn strip_noise_brackets(input: &str) -> String {
    const NOISE_KEYWORDS: &[&str] = &[
        "official video",
        "official music video",
        "official audio",
        "official mv",
        "lyric video",
        "lyrics",
        "audio",
        "4k",
        "hd",
        "live",
        "visualizer",
        "mv",
        "hd remaster",
        "remastered",
    ];

    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c == '(' || c == '[' {
            let close = if c == '(' { ')' } else { ']' };
            if let Some(rel_end) = chars[i + 1..].iter().position(|&ch| ch == close) {
                let inner: String = chars[i + 1..i + 1 + rel_end].iter().collect();
                let inner_lower = inner.trim().to_lowercase();
                let is_noise = NOISE_KEYWORDS.iter().any(|kw| inner_lower.contains(kw));
                if is_noise {
                    i = i + 1 + rel_end + 1;
                    continue;
                }
            }
        }
        out.push(c);
        i += 1;
    }

    out
}

fn collapse_spaces(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn clean_artist_suffixes(artist: &str) -> String {
    let mut s = artist.trim().to_string();
    let lower = s.to_lowercase();
    if let Some(idx) = lower.find(" - topic") {
        s.truncate(idx);
    }
    let lower = s.to_lowercase();
    if lower.ends_with("vevo") && s.len() > 4 {
        s.truncate(s.len() - 4);
    }
    let lower = s.to_lowercase();
    if lower.ends_with(" official") && s.len() > 9 {
        s.truncate(s.len() - 9);
    } else if lower.ends_with("official") && s.len() > 8 {
        s.truncate(s.len() - 8);
    }
    collapse_spaces(&s)
}

pub fn sanitize_metadata(raw_title: &str, raw_artist: &str) -> (String, String) {
    let mut title = raw_title.trim().to_string();
    if let Some(pipe_idx) = title.find('|') {
        title.truncate(pipe_idx);
    }
    title = collapse_spaces(&strip_noise_brackets(&title));
    let mut artist = clean_artist_suffixes(raw_artist);

    if let Some((left, right)) = title.split_once(" - ") {
        let left_clean = clean_artist_suffixes(left);
        let right_clean = collapse_spaces(right);
        if !left_clean.is_empty() && !right_clean.is_empty() {
            if artist.is_empty()
                || artist.eq_ignore_ascii_case(&left_clean)
                || !title.to_lowercase().contains(&artist.to_lowercase())
            {
                artist = left_clean;
                title = right_clean;
            }
        }
    }

    (title, artist)
}

fn normalize_cache_key(artist: &str, title: &str) -> String {
    format!(
        "{}::{}",
        collapse_spaces(artist).to_lowercase(),
        collapse_spaces(title).to_lowercase()
    )
}

pub fn parse_lrc(lrc: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();

    for raw_line in lrc.lines() {
        let mut rest = raw_line.trim();
        let mut timestamps = Vec::new();

        while rest.starts_with('[') {
            let Some(end_bracket) = rest.find(']') else {
                break;
            };
            let tag = &rest[1..end_bracket];
            if let Some(ms) = parse_lrc_timestamp(tag) {
                timestamps.push(ms);
                rest = rest[end_bracket + 1..].trim_start();
            } else {
                break;
            }
        }

        if timestamps.is_empty() {
            continue;
        }

        let text = rest.trim().to_string();
        for time_ms in timestamps {
            lines.push(LyricLine {
                time_ms,
                text: text.clone(),
            });
        }
    }

    lines.sort_by_key(|l| l.time_ms);
    lines
}

fn parse_lrc_timestamp(tag: &str) -> Option<i64> {
    let (min_str, sec_part) = tag.split_once(':')?;
    let mins: i64 = min_str.trim().parse().ok()?;
    let (sec_str, frac_str) = match sec_part.split_once('.') {
        Some((s, f)) => (s, Some(f)),
        None => (sec_part, None),
    };
    let secs: i64 = sec_str.trim().parse().ok()?;
    let millis: i64 = match frac_str {
        Some(f) => {
            let f = f.trim();
            if f.len() == 2 {
                f.parse::<i64>().ok()? * 10
            } else if f.len() >= 3 {
                f[..3].parse::<i64>().ok()?
            } else if f.len() == 1 {
                f.parse::<i64>().ok()? * 100
            } else {
                0
            }
        }
        None => 0,
    };
    Some((mins * 60 + secs) * 1000 + millis)
}

fn build_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("GhostLyrics/1.0.0")
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {e}"))
}

pub async fn fetch_lyrics(
    app: &AppHandle,
    raw_title: &str,
    raw_artist: &str,
    duration_ms: i64,
) -> Result<LyricsResult, String> {
    let (title, artist) = sanitize_metadata(raw_title, raw_artist);
    if title.is_empty() {
        return Ok(LyricsResult {
            found: false,
            lines: Vec::new(),
            sanitized_title: title,
            sanitized_artist: artist,
        });
    }

    let key = normalize_cache_key(&artist, &title);

    // 1. Check local file cache
    let cached = load_file_cache(app);
    if let Some(lines) = cached.get(&key) {
        return Ok(LyricsResult {
            found: !lines.is_empty(),
            lines: lines.clone(),
            sanitized_title: title,
            sanitized_artist: artist,
        });
    }

    // 2. Check in-memory negative cache
    if let Ok(neg) = negative_cache().lock() {
        if neg.contains(&key) {
            return Ok(LyricsResult {
                found: false,
                lines: Vec::new(),
                sanitized_title: title,
                sanitized_artist: artist,
            });
        }
    }

    let client = build_client()?;
    let duration_sec = duration_ms / 1000;

    // 3. Step 1: Exact match via /api/get
    let mut get_params: Vec<(&str, String)> = vec![
        ("artist_name", artist.clone()),
        ("track_name", title.clone()),
    ];
    if duration_sec > 0 {
        get_params.push(("duration", duration_sec.to_string()));
    }

    if let Ok(resp) = client
        .get("https://lrclib.net/api/get")
        .query(&get_params)
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(record) = resp.json::<LrclibRecord>().await {
                if let Some(synced) = record.synced_lyrics {
                    let parsed = parse_lrc(&synced);
                    if !parsed.is_empty() {
                        save_to_file_cache(app, &key, &parsed);
                        return Ok(LyricsResult {
                            found: true,
                            lines: parsed,
                            sanitized_title: title,
                            sanitized_artist: artist,
                        });
                    }
                }
            }
        }
    }

    // 4. Step 2: Fallback search via /api/search
    let query = if artist.is_empty() {
        title.clone()
    } else {
        format!("{artist} {title}")
    };

    if let Ok(resp) = client
        .get("https://lrclib.net/api/search")
        .query(&[("q", query)])
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(records) = resp.json::<Vec<LrclibRecord>>().await {
                let target_dur = duration_sec as f64;
                let mut candidates: Vec<(f64, String)> = records
                    .into_iter()
                    .filter_map(|r| {
                        let synced = r.synced_lyrics?.trim().to_string();
                        if synced.is_empty() {
                            return None;
                        }
                        let diff = match (duration_sec > 0, r.duration) {
                            (true, Some(d)) => (d - target_dur).abs(),
                            _ => 999.0,
                        };
                        Some((diff, synced))
                    })
                    .collect();

                // Prefer duration within +-5s if duration > 0
                candidates.sort_by(|a, b| {
                    let a_close = a.0 <= 5.0;
                    let b_close = b.0 <= 5.0;
                    b_close
                        .cmp(&a_close)
                        .then_with(|| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
                });

                for (_, synced) in candidates {
                    let parsed = parse_lrc(&synced);
                    if !parsed.is_empty() {
                        save_to_file_cache(app, &key, &parsed);
                        return Ok(LyricsResult {
                            found: true,
                            lines: parsed,
                            sanitized_title: title,
                            sanitized_artist: artist,
                        });
                    }
                }
            }
        }
    }

    if let Ok(mut neg) = negative_cache().lock() {
        neg.insert(key);
    }

    Ok(LyricsResult {
        found: false,
        lines: Vec::new(),
        sanitized_title: title,
        sanitized_artist: artist,
    })
}
