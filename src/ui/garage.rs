//! The garage: every engine, and which ones have been taken to redline.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::theme::{AMBER, BACKGROUND, CREAM, FAINT, MUTED, TRACK, color};
use super::{bold, on, put, put_right, thousands};
use crate::app::App;

pub(super) fn draw(buf: &mut Buffer, area: Rect, app: &App, cursor: usize) {
    let line = "─".repeat(area.width as usize);
    put(buf, area.x, area.y + 1, &line, on(FAINT));

    let (x, width) = (area.x + 1, area.width - 2);
    let (collected, total) = (app.collected(), app.engines.len());
    put(buf, x, area.y + 3, "GARAGE", bold(AMBER));
    let count = format!("{collected} of {total} taken to redline");
    put(buf, x + 8, area.y + 3, &count, on(CREAM));
    if collected == total {
        put_right(
            buf,
            x + width,
            area.y + 3,
            "全部点火 complete!",
            bold(AMBER),
        );
    }
    let lit = (usize::from(width) * collected / total) as u16;
    for i in 0..width {
        let fill = if i < lit { AMBER } else { TRACK };
        put(buf, x + i, area.y + 4, "▄", on(fill));
    }

    let rows = app.garage_rows();
    let column = width / 3;
    for (i, engine) in app.engines.iter().enumerate() {
        let cell = Rect::new(
            x + (i / rows) as u16 * column,
            area.y + 6 + (i % rows) as u16,
            column - 1,
            1,
        );
        let has = app.garage.contains(&engine.code);
        let (mut mark, mut name, mut maker) = if has {
            (on(AMBER), bold(CREAM), on(MUTED))
        } else {
            (on(FAINT), on(MUTED), on(FAINT))
        };
        if i == cursor {
            let highlight = bold(BACKGROUND).bg(color(AMBER));
            buf.set_style(cell, highlight);
            (mark, name, maker) = (highlight, highlight, highlight);
        }
        put(buf, cell.x + 1, cell.y, if has { "●" } else { "○" }, mark);
        put(buf, cell.x + 3, cell.y, &engine.code, name);
        put(buf, cell.x + 13, cell.y, &engine.maker, maker);
    }

    let engine = &app.engines[cursor];
    let y = area.bottom() - 7;
    put(buf, area.x, y, &line, on(FAINT));
    let title = format!("{} {}", engine.maker, engine.car);
    put(buf, x, y + 1, &title, bold(CREAM));
    put(buf, x, y + 2, &engine.description, on(MUTED));
    let goal = match engine.redline_rpm() {
        Some(rpm) => format!("its redline, {} rpm", thousands(rpm)),
        None => format!(
            "its power peak, {} rpm (redline not confirmed)",
            thousands(engine.top_rpm())
        ),
    };
    let text = if app.garage.contains(&engine.code) {
        format!("Collected at {goal}.")
    } else {
        format!("Rev it to {goal}, to collect it.")
    };
    put(buf, x, y + 4, &text, on(CREAM));
}
