//! Inline engines: upright cylinders with moving pistons.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::shapes::{Point, distance_to_line, draw_number, gas_color, paint, stroke_label};
use super::theme;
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
        draw_cylinder(buf, bay, i as u8 + 1, sim.cylinder(i as u8 + 1));
    }
}

fn draw_cylinder(buf: &mut Buffer, bay: Rect, number: u8, cycle: Cycle) {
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
    draw_number(buf, centre - 1, head, number, firing);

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
    let (name, color) = stroke_label(cycle.stroke, bay.width);
    let x = bay.x + (bay.width.saturating_sub(name.len() as u16)) / 2;
    put(buf, x, label, name, bold(color));
}

/// Draws the connecting rod and crank throw below the piston.
fn draw_crank(buf: &mut Buffer, bay: Rect, top: u16, crank_top: u16, skirt: i32, cycle: Cycle) {
    let angle = cycle.since_firing.to_radians();
    let shaft = (
        f64::from(bay.width - 2) / 2.0,
        f64::from(crank_top - top) * 2.0 + SHAFT_DEPTH,
    );
    let up = (angle.sin(), -angle.cos());
    let throw = THROW.min(f64::from(bay.width - 2) / 2.0 - 0.5);
    let pin = (shaft.0 + throw * up.0, shaft.1 + throw * up.1);
    let wrist = (shaft.0, f64::from(skirt) / 4.0);

    let area = Rect::new(bay.x + 1, top, bay.width - 2, crank_top + CRANK_ROWS - top);
    paint(buf, area, |p: Point| {
        let from_shaft = (p.0 - shaft.0, p.1 - shaft.1);
        let counterweight = from_shaft.0.hypot(from_shaft.1) < 2.7
            && from_shaft.0 * up.0 + from_shaft.1 * up.1 < 0.3;
        if (p.0 - pin.0).hypot(p.1 - pin.1) < 0.75 {
            theme::AMBER
        } else if distance_to_line(p, wrist, pin) < 0.5 {
            theme::ROD
        } else if counterweight || distance_to_line(p, shaft, pin) < 0.8 {
            theme::CRANK
        } else {
            theme::BACKGROUND
        }
    });
}
