#![cfg(unix)]
//! Pauze: `control.json` met {"paused":true} sluit de verbinding, false verbindt opnieuw.
mod support;

use std::time::Duration;
use support::*;

const T: Duration = Duration::from_secs(6);

#[test]
fn pause_closes_the_socket_and_resume_reconnects() {
    let fake = FakeDiscord::start("pause");
    fake.write_status("Working");
    let _helper = Helper::start(&fake, "");
    fake.wait_for(T, is_activity).expect("eerste activity");

    fake.write_control(true);
    fake.wait_for(Duration::from_secs(2), |e| matches!(e, Event::Closed)).expect("socket bleef open na pauze");

    // Zolang de pauze duurt, komt er geen nieuwe verbinding.
    assert!(fake.wait_for(Duration::from_secs(7), is_handshake).is_none(), "verbond tijdens pauze");

    fake.write_control(false);
    fake.wait_for(T, is_handshake).expect("geen nieuwe handshake na hervatten");
    fake.wait_for(T, is_activity).expect("geen SET_ACTIVITY na hervatten");
}
