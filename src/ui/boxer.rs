//! Boxer engines, seen from above: cylinders lie flat on both sides of the
//! crankshaft, and facing pistons move in and out together.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::shapes::{
    Point, distance, distance_to_line, draw_number, gas_color, paint, stroke_label,
};
use super::theme;
use super::{bold, put};
use crate::sim::{Cycle, Sim};

const WALL: f64 = 0.8;
const PISTON: f64 = 3.0;
const CLEARANCE: f64 = 1.0;

pub fn draw(buf: &mut Buffer, area: Rect, sim: &Sim, cylinders: u8) {
    let pairs = u16::from(cylinders / 2);
    let pitch = area.height / pairs;
    // Leave an empty row between the pairs when there is room for one.
    let rows = if pitch > 3 { pitch - 1 } else { pitch };
    let margin = if area.width >= 56 { 10 } else { 4 };
    let top = area.y + (area.height - (pitch * pairs - (pitch - rows))) / 2;

    for i in 0..pairs {
        let y = top + i * pitch;
        let bores = Rect::new(area.x + margin, y, area.width - 2 * margin, rows);
        // Subaru puts the odd cylinders on the right and the even on the left.
        let right = i as u8 * 2 + 1;
        let left = right + 1;
        draw_pair(buf, bores, sim.cylinder(left), sim.cylinder(right));

        let label_y = y + (rows - 2) / 2;
        for (number, on_left) in [(left, true), (right, false)] {
            let cycle = sim.cylinder(number);
            let (name, color) = stroke_label(cycle.stroke, margin - 1);
            let place = |width: u16| {
                if on_left {
                    bores.x - width - 1
                } else {
                    bores.right() + 1
                }
            };
            draw_number(buf, place(3), label_y, number, cycle.is_firing());
            put(
                buf,
                place(name.len() as u16),
                label_y + 1,
                name,
                bold(color),
            );
        }
    }
}

fn draw_pair(buf: &mut Buffer, area: Rect, left: Cycle, right: Cycle) {
    let (width, height) = (f64::from(area.width), f64::from(area.height) * 2.0);
    let shaft = (width / 2.0, height / 2.0);
    let throw = (height / 2.0 - WALL - 0.6).min(3.0);
    let case = throw + 2.0;
    let bore = width / 2.0 - case - WALL;
    let travel = bore - PISTON - CLEARANCE;

    // Both sides are worked out as if they lay on the right.
    let side = |cycle: Cycle| {
        let angle = cycle.since_firing.to_radians();
        let crown = width / 2.0 - WALL - CLEARANCE - cycle.piston() * travel;
        let pin = (throw * angle.cos(), throw * angle.sin());
        (crown, pin, gas_color(cycle), cycle.is_firing())
    };
    let sides = [side(left), side(right)];

    paint(buf, area, |p: Point| {
        // Turn the left half around so it can share the maths.
        let from_shaft = (p.0 - shaft.0, p.1 - shaft.1);
        for (i, (crown, pin, _, _)) in sides.iter().enumerate() {
            let flip = if i == 0 { -1.0 } else { 1.0 };
            let q = (from_shaft.0 * flip, from_shaft.1 * flip);
            if distance(q, *pin) < 0.7 {
                return theme::AMBER;
            }
            if distance_to_line(q, (crown - PISTON + 0.5, 0.0), *pin) < 0.55 {
                return theme::ROD;
            }
        }
        if distance(from_shaft, (0.0, 0.0)) < throw + 0.4 {
            return theme::CRANK;
        }
        let (crown, _, gas, firing) = sides[usize::from(from_shaft.0 > 0.0)];
        let (x, y) = (from_shaft.0.abs(), from_shaft.1.abs());
        if x < case {
            theme::BACKGROUND
        } else if y > height / 2.0 - WALL || x > width / 2.0 - WALL {
            if firing { theme::RED } else { theme::MUTED }
        } else if x > crown {
            gas
        } else if x > crown - PISTON {
            theme::STEEL
        } else {
            theme::BACKGROUND
        }
    });
}
