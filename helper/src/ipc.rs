//! Connection to the local Discord client. Platform independent: see transport.rs.
use crate::frame::{self, OP_CLOSE, OP_HANDSHAKE, OP_PING, OP_PONG};
use crate::paths::{candidate_paths, Os};
use crate::transport::{self, Poll, Stream};
use serde_json::{json, Value};
use std::io::{self, Cursor, Read};
use std::time::Duration;

/// The longest we wait for a reply from Discord.
const REPLY_TIMEOUT: Duration = Duration::from_secs(5);

/// Reason for the log: only the kind of error, never contents or paths.
pub fn reason(e: &io::Error) -> String {
    format!("{:?}", e.kind())
}

pub struct Conn {
    sock: Stream,
}

impl Conn {
    /// Tries every candidate path (see paths.rs) and does the handshake on the first one that answers.
    pub fn connect(client_id: &str) -> Option<Conn> {
        for path in candidate_paths(|k| std::env::var(k).ok(), Os::current()) {
            let Ok(sock) = transport::open(&path) else { continue };
            let mut conn = Conn { sock };
            if conn.send(OP_HANDSHAKE, &json!({ "v": 1, "client_id": client_id })).is_err() {
                continue;
            }
            match conn.recv() {
                // The reply contains Discord user info: deliberately not logged.
                Ok(_) => {
                    eprintln!("connected");
                    return Some(conn);
                }
                Err(e) => eprintln!("connection lost (handshake {})", reason(&e)),
            }
        }
        None
    }

    pub fn send(&mut self, op: u32, payload: &Value) -> io::Result<()> {
        frame::write_frame(&mut self.sock, op, payload)
    }

    pub fn recv(&mut self) -> io::Result<(u32, Vec<u8>)> {
        transport::wait_readable(&mut self.sock, REPLY_TIMEOUT)?;
        frame::read_frame(&mut self.sock)
    }

    /// Sends a request and waits for the reply with the same `nonce`.
    /// A PING in between gets a PONG; CLOSE means the connection is gone.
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

    /// Is the connection still alive? Checks without waiting whether Discord sent anything.
    /// EOF or CLOSE = gone; PING is answered with PONG. Contents are never logged.
    pub fn alive(&mut self) -> bool {
        match transport::poll(&mut self.sock) {
            Ok(Poll::Empty) => true, // nothing ready: alive
            Ok(Poll::Eof) => {
                eprintln!("connection lost (EOF)");
                false
            }
            Err(e) => {
                eprintln!("connection lost ({})", reason(&e));
                false
            }
            Ok(Poll::Byte(first)) => {
                // A frame is ready: we already have the first byte, read the rest.
                let read = frame::read_frame(&mut Cursor::new([first]).chain(&mut self.sock));
                let (op, body) = match read {
                    Ok(f) => f,
                    Err(e) => {
                        eprintln!("connection lost ({})", reason(&e));
                        return false;
                    }
                };
                match op {
                    OP_CLOSE => {
                        eprintln!("connection lost (CLOSE)");
                        false
                    }
                    OP_PING => {
                        let pong = serde_json::from_slice(&body).unwrap_or(json!({}));
                        self.send(OP_PONG, &pong).is_ok()
                    }
                    _ => {
                        eprintln!("unexpected frame (op {op})");
                        true
                    }
                }
            }
        }
    }
}
