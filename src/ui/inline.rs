//! Inline engines: upright cylinders with moving pistons.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::theme::{self, Rgb, mix};
use super::{bold, on, put};
use crate::sim::{Cycle, Sim, Stroke};

/// Rows below the cylinders that hold the crankshaft.
const CRANK_ROWS: u16 = 3;
/// Crankshaft centre below the cylinder and crank throw, in half rows.
const SHAFT_DEPTH: f64 = 3.0;
const THROW: f64 = 2.0;
/// Vertical positions are counted in eighths of a row, using these blocks.
const LOWER_BLOCKS: [&str; 9] = [" ", "▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
/// Piston height and the gap above it at the top of its travel, in eighths.
const PISTON: i32 = 11;
const CLEARANCE: i32 = 3;

pub fn draw(buf: &mut Buffer, area: Rect, sim: &Sim, cylinders: u8) {
    let count = u16::from(cylinders);
    // Each cylinder is an odd number of cells wide so the rod can be centred.
    let width = (((area.width + 1) / count).saturating_sub(1)).min(11);
    let width = if width.is_multiple_of(2) {
        width - 1
    } else {
        width
    };
    let total = count * (width + 1) - 1;
    let left = area.x + (area.width - total) / 2;

    // The crankshaft runs behind every cylinder.
    let shaft_y = area.bottom() - CRANK_ROWS;
    let shaft = "━".repeat(total as usize);
    put(buf, left, shaft_y, &shaft, on(theme::CRANK));

    for i in 0..count {
        let bay = Rect::new(left + i * (width + 1), area.y, width, area.height);
        draw_cylinder(buf, bay, i + 1, sim.cylinder(i as u8 + 1));
    }
}

fn draw_cylinder(buf: &mut Buffer, bay: Rect, number: u16, cycle: Cycle) {
    let firing = cycle.is_firing();
    let gas = gas_color(cycle);
    let centre = bay.x + bay.width / 2;
    let right = bay.right() - 1;
    let wall = if firing { theme::RED } else { theme::MUTED };

    // Head: intake valve on the left, cylinder number, exhaust valve on the
    // right. The number lights up when the spark plug fires.
    let head = bay.y;
    let bar = "─".repeat(bay.width as usize - 2);
    put(buf, bay.x, head, &format!("┌{bar}┐"), on(wall));
    if cycle.stroke == Stroke::Intake {
        put(buf, bay.x + 1, head, "▼", on(theme::INTAKE));
    }
    if cycle.stroke == Stroke::Exhaust {
        put(buf, right - 1, head, "▲", on(theme::EXHAUST));
    }
    let plate = if firing {
        bold(theme::CREAM).bg(theme::color(theme::RED))
    } else {
        bold(theme::CREAM)
    };
    put(buf, centre - 1, head, &format!(" {number} "), plate);

    // Bore, gas and piston.
    let top = head + 1;
    let label = bay.bottom() - 1;
    let crank_top = label - CRANK_ROWS;
    let rows = crank_top - top;
    let travel = i32::from(rows) * 8 - PISTON - CLEARANCE;
    let crown = CLEARANCE + (cycle.piston() * f64::from(travel)).round() as i32;
    let skirt = crown + PISTON;

    draw_crank(buf, bay, top, crank_top, skirt, cycle);

    for row in 0..rows {
        let y = top + row;
        put(buf, bay.x, y, "│", on(wall));
        put(buf, right, y, "│", on(wall));
        let start = i32::from(row) * 8;
        for x in bay.x + 1..right {
            if start + 8 <= crown {
                put(buf, x, y, " ", on(gas).bg(theme::color(gas)));
            } else if start < crown {
                let block = LOWER_BLOCKS[(start + 8 - crown) as usize];
                put(buf, x, y, block, on(theme::STEEL).bg(theme::color(gas)));
            } else if start + 8 <= skirt {
                put(buf, x, y, "█", on(theme::STEEL));
            } else if start < skirt {
                // The rod joins the piston here, so its cell is filled in.
                let below = if x == centre {
                    theme::ROD
                } else {
                    theme::BACKGROUND
                };
                let block = LOWER_BLOCKS[(start + 8 - skirt) as usize];
                put(buf, x, y, block, on(below).bg(theme::color(theme::STEEL)));
            }
        }
    }

    // Stroke label.
    let (name, color) = match cycle.stroke {
        Stroke::Intake => ("INTAKE", theme::INTAKE),
        Stroke::Compression if bay.width >= 11 => ("COMPRESSION", theme::COMPRESSION),
        Stroke::Compression => ("COMPRESS", theme::COMPRESSION),
        Stroke::Power => ("POWER", theme::RED),
        Stroke::Exhaust => ("EXHAUST", theme::EXHAUST),
    };
    let x = bay.x + (bay.width.saturating_sub(name.len() as u16)) / 2;
    put(buf, x, label, name, bold(color));
}

/// Draws the connecting rod and crank throw below the piston.
///
/// Each cell is split into an upper and a lower pixel, which are close to
/// square. Shapes are blended at the edges so that they turn smoothly.
fn draw_crank(buf: &mut Buffer, bay: Rect, top: u16, crank_top: u16, skirt: i32, cycle: Cycle) {
    let angle = cycle.since_firing.to_radians();
    let shaft = (
        f64::from(bay.width - 2) / 2.0,
        f64::from(crank_top - top) * 2.0 + SHAFT_DEPTH,
    );
    let up = (angle.sin(), -angle.cos());
    let pin = (shaft.0 + THROW * up.0, shaft.1 + THROW * up.1);
    let wrist = (shaft.0, f64::from(skirt) / 4.0);

    let color_at = |x: f64, y: f64| {
        let from_shaft = (x - shaft.0, y - shaft.1);
        let counterweight = from_shaft.0.hypot(from_shaft.1) < 2.7
            && from_shaft.0 * up.0 + from_shaft.1 * up.1 < 0.3;
        if (x - pin.0).hypot(y - pin.1) < 0.75 {
            Some(theme::AMBER)
        } else if distance_to_line((x, y), wrist, pin) < 0.5 {
            Some(theme::ROD)
        } else if counterweight || distance_to_line((x, y), shaft, pin) < 0.8 {
            Some(theme::CRANK)
        } else {
            None
        }
    };
    let pixel = |column: u16, half_row: u16| {
        const SAMPLES: u16 = 4;
        let mut sum = [0.0; 3];
        for i in 0..SAMPLES * SAMPLES {
            let x = f64::from(column) + (f64::from(i % SAMPLES) + 0.5) / f64::from(SAMPLES);
            let y = f64::from(half_row) + (f64::from(i / SAMPLES) + 0.5) / f64::from(SAMPLES);
            let c = color_at(x, y).unwrap_or(theme::BACKGROUND);
            for (total, channel) in sum.iter_mut().zip([c.0, c.1, c.2]) {
                *total += f64::from(channel);
            }
        }
        let [r, g, b] = sum.map(|v| (v / f64::from(SAMPLES * SAMPLES)).round() as u8);
        (r, g, b)
    };

    for row in 0..crank_top + CRANK_ROWS - top {
        for column in 0..bay.width - 2 {
            let (upper, lower) = (pixel(column, row * 2), pixel(column, row * 2 + 1));
            let style = on(upper).bg(theme::color(lower));
            put(buf, bay.x + 1 + column, top + row, "▀", style);
        }
    }
}

fn distance_to_line(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    let t = if length == 0.0 {
        0.0
    } else {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0)
    };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// Colour of the gas above the piston.
fn gas_color(cycle: Cycle) -> Rgb {
    let p = cycle.progress;
    match cycle.stroke {
        Stroke::Intake => mix(theme::BACKGROUND, theme::INTAKE, 0.55 + 0.1 * p),
        Stroke::Compression => mix(theme::BACKGROUND, theme::COMPRESSION, 0.35 + 0.6 * p),
        Stroke::Power if cycle.is_firing() => theme::RED,
        Stroke::Power => mix(theme::RED, (74, 24, 17), p),
        Stroke::Exhaust => mix(theme::BACKGROUND, theme::EXHAUST, 0.45 - 0.1 * p),
    }
}
