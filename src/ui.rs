use ratatui::{
    Frame,
    style::{Color, Style},
    widgets::{Block, BorderType, Borders},
};

use crate::collector::SystemInfo;

pub fn draw(f: &mut Frame, data: &SystemInfo) {
    let size = f.area();

    let block = Block::default()
        .title("top")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(180, 190, 254)));

    f.render_widget(block, size);
}
