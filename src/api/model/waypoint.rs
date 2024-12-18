use crate::api::model::enums::WaypointType;
use crate::api::model::faction::FactionTrait;

struct Waypoint {
    system_symbol: String,
    symbol: String,
    waypoint_type: WaypointType,
    x: i32,
    y: i32,
    orbitals: Vec<Symbol>,
    faction_trait: Vec<FactionTrait>,
}

struct Symbol {
    symbol: String,
}