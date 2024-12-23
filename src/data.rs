use crate::api::model::api_client::Agent;
use crate::api::model::waypoint::Waypoint;

#[derive(Debug, PartialEq)]
pub enum DisplayState {
    Welcome,
    Systems,
    Agent,
    Loans,
    Fleet,
}

#[derive(Debug)]
pub struct DataDisplay {
    pub welcome_message: String,
    pub systems_data: Vec<Waypoint>,
    pub agent_data: Option<Agent>,
    pub contracts_data: String,
    pub faction_data: String,
    pub ships_data: String,
}

impl Default for DataDisplay {
    fn default() -> Self {
        Self {
            welcome_message: String::from("Welcome to SpaceTraders! Press 'e' to enter editing mode."),
            systems_data: Vec::new(),
            agent_data: None,
            contracts_data: String::new(),
            faction_data: String::new(),
            ships_data: String::new(),

        }
    }
}

impl DataDisplay {
    pub fn agent_data(&self) -> Vec<String> {
        if let Some(agent) = &self.agent_data {
            vec![
                format!("Account ID: {}", agent.account_id),
                format!("Symbol: {}", agent.symbol),
                format!("Headquarters: {}", agent.headquarters),
                format!("Credits: {}", agent.credits),
                format!("Starting Faction: {}", agent.starting_faction),
                format!("Ship Count: {}", agent.ship_count),
            ]
        } else {
            vec![String::from("No agent data available.")]
        }
    }

    pub fn systems_data(&self) -> Vec<String> {
        self.systems_data.iter().map(|waypoint| {
            format!("System: {} - Waypoint: {} - Type: {:?} \n X: {} - Y: {} - Orbitals: {:?} - Faction Trait: {:?}",
                    waypoint.system_symbol, waypoint.symbol, waypoint.waypoint_type, waypoint.x, waypoint.y, waypoint.orbitals, waypoint.faction_trait)
        }).collect()
    }
}

impl DisplayState {
    pub fn next(&mut self) {
        match self {
            DisplayState::Welcome => *self = DisplayState::Systems,
            DisplayState::Systems => *self = DisplayState::Agent,
            DisplayState::Agent => *self = DisplayState::Loans,
            DisplayState::Loans => *self = DisplayState::Fleet,
            DisplayState::Fleet => *self = DisplayState::Welcome,
        }
    }
    pub fn prev(&mut self) {
        match self {
            DisplayState::Welcome => *self = DisplayState::Fleet,
            DisplayState::Systems => *self = DisplayState::Welcome,
            DisplayState::Agent => *self = DisplayState::Systems,
            DisplayState::Loans => *self = DisplayState::Agent,
            DisplayState::Fleet => *self = DisplayState::Loans,
        }
    }
}