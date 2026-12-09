//! Meerdere Claude Code-sessies tegelijk: elke sessie schrijft `session-<id>.json` in de
//! datamap; de helper voegt de levende sessies samen tot één status voor Discord.
use crate::presence;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

/// Een sessie telt als levend zolang haar bestand minder dan 60 s oud is (heartbeat: 15 s).
pub const ALIVE_MS: u64 = 60_000;

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub details: String,
    pub started_at: u64,
    pub age_ms: u64,
}

/// Voorrang bij meerdere sessies: Working > Thinking > Waiting for you > Session started.
fn rank(details: &str) -> u8 {
    match details {
        "Working" => 4,
        "Thinking" => 3,
        "Waiting for you" => 2,
        "Session started" => 1,
        _ => 0,
    }
}

/// Voegt de levende sessies samen: (details, vroegste start). None zonder levende sessie.
/// Verouderde bestanden en teksten buiten de whitelist tellen niet mee.
pub fn aggregate(entries: &[Entry]) -> Option<(&'static str, u64)> {
    let alive: Vec<(&'static str, u64)> = entries
        .iter()
        .filter(|e| e.age_ms <= ALIVE_MS)
        .filter_map(|e| presence::allowed(&e.details).map(|d| (d, e.started_at)))
        .collect();
    let best = alive.iter().map(|(d, _)| *d).max_by_key(|d| rank(d))?;
    let start = alive.iter().map(|(_, s)| *s).min()?;
    Some((best, start))
}

/// Leest alle `session-*.json` uit de datamap. Kapotte of onleesbare bestanden worden overgeslagen.
pub fn read_dir(dir: &Path, now: SystemTime) -> Vec<Entry> {
    let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
    let mut out = Vec::new();
    for item in rd.flatten() {
        let name = item.file_name();
        let name = name.to_string_lossy();
        if !(name.starts_with("session-") && name.ends_with(".json")) {
            continue;
        }
        let Ok(text) = fs::read_to_string(item.path()) else { continue };
        let Ok(v) = serde_json::from_str::<Value>(&text) else { continue };
        let (Some(details), Some(started_at)) = (v["details"].as_str(), v["startedAt"].as_u64()) else { continue };
        let age_ms = item
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|m| now.duration_since(m).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        out.push(Entry { details: details.to_string(), started_at, age_ms });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(details: &str, started_at: u64, age_ms: u64) -> Entry {
        Entry { details: details.into(), started_at, age_ms }
    }

    #[test]
    fn no_sessions_gives_none() {
        assert_eq!(aggregate(&[]), None);
    }

    #[test]
    fn stale_session_does_not_count() {
        assert_eq!(aggregate(&[e("Working", 1, ALIVE_MS + 1)]), None);
        assert_eq!(aggregate(&[e("Working", 1, ALIVE_MS)]), Some(("Working", 1)));
    }

    #[test]
    fn text_outside_whitelist_does_not_count() {
        assert_eq!(aggregate(&[e("Gebruikt Bash", 1, 0), e("working", 2, 0)]), None);
        assert_eq!(aggregate(&[e("Gebruikt Bash", 1, 0), e("Thinking", 5, 0)]), Some(("Thinking", 5)));
    }

    #[test]
    fn precedence_working_thinking_waiting_started() {
        let all = [e("Session started", 1, 0), e("Waiting for you", 2, 0), e("Thinking", 3, 0), e("Working", 4, 0)];
        assert_eq!(aggregate(&all).unwrap().0, "Working");
        assert_eq!(aggregate(&all[..3]).unwrap().0, "Thinking");
        assert_eq!(aggregate(&all[..2]).unwrap().0, "Waiting for you");
        assert_eq!(aggregate(&all[..1]).unwrap().0, "Session started");
    }

    #[test]
    fn start_is_earliest_of_alive_sessions() {
        let all = [e("Working", 500, 0), e("Thinking", 100, 0), e("Working", 50, ALIVE_MS + 1)];
        assert_eq!(aggregate(&all), Some(("Working", 100)));
    }

    #[test]
    fn read_dir_skips_broken_and_foreign_files() {
        let dir = std::env::temp_dir().join(format!("crw-sess-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("session-a.json"), r#"{"details":"Working","startedAt":7}"#).unwrap();
        fs::write(dir.join("session-b.json"), "{ kapot").unwrap();
        fs::write(dir.join("session-c.json"), r#"{"details":"Working"}"#).unwrap();
        fs::write(dir.join("control.json"), r#"{"details":"Working","startedAt":1}"#).unwrap();
        let got = read_dir(&dir, SystemTime::now());
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].details.as_str(), got[0].started_at), ("Working", 7));
        assert!(read_dir(&dir.join("bestaat-niet"), SystemTime::now()).is_empty());
        fs::remove_dir_all(&dir).ok();
    }
}
