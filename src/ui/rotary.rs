//! Rotary engines: a triangular rotor turns inside each housing.
//!
//! The housing is drawn lying down, which is how it fits a terminal best. The
//! spark plugs are at the top.

use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::shapes::{Point, distance, draw_number, gas_color, paint, stroke_label};
use super::theme;
use super::{bold, put};
use crate::sim::{Sim, Stroke};

/// Rotor radius over crank throw. Mazda's is 105 mm over 15 mm.
const RATIO: f64 = 7.0;
const WALL: f64 = 0.9;

pub fn draw(buf: &mut Buffer, area: Rect, sim: &Sim, rotors: u8) {
    let pitch = area.width / u16::from(rotors);
    let left = area.x + (area.width - pitch * u16::from(rotors)) / 2;
    for i in 0..rotors {
        let bay = Rect::new(left + u16::from(i) * pitch, area.y, pitch, area.height);
        draw_rotor(buf, bay, i + 1, sim);
    }
}

fn draw_rotor(buf: &mut Buffer, bay: Rect, number: u8, sim: &Sim) {
    let firing = sim.rotor(number).is_firing();
    let centre = bay.x + bay.width / 2;

    // Each stroke always happens in the same quarter of the housing.
    let room = bay.width / 2 - 2;
    let corners = [
        (Stroke::Compression, true, bay.y),
        (Stroke::Power, false, bay.y),
        (Stroke::Intake, true, bay.bottom() - 1),
        (Stroke::Exhaust, false, bay.bottom() - 1),
    ];
    for (stroke, on_left, y) in corners {
        let (name, color) = stroke_label(stroke, room.min(8));
        let x = if on_left {
            centre - 2 - name.len() as u16
        } else {
            centre + 3
        };
        put(buf, x, y, name, bold(color));
    }
    draw_number(buf, centre - 1, bay.y, number, firing);

    let body = Rect::new(bay.x, bay.y + 1, bay.width, bay.height - 2);
    draw_housing(buf, body, number, sim);
}

fn draw_housing(buf: &mut Buffer, area: Rect, number: u8, sim: &Sim) {
    // Everything is measured in crank throws, from the middle of the housing.
    let (half_width, half_height) = (f64::from(area.width | 1) / 2.0, f64::from(area.height));
    let scale = ((half_width - WALL) / (RATIO + 1.0)).min((half_height - WALL) / (RATIO - 1.0));
    let wall = WALL / scale;
    let middle = (f64::from(area.width / 2) + 0.5, half_height);
    let housing = &*HOUSING;

    let shaft_angle = sim.rotor(number).since_firing.to_radians() - FRAC_PI_2;
    let rotor = (shaft_angle.cos(), shaft_angle.sin());
    let faces = [0, 1, 2].map(|face| {
        let cycle = sim.rotor_face(number, face);
        let direction = cycle.since_firing.to_radians() / 3.0 - FRAC_PI_2;
        ((direction.cos(), direction.sin()), gas_color(cycle))
    });
    let shell = if sim.rotor(number).is_firing() {
        theme::RED
    } else {
        theme::ROD
    };

    paint(buf, area, |p: Point| {
        let p = ((p.0 - middle.0) / scale, (p.1 - middle.1) / scale);
        let from_middle = distance(p, (0.0, 0.0));
        if from_middle > RATIO + 1.0 + wall {
            return theme::BACKGROUND;
        }
        // Anything nearer than the narrowest part is inside the housing.
        if from_middle > RATIO - 1.0 {
            let edge = housing.radius(p.1.atan2(p.0));
            if from_middle > edge + wall {
                return theme::BACKGROUND;
            }
            if from_middle > edge {
                return shell;
            }
        }
        let from_rotor = (p.0 - rotor.0, p.1 - rotor.1);
        let along = |d: Point| from_rotor.0 * d.0 + from_rotor.1 * d.1;
        let (direction, gas) = faces
            .iter()
            .copied()
            .max_by(|a, b| along(a.0).total_cmp(&along(b.0)))
            .unwrap_or(((0.0, 0.0), theme::BACKGROUND));
        let across = from_rotor.0 * direction.1 - from_rotor.1 * direction.0;
        if along(direction) > flank(across) {
            gas
        } else if distance(p, (0.0, 0.0)) < 0.9 {
            theme::AMBER
        } else if distance(p, rotor) < 2.0 {
            // The off-centre lobe of the shaft, which swings the rotor around.
            theme::CRANK
        } else {
            theme::STEEL
        }
    });
}

/// Height of a rotor face above the rotor centre. A face is an arc through two
/// tips that just clears the narrowest part of the housing.
fn flank(across: f64) -> f64 {
    let middle = RATIO - 2.0;
    let centre = (RATIO * RATIO - middle * middle) / (RATIO - 2.0 * middle);
    let radius = middle - centre;
    centre + (radius * radius - across * across).max(0.0).sqrt()
}

/// The housing curve (an epitrochoid) as a table from direction to radius.
struct Housing([f64; Housing::STEPS]);

/// The curve never changes, so it is worked out once.
static HOUSING: LazyLock<Housing> = LazyLock::new(Housing::new);

impl Housing {
    const STEPS: usize = 180;

    fn new() -> Self {
        let mut table = [0.0; Self::STEPS];
        let fine = Self::STEPS * 8;
        for i in 0..fine {
            let a = i as f64 / fine as f64 * TAU;
            let x = (3.0 * a).cos() + RATIO * a.cos();
            let y = (3.0 * a).sin() + RATIO * a.sin();
            table[Self::index(y.atan2(x))] = x.hypot(y);
        }
        Housing(table)
    }

    fn index(angle: f64) -> usize {
        let turn = (angle + PI) / TAU;
        (turn * Self::STEPS as f64) as usize % Self::STEPS
    }

    fn radius(&self, angle: f64) -> f64 {
        self.0[Self::index(angle)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotor_tips_always_touch_the_housing() {
        let housing = Housing::new();
        for step in 0..1080 {
            let shaft = f64::from(step).to_radians() - FRAC_PI_2;
            let face = f64::from(step).to_radians() / 3.0 - FRAC_PI_2;
            for tip in 0..3 {
                let a = face + PI / 3.0 + f64::from(tip) * TAU / 3.0;
                let x = shaft.cos() + RATIO * a.cos();
                let y = shaft.sin() + RATIO * a.sin();
                let gap = housing.radius(y.atan2(x)) - x.hypot(y);
                assert!(gap.abs() < 0.08, "gap {gap} at {step} degrees");
            }
        }
    }

    #[test]
    fn every_housing_direction_has_a_radius() {
        for r in Housing::new().0 {
            assert!((RATIO - 1.01..=RATIO + 1.01).contains(&r));
        }
    }
}
