use crate::api::model::enums::{Deposit, EngineSymbol, FactionSymbol, FlightMode, FrameSymbol, ModuleSymbol, ReactorSymbol, Role, Rotation, ShipStatus, ShipType, SurveySize, WaypointType};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Nav {
    pub(crate) system_symbol: String,
    pub(crate) waypoint_symbol: String,
    pub(crate) route: Route,
    pub(crate) status: ShipStatus,
    pub(crate) flight_mode: FlightMode,
}


#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Route {
    pub(crate) origin: Location,
    pub(crate) destination: Location,
    pub(crate) arrival: DateTime<Utc>,
    pub(crate) departure_time: DateTime<Utc>,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Location {
    pub(crate) symbol: String,
    #[serde(rename = "type")]
    pub(crate) waypoint_type: WaypointType,
    pub(crate) system_symbol: String,
    pub(crate) x: i32,
    pub(crate) y: i32,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Crew {
    pub(crate) current: i32,
    pub(crate) capacity: i32,
    pub(crate) required: i32,
    pub(crate) rotation: Rotation,
    pub(crate) morale: u8,
    pub(crate) wages: u32,
}


#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Fuel {
    pub(crate) current: u32,
    pub(crate) capacity: u32,
    pub(crate) consumed: Consumed,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Consumed {
    pub(crate) amount: u32,
    pub(crate) timestamp: DateTime<Utc>,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Frame {
    #[serde(rename = "symbol")]
    pub(crate) frame_symbol: FrameSymbol,
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) module_slots: u32,
    pub(crate) mounting_points: u32,
    pub(crate) fuel_capacity: u32,
    pub(crate) condition: u8,
    pub(crate) integrity: u32,
    pub(crate) requirements: Requirements,
}


#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Reactor {
    pub(crate) symbol: ReactorSymbol,
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) condition: u8,
    pub(crate) integrity: u32,
    pub(crate) power_output: u32,
    pub(crate) requirements: Requirements,
}


#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Engine {
    pub(crate) symbol: EngineSymbol,
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) condition: u8,
    pub(crate) integrity: u32,
    pub(crate) speed: u32,
    pub(crate) requirements: Requirements,
}


#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Module {
    pub(crate) symbol: ModuleSymbol,
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) capacity: Option<u32>,
    pub(crate) range: Option<u32>,
    pub(crate) requirements: Requirements,
}


#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Requirements {
    pub(crate) power: Option<i32>,
    pub(crate) crew: Option<i32>,
    pub(crate) slots: Option<i32>,
}


#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Registration {
    name: String,
    pub(crate) faction_symbol: FactionSymbol,
    pub(crate) role: Role,
}


#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Cargo {
    pub(crate) capacity: u32,
    pub(crate) units: u32,
    pub(crate) inventory: Vec<InventoryItem>,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InventoryItem {
    pub(crate) symbol: String,
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) units: u32,
}


#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InnerShipType {
    #[serde(rename = "type")]
    type_: ShipType,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ShipyardTransaction {
    waypoint_symbol: String,
    ship_symbol: String,
    price: u8,
    agent_symbol: String,
    timestamp: DateTime<Utc>,
}


#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SurveyDeposit {
    symbol: Deposit,
}


#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Survey {
    signature: String,
    symbol: String,
    deposits: Vec<SurveyDeposit>,
    expiration: DateTime<Utc>,
    size: SurveySize,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Cooldown {
    ship_symbol: String,
    total_seconds: u32,
    remaining_seconds: u32,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ExtractionYield {
    symbol: String,
    units: i32,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Extraction {
    ship_symbol: String,
    #[serde(rename = "yield")]
    yield_: ExtractionYield,
}