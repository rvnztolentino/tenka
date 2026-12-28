//! The opening screen: the name above a loading bar that fills once.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::theme::{AMBER, CREAM, MUTED, TRACK};
use super::{bold, on, put, put_right};
use crate::app::INTRO_TIME;

const BAR: u16 = 40;
/// Time before and after filling when the bar rests, in seconds.
const REST: f64 = 0.15;

pub(super) fn draw(buf: &mut Buffer, area: Rect, elapsed: f64, engines: usize) {
    let left = area.x + (area.width - BAR) / 2;
    let y = area.y + area.height / 2 - 3;

    // The name lines up with the start of the bar.
    put(buf, left, y, "tenka", bold(AMBER));
    put(buf, left + 6, y, "点火", bold(CREAM));

    let done = ((elapsed - REST) / (INTRO_TIME - 2.0 * REST)).clamp(0.0, 1.0);
    let lit = (done * f64::from(BAR)).round() as u16;
    for i in 0..BAR {
        let fill = if i < lit { AMBER } else { TRACK };
        put(buf, left + i, y + 2, "━", on(fill));
    }

    let line = format!("{engines} legendary JDM engines");
    put(buf, left, y + 4, &line, on(MUTED));
    let percent = format!("{:.0}%", done * 100.0);
    put_right(buf, left + BAR, y + 4, &percent, on(MUTED));
}
