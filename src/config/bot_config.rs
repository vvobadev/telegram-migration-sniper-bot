use crate::*;
use lazy_static::lazy_static;
use once_cell::sync::Lazy;
use reqwest::Client;
use solana_sdk::{
    pubkey::Pubkey,
    signer::{Signer, keypair::Keypair},
};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::time::Duration;

use crate::CONFIG;

//Bot mode
pub static DEV_MODE: Lazy<bool> = Lazy::new(|| CONFIG.mode.is_dev_mode);
pub static BUY_TX_COUNTER: Lazy<AtomicI32> =
    Lazy::new(|| AtomicI32::new(CONFIG.mode.buy_tx_counter));

pub fn decrese_buy_tx_remain_counter() {
    BUY_TX_COUNTER.fetch_sub(1, Ordering::SeqCst);
}

pub fn get_buy_tx_remain_counter() -> i32 {
    BUY_TX_COUNTER.load(Ordering::SeqCst)
}

//Wallet key
pub static SIGNER_KEYPAIR: Lazy<Keypair> = Lazy::new(|| {
    let wallet: Keypair = Keypair::from_base58_string(&CONFIG.wallet_config.private_key);
    wallet
});

pub static SIGNER_PUBKEY: Lazy<Pubkey> = Lazy::new(|| {
    let wallet: Keypair = Keypair::from_base58_string(&CONFIG.wallet_config.private_key);
    wallet.pubkey()
});


pub static ZERO_SLOT_HTTP_CLIENT: Lazy<Arc<Client>> = Lazy::new(|| {
    println!("🔄 Initializing 0-slot HTTP client...");
    
    let client = Client::builder()
        .pool_idle_timeout(Duration::from_secs(300))     // 5 minutes
        .pool_max_idle_per_host(5)                       // Multiple connections
        .tcp_keepalive(Duration::from_secs(10))          // Frequent keep-alive
        .tcp_nodelay(true)                               // MUST for low latency
        .connect_timeout(Duration::from_secs(3))         // Fast connection
        .timeout(Duration::from_secs(10))                // Reasonable timeout
        .http2_keep_alive_interval(Duration::from_secs(20))
        .http2_keep_alive_timeout(Duration::from_secs(90))
        .http2_keep_alive_while_idle(true)
        .use_rustls_tls()                                // Faster TLS
        .build()
        .expect("Failed to build 0-slot HTTP client");
    
    // PRE-WARM THIS SPECIFIC ENDPOINT
    let client_arc = Arc::new(client);
    pre_warm_zero_slot_endpoint(client_arc.clone());
    
    client_arc
});

//Buy setting
pub static BUY_AMOUNT_SOL: Lazy<f64> = Lazy::new(|| CONFIG.buy_setting.buy_amount_sol);

//Slippage
pub static SLIPPAGE: Lazy<f64> =
    Lazy::new(|| 1.0 + CONFIG.slippage_config.slippage_percent as f64 / 100.0);

//Fee
pub static PRIORITY_FEE: Lazy<(u64, u64, f64)> = Lazy::new(|| {
    let cu: u64 = CONFIG.fee_config.cu;
    let priority_fee_micro_lamport = CONFIG.fee_config.priority_fee_micro_lamport;

    let third_party_fee = CONFIG.fee_config.third_party_fee;

    (cu, priority_fee_micro_lamport, third_party_fee)
});

lazy_static! {
    pub static ref AUTO_TURNOFF: AtomicBool = AtomicBool::new(false);
}

pub fn show_bot_settings() {
    log!("Public key: {:?}", *SIGNER_PUBKEY);
    log!("Buy settings: {:?}", CONFIG.buy_setting);
    log!("Slippage: {:?}%", *SLIPPAGE);
}

pub fn pre_warm_zero_slot_endpoint(client: Arc<Client>) {
    tokio::spawn(async move {
        println!("🔥 Pre-warming 0-slot endpoint...");
        
        // Try multiple times to establish connection
        for attempt in 1..=3 {
            let url = "http://de2.0slot.trade?api-key=335e371309b6492584368e9dc553622d".to_string();
            
            match client.get(&url).send().await {
                Ok(response) => {
                    println!("✅ 0-slot endpoint ready (attempt {}): HTTP {}", 
                        attempt, response.status());
                    
                    // If it's a 404 or similar, that's OK - connection is established
                    if response.status().is_success() {
                        println!("🎯 Successfully connected to 0-slot service");
                    }
                    break;
                }
                Err(e) if attempt < 3 => {
                    println!("⚠️ 0-slot warm-up attempt {} failed: {:?}", attempt, e);
                    tokio::time::sleep(Duration::from_millis(100 * attempt as u64)).await;
                }
                Err(e) => {
                    eprintln!("❌ Failed to pre-warm 0-slot endpoint: {:?}", e);
                }
            }
        }
    });
}