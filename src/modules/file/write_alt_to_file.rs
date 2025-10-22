use lazy_static::lazy_static;
use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::{sync::Mutex, collections::HashMap};

use crate::*;

lazy_static! {
    static ref ALT_WRITER: Mutex<BufWriter<File>> = {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(ALT_FILE_ROUTE)
            .expect("Failed to open log file");
        Mutex::new(BufWriter::new(file))
    };
}

pub fn write_alt_to_file(alt_hashmap: HashMap<String, Vec<String>>) {
    let mut writer = ALT_WRITER.lock().expect("Failed to lock log writer mutex.");
    let json_string = serde_json::to_string(&alt_hashmap)
        .expect("Failed to serialize hashmap");
    writeln!(writer, "{}", json_string).expect("Failed to write log to file.");
    writer.flush().expect("Failed to flush log writer");
}