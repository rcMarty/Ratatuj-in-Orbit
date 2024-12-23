use crate::api::model::enums::{Deposit, MountSymbol, ShipType};
use crate::api::model::nav::{Cargo, Cooldown, Crew, Engine, Frame, Fuel, InnerShipType, Module, Nav, Reactor, Registration, Requirements, ShipyardTransaction};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ship {
    pub(crate) symbol: String,
    pub(crate) nav: Nav,
    pub(crate) crew: Crew,
    pub(crate) fuel: Fuel,
    pub(crate) cooldown: Cooldown,
    pub(crate) frame: Frame,
    pub(crate) reactor: Reactor,
    pub(crate) engine: Engine,
    pub(crate) modules: Vec<Module>,
    pub(crate) mounts: Vec<Mount>,
    pub(crate) registration: Registration,
    pub(crate) cargo: Cargo,

}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Mount {
    pub symbol: MountSymbol,
    pub name: String,
    pub description: String,
    pub strength: Option<u32>,
    pub deposits: Option<Vec<Deposit>>,
    pub requirements: Requirements,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ShipyardShip {
    #[serde(rename = "type")]
    type_: ShipType,
    name: String,
    description: String,
    purchase_price: i32,
    frame: Frame,
    reactor: Reactor,
    engine: Engine,
    modules: Vec<Module>,
    mounts: Vec<Mount>,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Shipyard {
    pub symbol: String,
    pub ship_types: Vec<InnerShipType>,
    pub transactions: Option<Vec<ShipyardTransaction>>,
    pub ships: Option<Vec<ShipyardShip>>,
}