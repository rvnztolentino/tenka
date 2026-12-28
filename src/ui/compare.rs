//! Two engines side by side, turning at the same rpm.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::theme::{AMBER, CREAM, FAINT, MUTED, Rgb};
use super::{
    bold, draw_engine, draw_tachometer, litres_note, on, power_text, put, put_right, thousands,
    width,
};
use crate::app::App;
use crate::data::Engine;
use crate::sim::Sim;

/// Rows from the rule above the figures down to the key hints.
const BOTTOM_ROWS: u16 = 8;

pub(super) fn draw(buf: &mut Buffer, area: Rect, app: &App, other: &Engine, sim: &Sim) {
    let engines = [(app.engine(), &app.sim), (other, sim)];
    let middle = area.x + area.width / 2;
    let rule = area.bottom() - BOTTOM_ROWS;
    let tach = Rect::new(area.x + 1, rule - 3, area.width - 2, 3);

    let line = "─".repeat(area.width as usize);
    put(buf, area.x, area.y + 1, &line, on(FAINT));
    put(buf, area.x, rule, &line, on(FAINT));
    put(buf, middle, area.y + 1, "┬", on(FAINT));
    for y in area.y + 2..tach.y {
        put(buf, middle, y, "│", on(FAINT));
    }

    let halves = [(area.x, middle), (middle + 1, area.right())];
    for ((left, right), (engine, sim)) in halves.into_iter().zip(engines) {
        put(buf, left + 1, area.y + 2, &engine.code, bold(AMBER));
        let x = left + 3 + width(&engine.code);
        put(buf, x, area.y + 2, &engine.maker, bold(CREAM));
        put(buf, left + 1, area.y + 3, &engine.car, on(MUTED));
        let body = Rect::new(left, area.y + 4, right - left, tach.y - area.y - 4);
        draw_engine(buf, body, engine, sim);
    }

    // Both stop at the lower of the two limits.
    let lower = engines
        .map(|(engine, _)| engine)
        .into_iter()
        .min_by(|a, b| a.top_rpm().total_cmp(&b.top_rpm()));
    if let Some(lower) = lower {
        draw_tachometer(buf, tach, &app.sim, lower.redline.is_some());
        let text = format!("limit set by {}", lower.code);
        let x = middle - width(&text) / 2;
        put(buf, x, tach.y + 2, &text, on(MUTED));
    }

    for (i, row) in rows(engines).iter().enumerate() {
        draw_row(buf, middle, rule + 1 + i as u16, row);
    }
}

struct Row {
    label: &'static str,
    /// The figure to compare by and how to write it, for each engine.
    sides: [Option<(f64, String)>; 2],
}

fn rows(engines: [(&Engine, &Sim); 2]) -> [Row; 6] {
    let both = |label, figure: fn(&Engine, &Sim) -> Option<(f64, String)>| Row {
        label,
        sides: engines.map(|(engine, sim)| figure(engine, sim)),
    };
    [
        both("POWER", |e, _| {
            let v = e.power.as_ref()?.value;
            let text = format!("{} @ {} rpm", power_text(e, v.ps), thousands(v.rpm));
            Some((v.ps, text))
        }),
        both("TORQUE", |e, _| {
            let v = e.torque.as_ref()?.value;
            let text = format!("{:.0} N·m @ {} rpm", v.nm, thousands(v.rpm));
            Some((v.nm, text))
        }),
        both("DISPLACEMENT", |e, _| {
            let cc = e.displacement.as_ref()?.value.cc;
            Some((cc, format!("{} cc {}", thousands(cc), e.layout.name())))
        }),
        both("PER LITRE", |e, _| {
            let ps = e.ps_per_litre()?;
            let note = litres_note(e).map_or(String::new(), |n| format!(" {n}"));
            Some((ps, format!("{ps:.1} PS{note}")))
        }),
        both("REDLINE", |e, _| {
            let rpm = e.redline_rpm()?;
            Some((rpm, format!("{} rpm", thousands(rpm))))
        }),
        both("COMBUSTIONS/S", |_, sim| {
            let fires = sim.combustions_per_second();
            Some((fires, format!("{fires:.0}")))
        }),
    ]
}

/// The label in the middle and the larger of the two figures lit up.
fn draw_row(buf: &mut Buffer, middle: u16, y: u16, row: &Row) {
    put(buf, middle - width(row.label) / 2, y, row.label, on(MUTED));
    let amount = |side: &Option<(f64, String)>| side.as_ref().map(|(n, _)| *n);
    let [left, right] = &row.sides;
    let (a, b) = (amount(left), amount(right));
    let lit = |mine: Option<f64>, theirs: Option<f64>| -> Rgb {
        match (mine, theirs) {
            (Some(mine), Some(theirs)) if mine < theirs => MUTED,
            (None, _) => MUTED,
            _ => CREAM,
        }
    };
    let text = |side: &Option<(f64, String)>| {
        side.as_ref()
            .map_or("not confirmed".to_owned(), |(_, text)| text.clone())
    };
    put_right(buf, middle - 9, y, &text(left), on(lit(a, b)));
    put(buf, middle + 10, y, &text(right), on(lit(b, a)));
}
