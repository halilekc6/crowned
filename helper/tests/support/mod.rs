//! Fake Discord for integration tests: a Unix socket that behaves like the Discord client.
#![allow(dead_code)]
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::{fs, thread};

pub const OP_HANDSHAKE: u32 = 0;
pub const OP_FRAME: u32 = 1;
pub const OP_CLOSE: u32 = 2;
pub const OP_PING: u32 = 3;
pub const OP_PONG: u32 = 4;

#[derive(Debug, Clone)]
pub enum Event {
    Handshake(Value),
    Activity(Value),
    Pong(Value),
    /// The helper closed the connection (EOF on our side).
    Closed,
    /// Every raw frame that arrived, as text (for privacy checks).
    Raw(String),
}

fn write_frame(s: &mut UnixStream, op: u32, v: &Value) -> std::io::Result<()> {
    let body = v.to_string().into_bytes();
    let mut b = op.to_le_bytes().to_vec();
    b.extend_from_slice(&(body.len() as u32).to_le_bytes());
    b.extend_from_slice(&body);
    s.write_all(&b)
}

fn read_frame(s: &mut UnixStream) -> std::io::Result<(u32, Vec<u8>)> {
    let mut h = [0u8; 8];
    s.read_exact(&mut h)?;
    let op = u32::from_le_bytes(h[0..4].try_into().unwrap());
    let len = u32::from_le_bytes(h[4..8].try_into().unwrap()) as usize;
    let mut body = vec![0u8; len];
    s.read_exact(&mut body)?;
    Ok((op, body))
}

/// Unique, short directory (Unix socket paths must not be long).
pub fn temp_dir(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("crw-{tag}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

pub struct FakeDiscord {
    pub dir: PathBuf,
    events: Receiver<Event>,
    current: Arc<Mutex<Option<UnixStream>>>,
    /// Send a PING before every SET_ACTIVITY reply (as Discord sometimes does).
    pub ping_before_reply: Arc<AtomicBool>,
    /// Reply to SET_ACTIVITY with a Discord error (evt ERROR, code 4000).
    pub error_reply: Arc<AtomicBool>,
}

impl FakeDiscord {
    pub fn start(tag: &str) -> FakeDiscord {
        let dir = temp_dir(tag);
        let listener = UnixListener::bind(dir.join("discord-ipc-0")).unwrap();
        let (tx, rx) = channel();
        let current = Arc::new(Mutex::new(None));
        let cur = current.clone();
        let ping_before_reply = Arc::new(AtomicBool::new(false));
        let pbr = ping_before_reply.clone();
        let error_reply = Arc::new(AtomicBool::new(false));
        let err = error_reply.clone();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { break };
                *cur.lock().unwrap() = Some(stream.try_clone().unwrap());
                let tx = tx.clone();
                let pbr = pbr.clone();
                let err = err.clone();
                thread::spawn(move || serve(stream, tx, pbr, err));
            }
        });
        FakeDiscord { dir, events: rx, current, ping_before_reply, error_reply }
    }

    /// Waits for the first event that satisfies `pred`; other events are skipped.
    pub fn wait_for(&self, timeout: Duration, pred: impl Fn(&Event) -> bool) -> Option<Event> {
        let end = Instant::now() + timeout;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            match self.events.recv_timeout(left) {
                Ok(e) if pred(&e) => return Some(e),
                Ok(_) => continue,
                Err(RecvTimeoutError::Timeout) | Err(RecvTimeoutError::Disconnected) => return None,
            }
        }
    }

    /// All events that arrive within `d`.
    pub fn collect_for(&self, d: Duration) -> Vec<Event> {
        let end = Instant::now() + d;
        let mut out = Vec::new();
        while let Ok(e) = self.events.recv_timeout(end.saturating_duration_since(Instant::now())) {
            out.push(e);
        }
        out
    }

    pub fn send_close(&self) {
        if let Some(mut s) = self.current.lock().unwrap().take() {
            let _ = write_frame(&mut s, OP_CLOSE, &json!({ "code": 1000, "message": "bye" }));
            let _ = s.shutdown(std::net::Shutdown::Both);
        }
    }

    pub fn drop_connection(&self) {
        if let Some(s) = self.current.lock().unwrap().take() {
            let _ = s.shutdown(std::net::Shutdown::Both);
        }
    }

    pub fn send_ping(&self, payload: &Value) {
        let mut guard = self.current.lock().unwrap();
        let s = guard.as_mut().expect("no connection");
        write_frame(s, OP_PING, payload).unwrap();
    }

    /// The helper's data directory (same directory as the fake socket).
    pub fn data_dir(&self) -> PathBuf {
        self.dir.clone()
    }

    /// Writes `session-<id>.json` the way the mod does.
    pub fn write_session(&self, id: &str, details: &str, started_at: u64) {
        let body = json!({ "details": details, "startedAt": started_at }).to_string();
        fs::write(self.dir.join(format!("session-{id}.json")), body).unwrap();
    }

    /// Writes a session the way the current mod does: with `since` and an optional model.
    pub fn write_session_full(&self, id: &str, details: &str, started_at: u64, since: u64, model: Option<&str>) {
        let mut body = json!({ "details": details, "startedAt": started_at, "since": since });
        if let Some(m) = model {
            body["model"] = json!(m);
        }
        fs::write(self.dir.join(format!("session-{id}.json")), body.to_string()).unwrap();
    }

    /// Like write_session, but the file looks as if it was updated `age_secs` seconds ago.
    pub fn write_session_aged(&self, id: &str, details: &str, started_at: u64, age_secs: u64) {
        self.write_session(id, details, started_at);
        let f = fs::OpenOptions::new().write(true).open(self.dir.join(format!("session-{id}.json"))).unwrap();
        f.set_modified(std::time::SystemTime::now() - Duration::from_secs(age_secs)).unwrap();
    }

    /// Writes `control.json` the way the mod does.
    pub fn write_control(&self, paused: bool) {
        fs::write(self.dir.join("control.json"), json!({ "paused": paused }).to_string()).unwrap();
    }

    /// One session with a fixed start time.
    pub fn write_status(&self, details: &str) {
        self.write_session("main", details, 1000);
    }
}

fn serve(mut s: UnixStream, tx: Sender<Event>, ping_before_reply: Arc<AtomicBool>, error_reply: Arc<AtomicBool>) {
    while let Ok((op, body)) = read_frame(&mut s) {
        let text = String::from_utf8_lossy(&body).into_owned();
        let _ = tx.send(Event::Raw(text));
        let v: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        match op {
            OP_HANDSHAKE => {
                let _ = tx.send(Event::Handshake(v));
                let ready = json!({ "cmd": "DISPATCH", "evt": "READY", "data": { "user": { "username": "testuser" } } });
                let _ = write_frame(&mut s, OP_FRAME, &ready);
            }
            OP_FRAME => {
                let _ = tx.send(Event::Activity(v["args"]["activity"].clone()));
                if ping_before_reply.load(Ordering::SeqCst) {
                    let _ = write_frame(&mut s, OP_PING, &json!({ "between": true }));
                }
                let reply = if error_reply.load(Ordering::SeqCst) {
                    json!({ "cmd": v["cmd"], "evt": "ERROR", "nonce": v["nonce"],
                            "data": { "code": 4000, "message": "secret detail testuser" } })
                } else {
                    json!({ "cmd": v["cmd"], "evt": null, "nonce": v["nonce"], "data": v["args"]["activity"] })
                };
                let _ = write_frame(&mut s, OP_FRAME, &reply);
            }
            OP_PONG => {
                let _ = tx.send(Event::Pong(v));
            }
            _ => {}
        }
    }
    let _ = tx.send(Event::Closed);
}

/// The helper as a child process; stopped as soon as the value goes away (Drop).
pub struct Helper {
    child: Child,
    stderr: Arc<Mutex<String>>,
}

impl Helper {
    pub fn start(fake: &FakeDiscord, image_key: &str) -> Helper {
        Self::start_in(&fake.dir, &fake.data_dir(), image_key)
    }

    /// `tmpdir` is where the fake socket lives, `data_dir` the data directory with session files and lock.
    pub fn start_in(tmpdir: &Path, data_dir: &Path, image_key: &str) -> Helper {
        let mut child = Command::new(env!("CARGO_BIN_EXE_crowned-helper"))
            .args(["123456", data_dir.to_str().unwrap(), image_key])
            // Without live sessions the helper stops quickly in tests.
            .env("CROWNED_IDLE_MS", "2000")
            .env("TMPDIR", tmpdir)
            // Only the fake Discord may be found, never a real one.
            .env_remove("XDG_RUNTIME_DIR")
            .env_remove("TMP")
            .env_remove("TEMP")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let stderr = Arc::new(Mutex::new(String::new()));
        let mut pipe = child.stderr.take().unwrap();
        let sink = stderr.clone();
        thread::spawn(move || {
            let mut buf = [0u8; 1024];
            while let Ok(n) = pipe.read(&mut buf) {
                if n == 0 {
                    break;
                }
                sink.lock().unwrap().push_str(&String::from_utf8_lossy(&buf[..n]));
            }
        });
        Helper { child, stderr }
    }

    pub fn stderr(&self) -> String {
        self.stderr.lock().unwrap().clone()
    }

    pub fn try_wait(&mut self) -> Option<std::process::ExitStatus> {
        self.child.try_wait().unwrap()
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub fn is_activity(e: &Event) -> bool {
    matches!(e, Event::Activity(_))
}

pub fn is_handshake(e: &Event) -> bool {
    matches!(e, Event::Handshake(_))
}
