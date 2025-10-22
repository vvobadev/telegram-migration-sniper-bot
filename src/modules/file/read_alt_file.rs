use crate::*;
use std::collections::HashMap;
use std::io::Read;
use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub fn load_alt_file(file_path: String) {
    let file = File::open(&file_path).expect("alt file open failed");
    let mut reader = BufReader::new(&file);
    let mut alt_accounts = LOOKUP_TABLE_ACCOUNTS.lock().unwrap();

    println!("Loading address lookup table accounts..");

    for line in reader.by_ref().lines() {
        let line_string = line.expect("Failed to read line");
        let alt_account: HashMap<String, Vec<String>> = serde_json::from_str(&line_string).unwrap();
        alt_accounts.extend(alt_account);
    }

    println!("Loaded {} alts", alt_accounts.len());
}
