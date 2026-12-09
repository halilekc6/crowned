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

/// Attributie: vast in de code, nooit uit configuratie of bestanden.
pub const LARGE_TEXT: &str = "Made by Halil";
pub const BUTTON_LABEL: &str = "Get crowned";
pub const REPO_URL: &str = "https://github.com/halilekc6/crowned";

/// Bouwt de activity, of None als `details` niet op de whitelist staat.
/// `image_key` is de asset-naam uit het Developer Portal; leeg = geen afbeelding.
pub fn build_activity(details: &str, start_ms: u64, image_key: &str) -> Option<Value> {
    let details = allowed(details)?;
    let mut assets = json!({ "large_text": LARGE_TEXT });
    if !image_key.is_empty() {
        assets["large_image"] = json!(image_key);
    }
    Some(json!({
        "details": details,
        "state": STATE,
        "timestamps": { "start": start_ms },
        "assets": assets,
        "buttons": [{ "label": BUTTON_LABEL, "url": REPO_URL }]
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_exactly_the_four_texts() {
        for d in ALLOWED_DETAILS {
            assert_eq!(build_activity(d, 1, "k").unwrap()["details"], d);
        }
        for bad in ["Working ", "working", "", "Gebruikt Bash", "Thinking\n", "Waiting for you!"] {
            assert!(build_activity(bad, 1, "k").is_none(), "{bad:?} mocht niet door");
        }
    }

    #[test]
    fn fixed_fields() {
        let a = build_activity("Working", 42, "mascot_pixel").unwrap();
        assert_eq!(a["state"], "Claude Code");
        assert_eq!(a["timestamps"]["start"], 42);
        assert_eq!(a["assets"]["large_image"], "mascot_pixel");
        assert_eq!(a["assets"]["large_text"], "Made by Halil");
    }

    #[test]
    fn exactly_one_fixed_button() {
        let a = build_activity("Thinking", 1, "k").unwrap();
        let buttons = a["buttons"].as_array().unwrap();
        assert_eq!(buttons.len(), 1);
        assert_eq!(buttons[0]["label"], "Get crowned");
        assert_eq!(buttons[0]["url"], "https://github.com/halilekc6/crowned");
    }

    #[test]
    fn empty_image_key_keeps_large_text() {
        let a = build_activity("Thinking", 1, "").unwrap();
        assert!(a["assets"].get("large_image").is_none());
        assert_eq!(a["assets"]["large_text"], "Made by Halil");
    }

    #[test]
    fn no_other_fields() {
        let a = build_activity("Working", 1, "k").unwrap();
        let mut keys: Vec<_> = a.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(keys, ["assets", "buttons", "details", "state", "timestamps"]);
    }
}
