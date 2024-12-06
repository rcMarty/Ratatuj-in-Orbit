use crate::api::model::api_client::{Agent, CachedInfo, SpaceTradersClient};
use crate::api::model::contract::Contract;
use crate::api::model::enums::{FactionSymbol, ResponseData};
use crate::api::model::faction::Faction;
use crate::api::model::ship::Ship;
use serde_json::json;

impl Agent {
    pub fn new(account_id: String, symbol: String, headquarters: String, credits: u64, starting_faction: String, ship_count: i32) -> Self {
        Self {
            account_id,
            symbol,
            headquarters,
            credits,
            starting_faction,
            ship_count,
        }
    }
}

impl Default for SpaceTradersClient {
    fn default() -> Self {
        Self {
            client: reqwest::Client::new(),
            token: None,
            token_set: false,
            cache: None,
        }
    }
}

impl SpaceTradersClient {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
            token: None,
            token_set: false,
            cache: None,
        }
    }

    pub async fn register(mut self, call_sign: String, faction: Option<FactionSymbol>) -> anyhow::Result<()> {
        let response = self.client.post("https://api.spacetraders.io/v2/register")
            .header("Content-Type", "application/json")
            .json(&json!({
                "symbol": call_sign,
                "faction": faction
            }))
            .send()
            .await;

        #[derive(serde::Deserialize, Debug)]
        #[serde(rename_all = "camelCase")]
        pub struct RegistrationResponse {
            token: String,
            agent: Agent,
            contract: Contract,
            faction: Faction,
            ship: Ship,
        }

        match response?.json::<ResponseData<RegistrationResponse>>().await {
            Ok(ResponseData::PaginatedData { .. }) => { Err(anyhow::anyhow!("Sign up shouldnt have Paginated Data")) }
            Ok(ResponseData::Data { data }) => {
                self.token = Some(data.token);
                self.token_set = true;
                self.cache = Some(CachedInfo {
                    agent: data.agent,
                    contracts: vec![data.contract],
                    faction: data.faction,
                    ships: vec![data.ship],
                });
                Ok(())
            }
            Ok(ResponseData::Error { error }) => {
                Err(anyhow::anyhow!("Error registering: {}", error.message))
            }
            Err(e) => { Err(anyhow::anyhow!(e)) }
        }
    }

    pub async fn login(&mut self) -> anyhow::Result<Agent> {
        let bearer = format!("Bearer {}", self.token.as_ref().ok_or(anyhow::anyhow!("Token not set"))?);

        let response = self.client.get("https://api.spacetraders.io/v2/my/agent")
            .header("Authorization", bearer)
            .send()
            .await?;

        match response.json::<ResponseData<Agent>>().await {
            Ok(ResponseData::PaginatedData { .. }) => { Err(anyhow::anyhow!("Login shouldnt have Paginated Data")) }
            Ok(ResponseData::Data { data }) => {
                Ok(data)
            }
            Ok(ResponseData::Error { error }) => {
                Err(anyhow::anyhow!("Error registering: {}", error.message))
            }
            Err(e) => Err(anyhow::anyhow!("Json returned error{}",e))
        }
    }

    pub async fn get_waypoints(&self, symbol: String) -> anyhow::Result<()> {
        //waypoint is in format xx-aaaa-bb and system is only xx-aaaa
        let waypoint = symbol.split("-").collect::<Vec<&str>>();
        if waypoint.len() != 3 { return Err(anyhow::anyhow!("Invalid waypoint format. Correct format is xx-aaaa-bb")); }
        let url = "https://api.spacetraders.io/v2/systems/".to_owned() + waypoint[0] + "-" + waypoint[1] + "/waypoints/" + waypoint[2];
        let response = self.client.get(url)
            .header("Authorization", self.token.as_ref().ok_or(anyhow::anyhow!("Auth token not set"))?)
            .send().await?;


        #[derive(serde::Deserialize, Debug)]
        #[serde(rename_all = "camelCase")]
        pub struct RegistrationResponse {
            token: String,
            agent: Agent,
            contract: Contract,
            faction: Faction,
            ship: Ship,
        }

        match response.json::<ResponseData<Vec<String>>>().await {
            Ok(ResponseData::PaginatedData { .. }) => { Err(anyhow::anyhow!("Systems shouldnt have Paginated Data")) }
            Ok(ResponseData::Data { data }) => {
                for system in data {
                    println!("{}", system);
                }
                Ok(())
            }
            Ok(ResponseData::Error { error }) => {
                Err(anyhow::anyhow!("Error getting systems: {}", error.message))
            }
            Err(e) => { Err(anyhow::anyhow!(e)) }
        }
    }
}