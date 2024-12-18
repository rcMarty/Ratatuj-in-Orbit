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
    #[command(about = "Login to SpaceTraders API via token stored in env file")]
    Login,

    #[command(about = "Register a new account with SpaceTraders API")]
    Signup {
        #[arg(name = "call-sign")]
        call_sign: String,
        #[arg(name = "faction", short, long)]
        faction: Option<FactionSymbol>,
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
}

#[derive(Debug, Subcommand)]
pub(crate) enum ContractAction {
    Show,
    Accept { contract_id: String },
}

#[derive(Debug, Subcommand)]
pub(crate) enum ShipAction {
    Purchase { ship_type: String },
}