use crate::consola::Consola;
use crate::data::{DataDisplay, DisplayState};
use std::cell::RefCell;
use std::error;
use std::rc::Rc;

/// Application result type.
pub type AppResult<T> = std::result::Result<T, Box<dyn error::Error>>;

/// Application.
#[derive(Debug)]
pub struct App {
    pub running: bool,
    // input for console and so on
    pub consola: Consola,
    pub data_display: Rc<RefCell<DataDisplay>>,
    pub display_state: DisplayState,
}


#[derive(Debug)]
pub enum InputMode {
    Normal,
    Editing,
}

impl Default for App {
    fn default() -> Self {
        Self {
            running: true,
            consola: Consola::default(),
            data_display: Rc::new(RefCell::new(DataDisplay::default())),
            display_state: DisplayState::Welcome,
        }
    }
}


impl App {
    pub(crate) async fn load_data(&mut self) -> AppResult<()> {
        match self.display_state {
            DisplayState::Agent => {
                self.consola.messages.push("Loading agent".to_string());
                if self.consola.space_traders_client.cache.is_none() || self.consola.space_traders_client.cache.as_ref().unwrap().agent.is_none() {
                    let agent = match self.consola.space_traders_client.get_agent().await {
                        Ok(agent) => agent,
                        Err(e) => {
                            self.consola.messages.push(format!("Error: {}", e));
                            return Ok(());
                        }
                    };
                    self.data_display.borrow_mut().agent_data = Some(agent);
                } else {
                    self.data_display.borrow_mut().agent_data = self.consola.space_traders_client.cache.as_ref().unwrap().agent.clone();
                }
                self.consola.messages.push("Agent loaded".to_string());
            }
            DisplayState::Contracts => {
                self.consola.messages.push("Loading contracts".to_string());
                if self.consola.space_traders_client.cache.is_none() || self.consola.space_traders_client.cache.as_ref().unwrap().contracts.is_empty() {
                    let (contracts, meta) = match self.consola.space_traders_client.get_contracts(1, 10).await {
                        Ok(contracts) => contracts,
                        Err(e) => {
                            self.consola.messages.push(format!("Error: {}", e));
                            return Ok(());
                        }
                    };
                    self.data_display.borrow_mut().contracts_data = contracts;
                    self.consola.messages.push(format!("Page: {}/{}", meta.page, meta.total));
                } else {
                    self.data_display.borrow_mut().contracts_data = self.consola.space_traders_client.cache.as_ref().unwrap().contracts.clone();
                }
                self.consola.messages.push("Contracts loaded".to_string());
            }
            DisplayState::Ship => {
                self.consola.messages.push("Loading ships".to_string());
                if self.consola.space_traders_client.cache.is_none() || self.consola.space_traders_client.cache.as_ref().unwrap().ships.is_empty() {
                    let (ships, meta) = match self.consola.space_traders_client.get_my_ships().await {
                        Ok(ships) => ships,
                        Err(e) => {
                            self.consola.messages.push(format!("Error: {}", e));
                            return Ok(());
                        }
                    };
                    self.data_display.borrow_mut().ships_data = ships;
                    self.consola.messages.push(format!("Page: {}/{}", meta.page, meta.total));
                } else {
                    self.data_display.borrow_mut().ships_data = self.consola.space_traders_client.cache.as_ref().unwrap().ships.clone();
                }
                self.consola.messages.push("Ships loaded".to_string());
            }
            _ => {}
        };
        Ok(())
    }
}

fn get_token(path: Option<String>) -> Option<String> {
    if let Some(path) = path {
        let str = std::fs::read_to_string(path).unwrap();
        Some("Bearer ".to_string() + str.trim())
    } else {
        None
    }
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new(path_to_token: Option<String>) -> Self {
        let mut app = Self::default();
        app.consola.set_data(&app.data_display);
        app.consola.space_traders_client.token = get_token(path_to_token);
        app
    }

    /// Handles the tick event of the terminal.
    pub fn tick(&self) {}

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }
}