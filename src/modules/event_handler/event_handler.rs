use crate::*;
use dashmap::DashMap;
use solana_sdk::pubkey::Pubkey;

pub fn handle_sniper_event(
    trade_data: (Vec<MintData>, Vec<BuyData>, Vec<SellData>),
) -> DashMap<Pubkey, TokenDatabaseSchema> {
    let (mint_datas, buy_datas, sell_datas) = trade_data;

    let return_data: DashMap<Pubkey, TokenDatabaseSchema> = DashMap::new();

    for (_i, mint_data) in mint_datas.iter().enumerate() {
        let token_data: TokenDatabaseSchema = TokenDatabaseSchema::new_from_mint(mint_data.clone());
        return_data.insert(token_data.token_mint, token_data);
    }

    for (_i, buy_data) in buy_datas.iter().enumerate() {
        if let Some(token_data) = TOKEN_DB.get(buy_data.accounts.mint).unwrap() {
            let updated_token_data: TokenDatabaseSchema = update_status_from_buy_event(token_data, buy_data.clone());
            return_data.insert(updated_token_data.token_mint, updated_token_data);
        }
    }

    for (_i, sell_data) in sell_datas.iter().enumerate() {
        if let Some(token_data) = TOKEN_DB.get(sell_data.accounts.mint).unwrap() {
            if let Some(updated_token_data) = update_status_from_sell_event(
                token_data.clone(),
                sell_data.clone(),
            ) {
                return_data.insert(updated_token_data.token_mint, updated_token_data);
            }
        }
    }
    return_data
}
