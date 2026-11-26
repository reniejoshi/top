mod collector;
mod events;
mod ui;

use collector::Collector;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use events::Action;
use ratatui::{Terminal, backend::CrosstermBackend};
use std::{
    io::{Stdout, stdout},
    panic,
    time::Duration,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    create_panic_hook();
    terminal::enable_raw_mode()?;
    let mut stdout: Stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

    let backend: CrosstermBackend<Stdout> = CrosstermBackend::new(stdout);
    let mut terminal: Terminal<CrosstermBackend<Stdout>> = Terminal::new(backend)?;
    let mut collector = Collector::new();
    let mut should_quit: bool = false;

    while !should_quit {
        let data = collector.collect();
        terminal.draw(|f| {
            ui::draw(f, &data);
        })?;

        if let Action::Quit = events::handle_events(Duration::from_millis(250))? {
            should_quit = true;
        }
    }

    terminal::disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(())
}

fn create_panic_hook() {
    let panic_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        let _ = terminal::disable_raw_mode();
        let _ = execute!(stdout(), LeaveAlternateScreen, DisableMouseCapture);
        panic_hook(panic_info);
    }));
}
