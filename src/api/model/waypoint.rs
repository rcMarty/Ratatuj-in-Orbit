use crate::api::model::enums::{FactionSymbol, WaypointType};
use crate::api::model::faction::FactionTrait;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
// pub(crate) struct Waypoint {
//     pub(crate) system_symbol: String,
//     pub(crate) symbol: String,
//     #[serde(rename = "type")]
//     pub(crate) waypoint_type: WaypointType,
//     pub(crate) x: i32,
//     pub(crate) y: i32,
//     pub(crate) orbitals: Vec<Symbol>,
//     pub(crate) faction_trait: Vec<FactionTrait>,
//     pub(crate) is_under_construction: bool,
// }
pub(crate) struct Waypoint {
    pub system_symbol: String,
    pub symbol: String,
    #[serde(rename = "type")]
    pub waypoint_type: WaypointType,
    pub x: i32,
    pub y: i32,
    pub orbitals: Vec<Symbol>,
    // pub orbits: String,
    // #[serde(rename = "factionTrait")]
    // pub faction_trait: Option<Faction>,
    // pub traits: Vec<Struct>,
    #[serde(rename = "traits")]
    pub faction_traits: Vec<FactionTrait>,
    pub modifiers: Vec<Struct>,
    pub chart: Chart,
    pub faction: Faction,
    #[serde(rename = "isUnderConstruction")]
    pub is_under_construction: bool,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Symbol {
    pub(crate) symbol: String,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Chart {
    pub waypoint_symbol: Option<String>,
    pub submitted_by: String,
    pub submitted_on: String,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
pub(crate) struct Struct {
    pub symbol: String,
    pub name: String,
    pub description: String,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
pub(crate) struct Faction {
    pub symbol: FactionSymbol,
}

//ASDAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA
