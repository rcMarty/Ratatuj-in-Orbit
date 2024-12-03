use crate::app::{App, InputMode};
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Position};
use ratatui::prelude::{Color, Line, Modifier, Span, Style, Stylize, Text};
use ratatui::widgets::{BorderType, Borders, Padding};
use ratatui::{
    widgets::{Block, Paragraph},
    Frame,
};

/// Renders the user interface widgets.
pub fn render(app: &mut App, frame: &mut Frame) {
    console(app, frame);
}


fn console(app: &mut App, frame: &mut Frame) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Min(1), // Console and data
                Constraint::Length(3), // Input line
            ]
                .as_ref(),
        )
        .split(frame.area());

    let horizontal_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage(50), // Left half (console)
                Constraint::Percentage(50), // Right half (data)
            ]
                .as_ref(),
        )
        .split(chunks[0]);


    // Left panel: Console
    let height = (horizontal_chunks[0].height - 2) as usize;
    let lines = app.messages.len() as i32;
    let console_content = app.messages.iter().rev().take(height).cloned().rev().collect::<Vec<String>>().join("\n");
    let console = Paragraph::new(console_content)
        .block(Block::default()
            .title("Console")
            .borders(Borders::ALL)
            .padding(Padding::new(0, 0, (height as i32 - lines).max(0) as u16, 0))
        )
        .style(Style::default().fg(Color::Green))

        ;

    frame.render_widget(console, horizontal_chunks[0]);

    // Right panel: Data display
    let data_display = Paragraph::new("Displaying Known Systems\nSymbol: OE\nName: Omicron Eridani")
        .block(Block::default().title("Data").borders(Borders::ALL))
        .style(Style::default().fg(Color::Green));

    frame.render_widget(data_display, horizontal_chunks[1]);

    // Bottom panel: Input line
    let (msg, style) = match app.input_mode {
        InputMode::Normal => (
            vec![
                "Press ".into(),
                "q".bold(),
                " to exit, ".into(),
                "e".bold(),
                " to start writing to".into(),
                " console".into(),
            ],
            Style::default(),
        ),
        InputMode::Editing => (
            vec![
                "Press ".into(),
                "Esc".bold(),
                " to stop editing, ".into(),
                "Enter".bold(),
                " to record the message".into(),
            ],
            Style::default().fg(Color::Yellow),
        ),
    };


    let input = Paragraph::new("> ".to_string() + app.input.as_str())
        .style(style)
        .block(Block::default().title(msg).borders(Borders::ALL));
    frame.render_widget(input, chunks[1]);


    if let InputMode::Editing = app.input_mode {
        frame.set_cursor_position(
            Position {
                x: chunks[1].x + app.character_index as u16 + 3,
                y: chunks[1].y + 1,
            }
        )
    }
}

