use std::env::args;

use mc_rpc::{Client, ClientConfig, Message, Result, StreamExt, SystemMessage};

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = args().collect();
    let uri = args
        .get(1)
        .expect("missing uri, example: 'ws://127.0.0.1:25566'");
    let secret = args.get(2).map(|v| v.to_string());

    let client = Client::new(
        uri,
        ClientConfig {
            bearer_token: secret,
            ..Default::default()
        },
    )
    .await?;

    let players = client.players().await?;
    println!("already on: {players:?}");

    client
        .server_system_message(&SystemMessage {
            message: Message {
                translatable: format!("{players:?}"),
                ..Default::default()
            },
            receiving_players: players,
            ..Default::default()
        })
        .await?;

    while let Some(players) = client.notification_players_left().await?.next().await {
        println!("left: {players:?}");
        break;
    }

    Ok(())
}
