use crate::app::{App, InputMode};
use crate::data::DataDisplayDisplaying;
use ratatui::layout::{Constraint, Direction, Layout, Position, Rect};
use ratatui::prelude::{Color, Style, Stylize};
use ratatui::widgets::{Borders, Padding};
use ratatui::{
    widgets::{Block, Paragraph},
    Frame,
};

/// Renders the user interface widgets.
pub fn render(app: &mut App, frame: &mut Frame) {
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


    console(app, frame, horizontal_chunks[0]);
    data(app, frame, horizontal_chunks[1]);
    input_line(app, frame, chunks[1]);
}


fn console(app: &mut App, frame: &mut Frame, render_chunk: Rect) {

    // Left panel: Console
    let height = (render_chunk.height - 2) as usize;
    let lines = app.consola.messages.len();
    let console_content = app.consola.messages.iter().rev().take(lines).cloned().rev().collect::<Vec<String>>().join("\n");
    let console = Paragraph::new(console_content)
        .block(Block::default()
            .title("Console")
            .borders(Borders::ALL)
            .padding(Padding::new(0, 0, (height as i32 - lines as i32).max(0) as u16, 0))
        )
        .style(Style::default().fg(Color::Green))

        ;

    frame.render_widget(console, render_chunk);
}


fn data(app: &mut App, frame: &mut Frame, render_chunk: Rect) {
    // Right panel: Data display

    let output = match app.consola.data_display.data_display_displaying {
        DataDisplayDisplaying::Welcome => app.consola.data_display.welcome_message.clone(),
        DataDisplayDisplaying::Systems => app.consola.data_display.systems_data.clone(),
        DataDisplayDisplaying::Agent => app.consola.data_display.agent_data().join("\n"),
        DataDisplayDisplaying::Loans => app.consola.data_display.contracts_data.clone(),
        DataDisplayDisplaying::Fleet => app.consola.data_display.ships_data.clone(),
    };

    let data_display = Paragraph::new(output)
        .block(Block::default().title("Data").borders(Borders::ALL))
        .style(Style::default().fg(Color::Green));

    frame.render_widget(data_display, render_chunk);
}

fn input_line(app: &mut App, frame: &mut Frame, render_chunk: Rect) {
    // Bottom panel: Input line
    let (msg, style) = match app.consola.input_mode {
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


    let input = Paragraph::new("> ".to_string() + app.consola.input.as_str())
        .style(style)
        .block(Block::default().title(msg).borders(Borders::ALL));
    frame.render_widget(input, render_chunk);


    if let InputMode::Editing = app.consola.input_mode {
        frame.set_cursor_position(
            Position {
                x: render_chunk.x + app.consola.character_index as u16 + 3,
                y: render_chunk.y + 1,
            }
        )
    }
}


