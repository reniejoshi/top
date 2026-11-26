mod events;

use crossterm::{
    event::EnableMouseCapture,
    execute,
    terminal::{self, EnterAlternateScreen},
};
use events::Action;
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    style::{Color, Style},
    widgets::{Block, BorderType, Borders},
};
use std::{io::Stdout, time::Duration};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    terminal::enable_raw_mode()?;
    let mut stdout: Stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

    let backend: CrosstermBackend<Stdout> = CrosstermBackend::new(stdout);
    let mut terminal: Terminal<CrosstermBackend<Stdout>> = Terminal::new(backend)?;

    let mut should_quit: bool = false;
    while !should_quit {
        terminal.draw(|f| {
            let size = f.area();

            let block = Block::default()
                .title("top")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::Rgb(180, 190, 254)));

            f.render_widget(block, size);
        })?;

        if let Action::Quit = events::handle_events(Duration::from_millis(250))? {
            should_quit = true;
        }
    }

    Ok(())
}
