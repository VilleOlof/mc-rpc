use reqwest::Client;
use serde_json::Value;
use std::{
    env::{args, current_dir},
    path::PathBuf,
};
use tokio::{fs::create_dir, process::Command};

const MANIFEST: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const DATA_DIR: &str = "data";
static APP_USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"),);

#[tokio::main]
async fn main() {
    let args: Vec<String> = args().collect();
    let version = match args.get(1) {
        Some(r) => match r.to_lowercase().as_str() {
            "release" | "r" => "release",
            "snapshot" | "s" => "snapshot",
            _ => panic!("unknown release version: 'release' | 'snapshot' or empty for 'release'"),
        },
        None => "release",
    };

    let client = Client::builder()
        .user_agent(APP_USER_AGENT)
        .build()
        .unwrap();

    let _ = create_dir(DATA_DIR).await;

    let server_url = get_server_url(&client, version).await;
    download_server_jar(&client, &server_url).await;
    run_data_generator().await;
    move_schema().await;
}

async fn move_schema() {
    let mut schema_src = current_dir().unwrap().to_path_buf();
    schema_src.push(DATA_DIR);
    schema_src.push("generated");
    schema_src.push("reports");
    schema_src.push("json-rpc-api-schema.json");

    let mut schema_dst = current_dir().unwrap().parent().unwrap().to_path_buf();
    schema_dst.push("schema.json");

    println!("> copying schema from {schema_src:?} to {schema_dst:?}");
    let contents = std::fs::read(schema_src).unwrap();
    std::fs::write(schema_dst, contents).unwrap();
}

async fn run_data_generator() {
    println!("> generating data");
    let cmd = Command::new("java")
        .arg("-DbundlerMainClass=net.minecraft.data.Main")
        .args(["-jar", "server.jar"])
        .arg("--reports")
        .current_dir(DATA_DIR)
        .output()
        .await
        .unwrap();

    if cmd.status.success() {
        println!("{}", String::from_utf8_lossy(&cmd.stdout));
    } else {
        eprintln!("{}", String::from_utf8_lossy(&cmd.stderr));
    }
}

async fn download_server_jar(client: &Client, url: &str) {
    println!("> downloading server.jar");
    let data = client.get(url).send().await.unwrap().bytes().await.unwrap();
    let mut file = PathBuf::new();
    file.push(DATA_DIR);
    file.push("server.jar");

    std::fs::write(file, data).unwrap();
}

async fn get_server_url(client: &Client, version: &str) -> String {
    let manifest: Value = client
        .get(MANIFEST)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();

    let release = manifest["latest"][version].as_str().unwrap();
    println!("> downloading package: {release}");
    let versions = manifest["versions"].as_array().unwrap();
    let version_data = versions
        .iter()
        .find(|v| v["id"].as_str().unwrap() == release)
        .unwrap();
    let package_url = version_data["url"].as_str().unwrap();

    let package: Value = client
        .get(package_url)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();

    let server_url = package["downloads"]["server"]["url"].as_str().unwrap();

    server_url.to_string()
}
