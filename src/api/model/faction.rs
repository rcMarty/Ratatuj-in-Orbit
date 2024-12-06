use crate::api::model::enums::FactionSymbol;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Faction {
    pub(crate) symbol: FactionSymbol,
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) headquarters: String,
    pub(crate) traits: Vec<FactionTrait>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct FactionTrait {
    pub(crate) symbol: String,
    pub(crate) name: String,
    pub(crate) description: String,
}
