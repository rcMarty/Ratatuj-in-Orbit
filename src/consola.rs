use crate::api::model::api_client::{Agent, SpaceTradersClient};
use crate::api::model::enums::ResponseData;
use crate::app::{AppResult, InputMode};
use crate::data::DataDisplay;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
pub struct Consola {
    pub logged_in: bool,
    pub input: String,
    pub character_index: usize,
    pub input_mode: InputMode,
    pub messages: Vec<String>,
    pub space_traders_client: SpaceTradersClient,
    data_display: Option<Rc<RefCell<DataDisplay>>>,
}

impl Default for Consola {
    fn default() -> Self {
        Self {
            logged_in: false,
            messages: vec![
                "Welcome to Ratatuj in Orbit!".to_string(),
                "Write 'help' for additional info.".to_string(),
            ],
            input: String::new(),
            character_index: 0,
            input_mode: InputMode::Normal,
            space_traders_client: SpaceTradersClient::default(),
            data_display: None,
        }
    }
}

impl Consola {
    pub fn set_data(&mut self, data_display: &Rc<RefCell<DataDisplay>>) {
        self.data_display = Some(Rc::clone(data_display));
    }
}


// COMMANDS HANDLING
impl Consola {
    pub async fn parse_input(&mut self, input: String) {
        //todo do it wih clap
        match input.to_lowercase().as_str() {
            "help" => {
                self.help();
            }
            "login" => {
                self.login().await;
            }
            "signup" => {
                self.signup().await;
            }
            "debug" => {
                let data = Some(Agent::new(
                    "123".to_string(),
                    "Ratatuj".to_string(),
                    "Earth".to_string(),
                    1000,
                    "Quantum".to_string(),
                    1,
                ));

                let wrapped: ResponseData<Agent> = ResponseData::Data { data: data.unwrap() };

                let json = serde_json::to_string_pretty(&wrapped).unwrap();

                self.messages.push(json);
            }
            _ => {
                self.messages.append(&mut vec![
                    "Command not found or not yet supported.".to_string(),
                    "Write 'help' for additional info.".to_string(),
                ]);
            }
        }
    }

    pub fn help(&mut self) {
        self.messages.append(&mut vec![
            "Sáhodlouhá řeč o této konzoli a o projektu Ratatuj in Orbit.".to_string(),
            ". . .".to_string(),
            "Available commands:".to_string(),
            "help - display this message".to_string(),
            "login - login to SpaceTraders".to_string(),
            "signup - create a new account".to_string(),
            "ship - view ship information".to_string(),
            "fleet - view fleet information".to_string(),
            "quit - exit the application".to_string(),
        ]);
    }

    pub async fn signup(&mut self) -> AppResult<()> {
        self.messages.push("Signing up...".to_string());
        self.messages.push("Signing up as Ratatuj with :".to_string());
        SpaceTradersClient::new().register("Ratatuj".to_string(), Some(crate::api::model::enums::FactionSymbol::Quantum)).await?;

        Ok(())
    }

    pub async fn login(&mut self) -> AppResult<()> {
        let bearer = String::from("eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCJ9.eyJpZGVudGlmaWVyIjoiREZHSkgiLCJ2ZXJzaW9uIjoidjIuMi4wIiwicmVzZXRfZGF0ZSI6IjIwMjQtMTAtMjciLCJpYXQiOjE3MzM0OTE1MzgsInN1YiI6ImFnZW50LXRva2VuIn0.zN42Y-Y4U5djTUPQUwhGIsruVJ-VxIBz8qDsf2RsmRPyKQ_E02daduJ7wgBZivErSWJjLfR4seEj-qlCH4vbij3aCDwDA7RvNnFZRTmgEQlIuneH6UFK7_0uDIO_lXGqGkx7ae-TBKGXS67JK2Yad7_ZDkWVN_1tVMesw7IUC_xPwMwhWPVML2Bobj9vA1nvWDXstVVeqTUdV2khboahTsDuvKRG0Dlt2WxQ4IVAcssABjjSFBuLqIl25CGJ14JPfxnwZP0keXGbQ1NgZsUOZDki40JbDTN-innGsLqszkY8UtWLPYRJk1GVlD3P8p8K9UJTkmr9qJQpgiKkForK2w");
        self.space_traders_client.token = Some(bearer);

        match self.space_traders_client.login().await {
            Ok(agent) => {
                if let Some(data_display) = &self.data_display {
                    data_display.borrow_mut().agent_data = Some(agent);
                }
                self.logged_in = true;
                self.messages.push("Logged in.".to_string());
            }
            Err(e) => {
                self.messages.push(format!("Error logging in: {}", e));
            }
        }

        Ok(())
    }
}

// INPUT FROM CONSOLA THINGS
impl Consola {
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

    pub async fn submit_message(&mut self) {
        let mut input = self.input.clone();
        input.insert_str(0, "> ");
        self.messages.push(input);
        self.parse_input(self.input.clone()).await;
        self.input.clear();
        self.character_index = 0;
    }
}