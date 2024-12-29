use crate::api::model::enums::{Deposit, MountSymbol, ShipType};
use crate::api::model::nav::{Cargo, Cooldown, Crew, Engine, Frame, Fuel, InnerShipType, Module, Nav, Reactor, Registration, Requirements, ShipyardTransaction};
use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter};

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
pub struct ShipyardShip {
    #[serde(rename = "type")]
    pub type_: ShipType,
    pub name: String,
    pub description: String,
    pub purchase_price: i32,
    pub frame: Frame,
    pub reactor: Reactor,
    pub engine: Engine,
    pub modules: Vec<Module>,
    pub mounts: Vec<Mount>,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Shipyard {
    pub symbol: String,
    pub ship_types: Vec<InnerShipType>,
    pub transactions: Option<Vec<ShipyardTransaction>>,
    pub ships: Option<Vec<ShipyardShip>>,
}

impl Display for Shipyard {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        // print shipTypes and name and description for each ship
        if self.ships.is_none() {
            return write!(f, "No ships available");
        }
        let ship_types = self.ships.clone().unwrap().iter().map(|ship| {
            format!("Ship Type: {:?} \n\tName: {} \n\tDescription: {}",
                    ship.type_,
                    ship.name,
                    ship.description
            )
        }).collect::<Vec<String>>().join("\n");
        write!(f, "{}", ship_types)
    }
}