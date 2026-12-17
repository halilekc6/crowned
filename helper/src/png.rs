//! A tiny PNG encoder with no dependencies: 8-bit palette images, compressed with fixed-Huffman
//! DEFLATE and run/row matches (ideal for pixel art: long runs and repeated rows).

const LEN_BASE: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LEN_EXTRA: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289,
    16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];

struct Bits {
    out: Vec<u8>,
    acc: u32,
    n: u32,
}

impl Bits {
    /// Writes `len` bits of `v`, least significant bit first (DEFLATE's bit order for data).
    fn put(&mut self, v: u32, len: u32) {
        self.acc |= v << self.n;
        self.n += len;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }
    /// Writes a Huffman code, most significant bit first.
    fn code(&mut self, code: u32, len: u32) {
        let rev = code.reverse_bits() >> (32 - len);
        self.put(rev, len);
    }
    fn finish(mut self) -> Vec<u8> {
        if self.n > 0 {
            self.out.push(self.acc as u8);
        }
        self.out
    }
}

fn literal(b: &mut Bits, sym: u16) {
    match sym {
        0..=143 => b.code(0x30 + sym as u32, 8),
        144..=255 => b.code(0x190 + (sym as u32 - 144), 9),
        256..=279 => b.code(sym as u32 - 256, 7),
        _ => b.code(0xC0 + (sym as u32 - 280), 8),
    }
}

fn copy(b: &mut Bits, len: usize, dist: usize) {
    let li = LEN_BASE.iter().rposition(|&x| x as usize <= len).unwrap();
    literal(b, 257 + li as u16);
    b.put((len - LEN_BASE[li] as usize) as u32, LEN_EXTRA[li] as u32);
    let di = DIST_BASE.iter().rposition(|&x| x as usize <= dist).unwrap();
    b.code(di as u32, 5);
    b.put((dist - DIST_BASE[di] as usize) as u32, DIST_EXTRA[di] as u32);
}

/// Raw DEFLATE (one fixed-Huffman block), trying a run (distance 1) and the previous row (distance `stride`).
pub fn deflate(data: &[u8], stride: usize) -> Vec<u8> {
    let mut b = Bits { out: Vec::new(), acc: 0, n: 0 };
    b.put(1, 1); // final block
    b.put(1, 2); // fixed Huffman
    let mut i = 0;
    while i < data.len() {
        let mut best = (0usize, 0usize);
        for dist in [1usize, stride] {
            if dist == 0 || dist > i || dist > 32_768 {
                continue;
            }
            let mut l = 0;
            while l < 258 && i + l < data.len() && data[i + l] == data[i + l - dist] {
                l += 1;
            }
            if l > best.0 {
                best = (l, dist);
            }
        }
        if best.0 >= 3 {
            copy(&mut b, best.0, best.1);
            i += best.0;
        } else {
            literal(&mut b, data[i] as u16);
            i += 1;
        }
    }
    literal(&mut b, 256);
    b.finish()
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &x in bytes {
        c ^= x as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in bytes {
        a = (a + x as u32) % 65_521;
        b = (b + a) % 65_521;
    }
    (b << 16) | a
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) {
    out.extend_from_slice(&(body.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(body);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

/// Encodes a palette image: `pixels[y*w+x]` indexes `palette` (RGB). `transparent` marks one index as see-through.
pub fn encode(w: u32, h: u32, pixels: &[u8], palette: &[[u8; 3]], transparent: Option<u8>) -> Vec<u8> {
    assert_eq!(pixels.len(), (w * h) as usize);
    assert!(!palette.is_empty() && palette.len() <= 256);
    let stride = w as usize + 1;
    let mut raw = Vec::with_capacity(stride * h as usize);
    for row in pixels.chunks(w as usize) {
        raw.push(0); // filter: none
        raw.extend_from_slice(row);
    }
    let mut z = vec![0x78, 0x01];
    z.extend(deflate(&raw, stride));
    z.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 3, 0, 0, 0]); // 8-bit, palette, deflate, adaptive filter, no interlace
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"PLTE", &palette.iter().flatten().copied().collect::<Vec<u8>>());
    if let Some(t) = transparent {
        let mut trns = vec![255u8; t as usize + 1];
        trns[t as usize] = 0;
        chunk(&mut out, b"tRNS", &trns);
    }
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A minimal inflater for fixed-Huffman blocks, only to check our own output in tests.
    pub fn inflate_fixed(data: &[u8]) -> Vec<u8> {
        let mut pos = 0usize; // bit position
        let bit = |pos: &mut usize| -> u32 {
            let v = (data[*pos / 8] >> (*pos % 8)) & 1;
            *pos += 1;
            v as u32
        };
        let bits = |pos: &mut usize, n: u32| -> u32 { (0..n).fold(0, |acc, i| acc | (bit(pos) << i)) };
        let code = |pos: &mut usize, n: u32| -> u32 { (0..n).fold(0, |acc, _| (acc << 1) | bit(pos)) };
        assert_eq!(bits(&mut pos, 1), 1);
        assert_eq!(bits(&mut pos, 2), 1);
        let mut out = Vec::new();
        loop {
            let mut c = code(&mut pos, 7);
            let sym = if c <= 0x17 {
                c + 256
            } else {
                c = (c << 1) | bit(&mut pos);
                if (0x30..=0xBF).contains(&c) {
                    c - 0x30
                } else if (0xC0..=0xC7).contains(&c) {
                    c - 0xC0 + 280
                } else {
                    c = (c << 1) | bit(&mut pos);
                    c - 0x190 + 144
                }
            };
            match sym {
                0..=255 => out.push(sym as u8),
                256 => return out,
                _ => {
                    let li = (sym - 257) as usize;
                    let len = LEN_BASE[li] as usize + bits(&mut pos, LEN_EXTRA[li] as u32) as usize;
                    let di = code(&mut pos, 5) as usize;
                    let dist = DIST_BASE[di] as usize + bits(&mut pos, DIST_EXTRA[di] as u32) as usize;
                    for _ in 0..len {
                        out.push(out[out.len() - dist]);
                    }
                }
            }
        }
    }

    #[test]
    fn deflate_round_trips() {
        let mut data: Vec<u8> = (0..5000u32).map(|i| ((i * 7) % 251) as u8).collect();
        data.extend(std::iter::repeat_n(9, 3000));
        data.extend_from_slice(&data.clone()[..700]);
        for stride in [1, 101, 700] {
            assert_eq!(inflate_fixed(&deflate(&data, stride)), data);
        }
        assert_eq!(inflate_fixed(&deflate(&[], 1)), Vec::<u8>::new());
    }

    #[test]
    fn png_structure_and_checksums() {
        let px: Vec<u8> = (0..64u32 * 32).map(|i| (i % 3) as u8).collect();
        let png = encode(64, 32, &px, &[[0, 0, 0], [255, 0, 0], [0, 255, 0]], Some(0));
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        // walk the chunks and check each CRC
        let mut i = 8;
        let mut kinds = Vec::new();
        while i < png.len() {
            let len = u32::from_be_bytes(png[i..i + 4].try_into().unwrap()) as usize;
            let kind = &png[i + 4..i + 8];
            let crc = u32::from_be_bytes(png[i + 8 + len..i + 12 + len].try_into().unwrap());
            assert_eq!(crc, crc32(&png[i + 4..i + 8 + len]));
            if kind == b"IDAT" {
                let body = &png[i + 8..i + 8 + len];
                let raw = inflate_fixed(&body[2..body.len() - 4]);
                assert_eq!(raw.len(), 65 * 32);
                assert_eq!(u32::from_be_bytes(body[body.len() - 4..].try_into().unwrap()), adler32(&raw));
            }
            kinds.push(String::from_utf8_lossy(kind).to_string());
            i += 12 + len;
        }
        assert_eq!(kinds, ["IHDR", "PLTE", "tRNS", "IDAT", "IEND"]);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }
}
