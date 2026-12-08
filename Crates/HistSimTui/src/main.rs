//! Binary entry point: terminal setup and teardown plus the input/draw loop.

use std::io;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crossterm::event::{self, Event, KeyEventKind};
use histsim_tui::app::App;
use histsim_tui::ui;

/// Longest wait for input; keeps the clock and screen refreshing.
const FRAME_BUDGET: Duration = Duration::from_millis(33);

fn main() -> io::Result<()> {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1840);
    // `init` enters the alternate screen and installs a panic hook that restores the terminal.
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, App::new(seed));
    ratatui::restore();
    result
}

fn run(terminal: &mut ratatui::DefaultTerminal, mut app: App) -> io::Result<()> {
    let mut last_frame = Instant::now();
    while !app.should_quit {
        let now = Instant::now();
        app.advance(now - last_frame);
        last_frame = now;
        terminal.draw(|frame| ui::draw(frame, &app))?;
        if event::poll(FRAME_BUDGET)? {
            // Windows also reports key releases; only presses count.
            if let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
            {
                app.handle_key(key);
            }
        }
    }
    Ok(())
}
