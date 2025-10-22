use crate::*;
use colored::*;

pub fn update_status_from_buy_event(
    mut token_data: TokenDatabaseSchema,
    buy_data: BuyData,
) -> TokenDatabaseSchema {
    let updated_virtual_token_reverse =
        token_data.virtual_token_reverse - buy_data.data.amount as f64;

    let updated_virtual_sol_reverse =
        INITIAL_VIRTUAL_SOL_REVERSE * INITIAL_VIRTUAL_TOKEN_REVERSE / updated_virtual_token_reverse;
    let updated_token_price = (updated_virtual_sol_reverse / 10f64.powi(9))
        / (updated_virtual_token_reverse / 10f64.powi(6));

    let buying_price = ((updated_virtual_sol_reverse - token_data.virtual_sol_reverse)
        / 10f64.powi(9))
        / (buy_data.data.amount as f64 / 10f64.powi(6));

    token_data.virtual_sol_reverse = updated_virtual_sol_reverse;
    token_data.virtual_token_reverse = updated_virtual_token_reverse;
    token_data.token_price = updated_token_price;
    token_data.token_marketcap = updated_token_price * TOKEN_TOTAL_SUPPLY / 10f64.powi(6);

    info!(
        "[{}]\t*Mint: {}\t*MC: {:.2} SOL",
        if token_data.token_is_purchased {
            "Detect-Holding"
        } else {
            "Detect-Waiting"
        },
        token_data.token_mint,
        token_data.token_marketcap,
    );

    if buy_data.accounts.user == *SIGNER_PUBKEY {
        info!(
            "[My tx]\t[{}]\t*mint: {}",
            "Buy".green(),
            buy_data.accounts.mint.to_string()
        );
        token_data.token_is_purchased = true;
        token_data.token_buying_point_price = buying_price;
        token_data.token_balance += buy_data.data.amount;

        token_data.tp_selling_plan = TPSellingPlan {
            tp_1: (*TAKE_PROFIT_1_PCNT * (token_data.token_balance as f64)) as u64,
            tp_2: (*TAKE_PROFIT_2_PCNT * (token_data.token_balance as f64)) as u64,
            tp_3: (*TAKE_PROFIT_3_PCNT * (token_data.token_balance as f64)) as u64,
            tp_4: (*TAKE_PROFIT_4_PCNT * (token_data.token_balance as f64)) as u64,
            tp_5: (*TAKE_PROFIT_5_PCNT * (token_data.token_balance as f64)) as u64,
        };

        update!(
            "Mint: {}\t*TPSellingPlan {:#?}",
            buy_data.accounts.mint.to_string(),
            token_data.tp_selling_plan,
        );
    }
    let _ = TOKEN_DB.upsert(buy_data.accounts.mint.clone(), token_data.clone());
    token_data.clone()
}

pub fn update_status_from_sell_event(
    mut token_data: TokenDatabaseSchema,
    sell_data: SellData,
) -> Option<TokenDatabaseSchema> {
    let updated_virtual_token_reverse =
        token_data.virtual_token_reverse + sell_data.data.amount as f64;
    let updated_virtual_sol_reverse =
        INITIAL_VIRTUAL_SOL_REVERSE * INITIAL_VIRTUAL_TOKEN_REVERSE / updated_virtual_token_reverse;
    let updated_token_price = (updated_virtual_sol_reverse / 10f64.powi(9))
        / (updated_virtual_token_reverse / 10f64.powi(6));

    token_data.virtual_sol_reverse = updated_virtual_sol_reverse;
    token_data.virtual_token_reverse = updated_virtual_token_reverse;
    token_data.token_price = updated_token_price;
    token_data.token_marketcap = updated_token_price * TOKEN_TOTAL_SUPPLY / 10f64.powi(6);

    info!(
        "[{}]\t*Mint: {}\t*MC: {:.2} SOL",
        if token_data.token_is_purchased {
            "Detect-Holding"
        } else {
            "Detect-Waiting"
        },
        token_data.token_mint,
        token_data.token_marketcap,
    );

    if sell_data.accounts.user == *SIGNER_PUBKEY {
        info!(
            "[My Tx]\t[{}]\t*mint: {}",
            "Sell".red(),
            sell_data.accounts.mint.to_string()
        );
        token_data.token_balance -= sell_data.data.amount;

        if token_data.token_balance > 0 {
            let _ = TOKEN_DB.upsert(sell_data.accounts.mint.clone(), token_data.clone());
            Some(token_data.clone())
        } else {
            let _ = TOKEN_DB.delete(sell_data.accounts.mint.clone());
            None
        }
    } else {
        let _ = TOKEN_DB.upsert(sell_data.accounts.mint.clone(), token_data.clone());
        Some(token_data.clone())
    }
}

////////////////////////// copy mode //////////////////
