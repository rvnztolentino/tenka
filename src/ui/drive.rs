//! The main screen: the engine list, one running engine and its figures.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::theme::{AMBER, BACKGROUND, CREAM, FAINT, MUTED, RED, color};
use super::{
    bold, draw_engine, draw_tachometer, litres_note, on, power_text, put, put_right, thousands,
    width,
};
use crate::app::{App, View};
use crate::data::{Engine, Layout};

pub(super) const LIST_WIDTH: u16 = 18;
/// Rows from the rule above the specs down to the key hints.
const BOTTOM_ROWS: u16 = 7;

pub(super) fn draw(buf: &mut Buffer, area: Rect, app: &App) {
    let bottom_rule = area.bottom() - BOTTOM_ROWS;
    let split = area.x + LIST_WIDTH;
    draw_frame(buf, area, split, bottom_rule);

    let list = Rect::new(area.x, area.y + 2, LIST_WIDTH, bottom_rule - area.y - 2);
    draw_list(buf, list, app);

    let right = Rect::new(split + 1, area.y + 2, area.right() - split - 1, list.height);
    draw_header(buf, right, app.engine());
    let tach = Rect::new(right.x + 1, right.bottom() - 3, right.width - 2, 3);
    let engine = Rect::new(right.x, right.y + 2, right.width, tach.y - right.y - 2);
    draw_engine(buf, engine, app.engine(), &app.sim);
    draw_tachometer(buf, tach, &app.sim, app.engine().redline.is_some());
    let fires = format!("{:>3.0}", app.sim.combustions_per_second());
    put(buf, tach.x + 14, tach.y + 2, &fires, bold(CREAM));
    put(buf, tach.x + 18, tach.y + 2, "combustions/s", on(MUTED));

    let specs = Rect::new(area.x + 1, bottom_rule + 1, area.width - 2, 3);
    draw_specs(buf, specs, app);
    draw_notes(buf, specs.x, specs.bottom(), specs.right(), app.engine());
}

fn draw_frame(buf: &mut Buffer, area: Rect, split: u16, bottom_rule: u16) {
    let line = "─".repeat(area.width as usize);
    put(buf, area.x, area.y + 1, &line, on(FAINT));
    put(buf, area.x, bottom_rule, &line, on(FAINT));
    put(buf, split, area.y + 1, "┬", on(FAINT));
    for y in area.y + 2..bottom_rule {
        put(buf, split, y, "│", on(FAINT));
    }
    put(buf, split, bottom_rule, "┴", on(FAINT));
}

/// The engine list, or the search box with what it finds.
fn draw_list(buf: &mut Buffer, area: Rect, app: &App) {
    let (found, cursor) = match &app.view {
        View::Search { query, cursor } => {
            put(buf, area.x + 1, area.y, "/", bold(AMBER));
            put(buf, area.x + 2, area.y, query, bold(CREAM));
            put(buf, area.x + 2 + width(query), area.y, "█", on(AMBER));
            (app.search_results(), *cursor)
        }
        _ => {
            put(buf, area.x + 1, area.y, "ENGINE", on(MUTED));
            put_right(buf, area.right() - 1, area.y, "REDLINE", on(MUTED));
            ((0..app.engines.len()).collect(), app.selected)
        }
    };
    if found.is_empty() {
        put(buf, area.x + 1, area.y + 1, "nothing found", on(MUTED));
    }

    let rows = area.height as usize - 1;
    // Keep the current engine near the middle of a list that is too long.
    let hidden = found.len().saturating_sub(rows);
    let first = cursor.saturating_sub(rows / 2).min(hidden);
    let length = (rows * rows / found.len().max(1)).max(1);
    if let Some(start) = (first * rows.saturating_sub(length)).checked_div(hidden) {
        for row in start..start + length {
            let y = area.y + 1 + row as u16;
            put(buf, area.right(), y, "┃", on(MUTED));
        }
    }
    for (row, &index) in found.iter().skip(first).take(rows).enumerate() {
        let engine = &app.engines[index];
        let y = area.y + 1 + row as u16;
        let (name, rpm) = if first + row == cursor {
            let highlight = bold(BACKGROUND).bg(color(AMBER));
            buf.set_style(Rect::new(area.x, y, area.width, 1), highlight);
            (highlight, highlight)
        } else {
            (on(CREAM), on(MUTED))
        };
        put(buf, area.x + 1, y, &engine.code, name);
        let redline = engine.redline_rpm().map_or("?".into(), thousands);
        put_right(buf, area.right() - 1, y, &redline, rpm);
    }
}

fn draw_header(buf: &mut Buffer, area: Rect, engine: &Engine) {
    let x = area.x + 1;
    put(buf, x, area.y, &engine.code, bold(AMBER));
    let rest = format!("{} {}", engine.maker, engine.car);
    put(buf, x + width(&engine.code) + 2, area.y, &rest, bold(CREAM));
    put(buf, x, area.y + 1, &engine.description, on(MUTED));
}

/// One figure in the spec strip: a label over two lines of detail.
pub(super) struct Spec {
    pub(super) label: &'static str,
    pub(super) width: u16,
    pub(super) lines: [String; 2],
    /// False when the lines only say that the figure is not confirmed.
    confirmed: bool,
}

impl Spec {
    fn new(label: &'static str, width: u16, lines: Option<[String; 2]>) -> Self {
        let confirmed = lines.is_some();
        let lines = lines.unwrap_or_else(|| ["not".into(), "confirmed".into()]);
        Spec {
            label,
            width,
            lines,
            confirmed,
        }
    }
}

pub(super) fn specs(engine: &Engine) -> [Spec; 6] {
    let at = |rpm: f64| format!("@ {} rpm", thousands(rpm));
    let power = engine
        .power
        .as_ref()
        .map(|f| [power_text(engine, f.value.ps), at(f.value.rpm)]);
    let torque = engine
        .torque
        .as_ref()
        .map(|f| [format!("{:.0} N·m", f.value.nm), at(f.value.rpm)]);
    let displacement = engine.displacement.as_ref().map(|f| {
        let cc = format!("{} cc", thousands(f.value.cc));
        [cc, engine.layout.name()]
    });
    let size = match engine.layout {
        // A rotary has no bore or stroke. Each rotor sweeps the same volume.
        Layout::Rotary { rotors } => {
            let lines = engine.displacement.as_ref().map(|f| {
                let each = f.value.cc / f64::from(rotors);
                [format!("{rotors} × {each:.0} cc"), "no bore/stroke".into()]
            });
            Spec::new("ROTORS", 15, lines)
        }
        _ => {
            let lines = engine.bore_stroke.as_ref().map(|f| {
                let (bore, stroke) = (f.value.bore_mm, f.value.stroke_mm);
                let shape = if (bore - stroke).abs() < 0.05 {
                    "square"
                } else if bore > stroke {
                    "oversquare"
                } else {
                    "undersquare"
                };
                [format!("{bore:.1} × {stroke:.1} mm"), shape.into()]
            });
            Spec::new("BORE × STROKE", 15, lines)
        }
    };
    let firing = engine.firing_order.as_ref().map(|f| {
        let order: Vec<String> = f.value.order.iter().map(u8::to_string).collect();
        let interval = engine.layout.firing_interval();
        [order.join("-"), format!("every {interval}°")]
    });
    let mut firing = Spec::new("FIRING ORDER", 14, firing);
    if !firing.confirmed {
        firing.lines = ["not confirmed".into(), "typical shown".into()];
    }
    let per_litre = engine.ps_per_litre().map(|n| {
        [
            format!("{n:.1} PS"),
            litres_note(engine).unwrap_or_default(),
        ]
    });
    [
        Spec::new("POWER", 13, power),
        Spec::new("TORQUE", 13, torque),
        Spec::new("DISPLACEMENT", 13, displacement),
        size,
        firing,
        Spec::new("PER LITRE", 9, per_litre),
    ]
}

fn draw_specs(buf: &mut Buffer, area: Rect, app: &App) {
    let specs = specs(app.engine());
    let used: u16 = specs.iter().map(|s| s.width).sum();
    let spread = (area.width - used) / (specs.len() as u16 - 1);
    let mut x = area.x;
    for spec in &specs {
        let [value, detail] = &spec.lines;
        let style = if spec.confirmed {
            bold(CREAM)
        } else {
            on(MUTED)
        };
        put(buf, x, area.y, spec.label, on(MUTED));
        put(buf, x, area.y + 1, value, style);
        put(buf, x, area.y + 2, detail, on(MUTED));
        if spec.label == "FIRING ORDER" && spec.confirmed {
            // Light up the cylinder that is firing now.
            let slot = app.sim.last_fired();
            let before: usize = value.split('-').take(slot).map(|n| n.len() + 1).sum();
            if let Some(cylinder) = value.split('-').nth(slot) {
                put(buf, x + before as u16, area.y + 1, cylinder, bold(RED));
            }
        }
        x += spec.width + spread;
    }
}

fn draw_notes(buf: &mut Buffer, x: u16, y: u16, right: u16, engine: &Engine) {
    put(buf, x, y, "Fact", on(AMBER));
    let fact = engine.fact.as_ref().map_or("not confirmed", |f| &f.text);
    put(buf, x + 8, y, fact, on(CREAM));

    put(buf, x, y + 1, "Source", on(AMBER));
    let Some(power) = &engine.power else { return };
    let Some(source) = power.sources.first().and_then(|id| engine.source(id)) else {
        return;
    };
    let text = format!("{}, {} {}", source.name, power.market, power.year);
    put(buf, x + 8, y + 1, &text, on(MUTED));
    let others = engine.sources.len() - 1;
    if others > 0 {
        put_right(buf, right, y + 1, &format!("+{others} more"), on(MUTED));
    }
}
