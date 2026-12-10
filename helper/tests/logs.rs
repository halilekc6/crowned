#![cfg(unix)] // fake Discord uses a Unix socket; Windows is tested manually.
//! The helper only logs fixed lines: never frame contents, status strings or paths.
mod support;

use serde_json::json;
use std::sync::atomic::Ordering;
use std::time::Duration;
use support::*;

const T: Duration = Duration::from_secs(6);

fn line_allowed(line: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    line == "connected"
        || line == "SET_ACTIVITY ok"
        || (line.starts_with("connection lost (") && line.ends_with(')'))
        || line.strip_prefix("SET_ACTIVITY error ").is_some_and(digits)
        || line
            .strip_prefix("unexpected frame (op ")
            .and_then(|r| r.strip_suffix(')'))
            .is_some_and(digits)
}

fn assert_clean(stderr: &str) {
    assert!(!stderr.trim().is_empty(), "helper logged nothing");
    for line in stderr.lines() {
        assert!(line_allowed(line), "line not allowed: {line:?}\nfull stderr:\n{stderr}");
        for banned in ["{", "user", "Session started", "Thinking", "Working", "Waiting for you", "Bash", "/", "secret"] {
            assert!(!line.contains(banned), "line contains {banned:?}: {line:?}");
        }
    }
}

#[test]
fn every_log_line_is_on_the_allowed_list() {
    let fake = FakeDiscord::start("logs");
    fake.write_session("x", "Used Bash in /Users/x/secret", 1);
    fake.write_status("Session started");
    let helper = Helper::start(&fake, "mascot_pixel");
    fake.wait_for(T, is_handshake).expect("handshake");

    fake.write_status("Working");
    fake.wait_for(T, is_activity).expect("activity");
    fake.send_ping(&json!({ "p": 1 }));
    fake.wait_for(T, |e| matches!(e, Event::Pong(_))).expect("pong");

    fake.send_close();
    fake.wait_for(T, is_handshake).expect("reconnected");
    fake.wait_for(T, is_activity).expect("set again");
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
    assert!(stderr.lines().any(|l| l == "SET_ACTIVITY error 4000"), "no error line:\n{stderr}");
    assert_clean(&stderr);
}
