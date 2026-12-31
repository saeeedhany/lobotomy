use crate::theme::look;
use crate::ui::track_color;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;

const SYMBOLS: [&[char]; 6] = [
    &['.', '*', '+', '?', '^', '$', '|', '[', ']', '(', ')', '\\'],
    &['0', '1', 'δ', 'Σ', 'q', 'ε'],
    &['a', 'b', '→', '|', '!', '='],
    &['>', '<', '+', '-', '.', ',', '[', ']'],
    &['>', '<', '^', 'v', '_', '#', '@', ':', '"'],
    &['S', 'K', 'I', '(', ')'],
];

fn noise(x: u64, y: u64) -> u64 {
    let mut n = x
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(y.wrapping_mul(0xC2B2_AE3D_27D4_EB4F));
    n ^= n >> 29;
    n = n.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    n ^ (n >> 32)
}

fn inside(u: f64, v: f64) -> Option<f64> {
    let oval =
        |cx: f64, cy: f64, rx: f64, ry: f64| ((u - cx) / rx).powi(2) + ((v - cy) / ry).powi(2);
    let top = oval(-0.02, -0.22, 0.96, 0.74);
    let front = oval(-0.12, 0.28, 0.56, 0.34);
    let small = oval(0.56, 0.48, 0.36, 0.28);
    let stem = v > 0.4 && v < 1.0 && (u - 0.22 - (v - 0.4) * 0.22).abs() < 0.11;
    if top < 1.0 && v < 0.34 - 0.10 * u {
        let fold =
            (u * 8.0 + (v * 6.0).sin() * 1.7).sin() * (v * 8.5 + (u * 5.0).cos() * 1.5).cos();
        Some(if top > 0.86 { 0.9 } else { fold.abs() })
    } else if front < 1.0 {
        Some((u * 6.0 + v * 15.0).sin().abs())
    } else if small < 1.0 {
        Some((v * 26.0 + u * 5.0).sin().abs())
    } else if stem {
        Some(0.7)
    } else {
        None
    }
}

fn fade(color: Color, amount: f64) -> Color {
    let Color::Rgb(r, g, b) = color else {
        return color;
    };
    let mix = |c: u8| (f64::from(c) * amount).min(255.0) as u8;
    Color::Rgb(mix(r), mix(g), mix(b))
}

fn sign(seed: u64) -> (char, usize) {
    let world = (seed % 6) as usize;
    let set = SYMBOLS[world];
    (set[(seed >> 7) as usize % set.len()], world)
}

fn lonely(buffer: &Buffer, area: Rect, x: u16, y: u16) -> bool {
    let near = x.saturating_sub(3).max(area.x)..(x + 4).min(area.right());
    near.into_iter().all(|x| buffer[(x, y)].symbol() == " ")
}

pub fn dust(buffer: &mut Buffer, area: Rect, tick: u64) {
    let tall = u64::from(area.height) + 6;
    for x in (0..area.width).step_by(3) {
        let seed = noise(u64::from(x), 77);
        if seed.is_multiple_of(3) {
            continue;
        }
        let pace = 9 + (seed >> 8) % 14;
        let place = (tick / pace + (seed >> 20)) % tall;
        let Some(y) = (tall - 1)
            .checked_sub(place)
            .filter(|y| *y < u64::from(area.height))
        else {
            continue;
        };
        let (glyph, _) = sign(noise(seed, (tick / pace + (seed >> 20)) / tall));
        let (x, y) = (area.x + x, area.y + y as u16);
        if lonely(buffer, area, x, y) {
            buffer[(x, y)].set_char(glyph).set_fg(look().edge);
        }
    }
}

pub fn confetti(buffer: &mut Buffer, area: Rect, age: u64) {
    if age > PARTY || area.width == 0 {
        return;
    }
    for n in 0..u64::from(area.width) {
        let seed = noise(n, 4242);
        let wait = (seed >> 10) % 18;
        let Some(time) = age.checked_sub(wait) else {
            continue;
        };
        let speed = 0.35 + ((seed >> 20) % 100) as f64 / 90.0;
        let time = time as f64;
        let y = time * speed + time * time * 0.012;
        let sway = ((time * 0.25) + (seed % 60) as f64).sin() * 1.6;
        let x = ((seed >> 30) % u64::from(area.width)) as f64 + sway;
        if x < 0.0 || x >= f64::from(area.width) || y >= f64::from(area.height) {
            continue;
        }
        let (glyph, world) = sign(seed >> 3);
        let (x, y) = (area.x + x as u16, area.y + y as u16);
        if lonely(buffer, area, x, y) {
            buffer[(x, y)].set_char(glyph).set_fg(track_color(world));
        }
    }
}

pub fn dissolve(buffer: &mut Buffer, area: Rect, age: u64) {
    if age >= FADE {
        return;
    }
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let seed = noise(u64::from(x), u64::from(y));
            if seed % FADE > age {
                let (glyph, world) = sign(seed >> 5);
                let cell = &mut buffer[(x, y)];
                cell.reset();
                cell.set_bg(look().bg);
                if seed.is_multiple_of(5) {
                    cell.set_char(glyph).set_fg(fade(track_color(world), 0.6));
                }
            }
        }
    }
}

pub fn brain(buffer: &mut Buffer, area: Rect, tick: u64, rewired: &[f64; 6]) {
    for y in 0..area.height {
        for x in 0..area.width {
            let u = f64::from(x) / f64::from(area.width.max(2) - 1) * 2.0 - 1.0;
            let v = f64::from(y) / f64::from(area.height.max(2) - 1) * 2.0 - 1.0;
            let Some(depth) = inside(u, v) else { continue };
            if depth < 0.16 {
                continue;
            }
            let seed = noise(u64::from(x), u64::from(y));
            let slow = noise(seed, tick / 14 + seed % 40);
            let world = (seed % 6) as usize;
            let new = ((seed >> 12) % 1000) as f64 / 1000.0 < rewired[world];
            let pulse = 0.82 + 0.18 * (tick as f64 * 0.07 + u * 3.0 + v * 2.0).sin();
            let spark = slow.is_multiple_of(97);
            let (glyph, color) = if new {
                let set = SYMBOLS[world];
                (
                    set[(slow >> 9) as usize % set.len()],
                    fade(track_color(world), 0.55 + 0.45 * depth),
                )
            } else {
                let glyph = match depth {
                    d if d < 0.40 => '░',
                    d if d < 0.75 => '▒',
                    _ => '▓',
                };
                let base = if depth < 0.45 {
                    look().flesh_dark
                } else {
                    look().flesh
                };
                (glyph, fade(base, pulse * (0.6 + 0.4 * depth)))
            };
            let cell = &mut buffer[(area.x + x, area.y + y)];
            cell.set_char(glyph);
            cell.set_fg(if spark { look().text } else { color });
        }
    }
}

const L: [&str; 9] = ["##", "##", "##", "##", "##", "##", "##", "", ""];
const O: [&str; 9] = [
    "", "", " #### ", "##  ##", "##  ##", "##  ##", " #### ", "", "",
];
const B: [&str; 9] = [
    "##    ", "##    ", "##### ", "##  ##", "##  ##", "##  ##", "##### ", "", "",
];
const T: [&str; 9] = [
    "", " ##  ", "#####", " ##  ", " ##  ", " ##  ", "  ###", "", "",
];
const M: [&str; 9] = [
    "",
    "",
    "######### ",
    "##  ##  ##",
    "##  ##  ##",
    "##  ##  ##",
    "##  ##  ##",
    "",
    "",
];
const Y: [&str; 9] = [
    "", "", "##  ##", "##  ##", "##  ##", " #####", "    ##", "#####", "",
];

pub const PARTY: u64 = 60;
pub const FADE: u64 = 7;
pub const LOGO_WIDTH: u16 = 55;
pub const LOGO_HEIGHT: u16 = 4;

pub fn logo(buffer: &mut Buffer, x: u16, y: u16, tick: u64) {
    let letters = [&L, &O, &B, &O, &T, &O, &M, &Y];
    let mut left = x;
    for (at, letter) in letters.iter().enumerate() {
        let width = letter.iter().map(|row| row.len()).max().unwrap_or(0) as u16;
        let cut = at == 3;
        let on = |column: u16, row: usize| {
            let solid = letter
                .get(row)
                .and_then(|line| line.as_bytes().get(column as usize))
                == Some(&b'#');
            let gone = cut && column + 1 >= width - 1 && row <= 3;
            solid && !gone
        };
        for line in 0..LOGO_HEIGHT {
            for column in 0..width {
                let row = line as usize * 2;
                let glyph = match (on(column, row), on(column, row + 1)) {
                    (true, true) => '█',
                    (true, false) => '▀',
                    (false, true) => '▄',
                    (false, false) => continue,
                };
                let shine = (tick as f64 * 0.05 - f64::from(left + column) * 0.12).sin();
                let color = if cut {
                    look().blood
                } else {
                    fade(look().flesh, 0.92 + 0.14 * shine)
                };
                buffer[(left + column, y + line)]
                    .set_char(glyph)
                    .set_fg(color);
            }
        }
        if cut && (tick / 12).is_multiple_of(3) {
            buffer[(left + width, y)].set_char('▝').set_fg(look().blood);
        }
        left += width + 1;
    }
}
