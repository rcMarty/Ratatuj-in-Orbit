mod commands;

use crate::api::model::api_client::{Agent, SpaceTradersClient};
use crate::api::model::contract::Contract;
use crate::api::model::enums::FactionSymbol;
use crate::api::model::ship::Ship;
use crate::app::{AppResult, InputMode};
use crate::consola::commands::{Commands, ListEntity};
use crate::data::DataDisplay;
use clap::Parser;
use serde::Deserialize;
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
    pub async fn make_command(&mut self, input: String) -> AppResult<()> {
        let command = std::iter::once("").chain(input.split_whitespace()).collect::<Vec<_>>();
        let cli = commands::Cli::try_parse_from(command);


        let cli = match cli {
            Ok(cli) => { cli }
            Err(err) => {
                self.messages.append(&mut err.to_string().split("\n").map(String::from).collect::<Vec<_>>());
                return Ok(());
            }
        };

        match cli.command {
            Commands::Info => { self.get_agent().await }
            Commands::Signup { call_sign, faction } => { self.signup(call_sign, faction).await }
            Commands::List { entity } => {
                match entity {
                    ListEntity::Agent => { Ok(()) }
                    ListEntity::Waypoints { system_name } => {
                        self.get_waypoints(system_name).await
                    }
                }
            }
            Commands::Contracts { action } => {
                match action {
                    commands::ContractAction::Show { page, limit } => {
                        self.messages.push("Showing contracts...".to_string());
                        self.get_contracts(page, limit).await
                    }
                    commands::ContractAction::Accept { contract_id } => {
                        self.messages.push(format!("Accepting contract: {}", contract_id));
                        Ok(())
                    }
                }
            }
            Commands::Ship { action } => { Ok(()) }
            Commands::Debug { .. } => {
                // let data = Agent::new(
                //     "123".to_string(),
                //     "Ratatuj".to_string(),
                //     "Earth".to_string(),
                //     1000,
                //     "Quantum".to_string(),
                //     1,
                // );
                //
                // let wrapped: ResponseData<Agent> = ResponseData::Data { data };
                //
                // let mut json = serde_json::to_string_pretty(&wrapped).unwrap().split("\n").map(String::from).collect::<Vec<_>>();
                //
                // self.messages.append(&mut json);
                // self.get_waypoints("x1-vg16-a1".to_string()).await

                //load file with json
                let file = std::fs::read_to_string("response.json").unwrap();

                #[derive(serde::Deserialize, Debug, serde::Serialize)]
                #[serde(rename_all = "camelCase")]
                pub struct RegistrationResponse {
                    token: String,
                    agent: Agent,
                    contract: Contract,
                    faction: crate::api::model::faction::Faction,
                    // ship: crate::api::model::ship::Ship,
                }

                match serde_json::from_str::<Ship>(&file) {
                    Ok(ree) => {
                        let mut json = serde_json::to_string_pretty(&ree).unwrap().split("\n").map(String::from).collect::<Vec<_>>();
                        self.messages.append(&mut json);
                    }
                    Err(e) => {
                        self.messages.push("Error parsing json".to_string());
                        self.messages.push(e.to_string());
                        self.messages.push(format!("{:?}", e));
                        self.messages.push(format!("line: {}", e.line()));
                    }
                }


                Ok(())
            }
        }
    }

    pub async fn get_contracts(&mut self, page: Option<i32>, limit: Option<i32>) -> AppResult<()> {
        let page = page.unwrap_or(1);
        let limit = limit.unwrap_or(10);

        match self.space_traders_client.get_contracts(page, limit).await {
            Ok((contracts, meta)) => {
                self.messages.push("Listing contracts...".to_string());
                self.data_display.as_ref().unwrap().borrow_mut().contracts_data = contracts.clone();
                self.messages.push("Contracts:".to_string());
                for contract in contracts {
                    self.messages.push(format!("{}: {:?}", contract.id, contract.contract_type));
                }
                self.messages.push(format!("Page: {}/{}", meta.page, meta.total));
            }
            Err(err) => {
                self.messages.push("Error getting contracts...".to_string());
                self.messages.append(&mut err.to_string().split("\n").map(String::from).collect::<Vec<_>>());
            }
        }
        Ok(())
    }

    pub async fn signup(&mut self, name: String, faction_symbol: Option<FactionSymbol>) -> AppResult<()> {
        self.messages.push("Signing up...".to_string());
        let client = SpaceTradersClient::new();
        match client.signup(name.clone(), faction_symbol).await {
            Ok(client) => {
                self.space_traders_client = client;
                let id = self.space_traders_client.cache.as_ref().unwrap().agent.clone().unwrap().account_id.clone();
                self.messages.push(format!("Signed up with id: {}", id));
            }
            Err(err) => {
                err.to_string().split("\n").for_each(|s| self.messages.push(s.to_string()));
            }
        }

        Ok(())
    }

    pub async fn get_agent(&mut self) -> AppResult<()> {
        match self.space_traders_client.get_agent().await {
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

    pub async fn get_waypoints(&mut self, system_name: String) -> AppResult<()> {
        match self.space_traders_client.get_waypoints(system_name.clone()).await {
            Ok(waypoint) => {
                self.data_display.as_ref().unwrap().borrow_mut().systems_data.push(waypoint);
                self.messages.push(format!("Listing waypoints for system: {}", system_name));
            }
            Err(err) => {
                self.messages.push(format!("Error getting waypoints for system: {}", system_name));
                self.messages.append(&mut err.to_string().split("\n").map(String::from).collect::<Vec<_>>());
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
        self.make_command(self.input.clone()).await;
        self.input.clear();
        self.character_index = 0;
    }
}