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
                if self.consola.space_traders_client.cache.is_none() {
                    let agent = self.consola.space_traders_client.get_agent().await?;
                    self.data_display.borrow_mut().agent_data = Some(agent);
                }
                self.data_display.borrow_mut().agent_data = self.consola.space_traders_client.cache.as_ref().unwrap().agent.clone();
            }
            DisplayState::Contracts => {
                //todo remake this bcs in all of them if its already cache it will not print cached things or it doesnt get them
                if self.consola.space_traders_client.cache.is_none() {
                    let (contracts, meta) = self.consola.space_traders_client.get_contracts(1, 10).await?;
                    self.data_display.borrow_mut().contracts_data = contracts;
                }
                self.data_display.borrow_mut().contracts_data = self.consola.space_traders_client.cache.as_ref().unwrap().contracts.clone();
            }
            DisplayState::Ship => {
                if self.consola.space_traders_client.cache.is_none() {
                    self.data_display.borrow_mut().ships_data = self.consola.space_traders_client.get_my_ships().await?.0;
                }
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