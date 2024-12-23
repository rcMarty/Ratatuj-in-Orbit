use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};


use crate::api::model::enums::{ContractType, FactionSymbol};

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Contract {
    pub(crate) id: String,
    pub(crate) faction_symbol: FactionSymbol,
    #[serde(rename = "type")]
    pub(crate) contract_type: ContractType,
    pub(crate) terms: ContractTerms,
    pub(crate) accepted: bool,
    pub(crate) fulfilled: bool,
    pub(crate) expiration: DateTime<Utc>,
    pub(crate) deadline_to_accept: DateTime<Utc>,
}


#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ContractTerms {
    pub(crate) deadline: DateTime<Utc>,
    pub(crate) payment: Payment,
    pub(crate) deliver: Vec<DeliverInfo>,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Payment {
    pub(crate) on_accepted: i32,
    pub(crate) on_fulfilled: i32,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DeliverInfo {
    pub(crate) trade_symbol: String,
    pub(crate) destination_symbol: String,
    pub(crate) units_required: i32,
    pub(crate) units_fulfilled: i32,
}