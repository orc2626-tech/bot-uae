use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    http::{header, HeaderValue, Method, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tower_http::cors::{Any, CorsLayer};

use crate::state::AppState;

/// API + WebSocket فقط. (UI الرئيسي يخدمه `ui::router()`)

async fn publish_state_now(st: &StateWrap) {
    // Best-effort: publish a fresh snapshot immediately after a control-plane change.
    // This makes `/api/state` feel "sticky" even though it primarily serves a cached JSON copy.
    let snap = st.app.read().await.clone();
    if let Ok(txt) = serde_json::to_string(&snap) {
        *st.state_cache.write().await = txt.clone();
        let _ = st.tx.send(txt);
    }
}

#[derive(Debug, serde::Deserialize)]
struct RuntimePatch {
    max_open_positions: Option<u32>,
    dry_run: Option<bool>,
    live_trading_enabled: Option<bool>,
}

#[derive(Debug, serde::Deserialize)]
struct HoldingPatch {
    enabled: Option<bool>,
    min_usdt: Option<f64>,
    /// "block" | "warn"
    policy: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
struct AdoptPatch {
    symbol: String,
    /// If true, the bot will try to place OCO (TP/SL) for the adopted holding when live is allowed.
    /// If live isn't allowed, it will still adopt as "tracked" but without orders.
    place_oco: Option<bool>,
}

#[derive(Debug, serde::Deserialize)]
struct ClosePatch {
    symbol: String,
}

#[derive(Debug, serde::Deserialize)]
struct ForgetPatch {
    symbol: String,
}

#[derive(Debug, serde::Deserialize)]
struct PanicPatch {
    /// "cancel" | "flatten"
    mode: Option<String>,
    /// If true, also sell manual holdings for tracked symbols during flatten.
    include_manual: Option<bool>,
}

#[derive(Debug, serde::Deserialize)]
struct ForceClosePatch {
    symbol: String,
    /// Must be true to confirm the force close (double-confirm safety).
    confirm: Option<bool>,
}

pub fn router(
    app: Arc<RwLock<AppState>>,
    tx: broadcast::Sender<String>,
    state_cache: Arc<RwLock<String>>,
) -> Router {
    // مهم: نأخذ clone قبل إدخاله في closure حتى لا يتحرك (move)
    let tx_ws = tx.clone();

    Router::new()
        // A very small endpoint to quickly verify that HTTP is alive.
        .route("/api/ping", get(|| async { "ok" }))
        // NOTE: We return a String body with explicit content-type so even if JSON serialization fails
        // the browser will still show a useful error (instead of a blank page).
        .route("/api/state", get(api_state))
        .route(
            "/api/control/runtime",
            post({
                let st = StateWrap {
                    app: app.clone(),
                    tx: tx.clone(),
                    state_cache: state_cache.clone(),
                };
                move |Json(patch): Json<RuntimePatch>| {
                    let st = st.clone();
                    async move {
                        if let Some(v) = patch.max_open_positions {
                            st.app.write().await.runtime.max_open_positions = v.clamp(1, 2);
                        }
                        if let Some(v) = patch.dry_run {
                            st.app.write().await.runtime.dry_run = v;
                        }
                        if let Some(v) = patch.live_trading_enabled {
                            if v {
                                // Safe arming: require env gate AURORA_LIVE_OK=YES
                                let ok = std::env::var("AURORA_LIVE_OK").unwrap_or_default() == "YES";
                                if !ok {
                                    st.app.write().await.runtime.live_trading_enabled = false;
                                    publish_state_now(&st).await;
                                    return (
                                        axum::http::StatusCode::BAD_REQUEST,
                                        "Cannot ARM live trading: missing env AURORA_LIVE_OK=YES",
                                    )
                                        .into_response();
                                }
                            }
                            st.app.write().await.runtime.live_trading_enabled = v;
                        }
                        publish_state_now(&st).await;
                        (axum::http::StatusCode::OK, "ok").into_response()
                    }
                }
            }),
        )
        .route(
            "/api/control/holding",
            post({
                let st = StateWrap {
                    app: app.clone(),
                    tx: tx.clone(),
                    state_cache: state_cache.clone(),
                };
                move |Json(patch): Json<HoldingPatch>| {
                    let st = st.clone();
                    async move {
                        let mut s = st.app.write().await;
                        if let Some(v) = patch.enabled {
                            s.runtime.holding_awareness_enabled = v;
                        }
                        if let Some(v) = patch.min_usdt {
                            // sane clamp
                            s.runtime.holding_min_usdt_value = v.max(0.0).min(10_000.0);
                        }
                        if let Some(p) = patch.policy {
                            let p = p.to_lowercase();
                            if p == "block" || p == "warn" {
                                s.runtime.holding_policy = p;
                            }
                        }
                        drop(s);
                        publish_state_now(&st).await;
                        (axum::http::StatusCode::OK, "ok").into_response()
                    }
                }
            }),
        )
        .route(
            "/api/control/adopt",
            post({
                let st = StateWrap {
                    app: app.clone(),
                    tx: tx.clone(),
                    state_cache: state_cache.clone(),
                };
                move |Json(patch): Json<AdoptPatch>| {
                    let st = st.clone();
                    async move {
                        let sym = patch.symbol.trim().to_string();
                        if sym.is_empty() {
                            return (
                                axum::http::StatusCode::BAD_REQUEST,
                                "symbol is required",
                            )
                                .into_response();
                        }
                        let mut s = st.app.write().await;
                        s.adopt_queue.push(crate::state::AdoptRequest {
                            symbol: sym,
                            place_oco: patch.place_oco.unwrap_or(true),
                            ts_ms: chrono::Utc::now().timestamp_millis(),
                        });
                        drop(s);
                        publish_state_now(&st).await;
                        (axum::http::StatusCode::OK, "queued").into_response()
                    }
                }
            }),
        )
        .route(
            "/api/control/close",
            post({
                let st = StateWrap {
                    app: app.clone(),
                    tx: tx.clone(),
                    state_cache: state_cache.clone(),
                };
                move |Json(patch): Json<ClosePatch>| {
                    let st = st.clone();
                    async move {
                        let sym = patch.symbol.trim().to_string();
                        if sym.is_empty() {
                            return (
                                axum::http::StatusCode::BAD_REQUEST,
                                "symbol is required",
                            )
                                .into_response();
                        }
                        let mut s = st.app.write().await;
                        s.close_queue.push(crate::state::CloseRequest {
                            symbol: sym,
                            ts_ms: chrono::Utc::now().timestamp_millis(),
                        });
                        drop(s);
                        publish_state_now(&st).await;
                        (axum::http::StatusCode::OK, "queued").into_response()
                    }
                }
            }),
        )
        .route(
            "/api/control/reconcile",
            post({
                let st = StateWrap {
                    app: app.clone(),
                    tx: tx.clone(),
                    state_cache: state_cache.clone(),
                };
                move || {
                    let st = st.clone();
                    async move {
                        st.app.write().await.reconcile_requested = true;
                        publish_state_now(&st).await;
                        (axum::http::StatusCode::OK, "queued").into_response()
                    }
                }
            }),
        )
        .route(
            "/api/control/forget",
            post({
                let st = StateWrap {
                    app: app.clone(),
                    tx: tx.clone(),
                    state_cache: state_cache.clone(),
                };
                move |Json(patch): Json<ForgetPatch>| {
                    let st = st.clone();
                    async move {
                        let sym = patch.symbol.trim().to_string();
                        if sym.is_empty() {
                            return (
                                axum::http::StatusCode::BAD_REQUEST,
                                "symbol is required",
                            )
                                .into_response();
                        }
                        let mut s = st.app.write().await;
                        s.forget_queue.push(crate::state::ForgetRequest {
                            symbol: sym,
                            ts_ms: chrono::Utc::now().timestamp_millis(),
                        });
                        drop(s);
                        publish_state_now(&st).await;
                        (axum::http::StatusCode::OK, "queued").into_response()
                    }
                }
            }),
        )
        .route(
            "/api/control/panic",
            post({
                let st = StateWrap {
                    app: app.clone(),
                    tx: tx.clone(),
                    state_cache: state_cache.clone(),
                };
                move |Json(patch): Json<PanicPatch>| {
                    let st = st.clone();
                    async move {
                        // Separate env gate from live trading arming; this is an emergency control.
                        let ok = std::env::var("AURORA_PANIC_OK").unwrap_or_default() == "YES";
                        if !ok {
                            return (
                                axum::http::StatusCode::BAD_REQUEST,
                                "PANIC refused: missing env AURORA_PANIC_OK=YES",
                            )
                                .into_response();
                        }
                        let mode = patch
                            .mode
                            .unwrap_or_else(|| "flatten".into())
                            .to_lowercase();
                        let mode = if mode == "cancel" { "cancel" } else { "flatten" };
                        let include_manual = patch.include_manual.unwrap_or(false);
                        let mut s = st.app.write().await;
                        s.panic_queue.push(crate::state::PanicRequest {
                            mode: mode.into(),
                            include_manual,
                            ts_ms: chrono::Utc::now().timestamp_millis(),
                        });
                        // Also stop trading immediately to prevent new orders during cleanup.
                        s.runtime.paused = true;
                        drop(s);
                        publish_state_now(&st).await;
                        (axum::http::StatusCode::OK, "queued").into_response()
                    }
                }
            }),
        )
        .route(
            "/api/control/pause",
            post({
                let st = StateWrap {
                    app: app.clone(),
                    tx: tx.clone(),
                    state_cache: state_cache.clone(),
                };
                move || {
                    let st = st.clone();
                    async move {
                        st.app.write().await.runtime.paused = true;
                        publish_state_now(&st).await;
                        (axum::http::StatusCode::OK, "paused").into_response()
                    }
                }
            }),
        )
        .route(
            "/api/control/resume",
            post({
                let st = StateWrap {
                    app: app.clone(),
                    tx: tx.clone(),
                    state_cache: state_cache.clone(),
                };
                move || {
                    let st = st.clone();
                    async move {
                        st.app.write().await.runtime.paused = false;
                        publish_state_now(&st).await;
                        (axum::http::StatusCode::OK, "resumed").into_response()
                    }
                }
            }),
        )
        .route(
            "/api/control/kill",
            post({
                let st = StateWrap {
                    app: app.clone(),
                    tx: tx.clone(),
                    state_cache: state_cache.clone(),
                };
                move || {
                    let st = st.clone();
                    async move {
                        st.app.write().await.runtime.kill_switch = true;
                        publish_state_now(&st).await;
                        (axum::http::StatusCode::OK, "kill_switch_on").into_response()
                    }
                }
            }),
        )
        // Operator control: force close a position (requires double-confirm via confirm=true)
        .route(
            "/api/control/force_close_market",
            post({
                let st = StateWrap {
                    app: app.clone(),
                    tx: tx.clone(),
                    state_cache: state_cache.clone(),
                };
                move |Json(patch): Json<ForceClosePatch>| {
                    let st = st.clone();
                    async move {
                        // Require explicit confirmation
                        if !patch.confirm.unwrap_or(false) {
                            return (
                                axum::http::StatusCode::BAD_REQUEST,
                                "force_close requires confirm=true",
                            )
                                .into_response();
                        }
                        // Queue the force close request
                        let mut s = st.app.write().await;
                        s.runtime.force_close_symbol = Some(patch.symbol.clone());
                        drop(s);
                        publish_state_now(&st).await;
                        (axum::http::StatusCode::OK, format!("force_close_queued:{}", patch.symbol)).into_response()
                    }
                }
            }),
        )
        .route(
            "/ws/state",
            get({
                move |ws: WebSocketUpgrade| {
                    let tx = tx_ws.clone();
                    async move {
                        ws.on_upgrade(move |socket| handle_ws(socket, tx.subscribe()))
                            .into_response()
                    }
                }
            }),
        )
        .with_state(StateWrap {
            app,
            tx,
            state_cache,
        })
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
                .allow_headers(Any),
        )
}

#[derive(Clone)]
pub struct StateWrap {
    pub app: Arc<RwLock<AppState>>,
    pub tx: broadcast::Sender<String>,
    /// Latest serialized state JSON (kept fresh from the broadcast stream).
    /// This prevents `/api/state` timeouts under heavy write load from market ticks.
    pub state_cache: Arc<RwLock<String>>,
}

async fn handle_ws(mut socket: WebSocket, mut rx: broadcast::Receiver<String>) {
    while let Ok(msg) = rx.recv().await {
        if socket.send(Message::Text(msg)).await.is_err() {
            break;
        }
    }
}

async fn api_state(State(st): State<StateWrap>) -> Response {
    // Prefer cached JSON to avoid lock starvation under high-frequency writers (market ticks).
    // Cache is kept fresh by a background task that consumes the broadcast stream.
    let txt = match tokio::time::timeout(std::time::Duration::from_millis(250), async {
        st.state_cache.read().await.clone()
    })
    .await
    {
        Ok(txt) if !txt.is_empty() => txt,
        _ => {
            // Fallback (best-effort) to direct snapshot.
            match tokio::time::timeout(std::time::Duration::from_secs(2), async {
                st.app.read().await.clone()
            })
            .await
            {
                Ok(snap) => serde_json::to_string(&snap).unwrap_or_else(|_| "{}".into()),
                Err(_) => "{}".into(),
            }
        }
    };

    let mut res = (StatusCode::OK, txt).into_response();
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json; charset=utf-8"),
    );
    res
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::AppState;
    use std::sync::Arc;
    use tokio::sync::{broadcast, RwLock};

    /// Test that the router can be constructed without panicking.
    /// This catches duplicate route registration errors at compile/test time.
    #[tokio::test]
    async fn test_router_construction_no_panic() {
        let app = Arc::new(RwLock::new(AppState::default()));
        let (tx, _rx) = broadcast::channel::<String>(16);
        let state_cache = Arc::new(RwLock::new(String::new()));
        
        // This will panic if there are duplicate routes
        let _router = router(app, tx, state_cache);
        
        // If we get here, no panic occurred
        assert!(true, "Router constructed successfully without duplicate route panic");
    }
}
