//! Application state and keyboard controls.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::data::{Engine, Layout};
use crate::sim::{DEFAULT_IDLE, DEFAULT_LIMIT, Kind, Sim};

/// Change in rpm for one press of the up or down key.
const THROTTLE_STEP: f64 = 200.0;

pub struct App {
    pub engines: Vec<Engine>,
    pub selected: usize,
    pub sim: Sim,
    pub paused: bool,
    pub quit: bool,
}

impl App {
    pub fn new(engines: Vec<Engine>) -> Self {
        let sim = start(&engines[0]);
        App {
            engines,
            selected: 0,
            sim,
            paused: false,
            quit: false,
        }
    }

    pub fn engine(&self) -> &Engine {
        &self.engines[self.selected]
    }

    pub fn advance(&mut self, dt: f64) {
        if !self.paused {
            self.sim.advance(dt);
        }
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        // Windows also reports key releases.
        if key.kind == KeyEventKind::Release {
            return;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            if key.code == KeyCode::Char('c') {
                self.quit = true;
            }
            return;
        }
        match key.code {
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Char('p') => self.paused = !self.paused,
            KeyCode::Left => self.select(-1),
            KeyCode::Right => self.select(1),
            KeyCode::Up if !self.paused => self.sim.throttle(THROTTLE_STEP),
            KeyCode::Down if !self.paused => self.sim.throttle(-THROTTLE_STEP),
            KeyCode::Char(' ') if !self.paused => self.sim.blip(),
            _ => {}
        }
    }

    fn select(&mut self, step: isize) {
        let count = self.engines.len() as isize;
        let next = (self.selected as isize + step).rem_euclid(count) as usize;
        if next != self.selected {
            self.selected = next;
            self.sim = start(&self.engines[next]);
        }
    }
}

/// A new engine, idling. Without a confirmed redline it revs to its power peak.
fn start(engine: &Engine) -> Sim {
    let kind = match engine.layout {
        Layout::Rotary { .. } => Kind::Rotary,
        _ => Kind::Piston,
    };
    let idle = engine.idle.as_ref().map_or(DEFAULT_IDLE, |f| f.value.rpm);
    let limit = engine
        .redline_rpm()
        .or(engine.power.as_ref().map(|f| f.value.rpm))
        .unwrap_or(DEFAULT_LIMIT);
    let order = match &engine.firing_order {
        Some(f) => f.value.order.clone(),
        None => engine.layout.typical_order(),
    };
    Sim::new(kind, idle, limit, order)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        App::new(crate::data::load().unwrap())
    }

    fn press(app: &mut App, code: KeyCode) {
        app.on_key(KeyEvent::from(code));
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
        a.on_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(a.quit);
    }
}
