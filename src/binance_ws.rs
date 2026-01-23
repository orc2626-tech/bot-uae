use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::sync::mpsc;
use tokio_tungstenite::connect_async;

#[derive(Debug, Clone)]
pub enum WsEvent {
    Market(Value),
    /// Emitted once after the market websocket connection is established.
    MarketConnected,
    User(Value),
    /// Periodic heartbeat emitted by the user-stream task to indicate the connection task is still alive.
    UserHeartbeat,
}

pub async fn run_market_streams(
    market_ws_base: String,
    symbols: Vec<String>,
    tx: mpsc::Sender<WsEvent>,
) -> anyhow::Result<()> {
    // Combined streams
    // bookTicker + aggTrade + kline_1m + kline_15m + depth20@100ms
    let mut streams: Vec<String> = Vec::new();
    for s in symbols {
        let sym = s.to_lowercase();
        streams.push(format!("{}@bookTicker", sym));
        streams.push(format!("{}@aggTrade", sym));
        streams.push(format!("{}@kline_1m", sym));
        streams.push(format!("{}@kline_15m", sym));
        streams.push(format!("{}@depth20@100ms", sym));
    }

    let stream_path = format!("/stream?streams={}", streams.join("/"));
    let url = format!("{}{}", market_ws_base, stream_path);

    let (ws, _) = connect_async(url).await?;
    let (_, mut read) = ws.split();
    // Signal connection establishment to the engine (for /api/state liveness diagnostics).
    let _ = tx.send(WsEvent::MarketConnected).await;

    while let Some(msg) = read.next().await {
        let msg = msg?;
        if !msg.is_text() {
            continue;
        }
        let v: Value = serde_json::from_str(msg.to_text()?)?;
        let _ = tx.send(WsEvent::Market(v)).await;
    }

    Ok(())
}

pub async fn run_user_stream_wsapi(
    ws_api_base: String,
    api_key: String,
    wsapi_signature_hex: String,
    timestamp: i64,
    tx: mpsc::Sender<WsEvent>,
) -> anyhow::Result<()> {
    let (ws, _) = connect_async(ws_api_base).await?;
    let (mut write, mut read) = ws.split();

    // userDataStream.subscribe.signature
    let req = serde_json::json!({
        "id": format!("sub-{}", uuid::Uuid::new_v4()),
        "method": "userDataStream.subscribe.signature",
        "params": {
            "apiKey": api_key,
            "timestamp": timestamp,
            "signature": wsapi_signature_hex
        }
    });

    write
        .send(tokio_tungstenite::tungstenite::Message::Text(
            req.to_string(),
        ))
        .await?;

    let mut hb = tokio::time::interval(std::time::Duration::from_secs(30));
    loop {
        tokio::select! {
            _ = hb.tick() => {
                let _ = tx.send(WsEvent::UserHeartbeat).await;
            }
            maybe = read.next() => {
                let Some(msg) = maybe else { break; };
                let msg = msg?;
                if msg.is_text() {
                    let v: Value = serde_json::from_str(msg.to_text()?)?;
                    let _ = tx.send(WsEvent::User(v)).await;
                }
            }
        }
    }

    Ok(())
}

