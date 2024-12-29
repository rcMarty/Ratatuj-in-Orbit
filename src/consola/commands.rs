use crate::api::model::enums::FactionSymbol;
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "SpaceTraders CLI")]
#[command(about = "A CLI for interacting with SpaceTraders API", long_about = None)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Commands {
    #[command(about = "Get info about actual client and show it in client tab")]
    Info,

    #[command(about = "Register a new account with SpaceTraders API")]
    Signup {
        #[clap(name = "faction", short, long, value_enum)]
        faction: Option<FactionSymbol>,
        call_sign: String,
    },

    List {
        #[command(subcommand)]
        entity: ListEntity,
    },

    Contracts {
        #[command(subcommand)]
        action: ContractAction,
    },

    Ship {
        #[command(subcommand)]
        action: ShipAction,
    },

    Debug,
}

#[derive(Debug, Subcommand)]
pub(crate) enum ListEntity {
    Agent,
    Waypoints { system_name: String },
    ShipYards { system_name: String },
}

#[derive(Debug, Subcommand)]
pub(crate) enum ContractAction {
    Show { page: Option<i32>, limit: Option<i32> },
    Accept { contract_id: String },
}

#[derive(Debug, Subcommand)]
pub(crate) enum ShipAction {
    Search { waypoint: String },
    Purchase { ship_type: String },
}