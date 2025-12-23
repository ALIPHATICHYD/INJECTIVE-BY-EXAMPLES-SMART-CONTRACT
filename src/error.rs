use cosmwasm_std::StdError;
use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    #[error("{0}")]
    Std(#[from] StdError),

    #[error("Unauthorized")]
    Unauthorized {},

    #[error("Token already exists: {denom}")]
    TokenAlreadyExists { denom: String },

    #[error("Token not found: {denom}")]
    TokenNotFound { denom: String },
}
