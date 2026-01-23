use axum::{
    http::{header, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};

/// Local-only UI shell (served at `/`).
/// It's a modern dashboard that uses `tailwindcss` + `echarts` via CDN and consumes:
/// - `GET /api/state`
/// - `GET /api/events`
/// - `WS /ws/state`
pub fn router() -> Router {
    Router::new()
        .route("/", get(|| async { Html(index_html()) }))
        .route(
            "/assets/app.js",
            get(|| async { js_response(APP_JS.to_string()) }),
        )
        .route(
            "/assets/app.css",
            get(|| async { css_response(APP_CSS.to_string()) }),
        )
}

fn js_response(body: String) -> Response {
    let mut res = (StatusCode::OK, body).into_response();
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/javascript; charset=utf-8"),
    );
    res
}

fn css_response(body: String) -> Response {
    let mut res = (StatusCode::OK, body).into_response();
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/css; charset=utf-8"),
    );
    res
}

fn index_html() -> String {
    APP_HTML.to_string()
}

const APP_CSS: &str = r#":root{
  --bg: #0b1020;
  --panel: rgba(255,255,255,0.06);
  --panel2: rgba(255,255,255,0.08);
  --border: rgba(255,255,255,0.10);
  --text: rgba(255,255,255,0.92);
  --muted: rgba(255,255,255,0.62);
  --danger: #ff3b3b;
  --ok: #2dd4bf;
  --shadow: 0 12px 30px rgba(0,0,0,0.35);
}

*{ box-sizing:border-box; }
html,body{ height:100%; }
body{
  margin:0;
  font-family: ui-sans-serif, system-ui, -apple-system, Segoe UI, Roboto, Helvetica, Arial, "Apple Color Emoji","Segoe UI Emoji";
  background:
    radial-gradient(1200px 600px at 10% 10%, rgba(45,212,191,0.14), transparent 60%),
    radial-gradient(900px 500px at 90% 20%, rgba(99,102,241,0.14), transparent 55%),
    var(--bg);
  color: var(--text);
}

.app{ min-height:100%; }

.topbar{
  position: sticky;
  top:0;
  z-index:10;
  display:flex;
  align-items:center;
  justify-content:space-between;
  gap:16px;
  padding:14px 18px;
  border-bottom:1px solid var(--border);
  background: rgba(11,16,32,0.75);
  backdrop-filter: blur(12px);
}

.brand{ display:flex; align-items:center; gap:12px; }
.logo{
  width:14px; height:14px;
  border-radius: 6px;
  background: linear-gradient(135deg, rgba(45,212,191,1), rgba(99,102,241,1));
  box-shadow: 0 0 0 6px rgba(45,212,191,0.10);
}
.title{ font-weight:700; letter-spacing:0.2px; }
.subtitle{ font-size:12px; color: var(--muted); margin-top:2px; }

.controls{ display:flex; align-items:center; gap:10px; flex-wrap:wrap; justify-content:flex-end; }

.btn{
  padding:10px 12px;
  border-radius: 12px;
  border:1px solid var(--border);
  background: rgba(255,255,255,0.06);
  color: var(--text);
  cursor:pointer;
  box-shadow: 0 6px 18px rgba(0,0,0,0.18);
  transition: transform .04s ease, background .12s ease;
}
.btn:hover{ background: rgba(255,255,255,0.09); }
.btn:active{ transform: translateY(1px); }
.btnDanger{ border-color: rgba(255,59,59,0.35); background: rgba(255,59,59,0.12); }

.controlGroup{ display:flex; flex-direction:column; gap:6px; }
.label{ font-size:12px; color: var(--muted); }
.select{
  padding:9px 10px;
  border-radius: 12px;
  border:1px solid var(--border);
  background: rgba(255,255,255,0.06);
  color: var(--text);
  outline:none;
}
.pill{
  padding:9px 10px;
  border-radius: 12px;
  border:1px solid var(--border);
  background: rgba(255,255,255,0.06);
  color: var(--text);
  font-size:12px;
}

.grid{
  max-width: 1180px;
  margin: 0 auto;
  padding: 16px;
  display:grid;
  grid-template-columns: 1fr 1fr;
  gap: 14px;
}
@media (max-width: 980px){
  .grid{ grid-template-columns: 1fr; }
  .cardSpan2{ grid-column: auto !important; }
}
.card{
  padding: 14px 14px 12px 14px;
  border-radius: 18px;
  border:1px solid var(--border);
  background: var(--panel);
  box-shadow: var(--shadow);
}
.cardSpan2{ grid-column: span 2; }
.cardTitle{
  font-weight:700;
  margin-bottom: 10px;
}
.hint{
  font-size:12px;
  color: var(--muted);
  margin-top:-6px;
  margin-bottom:10px;
}
.kv{
  display:grid;
  grid-template-columns: 140px 1fr;
  gap:8px 10px;
}
.k{ color: var(--muted); font-size:13px; }
.v{ font-size:13px; }
.mono{ font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", "Courier New", monospace; }

.tableWrap{ overflow:auto; border-radius:14px; border:1px solid var(--border); }
.table{ width:100%; border-collapse: collapse; }
.table thead th{
  text-align:left;
  font-size:12px;
  color: var(--muted);
  padding:10px 10px;
  border-bottom: 1px solid var(--border);
  background: rgba(255,255,255,0.04);
}
.table tbody td{
  padding:10px 10px;
  border-bottom: 1px solid rgba(255,255,255,0.06);
  font-size: 13px;
}
.table tbody tr:hover td{ background: rgba(255,255,255,0.04); }

.row{ display:flex; gap:12px; flex-wrap:wrap; align-items:flex-end; margin-bottom:10px; }
.chart{ width:100%; height:320px; border-radius:14px; border:1px solid var(--border); overflow:hidden; }

.events{
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", "Courier New", monospace;
  font-size: 12px;
  color: rgba(255,255,255,0.86);
  padding: 10px;
  border-radius: 14px;
  border:1px solid var(--border);
  background: rgba(0,0,0,0.22);
  max-height: 260px;
  overflow:auto;
  white-space: pre-wrap;
}
"#;

const APP_HTML: &str = r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width,initial-scale=1" />
  <title>AURORA Spot Nexus</title>
  <link rel="stylesheet" href="/assets/app.css" />
</head>
<body>
  <div class="app">
    <header class="topbar">
      <div class="brand">
        <div class="logo"></div>
        <div>
          <div class="title">AURORA Spot Nexus</div>
          <div class="subtitle">Binance Spot • Local Dashboard</div>
        </div>
      </div>

      <div class="controls">
        <button id="btnPause" class="btn">Pause</button>
        <button id="btnResume" class="btn">Resume</button>
        <button id="btnKill" class="btn btnDanger">KILL</button>

        <div class="controlGroup">
          <label class="label">Max Open Positions</label>
          <select id="maxPosSel" class="select">
            <option value="1">1 (default)</option>
            <option value="2">2</option>
          </select>
        </div>

        <div class="controlGroup">
          <label class="label">Dry Run</label>
          <select id="dryRunSel" class="select">
            <option value="true">ON</option>
            <option value="false">OFF</option>
          </select>
        </div>

        <div class="controlGroup">
          <label class="label">Live Trading</label>
          <select id="liveArmSel" class="select">
            <option value="false">DISARMED</option>
            <option value="true">ARMED</option>
          </select>
        </div>

        <button id="btnApplyTrading" class="btn btnDanger">Apply</button>
        <button class="btn" data-reconcile-now="1" title="Force immediate REST reconciliation (balances + openOrders). Useful to clear stuck exposure.">Reconcile Now</button>
        <button class="btn btnDanger" data-panic="1" title="Emergency: cancel open orders and flatten positions. Requires env AURORA_PANIC_OK=YES and typing a phrase.">PANIC</button>
      </div>
    </header>

    <!-- Visible banner for fatal UI errors (assets not loading / API unreachable) -->
    <div id="stateErr" class="card" style="max-width:1180px;margin:12px auto 0 auto;border-color:rgba(255,59,59,0.35);background:rgba(255,59,59,0.10);display:none">
      <div class="mono" id="stateErrMsg">—</div>
    </div>

    <main class="grid">
      <section class="card">
        <div class="cardTitle">Status</div>
        <div class="kv">
          <div class="k">Paused</div><div class="v" id="stPaused">—</div>
          <div class="k">Kill Switch</div><div class="v" id="stKill">—</div>
          <div class="k">Market WS</div><div class="v mono" id="stMktWs">—</div>
          <div class="k">Dry Run</div><div class="v mono" id="stDryRun">—</div>
          <div class="k">Live</div><div class="v mono" id="stLive">—</div>
          <div class="k">Live Allowed</div><div class="v mono" id="stLiveAllowed">—</div>
          <div class="k">Live Reason</div><div class="v mono" id="stLiveReason">—</div>
          <div class="k">Exposure</div><div class="v mono" id="stExposure">—</div>
          <div class="k">Bot Positions</div><div class="v mono" id="stBotPos">—</div>
          <div class="k">Manual Holdings</div><div class="v mono" id="stManualHold">—</div>
          <div class="k">Max Positions</div><div class="v mono" id="stMaxPos">—</div>
          <div class="k">Trades Today</div><div class="v" id="stTradesToday">—</div>
          <div class="k">Signals Today</div><div class="v" id="stSignalsToday">—</div>
          <div class="k">Last Decision</div><div class="v mono" id="stLastDecision">—</div>
          <div class="k">Reason</div><div class="v mono" id="stLastReason">—</div>
        </div>
      </section>

      <section class="card">
        <div class="cardTitle">Account</div>
        <div class="kv">
          <div class="k">USDT Free</div><div class="v mono" id="accUsdt">—</div>
          <div class="k">BTC Free</div><div class="v mono" id="accBtc">—</div>
          <div class="k">ETH Free</div><div class="v mono" id="accEth">—</div>
        </div>
      </section>

      <section class="card">
        <div class="cardTitle">Manual Holdings</div>
        <div class="hint">Spot exposure detected from balances (not created by the bot). Policy controls only block/allow new BUY entries — it never auto-sells.</div>
        <div id="holdBanner" class="pill" style="border-color:rgba(255,59,59,0.35);background:rgba(255,59,59,0.10);display:none">—</div>
        <div class="row" id="holdStrictActions" style="margin-top:10px;display:none">
          <button id="holdAutoMin" class="btn btnDanger">Raise threshold</button>
          <div class="pill mono" id="holdAutoMinHint" style="border-color:rgba(255,255,255,0.14);background:rgba(255,255,255,0.04)">—</div>
        </div>
        <div class="tableWrap" style="margin-top:10px">
          <table class="table">
            <thead><tr><th>Asset</th><th>Qty</th><th>Value (USDT)</th><th>Action</th></tr></thead>
            <tbody id="holdBody"></tbody>
          </table>
        </div>
        <div class="row" style="margin-top:10px">
          <div class="controlGroup">
            <label class="label">Holding Awareness</label>
            <select id="holdEnabled" class="select">
              <option value="true">Enabled</option>
              <option value="false">Disabled</option>
            </select>
          </div>
          <div class="controlGroup">
            <label class="label">Policy</label>
            <select id="holdPolicy" class="select">
              <option value="block">Block new buys</option>
              <option value="warn">Warn only</option>
            </select>
          </div>
          <div class="controlGroup">
            <label class="label">Min holding value (USDT)</label>
            <input id="holdMin" class="select" type="number" step="0.1" min="0" />
          </div>
          <div class="controlGroup">
            <label class="label">&nbsp;</label>
            <button id="holdApply" class="btn">Apply</button>
          </div>
        </div>
      </section>

      <section class="card cardSpan2">
        <div class="cardTitle">Open Positions</div>
        <div class="hint">Spot long-only. Each position is tracked by clientOrderIds (working/tp/sl) to clear automatically when TP/SL fills.</div>
        <div class="tableWrap">
          <table class="table">
            <thead>
              <tr>
                <th>Symbol</th>
                <th>Stage</th>
                <th>OCO</th>
                <th>Counted</th>
                <th>Qty</th>
                <th>Entry</th>
                <th>TP</th>
                <th>SL Stop</th>
                <th>OCO ListId</th>
                <th>ListClientOrderId</th>
                <th>Action</th>
              </tr>
            </thead>
            <tbody id="posBody"></tbody>
          </table>
        </div>
      </section>

      <section class="card cardSpan2">
        <div class="cardTitle">Market</div>
        <div class="row">
          <div class="controlGroup">
            <label class="label">Chart Symbol</label>
            <select id="chartSel" class="select">
              <option value="BTCUSDT">BTCUSDT</option>
              <option value="ETHUSDT">ETHUSDT</option>
            </select>
          </div>
          <div class="controlGroup">
            <label class="label">Refresh</label>
            <div class="pill" id="refreshMs">—</div>
          </div>
        </div>
        <div id="chart" class="chart"></div>

        <div class="tableWrap">
          <table class="table">
            <thead>
              <tr>
                <th>Symbol</th>
                <th>Mid</th>
                <th>Bid</th>
                <th>Ask</th>
                <th>Spread %</th>
                <th>EMA</th>
                <th>RSI</th>
                <th>Dev %</th>
                <th>ATR %</th>
                <th>Thr %</th>
                <th>OpenOrders</th>
                <th>OpenOrders Err</th>
                <th>Why</th>
              </tr>
            </thead>
            <tbody id="mktBody"></tbody>
          </table>
        </div>
      </section>

      <section class="card cardSpan2">
        <div class="cardTitle">Events</div>
        <div class="events" id="eventsBox"></div>
      </section>
    </main>
  </div>

  <script src="/assets/app.js" onerror="(function(){var b=document.getElementById('stateErr'); var m=document.getElementById('stateErrMsg'); if(b&&m){m.textContent='FATAL: failed to load /assets/app.js (server alive but assets route failed?)'; b.style.display='block';}})();"></script>
</body>
</html>
"#;

const APP_JS: &str = r#"(()=>{
  const $ = (id)=>document.getElementById(id);

  // Control UX: don't "snap back" select values while the user is interacting.
  const ctlDirty = { dryRun:false, liveArm:false, maxPos:false };
  const ctlDirtyAt = { dryRun:0, liveArm:0, maxPos:0 };
  function markDirty(k){ ctlDirty[k]=true; ctlDirtyAt[k]=Date.now(); }
  function maybeSyncSelect(id, desired, k){
    const el = $(id);
    if(!el) return;
    if(ctlDirty[k] && (Date.now() - ctlDirtyAt[k]) < 2500) return;
    el.value = String(desired);
    ctlDirty[k] = false;
  }

  const fmt = {
    n:(x,d=2)=> (x===null||x===undefined||Number.isNaN(x)) ? '—' : Number(x).toFixed(d),
    s:(x)=> (x===null||x===undefined||x==='') ? '—' : String(x),
  };

  function showBanner(msg){
    const b = $('stateErr');
    const m = $('stateErrMsg');
    if(!b || !m) return;
    m.textContent = msg;
    b.style.display = 'block';
  }
  function hideBanner(){
    const b = $('stateErr');
    if(!b) return;
    b.style.display = 'none';
  }

  async function apiPost(path, body){
    const res = await fetch(path, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: body ? JSON.stringify(body) : undefined
    });
    if(!res.ok){
      const t = await res.text().catch(()=> '');
      throw new Error(`${path} failed: ${res.status} ${t}`);
    }
    return res.json().catch(()=> ({}));
  }

  async function apiGet(path){
    const res = await fetch(path, { cache: 'no-store' });
    const txt = await res.text().catch(()=> '');
    if(!res.ok){
      throw new Error(`${path} failed: ${res.status} ${txt.slice(0,120)}`);
    }
    try{
      return JSON.parse(txt);
    }catch(_e){
      throw new Error(`${path} invalid json: ${txt.slice(0,200)}`);
    }
  }

  // --- Tiny offline chart (no CDN) ---
  const chartEl = $('chart');
  const canvas = document.createElement('canvas');
  let ctx = null;
  if(chartEl){
    chartEl.innerHTML = '';
    chartEl.appendChild(canvas);
    ctx = canvas.getContext('2d');
  }

  function resizeCanvas(){
    if(!chartEl || !canvas) return;
    const r = chartEl.getBoundingClientRect();
    canvas.width = Math.max(320, Math.floor(r.width));
    canvas.height = Math.max(180, Math.floor(r.height));
  }

  // history per symbol
  const history = { BTCUSDT: [], ETHUSDT: [] };
  const maxPoints = 240;

  function pushPoint(symbol, value){
    const arr = history[symbol];
    if(!arr || !Number.isFinite(value)) return;
    arr.push(value);
    while(arr.length > maxPoints) arr.shift();
  }

  function drawChart(symbol){
    if(!ctx) return;
    resizeCanvas();
    const w = canvas.width, h = canvas.height;
    ctx.clearRect(0,0,w,h);
    ctx.fillStyle = 'rgba(0,0,0,0)';

    const arr = history[symbol] || [];
    if(arr.length < 2){
      ctx.fillStyle = 'rgba(255,255,255,0.55)';
      ctx.font = '12px ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", "Courier New", monospace';
      ctx.fillText('No chart data yet', 12, 20);
      return;
    }

    let min = Infinity, max = -Infinity;
    for(const v of arr){ if(v < min) min = v; if(v > max) max = v; }
    if(!Number.isFinite(min) || !Number.isFinite(max) || max === min){
      return;
    }

    // grid
    ctx.strokeStyle = 'rgba(255,255,255,0.08)';
    ctx.lineWidth = 1;
    for(let i=0;i<=4;i++){
      const y = Math.round((h-20) * i/4) + 10;
      ctx.beginPath();
      ctx.moveTo(10,y);
      ctx.lineTo(w-10,y);
      ctx.stroke();
    }

    // line
    ctx.strokeStyle = 'rgba(45,212,191,0.95)';
    ctx.lineWidth = 2;
    ctx.beginPath();
    for(let i=0;i<arr.length;i++){
      const x = 10 + (w-20) * (i/(arr.length-1));
      const y = 10 + (h-20) * (1 - (arr[i]-min)/(max-min));
      if(i===0) ctx.moveTo(x,y); else ctx.lineTo(x,y);
    }
    ctx.stroke();

    // label
    ctx.fillStyle = 'rgba(255,255,255,0.75)';
    ctx.font = '12px ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", "Courier New", monospace';
    ctx.fillText(`${symbol}  min=${min.toFixed(2)}  max=${max.toFixed(2)}`, 12, 20);
  }

  // Render
  function renderState(s){
    // status
    $('stPaused').textContent = s.runtime?.paused ? 'YES' : 'NO';
    $('stKill').textContent = s.runtime?.kill_switch ? 'YES' : 'NO';
    const mktConn = (s.diagnostics?.market_ws_connected ?? false);
    const mktRec = Number(s.diagnostics?.market_ws_reconnects ?? 0);
    const mktErr = String(s.diagnostics?.last_market_ws_error ?? '');
    const mktTxt = mktConn
      ? `<span class="pill" style="background:rgba(34,197,94,0.16);color:#bbf7d0;border:1px solid rgba(34,197,94,0.30)">CONNECTED</span>`
      : `<span class="pill" style="background:rgba(239,68,68,0.16);color:#fecaca;border:1px solid rgba(239,68,68,0.30)">DOWN</span>`;
    $('stMktWs').innerHTML = `${mktTxt} <span class="mono" style="opacity:0.75">reconn=${mktRec}${mktErr ? ' · ' + mktErr : ''}</span>`;
    const dryRun = (s.runtime?.dry_run ?? true);
    $('stDryRun').textContent = dryRun ? 'ON' : 'OFF';
    const liveEnabled = (s.runtime?.live_trading_enabled ?? false);
    const envOk = (s.runtime?.live_env_ok ?? false);
    const liveActive = liveEnabled && envOk && !dryRun;
    $('stLive').innerHTML = liveEnabled
      ? `<span class="pill" style="background:rgba(239,68,68,0.18);color:#fecaca;border:1px solid rgba(239,68,68,0.35)">${liveActive ? 'LIVE ARMED' : 'LIVE ARMED (blocked)'}</span>`
      : 'DISARMED';
    $('stLiveAllowed').textContent = (s.runtime?.live_allowed ?? false) ? 'YES' : 'NO';
    $('stLiveReason').textContent = String(s.runtime?.live_allowed_reason ?? '—');
    const ex = s.exposure_summary || {};
    const exposures = Number(ex.exposures ?? 0);
    const botPos = Number(ex.bot_positions ?? (s.positions || []).length);
    const manHold = Number(ex.manual_holdings ?? (s.manual_holdings || []).length);
    const maxPos = Number(ex.max_open_positions ?? (s.runtime?.max_open_positions ?? 1));
    $('stExposure').textContent = `${exposures}/${maxPos}`;
    $('stBotPos').textContent = String(botPos);
    $('stManualHold').textContent = String(manHold);
    // Max positions warning (helps explain "one trade then stopped")
    $('stMaxPos').innerHTML = (maxPos > 1)
      ? `<span class="pill" style="background:rgba(245,158,11,0.18);color:#fde68a;border:1px solid rgba(245,158,11,0.25)">2 (HIGHER RISK)</span>`
      : `1 (default)`;
    $('stTradesToday').textContent = fmt.s(s.runtime?.trades_today);
    $('stSignalsToday').textContent = fmt.s(s.runtime?.signals_today);
    $('stLastDecision').textContent = fmt.s(s.runtime?.last_decision);
    $('stLastReason').textContent = fmt.s(s.runtime?.last_reason);

    // account
    $('accUsdt').textContent = fmt.n(s.account?.usdt_free, 2);
    $('accBtc').textContent = fmt.n(s.account?.btc_free, 6);
    $('accEth').textContent = fmt.n(s.account?.eth_free, 6);

    // holding controls reflect runtime
    const holdEnabled = (s.runtime?.holding_awareness_enabled ?? true) ? 'true' : 'false';
    const holdPolicy = (s.runtime?.holding_policy ?? 'block');
    const holdMin = (s.runtime?.holding_min_usdt_value ?? 20.0);
    const he = $('holdEnabled'); if(he) he.value = String(holdEnabled);
    const hp = $('holdPolicy'); if(hp) hp.value = String(holdPolicy);
    const hm = $('holdMin'); if(hm) hm.value = String(holdMin);

    // manual holdings table + banner
    const hb = $('holdBody');
    if(hb){
      hb.innerHTML = '';
      const holdings = s.manual_holdings || [];
      if(holdings.length === 0){
        const tr = document.createElement('tr');
        tr.innerHTML = `<td colspan="4" class="mono">No manual holdings detected</td>`;
        hb.appendChild(tr);
      }else{
        for(const h of holdings){
          const tr = document.createElement('tr');
          const sym = fmt.s(h.symbol || (String(h.asset||'') + 'USDT'));
          const liveAllowed = (s.runtime?.live_allowed ?? false);
          const dryRun = (s.runtime?.dry_run ?? true);
          tr.innerHTML = `
            <td class="mono">${fmt.s(h.asset)}</td>
            <td class="mono">${fmt.n(h.qty, 8)}</td>
            <td class="mono">${fmt.n(h.value_usdt, 2)}</td>
            <td class="mono"><button class="btn btnDanger" data-adopt-symbol="${sym}">Adopt & Manage</button></td>
          `;
          hb.appendChild(tr);
        }
      }
      const banner = $('holdBanner');
      const strictActions = $('holdStrictActions');
      const autoBtn = $('holdAutoMin');
      const autoHint = $('holdAutoMinHint');
      if(banner){
        const policy = (s.runtime?.holding_policy ?? 'block');
        const curMin = Number(s.runtime?.holding_min_usdt_value ?? 20.0);
        const maxHolding = holdings.length ? Math.max(...holdings.map(h=> Number(h.value_usdt ?? 0))) : 0;
        const suggested = Math.max(curMin, Math.ceil((maxHolding + 1.0) * 10) / 10); // +$1 buffer, 0.1 precision

        // Strict mode actions are only relevant when manual holdings exist
        if(strictActions && autoBtn && autoHint){
          if(holdings.length > 0 && policy === 'block'){
            strictActions.style.display = 'flex';
            autoBtn.textContent = `Set Min > $${fmt.n(maxHolding, 2)}`;
            autoBtn.dataset.suggestedMin = String(suggested);
            autoHint.textContent = `Current Min=$${fmt.n(curMin,2)} • Suggested Min=$${fmt.n(suggested,2)} (blocks holdings ≤ Min)`;
          }else{
            strictActions.style.display = 'none';
            autoBtn.dataset.suggestedMin = '';
            autoHint.textContent = '—';
          }
        }

        if(holdings.length > 0 && policy === 'block'){
          banner.textContent = `STRICT: Trading is blocked due to manual holdings (max ~$${fmt.n(maxHolding,2)}). Options: Sell/Transfer holdings to go USDT-only, raise Min holding value above your holding (Current Min=$${fmt.n(curMin,2)}), or click "Adopt & Manage" to track this holding as a bot-managed position (OCO is placed only when LIVE is allowed).`;
          banner.style.display = 'block';
        } else if(holdings.length > 0 && policy === 'warn'){
          banner.textContent = `WARN: manual holdings detected (max ~$${fmt.n(maxHolding,2)}). Bot may still buy unless you switch policy to Block.`;
          banner.style.display = 'block';
        } else {
          banner.style.display = 'none';
        }
      }
    }

    // max positions selector reflect
    const curMax = s.runtime?.max_open_positions ?? 1;
    maybeSyncSelect('maxPosSel', curMax, 'maxPos');
    maybeSyncSelect('dryRunSel', dryRun, 'dryRun');
    maybeSyncSelect('liveArmSel', liveEnabled, 'liveArm');

    // positions
    const body = $('posBody');
    body.innerHTML = '';
    const positions = s.positions || [];
    if(positions.length === 0){
      const tr = document.createElement('tr');
      tr.innerHTML = `<td colspan="10" class="mono">No open positions</td>`;
      body.appendChild(tr);
    } else {
      for(const p of positions){
        const tr = document.createElement('tr');
        const stageTxt = (p.adopted === true)
          ? `${fmt.s(p.stage)} (ADOPTED${(p.oco_active===true)?'+OCO':''})`
          : fmt.s(p.stage);
        const oco = (p.oco_active === true) ? 'YES' : 'NO';
        const counted = (p.entry_counted === true) ? 'YES' : 'NO';
        const ocoId = (p.oco_list_id === null || p.oco_list_id === undefined) ? '—' : String(p.oco_list_id);
        const canClose = (p.stage && String(p.stage).startsWith('CLOSING')) ? false : true;
        tr.innerHTML = `
          <td class="mono">${fmt.s(p.symbol)}</td>
          <td class="mono">${stageTxt}</td>
          <td class="mono">${oco}</td>
          <td class="mono">${counted}</td>
          <td class="mono">${fmt.n(p.qty, 6)}</td>
          <td class="mono">${fmt.n(p.entry_price, 2)}</td>
          <td class="mono">${fmt.n(p.tp_price, 2)}</td>
          <td class="mono">${fmt.n(p.sl_stop, 2)}</td>
          <td class="mono">${ocoId}</td>
          <td class="mono">${fmt.s(p.list_client_order_id)}</td>
          <td class="mono">
            <button class="btn btnDanger" data-close-symbol="${fmt.s(p.symbol)}" ${canClose?'':'disabled'}>Close Now</button>
            <button class="btn" data-forget-symbol="${fmt.s(p.symbol)}" title="SAFE-ONLY: forget internal position only if Binance shows no open SELL orders and balance≈0.">Forget Stale</button>
          </td>
        `;
        body.appendChild(tr);
      }
    }

    // markets table
    const mb = $('mktBody');
    mb.innerHTML = '';
    const markets = Object.values(s.markets || {});
    markets.sort((a,b)=> a.symbol.localeCompare(b.symbol));
    for(const m of markets){
      const spreadPct = (m.spread_pct ?? 0) * 100;
      const bid = Number(m.bid ?? 0);
      const ask = Number(m.ask ?? 0);
      const last = Number(m.last_price ?? 0);
      const mid = (bid > 0 && ask > 0) ? ((bid + ask) / 2) : last;
      const atrPct = Number(m.atr_pct ?? 0);
      const thrPct = Number(m.final_threshold_pct ?? 0);
      // Long-only directional deviation (percent): only > 0 when below EMA
      const devPct = Number(m.dev_below_ema_pct ?? 0);
      const warm = (m.indicators_ready === false) ? ' <span class="pill" style="background:rgba(245,158,11,0.18);color:#fbbf24;border:1px solid rgba(245,158,11,0.25)">WARMUP</span>' : '';
      const tr = document.createElement('tr');
      const oo = `${fmt.s(m.open_orders_count)} (sell=${fmt.s(m.open_sell_orders_count)})`;
      const ooErr = String(m.open_orders_last_error ?? '');
      const ooErrShort = ooErr.length > 64 ? (ooErr.slice(0,64)+'…') : ooErr;
      tr.innerHTML = `
        <td class="mono">${fmt.s(m.symbol)}${warm}</td>
        <td class="mono">${fmt.n(mid, 2)}</td>
        <td class="mono">${fmt.n(m.bid, 2)}</td>
        <td class="mono">${fmt.n(m.ask, 2)}</td>
        <td class="mono">${fmt.n(spreadPct, 3)}</td>
        <td class="mono">${fmt.n(m.ema, 2)}</td>
        <td class="mono">${fmt.n(m.rsi, 2)}</td>
        <td class="mono">${fmt.n(devPct, 3)}</td>
        <td class="mono">${fmt.n(atrPct, 3)}</td>
        <td class="mono">${fmt.n(thrPct, 3)}</td>
        <td class="mono">${oo}</td>
        <td class="mono" title="${ooErr.replaceAll('"','')}">${ooErrShort ? ooErrShort : '—'}</td>
        <td class="mono">${fmt.s(m.why_not)}</td>
      `;
      mb.appendChild(tr);

      if(m.symbol && mid){
        pushPoint(m.symbol, mid);
      }
    }

    const sym = $('chartSel').value || 'BTCUSDT';
    drawChart(sym);
  }

  async function refreshEvents(){
    try{
      const evs = await apiGet('/api/events');
      const arr = (evs || []).slice(-120);
      $('eventsBox').textContent = arr.map(e=>{
        const t = new Date(e.ts_ms).toISOString().split('T')[1].replace('Z','');
        return `[${t}] ${e.level}/${e.kind}: ${e.msg}`;
      }).join('\n');
    }catch(e){
      $('eventsBox').textContent = `events error: ${e.message}`;
    }
  }

  function startWs(){
    const proto = (location.protocol === 'https:') ? 'wss:' : 'ws:';
    const url = `${proto}//${location.host}/ws/state`;
    let ws;
    try{ ws = new WebSocket(url); }catch(e){ return; }
    ws.onopen = ()=>{ $('refreshMs').textContent = 'WS CONNECTED'; };
    ws.onmessage = (ev)=>{
      try{
        const s = JSON.parse(ev.data);
        renderState(s);
        $('refreshMs').textContent = 'WS LIVE';
      }catch(_e){ }
    };
    ws.onclose = ()=>{ $('refreshMs').textContent = 'WS CLOSED (polling)'; };
    ws.onerror = ()=>{ $('refreshMs').textContent = 'WS ERROR (polling)'; };
  }

  let lastTick = Date.now();
  async function loop(){
    const t0 = Date.now();
    try{
      const s = await apiGet('/api/state');
      hideBanner();
      renderState(s);
      const dt = Date.now() - t0;
      $('refreshMs').textContent = `API OK · ${dt} ms`;
    }catch(e){
      showBanner(`Backend not reachable. Is the bot running? Details: ${e.message}`);
      $('refreshMs').textContent = `API DOWN`;
      const lr = $('stLastReason');
      if(lr) lr.textContent = `state error: ${e.message}`;
    }finally{
      const elapsed = Date.now() - lastTick;
      lastTick = Date.now();
      setTimeout(loop, Math.max(400, 1000 - elapsed));
    }
  }

  $('btnPause').addEventListener('click', async ()=>{
    try{ await apiPost('/api/control/pause'); }catch(e){ alert(e.message); }
  });
  $('btnResume').addEventListener('click', async ()=>{
    try{ await apiPost('/api/control/resume'); }catch(e){ alert(e.message); }
  });
  $('btnKill').addEventListener('click', async ()=>{
    if(!confirm('KILL switch will stop trading immediately. Continue?')) return;
    try{ await apiPost('/api/control/kill'); }catch(e){ alert(e.message); }
  });

  $('maxPosSel').addEventListener('change', async (ev)=>{
    markDirty('maxPos');
    const v = Number(ev.target.value);
    if(v > 1){
      const dryRun = ($('dryRunSel')?.value === 'true');
      const liveArm = ($('liveArmSel')?.value === 'true');
      const msg =
        `Set Max Open Positions = ${v}?\n\n` +
        `This increases exposure and can lead to two concurrent positions.\n` +
        `Use only if you understand the risk.\n\n` +
        `Current UI: DryRun=${dryRun?'ON':'OFF'} LiveArmed=${liveArm?'YES':'NO'}`;
      if(!confirm(msg)){
        // revert UI to current state on cancel (best-effort)
        try{
          const s = await apiGet('/api/state');
          const curMax = s.runtime?.max_open_positions ?? 1;
          $('maxPosSel').value = String(curMax);
        }catch(_e){
          $('maxPosSel').value = '1';
        }
        return;
      }
    }
    try{ await apiPost('/api/control/runtime', { max_open_positions: v }); }
    catch(e){ alert(e.message); }
  });

  // Mark control selects dirty on user change so renderState doesn't overwrite them mid-click.
  const drSel = $('dryRunSel'); if(drSel) drSel.addEventListener('change', ()=> markDirty('dryRun'));
  const laSel = $('liveArmSel'); if(laSel) laSel.addEventListener('change', ()=> markDirty('liveArm'));

  $('btnApplyTrading').addEventListener('click', async ()=>{
    const dryRun = ($('dryRunSel').value === 'true');
    const liveArm = ($('liveArmSel').value === 'true');
    if(liveArm && !dryRun){
      if(!confirm('LIVE is ARMED and Dry Run is OFF.\n\nReal orders will only be sent if ENV AURORA_LIVE=YES.\n\nContinue?')) return;
    }
    try{
      await apiPost('/api/control/runtime', { dry_run: dryRun, live_trading_enabled: liveArm });
      ctlDirty.dryRun = false;
      ctlDirty.liveArm = false;
    }
    catch(e){ alert(e.message); }
  });

  $('holdApply').addEventListener('click', async ()=>{
    const enabled = ($('holdEnabled').value === 'true');
    const policy = $('holdPolicy').value;
    const min_usdt = Number($('holdMin').value || '0');
    try{
      await apiPost('/api/control/holding', { enabled, policy, min_usdt });
    }catch(e){ alert(e.message); }
  });

  // Delegate adopt clicks (buttons are created dynamically)
  document.addEventListener('click', async (ev)=>{
    const t = ev.target;
    if(!t || !t.getAttribute) return;
    const sym = t.getAttribute('data-adopt-symbol');
    const closeSym = t.getAttribute('data-close-symbol');
    const forgetSym = t.getAttribute('data-forget-symbol');
    const recNow = t.getAttribute('data-reconcile-now');
    const panic = t.getAttribute('data-panic');
    if(recNow){
      try{ await apiPost('/api/control/reconcile', {}); }
      catch(e){ alert(e.message); }
      return;
    }
    if(panic){
      // Hard guard: require typed phrase (prevents accidental clicks).
      const phrase = prompt('PANIC will cancel open orders and MARKET-sell to flatten tracked symbols.\n\nType: PANIC CLOSE ALL');
      if(phrase !== 'PANIC CLOSE ALL') return;
      if(!confirm('Final confirmation: proceed with PANIC FLATTEN now?')) return;
      try{
        await apiPost('/api/control/panic', { mode: 'flatten', include_manual: false });
      }catch(e){
        alert(e.message);
      }
      return;
    }
    if(forgetSym){
      const msg = `FORGET stale internal position for ${forgetSym}?\n\nThis is SAFE-ONLY:\n- Refuses if any SELL orders are open\n- Refuses if balance is not ~0\n\nContinue?`;
      if(!confirm(msg)) return;
      try{ await apiPost('/api/control/forget', { symbol: forgetSym }); }
      catch(e){ alert(e.message); }
      return;
    }
    if(closeSym){
      const msg = `Close position NOW for ${closeSym}?\n\nThis will:\n- Cancel OCO (TP/SL)\n- Confirm cancel\n- Market SELL free qty only\n\nLIVE only. Continue?`;
      if(!confirm(msg)) return;
      try{
        await apiPost('/api/control/close', { symbol: closeSym });
      }catch(e){ alert(e.message); }
      return;
    }
    if(!sym) return;
    const dryRun = ($('dryRunSel')?.value === 'true');
    const liveArm = ($('liveArmSel')?.value === 'true');
    const msg = `Adopt & Manage ${sym}?\n\n- This will TRACK your existing holding as a bot-managed position.\n- If LIVE is allowed (AURORA_LIVE=YES + Armed + DryRun=OFF), bot will place OCO (TP/SL).\n\nCurrent: DryRun=${dryRun?'ON':'OFF'} LiveArmed=${liveArm?'YES':'NO'}`;
    if(!confirm(msg)) return;
    try{
      await apiPost('/api/control/adopt', { symbol: sym, place_oco: true });
    }catch(e){ alert(e.message); }
  });

  const autoBtn = $('holdAutoMin');
  if(autoBtn){
    autoBtn.addEventListener('click', async ()=>{
      const enabled = ($('holdEnabled').value === 'true');
      const policy = $('holdPolicy').value;
      const suggested = Number(autoBtn.dataset.suggestedMin || '0');
      if(!suggested || Number.isNaN(suggested)) return;
      // convenience: set the input then apply
      const hm = $('holdMin'); if(hm) hm.value = String(suggested);
      try{
        await apiPost('/api/control/holding', { enabled, policy, min_usdt: suggested });
      }catch(e){ alert(e.message); }
    });
  }

  $('chartSel').addEventListener('change', ()=>{
    drawChart($('chartSel').value || 'BTCUSDT');
  });

  window.addEventListener('resize', ()=>{ drawChart($('chartSel').value || 'BTCUSDT'); });

  startWs();
  loop();
  setInterval(refreshEvents, 2000);
  refreshEvents();
})();"#;
