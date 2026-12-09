//! Verbinding met de lokale Discord-client (Unix-socket).
use crate::frame::{self, OP_CLOSE, OP_HANDSHAKE, OP_PING, OP_PONG};
use serde_json::{json, Value};
use std::io::{self, Cursor, Read};
use std::os::unix::net::UnixStream;
use std::time::Duration;

/// Reden voor in de log: alleen het soort fout, nooit inhoud of paden.
pub fn reason(e: &io::Error) -> String {
    format!("{:?}", e.kind())
}

pub struct Conn {
    sock: UnixStream,
}

impl Conn {
    /// Probeert $TMPDIR/discord-ipc-0 t.e.m. 9 en doet de handshake.
    pub fn connect(client_id: &str) -> Option<Conn> {
        let tmp = std::env::var("TMPDIR").unwrap_or_else(|_| "/tmp".into());
        let tmp = tmp.trim_end_matches('/');
        for i in 0..10 {
            let path = format!("{tmp}/discord-ipc-{i}");
            let Ok(sock) = UnixStream::connect(&path) else { continue };
            sock.set_read_timeout(Some(Duration::from_secs(5))).ok();
            let mut conn = Conn { sock };
            if conn.send(OP_HANDSHAKE, &json!({ "v": 1, "client_id": client_id })).is_err() {
                continue;
            }
            match conn.recv() {
                // Het antwoord bevat Discord-gebruikersinfo: bewust niet loggen.
                Ok(_) => {
                    eprintln!("verbonden");
                    return Some(conn);
                }
                Err(e) => eprintln!("verbinding verloren (handshake {})", reason(&e)),
            }
        }
        None
    }

    pub fn send(&mut self, op: u32, payload: &Value) -> io::Result<()> {
        frame::write_frame(&mut self.sock, op, payload)
    }

    pub fn recv(&mut self) -> io::Result<(u32, Vec<u8>)> {
        frame::read_frame(&mut self.sock)
    }

    /// Stuurt een verzoek en wacht op het antwoord met dezelfde `nonce`.
    /// Een PING ertussen krijgt een PONG; CLOSE betekent dat de verbinding weg is.
    pub fn request(&mut self, payload: &Value) -> io::Result<Value> {
        let nonce = payload["nonce"].clone();
        self.send(frame::OP_FRAME, payload)?;
        loop {
            let (op, body) = self.recv()?;
            match op {
                OP_PING => {
                    let pong = serde_json::from_slice(&body).unwrap_or(json!({}));
                    self.send(OP_PONG, &pong)?;
                }
                OP_CLOSE => {
                    return Err(io::Error::new(io::ErrorKind::ConnectionAborted, "CLOSE"));
                }
                frame::OP_FRAME => {
                    let reply: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
                    if reply["nonce"] == nonce {
                        return Ok(reply);
                    }
                }
                _ => {}
            }
        }
    }

    /// Leeft de verbinding nog? Kijkt zonder te wachten of Discord iets stuurde.
    /// EOF of CLOSE = weg; PING wordt met PONG beantwoord. Inhoud wordt nooit gelogd.
    pub fn alive(&mut self) -> bool {
        let mut first = [0u8; 1];
        if self.sock.set_nonblocking(true).is_err() {
            return false;
        }
        let peeked = self.sock.read(&mut first);
        if self.sock.set_nonblocking(false).is_err() {
            return false;
        }
        match peeked {
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => true, // niets klaar: leeft
            Ok(0) => {
                eprintln!("verbinding verloren (EOF)");
                false
            }
            Err(e) => {
                eprintln!("verbinding verloren ({})", reason(&e));
                false
            }
            Ok(_) => {
                // Een frame staat klaar: de eerste byte hebben we al, lees de rest.
                let read = frame::read_frame(&mut Cursor::new(first).chain(&mut self.sock));
                let (op, body) = match read {
                    Ok(f) => f,
                    Err(e) => {
                        eprintln!("verbinding verloren ({})", reason(&e));
                        return false;
                    }
                };
                match op {
                    OP_CLOSE => {
                        eprintln!("verbinding verloren (CLOSE)");
                        false
                    }
                    OP_PING => {
                        let pong = serde_json::from_slice(&body).unwrap_or(json!({}));
                        self.send(OP_PONG, &pong).is_ok()
                    }
                    _ => {
                        eprintln!("onverwacht frame (op {op})");
                        true
                    }
                }
            }
        }
    }
}
