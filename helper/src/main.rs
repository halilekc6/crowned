// crowned-helper: zet de samengevoegde status van alle Claude Code-sessies als Discord Rich Presence.
// Gebruik: crowned-helper <client_id> <datamap> <image_key|"">
// Exitcodes: 0 = geen levende sessies meer, 2 = verkeerde argumenten, 3 = er draait al een helper.
mod frame;
mod ipc;
mod lock;
mod paths;
mod presence;
mod sessions;
mod transport;

use ipc::Conn;
use serde_json::json;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};
use std::{env, process, thread};

/// Zonder levende sessie stopt de helper hierna (Discord wist dan de status).
const DEFAULT_IDLE_MS: u64 = 10_000;

/// `control.json` = {"paused":true|false}. Ontbreekt of kapot: niet gepauzeerd.
fn is_paused(data_dir: &Path) -> bool {
    std::fs::read(data_dir.join("control.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .map_or(false, |v| v["paused"] == true)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        eprintln!("gebruik: crowned-helper <client_id> <datamap> <image_key>");
        process::exit(2);
    }
    let (client_id, data_dir, image_key) = (&args[1], Path::new(&args[2]), args[3].trim());
    let idle_after = Duration::from_millis(
        env::var("CROWNED_IDLE_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_IDLE_MS),
    );
    let pid = process::id();

    // Eén helper per computer. Stil stoppen als een andere de lock heeft; de mod probeert later opnieuw.
    let _lock = match lock::acquire(&data_dir.join("helper.lock")) {
        Ok(Some(f)) => f,
        Ok(None) => process::exit(3),
        Err(_) => process::exit(2),
    };

    let mut conn: Option<Conn> = None;
    let mut last_sent = String::new();
    let mut nonce: u64 = 0;
    let mut idle_since = Instant::now();

    loop {
        // Ouder (Claude Code) weg? Dan zijn we wees geworden: stil stoppen.
        // Windows heeft hier geen std-variant; daar stopt de helper via de idle-regel hieronder.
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

        let merged = sessions::aggregate(&sessions::read_dir(data_dir, SystemTime::now()));
        let Some((details, start_ms)) = merged else {
            if idle_since.elapsed() >= idle_after {
                return; // `conn` valt weg: de socket sluit, Discord wist de status
            }
            thread::sleep(Duration::from_secs(1));
            continue;
        };
        idle_since = Instant::now();

        // Pauze = verbinding sluiten; Discord wist de status meteen. Bij hervatten
        // verbindt de lus hieronder opnieuw en zet hij de samengevoegde status.
        if is_paused(data_dir) {
            conn = None;
            last_sent.clear();
            thread::sleep(Duration::from_secs(1));
            continue;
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

        let key = format!("{details}|{start_ms}");
        if key != last_sent {
            let Some(activity) = presence::build_activity(details, start_ms, image_key) else {
                last_sent = key;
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
                    last_sent = key;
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
