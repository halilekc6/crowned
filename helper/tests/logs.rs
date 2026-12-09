#![cfg(unix)] // nep-Discord gebruikt een Unix-socket; Windows wordt handmatig getest (T6.2).
//! De helper logt alleen vaste regels: nooit frame-inhoud, statusteksten of paden.
mod support;

use serde_json::json;
use std::sync::atomic::Ordering;
use std::time::Duration;
use support::*;

const T: Duration = Duration::from_secs(6);

fn line_allowed(line: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    line == "verbonden"
        || line == "SET_ACTIVITY ok"
        || (line.starts_with("verbinding verloren (") && line.ends_with(')'))
        || line.strip_prefix("SET_ACTIVITY fout ").is_some_and(digits)
        || line
            .strip_prefix("onverwacht frame (op ")
            .and_then(|r| r.strip_suffix(')'))
            .is_some_and(digits)
}

fn assert_clean(stderr: &str) {
    assert!(!stderr.trim().is_empty(), "helper logde niets");
    for line in stderr.lines() {
        assert!(line_allowed(line), "regel niet toegelaten: {line:?}\nvolledige stderr:\n{stderr}");
        for banned in ["{", "user", "Session started", "Thinking", "Working", "Waiting for you", "Bash", "/", "secret"] {
            assert!(!line.contains(banned), "regel bevat {banned:?}: {line:?}");
        }
    }
}

#[test]
fn every_log_line_is_on_the_allowed_list() {
    let fake = FakeDiscord::start("logs");
    fake.write_session("x", "Gebruikt Bash in /Users/x/secret", 1);
    fake.write_status("Session started");
    let helper = Helper::start(&fake, "mascot_pixel");
    fake.wait_for(T, is_handshake).expect("handshake");

    fake.write_status("Working");
    fake.wait_for(T, is_activity).expect("activity");
    fake.send_ping(&json!({ "p": 1 }));
    fake.wait_for(T, |e| matches!(e, Event::Pong(_))).expect("pong");

    fake.send_close();
    fake.wait_for(T, is_handshake).expect("herverbonden");
    fake.wait_for(T, is_activity).expect("opnieuw gezet");
    std::thread::sleep(Duration::from_millis(300));

    assert_clean(&helper.stderr());
}

#[test]
fn discord_error_is_logged_as_code_only() {
    let fake = FakeDiscord::start("err");
    fake.error_reply.store(true, Ordering::SeqCst);
    fake.write_status("Thinking");
    let helper = Helper::start(&fake, "");
    fake.wait_for(T, is_activity).expect("activity");
    std::thread::sleep(Duration::from_millis(300));

    let stderr = helper.stderr();
    assert!(stderr.lines().any(|l| l == "SET_ACTIVITY fout 4000"), "geen foutregel:\n{stderr}");
    assert_clean(&stderr);
}
