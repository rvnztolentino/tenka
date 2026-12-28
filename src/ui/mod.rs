//! The screen. Everything fits 80x24 and spreads out on larger terminals.

mod boxer;
mod compare;
mod drive;
mod garage;
mod inline;
mod intro;
mod rotary;
mod shapes;
pub mod theme;
mod vee;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Span;

use crate::app::{App, View};
use crate::data::{Engine, Layout};
use crate::sim::{SLOW_MOTION, Sim};
use theme::{AMBER, BACKGROUND, CREAM, MUTED, RED, Rgb, color, mix};

pub const MIN_WIDTH: u16 = 80;
pub const MIN_HEIGHT: u16 = 24;
const MAX_WIDTH: u16 = 100;
const MAX_HEIGHT: u16 = 30;

type Hints = &'static [(&'static str, &'static str)];

const ENGINE_KEYS: Hints = &[
    ("space", "gas"),
    ("↑↓", "rpm"),
    ("←→", "engine"),
    ("c", "compare"),
    ("g", "garage"),
    ("/", "search"),
    ("p", "pause"),
    ("q", "quit"),
];
const COMPARE_KEYS: Hints = &[
    ("space", "gas"),
    ("↑↓", "rpm"),
    ("←→", "other engine"),
    ("c", "back"),
    ("p", "pause"),
    ("q", "quit"),
];
const GARAGE_KEYS: Hints = &[
    ("↑↓←→", "look around"),
    ("enter", "start engine"),
    ("g", "back"),
    ("q", "quit"),
];
const SEARCH_KEYS: Hints = &[
    ("a-z", "code, maker, car or layout"),
    ("↑↓", "choose"),
    ("enter", "open"),
    ("esc", "cancel"),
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

/// Explains the asterisk that [`power_text`] adds.
const POWER_LIMIT_NOTE: &str = "* 280 PS was the agreed limit for Japanese cars until 2004";

fn power_text(engine: &Engine, ps: f64) -> String {
    let mark = if engine.is_at_power_limit() { "*" } else { "" };
    format!("{} PS{mark}", trim(ps))
}

/// The size a rotary's power per litre is based on. There is more than one way
/// to measure a rotary, so the maker's figure is spelled out.
fn litres_note(engine: &Engine) -> Option<String> {
    let cc = engine.displacement.as_ref()?.value.cc;
    matches!(engine.layout, Layout::Rotary { .. }).then(|| format!("at {:.1} L", cc / 1000.0))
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
    if let View::Intro { elapsed } = app.view {
        intro::draw(buf, area, elapsed, app.engines.len());
        return;
    }
    draw_title(buf, area, app);
    let hints = match &app.view {
        View::Intro { .. } => return,
        View::Engine => {
            drive::draw(buf, area, app);
            ENGINE_KEYS
        }
        View::Search { .. } => {
            drive::draw(buf, area, app);
            SEARCH_KEYS
        }
        View::Compare { other, sim } => {
            compare::draw(buf, area, app, &app.engines[*other], sim);
            COMPARE_KEYS
        }
        View::Garage { cursor } => {
            garage::draw(buf, area, app, *cursor);
            GARAGE_KEYS
        }
    };
    draw_keys(buf, area.x + 1, area.bottom() - 1, hints);
}

/// Draws a running engine to fit the area.
fn draw_engine(buf: &mut Buffer, area: Rect, engine: &Engine, sim: &Sim) {
    match engine.layout {
        Layout::Inline { cylinders } => inline::draw(buf, area, sim, cylinders),
        Layout::Boxer { cylinders } => boxer::draw(buf, area, sim, cylinders),
        Layout::Rotary { rotors } => rotary::draw(buf, area, sim, rotors),
        Layout::V {
            cylinders,
            angle,
            numbering,
        } => vee::draw(buf, area, sim, cylinders, angle, numbering),
    }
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
    let limited = match &app.view {
        View::Engine | View::Search { .. } => app.engine().is_at_power_limit(),
        View::Compare { other, .. } => {
            app.engine().is_at_power_limit() || app.engines[*other].is_at_power_limit()
        }
        View::Garage { .. } | View::Intro { .. } => false,
    };
    let single = matches!(app.view, View::Engine | View::Search { .. });
    let (text, style) = if app.paused {
        (" PAUSED ", on(BACKGROUND).bg(color(AMBER)))
    } else if let Some(notice) = &app.notice {
        let style = on(if notice.is_error { RED } else { AMBER });
        // Keep clear of the name, however long an error message is.
        let room = usize::from(area.width) - 14;
        let text: String = notice.text.chars().take(room).collect();
        put_right(buf, area.right() - 1, area.y, &text, style);
        return;
    } else if single && app.engine().redline.is_none() {
        // It revs to its power peak instead, and never shows a red zone.
        ("redline not confirmed: revs to its power peak", on(MUTED))
    } else if single && app.sim.at_redline() {
        (" REDLINE ", bold(CREAM).bg(color(RED)))
    } else if limited {
        (POWER_LIMIT_NOTE, on(MUTED))
    } else {
        return;
    };
    put_right(buf, area.right() - 1, area.y, text, style);
}

/// Draws the rpm bar with its scale. Without a confirmed redline there is no red
/// zone. The third row has room for more between the rpm and the ratio.
fn draw_tachometer(buf: &mut Buffer, area: Rect, sim: &Sim, confirmed: bool) {
    let cells = f64::from(area.width);
    // The scale ends on a full thousand and leaves room for a red zone.
    let full_scale = ((sim.limit() + 500.0) / 1000.0).ceil() * 1000.0;
    let lit = sim.rpm() / full_scale * cells;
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
    let ratio = format!("slow motion 1:{SLOW_MOTION:.0}");
    put_right(buf, area.right(), y, &ratio, on(MUTED));
}

fn draw_keys(buf: &mut Buffer, mut x: u16, y: u16, hints: Hints) {
    for (key, action) in hints {
        put(buf, x, y, key, bold(AMBER));
        x += width(key) + 1;
        put(buf, x, y, action, on(MUTED));
        x += width(action) + 2;
    }
}

#[cfg(test)]
mod tests {
    use super::drive::{LIST_WIDTH, specs};
    use super::*;
    use crate::garage::Garage;
    use ratatui::crossterm::event::{KeyCode, KeyEvent};
    use ratatui::style::Color;

    /// The app with only the 2JZ-GTE.
    fn app() -> App {
        app_with("2JZ-GTE")
    }

    fn app_with(code: &str) -> App {
        let mut engines = crate::data::load().unwrap();
        engines.retain(|e| e.code == code);
        App::new(engines, Garage::default())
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
            let mut a = App::new(vec![engine], Garage::default());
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
            let mut a = App::new(vec![engine], Garage::default());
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

    fn press(app: &mut App, keys: &str) {
        for c in keys.chars() {
            app.on_key(KeyEvent::from(KeyCode::Char(c)));
        }
    }

    fn all() -> App {
        App::new(crate::data::load().unwrap(), Garage::default())
    }

    #[test]
    fn other_views_are_exactly_as_wide_as_the_terminal_too() {
        for key in ["c", "g", "/", "/zzz"] {
            let mut a = all();
            press(&mut a, key);
            for step in 0..a.engines.len() {
                a.advance(0.05);
                let sizes = [(80, 24), (100, 30), (131, 47)];
                let (w, h) = sizes[step % sizes.len()];
                for line in lines(&render(&a, w, h)) {
                    assert_eq!(width(&line), w, "{line}");
                }
                a.on_key(KeyEvent::from(KeyCode::Right));
            }
            render(&a, 40, 10);
        }
    }

    #[test]
    fn comparison_shows_both_engines_and_their_figures() {
        let mut engines = crate::data::load().unwrap();
        engines.retain(|e| e.code == "4G63T" || e.code == "2JZ-GTE");
        let mut a = App::new(engines, Garage::default());
        press(&mut a, "c");
        let text = lines(&render(&a, 80, 24)).join("\n");
        for part in [
            "4G63T",
            "2JZ-GTE",
            "Supra RZ",
            "POWER",
            "PER LITRE",
            "93.4 PS",
        ] {
            assert!(text.contains(part), "missing {part:?} in\n{text}");
        }
        assert!(text.contains("limit set by 2JZ-GTE"), "{text}");
    }

    #[test]
    fn every_pair_of_engines_fits_the_comparison() {
        let mut a = all();
        for selected in 0..a.engines.len() {
            a.view = View::Engine;
            a.selected = selected;
            press(&mut a, "c");
            for _ in 1..a.engines.len() {
                let screen = lines(&render(&a, 80, 24));
                let View::Compare { other, .. } = a.view else {
                    panic!("left the comparison");
                };
                for engine in [&a.engines[selected], &a.engines[other]] {
                    assert!(screen[2].contains(&engine.code));
                    assert!(screen[3].contains(&engine.car), "{}", screen[3]);
                }
                a.on_key(KeyEvent::from(KeyCode::Right));
            }
        }
    }

    #[test]
    fn garage_counts_what_has_been_collected() {
        let mut a = all();
        for _ in 0..100 {
            press(&mut a, " ");
            a.advance(0.025);
        }
        let total = a.engines.len();
        let title = lines(&render(&a, 80, 24)).remove(0);
        assert!(title.contains("is in your garage"), "{title}");
        press(&mut a, "g");
        let text = lines(&render(&a, 80, 24)).join("\n");
        assert!(text.contains(&format!("1 of {total}")), "{text}");
        for engine in &a.engines {
            assert!(text.contains(&engine.code), "missing {}", engine.code);
        }
    }

    #[test]
    fn the_intro_sweeps_to_redline_and_back() {
        let mut a = all();
        a.play_intro();
        let mut lit = vec![];
        while matches!(a.view, View::Intro { .. }) {
            let buf = render(&a, 80, 24);
            assert!(lines(&buf).join("").contains("25 legendary JDM engines"));
            let is_lit = |c: &Color| *c == color(AMBER) || *c == color(RED);
            lit.push((0..80).filter(|&x| is_lit(&buf[(x, 11)].fg)).count());
            a.advance(0.025);
        }
        let top = lit.iter().position(|n| *n == 40).expect("reaches redline");
        assert!(lit[..top].is_sorted() && lit[top..].is_sorted_by(|a, b| a >= b));
        assert_eq!((lit[0], lit[lit.len() - 1]), (0, 0));
        // Too small a window still gets the usual message.
        a.play_intro();
        assert!(lines(&render(&a, 60, 20)).join("").contains("80"));
    }

    #[test]
    fn long_errors_stay_inside_the_title_bar() {
        let mut a = all();
        a.show_error("garage not saved: ".repeat(12));
        let title = lines(&render(&a, 80, 24)).remove(0);
        assert!(title.starts_with(" tenka 点火 "));
        assert_eq!(width(&title), 80);
    }

    #[test]
    fn search_filters_the_list() {
        let mut a = all();
        press(&mut a, "/honda");
        let text = lines(&render(&a, 80, 24)).join("\n");
        assert!(text.contains("/honda█") && text.contains("F20C"));
        assert!(!text.contains("RB26DETT"));
        press(&mut a, "zz");
        assert!(
            lines(&render(&a, 80, 24))
                .join("\n")
                .contains("nothing found")
        );
    }

    #[test]
    fn the_280_ps_mark_always_comes_with_its_note() {
        let mut limited = 0;
        for engine in crate::data::load().unwrap() {
            let ps = engine.power.as_ref().unwrap().value.ps;
            let a = App::new(vec![engine], Garage::default());
            let text = lines(&render(&a, 80, 24)).join("\n");
            assert_eq!(text.contains("280 PS* "), ps == 280.0, "{text}");
            assert_eq!(text.contains(POWER_LIMIT_NOTE), ps == 280.0, "{text}");
            limited += usize::from(ps == 280.0);
        }
        assert!(limited > 1);
    }

    #[test]
    fn a_comparison_explains_the_mark_and_the_rotary_size() {
        let mut engines = crate::data::load().unwrap();
        engines.retain(|e| e.code == "13B-REW" || e.code == "F20C");
        let mut a = App::new(engines, Garage::default());
        press(&mut a, "c");
        let text = lines(&render(&a, 80, 24)).join("\n");
        for part in ["280 PS* @", "214.1 PS at 1.3 L", POWER_LIMIT_NOTE] {
            assert!(text.contains(part), "missing {part:?} in\n{text}");
        }
        press(&mut a, "cg");
        let garage = lines(&render(&a, 80, 24)).join("\n");
        assert!(!garage.contains(POWER_LIMIT_NOTE));
    }
}
