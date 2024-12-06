use crate::app::{App, AppResult, InputMode};
use crate::data::DataDisplayDisplaying;
use crossterm::event::KeyEventKind;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Handles the key events and updates the state of [`App`].
pub async fn handle_key_events(key_event: KeyEvent, app: &mut App) -> AppResult<()> {
    match app.consola.input_mode {
        InputMode::Normal => match_normal_mode(key_event, app)?,
        InputMode::Editing if key_event.kind == KeyEventKind::Press => match_editing_mode(key_event, app).await?,
        InputMode::Editing => {}
    }

    match key_event.code {
        KeyCode::Char('c') | KeyCode::Char('C') => {
            if key_event.modifiers == KeyModifiers::CONTROL {
                app.quit();
            }
        }
        _ => {}
    }

    Ok(())
}


fn match_normal_mode(key_event: KeyEvent, app: &mut App) -> AppResult<()> {
    match_display_mode(key_event, app)?;

    match key_event.code {
        // Exit application on `ESC` or `q`
        KeyCode::Esc | KeyCode::Char('q') => {
            app.quit();
        }

        // input mode to consola
        KeyCode::Char('e') => {
            app.consola.input_mode = InputMode::Editing;
        }

        _ => {}
    }
    Ok(())
}

fn match_display_mode(key_event: KeyEvent, app: &mut App) -> AppResult<()> {
    match key_event.code {
        KeyCode::Char('w') => {
            app.consola.data_display.data_display_displaying = DataDisplayDisplaying::Welcome;
        }
        KeyCode::Char('s') => {
            app.consola.data_display.data_display_displaying = DataDisplayDisplaying::Systems;
        }
        KeyCode::Char('y') => {
            app.consola.data_display.data_display_displaying = DataDisplayDisplaying::Agent;
        }
        KeyCode::Char('l') => {
            app.consola.data_display.data_display_displaying = DataDisplayDisplaying::Loans;
        }
        KeyCode::Char('f') => {
            app.consola.data_display.data_display_displaying = DataDisplayDisplaying::Fleet;
        }
        KeyCode::Left => {
            app.consola.data_display.data_display_displaying.prev();
        }
        KeyCode::Right => {
            app.consola.data_display.data_display_displaying.next();
        }
        _ => {}
    }
    Ok(())
}

async fn match_editing_mode(key_event: KeyEvent, app: &mut App) -> AppResult<()> {
    match key_event.code {
        KeyCode::Enter => app.consola.submit_message().await,
        KeyCode::Char(c) => app.consola.enter_char(c),
        KeyCode::Backspace => app.consola.delete_char(),
        KeyCode::Left => app.consola.move_cursor_left(),
        KeyCode::Right => app.consola.move_cursor_right(),
        KeyCode::Esc => app.consola.input_mode = InputMode::Normal,
        _ => {}
    }
    Ok(())
}
