use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use cosmwasm_std::Addr;
use cw_storage_plus::{Item, Map};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Token {
    pub denom: String,
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub registered_by: Addr,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Config {
    pub owner: Addr,
    pub token_count: u32,
}

pub const CONFIG: Item<Config> = Item::new("config");
pub const TOKENS: Map<&str, Token> = Map::new("tokens");
