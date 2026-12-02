use std::error::Error;

use linea_rs::run;

#[tokio::main]
async fn main() {
    if let Err(err) = _main().await {
        println!("Critical error: {err}")
    }
}

async fn _main() -> Result<(), Box<dyn Error>> {
    match dotenvy::dotenv() {
        Ok(_) => println!("Loaded `.env`"),
        Err(msg) => println!("Couln't load `.env`: {msg}"),
    };
    let config = linea_rs::config::Config::from_env()?;
    run(config).await?;
    Ok(())
}
