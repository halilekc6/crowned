//! The "Wrapped" card and the crown badges, drawn as pixel art on this computer.
//! PRIVACY: the card only ever gets numbers, a year and a validated model label; it is written
//! to a local file and never uploaded. The user decides whether to post it.
// The badge drawing is only used by the asset generator test (CROWNED_WRITE_ASSETS=1).
#![cfg_attr(not(test), allow(dead_code))]
use crate::{png, presence};
use std::path::{Path, PathBuf};

// Palette indexes.
const BG: u8 = 0;
const GOLD: u8 = 1;
const ORANGE: u8 = 2;
const WHITE: u8 = 3;
const GREY: u8 = 4;
const RED: u8 = 5;
const BLUE: u8 = 6;
const DARK: u8 = 7;
const BROWN: u8 = 8;
const TAN: u8 = 9;
const PURPLE: u8 = 10;
const PANEL: u8 = 11;
const CLEAR: u8 = 12;
const PALETTE: [[u8; 3]; 13] = [
    [20, 16, 42],    // BG: deep night
    [255, 200, 61],  // GOLD
    [255, 128, 41],  // ORANGE
    [245, 245, 250], // WHITE
    [150, 146, 178], // GREY
    [235, 64, 82],   // RED
    [88, 160, 255],  // BLUE
    [12, 10, 26],    // DARK
    [140, 92, 52],   // BROWN
    [222, 186, 140], // TAN
    [92, 62, 170],   // PURPLE
    [34, 28, 66],    // PANEL
    [0, 0, 0],       // CLEAR (transparent in badges)
];

/// 5x7 bitmap font: each row is 5 bits, the high bit is the left pixel.
fn glyph(c: char) -> [u8; 7] {
    match c.to_ascii_uppercase() {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 15],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'J' => [7, 2, 2, 2, 2, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 17, 25, 21, 19, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [31, 2, 4, 2, 1, 17, 14],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 30, 1, 1, 17, 14],
        '6' => [6, 8, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 2, 12],
        '.' => [0, 0, 0, 0, 0, 12, 12],
        ',' => [0, 0, 0, 0, 12, 4, 8],
        ':' => [0, 12, 12, 0, 12, 12, 0],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        '/' => [1, 2, 2, 4, 8, 8, 16],
        '\u{b7}' => [0, 0, 0, 4, 0, 0, 0],
        '\'' => [4, 4, 8, 0, 0, 0, 0],
        '(' => [2, 4, 8, 8, 8, 4, 2],
        ')' => [8, 4, 2, 2, 2, 4, 8],
        '!' => [4, 4, 4, 4, 4, 0, 4],
        '+' => [0, 4, 4, 31, 4, 4, 0],
        _ => [0; 7],
    }
}

/// Punctuation that only uses the middle columns gets a narrow advance, so "4,812" fits a panel.
fn narrow(c: char) -> bool {
    matches!(c, '.' | ',' | ':' | '\'' | '!' | '\u{b7}')
}
fn advance(c: char) -> i64 {
    if narrow(c) { 4 } else { 6 }
}

struct Canvas {
    w: usize,
    h: usize,
    px: Vec<u8>,
}

impl Canvas {
    fn new(w: usize, h: usize, fill: u8) -> Self {
        Canvas { w, h, px: vec![fill; w * h] }
    }
    fn set(&mut self, x: i64, y: i64, c: u8) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.px[y as usize * self.w + x as usize] = c;
        }
    }
    fn rect(&mut self, x: i64, y: i64, w: i64, h: i64, c: u8) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }
    /// Text at pixel scale `s`; returns the width drawn.
    fn text(&mut self, x: i64, y: i64, s: i64, c: u8, text: &str) -> i64 {
        let mut cx = x;
        for ch in text.chars() {
            let g = glyph(ch);
            let shift = if narrow(ch) { s } else { 0 };
            for (row, bits) in g.iter().enumerate() {
                for col in 0..5 {
                    if bits & (16 >> col) != 0 {
                        self.rect(cx - shift + col * s, y + row as i64 * s, s, s, c);
                    }
                }
            }
            cx += advance(ch) * s;
        }
        cx - x
    }
    fn text_width(text: &str, s: i64) -> i64 {
        text.chars().map(|c| advance(c) * s).sum::<i64>() - s
    }
    fn sprite(&mut self, x: i64, y: i64, s: i64, rows: &[&str]) {
        for (ry, row) in rows.iter().enumerate() {
            for (rx, ch) in row.chars().enumerate() {
                if let Some(c) = sprite_color(ch) {
                    self.rect(x + rx as i64 * s, y + ry as i64 * s, s, s, c);
                }
            }
        }
    }
    /// Nearest-neighbour upscale for crisp pixels.
    fn scaled(&self, k: usize) -> Canvas {
        let mut out = Canvas::new(self.w * k, self.h * k, BG);
        for y in 0..out.h {
            for x in 0..out.w {
                out.px[y * out.w + x] = self.px[(y / k) * self.w + x / k];
            }
        }
        out
    }
    fn png(&self, transparent: Option<u8>) -> Vec<u8> {
        png::encode(self.w as u32, self.h as u32, &self.px, &PALETTE, transparent)
    }
}

fn sprite_color(ch: char) -> Option<u8> {
    Some(match ch {
        'Y' => GOLD,
        'O' => ORANGE,
        'W' => WHITE,
        'G' => GREY,
        'R' => RED,
        'B' => BLUE,
        'K' => DARK,
        'N' => BROWN,
        'T' => TAN,
        'P' => PURPLE,
        _ => return None,
    })
}

const CROWN: [&str; 10] = [
    "..Y....YY....Y..",
    "..YY...YY...YY..",
    "..YYY.YYYY.YYY..",
    "..YYYYYYYYYYYY..",
    "..YYYRYYYYBYYY..",
    "..YYYYYYYYYYYY..",
    "..YYYYYYYYYYYY..",
    "..OOOOOOOOOOOO..",
    "..OOOOOOOOOOOO..",
    "................",
];
const FLAME: [&str; 15] = [
    ".......O........",
    "......OO........",
    "......OOO.......",
    ".....OOOO...O...",
    ".....OOOOO.OO...",
    "....OOOOOOOOO...",
    "....OOOYOOOOOO..",
    "...OOOYYYOOOOO..",
    "...OOYYYYYOOOO..",
    "...OOYYWYYYOOO..",
    "...OOYYWWYYYOO..",
    "...OOYYWWWYYOO..",
    "....OOYYWYYOO...",
    ".....OOYYYOO....",
    "......OOOOO.....",
];
const OWL: [&str; 14] = [
    "...N........N...",
    "...NN......NN...",
    "...NNNNNNNNNN...",
    "..NNWWNNNNWWNN..",
    "..NWWYWNNWYWWN..",
    "..NWWKWNNWKWWN..",
    "..NNWWNOONWWNN..",
    "..NNNNNOONNNNN..",
    "..NTTNNNNNNTTN..",
    "..NTTTNNNNTTTN..",
    "...NTTTTTTTTN...",
    "...NNTTTTTTNN...",
    "....NNNNNNNN....",
    ".....O....O.....",
];
const AGENTS: [&str; 13] = [
    "......BBBB......",
    ".....BWBBWB.....",
    ".....BBBBBB.....",
    "......BBBB......",
    "......WWWW......",
    "................",
    "..BBBB....BBBB..",
    ".BWBBWB..BWBBWB.",
    ".BBBBBB..BBBBBB.",
    "..BBBB....BBBB..",
    "..WWWW....WWWW..",
    "................",
    "................",
];
const WATCH: [&str; 15] = [
    "......WWWW......",
    ".......WW.......",
    ".....WWWWWW.....",
    "....WWGGGGWW....",
    "...WWGGGGGGWW...",
    "...WGGGGKGGGW...",
    "..WWGGGGKGGGWW..",
    "..WGGGGGKGGGGW..",
    "..WGGGGGKKKGGW..",
    "..WGGGGGGGGGGW..",
    "..WWGGGGGGGGWW..",
    "...WGGGGGGGGW...",
    "...WWGGGGGGWW...",
    "....WWGGGGWW....",
    ".....WWWWWW.....",
];

/// The badge images Discord loads (fixed files in assets/crowns/), one per kind.
pub const BADGES: [&str; 6] = ["crown", "flame", "owl", "agents", "marathon", "thousand"];

/// A 64x64 round badge with a transparent corner, as Discord shows small images in a circle.
pub fn badge_png(kind: &str) -> Vec<u8> {
    let mut c = Canvas::new(64, 64, CLEAR);
    let ring = match kind {
        "flame" => RED,
        "owl" => PURPLE,
        "agents" => BLUE,
        "marathon" => GREY,
        _ => GOLD,
    };
    for y in 0..64i64 {
        for x in 0..64i64 {
            let d = (x * 2 - 63).pow(2) + (y * 2 - 63).pow(2);
            if d <= 62 * 62 {
                c.set(x, y, ring);
            }
            if d <= 54 * 54 {
                c.set(x, y, BG);
            }
        }
    }
    match kind {
        "flame" => c.sprite(8, 10, 3, &FLAME),
        "owl" => c.sprite(8, 11, 3, &OWL),
        "agents" => c.sprite(8, 13, 3, &AGENTS),
        "marathon" => c.sprite(8, 9, 3, &WATCH),
        "thousand" => {
            let w = Canvas::text_width("1K", 3);
            c.text((64 - w) / 2, (64 - 21) / 2, 3, GOLD, "1K");
        }
        _ => c.sprite(8, 16, 3, &CROWN),
    }
    c.png(Some(CLEAR))
}

/// The 1280x640 social preview for the GitHub repository (and link previews).
pub fn social_png() -> Vec<u8> {
    let (w, h) = (320i64, 160i64);
    let mut c = Canvas::new(w as usize, h as usize, BG);
    for i in 0..30i64 {
        c.set((i * 97 + 13) % w, (i * 53 + 29) % h, if i % 3 == 0 { GREY } else { PANEL });
    }
    c.rect(0, 0, w, 2, GOLD);
    c.rect(0, h - 2, w, 2, GOLD);
    c.rect(0, 0, 2, h, GOLD);
    c.rect(w - 2, 0, 2, h, GOLD);
    c.sprite(18, 14, 3, &CROWN);
    c.text(78, 20, 4, GOLD, "CROWNED");
    c.text(20, 64, 1, WHITE, "FLEX YOUR CLAUDE CODE SESSIONS ON DISCORD.");
    c.text(20, 76, 1, GOLD, "LEAK NOTHING.");
    c.text(20, 92, 1, GREY, "ANIMATED STATUS \u{b7} STREAKS \u{b7} CROWNS \u{b7} WRAPPED");
    let sprites: [&[&str]; 4] = [&FLAME, &OWL, &AGENTS, &WATCH];
    for (i, sp) in sprites.iter().enumerate() {
        c.sprite(20 + i as i64 * 24, 108, 1, sp);
    }
    c.sprite(116, 110, 1, &CROWN);
    c.text(20, 140, 1, WHITE, "GITHUB.COM/HALILEKC6/CROWNED");
    c.scaled(4).png(None)
}

/// What the card shows; every field is validated before it is drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct CardData {
    pub year: u32,
    pub sessions: u64,
    pub prompts: u64,
    pub tools: u64,
    pub agents: u64,
    pub hours: u64,
    pub days: u64,
    pub streak: u64,
    pub longest_min: u64,
    pub crowns: u64,
    pub model: Option<String>,
}

const MAX_N: u64 = 9_999_999;

/// Parses the `card` arguments: year, sessions, prompts, tools, agents, hours, days, streak,
/// longest session minutes, crowns, model label or "-". Anything off: None.
pub fn parse(args: &[String]) -> Option<CardData> {
    if args.len() != 11 {
        return None;
    }
    let n = |i: usize| args[i].parse::<u64>().ok().filter(|v| *v <= MAX_N);
    let year = args[0].parse::<u32>().ok().filter(|y| (2000..=2999).contains(y))?;
    let model = match args[10].as_str() {
        "-" => None,
        m => Some(presence::valid_model(m)?),
    };
    Some(CardData {
        year,
        sessions: n(1)?,
        prompts: n(2)?,
        tools: n(3)?,
        agents: n(4)?,
        hours: n(5)?,
        days: n(6)?.min(366),
        streak: n(7)?.min(999),
        longest_min: n(8)?.min(99 * 60 + 59),
        crowns: n(9)?.min(8),
        model,
    })
}

/// "987", "1,234", "12.3K", "1.2M": never more than 5 characters.
pub fn compact(n: u64) -> String {
    match n {
        0..=9_999 if n >= 1000 => format!("{},{:03}", n / 1000, n % 1000),
        0..=999 => n.to_string(),
        10_000..=99_999 => format!("{}.{}K", n / 1000, (n % 1000) / 100),
        100_000..=999_999 => format!("{}K", n / 1000),
        _ => format!("{}.{}M", n / 1_000_000, (n % 1_000_000) / 100_000),
    }
}

fn duration(min: u64) -> String {
    if min < 60 { format!("{min}M") } else { format!("{}H{:02}", min / 60, min % 60) }
}

/// Draws the 1200x675 card (16:9, good for X, Discord and Reddit).
pub fn card_png(d: &CardData) -> Vec<u8> {
    let (w, h) = (400i64, 225i64);
    let mut c = Canvas::new(w as usize, h as usize, BG);
    // a few fixed stars
    for i in 0..40i64 {
        let (x, y) = ((i * 97 + 13) % w, (i * 53 + 29) % h);
        c.set(x, y, if i % 3 == 0 { GREY } else { PANEL });
    }
    // gold frame
    c.rect(0, 0, w, 2, GOLD);
    c.rect(0, h - 2, w, 2, GOLD);
    c.rect(0, 0, 2, h, GOLD);
    c.rect(w - 2, 0, 2, h, GOLD);

    c.sprite(14, 12, 2, &CROWN);
    c.text(54, 14, 2, GOLD, &format!("MY {} IN CLAUDE CODE", d.year));
    c.text(54, 34, 1, GREY, "WRAPPED BY CROWNED");

    let cells: [(String, &str); 8] = [
        (compact(d.prompts), "PROMPTS"),
        (compact(d.tools), "TOOL CALLS"),
        (compact(d.agents), "SUBAGENTS"),
        (compact(d.sessions), "SESSIONS"),
        (compact(d.hours), "HOURS"),
        (compact(d.days), "ACTIVE DAYS"),
        (compact(d.streak), "DAY STREAK"),
        (duration(d.longest_min), "LONGEST"),
    ];
    for (i, (value, label)) in cells.iter().enumerate() {
        let (col, row) = ((i % 4) as i64, (i / 4) as i64);
        let (x, y) = (12 + col * 95, 54 + row * 60);
        c.rect(x, y, 90, 52, PANEL);
        let vw = Canvas::text_width(value, 3);
        c.text(x + (90 - vw) / 2, y + 9, 3, WHITE, value);
        let lw = Canvas::text_width(label, 1);
        c.text(x + (90 - lw) / 2, y + 38, 1, if i == 6 { ORANGE } else { GREY }, label);
    }

    let mut x = 14;
    if let Some(m) = &d.model {
        x += c.text(x, 182, 1, GREY, "FAVOURITE MODEL ");
        x += c.text(x, 182, 1, WHITE, m);
        x += 18;
    }
    x += c.text(x, 182, 1, GREY, "CROWNS ");
    c.text(x, 182, 1, GOLD, &format!("{}/8", d.crowns));
    for i in 0..d.crowns as i64 {
        c.sprite(250 + i * 18, 178, 1, &CROWN);
    }

    c.text(14, 204, 1, GREY, "GET CROWNED");
    c.text(14 + Canvas::text_width("GET CROWNED ", 1) + 6, 204, 1, WHITE, "GITHUB.COM/HALILEKC6/CROWNED");
    c.scaled(3).png(None)
}

/// Where the card goes: the user's Downloads folder when there is one, else the data directory.
pub fn out_dir(data_dir: &Path) -> PathBuf {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    if let Some(h) = home {
        let dl = Path::new(&h).join("Downloads");
        if dl.is_dir() {
            return dl;
        }
    }
    data_dir.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_only_numbers_and_a_valid_model() {
        let ok = parse(&args(&["2026", "12", "1234", "5000", "40", "13", "55", "3", "125", "5", "Opus 5.5"])).unwrap();
        assert_eq!(ok.prompts, 1234);
        assert_eq!(ok.model.as_deref(), Some("Opus 5.5"));
        assert_eq!(parse(&args(&["2026", "1", "1", "1", "1", "1", "1", "1", "1", "1", "-"])).unwrap().model, None);
        for bad in [
            vec!["2026", "1", "1", "1", "1", "1", "1", "1", "1", "1", "/Users/me/project"],
            vec!["2026", "-1", "1", "1", "1", "1", "1", "1", "1", "1", "-"],
            vec!["1999", "1", "1", "1", "1", "1", "1", "1", "1", "1", "-"],
            vec!["2026", "1", "x", "1", "1", "1", "1", "1", "1", "1", "-"],
            vec!["2026", "1", "99999999", "1", "1", "1", "1", "1", "1", "1", "-"],
            vec!["2026", "1", "1"],
        ] {
            assert!(parse(&args(&bad)).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn compact_numbers_fit_five_characters() {
        for (n, s) in [(0, "0"), (999, "999"), (1234, "1,234"), (9999, "9,999"), (12_345, "12.3K"), (123_456, "123K"), (1_234_567, "1.2M")] {
            assert_eq!(compact(n), s);
        }
        for n in [0, 9, 1234, 99_999, 999_999, 9_999_999] {
            assert!(compact(n).len() <= 5, "{n}");
            assert!(Canvas::text_width(&compact(n), 3) <= 84, "{n} is too wide for a panel");
        }
        assert!(Canvas::text_width("12H05", 3) <= 90);
        assert_eq!(duration(45), "45M");
        assert_eq!(duration(125), "2H05");
    }

    #[test]
    fn every_glyph_used_on_the_card_exists() {
        for ch in "MY IN CLAUDE CODE WRAPPED BY CROWNED PROMPTS TOOL CALLS SUBAGENTS SESSIONS HOURS ACTIVE DAYS STREAK LONGEST FAVOURITE MODEL GET GITHUB.COM/HALILEKC6/0123456789,.KMH".chars() {
            assert!(ch == ' ' || glyph(ch) != [0; 7], "{ch:?}");
        }
    }

    #[test]
    fn card_and_badges_are_valid_pngs() {
        let d = parse(&args(&["2026", "12", "1234", "5000", "40", "13", "55", "3", "125", "8", "Opus 5.5"])).unwrap();
        let png = card_png(&d);
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()), 1200);
        assert_eq!(u32::from_be_bytes(png[20..24].try_into().unwrap()), 675);
        assert!(png.len() < 300_000, "card is {} bytes", png.len());
        let s = social_png();
        assert_eq!(u32::from_be_bytes(s[16..20].try_into().unwrap()), 1280);
        assert_eq!(u32::from_be_bytes(s[20..24].try_into().unwrap()), 640);
        for b in BADGES {
            let p = badge_png(b);
            assert_eq!(u32::from_be_bytes(p[16..20].try_into().unwrap()), 64);
        }
    }

    /// Run with CROWNED_WRITE_ASSETS=1 to (re)draw assets/crowns/*.png and a sample card in docs/.
    #[test]
    fn write_assets_when_asked() {
        if std::env::var_os("CROWNED_WRITE_ASSETS").is_none() {
            return;
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        std::fs::create_dir_all(root.join("assets/crowns")).unwrap();
        for b in BADGES {
            std::fs::write(root.join(format!("assets/crowns/{b}.png")), badge_png(b)).unwrap();
        }
        let d = parse(&args(&["2026", "214", "4812", "31907", "386", "412", "187", "23", "251", "6", "Opus 5.5"])).unwrap();
        std::fs::write(root.join("docs/wrapped-sample.png"), card_png(&d)).unwrap();
        std::fs::write(root.join("docs/social-preview.png"), social_png()).unwrap();
    }
}
