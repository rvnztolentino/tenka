//! V engines, seen from the front: one V for each pair of facing cylinders.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::shapes::{
    Point, distance, distance_to_line, draw_number, gas_color, paint, stroke_label,
};
use super::theme;
use super::{bold, put};
use crate::data::Numbering;
use crate::sim::{Cycle, Sim};

const WALL: f64 = 0.7;
const PISTON: f64 = 2.2;
const CLEARANCE: f64 = 0.8;
/// Narrower pairs than this have no room for a gap between them.
const ROOMY: u16 = 13;
/// Narrower pairs than this have no room for two labels and a gap.
const TIGHT: u16 = 9;

pub fn draw(buf: &mut Buffer, area: Rect, sim: &Sim, cylinders: u8, angle: u8, order: Numbering) {
    let pairs = cylinders / 2;
    let pitch = area.width / u16::from(pairs);
    let left = area.x + (area.width - pitch * u16::from(pairs)) / 2;
    for i in 0..pairs {
        let numbers = match order {
            Numbering::Alternate => [i * 2 + 1, i * 2 + 2],
            Numbering::Bank => [i + 1, i + 1 + pairs],
        };
        let gap = u16::from(pitch >= ROOMY);
        let bay = Rect::new(
            left + u16::from(i) * pitch,
            area.y,
            pitch - gap,
            area.height,
        );
        draw_pair(buf, bay, numbers, sim, f64::from(angle) / 2.0);
    }
}

fn draw_pair(buf: &mut Buffer, bay: Rect, numbers: [u8; 2], sim: &Sim, half_angle: f64) {
    // Labels that would touch the next pair go on two rows.
    let label_rows = if bay.width < TIGHT { 2 } else { 1 };
    let body = Rect::new(bay.x, bay.y + 1, bay.width, bay.height - 1 - label_rows);
    draw_cylinders(buf, body, numbers.map(|n| sim.cylinder(n)), half_angle);

    let half = bay.width / 2;
    for (number, on_left) in numbers.into_iter().zip([true, false]) {
        let cycle = sim.cylinder(number);
        let (name, color) = stroke_label(cycle.stroke, half.min(10));
        // Centred over its half, but never past the edge of the bay.
        let place = |width: u16| {
            let inset = (half.saturating_sub(width)) / 2;
            if on_left {
                bay.x + inset
            } else {
                bay.right() - width - inset
            }
        };
        let digits = if number > 9 { 4 } else { 3 };
        draw_number(buf, place(digits), bay.y, number, cycle.is_firing());
        put(
            buf,
            place(name.len() as u16),
            if on_left {
                body.bottom()
            } else {
                bay.bottom() - 1
            },
            name,
            bold(color),
        );
    }
}

/// Sizes of one pair, in pixels.
struct Geometry {
    shaft: Point,
    /// Direction of the right cylinder. The left one mirrors it.
    axis: Point,
    half_bore: f64,
    /// Distance from the shaft to the cylinder head.
    length: f64,
    throw: f64,
}

impl Geometry {
    fn new(width: f64, height: f64, half_angle: f64) -> Self {
        let half_bore = (width * 0.17).clamp(1.0, 3.2);
        let throw = (width * 0.11).clamp(1.0, 2.0);
        let shaft = (width / 2.0, height - throw - 0.9);
        let outer = half_bore + WALL;
        let length = |tilt: f64| {
            let (sin, cos) = tilt.to_radians().sin_cos();
            let sideways = (width / 2.0 - outer * cos) / sin;
            let upwards = (shaft.1 - outer * sin) / cos;
            sideways.min(upwards)
        };
        // Narrow pairs are drawn steeper than the real engine to leave room for
        // the pistons to move.
        let enough = throw + PISTON + CLEARANCE + 7.0;
        let mut tilt = half_angle;
        while tilt > 14.0 && length(tilt) < enough {
            tilt -= 1.0;
        }
        let (sin, cos) = tilt.to_radians().sin_cos();
        Geometry {
            shaft,
            axis: (sin, -cos),
            half_bore,
            length: length(tilt),
            throw,
        }
    }
}

fn draw_cylinders(buf: &mut Buffer, area: Rect, cycles: [Cycle; 2], half_angle: f64) {
    let (width, height) = (f64::from(area.width), f64::from(area.height) * 2.0);
    let g = Geometry::new(width, height, half_angle);
    let bottom = g.throw + 0.8;
    let travel = g.length - CLEARANCE - PISTON - bottom;

    let sides = [cycles[0], cycles[1]].map(|cycle| {
        let crown = g.length - CLEARANCE - cycle.piston() * travel;
        // Where the crank pin is, along the cylinder and across it.
        let (sin, cos) = cycle.since_firing.to_radians().sin_cos();
        let pin = (g.throw * cos, g.throw * sin);
        (crown, pin, gas_color(cycle), cycle.is_firing())
    });

    paint(buf, area, |p: Point| {
        let from_shaft = (p.0 - g.shaft.0, p.1 - g.shaft.1);
        // Position along each cylinder, and across it in the direction the
        // crank turns.
        let locals = [-1.0, 1.0].map(|mirror| {
            let axis = (g.axis.0 * mirror, g.axis.1);
            (
                from_shaft.0 * axis.0 + from_shaft.1 * axis.1,
                from_shaft.1 * axis.0 - from_shaft.0 * axis.1,
            )
        });
        for (local, (crown, pin, _, _)) in locals.iter().zip(&sides) {
            if distance(*local, *pin) < 0.7 {
                return theme::AMBER;
            }
            if distance_to_line(*local, (crown - PISTON + 0.4, 0.0), *pin) < 0.5 {
                return theme::ROD;
            }
        }
        if distance(from_shaft, (0.0, 0.0)) < g.throw + 0.4 {
            return theme::CRANK;
        }
        // The cylinders meet in the middle, so each keeps to its own side.
        let side = usize::from(from_shaft.0 > 0.0);
        let ((along, across), (crown, _, gas, firing)) = (locals[side], sides[side]);
        if along < bottom || along > g.length + WALL || across.abs() > g.half_bore + WALL {
            theme::BACKGROUND
        } else if across.abs() > g.half_bore || along > g.length {
            if firing { theme::RED } else { theme::MUTED }
        } else if along > crown {
            gas
        } else if along > crown - PISTON {
            theme::STEEL
        } else {
            theme::BACKGROUND
        }
    });
}
