use dashmap::DashSet;
use jito_protos::shredstream::{
    SubscribeEntriesRequest, shredstream_proxy_client::ShredstreamProxyClient,
};
use once_cell::sync::Lazy;
use shred_test::*;
use solana_sdk::signature::Signature;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

pub static LAUNCHED_TOKEN_METADATA_SET: Lazy<Arc<DashSet<String>>> =
    Lazy::new(|| Arc::new(DashSet::new()));

const MAX_QUEUE_SIZE: usize = 10; // Smaller queue = less latency
const RECONNECT_TIMEOUT: u64 = 600; // Reconnect to jito every 600 seconds
const SPEED_CHECK_INTERVAL: u64 = 30; //Check processing speed every 30 seconds

#[derive(Debug)]
pub struct ProcessedTx {
    pub signature: Signature,
    pub unit: u32,
    pub micro_lamports: u64,
    pub mint_metadata: Option<MintMetaData>,
    pub dev_buy_data: Option<BuyData>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    //initialize zero slot http endpoint
    let _http_client = &*ZERO_SLOT_HTTP_CLIENT;

    let (tx_sender, mut tx_receiver) = mpsc::channel::<ProcessedTx>(MAX_QUEUE_SIZE);

    println!("🎯 Starting sniper bot...");
    // Start processor task
    tokio::spawn(async move {
        process_tx_queue(&mut tx_receiver).await;
    });

    // Main loop with reconnection
    loop {
        match run_jito_stream(&tx_sender).await {
            Ok(_) => {
                info!("🌍 Reconnecting Jito after 10 minutes to avoid backlog...");
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            Err(e) => {
                eprintln!("Stream error: {:?}, reconnecting in 1s...", e);
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    }
}

async fn run_jito_stream(
    tx_sender: &mpsc::Sender<ProcessedTx>,
) -> Result<(), Box<dyn std::error::Error>> {
    // Connect to Jito
    let mut client = ShredstreamProxyClient::connect("http://127.0.0.1:8001").await?;

    let mut stream = client
        .subscribe_entries(SubscribeEntriesRequest {})
        .await?
        .into_inner();

    println!("📡  Connected to Jito, starting real-time processing...");

    let connection_start = Instant::now();
    let mut processed_count = 0;
    let mut last_stats = Instant::now();

    // Process with timeout
    while let Some(slot_entry_result) = stream.message().await.unwrap() {
        if connection_start.elapsed() > Duration::from_secs(RECONNECT_TIMEOUT) {
            break;
        }

        // Check queue backpressure
        let queue_capacity = tx_sender.capacity();
        if queue_capacity == 0 {
            println!("[BACKPRESSURE] Queue full, reconnecting to clear backlog...");
            break;
        }

        if let Ok(entries) =
            bincode::deserialize::<Vec<solana_entry::entry::Entry>>(&slot_entry_result.entries)
        {
            processed_count += entries.len();

            for entry in entries {
                for transaction in &entry.transactions {
                    if !is_pumpfun_transaction_fast(transaction) {
                        continue;
                    }

                    let parsed = parse_transaction_data(transaction.clone());
                    let (signature, (unit, micro_lamports), mint_metadata, dev_buy_data) = parsed;

                    // Check condition
                    if dev_buy_data.is_some() {
                        let tx_option = if (unit, micro_lamports) == (320000, 350000)
                            || micro_lamports == 666666
                            || micro_lamports == 6666666
                        {
                            Some(ProcessedTx {
                                signature,
                                unit,
                                micro_lamports,
                                mint_metadata,
                                dev_buy_data,
                            })
                        } else if let Some(data) = mint_metadata.clone()
                            && data.token_version == TokenVersion::V1
                        {
                            Some(ProcessedTx {
                                signature,
                                unit,
                                micro_lamports,
                                mint_metadata,
                                dev_buy_data,
                            })
                        } else {
                            None
                        };

                        if let Some(tx) = tx_option {
                            if tx_sender.try_send(tx).is_err() {
                                println!("Queue overflow, skipping rest of entry");
                                break; // Skip rest of this entry
                            }
                        }
                    }
                }
            }

            // check speed interval
            if last_stats.elapsed() > Duration::from_secs(SPEED_CHECK_INTERVAL) {
                let elapsed = connection_start.elapsed();
                let tps = processed_count as f64 / elapsed.as_secs_f64();
                if tps < 1500.0 {
                    println!("[ 🟠 warning ]: {} txs/s, reconnecting...", tps);
                    break;
                }
                last_stats = Instant::now();
            }
        }
    }

    drop(client);
    drop(stream);
    return Ok(());
}

async fn process_tx_queue(receiver: &mut mpsc::Receiver<ProcessedTx>) {
    println!("🚀 Bot transaction build processor started.");
    while let Some(tx) = receiver.recv().await {
        if let (unit, micro_lamports, Some(mint_metadata), Some(dev_buy_ix)) = (
            tx.unit,
            tx.micro_lamports,
            tx.mint_metadata,
            tx.dev_buy_data,
        ) {
            println!(
                "[ ♻ Hash ]: {}\t[Mint]: {}
                \t*Unit: {}\t*Price: {}",
                tx.signature, dev_buy_ix.accounts.mint, unit, micro_lamports
            );

            tokio::spawn(process_single_pumpfun_tx(
                tx.signature,
                unit,
                micro_lamports,
                mint_metadata,
                dev_buy_ix,
            ));
        }
    }
}

async fn process_single_pumpfun_tx(
    signature: Signature,
    unit: u32,
    micro_lamports: u64,
    mint_metadata: MintMetaData,
    dev_buy_ix: BuyData,
) {
    //Save mint metadata to prevent spam launch
    let is_existing = LAUNCHED_TOKEN_METADATA_SET.contains(&mint_metadata.uri)
        && (unit, micro_lamports) == (320000, 350000);

    if is_existing {
        println!("🟠 Spam launch!!!, Symbol: {}", mint_metadata.symbol);
    } else {
        let dev_buy_sol: f64 = (30000000000.0 * 1073000000000000.0
            / (1073000000000000.0 - dev_buy_ix.data.amount as f64)
            - 30000000000.0)
            / 10f64.powi(9);

        let dev_buy_sol_lamports = (dev_buy_sol * 10f64.powi(9)) as u64;

        let is_profitable = if (unit, micro_lamports) == (320000, 350000)
            && ((dev_buy_sol > 2.69 && dev_buy_sol < 2.71)
                || (dev_buy_sol > 2.49 && dev_buy_sol < 2.51)
                || (dev_buy_sol > 2.79 && dev_buy_sol < 2.81)
                || (dev_buy_sol > 0.99 && dev_buy_sol < 1.01)
                || (dev_buy_sol > 1.99 && dev_buy_sol < 2.01)
                || (dev_buy_sol > 1.79 && dev_buy_sol < 1.81)
                || (dev_buy_sol > 1.19 && dev_buy_sol < 1.21)
                || (dev_buy_sol > 0.09 && dev_buy_sol < 0.11))
        {
            true // change this as true in normal
        } else if micro_lamports == 6666666
            && dev_buy_sol_lamports % 1000000 > 0
            && dev_buy_sol_lamports % 1000000 < 6000
            && dev_buy_sol as u64 != 4
        {
            true
        } else if micro_lamports == 666666
            && ((dev_buy_sol <= 1.46627570 && dev_buy_sol >= 1.46627560)
                || (dev_buy_sol <= 3.083247690 && dev_buy_sol >= 3.083247680)
                || (dev_buy_sol >= 0.282220130 && dev_buy_sol <= 0.282220140))
        {
            true
        } else if mint_metadata.token_version == TokenVersion::V1
            && (dev_buy_sol > 4.99 && dev_buy_sol < 5.01)
        {
            true
        } else {
            false
        };

        if is_profitable {
            LAUNCHED_TOKEN_METADATA_SET.insert(mint_metadata.uri);
            let token_price: f64 = (30.0 + dev_buy_sol)
                / (1073000000.0 - dev_buy_ix.data.amount as f64 / 10f64.powi(6));

            info!(
                "[SNIPE]
                \t*Hash: {:?}
                \t*Version: {:?}
                \t*Dev buy: {:.9} SOL
                \t*Mint: {}",
                signature, mint_metadata.token_version, dev_buy_sol, dev_buy_ix.accounts.mint
            );

            let buy_tx_remaining_counter = get_buy_tx_remain_counter();
            if !*DEV_MODE || buy_tx_remaining_counter != 0 {
                decrese_buy_tx_remain_counter();

                // Build transaction
                let mut pumpfun_swap_accounts =
                    PumpFunSwapAccounts::from_dev_buy(&dev_buy_ix.accounts);

                let mut instructions = Vec::new();
                let create_ata_ix = pumpfun_swap_accounts.get_create_ata_idempotent_ix();
                let buy_ix = if (unit, micro_lamports) == (320000, 350000) {
                    pumpfun_swap_accounts.get_buy_ix(0.096, token_price)
                } else {
                    pumpfun_swap_accounts.get_buy_ix(*BUY_AMOUNT_SOL, token_price)
                };

                instructions.push(create_ata_ix);
                instructions.push(buy_ix);

                tokio::spawn(async move {
                    let _ = send_0slot_transaction(instructions).await;
                });
            }
        }
    };
}
