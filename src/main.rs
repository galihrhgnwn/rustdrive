use std::net::SocketAddr;

use rustdrive::state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rustdrive=info,tower_http=info".into()),
        )
        .init();

    let data_dir = std::env::var("RUSTDRIVE_DATA_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("data"));
    let port: u16 = std::env::var("RUSTDRIVE_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8080);

    let state = AppState::new(data_dir).await?;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    rustdrive::serve(state, addr).await
}
