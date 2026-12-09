#![cfg(unix)]
//! Meerdere sessies tegelijk, één gedeelde helper.
mod support;

use std::time::{Duration, Instant};
use support::*;

const T: Duration = Duration::from_secs(6);

fn details_of(e: Event) -> (String, u64) {
    let Event::Activity(a) = e else { panic!("geen activity") };
    (a["details"].as_str().unwrap().to_string(), a["timestamps"]["start"].as_u64().unwrap())
}

#[test]
fn two_sessions_are_merged_working_wins_and_start_is_earliest() {
    let fake = FakeDiscord::start("two");
    fake.write_session("a", "Thinking", 500);
    fake.write_session("b", "Working", 900);
    let _helper = Helper::start(&fake, "");
    let got = details_of(fake.wait_for(T, is_activity).expect("activity"));
    assert_eq!(got, ("Working".to_string(), 500));
}

#[test]
fn stale_working_session_falls_back_to_the_other() {
    let fake = FakeDiscord::start("stale");
    fake.write_session("a", "Thinking", 500);
    fake.write_session("b", "Working", 900);
    let _helper = Helper::start(&fake, "");
    assert_eq!(details_of(fake.wait_for(T, is_activity).unwrap()).0, "Working");

    // Sessie b houdt op met hartslagen: haar bestand veroudert.
    fake.write_session_aged("b", "Working", 900, 120);
    let next = fake
        .wait_for(T, |e| matches!(e, Event::Activity(a) if a["details"] == "Thinking"))
        .expect("viel niet terug op Thinking");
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
        assert!(Instant::now() < end, "helper stopte niet zonder levende sessies");
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn only_one_helper_per_data_dir() {
    let fake = FakeDiscord::start("lock");
    fake.write_status("Thinking");
    let _first = Helper::start(&fake, "");
    fake.wait_for(T, is_activity).expect("eerste helper draait");

    let mut second = Helper::start(&fake, "");
    let end = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = second.try_wait() {
            assert_eq!(status.code(), Some(3));
            return;
        }
        assert!(Instant::now() < end, "tweede helper bleef draaien");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn second_helper_takes_over_after_the_first_stops() {
    let fake = FakeDiscord::start("takeover");
    fake.write_status("Waiting for you");
    let first = Helper::start(&fake, "");
    fake.wait_for(T, is_activity).expect("eerste activity");
    drop(first); // stopt het proces: de lock komt vrij

    let _second = Helper::start(&fake, "");
    let a = fake.wait_for(T, is_activity).expect("tweede helper nam niet over");
    assert_eq!(details_of(a).0, "Waiting for you");
}
