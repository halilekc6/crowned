//! Wat Discord te zien krijgt. PRIVACY: tweede slot, na het Details-type in de mod.
use serde_json::{json, Value};

/// De enige teksten die ooit als `details` naar Discord mogen.
pub const ALLOWED_DETAILS: [&str; 4] = ["Session started", "Thinking", "Working", "Waiting for you"];
/// `state` is altijd deze vaste tekst; hij komt nooit uit het statusbestand.
pub const STATE: &str = "Claude Code";

/// Geeft de toegelaten tekst terug, of None voor alles buiten de whitelist.
pub fn allowed(details: &str) -> Option<&'static str> {
    ALLOWED_DETAILS.iter().find(|a| **a == details).copied()
}

/// Bouwt de activity, of None als `details` niet op de whitelist staat.
pub fn build_activity(details: &str, start_ms: u64, image_key: &str, github_url: &str) -> Option<Value> {
    let details = allowed(details)?;
    let mut activity = json!({
        "details": details,
        "state": STATE,
        "timestamps": { "start": start_ms }
    });
    // Attributie: alleen meesturen wat ingevuld is, anders weigert Discord de activity.
    if !image_key.is_empty() {
        activity["assets"] = json!({ "large_image": image_key, "large_text": "Made by Halil" });
    }
    if github_url.starts_with("https://") {
        activity["buttons"] = json!([{ "label": "Made by Halil", "url": github_url }]);
    }
    Some(activity)
}
