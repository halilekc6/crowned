#![cfg(unix)]
//! Multiple sessions at once, one shared helper.
mod support;

use std::time::{Duration, Instant};
use support::*;

const T: Duration = Duration::from_secs(6);

fn details_of(e: Event) -> (String, u64) {
    let Event::Activity(a) = e else { panic!("no activity") };
    (a["details"].as_str().unwrap().to_string(), a["timestamps"]["start"].as_u64().unwrap())
}

#[test]
fn two_sessions_are_merged_working_wins_and_timer_is_that_sessions() {
    let fake = FakeDiscord::start("two");
    fake.write_session("a", "Thinking", 500);
    fake.write_session("b", "Working", 900);
    let _helper = Helper::start(&fake, "");
    let got = details_of(fake.wait_for(T, is_activity).expect("activity"));
    assert_eq!(got, ("Working".to_string(), 900));
}

#[test]
fn category_timer_and_model_come_from_the_winning_session() {
    let fake = FakeDiscord::start("model");
    fake.write_session_full("a", "Thinking", 1, 5000, Some("Sonnet 5"));
    fake.write_session_full("b", "Writing code", 1, 3000, Some("Opus 5.5"));
    fake.write_session_full("c", "Reading code", 1, 4000, Some("Opus 5.5 (1M)"));
    let _helper = Helper::start(&fake, "");
    let Event::Activity(a) = fake.wait_for(T, is_activity).expect("activity") else { panic!() };
    // Tie between b and c: the most recent `since` (c) wins; its invalid model is dropped.
    assert_eq!(a["details"], "Reading code");
    assert_eq!(a["timestamps"]["start"], 4000);
    assert_eq!(a["state"], "Claude Code");
}

#[test]
fn valid_model_shows_in_state() {
    let fake = FakeDiscord::start("state");
    fake.write_session_full("a", "Thinking", 1, 2000, Some("Opus 5.5"));
    let _helper = Helper::start(&fake, "");
    let Event::Activity(a) = fake.wait_for(T, is_activity).expect("activity") else { panic!() };
    assert_eq!(a["state"], "Claude Code \u{b7} Opus 5.5");
    assert_eq!(a["timestamps"]["start"], 2000);
}

#[test]
fn stale_working_session_falls_back_to_the_other() {
    let fake = FakeDiscord::start("stale");
    fake.write_session("a", "Thinking", 500);
    fake.write_session("b", "Working", 900);
    let _helper = Helper::start(&fake, "");
    assert_eq!(details_of(fake.wait_for(T, is_activity).unwrap()).0, "Working");

    // Session b stops sending heartbeats: its file goes stale.
    fake.write_session_aged("b", "Working", 900, 120);
    let next = fake
        .wait_for(T, |e| matches!(e, Event::Activity(a) if a["details"] == "Thinking"))
        .expect("did not fall back to Thinking");
    assert_eq!(details_of(next), ("Thinking".to_string(), 500));
}

#[test]
fn helper_stops_with_code_0_when_no_session_is_alive() {
    let fake = FakeDiscord::start("idle");
    fake.write_session_aged("a", "Working", 500, 120);
    let mut helper = Helper::start(&fake, "");
    let end = Instant::now() + Duration::from_secs(8);
    loop {
        if let Some(status) = helper.try_wait() {
            assert_eq!(status.code(), Some(0));
            return;
        }
        assert!(Instant::now() < end, "helper did not stop without live sessions");
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn only_one_helper_per_data_dir() {
    let fake = FakeDiscord::start("lock");
    fake.write_status("Thinking");
    let _first = Helper::start(&fake, "");
    fake.wait_for(T, is_activity).expect("first helper is running");

    let mut second = Helper::start(&fake, "");
    let end = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = second.try_wait() {
            assert_eq!(status.code(), Some(3));
            return;
        }
        assert!(Instant::now() < end, "second helper kept running");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn second_helper_takes_over_after_the_first_stops() {
    let fake = FakeDiscord::start("takeover");
    fake.write_status("Waiting for you");
    let first = Helper::start(&fake, "");
    fake.wait_for(T, is_activity).expect("first activity");
    drop(first); // stops the process: the lock is released

    let _second = Helper::start(&fake, "");
    let a = fake.wait_for(T, is_activity).expect("second helper did not take over");
    assert_eq!(details_of(a).0, "Waiting for you");
}
