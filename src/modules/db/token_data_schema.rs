use crate::*;
use colored::*;
use solana_sdk::pubkey::Pubkey;

#[derive(Clone, Debug)]
pub struct TokenDatabaseSchema {
    pub token_mint: Pubkey,
    pub token_creator: Pubkey,
    pub virtual_token_reverse: f64,
    pub virtual_sol_reverse: f64,
    pub token_price: f64,
    pub token_is_purchased: bool,
    pub token_balance: u64,
    pub token_buying_point_price: f64,
    pub token_marketcap: f64,
    pub tp_state: TPMode,
    pub tracked_tp_state: TPMode,
    pub ts_state: TSMode,
    pub tracked_ts_state: TSMode,
    pub tp_selling_plan: TPSellingPlan,
    pub pump_fun_swap_accounts: PumpFunSwapAccounts,
    pub token_copy_trade_status: TokenCopyTradeStatus,
    pub target_buy_amount: Option<u64>,
    pub target_sell_amount: Option<u64>,
    pub token_sell_status: TokenSellStatus,
}

impl TokenDatabaseSchema {
    pub fn new_from_mint(
        mint_data: MintData
    ) -> Self {
        info!(
            "[{}]\t\t\t*Mint: {}",
            "Mint".blue(),
            mint_data.accounts.mint.to_string(),
        );

        let initial_token_price = INITIAL_TOKEN_PRICE;
        let initial_token_marketcap = INITIAL_TOKEN_PRICE * INITIAL_VIRTUAL_TOKEN_REVERSE / 10f64.powi(6);

        let token_data = Self {
            token_mint: mint_data.accounts.mint,
            token_creator: mint_data.accounts.creator,
            virtual_token_reverse: INITIAL_VIRTUAL_TOKEN_REVERSE,
            virtual_sol_reverse: INITIAL_VIRTUAL_SOL_REVERSE,
            token_balance: 0,
            token_price: initial_token_price,
            token_is_purchased: false,
            token_marketcap: initial_token_marketcap,
            token_buying_point_price: 0.0,
            tp_state: TPMode::None,
            tracked_tp_state: TPMode::None,
            ts_state: TSMode::None,
            tracked_ts_state: TSMode::None,
            tp_selling_plan: TPSellingPlan {
                tp_1: 0,
                tp_2: 0,
                tp_3: 0,
                tp_4: 0,
                tp_5: 0,
            },
            pump_fun_swap_accounts: PumpFunSwapAccounts::from_mint(
                &mint_data.accounts
            ),
            token_copy_trade_status: TokenCopyTradeStatus::None,
            target_buy_amount: None,
            target_sell_amount: None,
            token_sell_status: TokenSellStatus::None,
        };
        let _ = TOKEN_DB.upsert(mint_data.accounts.mint.clone(), token_data.clone());
        token_data
    }

    pub fn update_sell_state_flag(&mut self) {
        if self.token_balance > 0 {
            self.tp_state = if self.token_price > self.token_buying_point_price * *TAKE_PROFIT_5
                && self.tp_state < TPMode::TP5
            {
                update!(
                    "[TP_UPDATED]\t*MINT: {}
                    \t*TP STATE: {:?} -> {:?},
                    \t*MC VARIANT: {} SOL (BUY) -> {} SOL (NOW)",
                    self.pump_fun_swap_accounts.mint,
                    self.tp_state,
                    TPMode::TP5,
                    self.token_buying_point_price * TOKEN_TOTAL_SUPPLY,
                    self.token_price * TOKEN_TOTAL_SUPPLY as f64,
                );
                TPMode::TP5
            } else if self.token_price > self.token_buying_point_price * *TAKE_PROFIT_4
                && self.tp_state < TPMode::TP4
            {
                update!(
                    "[TP_UPDATED]\t*MINT: {}
                    \t*TP STATE: {:?} -> {:?},
                    \t*MC VARIANT: {} SOL (BUY) -> {} SOL (NOW)",
                    self.pump_fun_swap_accounts.mint,
                    self.tp_state,
                    TPMode::TP4,
                    self.token_buying_point_price * TOKEN_TOTAL_SUPPLY,
                    self.token_price * TOKEN_TOTAL_SUPPLY,
                );
                TPMode::TP4
            } else if self.token_price > self.token_buying_point_price * *TAKE_PROFIT_3
                && self.tp_state < TPMode::TP3
            {
                update!(
                    "[TP_UPDATED]\t*MINT: {}
                    \t*TP STATE: {:?} -> {:?},
                    \t*MC VARIANT: {} SOL (BUY) -> {} SOL (NOW)",
                    self.pump_fun_swap_accounts.mint,
                    self.tp_state,
                    TPMode::TP4,
                    self.token_buying_point_price * TOKEN_TOTAL_SUPPLY,
                    self.token_price * TOKEN_TOTAL_SUPPLY,
                );
                TPMode::TP3
            } else if self.token_price > self.token_buying_point_price * *TAKE_PROFIT_2
                && self.tp_state < TPMode::TP2
            {
                update!(
                    "[TP_UPDATED]\t*MINT: {}
                    \t*TP STATE: {:?} -> {:?},
                    \t*MC VARIANT: {} SOL (BUY) -> {} SOL (NOW)",
                    self.pump_fun_swap_accounts.mint,
                    self.tp_state,
                    TPMode::TP2,
                    self.token_buying_point_price * TOKEN_TOTAL_SUPPLY,
                    self.token_price * TOKEN_TOTAL_SUPPLY,
                );
                TPMode::TP2
            } else if self.token_price > self.token_buying_point_price * *TAKE_PROFIT_1
                && self.tp_state < TPMode::TP1
            {
                update!(
                    "[TP_UPDATED]\t*MINT: {}
                    \t*TP STATE: {:?} -> {:?},
                    \t*MC VARIANT: {} SOL (BUY) -> {} SOL (NOW)",
                    self.pump_fun_swap_accounts.mint,
                    self.tp_state,
                    TPMode::TP1,
                    self.token_buying_point_price * TOKEN_TOTAL_SUPPLY,
                    self.token_price * TOKEN_TOTAL_SUPPLY,
                );
                TPMode::TP1
            } else if self.token_price < self.token_buying_point_price * *STOP_LOSS
                && self.tp_state < TPMode::SL
            {
                update!(
                    "[TP_UPDATED]\t*MINT: {}
                    \t*TP STATE: {:?} -> {:?},
                    \t*MC VARIANT: {} SOL (BUY) -> {} SOL (NOW)",
                    self.pump_fun_swap_accounts.mint,
                    self.tp_state,
                    TPMode::SL,
                    self.token_buying_point_price * TOKEN_TOTAL_SUPPLY,
                    self.token_price * TOKEN_TOTAL_SUPPLY,
                );
                TPMode::SL
            } else {
                self.tp_state.clone()
            };

            // dev_log!(
            //     "[POOL STATE UPDATE]\t*MINT {:<12} ,
            //     \t*TX HASH: {}
            //     \t*CURRENT MC: {:.5} SOL , PEAK MC: {:.5} SOL, BUYING POINT MC: {:.5} SOL
            //     \t*PRICE VARIANT PCNT: {:3.5} % , FALL PCNT: {:3.5} %
            //     \t*ts_state: {:?} , tp_state: {:?}",
            //     &self.pump_fun_swap_accounts.mint.to_string(),
            //     solscan!(tx_id),
            //     &self.token_price * PUMP_FUN_TOKEN_TOTAL_SUPPLY as f64,
            //     &self.token_peak_price * PUMP_FUN_TOKEN_TOTAL_SUPPLY as f64,
            //     &self.token_buying_point_price * PUMP_FUN_TOKEN_TOTAL_SUPPLY as f64,
            //     &self.token_price * 100.0 / &self.token_buying_point_price,
            //     100.0 * (&self.token_peak_price - &self.token_price) / &self.token_peak_price,
            //     self.ts_state,
            //     self.tp_state,
            // );
        }
    }

}

#[derive(Debug, Clone, PartialEq, PartialOrd, Copy)]
pub enum TSMode {
    None,
    TS1Triggered,
    TS1Stop,
    TS2Triggered,
    TS2Stop,
    TS3Triggered,
    TS3Stop,
    TS4Triggered,
    TS4Stop,
    TS5Triggered,
    TS5Stop,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Copy)]
pub enum TPMode {
    None,
    TP1,
    TP2,
    TP3,
    TP4,
    TP5,
    CopyModeTp,
    SL,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Copy)]
pub enum TokenSniperStatus {
    None,
    TokenMinted,
    SniperTradeSubmitted,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Copy)]
pub enum TokenCopyTradeStatus {
    None,
    TargetBought,
    TargetSold,
    CopyTradeSubmitted,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Copy)]

pub enum TokenBlacklistInfo {
    None,
    NotBlacklistedToken,
    BlacklistedToken,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Copy)]
pub enum TokenSellStatus {
    None,
    SellTradeSubmitted,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Copy)]
pub enum TokenEvent {
    MintTokenEvent,
    BuyTokenEvent,
    SellTokenEvent,
}

#[derive(Debug, Clone, Copy)]
pub struct TSStopSellingPlan {
    pub ts_1_stop: u64,
    pub ts_2_stop: u64,
    pub ts_3_stop: u64,
    pub ts_4_stop: u64,
    pub ts_5_stop: u64,
}

#[derive(Debug, Clone, Copy)]
pub struct TPSellingPlan {
    pub tp_1: u64,
    pub tp_2: u64,
    pub tp_3: u64,
    pub tp_4: u64,
    pub tp_5: u64,
}

#[derive(Debug, Clone)]
pub struct LastEvent {
    pub tx_hash: String,
    pub last_tracked_event: TokenEvent,
    pub last_activity_timestamp: i64,
}

#[derive(Debug, Clone)]
pub struct TokenHoldersInfo {
    pub holder_accounts: Vec<Pubkey>,
    pub max_holder: Option<Pubkey>,
    pub max_holder_percent: f64,
}
