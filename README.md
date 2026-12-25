# Qayd (قيد)

**A statically typed, declarative accounting programming language written in Rust (`v0.2.0`)**

**Live Interactive Playground (WebAssembly — Zero Backend):** [qayd.derasat-sy.org](https://qayd.derasat-sy.org)

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![CI](https://github.com/StarboyDH/qayd/actions/workflows/ci.yml/badge.svg)](https://github.com/StarboyDH/qayd/actions/workflows/ci.yml)
[![Live Playground](https://img.shields.io/badge/Playground-qayd.derasat--sy.org-22C55E?style=flat)](https://qayd.derasat-sy.org)

---

## Quick Start: Write Your First Qayd Ledger in 1 Minute

Try every snippet live in the [Qayd Web Playground](https://qayd.derasat-sy.org) (click **Quick Guide** in the toolbar to load the interactive starter ledger).

### 1. Declare Currencies & Units (`unit`)
Declare every currency or commodity with its fixed decimal precision (`0..=8` fractional digits). Qayd uses 128-bit fixed-point decimals — never floating-point.

```qyd
unit USD : currency(2);
unit SYP : currency(0);
unit KG  : commodity(3);
```

### 2. Define Chart of Accounts (`account`)
Use `Stock` for permanent Balance Sheet accounts (assets, liabilities, equity) and `Flow` for temporary Income Statement accounts (revenues, expenses). Specify `normal debit` or `normal credit`, and optionally add `non_negative` on `Stock` accounts to block negative cash or inventory balances on any date.

```qyd
account Asset:Cash     : Stock<USD> normal debit non_negative;
account Equity:Capital : Stock<USD> normal credit;
account Revenue:Sales  : Flow<USD>  normal credit;
account Expense:Rent   : Flow<USD>  normal debit;
```

### 3. Record Journal Entries (`tx`)
Give each transaction a quoted description, an economic `effective` date, and a bookkeeping `recorded` date, then list balanced `debit` and `credit` postings inside `{ }`.

```qyd
tx "Initial Capital"
    effective 2026-01-01
    recorded  2026-01-01 {
        debit  Asset:Cash     5000.00 USD;
        credit Equity:Capital 5000.00 USD;
}
```

### 3 Golden Rules Enforced at Compile Time
1. **Strict Balance:** Total debits must equal total credits independently for every unit inside each transaction.
2. **Positive Amounts & Matching Units:** Every amount must be strictly greater than `0` (`debit` / `credit` governs direction), and postings must match their account's declared unit (no mixing currencies).
3. **Semicolons (`;`):** End every `unit`, `account`, and posting line inside `{ }` with a semicolon (`;`). Do not place a semicolon after the closing `}` of a `tx` block.

<details>
<summary><strong>Advanced Operations Cheat Sheet</strong> (Period Close, Adjustments, FX, Cost Centers &amp; Inflation)</summary>

#### Period Closing (`close period`)
Closes a financial period, zeroes all `Flow` accounts, and rolls net income into one or more `Stock` target accounts (comma-separated for multi-currency). Ends with `;` and locks the period against regular `tx` entries.

```qyd
close period 2026-01-31
    recorded 2026-02-01
    into Equity:Retained;
```

#### Retroactive Adjustments (`adjust`)
Amends a previously closed period without silently mutating history (`effective <= closed_date` and `recorded > closed_date`). Any `Flow` delta automatically rolls into that period's closing `Stock` target; no semicolon after `}`, and changes toggle visibly between **As Reported** and **As Restated**.

```qyd
adjust "Late COGS invoice for Jan"
    effective 2026-01-28
    recorded  2026-02-05 {
        debit  Expense:COGS 300.00 USD;
        credit Asset:Cash   300.00 USD;
}
```

#### Multi-Currency Conversion (`exchange`)
Converts between two distinct units via a `Clearing` account so every currency stays strictly balanced on its own.

```qyd
account Trading:FX : Clearing;
// Inside a tx block:
exchange 1000.00 USD -> 900.00 EUR via Trading:FX;
```

#### Cost Centers (`cost_center` & `@Tag`)
Declare analytical departments upfront and tag postings with `@Name` for per-center profitability.

```qyd
cost_center Bakery;
// Inside a tx block:
debit Expense:Materials 2000.00 USD @Bakery;
```

#### Inflation & Capital Maintenance (`index`, `index_rate`, `monetary` / `non_monetary`)
Classify `Stock` accounts and supply dated index readings to detect silent capital erosion under Constant Purchasing Power (CPP).

```qyd
index CPI for USD;
index_rate CPI 2026-01-01 100.00;
index_rate CPI 2026-01-31 110.00;
account Asset:Cash : Stock<USD> normal debit non_negative monetary;
```

</details>

## Why Qayd?

Most accounting systems enforce financial correctness at runtime—inside database triggers, application services, or end-of-month reconciliation scripts. **Qayd** shifts those guarantees into a **static compiler pass** so invalid ledgers fail before execution with exact source spans (line and column numbers).

- **Zero Floating-Point Arithmetic:** `f32` and `f64` are strictly banned across the workspace. All monetary and commodity quantities use 128-bit fixed-point `rust_decimal::Decimal` (with `RoundingStrategy::MidpointNearestEven` applied only at final inflation report output).
- **Memory & Engine Safety:** `qayd-core` and `qayd-wasm` enforce `#![forbid(unsafe_code)]`.
- **Pure, Multi-Target Core:** `qayd-core` has zero OS, filesystem, or clock dependencies (`chrono` uses `default-features = false`), compiling cleanly to native targets and `wasm32-unknown-unknown`.
- **Deterministic Execution:** Symbol tables, closing entries, indexes, and reports use `BTreeMap` exclusively for reproducible output across platforms.

## Core Compile-Time & Analytical Guarantees

| Invariant | What Qayd Enforces |
|---|---|
| **1. Linear Conservation of Value** | Every `tx` and `adjust` must contain at least 2 postings (after desugaring) and balance independently to zero per `UnitId` (`debits - credits == 0`). Any residual emits `UnbalancedTransaction` with exact `Span`. |
| **2. Dimensional Homogeneity & Scale Bounds** | Unit precision is bounded to `0..=8`. Postings must match their account's declared unit (`DimensionMismatch`), never exceed declared fractional digits (`PrecisionOverflow`), and be strictly positive (`NonPositiveAmount`). All dates are validated against the Gregorian calendar (`InvalidDate`). |
| **3. Selinger's Multi-Currency Clearing** | Direct `debit`/`credit` postings to `Clearing` accounts are forbidden (`DirectClearingPosting`). Cross-unit conversions must use `exchange v1 u1 -> v2 u2 via C;` against a `Clearing` account with distinct units (`InvalidClearingAccount`, `SameCurrencyExchange`), internally desugared into balanced trading postings. |
| **4. Stock-Flow Consistency & Period Closing** | `close period` requires strictly monotonic epochs (`InvalidCloseOrder`), `recorded >= effective` (`InvalidCloseRecordDate`), unique `Stock<u>` targets (`InvalidCloseTarget`), and coverage for every unit with a non-zero `Flow<u>` balance (`MissingCloseTargetForUnit`). |
| **5. Bi-Temporal Immutability** | Standard `tx` statements cannot post into closed periods (`ClosedPeriodViolation`). Retroactive `adjust` entries require a closed period (`InvalidAdjustmentPeriod`) and a `recorded` date strictly after the closed epoch (`InvalidAdjustmentRecordDate`). Any `Flow<u>` delta inside a retroactive `adjust` automatically emits a deterministic `AdjustmentClose` entry rolling directly into that epoch's `Stock<u>` target. |
| **6. Temporal Non-Negative Constraints *(v0.2)*** | `Stock` accounts marked `non_negative` are verified chronologically by `effective` date after all entries and closes; an earlier end-of-day deficit cannot be masked by a later deposit (`NegativeBalanceViolation`). Modifiers are rejected on `Flow` accounts (`InvalidAccountModifier`), duplicates (`DuplicateAccountModifier`), or `monetary`/`non_monetary` conflicts (`ConflictingAccountModifiers`). |
| **7. Analytical Cost Centers *(v0.2)*** | Declare departments with `cost_center Name;` and tag postings with `@Name` (`DuplicateCostCenter`, `UndefinedCostCenter`). Active-period Income Statements can be broken down by cost center (with `"Unallocated"` for untagged postings), guaranteed to reconcile exactly with total `net_income`. |
| **8. Constant Purchasing Power (CPP) Inflation Audit *(v0.2)*** | Declare inflation indexes (`index CPI for USD;`) and positive dated rates (`index_rate CPI 2026-01-01 100.00;`). Exact `Decimal` linear interpolation computes Net Monetary Gain/(Loss), restated operating profit, real comprehensive profit, equity capital maintenance gap, and detects `silent_capital_erosion`. Extrapolation outside observed bounds is forbidden (`IndexOutOfRange`). |

## Quick Example (`v0.2`)

```qyd
unit USD : currency(2);

cost_center Bakery;
cost_center Packaging;

index CPI for USD;
index_rate CPI 2026-01-01 100.00;
index_rate CPI 2026-01-31 110.00;

account Asset:Cash_USD     : Stock<USD> normal debit  monetary non_negative;
account Equity:Capital_USD : Stock<USD> normal credit non_monetary;
account Revenue:Sales_USD  : Flow<USD>  normal credit;
account Expense:Rent_USD   : Flow<USD>  normal debit;

tx "Initial capital injection" effective 2026-01-01 recorded 2026-01-01 {
    debit  Asset:Cash_USD     10000.00 USD;
    credit Equity:Capital_USD 10000.00 USD;
}

// 2026-01-16 uses exact linearly interpolated CPI = 105.00
tx "Mid-month departmental sales" effective 2026-01-16 recorded 2026-01-16 {
    debit  Asset:Cash_USD    1050.00 USD;
    credit Revenue:Sales_USD  630.00 USD @Bakery;
    credit Revenue:Sales_USD  420.00 USD @Packaging;
}

tx "Month-end rent" effective 2026-01-31 recorded 2026-01-31 {
    debit  Expense:Rent_USD 250.00 USD;
    credit Asset:Cash_USD   250.00 USD;
}
```

## Workspace Architecture

```text
qayd/
├── Cargo.toml                  # Workspace manifest (Rust 2021, v0.2.0)
├── crates/
│   ├── qayd-core/              # Pure compiler, static checker & bi-temporal ledger engine
│   ├── qayd-cli/               # Native `qayd` CLI binary (`clap` derive)
│   └── qayd-wasm/              # `wasm-bindgen` bindings (`check_qayd`, `run_qayd`, `run_qayd_with_options`)
├── examples/
│   ├── demo.qyd                # v0.1 multi-currency, commodity, period-close & adjustment demo
│   └── inflation_and_costing.qyd # v0.2 non_negative, cost centers & CPP silent capital erosion demo
└── playground/                 # Static bilingual (EN/AR) Web Playground (zero-build)
    ├── index.html              # Semantic HTML5 workspace layout
    ├── styles.css              # Light-mode design system (Tajawal + JetBrains Mono, RTL)
    ├── i18n.js                 # EN/AR UI dictionary & QaydError formatter
    ├── presets.js              # 4 interactive .qyd presets
    ├── app.js                  # Vanilla ES module WASM controller
    └── pkg/                    # Pre-built release qayd-wasm artifacts for Cloudflare Pages
```

- **`qayd-core`** — Hand-written UTF-8-aware lexer, recursive-descent parser, static checker, and bi-temporal ledger engine exposing `parse`, `compile`, and `evaluate`.
- **`qayd-cli`** — Command-line tool offering `check`, `trial-balance`, and `report` with formatted caret diagnostics, `--by-cost-center`, `--inflation-index`, and table/JSON output.
- **`qayd-wasm`** — Exports `check_qayd(source)`, `run_qayd(source, as_of, mode)`, and `run_qayd_with_options(source, { as_of, mode, by_cost_center, inflation_index })` returning JSON-compatible JS values (`serde-wasm-bindgen`). `QueryMode` serializes as `"reported"` and `"restated"`.

## Web Playground

**Live Deployment:** [https://qayd.derasat-sy.org](https://qayd.derasat-sy.org)

Try Qayd directly in the browser with zero backend or installation. The static playground in `playground/` compiles and evaluates ledgers locally via `qayd-wasm` and includes:

- **Instant client-side compilation via `qayd-wasm`** with clickable error-to-line diagnostics, bi-temporal controls (`As Reported` / `As Restated`), cost-center reconciliation, and CPP inflation auditing.
- **Bilingual `EN / AR` UI** with full RTL support (while keeping the `.qyd` code editor strictly LTR).
- **4 interactive presets** — including *Silent Capital Erosion & Cost Centers (v0.2)*, *Multi-Currency & Bi-Temporal Ledger (v0.1)*, *Hidden Negative Cash Violation*, and *Unbalanced & Currency Mismatch*.
- **URL-hash code sharing** for sharing runnable `.qyd` snippets via link.

### Local Preview & Cloudflare Pages Deployment
- **Run locally:** `python3 -m http.server -d playground 8080` and open `http://localhost:8080`.
- **Cloudflare Pages (zero-build):** Pre-compiled release WASM artifacts are committed under `playground/pkg/` — configure **Framework preset:** `None`, **Build command:** *(empty)*, **Build output directory:** `playground`.

## Usage (CLI)

Run commands from the workspace root:

```bash
# Check v0.1 and v0.2 example ledgers
cargo run -p qayd-cli -- check examples/demo.qyd
cargo run -p qayd-cli -- check examples/inflation_and_costing.qyd

# Trial balance (defaults: latest date in program, mode=reported, format=table)
cargo run -p qayd-cli -- trial-balance examples/demo.qyd --mode restated
cargo run -p qayd-cli -- trial-balance examples/demo.qyd --as-of 2026-01-31 --mode restated --format json

# Financial statements with cost-center breakdown & CPP inflation audit
cargo run -p qayd-cli -- report examples/inflation_and_costing.qyd --by-cost-center --inflation-index CPI
cargo run -p qayd-cli -- report examples/inflation_and_costing.qyd --by-cost-center --inflation-index CPI --format json
```

## Verification & Roadmap

### Verification Suite
Qayd v0.2 ships with **49 automated tests** across `qayd-core` and `qayd-wasm`:
- **29 v0.1 tests (`spec_suite.rs`)** — 15 mandatory negative tests, 10 edge-case negative tests, and 4 positive integration tests (including bi-temporal divergence, automatic prior-period `Flow` adjustment closing, `examples/demo.qyd`, and `QueryMode` JSON serialization).
- **17 v0.2 tests (`v02_suite.rs`)** — 12 negative rejection matrix tests (`NegativeBalanceViolation`, temporal masking prevention, modifier validation, cost center checks, index/rate checks, `IndexOutOfRange`) and 5 positive integration tests (same-day ordering, cost-center reconciliation, silent capital erosion, linear index interpolation, and `examples/inflation_and_costing.qyd`).
- **3 WASM tests (`qayd-wasm`)** — Verifying `check_qayd_impl`, `run_qayd_impl`, `run_qayd_with_options_impl`, and invalid argument handling.

### Roadmap
- **Completed in v0.2:** Temporal `non_negative` constraints, analytical `@CostCenter` tagging & reconciliation, CPP inflation accounting with silent capital erosion detection, and the bilingual client-side **Web Playground** powered by `qayd-wasm`.
- **Planned (v0.3):** Syntax highlighting overlay, multi-file ledger imports, and downloadable PDF/CSV audit exports.

## Author & License

**Oscar Dahbar** — Released under the [MIT License](LICENSE).
