//! A tiny animated-GIF encoder (16-color palette, LZW), used to draw the mascot animations
//! in assets/presence/. Only built for tests: the shipped helper never writes GIFs.
use std::collections::HashMap;

struct Bits {
    out: Vec<u8>,
    acc: u32,
    n: u32,
}

impl Bits {
    fn put(&mut self, v: u16, len: u32) {
        self.acc |= (v as u32) << self.n;
        self.n += len;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }
    fn finish(mut self) -> Vec<u8> {
        if self.n > 0 {
            self.out.push(self.acc as u8);
        }
        self.out
    }
}

/// GIF-flavoured LZW with a variable code size, starting at `min + 1` bits.
pub fn lzw(data: &[u8], min: u32) -> Vec<u8> {
    let clear: u16 = 1 << min;
    let eoi = clear + 1;
    let mut b = Bits { out: Vec::new(), acc: 0, n: 0 };
    let mut size = min + 1;
    let mut next = eoi + 1;
    let mut dict: HashMap<(u16, u8), u16> = HashMap::new();
    b.put(clear, size);
    let Some((&first, rest)) = data.split_first() else {
        b.put(eoi, size);
        return b.finish();
    };
    let mut prefix = first as u16;
    for &px in rest {
        if let Some(&code) = dict.get(&(prefix, px)) {
            prefix = code;
            continue;
        }
        b.put(prefix, size);
        if next < 4096 {
            dict.insert((prefix, px), next);
            // The decoder adds this entry one code later; it widens when its next code reaches 2^size.
            if next == (1 << size) && size < 12 {
                size += 1;
            }
            next += 1;
        } else {
            b.put(clear, size);
            dict.clear();
            size = min + 1;
            next = eoi + 1;
        }
        prefix = px as u16;
    }
    b.put(prefix, size);
    b.put(eoi, size);
    b.finish()
}

/// An endlessly looping GIF: every frame is a full `w`x`h` image of palette indexes.
pub fn encode(w: u16, h: u16, palette: &[[u8; 3]; 16], frames: &[Vec<u8>], delay_cs: u16) -> Vec<u8> {
    let mut out = b"GIF89a".to_vec();
    out.extend_from_slice(&w.to_le_bytes());
    out.extend_from_slice(&h.to_le_bytes());
    out.extend_from_slice(&[0xF3, 0, 0]); // global color table, 16 colors
    for c in palette {
        out.extend_from_slice(c);
    }
    out.extend_from_slice(b"\x21\xFF\x0BNETSCAPE2.0\x03\x01\x00\x00\x00"); // loop forever
    for f in frames {
        assert_eq!(f.len(), w as usize * h as usize);
        out.extend_from_slice(&[0x21, 0xF9, 0x04, 0x04]); // graphic control: keep the frame
        out.extend_from_slice(&delay_cs.to_le_bytes());
        out.extend_from_slice(&[0, 0]);
        out.push(0x2C);
        out.extend_from_slice(&[0, 0, 0, 0]);
        out.extend_from_slice(&w.to_le_bytes());
        out.extend_from_slice(&h.to_le_bytes());
        out.push(0);
        out.push(4); // LZW minimum code size for 16 colors
        for block in lzw(f, 4).chunks(255) {
            out.push(block.len() as u8);
            out.extend_from_slice(block);
        }
        out.push(0);
    }
    out.push(0x3B);
    out
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A plain GIF LZW decoder, only to check our encoder.
    pub fn unlzw(data: &[u8], min: u32) -> Vec<u8> {
        let clear = 1usize << min;
        let eoi = clear + 1;
        let mut pos = 0usize;
        let mut read = |size: u32| -> usize {
            let mut v = 0usize;
            for i in 0..size {
                let bit = (data[pos / 8] >> (pos % 8)) & 1;
                v |= (bit as usize) << i;
                pos += 1;
            }
            v
        };
        let reset = || -> Vec<Vec<u8>> { (0..clear).map(|i| vec![i as u8]).chain([vec![], vec![]]).collect() };
        let mut dict = reset();
        let mut size = min + 1;
        let mut prev: Option<Vec<u8>> = None;
        let mut out = Vec::new();
        loop {
            let code = read(size);
            if code == clear {
                dict = reset();
                size = min + 1;
                prev = None;
                continue;
            }
            if code == eoi {
                return out;
            }
            let entry = if code < dict.len() {
                dict[code].clone()
            } else {
                let p = prev.clone().unwrap();
                let mut e = p.clone();
                e.push(p[0]);
                e
            };
            out.extend_from_slice(&entry);
            if let Some(p) = prev {
                if dict.len() < 4096 {
                    let mut e = p;
                    e.push(entry[0]);
                    dict.push(e);
                    if dict.len() == (1 << size) && size < 12 {
                        size += 1;
                    }
                }
            }
            prev = Some(entry);
        }
    }

    #[test]
    fn lzw_round_trips_including_a_full_dictionary() {
        let mut seed = 7u32;
        let noisy: Vec<u8> = (0..60_000)
            .map(|_| {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                ((seed >> 16) % 16) as u8
            })
            .collect();
        let flat = vec![3u8; 20_000];
        let mixed: Vec<u8> = (0..30_000u32).map(|i| ((i / 37) % 16) as u8).collect();
        for data in [noisy, flat, mixed, vec![5], vec![]] {
            assert_eq!(unlzw(&lzw(&data, 4), 4), data);
        }
    }

    #[test]
    fn gif_has_header_loop_and_trailer() {
        let pal = [[0u8; 3]; 16];
        let g = encode(2, 2, &pal, &[vec![0, 1, 2, 3], vec![3, 2, 1, 0]], 10);
        assert_eq!(&g[..6], b"GIF89a");
        assert!(g.windows(11).any(|w| w == b"NETSCAPE2.0"));
        assert_eq!(*g.last().unwrap(), 0x3B);
    }
}
