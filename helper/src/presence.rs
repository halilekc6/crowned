//! What Discord gets to see. PRIVACY: second lock, after the Details type in the mod.
use serde_json::{json, Value};

/// The only strings that may ever go to Discord as `details`.
pub const ALLOWED_DETAILS: [&str; 12] = [
    "Session started",
    "Thinking",
    "Waiting for you",
    "Writing code",
    "Reading code",
    "Running commands",
    "Browsing the web",
    "Running agents",
    "Planning",
    "Using a skill",
    "Using tools",
    // Legacy: written by older versions of the mod; treated like a work category.
    "Working",
];
/// The fixed part of `state`; a validated model label may be appended.
pub const STATE: &str = "Claude Code";

/// Model families that may be shown.
const FAMILIES: [&str; 5] = ["Opus", "Sonnet", "Haiku", "Fable", "Mythos"];

/// Returns the allowed string, or None for anything outside the whitelist.
pub fn allowed(details: &str) -> Option<&'static str> {
    ALLOWED_DETAILS.iter().find(|a| **a == details).copied()
}

/// True for the work categories (and legacy "Working"): everything except the three base states.
pub fn is_work(details: &str) -> bool {
    allowed(details).is_some() && !matches!(details, "Session started" | "Thinking" | "Waiting for you")
}

/// Accepts exactly "<Family> <major>[.<minor>]" (1-2 digits each); anything else is dropped.
pub fn valid_model(model: &str) -> Option<String> {
    let (family, version) = model.split_once(' ')?;
    if !FAMILIES.contains(&family) {
        return None;
    }
    let (major, minor) = match version.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (version, None),
    };
    let digits = |t: &str| (1..=2).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_digit());
    if !digits(major) || minor.is_some_and(|m| !digits(m)) {
        return None;
    }
    Some(model.to_string())
}

/// Attribution: fixed in the code, never from configuration or files.
pub const LARGE_TEXT: &str = "Made by Halil";
pub const BUTTON_LABEL: &str = "Get crowned";
pub const REPO_URL: &str = "https://github.com/halilekc6/crowned";

/// Builds the activity, or None if `details` is not on the whitelist.
/// An invalid `model` is ignored (state stays "Claude Code").
/// `image_key` is the asset name from the Developer Portal; empty = no image.
pub fn build_activity(details: &str, start_ms: u64, model: Option<&str>, image_key: &str) -> Option<Value> {
    let details = allowed(details)?;
    let state = match model.and_then(valid_model) {
        Some(m) => format!("{STATE} \u{b7} {m}"),
        None => STATE.to_string(),
    };
    let mut assets = json!({ "large_text": LARGE_TEXT });
    if !image_key.is_empty() {
        assets["large_image"] = json!(image_key);
    }
    Some(json!({
        "details": details,
        "state": state,
        "timestamps": { "start": start_ms },
        "assets": assets,
        "buttons": [{ "label": BUTTON_LABEL, "url": REPO_URL }]
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_exactly_the_allowed_texts() {
        assert_eq!(ALLOWED_DETAILS.len(), 12);
        for d in ALLOWED_DETAILS {
            assert_eq!(build_activity(d, 1, None, "k").unwrap()["details"], d);
        }
        for bad in [
            "Working ", "working", "", "Used Bash", "Thinking\n", "Waiting for you!", "Writing code ", "writing code",
            "Reading Code", "Running command", "Using tool", "Bash",
        ] {
            assert!(build_activity(bad, 1, None, "k").is_none(), "{bad:?} must not pass");
        }
    }

    #[test]
    fn work_categories() {
        for d in ["Writing code", "Reading code", "Running commands", "Browsing the web", "Running agents", "Planning", "Using a skill", "Using tools", "Working"] {
            assert!(is_work(d), "{d}");
        }
        for d in ["Session started", "Thinking", "Waiting for you", "bogus", ""] {
            assert!(!is_work(d), "{d}");
        }
    }

    #[test]
    fn model_validation() {
        for ok in ["Opus 5.5", "Sonnet 5", "Haiku 4.5", "Fable 10", "Mythos 12.10"] {
            assert_eq!(valid_model(ok).as_deref(), Some(ok));
        }
        for bad in [
            "Opus 5.5 (1M)", "GPT 5", "Opus 5.5.1", "../etc", "", "Opus", "Opus ", "opus 5.5", "Opus  5", "Opus 100",
            "Opus 5.", "Opus .5", "Opus 5.555", " Opus 5", "Opus 5\n", "Opus 5,5", "Opus -5", "Opus 5.5 ",
        ] {
            assert_eq!(valid_model(bad), None, "{bad:?} must not pass");
        }
    }

    #[test]
    fn state_text() {
        let s = |m| build_activity("Thinking", 1, m, "k").unwrap()["state"].as_str().unwrap().to_string();
        assert_eq!(s(None), "Claude Code");
        assert_eq!(s(Some("Opus 5.5")), "Claude Code \u{b7} Opus 5.5");
        assert_eq!(s(Some("Sonnet 5")), "Claude Code \u{b7} Sonnet 5");
        assert_eq!(s(Some("Opus 5.5 (1M)")), "Claude Code");
        assert_eq!(s(Some("../etc")), "Claude Code");
        assert_eq!(s(Some("")), "Claude Code");
    }

    #[test]
    fn fixed_fields() {
        let a = build_activity("Working", 42, None, "mascot_pixel").unwrap();
        assert_eq!(a["state"], "Claude Code");
        assert_eq!(a["timestamps"]["start"], 42);
        assert_eq!(a["assets"]["large_image"], "mascot_pixel");
        assert_eq!(a["assets"]["large_text"], "Made by Halil");
    }

    #[test]
    fn exactly_one_fixed_button() {
        let a = build_activity("Thinking", 1, None, "k").unwrap();
        let buttons = a["buttons"].as_array().unwrap();
        assert_eq!(buttons.len(), 1);
        assert_eq!(buttons[0]["label"], "Get crowned");
        assert_eq!(buttons[0]["url"], "https://github.com/halilekc6/crowned");
    }

    #[test]
    fn empty_image_key_keeps_large_text() {
        let a = build_activity("Thinking", 1, None, "").unwrap();
        assert!(a["assets"].get("large_image").is_none());
        assert_eq!(a["assets"]["large_text"], "Made by Halil");
    }

    #[test]
    fn no_other_fields() {
        let a = build_activity("Working", 1, Some("Opus 5.5"), "k").unwrap();
        let mut keys: Vec<_> = a.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(keys, ["assets", "buttons", "details", "state", "timestamps"]);
    }
}
