# Code Efficiency Report - AURORA Spot Nexus

This report identifies several areas in the codebase where efficiency improvements could be made.

## 1. Vec::remove(0) Operations - O(n) Instead of O(1)

**Severity: Medium**
**Files Affected:** `src/main.rs`, `src/state.rs`

### Issue
The codebase uses `Vec::remove(0)` to maintain fixed-size rolling windows, which is an O(n) operation because it requires shifting all remaining elements. This occurs in two places:

**Location 1: `push_decision_log` function (main.rs:84-86)**
```rust
while diag.decision_log.len() > 20 {
    diag.decision_log.remove(0);
}
```

**Location 2: `handle_market` function (main.rs:2465-2467)**
```rust
while samples.len() > win {
    samples.remove(0);
}
```

### Recommendation
Use `VecDeque` instead of `Vec` for these rolling window data structures. `VecDeque` provides O(1) `pop_front()` and `push_back()` operations, making it ideal for FIFO queues and rolling windows.

---

## 2. Code Duplication in REST API Methods

**Severity: Low**
**Files Affected:** `src/binance_rest.rs`

### Issue
The methods `post_signed`, `delete_signed`, and `get_signed` (lines 194-343) contain nearly identical retry logic for handling timestamp drift (-1021) and rate limits (-1003). This violates the DRY principle.

### Recommendation
Extract the common retry logic into a generic helper method that accepts the HTTP method as a parameter, reducing code duplication and making maintenance easier.

---

## 3. Duplicated `min_depth` Function

**Severity: Low**
**Files Affected:** `src/main.rs`, `src/strategy.rs`

### Issue
The same function for determining minimum depth per symbol exists in two places:

- `min_depth_for_symbol` in `main.rs` (lines 89-95)
- `min_depth` in `strategy.rs` (lines 19-25)

Both functions have identical logic:
```rust
match symbol {
    "BTCUSDT" => cfg.quality.min_depth_usdt_btc.unwrap_or(cfg.quality.min_depth_usdt),
    "ETHUSDT" => cfg.quality.min_depth_usdt_eth.unwrap_or(cfg.quality.min_depth_usdt),
    _ => cfg.quality.min_depth_usdt,
}
```

### Recommendation
Consolidate into a single function in a shared module (e.g., `config.rs` or a new `utils.rs`) and import it where needed.

---

## 4. Dead Code - Commented Match Arms

**Severity: Low**
**Files Affected:** `src/main.rs`

### Issue
The `handle_market` function contains many commented-out match arms (`depthUpdate_unused31` through `depthUpdate_unused*`) spanning lines 2598-4040. This is dead code that adds noise and increases file size.

### Recommendation
Remove the commented-out code entirely. If needed for reference, it can be found in version control history.

---

## 5. Repeated JSON Parsing Pattern

**Severity: Low**
**Files Affected:** `src/main.rs`, `src/binance_rest.rs`

### Issue
The pattern for parsing f64 values from JSON strings is repeated many times:
```rust
data["b"].as_str().unwrap_or("0").parse().unwrap_or(0.0)
```

While `parse_f64_str` helper exists (main.rs:36-42), it's not consistently used throughout the codebase.

### Recommendation
Use the existing `parse_f64_str` helper consistently, or create a more ergonomic helper that can be used inline.

---

## 6. Percentile Calculation Efficiency

**Severity: Low**
**Files Affected:** `src/main.rs`

### Issue
The `percentile_from_samples` function (lines 44-56) creates a new sorted vector every time it's called:
```rust
let mut v: Vec<f64> = samples.iter().copied().filter(|x| x.is_finite()).collect();
v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
```

For frequently called operations on rolling windows, this is inefficient.

### Recommendation
Consider using a data structure that maintains sorted order (like `BTreeSet` with a wrapper for duplicates) or a streaming percentile algorithm for better performance.

---

## Summary

| Issue | Severity | Complexity to Fix |
|-------|----------|-------------------|
| Vec::remove(0) to VecDeque | Medium | Low |
| REST API code duplication | Low | Medium |
| Duplicated min_depth function | Low | Low |
| Dead commented code | Low | Low |
| Inconsistent JSON parsing | Low | Low |
| Percentile calculation | Low | Medium |

The highest-impact, lowest-effort fix is **Issue #1** - converting the rolling window data structures from `Vec` to `VecDeque`.
