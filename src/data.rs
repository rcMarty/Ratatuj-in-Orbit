use crate::api::model::api_client::Agent;
use crate::api::model::contract::Contract;
use crate::api::model::faction::Faction;
use crate::api::model::ship::Ship;
use crate::api::model::waypoint::Waypoint;

#[derive(Debug, PartialEq, Clone)]
pub enum DisplayState {
    Welcome,
    Agent,
    Systems,
    Contracts,
    Ship,
}

#[derive(Debug)]
pub struct DataDisplay {
    pub welcome_message: String,
    pub systems_data: Vec<Waypoint>,
    pub agent_data: Option<Agent>,
    pub contracts_data: Vec<Contract>,
    pub faction_data: Vec<Faction>,
    pub ships_data: Vec<Ship>,
}

impl Default for DataDisplay {
    fn default() -> Self {
        Self {
            welcome_message: String::from("Welcome to SpaceTraders! Press 'e' to enter editing mode."),
            systems_data: Vec::new(),
            agent_data: None,
            contracts_data: Vec::new(),
            faction_data: Vec::new(),
            ships_data: Vec::new(),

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
            format!("System: {} - Waypoint: {} - Type: {:?} \n\tX: {} - Y: {} \n\tOrbitals: {:?} \n\tFaction Trait: {:?}\n------------------------------------",
                    waypoint.system_symbol,
                    waypoint.symbol,
                    waypoint.waypoint_type,
                    waypoint.x,
                    waypoint.y,
                    waypoint.orbitals.iter().map(|symbol| symbol.symbol.clone()).collect::<Vec<String>>(),
                    waypoint.faction)
        }).collect()
    }

    pub fn contracts_data(&self) -> Vec<String> {
        self.contracts_data.iter().map(|contract| {
            format!("Contract ID: {} \n\tType: {:?} \n\tDeadline: {} \n\tPayment: {:?} \n\tTask: {:?} \n\tAccepted: {} \n\tFullfilled:{}",
                    contract.id,
                    contract.contract_type,
                    contract.terms.deadline,
                    contract.terms.payment,
                    contract.terms.deliver,
                    contract.accepted,
                    contract.fulfilled
            )
        }).collect()
    }


    pub fn ships_data(&self) -> Vec<String> {
        self.ships_data.iter().map(|ship| {
            format!("Ship ID: {} \n\tSystem: {} \n\tWaypoint: {} \n\tStatus: {:?} \n\tFlight Mode: {:?} \n\tCrew: {}/{} \n\tFuel: {}/{} \n\tFrame: {} ({:?}) \n\tEngine: {} ({:?}) \n\tSpeed: {} \n\tCargo Capacity: {} \n\tCargo Units: {}",
                    ship.symbol,
                    ship.nav.system_symbol,
                    ship.nav.waypoint_symbol,
                    ship.nav.status,
                    ship.nav.flight_mode,
                    ship.crew.current,
                    ship.crew.capacity,
                    ship.fuel.current,
                    ship.fuel.capacity,
                    ship.frame.name,
                    ship.frame.frame_symbol,
                    ship.engine.name,
                    ship.engine.symbol,
                    ship.engine.speed,
                    ship.cargo.capacity,
                    ship.cargo.units
            )
        }).collect()
    }
}

impl DisplayState {
    pub fn next(&mut self) {
        match self {
            DisplayState::Welcome => *self = DisplayState::Agent,
            DisplayState::Agent => *self = DisplayState::Systems,
            DisplayState::Systems => *self = DisplayState::Contracts,
            DisplayState::Contracts => *self = DisplayState::Ship,
            DisplayState::Ship => *self = DisplayState::Welcome,
        }
    }
    pub fn prev(&mut self) {
        match self {
            DisplayState::Welcome => *self = DisplayState::Ship,
            DisplayState::Agent => *self = DisplayState::Welcome,
            DisplayState::Systems => *self = DisplayState::Agent,
            DisplayState::Contracts => *self = DisplayState::Systems,
            DisplayState::Ship => *self = DisplayState::Contracts,
        }
    }
}