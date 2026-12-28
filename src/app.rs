//! Application state and keyboard controls.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::data::{Engine, Layout};
use crate::garage::Garage;
use crate::sim::{DEFAULT_IDLE, Kind, Sim};

/// Change in rpm for one press of the up or down key.
const THROTTLE_STEP: f64 = 200.0;
/// How long the gas stays down after a press, in seconds. Most terminals only
/// repeat a held key and never say when it is let go, so the pedal comes up once
/// the repeats stop. The first repeat takes longer to arrive than the others.
const FIRST_REPEAT: f64 = 0.7;
const NEXT_REPEAT: f64 = 0.2;
/// Length of the opening screen, in seconds.
pub const INTRO_TIME: f64 = 0.8;
/// How long a message stays in the title bar, in seconds.
const NOTICE_TIME: f64 = 4.0;
/// Longest search text. It has to fit the engine list.
const MAX_QUERY: usize = 14;

/// What the screen is showing.
pub enum View {
    /// The opening screen. It ends by itself or with any key.
    Intro { elapsed: f64 },
    /// One engine with all its figures.
    Engine,
    /// The selected engine next to another one, at the same rpm.
    Compare { other: usize, sim: Sim },
    /// The collection, with a cursor on one engine.
    Garage { cursor: usize },
    /// Typing in the search box above the engine list.
    Search { query: String, cursor: usize },
}

/// A short message in the title bar.
pub struct Notice {
    pub text: String,
    pub is_error: bool,
    left: f64,
}

pub struct App {
    pub engines: Vec<Engine>,
    pub selected: usize,
    pub sim: Sim,
    pub view: View,
    pub garage: Garage,
    pub notice: Option<Notice>,
    /// Seconds until the gas pedal comes up. Zero when it is up.
    gas: f64,
    /// Whether this terminal has shown that it reports held and released keys.
    reports_release: bool,
    pub paused: bool,
    pub quit: bool,
}

impl App {
    /// `engines` must not be empty.
    pub fn new(engines: Vec<Engine>, garage: Garage) -> Self {
        let sim = start(&engines[0]);
        App {
            engines,
            selected: 0,
            sim,
            view: View::Engine,
            garage,
            notice: None,
            gas: 0.0,
            reports_release: false,
            paused: false,
            quit: false,
        }
    }

    pub fn engine(&self) -> &Engine {
        &self.engines[self.selected]
    }

    /// Number of engines in the garage, leaving out codes from other versions.
    pub fn collected(&self) -> usize {
        let collected = |e: &&Engine| self.garage.contains(&e.code);
        self.engines.iter().filter(collected).count()
    }

    pub fn show_error(&mut self, text: String) {
        self.notice = Some(Notice {
            text,
            is_error: true,
            left: 2.0 * NOTICE_TIME,
        });
    }

    pub fn play_intro(&mut self) {
        self.view = View::Intro { elapsed: 0.0 };
    }

    pub fn advance(&mut self, dt: f64) {
        // Everything else waits, so that no message is missed.
        if let View::Intro { elapsed } = &mut self.view {
            *elapsed += dt;
            if *elapsed >= INTRO_TIME {
                self.view = View::Engine;
            }
            return;
        }
        if let Some(notice) = &mut self.notice {
            notice.left -= dt;
            if notice.left <= 0.0 {
                self.notice = None;
            }
        }
        if self.paused {
            return;
        }
        let gas = self.gas > 0.0;
        self.gas = (self.gas - dt).max(0.0);
        self.sim.set_gas(gas);
        self.sim.advance(dt);
        self.collect(self.selected, self.sim.rpm());
        if let View::Compare { other, sim } = &mut self.view {
            sim.set_gas(gas);
            sim.advance(dt);
            let (other, rpm) = (*other, sim.rpm());
            self.collect(other, rpm);
        }
    }

    /// Whether the screen changes without a key press.
    pub fn is_moving(&self) -> bool {
        !self.paused || self.notice.is_some()
    }

    /// Puts an engine in the garage once it is at its redline.
    fn collect(&mut self, index: usize, rpm: f64) {
        let engine = &self.engines[index];
        if rpm < engine.top_rpm() || self.garage.contains(&engine.code) {
            return;
        }
        let code = engine.code.clone();
        match self.garage.collect(&code) {
            Ok(_) => {
                let count = format!("{}/{}", self.collected(), self.engines.len());
                self.notice = Some(Notice {
                    text: format!("{code} is in your garage  {count}"),
                    is_error: false,
                    left: NOTICE_TIME,
                });
            }
            Err(error) => self.show_error(format!("garage not saved: {error}")),
        }
    }

    fn press_gas(&mut self) {
        if self.paused {
            return;
        }
        self.gas = if self.reports_release {
            f64::INFINITY
        } else if self.gas > 0.0 {
            self.gas.max(NEXT_REPEAT)
        } else {
            FIRST_REPEAT
        };
    }

    /// Lets the revs fall. Also for when the window loses the keyboard, as the
    /// key can then be let go without this program hearing of it.
    pub fn release_gas(&mut self) {
        self.gas = 0.0;
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            self.reports_release = true;
        }
        if key.kind == KeyEventKind::Release {
            if key.code == KeyCode::Char(' ') {
                self.release_gas();
            }
            return;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            if key.code == KeyCode::Char('c') {
                self.quit = true;
            }
            return;
        }
        // The key that ends the intro also does its usual job.
        if matches!(self.view, View::Intro { .. }) {
            self.view = View::Engine;
        }
        match self.view {
            View::Intro { .. } => {}
            View::Engine | View::Compare { .. } => self.on_driving_key(key.code),
            View::Garage { cursor } => self.on_garage_key(key.code, cursor),
            View::Search { .. } => self.on_search_key(key.code),
        }
    }

    fn on_driving_key(&mut self, key: KeyCode) {
        let comparing = matches!(self.view, View::Compare { .. });
        match key {
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Char('p') => {
                self.paused = !self.paused;
                self.release_gas();
            }
            KeyCode::Up => self.drive(|sim| sim.throttle(THROTTLE_STEP)),
            KeyCode::Down => self.drive(|sim| sim.throttle(-THROTTLE_STEP)),
            KeyCode::Char(' ') => self.press_gas(),
            KeyCode::Left => self.step(-1),
            KeyCode::Right => self.step(1),
            KeyCode::Char('c') | KeyCode::Esc if comparing => {
                self.view = View::Engine;
                self.sim = start(self.engine());
            }
            KeyCode::Char('c') if self.engines.len() > 1 => {
                self.compare_with((self.selected + 1) % self.engines.len());
            }
            KeyCode::Char('g') if !comparing => {
                self.view = View::Garage {
                    cursor: self.selected,
                };
            }
            KeyCode::Char('/') if !comparing => {
                self.view = View::Search {
                    query: String::new(),
                    cursor: 0,
                };
            }
            _ => {}
        }
    }

    /// Works the throttle of every engine on the screen.
    fn drive(&mut self, action: impl Fn(&mut Sim)) {
        if self.paused {
            return;
        }
        action(&mut self.sim);
        if let View::Compare { sim, .. } = &mut self.view {
            action(sim);
        }
    }

    /// Moves to the next engine, or to the next one to compare with.
    fn step(&mut self, by: isize) {
        let count = self.engines.len();
        let next = |from: usize| (from as isize + by).rem_euclid(count as isize) as usize;
        if let View::Compare { other, .. } = self.view {
            let mut to = next(other);
            if to == self.selected {
                to = next(to);
            }
            self.compare_with(to);
        } else {
            self.select(next(self.selected));
        }
    }

    fn select(&mut self, index: usize) {
        self.view = View::Engine;
        if index != self.selected {
            self.selected = index;
            self.sim = start(self.engine());
        }
    }

    /// Runs both engines over the range they share, so they stay at one rpm.
    fn compare_with(&mut self, other: usize) {
        let mut sims = [start(self.engine()), start(&self.engines[other])];
        let idle = sims[0].idle().max(sims[1].idle());
        let limit = sims[0].limit().min(sims[1].limit());
        for sim in &mut sims {
            sim.set_range(idle, limit);
        }
        let [mine, sim] = sims;
        self.sim = mine;
        self.view = View::Compare { other, sim };
    }

    fn on_garage_key(&mut self, key: KeyCode, cursor: usize) {
        let last = self.engines.len() - 1;
        let to = match key {
            KeyCode::Char('q') => {
                self.quit = true;
                return;
            }
            KeyCode::Char('g') | KeyCode::Esc => {
                self.view = View::Engine;
                return;
            }
            KeyCode::Enter => return self.select(cursor),
            // The garage has columns, filled from top to bottom.
            KeyCode::Up => cursor.saturating_sub(1),
            KeyCode::Down => (cursor + 1).min(last),
            KeyCode::Left => cursor.checked_sub(self.garage_rows()).unwrap_or(cursor),
            KeyCode::Right if cursor + self.garage_rows() <= last => cursor + self.garage_rows(),
            _ => cursor,
        };
        self.view = View::Garage { cursor: to };
    }

    /// Rows in each of the three garage columns.
    pub fn garage_rows(&self) -> usize {
        self.engines.len().div_ceil(3)
    }

    fn on_search_key(&mut self, key: KeyCode) {
        let found = self.search_results();
        let View::Search { query, cursor } = &mut self.view else {
            return;
        };
        match key {
            KeyCode::Esc => self.view = View::Engine,
            KeyCode::Enter => {
                if let Some(&index) = found.get(*cursor) {
                    self.select(index);
                }
            }
            KeyCode::Up => *cursor = cursor.saturating_sub(1),
            KeyCode::Down if *cursor + 1 < found.len() => *cursor += 1,
            KeyCode::Backspace => {
                query.pop();
                *cursor = 0;
            }
            KeyCode::Char(c) if query.len() < MAX_QUERY && (c.is_ascii_graphic() || c == ' ') => {
                query.push(c);
                *cursor = 0;
            }
            _ => {}
        }
    }

    /// Engines that match every word of the search, or all without a search.
    pub fn search_results(&self) -> Vec<usize> {
        let words: Vec<String> = match &self.view {
            View::Search { query, .. } => query.split_whitespace().map(simplify).collect(),
            _ => vec![],
        };
        let matches = |engine: &Engine| {
            let layout = engine.layout.name();
            let text = [&engine.code, &engine.maker, &engine.car, &layout].map(|t| simplify(t));
            let text = text.join(" ");
            words.iter().all(|word| text.contains(word))
        };
        (0..self.engines.len())
            .filter(|&i| matches(&self.engines[i]))
            .collect()
    }
}

/// Drops case and punctuation, so that "2jzgte" finds "2JZ-GTE".
fn simplify(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ')
        .collect::<String>()
        .to_ascii_lowercase()
}

/// A new engine, idling.
fn start(engine: &Engine) -> Sim {
    let kind = match engine.layout {
        Layout::Rotary { .. } => Kind::Rotary,
        _ => Kind::Piston,
    };
    let idle = engine.idle.as_ref().map_or(DEFAULT_IDLE, |f| f.value.rpm);
    let order = match &engine.firing_order {
        Some(f) => f.value.order.clone(),
        None => engine.layout.typical_order(),
    };
    Sim::new(kind, idle, engine.top_rpm(), order)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        App::new(crate::data::load().unwrap(), Garage::default())
    }

    fn press(app: &mut App, code: KeyCode) {
        app.on_key(KeyEvent::from(code));
    }

    fn type_text(app: &mut App, text: &str) {
        for c in text.chars() {
            press(app, KeyCode::Char(c));
        }
    }

    fn send(app: &mut App, code: KeyCode, kind: KeyEventKind) {
        app.on_key(KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind));
    }

    /// Holds the gas in a terminal that only repeats keys, with typical timing.
    fn hold_gas(app: &mut App, seconds: f64) {
        press(app, KeyCode::Char(' '));
        run(app, 0.5);
        for _ in 0..((seconds - 0.5) / 0.1) as usize {
            press(app, KeyCode::Char(' '));
            run(app, 0.1);
        }
    }

    fn run(app: &mut App, seconds: f64) {
        for _ in 0..(seconds * 40.0) as usize {
            app.advance(1.0 / 40.0);
        }
    }

    #[test]
    fn up_and_down_set_the_revs() {
        let mut a = app();
        let idle = a.sim.rpm();
        for _ in 0..5 {
            press(&mut a, KeyCode::Up);
        }
        run(&mut a, 3.0);
        assert_eq!(a.sim.rpm(), idle + 1000.0);
        for _ in 0..9 {
            press(&mut a, KeyCode::Down);
        }
        run(&mut a, 3.0);
        assert_eq!(a.sim.rpm(), idle);
    }

    #[test]
    fn the_intro_ends_by_itself() {
        let mut a = app();
        a.play_intro();
        a.show_error("must be seen after the intro".into());
        run(&mut a, INTRO_TIME - 0.1);
        assert!(matches!(a.view, View::Intro { .. }));
        run(&mut a, 0.2);
        assert!(matches!(a.view, View::Engine));
        assert!(a.notice.is_some());
    }

    #[test]
    fn any_key_skips_the_intro_and_still_works() {
        let mut a = app();
        a.play_intro();
        // Letting go of the Enter key that started the program is not a press.
        send(&mut a, KeyCode::Enter, KeyEventKind::Release);
        assert!(matches!(a.view, View::Intro { .. }));
        press(&mut a, KeyCode::Char('g'));
        assert!(matches!(a.view, View::Garage { .. }));

        a.play_intro();
        press(&mut a, KeyCode::Char('q'));
        assert!(a.quit);
    }

    #[test]
    fn pause_freezes_the_engine() {
        let mut a = app();
        press(&mut a, KeyCode::Char('p'));
        press(&mut a, KeyCode::Char(' '));
        run(&mut a, 1.0);
        assert!(a.sim.at_idle());
        press(&mut a, KeyCode::Char('p'));
        press(&mut a, KeyCode::Char(' '));
        run(&mut a, 1.0);
        assert!(!a.sim.at_idle());
    }

    #[test]
    fn q_and_ctrl_c_quit_but_key_release_does_not() {
        let mut a = app();
        let mut release = KeyEvent::from(KeyCode::Char('q'));
        release.kind = KeyEventKind::Release;
        a.on_key(release);
        assert!(!a.quit);
        press(&mut a, KeyCode::Char('q'));
        assert!(a.quit);

        let mut a = app();
        press(&mut a, KeyCode::Char('/'));
        a.on_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(a.quit);
    }

    #[test]
    fn holding_space_revs_until_the_repeats_stop() {
        let mut a = app();
        let mut last = a.sim.rpm();
        press(&mut a, KeyCode::Char(' '));
        // Nothing arrives for half a second, but the revs keep climbing.
        for _ in 0..5 {
            run(&mut a, 0.1);
            assert!(a.sim.rpm() > last);
            last = a.sim.rpm();
        }
        hold_gas(&mut a, 3.0);
        assert!(a.sim.at_redline());
        run(&mut a, 0.4);
        assert!(!a.sim.at_redline());
        run(&mut a, 5.0);
        assert!(a.sim.at_idle());
    }

    #[test]
    fn letting_go_works_at_once_where_the_terminal_reports_it() {
        let space = KeyCode::Char(' ');
        let mut a = app();
        send(&mut a, space, KeyEventKind::Press);
        send(&mut a, space, KeyEventKind::Repeat);
        // No more repeats, as when another key is pressed as well.
        run(&mut a, 4.0);
        assert!(a.sim.at_redline());
        send(&mut a, space, KeyEventKind::Release);
        run(&mut a, 0.05);
        assert!(!a.sim.at_redline());

        // The window loses the keyboard while the gas is down.
        send(&mut a, space, KeyEventKind::Press);
        run(&mut a, 4.0);
        a.release_gas();
        run(&mut a, 6.0);
        assert!(a.sim.at_idle());
    }

    #[test]
    fn letting_go_returns_to_the_revs_set_with_the_arrows() {
        let mut a = app();
        let idle = a.sim.rpm();
        for _ in 0..5 {
            press(&mut a, KeyCode::Up);
        }
        hold_gas(&mut a, 4.0);
        assert!(a.sim.at_redline());
        run(&mut a, 6.0);
        assert_eq!(a.sim.rpm(), idle + 1000.0);
    }

    #[test]
    fn every_engine_can_be_collected_by_holding_the_gas() {
        let mut a = app();
        for n in 0..a.engines.len() {
            assert_eq!(a.collected(), n);
            hold_gas(&mut a, 4.0);
            let code = a.engine().code.clone();
            assert!(a.garage.contains(&code), "{code}");
            press(&mut a, KeyCode::Right);
        }
        assert_eq!(a.selected, 0, "the list wraps around");
    }

    #[test]
    fn revving_below_redline_collects_nothing() {
        let mut a = app();
        for _ in 0..10 {
            press(&mut a, KeyCode::Up);
        }
        run(&mut a, 3.0);
        assert_eq!(a.collected(), 0);
    }

    #[test]
    fn compared_engines_share_one_rpm() {
        let mut a = app();
        press(&mut a, KeyCode::Char('c'));
        for _ in 0..a.engines.len() {
            for step in 0..100 {
                if step < 60 {
                    press(&mut a, KeyCode::Char(' '));
                }
                a.advance(1.0 / 40.0);
                let View::Compare { other, sim } = &a.view else {
                    panic!("left the comparison");
                };
                assert_eq!(a.sim.rpm(), sim.rpm());
                assert_ne!(a.selected, *other);
                assert!(sim.rpm() <= a.engine().top_rpm().min(a.engines[*other].top_rpm()));
            }
            press(&mut a, KeyCode::Right);
        }
        press(&mut a, KeyCode::Char('c'));
        assert!(matches!(a.view, View::Engine));
        assert_eq!(a.sim.limit(), a.engine().top_rpm());
    }

    #[test]
    fn search_ignores_case_and_punctuation() {
        let mut a = app();
        press(&mut a, KeyCode::Char('/'));
        type_text(&mut a, "2jzg");
        assert_eq!(a.search_results().len(), 1);
        press(&mut a, KeyCode::Enter);
        assert_eq!(a.engine().code, "2JZ-GTE");
        assert!(matches!(a.view, View::Engine));

        for (query, code) in [("mazda rotor", "13B-REW"), ("flat-4", "EJ207")] {
            press(&mut a, KeyCode::Char('/'));
            type_text(&mut a, query);
            press(&mut a, KeyCode::Enter);
            assert_eq!(a.engine().code, code);
        }
    }

    #[test]
    fn search_can_be_cancelled_or_find_nothing() {
        let mut a = app();
        press(&mut a, KeyCode::Char('/'));
        // The control keys are just letters here.
        type_text(&mut a, "qpgc and much more text than fits");
        assert!(!a.quit && !a.paused);
        assert!(a.search_results().is_empty());
        press(&mut a, KeyCode::Down);
        press(&mut a, KeyCode::Enter);
        assert!(matches!(a.view, View::Search { .. }));
        press(&mut a, KeyCode::Esc);
        assert_eq!(a.selected, 0);
        assert!(matches!(a.view, View::Engine));
    }

    #[test]
    fn the_garage_cursor_stays_inside_and_opens_an_engine() {
        let mut a = app();
        press(&mut a, KeyCode::Char('g'));
        for key in [KeyCode::Up, KeyCode::Left, KeyCode::Right, KeyCode::Down] {
            for _ in 0..40 {
                press(&mut a, key);
                let View::Garage { cursor } = a.view else {
                    panic!("left the garage");
                };
                assert!(cursor < a.engines.len());
            }
        }
        press(&mut a, KeyCode::Enter);
        assert_eq!(a.selected, a.engines.len() - 1);
    }
}
