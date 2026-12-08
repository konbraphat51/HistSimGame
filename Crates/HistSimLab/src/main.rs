//! Binary entry point of the lab launcher: terminal setup and the input/draw loop.

use std::io;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crossterm::event::{self, Event, KeyEventKind};
use histsim_lab::app::App;

/// Longest wait for input; keeps animated labs refreshing.
const FRAME_BUDGET: Duration = Duration::from_millis(33);

fn main() -> io::Result<()> {
    // Optional arguments: lab id to open directly and a seed, e.g. `histsim-lab heritage 42`.
    let direct = std::env::args().nth(1);
    let seed = std::env::args()
        .nth(2)
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(1)
        });
    let mut app = App::new(seed);
    if let Some(id) = direct {
        app.open_lab(&id);
    }
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, app);
    ratatui::restore();
    result
}

fn run(terminal: &mut ratatui::DefaultTerminal, mut app: App) -> io::Result<()> {
    let mut last = Instant::now();
    while !app.should_quit {
        let now = Instant::now();
        app.advance(now - last);
        last = now;
        terminal.draw(|frame| app.draw(frame))?;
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
