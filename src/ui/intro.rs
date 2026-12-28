//! The opening screen: the gauge sweeps to its redline and back, as on a
//! dashboard when the ignition is switched on.

use std::f64::consts::PI;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::theme::{AMBER, CREAM, MUTED, RED, RED_TRACK, TRACK};
use super::{bold, on, put, width};
use crate::app::INTRO_TIME;

const GAUGE: u16 = 40;
const RED_ZONE: u16 = 6;
/// Time before and after the sweep when the gauge rests, in seconds.
const REST: f64 = 0.15;

pub(super) fn draw(buf: &mut Buffer, area: Rect, elapsed: f64, engines: usize) {
    let left = area.x + (area.width - GAUGE) / 2;
    let y = area.y + area.height / 2 - 3;

    // The name lines up with the start of the gauge.
    put(buf, left, y, "tenka", bold(AMBER));
    put(buf, left + 6, y, "点火", bold(CREAM));

    let sweep = ((elapsed - REST) / (INTRO_TIME - 2.0 * REST)).clamp(0.0, 1.0);
    let lit = ((sweep * PI).sin() * f64::from(GAUGE)).round() as u16;
    for i in 0..GAUGE {
        let in_red = i >= GAUGE - RED_ZONE;
        let fill = match (i < lit, in_red) {
            (true, false) => AMBER,
            (true, true) => RED,
            (false, false) => TRACK,
            (false, true) => RED_TRACK,
        };
        for row in [y + 2, y + 3] {
            put(buf, left + i, row, "█", on(fill));
        }
    }

    let line = format!("{engines} legendary JDM engines");
    debug_assert!(width(&line) <= GAUGE);
    put(buf, left, y + 5, &line, on(MUTED));
}
