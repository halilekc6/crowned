#![cfg(unix)] // nep-Discord gebruikt een Unix-socket; Windows wordt handmatig getest (T6.2).
//! Integratietests: de echte helper tegen een nep-Discord.
mod support;

use serde_json::json;
use std::time::Duration;
use support::*;

const T: Duration = Duration::from_secs(6);

fn activity(e: Event) -> serde_json::Value {
    match e {
        Event::Activity(a) => a,
        other => panic!("verwachtte activity, kreeg {other:?}"),
    }
}

#[test]
fn handshake_then_set_activity() {
    let fake = FakeDiscord::start("hs");
    fake.write_status("Working");
    let _helper = Helper::start(&fake, "mascot_pixel");

    let hs = fake.wait_for(T, is_handshake).expect("geen handshake");
    let Event::Handshake(hs) = hs else { unreachable!() };
    assert_eq!(hs, json!({ "v": 1, "client_id": "123456" }));

    let a = activity(fake.wait_for(T, is_activity).expect("geen activity"));
    assert_eq!(a["details"], "Working");
    assert_eq!(a["state"], "Claude Code");
    assert_eq!(a["assets"]["large_image"], "mascot_pixel");
}

#[test]
fn reconnects_after_close() {
    let fake = FakeDiscord::start("close");
    fake.write_status("Thinking");
    let _helper = Helper::start(&fake, "");
    fake.wait_for(T, is_activity).expect("eerste activity");

    fake.send_close();
    fake.wait_for(T, is_handshake).expect("geen nieuwe handshake na CLOSE");
    let a = activity(fake.wait_for(T, is_activity).expect("status niet opnieuw gezet"));
    assert_eq!(a["details"], "Thinking");
}

#[test]
fn reconnects_after_eof() {
    let fake = FakeDiscord::start("eof");
    fake.write_status("Waiting for you");
    let _helper = Helper::start(&fake, "");
    fake.wait_for(T, is_activity).expect("eerste activity");

    fake.drop_connection();
    fake.wait_for(T, is_handshake).expect("geen nieuwe handshake na EOF");
    let a = activity(fake.wait_for(T, is_activity).expect("status niet opnieuw gezet"));
    assert_eq!(a["details"], "Waiting for you");
}

#[test]
fn answers_ping_with_pong() {
    let fake = FakeDiscord::start("ping");
    fake.write_status("Working");
    let _helper = Helper::start(&fake, "");
    fake.wait_for(T, is_activity).expect("eerste activity");

    fake.send_ping(&json!({ "x": 1, "y": "z" }));
    let pong = fake.wait_for(T, |e| matches!(e, Event::Pong(_))).unwrap_or_else(|| panic!("geen PONG; helper-stderr:\n{}", _helper.stderr()));
    let Event::Pong(body) = pong else { unreachable!() };
    assert_eq!(body, json!({ "x": 1, "y": "z" }));
}

#[test]
fn text_outside_whitelist_never_reaches_discord() {
    let fake = FakeDiscord::start("wl");
    // Een sessie met een verboden tekst, naast een sessie met een toegelaten tekst.
    fake.write_session("a", "Gebruikt Bash in /Users/x/secret", 1000);
    fake.write_session("b", "Thinking", 2000);
    let _helper = Helper::start(&fake, "");

    let events = fake.collect_for(Duration::from_secs(3));
    assert!(events.iter().any(is_handshake), "helper verbond niet");
    let acts: Vec<_> = events.iter().filter(|e| is_activity(e)).collect();
    assert!(!acts.is_empty(), "toegelaten status niet verstuurd");
    for a in acts {
        let Event::Activity(a) = a else { unreachable!() };
        assert_eq!(a["details"], "Thinking");
    }
    for e in &events {
        if let Event::Raw(raw) = e {
            assert!(!raw.contains("Bash") && !raw.contains("secret"), "verboden tekst in frame: {raw}");
        }
    }
}

#[test]
fn ping_between_request_and_reply_is_answered_and_not_taken_as_reply() {
    let fake = FakeDiscord::start("pbr");
    fake.ping_before_reply.store(true, std::sync::atomic::Ordering::SeqCst);
    fake.write_status("Working");
    let helper = Helper::start(&fake, "");

    let pong = fake
        .wait_for(T, |e| matches!(e, Event::Pong(_)))
        .unwrap_or_else(|| panic!("geen PONG; helper-stderr:\n{}", helper.stderr()));
    let Event::Pong(body) = pong else { unreachable!() };
    assert_eq!(body, json!({ "between": true }));

    // Blijft verbonden en stuurt een volgende status gewoon door, zonder nieuwe handshake.
    fake.write_status("Thinking");
    let after = fake.collect_for(Duration::from_secs(3));
    assert!(!after.iter().any(is_handshake), "helper verbond opnieuw; stderr:\n{}", helper.stderr());
    assert!(
        after.iter().any(|e| matches!(e, Event::Activity(a) if a["details"] == "Thinking")),
        "tweede status kwam niet aan; stderr:\n{}",
        helper.stderr()
    );
}
