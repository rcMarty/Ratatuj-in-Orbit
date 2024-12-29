use crate::api::model::api_client::{Agent, CachedInfo, SpaceTradersClient};
use crate::api::model::contract::Contract;
use crate::api::model::enums::{FactionSymbol, Meta, ResponseData};
use crate::api::model::faction::Faction;
use crate::api::model::ship::{Ship, Shipyard};
use crate::api::model::waypoint::Waypoint;
use serde_json::json;


impl Default for SpaceTradersClient {
    fn default() -> Self {
        Self {
            client: reqwest::Client::new(),
            token: None,
            cache: None,
        }
    }
}

impl SpaceTradersClient {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
            token: None,
            cache: None,
        }
    }

    pub async fn signup(mut self, call_sign: String, faction: Option<FactionSymbol>) -> anyhow::Result<Self> {
        let response = self.client.post("https://api.spacetraders.io/v2/register")
            .header("Content-Type", "application/json")
            .json(&json!({
                "symbol": call_sign,
                "faction": faction.unwrap_or(FactionSymbol::Cosmic)
            }))
            .send()
            .await?;


        #[derive(serde::Deserialize, Debug)]
        #[serde(rename_all = "camelCase")]
        pub struct RegistrationResponse {
            token: String,
            agent: Agent,
            contract: Contract,
            faction: Faction,
            ship: Ship,
        }

        match response.json::<ResponseData<RegistrationResponse>>().await {
            Ok(ResponseData::PaginatedData { .. }) => { Err(anyhow::anyhow!("Sign up shouldnt have Paginated Data")) }
            Ok(ResponseData::Data { data }) => {
                self.token = Some("Bearer ".to_string() + data.token.as_str());
                self.cache = Some(CachedInfo {
                    agent: Some(data.agent),
                    contracts: vec![data.contract],
                    faction: Some(data.faction),
                    ships: vec![data.ship],
                });
                Ok(self)
            }
            Ok(ResponseData::Error { error }) => {
                Err(anyhow::anyhow!("Error registering: {} \n{:?}", error.message, error.data))
            }
            Err(e) => {
                Err(anyhow::anyhow!("Json returned error\n{:?}",e))
            }
        }
    }

    pub async fn get_agent(&mut self) -> anyhow::Result<Agent> {
        let response = self.client.get("https://api.spacetraders.io/v2/my/agent")
            .header("Authorization", self.token.as_ref().ok_or(anyhow::anyhow!("Auth token not set"))?)
            .send()
            .await?;

        match response.json::<ResponseData<Agent>>().await {
            Ok(ResponseData::PaginatedData { .. }) => { Err(anyhow::anyhow!("Login shouldnt have Paginated Data")) }
            Ok(ResponseData::Data { data }) => {
                if self.cache.is_none() {
                    self.cache = Some(CachedInfo {
                        agent: Some(data.clone()),
                        contracts: vec![],
                        faction: None,
                        ships: vec![],
                    });
                }
                self.cache = Some(CachedInfo {
                    agent: Some(data.clone()),
                    contracts: self.cache.clone().unwrap().contracts.clone(),
                    faction: self.cache.clone().unwrap().faction.clone(),
                    ships: self.cache.clone().unwrap().ships.clone(),
                });
                Ok(data)
            }
            Ok(ResponseData::Error { error }) => {
                Err(anyhow::anyhow!("Error registering: {}", error.message))
            }
            Err(e) => Err(anyhow::anyhow!("Json returned error\n{:?}",e))
        }
    }


    fn get_waypoint_url(symbol: String) -> anyhow::Result<String> {
        let symbol = symbol.to_uppercase();
        let waypoint = symbol.split("-").collect::<Vec<&str>>();
        if waypoint.len() != 3 { return Err(anyhow::anyhow!("Invalid waypoint format. Correct format is xx-aaaa-bb")); }
        let url = "https://api.spacetraders.io/v2/systems/".to_owned() + waypoint[0] + "-" + waypoint[1] + "/waypoints/" + symbol.as_str();
        Ok(url)
    }

    pub async fn get_waypoints(&self, symbol: String) -> anyhow::Result<Waypoint> {
        //waypoint is in format xx-aaaa-bb and system is only xx-aaaa
        let response = self.client.get(Self::get_waypoint_url(symbol)?)
            .header("Authorization", self.token.as_ref().ok_or(anyhow::anyhow!("Auth token not set"))?)
            .send().await?;

        match response.json::<ResponseData<Waypoint>>().await {
            Ok(ResponseData::PaginatedData { .. }) => { Err(anyhow::anyhow!("Systems shouldnt have Paginated Data")) }
            Ok(ResponseData::Data { data }) => {
                Ok(data)
            }
            Ok(ResponseData::Error { error }) => {
                Err(anyhow::anyhow!("Error getting systems: {}", error.message))
            }
            Err(e) => { Err(anyhow::anyhow!("Json returned error\n{:?}",e)) }
        }
    }


    pub async fn get_contracts(&mut self, page: i32, limit: i32) -> anyhow::Result<(Vec<Contract>, Meta)> {
        let url = "https://api.spacetraders.io/v2/my/contracts".to_owned() + "?page=" + &page.to_string() + "&limit=" + &limit.to_string();
        let response = self.client.get(url)
            .header("Authorization", self.token.as_ref().ok_or(anyhow::anyhow!("Auth token not set"))?)
            .send().await?;

        match response.json::<ResponseData<Contract>>().await {
            Ok(ResponseData::PaginatedData { data, meta }) => {
                if self.cache.is_none() {
                    self.cache = Some(CachedInfo {
                        agent: None,
                        contracts: data.clone(),
                        faction: None,
                        ships: vec![],
                    });
                }
                self.cache = Some(CachedInfo {
                    agent: self.cache.clone().unwrap().agent.clone(),
                    contracts: data.clone(),
                    faction: self.cache.clone().unwrap().faction.clone(),
                    ships: self.cache.clone().unwrap().ships.clone(),
                });

                Ok((data, meta))
            }
            Ok(ResponseData::Data { .. }) => { Err(anyhow::anyhow!("Contracts should be Paginated Data")) }
            Ok(ResponseData::Error { error }) => {
                Err(anyhow::anyhow!("Error getting contracts: {}", error.message))
            }
            Err(e) => { Err(anyhow::anyhow!("Json returned error\n{:?}",e)) }
        }
    }

    pub async fn get_my_ships(&mut self) -> anyhow::Result<(Vec<Ship>, Meta)> {
        let response = self.client.get("https://api.spacetraders.io/v2/my/ships")
            .header("Authorization", self.token.as_ref().ok_or(anyhow::anyhow!("Auth token not set"))?)
            .send().await?;

        match response.json::<ResponseData<Ship>>().await {
            Ok(ResponseData::PaginatedData { data, meta }) => {
                if self.cache.is_none() {
                    self.cache = Some(CachedInfo {
                        agent: None,
                        contracts: vec![],
                        faction: None,
                        ships: data.clone(),
                    });
                }
                self.cache = Some(CachedInfo {
                    agent: self.cache.clone().unwrap().agent.clone(),
                    contracts: self.cache.clone().unwrap().contracts.clone(),
                    faction: self.cache.clone().unwrap().faction.clone(),
                    ships: data.clone(),
                });
                Ok((data, meta))
            }
            Ok(ResponseData::Data { .. }) => {
                Err(anyhow::anyhow!("My Ships should be Paginated Data"))
            }
            Ok(ResponseData::Error { error }) => {
                Err(anyhow::anyhow!("Error getting contracts: {}", error.message))
            }
            Err(e) => { Err(anyhow::anyhow!("Json returned error\n{:?}",e)) }
        }
    }

    pub async fn accept_contract(&mut self, contract_id: String) -> anyhow::Result<(Contract, Agent)> {
        let url = "https://api.spacetraders.io/v2/my/contracts/".to_owned() + &contract_id + "/accept";
        let response = self.client.post(url)
            .header("Authorization", self.token.as_ref().ok_or(anyhow::anyhow!("Auth token not set"))?)
            .send().await?;

        #[derive(serde::Deserialize, Debug)]
        #[serde(rename_all = "camelCase")]
        struct Response {
            contract: Contract,
            agent: Agent,
        }

        match response.json::<ResponseData<Response>>().await {
            Ok(ResponseData::Data { data }) => {
                if self.cache.is_none() {
                    self.cache = Some(CachedInfo {
                        agent: Some(data.agent.clone()),
                        contracts: vec![data.contract.clone()],
                        faction: None,
                        ships: vec![],
                    });
                }
                let mut new_contracts = self.cache.clone().unwrap().contracts.clone();
                new_contracts.push(data.contract.clone());
                self.cache = Some(CachedInfo {
                    agent: Some(data.agent.clone()),
                    contracts: new_contracts,
                    faction: self.cache.clone().unwrap().faction.clone(),
                    ships: self.cache.clone().unwrap().ships.clone(),
                });
                Ok((data.contract, data.agent))
            }
            Ok(ResponseData::PaginatedData { .. }) => {
                Err(anyhow::anyhow!("Accept contract shouldnt have Paginated Data"))
            }
            Ok(ResponseData::Error { error }) => {
                Err(anyhow::anyhow!("Error accepting contract: {}", error.message))
            }
            Err(e) => { Err(anyhow::anyhow!("Json returned error\n{:?}",e)) }
        }
    }

    pub async fn get_waypoints_shipyard(&self, sysem: String) -> anyhow::Result<(Vec<Waypoint>, Meta)> {
        let url = "https://api.spacetraders.io/v2/systems/".to_owned() + sysem.to_uppercase().as_str() + "/waypoints" + "?traits=SHIPYARD";
        let response = self.client.get(url)
            .header("Authorization", self.token.as_ref().ok_or(anyhow::anyhow!("Auth token not set"))?)
            .send().await?;

        match response.json::<ResponseData<Waypoint>>().await {
            Ok(ResponseData::PaginatedData { data, meta }) => {
                Ok((data, meta))
            }
            Ok(ResponseData::Data { .. }) => {
                Err(anyhow::anyhow!("Waypoints should be Paginated Data"))
            }
            Ok(ResponseData::Error { error }) => {
                Err(anyhow::anyhow!("Error getting waypoints: {}", error.message))
            }
            Err(e) => { Err(anyhow::anyhow!("Json returned error\n{:?}",e)) }
        }
    }

    pub async fn get_shipyard(&self, symbol: String) -> anyhow::Result<Shipyard> {
        let url = Self::get_waypoint_url(symbol)? + "/shipyard";
        let response = self.client.get(url)
            .header("Authorization", self.token.as_ref().ok_or(anyhow::anyhow!("Auth token not set"))?)
            .send().await?;


        match response.json::<ResponseData<Shipyard>>().await {
            Ok(ResponseData::PaginatedData { .. }) => {
                Err(anyhow::anyhow!("Shipyard shouldnt have Paginated Data"))
            }
            Ok(ResponseData::Data { data }) => {
                Ok(data)
            }
            Ok(ResponseData::Error { error }) => {
                Err(anyhow::anyhow!("Error getting shipyard: {}", error.message))
            }
            Err(e) => { Err(anyhow::anyhow!("Json returned error\n{:?}",e)) }
        }
    }
}