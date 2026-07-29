# mc-rpc

Fully generated Rust bindings for **[Minecraft Server Management Protocol](https://minecraft.wiki/w/Minecraft_Server_Management_Protocol)** and it's JSON RPC Schema.  

```rust ignore
use mc_rpc::{Client, ClientConfig, Difficulty, Result, StreamExt};

#[tokio::main]
async fn main() -> Result<()> {
    let client = Client::new(
            "wss://example.com",
            ClientConfig::with_bearer("<secret>")
        ).await?;

    // Fetch all players online
    let players = client.players().await?;

    // Get notified when the server is saved
    while let Some(_) = client.notification_server_saved().await?.next().await {
        println!("Server just got saved");
        break;
    }

    // Change the difficulty
    client.serversettings_difficulty_set(Difficulty::Peaceful).await?;

    // Stop the server
    client.server_stop().await?;

    Ok(())
}
```
*the underlying connection is built with my other json rpc websocket client ([Pale](https://github.com/VilleOlof/pale), so see that for docs for the underlying client)*

## Version

This crate is currently built on `Minecraft Server JSON-RPC Version: 3.1.0 (26.3-snapshot-6)`.  
The version of the crate is `<crate_version>+<schema_version>`, so for example: `0.2.0+3.1.0`.  
Is where the crate is on version `0.2.0` and generated with a schema of `3.1.0`.

## Testing

In order to actually do a full test you'll need a Minecraft server to connect to which  
can respond accordingly to the version the schema was generated it / is compatible with.  

```properties
# server.properties
management-server-enabled=true
management-server-host=localhost
management-server-port=25566
management-server-secret=mcrpcmcrpcmcrpcmcrpcmcrpcmcrpcmcrpcmcrpc
```

The port would need to be `25566` and the secret `mcrpcmcrpcmcrpcmcrpcmcrpcmcrpcmcrpcmcrpc`.  

```bash
cargo test
```

*If you've already ran `schema_fetch` to get the newest `schema.json`, you'll already have the correct `server.jar` in `/schema_fetch/data/server.jar` that you can start and configure for testing.*