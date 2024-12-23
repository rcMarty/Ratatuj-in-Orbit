use clap::Parser;
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;

use crate::{
    app::{App, AppResult},
    event::{Event, EventHandler},
    handler::handle_key_events,
    tui::Tui,
};
mod app;
mod event;
mod handler;
mod tui;
mod ui;
mod api;
mod consola;
mod data;


fn get_args() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        return Some(args[1].clone());
    }
    None
}

#[tokio::main]
async fn main() -> AppResult<()> {


    //load from startup parameters file where is token via serde
    let path_to_token = get_args();
    // let path_to_token = Some("token.txt".to_string());
    // Create an application.
    let mut app = App::new(path_to_token);

    // Initialize the terminal user interface.
    let backend = CrosstermBackend::new(io::stdout());
    let terminal = Terminal::new(backend)?;
    let events = EventHandler::new(250);
    let mut tui = Tui::new(terminal, events);
    tui.init()?;

    while app.running {
        tui.draw(&mut app)?;
        //handle_key_events(key_event, &mut app).await?;
        match tui.events.next().await? {
            Event::Tick => app.tick(),
            Event::Key(key_event) => handle_key_events(key_event, &mut app).await?,
            Event::Mouse(_) => {}
            Event::Resize(_, _) => {}
        }
    }

    // Exit the user interface.
    tui.exit()?;
    Ok(())
}