use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::sync::{
    atomic::{AtomicI64, Ordering},
    Arc,
};
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::warn;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone)]
pub struct KlineRow {
    pub open_time_ms: u64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub is_closed: bool, // historical assumed true
}

#[derive(Clone)]
pub struct BinanceRest {
    pub base: String,
    pub api_key: String,
    pub api_secret: String,
    pub http: reqwest::Client,
    /// Local offset applied to timestamps for signed requests (server_time - local_time).
    /// Updated via `sync_time()` when we detect timestamp drift (-1021).
    pub time_offset_ms: Arc<AtomicI64>,
    /// Last successful time sync timestamp (local ms since epoch).
    pub last_time_sync_ms: Arc<AtomicI64>,
    /// recvWindow used for signed requests unless explicitly provided in params.
    pub recv_window_ms: u64,
}

impl BinanceRest {
    pub fn new(base: String, api_key: String, api_secret: String, recv_window_ms: u64) -> Self {
        Self {
            base,
            api_key,
            api_secret,
            http: reqwest::Client::new(),
            time_offset_ms: Arc::new(AtomicI64::new(0)),
            last_time_sync_ms: Arc::new(AtomicI64::new(0)),
            recv_window_ms: recv_window_ms.max(1000).min(60_000),
        }
    }

    fn local_now_ms() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64
    }

    fn now_ms(&self) -> i64 {
        let off = self.time_offset_ms.load(Ordering::Relaxed);
        Self::local_now_ms().saturating_add(off)
    }

    fn sign(&self, query: &str) -> String {
        let mut mac = HmacSha256::new_from_slice(self.api_secret.as_bytes()).unwrap();
        mac.update(query.as_bytes());
        hex::encode(mac.finalize().into_bytes())
    }

    fn extract_binance_code_msg(v: &serde_json::Value) -> Option<(i64, String)> {
        let code = v.get("code").and_then(|x| x.as_i64())?;
        let msg = v
            .get("msg")
            .and_then(|x| x.as_str())
            .unwrap_or("BINANCE_ERROR")
            .to_string();
        Some((code, msg))
    }

    /// Public time sync: GET /api/v3/time, computes offset = serverTime - localNow.
    pub async fn sync_time(&self) -> anyhow::Result<()> {
        let url = format!("{}/api/v3/time", self.base);
        let res = self.http.get(url).send().await?;
        let status = res.status().as_u16();
        let txt = res.text().await?;
        let v: serde_json::Value = serde_json::from_str(&txt)?;
        if !(200..300).contains(&status) {
            anyhow::bail!("BINANCE_HTTP_ERROR http={} method=GET path=/api/v3/time body={}", status, txt);
        }
        let server_ms = v.get("serverTime").and_then(|x| x.as_i64()).unwrap_or(0);
        let local = Self::local_now_ms();
        let off = server_ms.saturating_sub(local);
        self.time_offset_ms.store(off, Ordering::Relaxed);
        self.last_time_sync_ms.store(local, Ordering::Relaxed);
        Ok(())
    }

    pub fn time_offset_ms(&self) -> i64 {
        self.time_offset_ms.load(Ordering::Relaxed)
    }

    pub fn last_time_sync_ms(&self) -> i64 {
        self.last_time_sync_ms.load(Ordering::Relaxed)
    }

    fn sanitize_params(params: &[(String, String)]) -> String {
        // Do NOT log secrets. Signature is never included here, but keep this defensive.
        let mut out: Vec<String> = Vec::new();
        for (k, v) in params {
            if k.eq_ignore_ascii_case("signature")
                || k.eq_ignore_ascii_case("apiKey")
                || k.eq_ignore_ascii_case("apikey")
                || k.eq_ignore_ascii_case("X-MBX-APIKEY")
            {
                continue;
            }
            // Timestamp is noisy; keep recvWindow, symbol, side, qty, price, client ids, etc.
            if k == "timestamp" {
                continue;
            }
            let vv = if v.len() > 96 {
                format!("{}…", &v[..96])
            } else {
                v.clone()
            };
            out.push(format!("{k}={vv}"));
        }
        out.join("&")
    }

    fn parse_or_error(
        http_status: u16,
        method: &str,
        path: &str,
        safe_params: &str,
        txt: &str,
    ) -> anyhow::Result<serde_json::Value> {
        let v: serde_json::Value = match serde_json::from_str(txt) {
            Ok(v) => v,
            Err(e) => {
                let body = if txt.len() > 512 {
                    format!("{}…", &txt[..512])
                } else {
                    txt.to_string()
                };
                anyhow::bail!(
                    "BINANCE_HTTP_ERROR http={} method={} path={} params={} parse_err={} body={}",
                    http_status,
                    method,
                    path,
                    safe_params,
                    e,
                    body
                );
            }
        };

        if let Some(code) = v.get("code").and_then(|x| x.as_i64()) {
            // Binance REST errors are typically negative codes.
            if code < 0 {
                let msg = v
                    .get("msg")
                    .and_then(|x| x.as_str())
                    .unwrap_or("BINANCE_ERROR");
                anyhow::bail!(
                    "BINANCE_ERROR http={} method={} path={} params={} code={} msg={}",
                    http_status,
                    method,
                    path,
                    safe_params,
                    code,
                    msg
                );
            }
        }

        // Some errors are plain JSON but without `code`; treat non-2xx as error anyway.
        if !(200..300).contains(&http_status) {
            let body = if txt.len() > 512 {
                format!("{}…", &txt[..512])
            } else {
                txt.to_string()
            };
            anyhow::bail!(
                "BINANCE_HTTP_ERROR http={} method={} path={} params={} body={}",
                http_status,
                method,
                path,
                safe_params,
                body
            );
        }

        Ok(v)
    }

    pub async fn post_signed(
        &self,
        path: &str,
        params: Vec<(String, String)>,
    ) -> anyhow::Result<serde_json::Value> {
        // One-shot retry policy for timestamp drift and rate limits (production hardening).
        for attempt in 0..2 {
            let mut p = params.clone();
            p.push(("timestamp".into(), self.now_ms().to_string()));
            if !p.iter().any(|(k, _)| k == "recvWindow") {
                p.push(("recvWindow".into(), self.recv_window_ms.to_string()));
            }
            let safe_params = Self::sanitize_params(&p);
            let qs = serde_urlencoded::to_string(&p)?;
            let sig = self.sign(&qs);
            let url = format!("{}{}?{}&signature={}", self.base, path, qs, sig);

            let res = self
                .http
                .post(url)
                .header("X-MBX-APIKEY", &self.api_key)
                .send()
                .await?;

            let status = res.status().as_u16();
            let txt = res.text().await?;
            if attempt == 0 {
                if status == 429 || status == 418 {
                    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
                    continue;
                }
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
                    if let Some((code, _msg)) = Self::extract_binance_code_msg(&v) {
                        if code == -1021 {
                            warn!("REST_RETRY reason=TIMESTAMP_DRIFT code=-1021 method=POST path={} params={}", path, safe_params);
                            let _ = self.sync_time().await;
                            continue;
                        }
                        if code == -1003 {
                            warn!("REST_RETRY reason=RATE_LIMIT code=-1003 method=POST path={} params={}", path, safe_params);
                            tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
                            continue;
                        }
                    }
                }
            }
            return Self::parse_or_error(status, "POST", path, &safe_params, &txt);
        }
        unreachable!("retry loop returns on attempt 0/1");
    }

    pub async fn delete_signed(
        &self,
        path: &str,
        params: Vec<(String, String)>,
    ) -> anyhow::Result<serde_json::Value> {
        for attempt in 0..2 {
            let mut p = params.clone();
            p.push(("timestamp".into(), self.now_ms().to_string()));
            if !p.iter().any(|(k, _)| k == "recvWindow") {
                p.push(("recvWindow".into(), self.recv_window_ms.to_string()));
            }
            let safe_params = Self::sanitize_params(&p);
            let qs = serde_urlencoded::to_string(&p)?;
            let sig = self.sign(&qs);
            let url = format!("{}{}?{}&signature={}", self.base, path, qs, sig);

            let res = self
                .http
                .delete(url)
                .header("X-MBX-APIKEY", &self.api_key)
                .send()
                .await?;

            let status = res.status().as_u16();
            let txt = res.text().await?;
            if attempt == 0 {
                if status == 429 || status == 418 {
                    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
                    continue;
                }
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
                    if let Some((code, _msg)) = Self::extract_binance_code_msg(&v) {
                        if code == -1021 {
                            warn!("REST_RETRY reason=TIMESTAMP_DRIFT code=-1021 method=DELETE path={} params={}", path, safe_params);
                            let _ = self.sync_time().await;
                            continue;
                        }
                        if code == -1003 {
                            warn!("REST_RETRY reason=RATE_LIMIT code=-1003 method=DELETE path={} params={}", path, safe_params);
                            tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
                            continue;
                        }
                    }
                }
            }
            return Self::parse_or_error(status, "DELETE", path, &safe_params, &txt);
        }
        unreachable!("retry loop returns on attempt 0/1");
    }

    pub async fn get_signed(
        &self,
        path: &str,
        params: Vec<(String, String)>,
    ) -> anyhow::Result<serde_json::Value> {
        for attempt in 0..2 {
            let mut p = params.clone();
            p.push(("timestamp".into(), self.now_ms().to_string()));
            if !p.iter().any(|(k, _)| k == "recvWindow") {
                p.push(("recvWindow".into(), self.recv_window_ms.to_string()));
            }
            let safe_params = Self::sanitize_params(&p);
            let qs = serde_urlencoded::to_string(&p)?;
            let sig = self.sign(&qs);
            let url = format!("{}{}?{}&signature={}", self.base, path, qs, sig);

            let res = self
                .http
                .get(url)
                .header("X-MBX-APIKEY", &self.api_key)
                .send()
                .await?;

            let status = res.status().as_u16();
            let txt = res.text().await?;
            if attempt == 0 {
                if status == 429 || status == 418 {
                    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
                    continue;
                }
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
                    if let Some((code, _msg)) = Self::extract_binance_code_msg(&v) {
                        if code == -1021 {
                            warn!("REST_RETRY reason=TIMESTAMP_DRIFT code=-1021 method=GET path={} params={}", path, safe_params);
                            let _ = self.sync_time().await;
                            continue;
                        }
                        if code == -1003 {
                            warn!("REST_RETRY reason=RATE_LIMIT code=-1003 method=GET path={} params={}", path, safe_params);
                            tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
                            continue;
                        }
                    }
                }
            }
            return Self::parse_or_error(status, "GET", path, &safe_params, &txt);
        }
        unreachable!("retry loop returns on attempt 0/1");
    }

    pub async fn get_account(&self) -> anyhow::Result<serde_json::Value> {
        self.get_signed("/api/v3/account", vec![]).await
    }

    /// GET /api/v3/openOrders?symbol=...
    pub async fn get_open_orders(&self, symbol: &str) -> anyhow::Result<serde_json::Value> {
        self.get_signed(
            "/api/v3/openOrders",
            vec![("symbol".into(), symbol.into())],
        )
        .await
    }

    pub async fn get_exchange_info(&self, symbols: &[String]) -> anyhow::Result<serde_json::Value> {
        let sym_json = serde_json::to_string(symbols)?;
        let url = format!(
            "{}/api/v3/exchangeInfo?symbols={}",
            self.base,
            urlencoding::encode(&sym_json)
        );
        let res = self.http.get(url).send().await?;
        let status = res.status().as_u16();
        let txt = res.text().await?;
        // Avoid huge logging: we only show `symbols=<json>` at most 96 chars.
        let safe_params = format!(
            "symbols={}…",
            if sym_json.len() > 96 { &sym_json[..96] } else { &sym_json }
        );
        Self::parse_or_error(status, "GET", "/api/v3/exchangeInfo", &safe_params, &txt)
    }

    /// Public klines (no signature required): GET /api/v3/klines
    pub async fn get_klines(
        &self,
        symbol: &str,
        interval: &str,
        limit: u16,
    ) -> anyhow::Result<Vec<KlineRow>> {
        let safe_params = format!("symbol={symbol}&interval={interval}&limit={limit}");
        let url = format!(
            "{}/api/v3/klines?symbol={}&interval={}&limit={}",
            self.base,
            urlencoding::encode(symbol),
            urlencoding::encode(interval),
            limit
        );
        let res = self.http.get(url).send().await?;
        let status = res.status().as_u16();
        let txt = res.text().await?;
        let v = Self::parse_or_error(status, "GET", "/api/v3/klines", &safe_params, &txt)?;
        let arr = v.as_array().cloned().unwrap_or_default();
        let mut out = Vec::with_capacity(arr.len());
        for row in arr {
            let r = row.as_array().cloned().unwrap_or_default();
            if r.len() < 5 {
                continue;
            }
            let open_time_ms = r[0].as_u64().unwrap_or(0);
            let high: f64 = r[2].as_str().unwrap_or("0").parse().unwrap_or(0.0);
            let low: f64 = r[3].as_str().unwrap_or("0").parse().unwrap_or(0.0);
            let close: f64 = r[4].as_str().unwrap_or("0").parse().unwrap_or(0.0);
            out.push(KlineRow {
                open_time_ms,
                high,
                low,
                close,
                is_closed: true,
            });
        }
        Ok(out)
    }

    pub async fn place_limit_maker(
        &self,
        symbol: &str,
        side: &str,
        qty: f64,
        price: f64,
        client_id: &str,
    ) -> anyhow::Result<serde_json::Value> {
        self.post_signed(
            "/api/v3/order",
            vec![
                ("symbol".into(), symbol.into()),
                ("side".into(), side.into()),
                ("type".into(), "LIMIT_MAKER".into()),
                ("quantity".into(), format!("{:.8}", qty)),
                ("price".into(), format!("{:.2}", price)),
                ("newClientOrderId".into(), client_id.into()),
            ],
        )
        .await
    }

    pub async fn get_order(&self, symbol: &str, order_id: i64) -> anyhow::Result<serde_json::Value> {
        self.get_signed(
            "/api/v3/order",
            vec![
                ("symbol".into(), symbol.into()),
                ("orderId".into(), order_id.to_string()),
            ],
        )
        .await
    }

    pub async fn get_order_by_client_id(&self, symbol: &str, client_id: &str) -> anyhow::Result<serde_json::Value> {
        self.get_signed(
            "/api/v3/order",
            vec![
                ("symbol".into(), symbol.into()),
                ("origClientOrderId".into(), client_id.into()),
            ],
        )
        .await
    }

    pub async fn place_market_buy(
        &self,
        symbol: &str,
        qty: f64,
        client_id: &str,
    ) -> anyhow::Result<serde_json::Value> {
        self.post_signed(
            "/api/v3/order",
            vec![
                ("symbol".into(), symbol.into()),
                ("side".into(), "BUY".into()),
                ("type".into(), "MARKET".into()),
                ("quantity".into(), format!("{:.8}", qty)),
                ("newClientOrderId".into(), client_id.into()),
            ],
        )
        .await
    }

    pub async fn place_market_sell(
        &self,
        symbol: &str,
        qty: f64,
        client_id: &str,
    ) -> anyhow::Result<serde_json::Value> {
        self.post_signed(
            "/api/v3/order",
            vec![
                ("symbol".into(), symbol.into()),
                ("side".into(), "SELL".into()),
                ("type".into(), "MARKET".into()),
                ("quantity".into(), format!("{:.8}", qty)),
                ("newClientOrderId".into(), client_id.into()),
            ],
        )
        .await
    }

    /// Place a LIMIT SELL order with IOC (Immediate-Or-Cancel) time-in-force.
    /// Used for forced unstuck exits when MARKET is not preferred.
    pub async fn place_limit_sell_ioc(
        &self,
        symbol: &str,
        qty: f64,
        price: f64,
        client_id: &str,
    ) -> anyhow::Result<serde_json::Value> {
        self.post_signed(
            "/api/v3/order",
            vec![
                ("symbol".into(), symbol.into()),
                ("side".into(), "SELL".into()),
                ("type".into(), "LIMIT".into()),
                ("timeInForce".into(), "IOC".into()),
                ("quantity".into(), format!("{:.8}", qty)),
                ("price".into(), format!("{:.8}", price)),
                ("newClientOrderId".into(), client_id.into()),
            ],
        )
        .await
    }

    pub async fn cancel_order(&self, symbol: &str, client_id: &str) -> anyhow::Result<serde_json::Value> {
        self.delete_signed(
            "/api/v3/order",
            vec![
                ("symbol".into(), symbol.into()),
                ("origClientOrderId".into(), client_id.into()),
            ],
        )
        .await
    }

    pub async fn cancel_order_by_id(&self, symbol: &str, order_id: i64) -> anyhow::Result<serde_json::Value> {
        self.delete_signed(
            "/api/v3/order",
            vec![
                ("symbol".into(), symbol.into()),
                ("orderId".into(), order_id.to_string()),
            ],
        )
        .await
    }

    /// Cancel an order list (OCO/OTO/OTOCO) by listClientOrderId.
    /// Binance: DELETE /api/v3/orderList (symbol + listClientOrderId)
    pub async fn cancel_order_list(
        &self,
        symbol: &str,
        list_client_order_id: &str,
    ) -> anyhow::Result<serde_json::Value> {
        self.delete_signed(
            "/api/v3/orderList",
            vec![
                ("symbol".into(), symbol.into()),
                ("listClientOrderId".into(), list_client_order_id.into()),
            ],
        )
        .await
    }


    /// OCO عبر endpoint الحديث orderList/oco
    pub async fn place_oco_sell(
        &self,
        symbol: &str,
        qty: f64,
        tp_price: f64,
        stop_price: f64,
        stop_limit: f64,
        list_id: &str,
    ) -> anyhow::Result<serde_json::Value> {
        self.post_signed(
            "/api/v3/orderList/oco",
            vec![
                ("symbol".into(), symbol.into()),
                ("side".into(), "SELL".into()),
                ("quantity".into(), format!("{:.8}", qty)),
                ("listClientOrderId".into(), list_id.into()),
                ("aboveType".into(), "LIMIT_MAKER".into()),
                ("abovePrice".into(), format!("{:.2}", tp_price)),
                ("belowType".into(), "STOP_LOSS_LIMIT".into()),
                ("belowStopPrice".into(), format!("{:.2}", stop_price)),
                ("belowPrice".into(), format!("{:.2}", stop_limit)),
                ("belowTimeInForce".into(), "GTC".into()),
                ("newOrderRespType".into(), "RESULT".into()),
            ],
        )
        .await
    }

    /// OTOCO (One-Triggers-One-Cancels-the-Other):
    /// Working entry BUY (LIMIT_MAKER/LIMIT) + pending OCO SELL (TP + SL)
    /// Endpoint: /api/v3/orderList/otoco
    pub async fn place_otoco(
        &self,
        symbol: &str,
        list_client_order_id: &str,
        working_client_order_id: &str,
        tp_client_order_id: &str,
        sl_client_order_id: &str,
        allow_taker_entry: bool,
        working_price: f64,
        working_qty: f64,
        tp_price: f64,
        sl_stop_price: f64,
        sl_limit_price: f64,
    ) -> anyhow::Result<serde_json::Value> {
        let mut params = vec![
                ("symbol".into(), symbol.into()),
                ("listClientOrderId".into(), list_client_order_id.into()),
                ("workingClientOrderId".into(), working_client_order_id.into()),
                ("pendingAboveClientOrderId".into(), tp_client_order_id.into()),
                ("pendingBelowClientOrderId".into(), sl_client_order_id.into()),
                ("newOrderRespType".into(), "RESULT".into()),

                // Working (entry)
                ("workingType".into(), if allow_taker_entry { "LIMIT" } else { "LIMIT_MAKER" }.into()),
                ("workingSide".into(), "BUY".into()),
                ("workingPrice".into(), format!("{:.8}", working_price)),
                ("workingQuantity".into(), format!("{:.8}", working_qty)),
        ];

        // Binance requires workingTimeInForce when workingType=LIMIT
        if allow_taker_entry {
            params.push(("workingTimeInForce".into(), "GTC".into()));
        }

        // Pending OCO (exit)
        params.extend_from_slice(&[

                ("pendingSide".into(), "SELL".into()),
                ("pendingQuantity".into(), format!("{:.8}", working_qty)),

                ("pendingAboveType".into(), "LIMIT_MAKER".into()),
                ("pendingAbovePrice".into(), format!("{:.8}", tp_price)),

                ("pendingBelowType".into(), "STOP_LOSS_LIMIT".into()),
                ("pendingBelowStopPrice".into(), format!("{:.8}", sl_stop_price)),
                ("pendingBelowPrice".into(), format!("{:.8}", sl_limit_price)),
                ("pendingBelowTimeInForce".into(), "GTC".into()),
        ]);

        self.post_signed("/api/v3/orderList/otoco", params).await
    }

    /// GET /api/v3/myTrades - Get recent trades for a symbol (signed).
    /// Used for ghost position detection to confirm if a position was closed.
    pub async fn get_my_trades(&self, symbol: &str, limit: u16) -> anyhow::Result<serde_json::Value> {
        self.get_signed(
            "/api/v3/myTrades",
            vec![
                ("symbol".into(), symbol.into()),
                ("limit".into(), limit.to_string()),
            ],
        )
        .await
    }

    /// GET /api/v3/openOrderList - Get all open OCO order lists (signed).
    /// Used for exchange snapshot debugging.
    pub async fn get_open_order_lists(&self) -> anyhow::Result<serde_json::Value> {
        self.get_signed("/api/v3/openOrderList", vec![]).await
    }

    pub fn wsapi_signature(&self, payload_qs: &str) -> String {
        self.sign(payload_qs)
    }

    pub fn wsapi_timestamp(&self) -> i64 {
        self.now_ms()
    }
}
