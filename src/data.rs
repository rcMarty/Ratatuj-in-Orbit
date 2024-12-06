use crate::api::model::api_client::Agent;

#[derive(Debug)]
pub enum DataDisplayDisplaying {
    Welcome,
    Systems,
    Agent,
    Loans,
    Fleet,
}

#[derive(Debug)]
pub struct DataDisplay {
    pub data_display_displaying: DataDisplayDisplaying,
    pub welcome_message: String,
    pub systems_data: String,
    pub agent_data: Option<Agent>,
    pub contracts_data: String,
    pub faction_data: String,
    pub ships_data: String,
}

impl Default for DataDisplay {
    fn default() -> Self {
        Self {
            data_display_displaying: DataDisplayDisplaying::Welcome,
            welcome_message: String::from("Welcome to SpaceTraders! Press 'e' to enter editing mode."),
            systems_data: String::new(),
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
}

impl DataDisplayDisplaying {
    pub fn next(&mut self) {
        match self {
            DataDisplayDisplaying::Welcome => *self = DataDisplayDisplaying::Systems,
            DataDisplayDisplaying::Systems => *self = DataDisplayDisplaying::Agent,
            DataDisplayDisplaying::Agent => *self = DataDisplayDisplaying::Loans,
            DataDisplayDisplaying::Loans => *self = DataDisplayDisplaying::Fleet,
            DataDisplayDisplaying::Fleet => *self = DataDisplayDisplaying::Welcome,
        }
    }
    pub fn prev(&mut self) {
        match self {
            DataDisplayDisplaying::Welcome => *self = DataDisplayDisplaying::Fleet,
            DataDisplayDisplaying::Systems => *self = DataDisplayDisplaying::Welcome,
            DataDisplayDisplaying::Agent => *self = DataDisplayDisplaying::Systems,
            DataDisplayDisplaying::Loans => *self = DataDisplayDisplaying::Agent,
            DataDisplayDisplaying::Fleet => *self = DataDisplayDisplaying::Loans,
        }
    }
}