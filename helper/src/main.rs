// Spike: leest elke seconde een statusbestand en zet die als Discord Rich Presence.
// Gebruik: discord-presence-helper <client_id> <status.json>
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{env, fs, process, thread};

const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;

/// De enige teksten die ooit als `details` naar Discord mogen.
const ALLOWED_DETAILS: [&str; 4] = ["Session started", "Thinking", "Working", "Waiting for you"];
/// `state` is altijd deze vaste tekst; hij komt nooit uit het statusbestand.
const STATE: &str = "Claude Code";

/// Eén frame = opcode (u32 LE) + lengte (u32 LE) + JSON-bytes.
fn send(sock: &mut UnixStream, op: u32, payload: &Value) -> std::io::Result<()> {
    let body = payload.to_string().into_bytes();
    let mut buf = Vec::with_capacity(8 + body.len());
    buf.extend_from_slice(&op.to_le_bytes());
    buf.extend_from_slice(&(body.len() as u32).to_le_bytes());
    buf.extend_from_slice(&body);
    sock.write_all(&buf)
}

fn recv(sock: &mut UnixStream) -> std::io::Result<(u32, String)> {
    let mut header = [0u8; 8];
    sock.read_exact(&mut header)?;
    let op = u32::from_le_bytes(header[0..4].try_into().unwrap());
    let len = u32::from_le_bytes(header[4..8].try_into().unwrap()) as usize;
    let mut body = vec![0u8; len];
    sock.read_exact(&mut body)?;
    Ok((op, String::from_utf8_lossy(&body).into_owned()))
}

const OP_CLOSE: u32 = 2;
const OP_PING: u32 = 3;
const OP_PONG: u32 = 4;

/// Leeft de verbinding nog? Kijkt zonder te wachten of Discord iets stuurde.
/// EOF of CLOSE = weg; PING wordt met PONG beantwoord. Inhoud wordt nooit gelogd.
fn alive(sock: &mut UnixStream) -> bool {
    let mut first = [0u8; 1];
    if sock.set_nonblocking(true).is_err() {
        return false;
    }
    let peeked = sock.read(&mut first);
    if sock.set_nonblocking(false).is_err() {
        return false;
    }
    match peeked {
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => true, // niets klaar: leeft
        Ok(0) => {
            eprintln!("verbinding verloren: Discord sloot de socket (EOF)");
            false
        }
        Err(e) => {
            eprintln!("verbinding verloren: {e}");
            false
        }
        Ok(_) => {
            // Een frame staat klaar: lees de rest van de header en de body.
            let mut header = [0u8; 8];
            header[0] = first[0];
            if sock.read_exact(&mut header[1..]).is_err() {
                return false;
            }
            let op = u32::from_le_bytes(header[0..4].try_into().unwrap());
            let len = u32::from_le_bytes(header[4..8].try_into().unwrap()) as usize;
            let mut body = vec![0u8; len];
            if sock.read_exact(&mut body).is_err() {
                return false;
            }
            match op {
                OP_CLOSE => {
                    eprintln!("verbinding verloren: Discord stuurde CLOSE");
                    false
                }
                OP_PING => {
                    let pong = serde_json::from_slice(&body).unwrap_or(json!({}));
                    send(sock, OP_PONG, &pong).is_ok()
                }
                _ => {
                    eprintln!("onverwacht frame genegeerd (op {op})");
                    true
                }
            }
        }
    }
}

/// Probeert $TMPDIR/discord-ipc-0 t.e.m. 9 en doet de handshake.
fn connect(client_id: &str) -> Option<UnixStream> {
    let tmp = env::var("TMPDIR").unwrap_or_else(|_| "/tmp".into());
    let tmp = tmp.trim_end_matches('/');
    for i in 0..10 {
        let path = format!("{tmp}/discord-ipc-{i}");
        let Ok(mut sock) = UnixStream::connect(&path) else { continue };
        sock.set_read_timeout(Some(Duration::from_secs(5))).ok();
        if send(&mut sock, OP_HANDSHAKE, &json!({ "v": 1, "client_id": client_id })).is_err() {
            continue;
        }
        match recv(&mut sock) {
            // Het antwoord bevat Discord-gebruikersinfo: bewust niet loggen.
            Ok(_) => {
                eprintln!("verbonden");
                return Some(sock);
            }
            Err(e) => eprintln!("handshake op {path} faalde: {e}"),
        }
    }
    None
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 5 {
        eprintln!("gebruik: {} <client_id> <status.json> <image_key|\"\"> <github_url|\"\">", args[0]);
        process::exit(2);
    }
    let (client_id, status_path) = (&args[1], &args[2]);
    let (image_key, github_url) = (args[3].trim(), args[4].trim());
    let pid = process::id();
    let start_ms = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;

    let mut sock: Option<UnixStream> = None;
    let mut last_sent = String::new();
    let mut nonce: u64 = 0;

    loop {
        // Ouder (Claude Code) weg? Dan zijn we wees geworden: stoppen.
        if std::os::unix::process::parent_id() == 1 {
            eprintln!("ouderproces is weg, stop");
            return;
        }

        // Elke seconde nagaan of Discord de socket niet stil gesloten heeft.
        if let Some(s) = sock.as_mut() {
            if !alive(s) {
                sock = None;
            }
        }

        if sock.is_none() {
            sock = connect(client_id);
            last_sent.clear(); // na herverbinden status opnieuw sturen
            if sock.is_none() {
                eprintln!("Discord niet gevonden, opnieuw over 5 s");
                thread::sleep(Duration::from_secs(5));
                continue;
            }
        }

        let current = fs::read_to_string(status_path).unwrap_or_default();
        if !current.is_empty() && current != last_sent {
            let status: Value = serde_json::from_str(&current).unwrap_or(json!({}));
            // PRIVACY: tweede slot. Alleen een tekst uit de whitelist gaat naar Discord;
            // al het andere in het bestand wordt genegeerd.
            let Some(details) = status["details"]
                .as_str()
                .and_then(|d| ALLOWED_DETAILS.iter().find(|a| **a == d).copied())
            else {
                eprintln!("onbekende status genegeerd");
                last_sent = current;
                thread::sleep(Duration::from_secs(1));
                continue;
            };
            nonce += 1;
            let mut activity = json!({
                "details": details,
                "state": STATE,
                "timestamps": { "start": start_ms }
            });
            // Attributie: alleen meesturen wat ingevuld is, anders weigert Discord de activity.
            if !image_key.is_empty() {
                activity["assets"] = json!({ "large_image": image_key, "large_text": "Made by Halil" });
            }
            if github_url.starts_with("https://") {
                activity["buttons"] = json!([{ "label": "Made by Halil", "url": github_url }]);
            }
            let frame = json!({
                "cmd": "SET_ACTIVITY",
                "args": { "pid": pid, "activity": activity },
                "nonce": format!("{pid}-{nonce}")
            });
            let s = sock.as_mut().unwrap();
            match send(s, OP_FRAME, &frame).and_then(|_| recv(s)) {
                Ok((_, reply)) => {
                    eprintln!("SET_ACTIVITY ok: {reply}");
                    last_sent = current;
                }
                Err(e) => {
                    eprintln!("verbinding verloren: {e}");
                    sock = None;
                    continue;
                }
            }
        }
        thread::sleep(Duration::from_secs(1));
    }
}
