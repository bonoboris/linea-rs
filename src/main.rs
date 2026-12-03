use std::error::Error;

use linea_rs::run;

#[tokio::main]
async fn main() {
    if let Err(err) = _main().await {
        println!("Critical error: {err}")
    }
}

async fn _main() -> Result<(), Box<dyn Error>> {
    let config = linea_rs::config::Builder::new()
        .yaml("config")
        .env("LINEARS")
        .build()?;
    run(config).await?;
    Ok(())
}
