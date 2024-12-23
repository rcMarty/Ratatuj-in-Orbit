use crate::api::model::enums::WaypointType;
use crate::api::model::faction::FactionTrait;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Waypoint {
    pub(crate) system_symbol: String,
    pub(crate) symbol: String,
    pub(crate) waypoint_type: WaypointType,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) orbitals: Vec<Symbol>,
    pub(crate) faction_trait: Vec<FactionTrait>,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Symbol {
    pub(crate) symbol: String,
}