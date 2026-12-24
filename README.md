# Qayd (قيد)

**A statically typed, declarative accounting programming language written in Rust**

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![CI](https://github.com/StarboyDH/qayd/actions/workflows/ci.yml/badge.svg)](https://github.com/StarboyDH/qayd/actions/workflows/ci.yml)

---

## Why Qayd?

Most accounting systems enforce financial correctness at runtime—inside database triggers, application services, or end-of-month reconciliation scripts. **Qayd** shifts those guarantees into a **static compiler pass** so invalid ledgers fail before execution with exact source spans (line and column numbers).

- **Zero Floating-Point Arithmetic:** `f32` and `f64` are strictly banned across the workspace. All monetary and commodity quantities use 128-bit fixed-point `rust_decimal::Decimal`.
- **Memory & Engine Safety:** `qayd-core` and `qayd-wasm` enforce `#![forbid(unsafe_code)]`.
- **Pure, Multi-Target Core:** `qayd-core` has zero OS, filesystem, or clock dependencies (`chrono` uses `default-features = false`), compiling cleanly to native targets and `wasm32-unknown-unknown`.
- **Deterministic Execution:** Symbol tables, closing entries, and reports use `BTreeMap` exclusively for reproducible output across platforms.

## Core Compile-Time Guarantees

| Invariant | What the Compiler Enforces |
|---|---|
| **1. Linear Conservation of Value** | Every `tx` and `adjust` must contain at least 2 postings (after desugaring) and balance independently to zero per `UnitId` (`debits - credits == 0`). Any residual emits `UnbalancedTransaction` with the exact `Span`. |
| **2. Dimensional Homogeneity & Scale Bounds** | Unit precision is bounded to `0..=8`. Postings must match their account's declared unit (`DimensionMismatch`), never exceed declared fractional digits (`PrecisionOverflow`), and be strictly positive (`NonPositiveAmount`). All dates are validated against the Gregorian calendar (`InvalidDate`). |
| **3. Selinger's Multi-Currency Clearing** | Direct `debit`/`credit` postings to `Clearing` accounts are forbidden (`DirectClearingPosting`). Cross-unit conversions must use `exchange v1 u1 -> v2 u2 via C;` against a `Clearing` account with distinct units (`InvalidClearingAccount`, `SameCurrencyExchange`), internally desugared into balanced trading postings. |
| **4. Stock-Flow Consistency & Period Closing** | `close period` requires strictly monotonic epochs (`InvalidCloseOrder`), `recorded >= effective` (`InvalidCloseRecordDate`), unique `Stock<u>` targets (`InvalidCloseTarget`), and coverage for every unit with a non-zero `Flow<u>` balance (`MissingCloseTargetForUnit`). |
| **5. Bi-Temporal Immutability** | Standard `tx` statements cannot post into closed periods (`ClosedPeriodViolation`). Retroactive `adjust` entries require a closed period (`InvalidAdjustmentPeriod`) and a `recorded` date strictly after the closed epoch (`InvalidAdjustmentRecordDate`). Any `Flow<u>` delta inside a retroactive `adjust` automatically emits a deterministic `AdjustmentClose` entry that rolls directly into that epoch's `Stock<u>` target—preventing prior-period leakage into open periods. |

## Quick Example

```qyd
unit USD : currency(2);
unit EUR : currency(2);

account Asset:Cash_USD     : Stock<USD> normal debit;
account Asset:Cash_EUR     : Stock<EUR> normal debit;
account Equity:Capital_USD : Stock<USD> normal credit;
account Equity:Retained_USD : Stock<USD> normal credit;
account Revenue:Sales_USD  : Flow<USD>  normal credit;
account Expense:COGS_USD   : Flow<USD>  normal debit;
account Trading:FX         : Clearing;

tx "Initial capital" effective 2026-01-01 recorded 2026-01-01 {
    debit  Asset:Cash_USD     10000.00 USD;
    credit Equity:Capital_USD 10000.00 USD;
}

tx "Convert USD to EUR" effective 2026-01-10 recorded 2026-01-10 {
    debit    Asset:Cash_EUR 900.00 EUR;
    credit   Asset:Cash_USD 1000.00 USD;
    exchange 1000.00 USD -> 900.00 EUR via Trading:FX;
}

tx "January sales" effective 2026-01-20 recorded 2026-01-20 {
    debit  Asset:Cash_USD    4000.00 USD;
    credit Revenue:Sales_USD 4000.00 USD;
}

// Close January, sweeping Flow<USD> into Equity:Retained_USD
close period 2026-01-31 recorded 2026-01-31 into Equity:Retained_USD;

// Retroactive adjustment: auto-closes Expense:COGS_USD into Equity:Retained_USD
adjust "Accrued January COGS" effective 2026-01-31 recorded 2026-02-05 {
    debit  Expense:COGS_USD 300.00 USD;
    credit Asset:Cash_USD   300.00 USD;
}

// Open February period starts cleanly with zero leaked January COGS
tx "February sales" effective 2026-02-10 recorded 2026-02-10 {
    debit  Asset:Cash_USD    1500.00 USD;
    credit Revenue:Sales_USD 1500.00 USD;
}
```

## Workspace Architecture

```text
qayd/
├── Cargo.toml                  # Workspace manifest (Rust 2021)
├── crates/
│   ├── qayd-core/              # Pure compiler, static checker & bi-temporal ledger engine
│   ├── qayd-cli/               # Native `qayd` CLI binary (`clap` derive)
│   └── qayd-wasm/              # `wasm-bindgen` bindings (`check_qayd`, `run_qayd`)
└── examples/
    └── demo.qyd                # Multi-currency, commodity, period-close & adjustment demo
```

- **`qayd-core`** — Hand-written UTF-8-aware lexer, recursive-descent parser, static checker, and bi-temporal ledger engine exposing `parse`, `compile`, and `evaluate`.
- **`qayd-cli`** — Command-line tool offering `check`, `trial-balance`, and `report` with formatted caret diagnostics and table/JSON output.
- **`qayd-wasm`** — Exports `check_qayd(source)` and `run_qayd(source, as_of, mode)` returning JSON-compatible JS values (`serde-wasm-bindgen`). `QueryMode` serializes cleanly as `"reported"` and `"restated"`.

## Usage (CLI)

Run commands from the workspace root against [examples/demo.qyd](examples/demo.qyd):

```bash
# Lex, parse, and statically type-check
cargo run -p qayd-cli -- check examples/demo.qyd

# Trial balance (defaults: latest date in program, mode=reported, format=table)
cargo run -p qayd-cli -- trial-balance examples/demo.qyd --mode restated
cargo run -p qayd-cli -- trial-balance examples/demo.qyd --as-of 2026-01-31 --mode reported
cargo run -p qayd-cli -- trial-balance examples/demo.qyd --as-of 2026-01-31 --mode restated --format json

# Financial statements (Balance Sheet & Income Statement)
cargo run -p qayd-cli -- report examples/demo.qyd --mode restated
cargo run -p qayd-cli -- report examples/demo.qyd --as-of 2026-01-31 --mode reported --format table
cargo run -p qayd-cli -- report examples/demo.qyd --as-of 2026-01-31 --mode restated --format json
```

## Verification & Roadmap

### Verification Suite
Qayd v0.1 ships with **31 automated tests** across `qayd-core` and `qayd-wasm`:
- **15 mandatory negative compile-time tests** verifying exact `QaydError` variants (unbalanced entries, dimension mismatch, precision overflow, non-positive amounts, direct clearing postings, invalid clearing account, same-currency exchange, closed-period mutations, invalid adjustments, invalid close targets, missing unit targets, invalid dates, duplicate accounts).
- **10 additional negative/edge-case tests** covering duplicate/undefined symbols, precision bounds, empty transactions, invalid close ordering, backdated closes, duplicate unit close targets, and retroactive adjustment missing close target.
- **4 positive integration tests** validating full multi-currency/commodity lifecycle, bi-temporal `reported` vs. `restated` divergence with automatic prior-period `Flow` closing, `examples/demo.qyd`, and `QueryMode` JSON round-tripping.
- **2 WASM tests** verifying `check_qayd_impl`, `run_qayd_impl`, and invalid argument handling.

### v0.2 Roadmap
- **Web Playground** powered by `qayd-wasm` for live editing, instant compiler diagnostics, and interactive trial balance inspection.
- **Cost Centers & Dimensions** for departmental and project-level tagging.
- **Non-Negative Cash Constraints** enforced statically or as declared account invariants.
- **Inflation Accounting Module** for hyperinflationary reporting and capital maintenance adjustments.

## Author & License

**Oscar Dahbar** — Released under the [MIT License](LICENSE).
