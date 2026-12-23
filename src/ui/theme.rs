//! Colours: a dashboard at night.

use std::collections::HashMap;

use ratatui::buffer::Buffer;
use ratatui::style::Color;

pub type Rgb = (u8, u8, u8);

pub const BACKGROUND: Rgb = (13, 12, 11);
pub const CREAM: Rgb = (236, 226, 200);
pub const MUTED: Rgb = (142, 132, 112);
pub const FAINT: Rgb = (66, 59, 48);
pub const AMBER: Rgb = (255, 176, 32);
pub const RED: Rgb = (255, 59, 40);

pub const TRACK: Rgb = (36, 31, 25);
pub const RED_TRACK: Rgb = (78, 22, 17);

pub const STEEL: Rgb = (196, 186, 164);
pub const ROD: Rgb = (128, 118, 100);
pub const CRANK: Rgb = (74, 67, 55);

pub const INTAKE: Rgb = (74, 134, 156);
pub const COMPRESSION: Rgb = (214, 146, 30);
pub const EXHAUST: Rgb = (128, 117, 104);

pub fn color(c: Rgb) -> Color {
    Color::Rgb(c.0, c.1, c.2)
}

/// Blends two colours: 0 gives `a`, 1 gives `b`.
pub fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let channel = |a: u8, b: u8| (f64::from(a) + (f64::from(b) - f64::from(a)) * t).round() as u8;
    (channel(a.0, b.0), channel(a.1, b.1), channel(a.2, b.2))
}

/// Whether the terminal can show 24-bit colour.
pub fn has_true_color() -> bool {
    if cfg!(windows) {
        return true;
    }
    std::env::var("COLORTERM").is_ok_and(|v| v == "truecolor" || v == "24bit")
}

/// Replaces 24-bit colours with the nearest of the 256 standard ones.
pub fn reduce_to_256(buffer: &mut Buffer) {
    let mut seen = HashMap::new();
    let mut reduce = |c: Color| *seen.entry(c).or_insert_with(|| nearest(c));
    for cell in &mut buffer.content {
        cell.fg = reduce(cell.fg);
        cell.bg = reduce(cell.bg);
    }
}

/// The main colours are matched by eye, because the arithmetic nearest match
/// turns cream pink and warm greys olive.
const MATCHED: [(Rgb, u8); 9] = [
    (BACKGROUND, 232),
    (CREAM, 230),
    (MUTED, 246),
    (FAINT, 239),
    (AMBER, 214),
    (RED, 196),
    (STEEL, 187),
    (INTAKE, 67),
    (EXHAUST, 243),
];

fn nearest(c: Color) -> Color {
    let Color::Rgb(r, g, b) = c else { return c };
    let rgb = (r, g, b);
    if let Some((_, index)) = MATCHED.iter().find(|(from, _)| *from == rgb) {
        return Color::Indexed(*index);
    }
    let wanted = oklab(rgb);
    let index = PALETTE_LAB.with(|palette| {
        (16..=255u8).min_by(|&a, &b| {
            let distance = |i: u8| {
                let lab = palette[usize::from(i) - 16];
                // Hue matters more than brightness on a dark screen.
                0.5 * (lab[0] - wanted[0]).powi(2)
                    + (lab[1] - wanted[1]).powi(2)
                    + (lab[2] - wanted[2]).powi(2)
            };
            distance(a).total_cmp(&distance(b))
        })
    });
    Color::Indexed(index.unwrap_or(16))
}

thread_local! {
    static PALETTE_LAB: Vec<[f64; 3]> = (16..=255u8).map(|i| oklab(palette_color(i))).collect();
}

/// The standard 256-colour palette from index 16: a 6x6x6 cube, then greys.
fn palette_color(index: u8) -> Rgb {
    const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
    if index >= 232 {
        let v = 8 + 10 * (index - 232);
        return (v, v, v);
    }
    let i = usize::from(index - 16);
    (LEVELS[i / 36], LEVELS[i / 6 % 6], LEVELS[i % 6])
}

/// Converts to Oklab, where distances match how different colours look.
fn oklab(c: Rgb) -> [f64; 3] {
    let linear = |v: u8| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (linear(c.0), linear(c.1), linear(c.2));
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_994_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    [
        0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduces_to_standard_colours() {
        assert_eq!(nearest(Color::Rgb(255, 0, 0)), Color::Indexed(196));
        assert_eq!(nearest(color(CREAM)), Color::Indexed(230));
        assert_eq!(nearest(Color::Rgb(128, 128, 128)), Color::Indexed(244));
        assert_eq!(nearest(Color::Reset), Color::Reset);
    }

    #[test]
    fn mixes_colours() {
        assert_eq!(mix((0, 0, 0), (200, 100, 50), 0.5), (100, 50, 25));
    }
}
