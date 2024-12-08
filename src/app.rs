use crate::consola::Consola;
use crate::data::{DataDisplay, DataDisplayDisplaying};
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
    pub data_display_displaying: DataDisplayDisplaying,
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
            data_display_displaying: DataDisplayDisplaying::Welcome,
        }
    }
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new() -> Self {
        let mut app = Self::default();
        app.consola.set_data(&app.data_display);
        app
    }

    /// Handles the tick event of the terminal.
    pub fn tick(&self) {}

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }
}