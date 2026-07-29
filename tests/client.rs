use std::time::Duration;

use mc_rpc::Client;
use pale::{ClientConfig, Result, StreamExt};

const URL: &str = "ws://localhost:25566";
const SECRET: &str = "mcrpcmcrpcmcrpcmcrpcmcrpcmcrpcmcrpcmcrpc";

macro_rules! new {
    () => {
        Client::new(URL, ClientConfig::with_bearer(SECRET)).await
    };
}

#[tokio::test]
async fn connect() -> Result<()> {
    let client = new!()?;
    client.close().await?;
    client
        .wait_for_connection(false, Duration::from_secs(2))
        .await?;
    Ok(())
}

#[tokio::test]
async fn call() -> Result<()> {
    let client = new!()?;
    let _ = client.players().await?;
    Ok(())
}

#[tokio::test]
async fn call_with_args() -> Result<()> {
    let client = new!()?;
    let _ = client
        .serversettings_motd_set(&"hello from mc-rpc testing".to_string())
        .await?;
    Ok(())
}

#[tokio::test]
async fn notification() -> Result<()> {
    let client = new!()?;

    let heartbeat = client.serversettings_status_heartbeat_interval().await?;
    if heartbeat != 1 {
        client
            .serversettings_status_heartbeat_interval_set(&1)
            .await?;
    }

    let state = &client
        .notification_server_status()
        .await?
        .next()
        .await
        .unwrap()
        .unwrap()?[0];
    assert_eq!(state.started, true);

    Ok(())
}
