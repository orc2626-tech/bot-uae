## Summary
- What does this PR do (1–3 bullets)?

## Scope
- Area: [backend | execution | risk | ui | infra | docs]
- Mode: [DRY_RUN] (live changes require explicit approval)

## Non-Negotiables (Safety)
- [ ] Defaults unchanged: DRY_RUN=true, live_trading_enabled=false
- [ ] Live requires BOTH env gates: AURORA_LIVE_OK=YES and AURORA_LIVE=YES + explicit runtime arming
- [ ] No secrets committed (.env, keys, tokens)
- [ ] Long-only Spot only

## Changes
- ✅ Implemented:
- 🔧 Refactored:
- 🧪 Tests:
- 📚 Docs/Runbook:

## Testing Evidence (Required)
Commands run + short results:
- `cargo test`
- `cargo fmt --check`
- `cargo clippy -- -D warnings`

## Observability
- Logs/metrics/traces added or updated?
- If Sentry enabled: tags include symbol, mode, intent_id, session.

## Rollout Plan
1) DRY_RUN verification
2) Micro sizing (15–20 USDT) — still DRY_RUN unless approved
3) (Only if user says "ENABLE LIVE") set env gates + arm runtime

## Touched Components Map
```mermaid
flowchart LR
  A[Signals / Decision] --> B[Risk Gate]
  B --> C[Execution]
  C --> D[Ledger / Idempotency]
  A --> E[WhyNoTrade Counters]
  E --> F[API / UI]
