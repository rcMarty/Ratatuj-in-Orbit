use crate::app::{App, InputMode};
use crate::data::DataDisplayDisplaying;
use crossterm::style::Attribute::Bold;
use ratatui::layout::Alignment::Center;
use ratatui::layout::{Constraint, Direction, Layout, Position, Rect};
use ratatui::prelude::{Color, Style, Stylize};
use ratatui::widgets::BorderType::Double;
use ratatui::widgets::{Borders, Padding, Wrap};
use ratatui::{
    widgets::{Block, Paragraph},
    Frame,
};
use std::rc::Rc;

/// Renders the user interface widgets.
pub fn render(app: &mut App, frame: &mut Frame) {
    let [main_data, command_line ] = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Min(1), // Console and data
                Constraint::Length(3), // Input line
            ]
                .as_ref(),
        )
        .areas(frame.area());

    let [consola, data_rect] = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage(50), // Left half (console)
                Constraint::Percentage(50), // Right half (data)
            ]
                .as_ref(),
        )
        .areas(main_data);


    consola_r(app, frame, consola);
    data(app, frame, data_rect);
    input_line(app, frame, command_line);
}


fn consola_r(app: &mut App, frame: &mut Frame, render_chunk: Rect) {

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
        .wrap(Wrap { trim: true });

    frame.render_widget(console, render_chunk);
}


fn data(app: &mut App, frame: &mut Frame, render_chunk: Rect) {
    // Right panel: Data display

    let [menu, data] = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Length(3), // Buttons
                Constraint::Min(1),    // Data
            ]
                .as_ref(),
        )
        .areas(render_chunk);

    // Split the buttons part into four horizontal chunks
    let button_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage(25),
                Constraint::Percentage(25),
                Constraint::Percentage(25),
                Constraint::Percentage(25),
            ]
                .as_ref(),
        )
        .split(menu);

    // Render the buttons
    tabs_buttons(app, frame, button_chunks);


    let output = match app.data_display_displaying {
        DataDisplayDisplaying::Welcome => app.data_display.borrow().welcome_message.clone(),
        DataDisplayDisplaying::Systems => app.data_display.borrow().systems_data.clone(),
        DataDisplayDisplaying::Agent => app.data_display.borrow().agent_data().join("\n"),
        DataDisplayDisplaying::Loans => app.data_display.borrow().contracts_data.clone(),
        DataDisplayDisplaying::Fleet => app.data_display.borrow().ships_data.clone(),
    };

    let data_display = Paragraph::new(output)
        .block(Block::default().title("Data").borders(Borders::ALL))
        .style(Style::default().fg(Color::Green));

    frame.render_widget(data_display, data);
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


fn tabs_buttons(app: &mut App, frame: &mut Frame, render_chunk: Rc<[Rect]>) {
    let buttons = [
        ("Systems", DataDisplayDisplaying::Systems),
        ("Agent", DataDisplayDisplaying::Agent),
        ("Contracts", DataDisplayDisplaying::Loans),
        ("Ship", DataDisplayDisplaying::Fleet),
    ];

    for (i, (label, state)) in buttons.iter().enumerate() {
        let style = if app.data_display_displaying == *state {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Bold.into())
        } else {
            Style::default().fg(Color::Green)
        };

        let block = if app.data_display_displaying == *state {
            Block::default().borders(Borders::ALL).border_type(Double)
        } else {
            Block::default().borders(Borders::ALL)
        };

        let button = Paragraph::new(*label)
            .block(block)
            .style(style)
            .alignment(Center);

        frame.render_widget(button, render_chunk[i]);
    }
}
