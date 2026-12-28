use std::error::Error;
use std::io::{self, IsTerminal};
use std::panic;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{
    self, DisableFocusChange, EnableFocusChange, Event, KeyboardEnhancementFlags,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::execute;

use tenka::app::App;
use tenka::garage::{self, Garage};
use tenka::{data, ui};

const FRAME: Duration = Duration::from_millis(25);
/// How often to look for a kill signal while nothing moves on the screen.
const REST: Duration = Duration::from_millis(200);

const HELP: &str = "\
tenka 点火 - explore and rev legendary JDM engines

Usage: tenka

Needs a terminal of at least 80x24. Press q to quit.

  -h, --help     Show this help
  -V, --version  Show the version";

fn main() -> ExitCode {
    let argument = std::env::args_os().nth(1);
    match argument.as_ref().map(|a| a.to_string_lossy()).as_deref() {
        None => {}
        Some("-h" | "--help") => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version") => {
            println!("tenka {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some(other) => {
            eprintln!("tenka: unknown option {other:?}\n\n{HELP}");
            return ExitCode::from(2);
        }
    }
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("tenka: {error}");
            ExitCode::FAILURE
        }
    }
}

fn start() -> Result<(), Box<dyn Error>> {
    if !io::stdout().is_terminal() || !io::stdin().is_terminal() {
        return Err("run this in a terminal, not through a pipe".into());
    }
    let (garage, problem) = Garage::open(garage::default_path());
    let mut app = App::new(data::load()?, garage);
    if let Some(problem) = problem {
        app.show_error(problem);
    }
    app.play_intro();

    // A kill signal or a closed window ends the loop, so the terminal is
    // restored on that path too.
    let stop = Arc::new(AtomicBool::new(false));
    let on_signal = Arc::clone(&stop);
    ctrlc::set_handler(move || on_signal.store(true, Ordering::Relaxed))?;

    // `try_init` also installs a panic hook that restores the terminal.
    let result = ratatui::try_init().and_then(|terminal| {
        watch_keys();
        let restore_screen = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            unwatch_keys();
            restore_screen(info);
        }));
        run(terminal, app, &stop)
    });
    unwatch_keys();
    ratatui::restore();
    Ok(result?)
}

/// Asks the terminal to tell when a key is let go, for the gas pedal, and when
/// the window loses the keyboard. Terminals that cannot do this ignore it.
fn watch_keys() {
    let _ = execute!(io::stdout(), EnableFocusChange);
    // Windows always reports key releases.
    if cfg!(not(windows)) {
        let flags = KeyboardEnhancementFlags::all();
        let _ = execute!(io::stdout(), PushKeyboardEnhancementFlags(flags));
    }
}

/// Has to run before leaving the full screen, which has key settings of its own.
fn unwatch_keys() {
    if cfg!(not(windows)) {
        let _ = execute!(io::stdout(), PopKeyboardEnhancementFlags);
    }
    let _ = execute!(io::stdout(), DisableFocusChange);
}

fn run(mut terminal: DefaultTerminal, mut app: App, stop: &AtomicBool) -> io::Result<()> {
    let true_color = ui::theme::has_true_color();
    let mut last = Instant::now();
    while !app.quit && !stop.load(Ordering::Relaxed) {
        let now = Instant::now();
        // After a long stall, such as a suspended laptop, carry on gently.
        app.advance((now - last).as_secs_f64().min(0.1));
        last = now;

        terminal.draw(|frame| {
            let buffer = frame.buffer_mut();
            ui::draw(&app, buffer);
            if !true_color {
                ui::theme::reduce_to_256(buffer);
            }
        })?;

        #[cfg(debug_assertions)]
        if std::env::var_os("TENKA_TEST_CRASH").is_some() {
            panic!("crash requested by TENKA_TEST_CRASH");
        }

        // Handle keys until the next frame is due. The time limit also holds
        // when keys arrive faster than they can be handled.
        loop {
            let moving = app.is_moving();
            let wait = if moving { FRAME } else { REST };
            let left = wait.saturating_sub(now.elapsed());
            if event::poll(left)? {
                match event::read()? {
                    Event::Key(key) => app.on_key(key),
                    Event::FocusLost => app.release_gas(),
                    _ => {}
                }
                // A paused screen only changes after a key or a resize.
                if !moving || app.quit {
                    break;
                }
            }
            if now.elapsed() >= wait {
                break;
            }
        }
    }
    Ok(())
}
