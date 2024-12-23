use crate::api::model::contract::Contract;
use crate::api::model::faction::Faction;
use crate::api::model::ship::Ship;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Agent {
    pub account_id: String,
    pub symbol: String,
    pub headquarters: String,
    pub credits: u64,
    pub starting_faction: String,
    pub ship_count: i32,
}

/// Values cached from initial registration
#[derive(Debug, Serialize, Deserialize, Clone)]
pub(crate) struct CachedInfo {
    pub(crate) agent: Option<Agent>,
    pub(crate) contracts: Vec<Contract>,
    pub(crate) faction: Option<Faction>,
    pub(crate) ships: Vec<Ship>,
}

/// The client used to interact with the `SpaceTraders API`.
#[derive(Debug)]
pub struct SpaceTradersClient {
    pub(crate) client: reqwest::Client,
    pub(crate) token: Option<String>,
    pub(crate) cache: Option<CachedInfo>,
}
