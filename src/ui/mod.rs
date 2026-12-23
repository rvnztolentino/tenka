//! The screen. Everything fits 80x24 and spreads out on larger terminals.

mod boxer;
mod inline;
mod rotary;
mod shapes;
pub mod theme;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Span;

use crate::app::App;
use crate::data::{Engine, Layout};
use crate::sim::SLOW_MOTION;
use theme::{AMBER, BACKGROUND, CREAM, FAINT, MUTED, RED, Rgb, color, mix};

pub const MIN_WIDTH: u16 = 80;
pub const MIN_HEIGHT: u16 = 24;
const MAX_WIDTH: u16 = 100;
const MAX_HEIGHT: u16 = 30;
const LIST_WIDTH: u16 = 18;
/// Rows from the rule above the specs down to the key hints.
const BOTTOM_ROWS: u16 = 7;

const KEYS: &[(&str, &str)] = &[
    ("↑↓", "rev"),
    ("space", "blip to redline"),
    ("←→", "engine"),
    ("p", "pause"),
    ("q", "quit"),
];

pub(crate) fn on(c: Rgb) -> Style {
    Style::new().fg(color(c))
}

pub(crate) fn bold(c: Rgb) -> Style {
    on(c).add_modifier(Modifier::BOLD)
}

/// Writes text without ever running past the edge of the buffer.
pub(crate) fn put(buf: &mut Buffer, x: u16, y: u16, text: &str, style: Style) {
    if buf.area.contains((x, y).into()) {
        buf.set_string(x, y, text, style);
    }
}

fn width(text: &str) -> u16 {
    Span::raw(text).width() as u16
}

fn put_right(buf: &mut Buffer, right: u16, y: u16, text: &str, style: Style) {
    put(buf, right.saturating_sub(width(text)), y, text, style);
}

/// Formats a whole number with thousands separators.
fn thousands(n: f64) -> String {
    let digits = format!("{n:.0}");
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Shows a decimal only when there is one.
fn trim(n: f64) -> String {
    let text = format!("{n:.1}");
    text.strip_suffix(".0").map_or(text.clone(), str::to_owned)
}

pub fn draw(app: &App, buf: &mut Buffer) {
    let full = buf.area;
    buf.set_style(full, on(CREAM).bg(color(BACKGROUND)));
    if full.width < MIN_WIDTH || full.height < MIN_HEIGHT {
        draw_too_small(buf, full);
        return;
    }

    let w = full.width.min(MAX_WIDTH);
    let h = full.height.min(MAX_HEIGHT);
    let area = Rect::new((full.width - w) / 2, (full.height - h) / 2, w, h);
    let bottom_rule = area.bottom() - BOTTOM_ROWS;
    let split = area.x + LIST_WIDTH;

    draw_title(buf, area, app);
    draw_frame(buf, area, split, bottom_rule);

    let list = Rect::new(area.x, area.y + 2, LIST_WIDTH, bottom_rule - area.y - 2);
    draw_list(buf, list, app);

    let right = Rect::new(split + 1, area.y + 2, area.right() - split - 1, list.height);
    draw_header(buf, right, app.engine());
    let tach = Rect::new(right.x + 1, right.bottom() - 3, right.width - 2, 3);
    let engine = Rect::new(right.x, right.y + 2, right.width, tach.y - right.y - 2);
    match app.engine().layout {
        Layout::Inline { cylinders } => inline::draw(buf, engine, &app.sim, cylinders),
        Layout::Boxer { cylinders } => boxer::draw(buf, engine, &app.sim, cylinders),
        Layout::Rotary { rotors } => rotary::draw(buf, engine, &app.sim, rotors),
    }
    draw_tachometer(buf, tach, app);

    let specs = Rect::new(area.x + 1, bottom_rule + 1, w - 2, 3);
    draw_specs(buf, specs, app);
    draw_notes(buf, specs.x, specs.bottom(), specs.right(), app.engine());
    draw_keys(buf, specs.x, area.bottom() - 1);
}

fn draw_too_small(buf: &mut Buffer, area: Rect) {
    let lines = [
        "点火 tenka".to_string(),
        format!("needs {MIN_WIDTH}x{MIN_HEIGHT}"),
        format!("now {}x{}", area.width, area.height),
    ];
    let top = area.height.saturating_sub(lines.len() as u16) / 2;
    for (i, line) in lines.iter().enumerate() {
        let x = area.width.saturating_sub(width(line)) / 2;
        let style = if i == 0 { bold(AMBER) } else { on(CREAM) };
        put(buf, x, top + i as u16, line, style);
    }
}

fn draw_title(buf: &mut Buffer, area: Rect, app: &App) {
    put(buf, area.x + 1, area.y, "tenka", bold(AMBER));
    put(buf, area.x + 7, area.y, "点火", bold(CREAM));
    let (text, style) = if app.paused {
        (" PAUSED ", on(BACKGROUND).bg(color(AMBER)))
    } else if app.engine().redline.is_none() {
        // It revs to its power peak instead, and never shows a red zone.
        ("redline not confirmed: revs to its power peak", on(MUTED))
    } else if app.sim.at_redline() {
        (" REDLINE ", bold(CREAM).bg(color(RED)))
    } else {
        return;
    };
    put_right(buf, area.right() - 1, area.y, text, style);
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

fn draw_list(buf: &mut Buffer, area: Rect, app: &App) {
    put(buf, area.x + 1, area.y, "ENGINE", on(MUTED));
    put_right(buf, area.right() - 1, area.y, "REDLINE", on(MUTED));

    let rows = area.height as usize - 1;
    let first = (app.selected + 1).saturating_sub(rows);
    for (i, engine) in app.engines.iter().enumerate().skip(first).take(rows) {
        let y = area.y + 1 + (i - first) as u16;
        let (name, rpm) = if i == app.selected {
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

fn draw_tachometer(buf: &mut Buffer, area: Rect, app: &App) {
    let sim = &app.sim;
    let cells = f64::from(area.width);
    // The scale ends on a full thousand and leaves room for a red zone.
    let full_scale = ((sim.limit() + 500.0) / 1000.0).ceil() * 1000.0;
    let lit = sim.rpm() / full_scale * cells;
    // Without a confirmed redline there is no red zone to show.
    let confirmed = app.engine().redline.is_some();
    let red_from = if confirmed {
        sim.limit() / full_scale * cells
    } else {
        cells
    };
    let at_redline = confirmed && sim.at_redline();

    const LEFT_BLOCKS: [&str; 8] = [" ", "▏", "▎", "▍", "▌", "▋", "▊", "▉"];
    for i in 0..area.width {
        let at = f64::from(i);
        let red_zone = at + 0.5 >= red_from;
        let track = if red_zone {
            theme::RED_TRACK
        } else {
            theme::TRACK
        };
        let bar = if at_redline || red_zone {
            RED
        } else {
            mix(mix(BACKGROUND, AMBER, 0.55), AMBER, at / red_from)
        };
        let part = ((lit - at).clamp(0.0, 1.0) * 8.0) as usize;
        let style = on(bar).bg(color(track));
        let block = if part == 8 { "█" } else { LEFT_BLOCKS[part] };
        put(buf, area.x + i, area.y, block, style);
    }

    let marks = (full_scale / 1000.0) as u16;
    for mark in 0..=marks {
        let at = f64::from(mark) * 1000.0;
        let x = (at / full_scale * (cells - 1.0)).round() as u16;
        let text = mark.to_string();
        let x = x.min(area.width - width(&text));
        let style = on(if confirmed && at >= sim.limit() {
            RED
        } else {
            MUTED
        });
        put(buf, area.x + x, area.y + 1, &text, style);
    }

    let y = area.y + 2;
    let number = if at_redline { bold(RED) } else { bold(AMBER) };
    let rpm = format!("{:>6}", thousands(sim.rpm()));
    put(buf, area.x, y, &rpm, number);
    put(buf, area.x + 7, y, "rpm", on(MUTED));
    let fires = format!("{:>3.0}", sim.combustions_per_second());
    put(buf, area.x + 14, y, &fires, bold(CREAM));
    put(buf, area.x + 18, y, "combustions/s", on(MUTED));
    let ratio = format!("slow motion 1:{SLOW_MOTION:.0}");
    put_right(buf, area.right(), y, &ratio, on(MUTED));
}

/// One figure in the spec strip: a label over two lines of detail.
struct Spec {
    label: &'static str,
    width: u16,
    lines: [String; 2],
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

fn specs(engine: &Engine) -> [Spec; 6] {
    let at = |rpm: f64| format!("@ {} rpm", thousands(rpm));
    let power = engine
        .power
        .as_ref()
        .map(|f| [format!("{} PS", trim(f.value.ps)), at(f.value.rpm)]);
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
    let per_litre = engine
        .ps_per_litre()
        .map(|n| [format!("{n:.1} PS"), String::new()]);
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

fn draw_keys(buf: &mut Buffer, mut x: u16, y: u16) {
    for (key, action) in KEYS {
        put(buf, x, y, key, bold(AMBER));
        x += width(key) + 1;
        put(buf, x, y, action, on(MUTED));
        x += width(action) + 3;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The app with only the 2JZ-GTE.
    fn app() -> App {
        app_with("2JZ-GTE")
    }

    fn app_with(code: &str) -> App {
        let mut engines = crate::data::load().unwrap();
        engines.retain(|e| e.code == code);
        App::new(engines)
    }

    fn render(app: &App, w: u16, h: u16) -> Buffer {
        let mut buf = Buffer::empty(Rect::new(0, 0, w, h));
        draw(app, &mut buf);
        buf
    }

    /// The screen as text. A wide character hides the cell after it.
    fn lines(buf: &Buffer) -> Vec<String> {
        (0..buf.area.height)
            .map(|y| {
                let mut line = String::new();
                let mut x = 0;
                while x < buf.area.width {
                    let symbol = buf[(x, y)].symbol();
                    line.push_str(symbol);
                    x += width(symbol).max(1);
                }
                line
            })
            .collect()
    }

    #[test]
    fn every_line_is_exactly_as_wide_as_the_terminal() {
        for engine in crate::data::load().unwrap() {
            let mut a = App::new(vec![engine]);
            for (w, h) in [(80, 24), (81, 25), (100, 30), (200, 60)] {
                for _ in 0..12 {
                    a.advance(0.05);
                    for line in lines(&render(&a, w, h)) {
                        assert_eq!(width(&line), w, "{line}");
                    }
                }
            }
        }
    }

    #[test]
    fn every_engine_labels_all_its_cylinders_and_strokes() {
        for engine in crate::data::load().unwrap() {
            let mut a = App::new(vec![engine]);
            let mut seen = String::new();
            for _ in 0..400 {
                a.advance(0.05);
                seen.push_str(&lines(&render(&a, 80, 24))[4..14].join("\n"));
            }
            let code = &a.engine().code;
            for n in 1..=a.engine().layout.cylinders() {
                assert!(seen.contains(&format!(" {n} ")), "{code}: no number {n}");
            }
            for stroke in ["INT", "CMP|COMPRESS", "PWR|POWER", "EXH"] {
                assert!(
                    stroke.split('|').any(|s| seen.contains(s)),
                    "{code}: no {stroke}"
                );
            }
        }
    }

    #[test]
    fn an_unconfirmed_redline_never_shows_a_red_zone() {
        let mut a = app_with("SR20DET");
        a.sim.throttle(10_000.0);
        for _ in 0..400 {
            a.advance(0.025);
        }
        let buf = render(&a, 80, 24);
        let text = lines(&buf).join("\n");
        assert!(text.contains("redline not confirmed"));
        assert!(text.contains("6,400 rpm"), "stops at the power peak");
        let tachometer = 14;
        for x in 19..80 {
            let cell = &buf[(x, tachometer)];
            assert_ne!(cell.fg, color(RED));
            assert_ne!(cell.bg, color(theme::RED_TRACK));
        }
    }

    #[test]
    fn a_rotary_shows_rotors_instead_of_bore_and_stroke() {
        let text = lines(&render(&app_with("13B-REW"), 80, 24)).join("\n");
        assert!(text.contains("2 × 654 cc") && text.contains("every 180°"));
        assert!(!text.contains("BORE"));
    }

    #[test]
    fn shows_every_part_of_the_screen_at_80x24() {
        let text = lines(&render(&app(), 80, 24)).join("\n");
        for part in [
            "tenka 点火",
            "2JZ-GTE  Toyota Supra RZ (JZA80)",
            "sequential twin turbos.",
            "650 rpm",
            "32 combustions/s",
            "slow motion 1:60",
            "280 PS",
            "@ 5,600 rpm",
            "451 N·m",
            "@ 3,600 rpm",
            "2,997 cc",
            "86.0 × 86.0 mm",
            "1-5-3-6-2-4",
            "93.4 PS",
            "in the United States.",
            "Toyota catalogue (toyota.jp), Japan 1997",
            "q quit",
        ] {
            assert!(text.contains(part), "missing {part:?} in\n{text}");
        }
    }

    #[test]
    fn all_four_strokes_are_labelled() {
        let text = lines(&render(&app(), 80, 24)).join("\n");
        for stroke in ["INTAKE", "COMPRESS", "POWER", "EXHAUST"] {
            assert!(text.contains(stroke), "missing {stroke}");
        }
    }

    #[test]
    fn texts_of_every_engine_fit_an_80_column_terminal() {
        for e in crate::data::load().unwrap() {
            let right = MIN_WIDTH - LIST_WIDTH - 3;
            assert!(width(&e.code) <= 9, "{}", e.code);
            let title = format!("{}  {} {}", e.code, e.maker, e.car);
            assert!(width(&title) <= right, "{title}");
            assert!(width(&e.description) <= right, "{}", e.description);
            if let Some(fact) = &e.fact {
                assert!(width(&fact.text) <= MIN_WIDTH - 10, "{}", fact.text);
            }
            for spec in specs(&e) {
                for line in &spec.lines {
                    assert!(width(line) <= spec.width, "{line}");
                }
            }
        }
    }

    #[test]
    fn missing_figures_say_not_confirmed() {
        let mut a = app();
        a.engines[0].torque = None;
        let screen = lines(&render(&a, 80, 24));
        assert!(!screen.join("\n").contains("N·m"));
        assert!(screen[19].contains("not"));
        assert!(screen[20].contains("confirmed"));
    }

    #[test]
    fn small_terminals_get_a_message_instead_of_a_broken_screen() {
        for (w, h) in [(79, 24), (80, 23), (20, 5), (3, 1), (1, 1)] {
            render(&app(), w, h);
        }
        let text = lines(&render(&app(), 60, 20)).join("\n");
        assert!(text.contains("needs 80x24"));
    }

    #[test]
    fn redline_lights_up() {
        let mut a = app();
        a.sim.throttle(10_000.0);
        for _ in 0..400 {
            a.advance(0.025);
        }
        let text = lines(&render(&a, 80, 24)).join("\n");
        assert!(text.contains("REDLINE ") && text.contains("6,800 rpm"));
        assert!(text.contains("340 combustions/s"));
    }

    #[test]
    fn numbers_are_formatted() {
        assert_eq!(thousands(650.0), "650");
        assert_eq!(thousands(6800.0), "6,800");
        assert_eq!(trim(280.0), "280");
        assert_eq!(trim(41.5), "41.5");
    }
}
