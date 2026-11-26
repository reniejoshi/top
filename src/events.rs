use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use std::io::Result;
use std::time::Duration;

pub enum Action {
    Quit,
    None,
}

pub fn handle_events(tick: Duration) -> Result<Action> {
    if event::poll(tick)? {
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => return Ok(Action::Quit),
                    _ => {}
                }
            }
        }
    }

    Ok(Action::None)
}
