use linea_rs::*;

const ENV_PREFIX: &'static str = "LINEARS";
const CONFIG_BASENAME: &'static str = "config";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config: Config = ConfigBuilder::new()
        .yaml(CONFIG_BASENAME)
        .env(ENV_PREFIX)
        .build()?;
    init_telemetry(&config)?;
    let app = build_app(&config);
    let listener = tokio::net::TcpListener::bind(config.addr()).await?;
    serve(listener, app).await
}
