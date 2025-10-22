use std::{collections::HashMap, time::Instant};

use crate::*;
use borsh::BorshDeserialize;
use solana_sdk::{
    address_lookup_table::state::AddressLookupTable, message::VersionedMessage, pubkey::Pubkey,
    transaction::VersionedTransaction,
};

pub fn parse_transaction_data(
    transaction: VersionedTransaction,
) -> (Vec<MintData>, Vec<BuyData>, Vec<SellData>) {
    let parsing_start_time = Instant::now();
    let _signatures = transaction.signatures;
    let versioned_message = transaction.message;

    let mut mint_data: Vec<MintData> = Vec::new();
    let mut buy_data: Vec<BuyData> = Vec::new();
    let mut sell_data: Vec<SellData> = Vec::new();

    match versioned_message {
        VersionedMessage::V0(v0_message) => {
            //handle recentblockhash
            set_slot(v0_message.recent_blockhash);

            let mut account_keys = v0_message.account_keys.clone();

            if account_keys.contains(&PUMPFUN_PROGRAM_ID) {
                let _recent_blockhash = v0_message.recent_blockhash;
                let instructions = v0_message.instructions;

                for instruction in instructions.iter() {
                    let program_id = account_keys[instruction.program_id_index as usize];
                    if program_id == PUMPFUN_PROGRAM_ID {
                        if instruction.data.starts_with(&PUMP_FUN_MINT_DISCRIMINATOR) {
                            //handle alt accounts
                            let needed_accounts_indexes = vec![
                                instruction.accounts[0] as usize,
                                instruction.accounts[2] as usize,
                                instruction.accounts[3] as usize,
                                instruction.accounts[7] as usize,
                            ];
                            let max_index = needed_accounts_indexes.iter().max().copied().unwrap();

                            if max_index >= account_keys.len() {
                                println!("Need alt accounts to parse mint event");

                                //check if local cache has alt accounts
                                let cached_alt_accounts = LOOKUP_TABLE_ACCOUNTS.lock().unwrap();

                                for address_table_lookup in
                                    v0_message.address_table_lookups.iter().cloned()
                                {
                                    if let Some(existing_alt_accounts) = cached_alt_accounts
                                        .get(&address_table_lookup.account_key.to_string())
                                    {
                                        println!(
                                            "Found in local cache: {}",
                                            address_table_lookup.account_key.to_string()
                                        );
                                        let alt_accounts: Vec<Pubkey> = address_table_lookup
                                            .writable_indexes
                                            .iter()
                                            .chain(address_table_lookup.readonly_indexes.iter())
                                            .map(|element| {
                                                Pubkey::from_str_const(
                                                    &existing_alt_accounts[*element as usize],
                                                )
                                            })
                                            .collect();

                                        account_keys.extend_from_slice(&alt_accounts);
                                    } else {
                                        tokio::spawn(async move {
                                            fetch_alt_accounts(address_table_lookup.account_key);
                                        });
                                        break;
                                    }
                                }
                                continue;
                            }

                            let mut data = &instruction.data[8..];
                            let mint_ix_data = MintInstructionData::deserialize(&mut data).unwrap();
                            let mint_accounts = MintInstructionAccounts {
                                mint: account_keys[instruction.accounts[0] as usize],
                                bonding_curve: account_keys[instruction.accounts[2] as usize],
                                associated_bonding_curve: account_keys
                                    [instruction.accounts[3] as usize],
                                user: account_keys[instruction.accounts[7] as usize],
                                creator: mint_ix_data.creator,
                            };

                            let new_mint_data = MintData {
                                accounts: mint_accounts,
                            };
                            mint_data.push(new_mint_data);
                            // dev_log!("Parsing took :{:?}", parsing_start_time.elapsed());
                        } else if instruction.data.starts_with(&PUMP_FUN_BUY_DISCRIMINATOR) {
                            //handle alt accounts
                            let needed_accounts_indexes = vec![
                                instruction.accounts[2] as usize,
                                instruction.accounts[6] as usize,
                            ];
                            let max_index = needed_accounts_indexes.iter().max().copied().unwrap();

                            if max_index >= account_keys.len() {
                                println!("Need alt accounts to parse buy event");

                                //check if local cache has alt accounts
                                let cached_alt_accounts = LOOKUP_TABLE_ACCOUNTS.lock().unwrap();

                                for address_table_lookup in
                                    v0_message.address_table_lookups.iter().cloned()
                                {
                                    if let Some(existing_alt_accounts) = cached_alt_accounts
                                        .get(&address_table_lookup.account_key.to_string())
                                    {
                                        println!(
                                            "Found in local cache: {}",
                                            address_table_lookup.account_key.to_string()
                                        );
                                        let alt_accounts: Vec<Pubkey> = address_table_lookup
                                            .writable_indexes
                                            .iter()
                                            .chain(address_table_lookup.readonly_indexes.iter())
                                            .map(|element| {
                                                Pubkey::from_str_const(
                                                    &existing_alt_accounts[*element as usize],
                                                )
                                            })
                                            .collect();

                                        account_keys.extend_from_slice(&alt_accounts);
                                    } else {
                                        tokio::spawn(async move {
                                            fetch_alt_accounts(address_table_lookup.account_key);
                                        });
                                        println!(
                                            "Skipping...",
                                        );
                                        break;
                                    }
                                }
                                continue;
                            }

                            let mut data = &instruction.data[8..];
                            let buy_ix_data = BuyInstructionData::deserialize(&mut data).unwrap();
                            let buy_accounts = BuyInstructionAccounts {
                                mint: account_keys[instruction.accounts[2] as usize],
                                user: account_keys[instruction.accounts[6] as usize],
                            };

                            let new_buy_data = BuyData {
                                accounts: buy_accounts,
                                data: buy_ix_data,
                            };
                            buy_data.push(new_buy_data);
                            // dev_log!("Parsing took :{:?}", parsing_start_time.elapsed());
                        } else if instruction.data.starts_with(&PUMP_FUN_SELL_DISCRIMINATOR) {
                            //handle alt accounts
                            let needed_accounts_indexes = vec![
                                instruction.accounts[2] as usize,
                                instruction.accounts[6] as usize,
                            ];
                            let max_index = needed_accounts_indexes.iter().max().copied().unwrap();

                            if max_index >= account_keys.len() {
                                println!("Need alt accounts to parse sell event");

                                //check if local cache has alt accounts
                                let cached_alt_accounts = LOOKUP_TABLE_ACCOUNTS.lock().unwrap();

                                for address_table_lookup in
                                    v0_message.address_table_lookups.iter().cloned()
                                {
                                    if let Some(existing_alt_accounts) = cached_alt_accounts
                                        .get(&address_table_lookup.account_key.to_string())
                                    {
                                        println!(
                                            "Found in local cache: {}",
                                            address_table_lookup.account_key.to_string()
                                        );
                                        let alt_accounts: Vec<Pubkey> = address_table_lookup
                                            .writable_indexes
                                            .iter()
                                            .chain(address_table_lookup.readonly_indexes.iter())
                                            .map(|element| {
                                                Pubkey::from_str_const(
                                                    &existing_alt_accounts[*element as usize],
                                                )
                                            })
                                            .collect();

                                        account_keys.extend_from_slice(&alt_accounts);
                                    } else {
                                        tokio::spawn(async move {
                                            fetch_alt_accounts(address_table_lookup.account_key);
                                        });
                                        break;
                                    }
                                }
                                continue;
                            }

                            let mut data = &instruction.data[8..];
                            let sell_ix_data = SellInstructionData::deserialize(&mut data).unwrap();
                            let sell_accounts = SellInstructionAccounts {
                                mint: account_keys[instruction.accounts[2] as usize],
                                user: account_keys[instruction.accounts[6] as usize],
                            };

                            let new_sell_data = SellData {
                                accounts: sell_accounts,
                                data: sell_ix_data,
                            };
                            sell_data.push(new_sell_data);
                            // dev_log!("Parsing took :{:?}", parsing_start_time.elapsed());
                        }
                    }
                }
            }
        }

        VersionedMessage::Legacy(legacy_message) => {
            //handle recentblockhash
            set_slot(legacy_message.recent_blockhash);

            let account_keys = legacy_message.account_keys;
            if account_keys.contains(&PUMPFUN_PROGRAM_ID) {
                let _recent_blockhash = legacy_message.recent_blockhash;
                let instructions = legacy_message.instructions;

                instructions.iter().for_each(|instruction| {
                    let program_id = account_keys[instruction.program_id_index as usize];
                    if program_id == PUMPFUN_PROGRAM_ID {
                        if instruction.data.starts_with(&PUMP_FUN_MINT_DISCRIMINATOR) {
                            let mut data = &instruction.data[8..];
                            let mint_ix_data = MintInstructionData::deserialize(&mut data).unwrap();
                            let mint_accounts = MintInstructionAccounts {
                                mint: account_keys[instruction.accounts[0] as usize],
                                bonding_curve: account_keys[instruction.accounts[2] as usize],
                                associated_bonding_curve: account_keys
                                    [instruction.accounts[3] as usize],
                                user: account_keys[instruction.accounts[7] as usize],
                                creator: mint_ix_data.creator,
                            };

                            let new_mint_data = MintData {
                                accounts: mint_accounts,
                            };
                            mint_data.push(new_mint_data);
                        } else if instruction.data.starts_with(&PUMP_FUN_BUY_DISCRIMINATOR) {
                            let mut data = &instruction.data[8..];
                            let buy_ix_data = BuyInstructionData::deserialize(&mut data).unwrap();
                            let buy_accounts = BuyInstructionAccounts {
                                mint: account_keys[instruction.accounts[2] as usize],
                                user: account_keys[instruction.accounts[6] as usize],
                            };

                            let new_buy_data = BuyData {
                                accounts: buy_accounts,
                                data: buy_ix_data,
                            };
                            buy_data.push(new_buy_data);
                        } else if instruction.data.starts_with(&PUMP_FUN_SELL_DISCRIMINATOR) {
                            let mut data = &instruction.data[8..];
                            let sell_ix_data = SellInstructionData::deserialize(&mut data).unwrap();
                            let sell_accounts = SellInstructionAccounts {
                                mint: account_keys[instruction.accounts[0] as usize],
                                user: account_keys[instruction.accounts[0] as usize],
                            };

                            let new_sell_data = SellData {
                                accounts: sell_accounts,
                                data: sell_ix_data,
                            };
                            sell_data.push(new_sell_data);
                        }
                    }
                });
            }
        }
    };
    // println!("Parsing took :{:?}", parsing_start_time.elapsed());
    (mint_data, buy_data, sell_data)
}

pub fn fetch_alt_accounts(address_lookup_key: Pubkey) {
    println!(
        "Other thread is fetching via RPC client: {} ...",
        address_lookup_key.to_string()
    );

    let account = RPC_CLIENT.get_account(&address_lookup_key).unwrap();

    match AddressLookupTable::deserialize(&account.data) {
        Ok(result) => {
            let all_alt_accounts = result.addresses.to_vec();

            let mut new_alt_hashmap: HashMap<String, Vec<String>> = HashMap::new();
            new_alt_hashmap.insert(
                address_lookup_key.to_string(),
                all_alt_accounts
                    .iter()
                    .map(|element| element.to_string())
                    .collect(),
            );

            //writing to file
            if all_alt_accounts.len() == 256 {
                println!("Writing alt accounts to file and cache...");
                write_alt_to_file(new_alt_hashmap.clone());
            }

            //Writing to cache
            let mut cached_alt_accounts = LOOKUP_TABLE_ACCOUNTS.lock().unwrap();
            cached_alt_accounts.extend(new_alt_hashmap);
        }
        Err(_) => {}
    };
}
