#[cfg(not(feature = "library"))]
use cosmwasm_std::entry_point;
use cosmwasm_std::{to_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult};
use cw2::set_contract_version;

use crate::error::ContractError;
use crate::msg::{ConfigResponse, ExecuteMsg, InstantiateMsg, ListTokensResponse, QueryMsg, TokenResponse};
use crate::state::{Token, Config, CONFIG, TOKENS};

// version info for migration info
const CONTRACT_NAME: &str = "crates.io:injective-by-examples";
const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    _msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    let config = Config {
        owner: info.sender.clone(),
        token_count: 0,
    };
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("method", "instantiate")
        .add_attribute("owner", info.sender))
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn execute(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        ExecuteMsg::RegisterToken { denom, name, symbol, decimals } => {
            register_token(deps, info, denom, name, symbol, decimals)
        }
        ExecuteMsg::RemoveToken { denom } => remove_token(deps, info, denom),
    }
}

pub fn register_token(
    deps: DepsMut,
    info: MessageInfo,
    denom: String,
    name: String,
    symbol: String,
    decimals: u8,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    
    if info.sender != config.owner {
        return Err(ContractError::Unauthorized {});
    }

    // Check if token already exists
    if TOKENS.has(deps.storage, &denom) {
        return Err(ContractError::TokenAlreadyExists { denom });
    }

    let token = Token {
        denom: denom.clone(),
        name,
        symbol,
        decimals,
        registered_by: info.sender,
    };

    TOKENS.save(deps.storage, &denom, &token)?;
    
    CONFIG.update(deps.storage, |mut config| -> Result<_, ContractError> {
        config.token_count += 1;
        Ok(config)
    })?;

    Ok(Response::new()
        .add_attribute("method", "register_token")
        .add_attribute("denom", denom))
}

pub fn remove_token(
    deps: DepsMut,
    info: MessageInfo,
    denom: String,
) -> Result<Response, ContractError> {
    let config = CONFIG.load(deps.storage)?;
    
    if info.sender != config.owner {
        return Err(ContractError::Unauthorized {});
    }

    if !TOKENS.has(deps.storage, &denom) {
        return Err(ContractError::TokenNotFound { denom });
    }

    TOKENS.remove(deps.storage, &denom);
    
    CONFIG.update(deps.storage, |mut config| -> Result<_, ContractError> {
        config.token_count = config.token_count.saturating_sub(1);
        Ok(config)
    })?;

    Ok(Response::new()
        .add_attribute("method", "remove_token")
        .add_attribute("denom", denom))
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetToken { denom } => to_binary(&query_token(deps, denom)?),
        QueryMsg::ListTokens {} => to_binary(&list_tokens(deps)?),
        QueryMsg::GetConfig {} => to_binary(&query_config(deps)?),
    }
}

fn query_token(deps: Deps, denom: String) -> StdResult<TokenResponse> {
    let token = TOKENS.may_load(deps.storage, &denom)?;
    Ok(TokenResponse { token })
}

fn list_tokens(deps: Deps) -> StdResult<ListTokensResponse> {
    let tokens: Vec<Token> = TOKENS
        .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.into())?
        .into_iter()
        .map(|(_, token)| token)
        .collect();
    Ok(ListTokensResponse { tokens })
}

fn query_config(deps: Deps) -> StdResult<ConfigResponse> {
    let config = CONFIG.load(deps.storage)?;
    Ok(ConfigResponse {
        owner: config.owner.to_string(),
        token_count: config.token_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::testing::{mock_dependencies, mock_env, mock_info};
    use cosmwasm_std::from_binary;

    #[test]
    fn proper_initialization() {
        let mut deps = mock_dependencies();
        let msg = InstantiateMsg {};
        let info = mock_info("creator", &[]);

        let res = instantiate(deps.as_mut(), mock_env(), info, msg).unwrap();
        assert_eq!(0, res.messages.len());
    }

    #[test]
    fn register_and_query_token() {
        let mut deps = mock_dependencies();
        let creator = mock_info("creator", &[]);

        // Initialize
        instantiate(deps.as_mut(), mock_env(), creator.clone(), InstantiateMsg {}).unwrap();

        // Register a token
        let register_msg = ExecuteMsg::RegisterToken {
            denom: "inj".to_string(),
            name: "Injective".to_string(),
            symbol: "INJ".to_string(),
            decimals: 18,
        };
        execute(deps.as_mut(), mock_env(), creator, register_msg).unwrap();

        // Query the token
        let query_msg = QueryMsg::GetToken {
            denom: "inj".to_string(),
        };
        let res = query(deps.as_ref(), mock_env(), query_msg).unwrap();
        let token_resp: TokenResponse = from_binary(&res).unwrap();
        assert!(token_resp.token.is_some());
        assert_eq!(token_resp.token.unwrap().symbol, "INJ");
    }

    #[test]
    fn unauthorized_register_fails() {
        let mut deps = mock_dependencies();
        let creator = mock_info("creator", &[]);
        let unauthorized = mock_info("unauthorized", &[]);

        instantiate(deps.as_mut(), mock_env(), creator, InstantiateMsg {}).unwrap();

        let register_msg = ExecuteMsg::RegisterToken {
            denom: "fake".to_string(),
            name: "Fake".to_string(),
            symbol: "FK".to_string(),
            decimals: 6,
        };
        let err = execute(deps.as_mut(), mock_env(), unauthorized, register_msg).unwrap_err();
        assert_eq!(err, ContractError::Unauthorized {});
    }
}

    #[test]
    fn increment() {
        let mut deps = mock_dependencies_with_balance(&coins(2, "token"));

        let msg = InstantiateMsg { count: 17 };
        let info = mock_info("creator", &coins(2, "token"));
        let _res = instantiate(deps.as_mut(), mock_env(), info, msg).unwrap();

        // beneficiary can release it
        let info = mock_info("anyone", &coins(2, "token"));
        let msg = ExecuteMsg::Increment {};
        let _res = execute(deps.as_mut(), mock_env(), info, msg).unwrap();

        // should increase counter by 1
        let res = query(deps.as_ref(), mock_env(), QueryMsg::GetCount {}).unwrap();
        let value: CountResponse = from_binary(&res).unwrap();
        assert_eq!(18, value.count);
    }

    #[test]
    fn reset() {
        let mut deps = mock_dependencies_with_balance(&coins(2, "token"));

        let msg = InstantiateMsg { count: 17 };
        let info = mock_info("creator", &coins(2, "token"));
        let _res = instantiate(deps.as_mut(), mock_env(), info, msg).unwrap();

        // beneficiary can release it
        let unauth_info = mock_info("anyone", &coins(2, "token"));
        let msg = ExecuteMsg::Reset { count: 5 };
        let res = execute(deps.as_mut(), mock_env(), unauth_info, msg);
        match res {
            Err(ContractError::Unauthorized {}) => {}
            _ => panic!("Must return unauthorized error"),
        }

        // only the original creator can reset the counter
        let auth_info = mock_info("creator", &coins(2, "token"));
        let msg = ExecuteMsg::Reset { count: 5 };
        let _res = execute(deps.as_mut(), mock_env(), auth_info, msg).unwrap();

        // should now be 5
        let res = query(deps.as_ref(), mock_env(), QueryMsg::GetCount {}).unwrap();
        let value: CountResponse = from_binary(&res).unwrap();
        assert_eq!(5, value.count);
    }
}
