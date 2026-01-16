use crate::*;
use borsh::BorshDeserialize;
use solana_sdk::{
    message::VersionedMessage, pubkey::Pubkey, signature::Signature,
    transaction::VersionedTransaction,
};

pub fn is_pumpfun_transaction_fast(transaction: &VersionedTransaction) -> bool {
    match &transaction.message {
        VersionedMessage::V0(v0_msg) => {
            for ix in &v0_msg.instructions {
                if let Some(program_id) = v0_msg.account_keys.get(ix.program_id_index as usize) {
                    if *program_id == PUMPFUN_PROGRAM_ID {
                        return true;
                    }
                }
            }
            false
        }
        VersionedMessage::Legacy(legacy_msg) => {
            for ix in &legacy_msg.instructions {
                if let Some(program_id) = legacy_msg.account_keys.get(ix.program_id_index as usize)
                {
                    if *program_id == PUMPFUN_PROGRAM_ID {
                        return true;
                    }
                }
            }
            false
        }
    }
}

pub fn parse_transaction_data(
    transaction: VersionedTransaction,
) -> (Signature, (u32, u64), Option<MintMetaData>, Option<BuyData>) {
    let signature = transaction.signatures[0];
    let versioned_message = transaction.message;

    let mut is_mint_tx = false;
    let mut token_creator: Option<Pubkey> = None;
    let mut budget_compute_unit_limit = 0;
    let mut budget_compute_price_micro_lamports = 0;
    let mut mint_metadata: Option<MintMetaData> = None;
    let mut dev_buy_data: Option<BuyData> = None;

    match versioned_message {
        VersionedMessage::V0(v0_message) => {
            let account_keys = v0_message.account_keys.clone();

            if account_keys.contains(&PUMPFUN_PROGRAM_ID) {
                set_slot(v0_message.recent_blockhash);
                let instructions = v0_message.instructions;

                for instruction in instructions.iter() {
                    let program_id = account_keys[instruction.program_id_index as usize];

                    //handle budget compute unit limit and price
                    if program_id == BUDGET_COMPUTE_PROGRAM {
                        if instruction
                            .data
                            .starts_with(&SET_BUDGET_COMPUTE_UNIT_LIMIT_DISCRIMINATOR)
                        {
                            let mut data = &instruction.data[1..];
                            let budget_compute_unit_limit_data =
                                match BudgetComputeUnitLimit::deserialize(&mut data) {
                                    Ok(data) => data,
                                    Err(_) => continue,
                                };
                            budget_compute_unit_limit = budget_compute_unit_limit_data.unit;
                        } else if instruction
                            .data
                            .starts_with(&SET_BUDGET_COMPUTE_UNIT_PRICE_DISCRIMINATOR)
                        {
                            let mut data = &instruction.data[1..];
                            let budget_compute_price =
                                match BudgetComputeUnitPrice::deserialize(&mut data) {
                                    Ok(data) => data,
                                    Err(_) => continue,
                                };
                            budget_compute_price_micro_lamports =
                                budget_compute_price.micro_lamports;
                        }
                    } else if program_id == PUMPFUN_PROGRAM_ID {
                        if instruction
                            .data
                            .starts_with(&PUMP_FUN_CREATE_V1_DISCRIMINATOR)
                        {
                            is_mint_tx = true;
                            let mut data = &instruction.data[8..];
                            let mint_ix_data = match MintInstructionData::deserialize(&mut data) {
                                Ok(data) => data,
                                Err(_) => continue,
                            };
                            let token_metadata = MintMetaData {
                                uri: mint_ix_data.uri,
                                symbol: mint_ix_data.symbol,
                                token_version: TokenVersion::V1
                            };

                            mint_metadata = Some(token_metadata);
                            token_creator = Some(mint_ix_data.creator);
                        } else if instruction
                            .data
                            .starts_with(&PUMP_FUN_CREATE_V2_DISCRIMINATOR)
                        {
                            is_mint_tx = true;
                            let mut data = &instruction.data[8..];
                            let mint_ix_data = match MintInstructionData::deserialize(&mut data) {
                                Ok(data) => data,
                                Err(_) => continue,
                            };
                            let token_metadata = MintMetaData {
                                uri: mint_ix_data.uri,
                                symbol: mint_ix_data.symbol,
                                token_version: TokenVersion::V2
                            };

                            mint_metadata = Some(token_metadata);
                            token_creator = Some(mint_ix_data.creator);
                        } else if (instruction.data.starts_with(&PUMP_FUN_BUY_DISCRIMINATOR)
                            || instruction
                                .data
                                .starts_with(&PUMP_FUN_BUY_EXACT_IN_DISCRIMINATOR))
                            && is_mint_tx
                        {
                            let needed_account_keys_index = vec![
                                instruction.accounts[1] as usize,
                                instruction.accounts[2] as usize,
                                instruction.accounts[3] as usize,
                                instruction.accounts[4] as usize,
                                instruction.accounts[6] as usize,
                                instruction.accounts[8] as usize,
                                instruction.accounts[9] as usize,
                            ];
                            let max_index = needed_account_keys_index.iter().max();

                            if let Some(max_index_value) = max_index
                                && account_keys.len() > *max_index_value
                            {
                                let mut data = &instruction.data[8..];
                                let buy_ix_data = match BuyInstructionData::deserialize(&mut data) {
                                    Ok(data) => data,
                                    Err(_) => continue,
                                };
                                let buy_accounts = BuyInstructionAccounts {
                                    fee_recipient: account_keys[instruction.accounts[1] as usize],
                                    mint: account_keys[instruction.accounts[2] as usize],
                                    bonding_curve: account_keys[instruction.accounts[3] as usize],
                                    associated_bonding_curve: account_keys
                                        [instruction.accounts[4] as usize],
                                    user: account_keys[instruction.accounts[6] as usize],
                                    token_program: account_keys[instruction.accounts[8] as usize],
                                    creator_vault: account_keys[instruction.accounts[9] as usize],
                                };

                                let new_buy_data = BuyData {
                                    accounts: buy_accounts.clone(),
                                    data: buy_ix_data,
                                };

                                if Some(buy_accounts.user) == token_creator {
                                    dev_buy_data = Some(new_buy_data);
                                }
                            }
                        }
                    }
                }
            }
        }

        VersionedMessage::Legacy(legacy_message) => {
            let account_keys = legacy_message.account_keys;
            if account_keys.contains(&PUMPFUN_PROGRAM_ID) {
                set_slot(legacy_message.recent_blockhash);
                let instructions = legacy_message.instructions;

                for instruction in instructions.iter() {
                    let program_id = account_keys[instruction.program_id_index as usize];

                    if program_id == BUDGET_COMPUTE_PROGRAM {
                        if instruction
                            .data
                            .starts_with(&SET_BUDGET_COMPUTE_UNIT_LIMIT_DISCRIMINATOR)
                        {
                            let mut data = &instruction.data[1..];
                            let budget_compute_unit_limit_data =
                                match BudgetComputeUnitLimit::deserialize(&mut data) {
                                    Ok(data) => data,
                                    Err(_) => continue,
                                };
                            budget_compute_unit_limit = budget_compute_unit_limit_data.unit;
                        } else if instruction
                            .data
                            .starts_with(&SET_BUDGET_COMPUTE_UNIT_PRICE_DISCRIMINATOR)
                        {
                            let mut data = &instruction.data[1..];
                            let budget_compute_price =
                                match BudgetComputeUnitPrice::deserialize(&mut data) {
                                    Ok(data) => data,
                                    Err(_) => continue,
                                };
                            budget_compute_price_micro_lamports =
                                budget_compute_price.micro_lamports;
                        }
                    } else if program_id == PUMPFUN_PROGRAM_ID {
                        if instruction
                            .data
                            .starts_with(&PUMP_FUN_CREATE_V1_DISCRIMINATOR)
                        {
                            is_mint_tx = true;
                            let mut data = &instruction.data[8..];
                            let mint_ix_data = match MintInstructionData::deserialize(&mut data) {
                                Ok(data) => data,
                                Err(_) => continue,
                            };
                            token_creator = Some(mint_ix_data.creator);
                        } else if instruction
                            .data
                            .starts_with(&PUMP_FUN_CREATE_V2_DISCRIMINATOR)
                        {
                            is_mint_tx = true;
                            let mut data = &instruction.data[8..];
                            let mint_ix_data = match MintInstructionData::deserialize(&mut data) {
                                Ok(data) => data,
                                Err(_) => continue,
                            };
                            token_creator = Some(mint_ix_data.creator);
                        } else if (instruction.data.starts_with(&PUMP_FUN_BUY_DISCRIMINATOR)
                            || instruction
                                .data
                                .starts_with(&PUMP_FUN_BUY_EXACT_IN_DISCRIMINATOR))
                            && is_mint_tx
                        {
                            let needed_account_keys_index = vec![
                                instruction.accounts[1] as usize,
                                instruction.accounts[2] as usize,
                                instruction.accounts[3] as usize,
                                instruction.accounts[4] as usize,
                                instruction.accounts[6] as usize,
                                instruction.accounts[8] as usize,
                                instruction.accounts[9] as usize,
                            ];
                            let max_index = needed_account_keys_index.iter().max();

                            if let Some(max_index_value) = max_index
                                && account_keys.len() > *max_index_value
                            {
                                let mut data = &instruction.data[8..];
                                let buy_ix_data = match BuyInstructionData::deserialize(&mut data) {
                                    Ok(data) => data,
                                    Err(_) => continue,
                                };
                                let buy_accounts = BuyInstructionAccounts {
                                    fee_recipient: account_keys[instruction.accounts[1] as usize],
                                    mint: account_keys[instruction.accounts[2] as usize],
                                    bonding_curve: account_keys[instruction.accounts[3] as usize],
                                    associated_bonding_curve: account_keys
                                        [instruction.accounts[4] as usize],
                                    user: account_keys[instruction.accounts[6] as usize],
                                    token_program: account_keys[instruction.accounts[8] as usize],
                                    creator_vault: account_keys[instruction.accounts[9] as usize],
                                };

                                let new_buy_data = BuyData {
                                    accounts: buy_accounts.clone(),
                                    data: buy_ix_data,
                                };

                                if Some(buy_accounts.user) == token_creator {
                                    dev_buy_data = Some(new_buy_data);
                                }
                            }
                        }
                    }
                }
            }
        }
    };

    (
        signature,
        (
            budget_compute_unit_limit,
            budget_compute_price_micro_lamports,
        ),
        mint_metadata,
        dev_buy_data,
    )
}
