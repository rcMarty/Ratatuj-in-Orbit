use crate::app::{App, AppResult, InputMode};
use crate::data::DisplayState;
use crossterm::event::KeyEventKind;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Handles the key events and updates the state of [`App`].
pub async fn handle_key_events(key_event: KeyEvent, app: &mut App) -> AppResult<()> {
    match app.consola.input_mode {
        InputMode::Normal => match_normal_mode(key_event, app).await?,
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


async fn match_normal_mode(key_event: KeyEvent, app: &mut App) -> AppResult<()> {
    match_display_mode(key_event, app).await?;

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

async fn match_display_mode(key_event: KeyEvent, app: &mut App) -> AppResult<()> {
    match key_event.code {
        KeyCode::Char('w') => {
            app.display_state = DisplayState::Welcome;
        }
        KeyCode::Char('s') => {
            app.display_state = DisplayState::Systems;
        }
        KeyCode::Char('y') => {
            app.display_state = DisplayState::Agent;
        }
        KeyCode::Char('l') => {
            app.display_state = DisplayState::Contracts;
        }
        KeyCode::Char('f') => {
            app.display_state = DisplayState::Ship;
        }
        KeyCode::Left => {
            app.display_state.prev();
            app.load_data().await?;
        }
        KeyCode::Right => {
            app.display_state.next();
            app.load_data().await?;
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
