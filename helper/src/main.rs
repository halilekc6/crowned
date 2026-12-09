// Leest elke seconde een statusbestand en zet die als Discord Rich Presence.
// Gebruik: discord-presence-helper <client_id> <status.json> <image_key|""> <github_url|"">
mod frame;
mod ipc;
mod paths;
mod presence;
mod transport;

use ipc::Conn;
use serde_json::{json, Value};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{env, fs, process, thread};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 5 {
        eprintln!("gebruik: crowned-helper <client_id> <status.json> <image_key> <genegeerd>");
        process::exit(2);
    }
    let (client_id, status_path) = (&args[1], &args[2]);
    // args[4] (github_url) wordt genegeerd: de knop staat vast in presence.rs. Weg in T2.3.
    let image_key = args[3].trim();
    let pid = process::id();
    let start_ms = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;

    let mut conn: Option<Conn> = None;
    let mut last_sent = String::new();
    let mut nonce: u64 = 0;

    loop {
        // Ouder (Claude Code) weg? Dan zijn we wees geworden: stil stoppen.
        // Windows heeft hier geen std-variant; daar stopt de helper via T2.3 (geen sessies).
        #[cfg(unix)]
        if std::os::unix::process::parent_id() == 1 {
            return;
        }

        // Elke seconde nagaan of Discord de socket niet stil gesloten heeft.
        if let Some(c) = conn.as_mut() {
            if !c.alive() {
                conn = None;
            }
        }

        if conn.is_none() {
            conn = Conn::connect(client_id);
            last_sent.clear(); // na herverbinden status opnieuw sturen
            if conn.is_none() {
                // Discord draait niet: stil opnieuw proberen.
                thread::sleep(Duration::from_secs(5));
                continue;
            }
        }

        let current = fs::read_to_string(status_path).unwrap_or_default();
        if !current.is_empty() && current != last_sent {
            let status: Value = serde_json::from_str(&current).unwrap_or(json!({}));
            let details = status["details"].as_str().unwrap_or("");
            let Some(activity) = presence::build_activity(details, start_ms, image_key) else {
                // Buiten de whitelist: stil negeren.
                last_sent = current;
                thread::sleep(Duration::from_secs(1));
                continue;
            };
            nonce += 1;
            let payload = json!({
                "cmd": "SET_ACTIVITY",
                "args": { "pid": pid, "activity": activity },
                "nonce": format!("{pid}-{nonce}")
            });
            let c = conn.as_mut().unwrap();
            match c.request(&payload) {
                Ok(reply) => {
                    // Nooit het antwoord zelf loggen: alleen ok, of de foutcode.
                    if reply["evt"] == "ERROR" {
                        eprintln!("SET_ACTIVITY fout {}", reply["data"]["code"].as_u64().unwrap_or(0));
                    } else {
                        eprintln!("SET_ACTIVITY ok");
                    }
                    last_sent = current;
                }
                Err(e) => {
                    eprintln!("verbinding verloren ({})", ipc::reason(&e));
                    conn = None;
                    continue;
                }
            }
        }
        thread::sleep(Duration::from_secs(1));
    }
}
