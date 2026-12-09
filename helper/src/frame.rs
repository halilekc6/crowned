//! Discord IPC-framing: opcode (u32 LE) + lengte (u32 LE) + JSON-body.
use serde_json::Value;
use std::io::{self, Read, Write};

pub const OP_HANDSHAKE: u32 = 0;
pub const OP_FRAME: u32 = 1;
pub const OP_CLOSE: u32 = 2;
pub const OP_PING: u32 = 3;
pub const OP_PONG: u32 = 4;

/// Grootste body die we aanvaarden; beschermt tegen een kapotte of vijandige socket.
pub const MAX_FRAME_LEN: usize = 64 * 1024;

/// Zet een opcode en JSON om in de bytes van één frame.
pub fn encode(op: u32, payload: &Value) -> Vec<u8> {
    let body = payload.to_string().into_bytes();
    let mut buf = Vec::with_capacity(8 + body.len());
    buf.extend_from_slice(&op.to_le_bytes());
    buf.extend_from_slice(&(body.len() as u32).to_le_bytes());
    buf.extend_from_slice(&body);
    buf
}

pub fn write_frame<W: Write>(w: &mut W, op: u32, payload: &Value) -> io::Result<()> {
    w.write_all(&encode(op, payload))
}

/// Leest één volledig frame: (opcode, body-bytes).
pub fn read_frame<R: Read>(r: &mut R) -> io::Result<(u32, Vec<u8>)> {
    let mut header = [0u8; 8];
    r.read_exact(&mut header)?;
    let op = u32::from_le_bytes(header[0..4].try_into().unwrap());
    let len = u32::from_le_bytes(header[4..8].try_into().unwrap()) as usize;
    if len > MAX_FRAME_LEN {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "frame te groot"));
    }
    let mut body = vec![0u8; len];
    r.read_exact(&mut body)?;
    Ok((op, body))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Cursor;

    #[test]
    fn roundtrip_all_opcodes() {
        for op in [OP_HANDSHAKE, OP_FRAME, OP_CLOSE, OP_PING, OP_PONG] {
            let payload = json!({ "op": op, "x": [1, 2, 3] });
            let bytes = encode(op, &payload);
            let (got_op, body) = read_frame(&mut Cursor::new(bytes)).unwrap();
            assert_eq!(got_op, op);
            assert_eq!(serde_json::from_slice::<serde_json::Value>(&body).unwrap(), payload);
        }
    }

    #[test]
    fn header_is_little_endian_opcode_then_length() {
        let bytes = encode(OP_FRAME, &json!({}));
        assert_eq!(&bytes[0..4], &1u32.to_le_bytes());
        assert_eq!(&bytes[4..8], &2u32.to_le_bytes()); // "{}"
        assert_eq!(&bytes[8..], b"{}");
    }

    #[test]
    fn empty_body() {
        let mut raw = Vec::new();
        raw.extend_from_slice(&OP_PING.to_le_bytes());
        raw.extend_from_slice(&0u32.to_le_bytes());
        let (op, body) = read_frame(&mut Cursor::new(raw)).unwrap();
        assert_eq!(op, OP_PING);
        assert!(body.is_empty());
    }

    #[test]
    fn utf8_body() {
        let payload = json!({ "t": "é" });
        let (_, body) = read_frame(&mut Cursor::new(encode(OP_FRAME, &payload))).unwrap();
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&body).unwrap()["t"], "é");
    }

    #[test]
    fn rejects_oversized_frame() {
        let mut raw = Vec::new();
        raw.extend_from_slice(&OP_FRAME.to_le_bytes());
        raw.extend_from_slice(&((MAX_FRAME_LEN as u32) + 1).to_le_bytes());
        assert!(read_frame(&mut Cursor::new(raw)).is_err());
    }

    #[test]
    fn truncated_frame_is_error() {
        let mut bytes = encode(OP_FRAME, &json!({ "a": 1 }));
        bytes.truncate(bytes.len() - 1);
        assert!(read_frame(&mut Cursor::new(bytes)).is_err());
    }
}
