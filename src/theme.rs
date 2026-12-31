use ratatui::style::Color;
use std::cell::Cell;

pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub bg: Color,
    pub card: Color,
    pub raised: Color,
    pub edge: Color,
    pub dim: Color,
    pub text: Color,
    pub ink: Color,
    pub good: Color,
    pub good_dark: Color,
    pub gold: Color,
    pub flesh: Color,
    pub flesh_dark: Color,
    pub blood: Color,
    pub tracks: [Color; 6],
}

const fn hex(value: u32) -> Color {
    Color::Rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

const fn rgb(names: [&'static str; 3], base: [u32; 7], signs: [u32; 6], tracks: [u32; 6]) -> Theme {
    Theme {
        id: names[0],
        name: names[1],
        note: names[2],
        bg: hex(base[0]),
        card: hex(base[1]),
        raised: hex(base[2]),
        edge: hex(base[3]),
        dim: hex(base[4]),
        text: hex(base[5]),
        ink: hex(base[6]),
        good: hex(signs[0]),
        good_dark: hex(signs[1]),
        gold: hex(signs[2]),
        flesh: hex(signs[3]),
        flesh_dark: hex(signs[4]),
        blood: hex(signs[5]),
        tracks: [
            hex(tracks[0]),
            hex(tracks[1]),
            hex(tracks[2]),
            hex(tracks[3]),
            hex(tracks[4]),
            hex(tracks[5]),
        ],
    }
}

pub static THEMES: [Theme; 10] = [
    rgb(
        ["flesh", "Flesh", "fresh from the operating table"],
        [
            0x110e18, 0x1a1625, 0x2e2742, 0x4a3f64, 0x9288ac, 0xe8e2f4, 0x110e18,
        ],
        [0x7ee8a2, 0x56c482, 0xffd166, 0xff8cb4, 0xb04e7c, 0xff5868],
        [0xff8cb4, 0x7cd5f5, 0xffd166, 0xff9668, 0x7ee8a2, 0xbc9aff],
    ),
    rgb(
        ["phosphor", "Phosphor", "a monitor from 1983, still warm"],
        [
            0x030a05, 0x07140b, 0x10301b, 0x1f5a33, 0x4fa56e, 0xb8ffcf, 0x030a05,
        ],
        [0x5dff95, 0x38c86a, 0xe6ff6b, 0x4dff88, 0x1f8a48, 0xff7a5c],
        [0x4dff88, 0x6bffd0, 0xd4ff5c, 0xa8ff60, 0x5dffb4, 0x9dffa0],
    ),
    rgb(
        ["candle", "Candle", "surgery before electricity"],
        [
            0x120a02, 0x1b1005, 0x3a2409, 0x6b4512, 0xb98a4a, 0xffdfa8, 0x120a02,
        ],
        [0xd8e06a, 0xa8b040, 0xffc247, 0xff9f2e, 0xa55d10, 0xff5a36],
        [0xffb347, 0xffd98a, 0xffe14d, 0xff8a3c, 0xd8c75a, 0xffb08a],
    ),
    rgb(
        ["paper", "Paper", "a clean white coat"],
        [
            0xf5f0e6, 0xfffaf0, 0xe8dfcd, 0xc2b59b, 0x746a58, 0x2b2620, 0xfffaf0,
        ],
        [0x2a7343, 0x24633a, 0x95600a, 0xb8326a, 0xd98aa8, 0xc22f2f],
        [0xb8326a, 0x1f6f9c, 0x8f6205, 0xb8501c, 0x2f7d4a, 0x6f4bb3],
    ),
    rgb(
        ["gruvbox", "Gruvbox", "warm, brown, reliable"],
        [
            0x1d2021, 0x282828, 0x3c3836, 0x665c54, 0xa89984, 0xebdbb2, 0x1d2021,
        ],
        [0xb8bb26, 0x98971a, 0xfabd2f, 0xfe8019, 0xaf5a12, 0xfb4934],
        [0xfb4934, 0x83a598, 0xfabd2f, 0xfe8019, 0xb8bb26, 0xd3869b],
    ),
    rgb(
        ["nord", "Nord", "frozen tissue"],
        [
            0x2e3440, 0x353c4a, 0x434c5e, 0x5e6a82, 0xa3aec2, 0xeceff4, 0x2e3440,
        ],
        [0xa3be8c, 0x8aa872, 0xebcb8b, 0x88c0d0, 0x5e81ac, 0xe5808a],
        [0xd99aa5, 0x88c0d0, 0xebcb8b, 0xe0987f, 0xa3be8c, 0xc3a0bf],
    ),
    rgb(
        ["tokyo", "Tokyo Night", "neon, after midnight"],
        [
            0x16161e, 0x1d1e2a, 0x2f334d, 0x414868, 0x8089b3, 0xc8d3f5, 0x16161e,
        ],
        [0x9ece6a, 0x73a945, 0xe0af68, 0xbb9af7, 0x7256a8, 0xf7768e],
        [0xf7768e, 0x7dcfff, 0xe0af68, 0xff9e64, 0x9ece6a, 0xbb9af7],
    ),
    rgb(
        ["catppuccin", "Catppuccin", "soft enough to sleep on"],
        [
            0x181825, 0x1e1e2e, 0x313244, 0x585b70, 0x9399b2, 0xcdd6f4, 0x11111b,
        ],
        [0xa6e3a1, 0x7cc07a, 0xf9e2af, 0xf5c2e7, 0xa9759b, 0xf38ba8],
        [0xf5c2e7, 0x89dceb, 0xf9e2af, 0xfab387, 0xa6e3a1, 0xcba6f7],
    ),
    rgb(
        ["rose", "Rose Pine", "flowers next to the bed"],
        [
            0x191724, 0x1f1d2e, 0x312e48, 0x524f67, 0x908caa, 0xe0def4, 0x191724,
        ],
        [0x9ccfd8, 0x6fb0bb, 0xf6c177, 0xebbcba, 0xa27a78, 0xeb6f92],
        [0xebbcba, 0x9ccfd8, 0xf6c177, 0xeb9a7a, 0x7fc8a9, 0xc4a7e7],
    ),
    Theme {
        id: "terminal",
        name: "Terminal",
        note: "the colors you already chose",
        bg: Color::Reset,
        card: Color::Reset,
        raised: Color::Black,
        edge: Color::DarkGray,
        dim: Color::Gray,
        text: Color::Reset,
        ink: Color::Indexed(16),
        good: Color::LightGreen,
        good_dark: Color::Green,
        gold: Color::LightYellow,
        flesh: Color::LightMagenta,
        flesh_dark: Color::Magenta,
        blood: Color::LightRed,
        tracks: [
            Color::LightMagenta,
            Color::LightCyan,
            Color::LightYellow,
            Color::LightRed,
            Color::LightGreen,
            Color::LightBlue,
        ],
    },
];

thread_local! {
    static NOW: Cell<usize> = const { Cell::new(0) };
}

pub fn look() -> &'static Theme {
    &THEMES[NOW.get()]
}

pub fn wear(at: usize) {
    NOW.set(at % THEMES.len());
}

pub fn worn() -> usize {
    NOW.get()
}

pub fn find(id: &str) -> usize {
    THEMES.iter().position(|t| t.id == id).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(color: Color) -> Option<f64> {
        let Color::Rgb(r, g, b) = color else {
            return None;
        };
        let line = |c: u8| {
            let c = f64::from(c) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        Some(0.2126 * line(r) + 0.7152 * line(g) + 0.0722 * line(b))
    }

    fn contrast(a: Color, b: Color) -> f64 {
        let (Some(a), Some(b)) = (light(a), light(b)) else {
            return 21.0;
        };
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn every_theme_can_be_read() {
        let mut trouble = Vec::new();
        for theme in &THEMES {
            let mut check = |what: &str, a: Color, b: Color, least: f64| {
                let got = contrast(a, b);
                if got < least {
                    trouble.push(format!("{} {what}: {got:.2} < {least}", theme.name));
                }
            };
            for ground in [theme.bg, theme.card] {
                check("text", theme.text, ground, 7.0);
                check("dim", theme.dim, ground, 4.5);
                check("gold", theme.gold, ground, 4.5);
                check("good", theme.good, ground, 4.5);
                check("blood", theme.blood, ground, 4.0);
                check("edge", theme.edge, ground, 1.6);
                for color in theme.tracks {
                    check("world", color, ground, 4.0);
                }
            }
            check("selected", theme.text, theme.raised, 6.0);
            check("code", theme.gold, theme.raised, 3.8);
            for color in [theme.good, theme.good_dark, theme.gold, theme.blood] {
                check("chip", theme.ink, color, 4.0);
            }
        }
        assert!(trouble.is_empty(), "\n{}", trouble.join("\n"));
    }
}
