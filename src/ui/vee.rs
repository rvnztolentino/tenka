//! V engines, seen from the front: one V for each pair of facing cylinders.
//!
//! The pairs are only a few cells wide, so the sides of the cylinders follow the
//! cell grid and the pistons are drawn level. That keeps every part sharp, but
//! leaves no room for the real angle of the V: all of them lean the same way.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::shapes::{
    Point, distance, distance_to_line, draw_number, gas_color, paint, stroke_label,
};
use super::theme;
use super::{bold, put};
use crate::data::Numbering;
use crate::sim::{Cycle, Sim};

const PISTON: f64 = 2.5;
const CLEARANCE: f64 = 1.5;
/// Narrower pairs than this have no room for two labels and a gap.
const TIGHT: u16 = 9;

pub fn draw(buf: &mut Buffer, area: Rect, sim: &Sim, cylinders: u8, order: Numbering) {
    let pairs = cylinders / 2;
    let count = u16::from(pairs);
    // An odd width puts the crankshaft in the middle of a cell.
    let width = ((area.width + 1) / count - 2) | 1;
    let pitch = (area.width - width) / (count - 1);
    let left = area.x + (area.width - width - pitch * (count - 1)) / 2;
    for i in 0..pairs {
        let numbers = match order {
            Numbering::Alternate => [i * 2 + 1, i * 2 + 2],
            Numbering::Bank => [i + 1, i + 1 + pairs],
        };
        let bay = Rect::new(left + u16::from(i) * pitch, area.y, width, area.height);
        draw_pair(buf, bay, numbers, sim);
    }
}

fn draw_pair(buf: &mut Buffer, bay: Rect, numbers: [u8; 2], sim: &Sim) {
    // Labels that would touch each other go on two rows.
    let label_rows = if bay.width < TIGHT { 2 } else { 1 };
    let body = Rect::new(bay.x, bay.y + 1, bay.width, bay.height - 1 - label_rows);
    draw_cylinders(buf, body, numbers.map(|n| sim.cylinder(n)));

    let half = bay.width / 2;
    for (number, on_left) in numbers.into_iter().zip([true, false]) {
        let cycle = sim.cylinder(number);
        let (name, color) = stroke_label(cycle.stroke, half.min(10));
        // Centred over its half, but never past the edge of the bay.
        let place = |width: u16| {
            let inset = half.saturating_sub(width) / 2;
            if on_left {
                bay.x + inset
            } else {
                bay.right() - width - inset
            }
        };
        let digits = if number > 9 { 4 } else { 3 };
        draw_number(buf, place(digits), bay.y, number, cycle.is_firing());
        let y = if on_left {
            body.bottom()
        } else {
            bay.bottom() - 1
        };
        put(buf, place(name.len() as u16), y, name, bold(color));
    }
}

/// Sizes of one pair, in pixels. Sideways distances count from the middle.
struct Geometry {
    middle: f64,
    bore: f64,
    /// Bottom of the cylinders.
    bottom: f64,
    /// How far the cylinders lean outwards from bottom to top.
    lean: f64,
    shaft: Point,
    throw: f64,
}

impl Geometry {
    fn new(width: u16, height: f64) -> Self {
        let half = f64::from(width / 2);
        let throw = (half * 0.3).clamp(1.0, 2.2);
        let shaft = (half + 0.5, height - throw - 0.8);
        let bore = (half * 0.55).round().max(2.0);
        Geometry {
            middle: half,
            bore,
            bottom: (shaft.1 - throw - 1.0).floor(),
            lean: half - bore,
            shaft,
            throw,
        }
    }

    /// Distance from the middle to the inner side of a cylinder.
    fn inner(&self, y: f64) -> f64 {
        1.0 + self.lean * (1.0 - y / self.bottom).clamp(0.0, 1.0)
    }
}

fn draw_cylinders(buf: &mut Buffer, area: Rect, cycles: [Cycle; 2]) {
    let g = Geometry::new(area.width, f64::from(area.height) * 2.0);
    let travel = g.bottom - PISTON - CLEARANCE;
    let sides = [(cycles[0], -1.0), (cycles[1], 1.0)].map(|(cycle, side)| {
        let crown = CLEARANCE + cycle.piston() * travel;
        let wrist_y = crown + PISTON - 0.3;
        let wrist = (
            g.shaft.0 + side * (g.inner(wrist_y) + (g.bore - 1.0) / 2.0),
            wrist_y,
        );
        let tilt = side * (g.lean / g.bottom).atan();
        let (sin, cos) = (cycle.since_firing.to_radians() + tilt).sin_cos();
        let pin = (g.shaft.0 + g.throw * sin, g.shaft.1 - g.throw * cos);
        let body = if cycle.is_firing() {
            theme::RED_TRACK
        } else {
            theme::TRACK
        };
        (crown, wrist, pin, gas_color(cycle), body)
    });

    paint(buf, area, |p: Point| {
        for (crown, wrist, pin, _, _) in &sides {
            if distance(p, *pin) < 0.75 {
                return theme::AMBER;
            }
            if p.1 > crown + PISTON && distance_to_line(p, *wrist, *pin) < 0.5 {
                return theme::ROD;
            }
        }
        if distance(p, g.shaft) < g.throw + 0.5 {
            return theme::CRANK;
        }
        let from_middle = p.0.floor() - g.middle;
        let (crown, _, _, gas, body) = sides[usize::from(from_middle > 0.0)];
        // Whole cells sideways, so the sides stay sharp.
        let inner = g.inner(p.1.floor() + 0.5).round();
        let across = from_middle.abs() - inner;
        if p.1 > g.bottom || !(0.0..g.bore).contains(&across) {
            theme::BACKGROUND
        } else if p.1 < crown {
            gas
        } else if p.1 < crown + PISTON {
            theme::STEEL
        } else {
            body
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Kind;
    use crate::ui::on;

    #[test]
    fn cylinders_stay_apart_at_every_size() {
        for (cylinders, order) in [
            (6, Numbering::Alternate),
            (6, Numbering::Bank),
            (10, Numbering::Alternate),
        ] {
            let firing: Vec<u8> = (1..=cylinders).collect();
            let mut sim = Sim::new(Kind::Piston, 800.0, 8000.0, firing);
            sim.set_gas(true);
            for (width, height) in (39..=100).flat_map(|w| (9..=24).map(move |h| (w, h))) {
                sim.advance(0.025);
                let mut untouched = Buffer::empty(Rect::new(0, 0, width + 4, height + 4));
                untouched.set_style(untouched.area, on(theme::BACKGROUND));
                let mut buf = untouched.clone();
                let area = Rect::new(2, 2, width, height);
                draw(&mut buf, area, &sim, cylinders, order);

                for y in 0..height + 4 {
                    for x in 0..width + 4 {
                        if !area.contains((x, y).into()) {
                            assert_eq!(buf[(x, y)], untouched[(x, y)], "{width}x{height}");
                        }
                    }
                }
                // Along the top of the cylinders, only gaps show the background.
                let filled = |x: u16| buf[(x, area.y + 1)].fg != theme::color(theme::BACKGROUND);
                let starts = (area.x..area.right())
                    .filter(|&x| filled(x) && (x == area.x || !filled(x - 1)))
                    .count();
                assert_eq!(starts, usize::from(cylinders), "{width}x{height}");
            }
        }
    }
}
