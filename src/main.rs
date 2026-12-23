#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    pocket_ledger_api::api::server::run().await
}
