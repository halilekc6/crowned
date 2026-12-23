//! crowned's own pixel mascot: a chunky robot with a crown, one 8-frame animation per status.
//! Drawn on a 32x32 grid and scaled up 10x into assets/presence/<status>.gif.
//! Run `CROWNED_WRITE_MASCOT=<dir> cargo test mascot` to draw the GIFs and a contact sheet into <dir>.
use crate::{gif, png};

const W: i32 = 32;
const FRAMES: usize = 8;
const SCALE: usize = 10;

const BG: u8 = 0;
const PURPLE: u8 = 1;
const DPURPLE: u8 = 2;
const SCREEN: u8 = 3;
const TEAL: u8 = 4;
const PINK: u8 = 5;
const LIGHT: u8 = 6;
const GOLD: u8 = 7;
const DGOLD: u8 = 8;
const WHITE: u8 = 9;
const GREY: u8 = 10;
const DGREY: u8 = 11;
const BLUE: u8 = 12;
const GREEN: u8 = 13;
const ORANGE: u8 = 14;
const RED: u8 = 15;

pub const PALETTE: [[u8; 3]; 16] = [
    [17, 19, 31],    // BG
    [123, 108, 246], // PURPLE
    [75, 59, 189],   // DPURPLE
    [13, 14, 26],    // SCREEN
    [111, 227, 200], // TEAL
    [184, 96, 138],  // PINK
    [232, 230, 255], // LIGHT
    [233, 190, 85],  // GOLD
    [196, 140, 46],  // DGOLD
    [255, 255, 255], // WHITE
    [122, 127, 154], // GREY
    [43, 46, 69],    // DGREY
    [79, 140, 255],  // BLUE
    [87, 194, 106],  // GREEN
    [255, 138, 61],  // ORANGE
    [255, 93, 108],  // RED
];

/// Every status the presence can show, with its file name.
pub const STATUSES: [&str; 11] =
    ["started", "thinking", "waiting", "writing", "reading", "running", "web", "agents", "planning", "skill", "tools"];

struct Px(Vec<u8>);

impl Px {
    fn new() -> Self {
        Px(vec![BG; (W * W) as usize])
    }
    fn set(&mut self, x: i32, y: i32, c: u8) {
        if (0..W).contains(&x) && (0..W).contains(&y) {
            self.0[(y * W + x) as usize] = c;
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }
    fn art(&mut self, x: i32, y: i32, rows: &[&str]) {
        for (j, row) in rows.iter().enumerate() {
            for (i, ch) in row.chars().enumerate() {
                if let Some(c) = color(ch) {
                    self.set(x + i as i32, y + j as i32, c);
                }
            }
        }
    }
    fn scaled(&self, k: usize) -> Vec<u8> {
        let n = W as usize * k;
        let mut out = vec![BG; n * n];
        for y in 0..n {
            for x in 0..n {
                out[y * n + x] = self.0[(y / k) * W as usize + x / k];
            }
        }
        out
    }
}

fn color(ch: char) -> Option<u8> {
    Some(match ch {
        'P' => PURPLE,
        'D' => DPURPLE,
        'S' => SCREEN,
        'T' => TEAL,
        'K' => PINK,
        'L' => LIGHT,
        'Y' => GOLD,
        'y' => DGOLD,
        'W' => WHITE,
        'G' => GREY,
        'g' => DGREY,
        'B' => BLUE,
        'N' => GREEN,
        'O' => ORANGE,
        'R' => RED,
        _ => return None,
    })
}

#[derive(Clone, Copy)]
enum Eyes {
    Look(i32, i32),
    Blink,
    Happy,
}

/// The mascot: head with ears, a screen face, buttons and a crown. `dy` bobs the whole robot.
fn robot(p: &mut Px, dy: i32, eyes: Eyes, crown_dy: i32, shine: bool) {
    p.rect(6, 13 + dy, 2, 6, DPURPLE);
    p.rect(24, 13 + dy, 2, 6, DPURPLE);
    p.rect(9, 9 + dy, 14, 1, PURPLE);
    p.rect(8, 10 + dy, 16, 13, PURPLE);
    p.rect(9, 23 + dy, 14, 1, PURPLE);
    p.rect(9, 22 + dy, 14, 1, DPURPLE); // chin shade
    p.rect(11, 12 + dy, 10, 8, SCREEN);
    p.rect(13, 21 + dy, 2, 1, LIGHT);
    p.rect(16, 21 + dy, 3, 1, LIGHT);
    match eyes {
        Eyes::Look(dx, ey) => {
            for ex in [13, 17] {
                p.rect(ex + dx, 14 + dy + ey, 2, 2, TEAL);
                p.rect(ex + dx, 16 + dy + ey, 2, 1, PINK);
            }
            p.rect(15 + dx, 17 + dy + ey, 2, 1, TEAL);
        }
        Eyes::Blink => {
            for ex in [13, 17] {
                p.rect(ex, 15 + dy, 2, 1, TEAL);
                p.rect(ex, 16 + dy, 2, 1, PINK);
            }
            p.rect(15, 17 + dy, 2, 1, TEAL);
        }
        Eyes::Happy => {
            for ex in [13, 17] {
                p.set(ex, 15 + dy, TEAL);
                p.set(ex + 1, 14 + dy, TEAL);
                p.set(ex + 2, 15 + dy, TEAL);
                p.rect(ex, 16 + dy, 2, 1, PINK);
            }
            p.rect(14, 17 + dy, 4, 1, TEAL);
            p.rect(15, 18 + dy, 2, 1, TEAL);
        }
    }
    let cy = 4 + dy + crown_dy;
    let gold = if shine { WHITE } else { GOLD };
    for x in [11, 15, 19] {
        p.rect(x, cy, 2, 2, gold);
    }
    p.rect(11, cy + 2, 10, 2, gold);
    p.rect(11, cy + 4, 10, 1, DGOLD);
    p.rect(15, cy + 2, 2, 2, TEAL);
}

fn sparkle(p: &mut Px, x: i32, y: i32, big: bool) {
    p.set(x, y, WHITE);
    if big {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            p.set(x + dx, y + dy, GOLD);
        }
    }
}

const BOB: [i32; FRAMES] = [0, 0, 0, 1, 1, 1, 0, 0];

/// One frame (0..8) of a status animation.
fn frame(status: &str, f: usize) -> Px {
    let mut p = Px::new();
    let fi = f as i32;
    match status {
        "started" => {
            // the crown drops onto the head, then sparkles
            let crown_dy = [-5, -3, -1, 0, 0, 0, 0, 0][f];
            let eyes = if f < 3 { Eyes::Blink } else { Eyes::Happy };
            robot(&mut p, 0, eyes, crown_dy, f == 3);
            if f >= 3 {
                let s = [(8, 3), (24, 2), (5, 8), (27, 7)];
                sparkle(&mut p, s[f % 4].0, s[f % 4].1, true);
                sparkle(&mut p, s[(f + 2) % 4].0, s[(f + 2) % 4].1, false);
            }
        }
        "thinking" => {
            robot(&mut p, BOB[f], Eyes::Look(1, -1), 0, false);
            let dots = (f / 2) % 4;
            for i in 0..dots as i32 {
                p.rect(23 + i * 3, 2, 2, 2, WHITE);
            }
        }
        "waiting" => {
            let eyes = match f {
                3 => Eyes::Blink,
                4 | 5 => Eyes::Look(-1, 0),
                6 | 7 => Eyes::Look(1, 0),
                _ => Eyes::Look(0, 0),
            };
            robot(&mut p, BOB[f], eyes, 0, false);
        }
        "writing" => {
            robot(&mut p, [0, 0, 1, 0, 0, 1, 0, 0][f], Eyes::Look(0, 1), 0, false);
            p.rect(6, 25, 20, 6, DGREY);
            for row in [26, 28] {
                for x in (7..25).step_by(2) {
                    p.set(x, row, GREY);
                }
            }
            p.rect(11, 30, 10, 1, GREY); // space bar
            let lit = [(9, 26), (15, 28), (21, 26), (13, 26), (19, 28), (7, 28), (17, 26), (23, 28)][f];
            p.set(lit.0, lit.1, WHITE);
        }
        "reading" => {
            let cx = [11, 13, 15, 17, 19, 17, 15, 13][f];
            let eyes = Eyes::Look(if cx < 15 { -1 } else if cx > 15 { 1 } else { 0 }, 0);
            robot(&mut p, 0, eyes, 0, false);
            let cy = 15;
            for dx in -1..=1 {
                p.set(cx + dx, cy - 2, WHITE);
                p.set(cx + dx, cy + 2, WHITE);
            }
            for dy in -1..=1 {
                p.set(cx - 2, cy + dy, WHITE);
                p.set(cx + 2, cy + dy, WHITE);
            }
            for i in 0..4 {
                p.set(cx + 2 + i, cy + 2 + i, DGOLD);
            }
        }
        "running" => {
            robot(&mut p, 0, Eyes::Look(0, 1), 0, false);
            p.rect(7, 25, 18, 7, DGREY);
            p.rect(8, 26, 16, 5, SCREEN);
            p.art(9, 27, &["T..", ".T.", "T.."]);
            let len = (f as i32).min(6);
            p.rect(13, 28, len, 1, GREY);
            if f % 2 == 0 {
                p.rect(13 + len, 27, 1, 3, WHITE);
            }
        }
        "web" => {
            robot(&mut p, BOB[f], Eyes::Look(1, -1), 0, false);
            let (cx, cy) = (27, 5);
            for y in -4..=4i32 {
                for x in -4..=4i32 {
                    if x * x + y * y <= 17 {
                        let land = (x + fi + 9).rem_euclid(6) < 2 && y.abs() < 4;
                        p.set(cx + x, cy + y, if land { GREEN } else { BLUE });
                    }
                }
            }
            p.set(cx - 2, cy - 2, WHITE);
        }
        "agents" => {
            robot(&mut p, 0, if f % 4 < 2 { Eyes::Happy } else { Eyes::Look(0, 1) }, 0, false);
            let mini = ["..YY..", "PPPPPP", "PTSSTP", "PSSSSP", "PPPPPP"];
            let pop = [4, 2, 0, 0, 0, 0, 2, 4];
            p.art(1, 26 + pop[f], &mini);
            p.art(25, 26 + pop[(f + 4) % FRAMES], &mini);
        }
        "planning" => {
            robot(&mut p, 0, Eyes::Look(0, 1), 0, false);
            p.rect(8, 25, 16, 7, LIGHT);
            for (i, row) in [26, 28, 30].iter().enumerate() {
                p.rect(9, *row, 2, 1, GREY);
                p.rect(12, *row, 10, 1, GREY);
                if f >= 2 + i * 2 {
                    p.rect(9, *row, 2, 1, GREEN);
                    p.rect(12, *row, 10, 1, DGREY);
                }
            }
        }
        "skill" => {
            robot(&mut p, BOB[f], Eyes::Happy, 0, f % 4 == 0);
            let s = [(4, 6), (27, 4), (3, 22), (28, 20), (5, 29), (26, 28)];
            sparkle(&mut p, s[f % 6].0, s[f % 6].1, true);
            sparkle(&mut p, s[(f + 3) % 6].0, s[(f + 3) % 6].1, true);
            sparkle(&mut p, s[(f + 1) % 6].0, s[(f + 1) % 6].1, false);
        }
        _ => {
            // tools: a wrench turning beside the head
            robot(&mut p, BOB[f], Eyes::Look(1, -1), 0, false);
            let a = ["G.G...", "GGG...", ".G....", "..G...", "...G..", "....GG"];
            let b = ["......", "G...G.", "GGGGG.", "G...G.", "......", "......"];
            p.art(25, 1, if (f / 2) % 2 == 0 { &a } else { &b });
            if f % 4 == 1 {
                p.set(24, 0, ORANGE);
                p.set(31, 6, RED);
            }
        }
    }
    p
}

/// The animated GIF for one status, 320x320.
pub fn status_gif(status: &str) -> Vec<u8> {
    let frames: Vec<Vec<u8>> = (0..FRAMES).map(|f| frame(status, f).scaled(SCALE)).collect();
    let n = (W as usize * SCALE) as u16;
    gif::encode(n, n, &PALETTE, &frames, 15)
}

/// All statuses (rows) and frames (columns) side by side, for checking by eye.
pub fn contact_sheet(k: usize) -> Vec<u8> {
    let cell = W as usize * k + 8;
    let (w, h) = (cell * FRAMES + 8, cell * STATUSES.len() + 8);
    let mut px = vec![DGREY; w * h];
    for (r, s) in STATUSES.iter().enumerate() {
        for f in 0..FRAMES {
            let img = frame(s, f).scaled(k);
            let n = W as usize * k;
            for y in 0..n {
                for x in 0..n {
                    px[(8 + r * cell + y) * w + 8 + f * cell + x] = img[y * n + x];
                }
            }
        }
    }
    png::encode(w as u32, h as u32, &px, &PALETTE, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_status_animates_and_decodes() {
        for s in STATUSES {
            let frames: Vec<Vec<u8>> = (0..FRAMES).map(|f| frame(s, f).0).collect();
            assert!(frames.windows(2).any(|w| w[0] != w[1]), "{s} does not move");
            let g = status_gif(s);
            assert_eq!(&g[..6], b"GIF89a");
            assert!(g.len() < 200_000, "{s}.gif is {} bytes", g.len());
        }
    }

    #[test]
    fn matches_the_statuses_the_helper_shows() {
        // crate::presence maps each allowed `details` to one of these file names
        for d in crate::presence::ALLOWED_DETAILS {
            let a = crate::presence::build_activity(d, 1, None, crate::presence::DEFAULT_IMAGE_KEY, None).unwrap();
            let url = a["assets"]["large_image"].as_str().unwrap().to_string();
            let name = url.rsplit('/').next().unwrap().trim_end_matches(crate::presence::IMAGE_SUFFIX);
            assert!(STATUSES.contains(&name), "{name}");
        }
    }

    #[test]
    fn write_mascot_when_asked() {
        let Some(dir) = std::env::var_os("CROWNED_WRITE_MASCOT") else { return };
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        for s in STATUSES {
            std::fs::write(dir.join(format!("{s}.gif")), status_gif(s)).unwrap();
        }
        std::fs::write(dir.join("mascot-sheet.png"), contact_sheet(4)).unwrap();
    }
}
