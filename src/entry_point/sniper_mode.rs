use jito_protos::shredstream::{
    SubscribeEntriesRequest, shredstream_proxy_client::ShredstreamProxyClient,
};
use shred_test::*;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let mut client = ShredstreamProxyClient::connect("http://127.0.0.1:8001")
        .await
        .unwrap();

    //Load lookuptable accounts
    load_alt_file(ALT_FILE_ROUTE.to_string());

    let mut stream = client
        .subscribe_entries(SubscribeEntriesRequest {})
        .await
        .unwrap()
        .into_inner();

    while let Some(slot_entry) = stream.message().await.unwrap() {
        let entries =
            match bincode::deserialize::<Vec<solana_entry::entry::Entry>>(&slot_entry.entries) {
                Ok(e) => e,
                Err(e) => {
                    println!("Deserialization failed with err: {e}");
                    continue;
                }
            };

        entries.iter().for_each(|entry| {
            for transaction in &entry.transactions {
                let parsed_data = parse_transaction_data(transaction.clone());
                tokio::spawn(async move {
                    handle_sniper_event(parsed_data);
                });
            }
        });
    }
    Ok(())
}
