//! Shared drawing helpers: smooth shapes, gas colours and stroke labels.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::theme::{self, Rgb, mix};
use super::{bold, on, put};
use crate::sim::{Cycle, Stroke};

pub(super) type Point = (f64, f64);

/// Paints an area from a function that gives the colour at any point.
///
/// Each cell is split into an upper and a lower pixel, which are close to
/// square, so points are measured in half rows. Every pixel averages a few
/// samples, which keeps edges smooth while things move.
pub(super) fn paint(buf: &mut Buffer, area: Rect, color_at: impl Fn(Point) -> Rgb) {
    const SAMPLES: u16 = 3;
    let pixel = |column: u16, half_row: u16| {
        let mut sum = [0.0; 3];
        for i in 0..SAMPLES * SAMPLES {
            let x = f64::from(column) + (f64::from(i % SAMPLES) + 0.5) / f64::from(SAMPLES);
            let y = f64::from(half_row) + (f64::from(i / SAMPLES) + 0.5) / f64::from(SAMPLES);
            let c = color_at((x, y));
            for (total, channel) in sum.iter_mut().zip([c.0, c.1, c.2]) {
                *total += f64::from(channel);
            }
        }
        let [r, g, b] = sum.map(|v| (v / f64::from(SAMPLES * SAMPLES)).round() as u8);
        (r, g, b)
    };
    for row in 0..area.height {
        for column in 0..area.width {
            let (upper, lower) = (pixel(column, row * 2), pixel(column, row * 2 + 1));
            // A plain space avoids hairlines between rows in flat areas.
            let block = if upper == lower { " " } else { "▀" };
            let style = on(upper).bg(theme::color(lower));
            put(buf, area.x + column, area.y + row, block, style);
        }
    }
}

pub(super) fn distance(a: Point, b: Point) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

pub(super) fn distance_to_line(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    let t = if length == 0.0 {
        0.0
    } else {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0)
    };
    distance(p, (a.0 + t * dx, a.1 + t * dy))
}

/// Colour of the gas in a cylinder or rotary chamber.
pub(super) fn gas_color(cycle: Cycle) -> Rgb {
    let p = cycle.progress;
    match cycle.stroke {
        Stroke::Intake => mix(theme::BACKGROUND, theme::INTAKE, 0.55 + 0.1 * p),
        Stroke::Compression => mix(theme::BACKGROUND, theme::COMPRESSION, 0.35 + 0.6 * p),
        Stroke::Power if cycle.is_firing() => theme::RED,
        Stroke::Power => mix(theme::RED, (74, 24, 17), p),
        Stroke::Exhaust => mix(theme::BACKGROUND, theme::EXHAUST, 0.45 - 0.1 * p),
    }
}

/// Name and colour of a stroke, shortened to fit the given width.
pub(super) fn stroke_label(stroke: Stroke, width: u16) -> (&'static str, Rgb) {
    let ([short, medium, long], color) = match stroke {
        Stroke::Intake => (["INT", "INTAKE", "INTAKE"], theme::INTAKE),
        Stroke::Compression => (["CMP", "COMPRESS", "COMPRESSION"], theme::COMPRESSION),
        Stroke::Power => (["PWR", "POWER", "POWER"], theme::RED),
        Stroke::Exhaust => (["EXH", "EXHAUST", "EXHAUST"], theme::EXHAUST),
    };
    let name = match width {
        0..8 => short,
        8..11 => medium,
        _ => long,
    };
    (name, color)
}

/// Draws a cylinder or rotor number, lit up when it fires. Three cells wide,
/// or four for number 10.
pub(super) fn draw_number(buf: &mut Buffer, x: u16, y: u16, number: u8, firing: bool) {
    let style = if firing {
        bold(theme::CREAM).bg(theme::color(theme::RED))
    } else {
        bold(theme::CREAM)
    };
    put(buf, x, y, &format!(" {number} "), style);
}
