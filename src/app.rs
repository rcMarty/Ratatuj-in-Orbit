use std::error;

/// Application result type.
pub type AppResult<T> = std::result::Result<T, Box<dyn error::Error>>;

/// Application.
#[derive(Debug)]
pub struct App {
    pub running: bool,
    pub counter: u8,
    // input for console and so on
    pub input: String,
    pub character_index: usize,
    pub input_mode: InputMode,
    pub messages: Vec<String>,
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
            counter: 0,
            messages: vec![
                "Welcome to Ratatuj in Orbit!".to_string(),
                "Write 'help' for additional info.".to_string(),
            ],
            input: String::new(),
            character_index: 0,
            input_mode: InputMode::Normal,
        }
    }
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Handles the tick event of the terminal.
    pub fn tick(&self) {}

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }

    pub fn increment_counter(&mut self) {
        if let Some(res) = self.counter.checked_add(1) {
            self.counter = res;
        }
    }

    pub fn decrement_counter(&mut self) {
        if let Some(res) = self.counter.checked_sub(1) {
            self.counter = res;
        }
    }

    pub fn move_cursor_left(&mut self) {
        self.character_index = self.character_index.saturating_sub(1);
        self.character_index = self.clamp_cursor(self.character_index);
    }

    pub fn move_cursor_right(&mut self) {
        self.character_index = self.character_index.saturating_add(1);
        self.character_index = self.clamp_cursor(self.character_index);
    }

    fn clamp_cursor(&self, new_cursor_pos: usize) -> usize {
        new_cursor_pos.clamp(0, self.input.chars().count())
    }

    pub fn enter_char(&mut self, new_char: char) {
        let index = self.byte_index();
        self.input.insert(index, new_char);
        self.move_cursor_right();
    }

    pub fn byte_index(&self) -> usize {
        self.input
            .char_indices()
            .map(|(i, _)| i)
            .nth(self.character_index)
            .unwrap_or(self.input.len())
    }

    pub fn delete_char(&mut self) {
        if self.character_index != 0 {
            let index = self.byte_index();
            self.input.remove(index - 1);
            self.move_cursor_left();
        }
    }

    pub fn submit_message(&mut self) {
        self.input.insert_str(0, "> ");
        self.messages.push(self.input.clone());
        self.input.clear();
        self.character_index = 0;
    }
}