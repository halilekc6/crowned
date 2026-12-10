#![cfg(unix)]
//! Pause: `control.json` with {"paused":true} closes the connection, false reconnects.
mod support;

use std::time::Duration;
use support::*;

const T: Duration = Duration::from_secs(6);

#[test]
fn pause_closes_the_socket_and_resume_reconnects() {
    let fake = FakeDiscord::start("pause");
    fake.write_status("Working");
    let _helper = Helper::start(&fake, "");
    fake.wait_for(T, is_activity).expect("first activity");

    fake.write_control(true);
    fake.wait_for(Duration::from_secs(2), |e| matches!(e, Event::Closed)).expect("socket stayed open after pause");

    // While paused, no new connection is made.
    assert!(fake.wait_for(Duration::from_secs(7), is_handshake).is_none(), "connected during pause");

    fake.write_control(false);
    fake.wait_for(T, is_handshake).expect("no new handshake after resume");
    fake.wait_for(T, is_activity).expect("no SET_ACTIVITY after resume");
}
