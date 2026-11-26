use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, BorderType, Borders, Gauge, Row, Table},
};

use crate::collector::SystemInfo;

pub fn draw(f: &mut Frame, data: &SystemInfo) {
    let color: Color = Color::Rgb(180, 190, 254);
    let size: Rect = f.area();

    let block = Block::default()
        .title("top")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(color));

    let inner = block.inner(size);
    let top = Constraint::Length(3);
    let bottom = Constraint::Min(0);
    let vertical_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([top, bottom])
        .split(inner);
    let top_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(vertical_chunks[0]);
    let cpu_gauge: Gauge<'_> = Gauge::default()
        .block(
            Block::default()
                .title("CPU")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(color)),
        )
        .gauge_style(Style::default().fg(color))
        .percent(data.cpu_usage.clamp(0.0, 100.0) as u16)
        .label(format!("{:.1}", data.cpu_usage));
    let memory_percent = if data.total_memory > 0.0 {
        ((data.used_memory / data.total_memory) * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let memory_gauge: Gauge<'_> = Gauge::default()
        .block(
            Block::default()
                .title("Memory")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(color)),
        )
        .gauge_style(Style::default().fg(color))
        .percent(memory_percent as u16)
        .label(format!(
            "{:.1} / {:.1} GB",
            data.used_memory, data.total_memory
        ));

    let header = Row::new(["PID", "Name", "CPU %", "Memory"]).style(Style::default().fg(color));
    let rows = data.processes.iter().map(|p| {
        Row::new(vec![
            p.pid.to_string(),
            p.name.clone(),
            format!("{:.1}%", p.cpu_usage),
            format!("{} MB", p.memory),
        ])
    });
    let widths = [
        Constraint::Length(8),
        Constraint::Min(20),
        Constraint::Length(10),
        Constraint::Length(12),
    ];
    let table = Table::new(rows, widths).header(header).block(
        Block::default()
            .title("Processes")
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(color)),
    );

    f.render_widget(block, size);
    f.render_widget(cpu_gauge, top_chunks[0]);
    f.render_widget(memory_gauge, top_chunks[1]);
    f.render_widget(table, vertical_chunks[1]);
}
