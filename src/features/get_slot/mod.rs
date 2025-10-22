use once_cell::sync::Lazy;
use solana_sdk::hash::Hash;
use std::sync::Mutex;

static RECENT_HASH: Lazy<Mutex<Hash>> = Lazy::new(|| Mutex::new(Hash::default()));

pub fn set_slot(value: Hash) {
    let mut slot = RECENT_HASH.lock().unwrap();
    *slot = value;
}

pub fn get_slot() -> Hash {
    let slot = RECENT_HASH.lock().unwrap();
    *slot
}
