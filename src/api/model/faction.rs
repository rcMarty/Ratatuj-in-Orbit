use crate::api::model::enums::FactionSymbol;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Faction {
    pub(crate) symbol: FactionSymbol,
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) headquarters: String,
    pub(crate) traits: Vec<FactionTrait>,
    pub(crate) is_recruiting: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub(crate) struct FactionTrait {
    pub(crate) symbol: String,
    pub(crate) name: String,
    pub(crate) description: String,
}
