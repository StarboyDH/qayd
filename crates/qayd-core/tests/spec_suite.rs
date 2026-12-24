use chrono::NaiveDate;
use qayd_core::{compile, evaluate, QaydError, QueryMode};
use rust_decimal::Decimal;
use std::str::FromStr;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("valid decimal literal")
}

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("valid date")
}

fn base_prelude() -> &'static str {
    r#"
unit USD : currency(2);
unit EUR : currency(2);
unit KG  : commodity(3);

account Asset:Cash_USD     : Stock<USD> normal debit;
account Asset:Cash_EUR     : Stock<EUR> normal debit;
account Asset:Inventory_KG : Stock<KG>  normal debit;
account Equity:Capital_USD : Stock<USD> normal credit;
account Equity:Retained_USD : Stock<USD> normal credit;
account Equity:Retained_EUR : Stock<EUR> normal credit;
account Revenue:Sales      : Flow<USD>  normal credit;
account Revenue:Sales_EUR  : Flow<EUR>  normal credit;
account Expense:Rent       : Flow<USD>  normal debit;
account Trading:FX         : Clearing;
account Trading:Inventory  : Clearing;
"#
}

fn expect_compile_err(source: &str) -> Vec<QaydError> {
    match compile(source) {
        Ok(_) => panic!("expected compilation to fail, but it succeeded for:\n{source}"),
        Err(errs) => {
            assert!(!errs.is_empty(), "error list must not be empty");
            errs
        }
    }
}

fn balance_of(
    tb: &qayd_core::TrialBalance,
    unit: &str,
    account: &str,
) -> qayd_core::AccountBalance {
    tb.by_unit
        .get(unit)
        .unwrap_or_else(|| panic!("missing unit {unit} in trial balance"))
        .accounts
        .iter()
        .find(|a| a.account == account)
        .cloned()
        .unwrap_or_else(|| panic!("missing account {account} under unit {unit}"))
}

// ============================================================================
// A. Mandatory Negative Test Suite (15 exact scenarios)
// ============================================================================

#[test]
fn test_err_unbalanced_single_currency() {
    let src = format!(
        r#"{}
tx "Unbalanced USD" effective 2026-01-01 recorded 2026-01-01 {{
    debit  Asset:Cash_USD     100.00 USD;
    credit Equity:Capital_USD  99.99 USD;
}}
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(
        errs.iter().any(|e| matches!(
            e,
            QaydError::UnbalancedTransaction { unit, difference, span }
            if unit == "USD" && *difference == dec("0.01") && span.start.line > 0 && span.start.column > 0
        )),
        "expected UnbalancedTransaction(USD, 0.01), got: {errs:?}"
    );
}

#[test]
fn test_err_dimension_mismatch() {
    let src = format!(
        r#"{}
tx "Mismatch" effective 2026-01-01 recorded 2026-01-01 {{
    debit  Asset:Cash_USD 100.00 EUR;
    credit Asset:Cash_EUR 100.00 EUR;
}}
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::DimensionMismatch { .. })),
        "expected DimensionMismatch, got: {errs:?}"
    );
}

#[test]
fn test_err_precision_overflow() {
    let src = format!(
        r#"{}
tx "Too many decimals" effective 2026-01-01 recorded 2026-01-01 {{
    debit  Asset:Cash_USD     10.125 USD;
    credit Equity:Capital_USD 10.125 USD;
}}
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::PrecisionOverflow { .. })),
        "expected PrecisionOverflow, got: {errs:?}"
    );
}

#[test]
fn test_err_non_positive_amount() {
    let src_zero = format!(
        r#"{}
tx "Zero amount" effective 2026-01-01 recorded 2026-01-01 {{
    debit  Asset:Cash_USD     0.00 USD;
    credit Equity:Capital_USD 0.00 USD;
}}
"#,
        base_prelude()
    );
    let errs_zero = expect_compile_err(&src_zero);
    assert!(
        errs_zero
            .iter()
            .any(|e| matches!(e, QaydError::NonPositiveAmount { .. })),
        "expected NonPositiveAmount for zero, got: {errs_zero:?}"
    );

    let src_neg = format!(
        r#"{}
tx "Negative amount" effective 2026-01-01 recorded 2026-01-01 {{
    debit  Asset:Cash_USD     -5.00 USD;
    credit Equity:Capital_USD -5.00 USD;
}}
"#,
        base_prelude()
    );
    let errs_neg = expect_compile_err(&src_neg);
    assert!(
        errs_neg
            .iter()
            .any(|e| matches!(e, QaydError::NonPositiveAmount { .. })),
        "expected NonPositiveAmount for negative, got: {errs_neg:?}"
    );
}

#[test]
fn test_err_unbalanced_multi_currency_no_exchange() {
    let src = format!(
        r#"{}
tx "FX without clearing" effective 2026-01-01 recorded 2026-01-01 {{
    debit  Asset:Cash_EUR  90.00 EUR;
    credit Asset:Cash_USD 100.00 USD;
}}
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::UnbalancedTransaction { unit, .. } if unit == "EUR")),
        "expected UnbalancedTransaction for EUR, got: {errs:?}"
    );
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::UnbalancedTransaction { unit, .. } if unit == "USD")),
        "expected UnbalancedTransaction for USD, got: {errs:?}"
    );
}

#[test]
fn test_err_direct_clearing_posting() {
    let src = format!(
        r#"{}
tx "Direct clearing" effective 2026-01-01 recorded 2026-01-01 {{
    debit  Trading:FX     100.00 USD;
    credit Asset:Cash_USD 100.00 USD;
}}
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::DirectClearingPosting { .. })),
        "expected DirectClearingPosting, got: {errs:?}"
    );
}

#[test]
fn test_err_exchange_non_clearing_account() {
    let src = format!(
        r#"{}
tx "Bad clearing account" effective 2026-01-01 recorded 2026-01-01 {{
    debit    Asset:Cash_EUR 90.00 EUR;
    credit   Asset:Cash_USD 100.00 USD;
    exchange 100.00 USD -> 90.00 EUR via Asset:Cash_USD;
}}
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::InvalidClearingAccount { .. })),
        "expected InvalidClearingAccount, got: {errs:?}"
    );
}

#[test]
fn test_err_exchange_same_currency() {
    let src = format!(
        r#"{}
tx "Same currency exchange" effective 2026-01-01 recorded 2026-01-01 {{
    debit    Asset:Cash_USD 100.00 USD;
    credit   Asset:Cash_USD 100.00 USD;
    exchange 100.00 USD -> 100.00 USD via Trading:FX;
}}
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::SameCurrencyExchange { .. })),
        "expected SameCurrencyExchange, got: {errs:?}"
    );
}

#[test]
fn test_err_closed_period_tx_mutation() {
    let src = format!(
        r#"{}
tx "Jan sale" effective 2026-01-10 recorded 2026-01-10 {{
    debit  Asset:Cash_USD 100.00 USD;
    credit Revenue:Sales  100.00 USD;
}}
close period 2026-01-31 recorded 2026-01-31 into Equity:Retained_USD;
tx "Illegal backdated tx" effective 2026-01-20 recorded 2026-02-01 {{
    debit  Asset:Cash_USD 50.00 USD;
    credit Revenue:Sales  50.00 USD;
}}
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::ClosedPeriodViolation { .. })),
        "expected ClosedPeriodViolation, got: {errs:?}"
    );
}

#[test]
fn test_err_adjust_on_open_period() {
    let src = format!(
        r#"{}
tx "Jan sale" effective 2026-01-10 recorded 2026-01-10 {{
    debit  Asset:Cash_USD 100.00 USD;
    credit Revenue:Sales  100.00 USD;
}}
close period 2026-01-31 recorded 2026-01-31 into Equity:Retained_USD;
adjust "Open period adjust" effective 2026-02-05 recorded 2026-02-06 {{
    debit  Expense:Rent   10.00 USD;
    credit Asset:Cash_USD 10.00 USD;
}}
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::InvalidAdjustmentPeriod { .. })),
        "expected InvalidAdjustmentPeriod, got: {errs:?}"
    );
}

#[test]
fn test_err_adjust_backdated_record() {
    let src = format!(
        r#"{}
tx "Jan sale" effective 2026-01-10 recorded 2026-01-10 {{
    debit  Asset:Cash_USD 100.00 USD;
    credit Revenue:Sales  100.00 USD;
}}
close period 2026-01-31 recorded 2026-01-31 into Equity:Retained_USD;
adjust "Backdated record" effective 2026-01-25 recorded 2026-01-31 {{
    debit  Expense:Rent   10.00 USD;
    credit Asset:Cash_USD 10.00 USD;
}}
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::InvalidAdjustmentRecordDate { .. })),
        "expected InvalidAdjustmentRecordDate, got: {errs:?}"
    );
}

#[test]
fn test_err_close_into_flow_account() {
    let src = format!(
        r#"{}
tx "Jan sale" effective 2026-01-10 recorded 2026-01-10 {{
    debit  Asset:Cash_USD 100.00 USD;
    credit Revenue:Sales  100.00 USD;
}}
close period 2026-01-31 recorded 2026-01-31 into Revenue:Sales;
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::InvalidCloseTarget { .. })),
        "expected InvalidCloseTarget, got: {errs:?}"
    );
}

#[test]
fn test_err_close_missing_currency_target() {
    let src = format!(
        r#"{}
tx "EUR sale" effective 2026-01-10 recorded 2026-01-10 {{
    debit  Asset:Cash_EUR    100.00 EUR;
    credit Revenue:Sales_EUR 100.00 EUR;
}}
close period 2026-01-31 recorded 2026-01-31 into Equity:Retained_USD;
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(
        errs.iter().any(
            |e| matches!(e, QaydError::MissingCloseTargetForUnit { unit, .. } if unit == "EUR")
        ),
        "expected MissingCloseTargetForUnit(EUR), got: {errs:?}"
    );
}

#[test]
fn test_err_invalid_calendar_date() {
    let src = format!(
        r#"{}
tx "Bad date" effective 2026-02-30 recorded 2026-03-01 {{
    debit  Asset:Cash_USD     100.00 USD;
    credit Equity:Capital_USD 100.00 USD;
}}
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::InvalidDate { raw, .. } if raw == "2026-02-30")),
        "expected InvalidDate(2026-02-30), got: {errs:?}"
    );
}

#[test]
fn test_err_duplicate_account() {
    let src = r#"
unit USD : currency(2);
account Asset:Cash_USD : Stock<USD> normal debit;
account Asset:Cash_USD : Stock<USD> normal debit;
"#;
    let errs = expect_compile_err(src);
    assert!(
        errs.iter().any(
            |e| matches!(e, QaydError::DuplicateAccount { account, .. } if account == "Asset:Cash_USD")
        ),
        "expected DuplicateAccount(Asset:Cash_USD), got: {errs:?}"
    );
}

// ============================================================================
// Additional negative / edge-case coverage
// ============================================================================

#[test]
fn test_err_duplicate_unit() {
    let src = r#"
unit USD : currency(2);
unit USD : currency(2);
"#;
    let errs = expect_compile_err(src);
    assert!(errs
        .iter()
        .any(|e| matches!(e, QaydError::DuplicateUnit { unit, .. } if unit == "USD")));
}

#[test]
fn test_err_undefined_unit() {
    let src = "account Asset:Cash_GBP : Stock<GBP> normal debit;";
    let errs = expect_compile_err(src);
    assert!(errs
        .iter()
        .any(|e| matches!(e, QaydError::UndefinedUnit { unit, .. } if unit == "GBP")));
}

#[test]
fn test_err_undefined_account() {
    let src = format!(
        r#"{}
tx "Missing account" effective 2026-01-01 recorded 2026-01-01 {{
    debit  Asset:Unknown  10.00 USD;
    credit Asset:Cash_USD 10.00 USD;
}}
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(errs
        .iter()
        .any(|e| matches!(e, QaydError::UndefinedAccount { .. })));
}

#[test]
fn test_err_invalid_unit_precision() {
    let src = "unit BTC : commodity(9);";
    let errs = expect_compile_err(src);
    assert!(errs
        .iter()
        .any(|e| matches!(e, QaydError::InvalidUnitPrecision { precision: 9, .. })));
}

#[test]
fn test_err_empty_transaction() {
    let src = format!(
        r#"{}
tx "Empty" effective 2026-01-01 recorded 2026-01-01 {{}}
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(errs
        .iter()
        .any(|e| matches!(e, QaydError::EmptyTransaction { .. })));
}

#[test]
fn test_err_adjust_no_closed_period() {
    let src = format!(
        r#"{}
adjust "No close yet" effective 2026-01-01 recorded 2026-01-02 {{
    debit  Asset:Cash_USD     10.00 USD;
    credit Equity:Capital_USD 10.00 USD;
}}
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(errs.iter().any(|e| matches!(
        e,
        QaydError::InvalidAdjustmentPeriod {
            closed_through: None,
            ..
        }
    )));
}

#[test]
fn test_err_close_invalid_order() {
    let src = format!(
        r#"{}
close period 2026-01-31 recorded 2026-01-31 into Equity:Retained_USD;
close period 2026-01-31 recorded 2026-02-01 into Equity:Retained_USD;
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(errs
        .iter()
        .any(|e| matches!(e, QaydError::InvalidCloseOrder { .. })));
}

#[test]
fn test_err_close_backdated_record() {
    let src = format!(
        r#"{}
close period 2026-01-31 recorded 2026-01-30 into Equity:Retained_USD;
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(errs
        .iter()
        .any(|e| matches!(e, QaydError::InvalidCloseRecordDate { .. })));
}

#[test]
fn test_err_close_duplicate_unit_target() {
    let src = format!(
        r#"{}
close period 2026-01-31 recorded 2026-01-31 into Equity:Retained_USD, Equity:Capital_USD;
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(errs
        .iter()
        .any(|e| matches!(e, QaydError::InvalidCloseTarget { .. })));
}

// ============================================================================
// B. Mandatory Positive Integration Tests
// ============================================================================

#[test]
fn test_ok_full_lifecycle() {
    let src = format!(
        r#"{}
tx "Seed capital" effective 2026-01-01 recorded 2026-01-01 {{
    debit  Asset:Cash_USD     5000.00 USD;
    credit Equity:Capital_USD 5000.00 USD;
}}
tx "Buy inventory" effective 2026-01-05 recorded 2026-01-05 {{
    debit    Asset:Inventory_KG 12.375 KG;
    credit   Asset:Cash_USD     247.50 USD;
    exchange 247.50 USD -> 12.375 KG via Trading:Inventory;
}}
tx "FX conversion" effective 2026-01-10 recorded 2026-01-10 {{
    debit    Asset:Cash_EUR 900.00 EUR;
    credit   Asset:Cash_USD 1000.00 USD;
    exchange 1000.00 USD -> 900.00 EUR via Trading:FX;
}}
tx "January revenue" effective 2026-01-20 recorded 2026-01-20 {{
    debit  Asset:Cash_USD 1500.00 USD;
    credit Revenue:Sales  1500.00 USD;
}}
tx "January rent" effective 2026-01-25 recorded 2026-01-25 {{
    debit  Expense:Rent   400.00 USD;
    credit Asset:Cash_USD 400.00 USD;
}}
close period 2026-01-31 recorded 2026-01-31 into Equity:Retained_USD;
adjust "Late rent bill" effective 2026-01-28 recorded 2026-02-05 {{
    debit  Expense:Rent   100.00 USD;
    credit Asset:Cash_USD 100.00 USD;
}}
"#,
        base_prelude()
    );

    let program = compile(&src).expect("lifecycle program must compile cleanly");
    assert_eq!(program.stats.units, 3);
    assert_eq!(program.stats.transactions, 5);
    assert_eq!(program.stats.adjustments, 1);
    assert_eq!(program.stats.closes, 1);
    assert_eq!(program.last_closed_epoch, Some(date(2026, 1, 31)));

    let ledger = evaluate(&program);

    // Full ledger state (restated through max_date = 2026-02-05)
    let tb = ledger.trial_balance(None, QueryMode::AsRestated);
    assert!(tb.is_balanced);
    assert_eq!(
        balance_of(&tb, "USD", "Asset:Cash_USD").net_balance,
        dec("4752.50") // 5000 - 247.50 - 1000 + 1500 - 400 - 100
    );
    assert_eq!(
        balance_of(&tb, "EUR", "Asset:Cash_EUR").net_balance,
        dec("900.00")
    );
    assert_eq!(
        balance_of(&tb, "KG", "Asset:Inventory_KG").net_balance,
        dec("12.375")
    );
    assert_eq!(
        balance_of(&tb, "USD", "Equity:Retained_USD").net_balance,
        dec("1000.00") // closed Jan net income (1500 - 400) minus retroactive rent adjust (100)
    );
    assert_eq!(
        balance_of(&tb, "USD", "Revenue:Sales").net_balance,
        dec("0.00")
    );
    // Retroactive rent adjustment auto-closes into Equity:Retained_USD
    assert_eq!(
        balance_of(&tb, "USD", "Expense:Rent").net_balance,
        dec("0.00")
    );
}

#[test]
fn test_ok_bitemporal_divergence() {
    let src = format!(
        r#"{}
account Expense:COGS_USD : Flow<USD> normal debit;
tx "Capital" effective 2026-01-01 recorded 2026-01-01 {{
    debit  Asset:Cash_USD     1000.00 USD;
    credit Equity:Capital_USD 1000.00 USD;
}}
tx "Jan sale" effective 2026-01-15 recorded 2026-01-15 {{
    debit  Asset:Cash_USD 4000.00 USD;
    credit Revenue:Sales  4000.00 USD;
}}
tx "Jan rent" effective 2026-01-25 recorded 2026-01-25 {{
    debit  Expense:Rent   1200.00 USD;
    credit Asset:Cash_USD 1200.00 USD;
}}
close period 2026-01-31 recorded 2026-01-31 into Equity:Retained_USD;
adjust "Retroactive Jan COGS" effective 2026-01-31 recorded 2026-02-05 {{
    debit  Expense:COGS_USD 300.00 USD;
    credit Asset:Cash_USD   300.00 USD;
}}
tx "Feb sale" effective 2026-02-10 recorded 2026-02-10 {{
    debit  Asset:Cash_USD 1500.00 USD;
    credit Revenue:Sales  1500.00 USD;
}}
"#,
        base_prelude()
    );

    let program = compile(&src).expect("bitemporal program must compile");
    let ledger = evaluate(&program);
    let jan_cutoff = Some(date(2026, 1, 31));
    let feb_cutoff = Some(date(2026, 2, 10));

    let jan_reported_tb = ledger.trial_balance(jan_cutoff, QueryMode::AsReported);
    let jan_restated_tb = ledger.trial_balance(jan_cutoff, QueryMode::AsRestated);

    assert!(jan_reported_tb.is_balanced);
    assert!(jan_restated_tb.is_balanced);

    // At 2026-01-31 AsReported: excludes adjust recorded 2026-02-05
    assert_eq!(
        balance_of(&jan_reported_tb, "USD", "Expense:COGS_USD").net_balance,
        dec("0.00")
    );
    assert_eq!(
        balance_of(&jan_reported_tb, "USD", "Equity:Retained_USD").net_balance,
        dec("2800.00")
    );
    assert_eq!(
        balance_of(&jan_reported_tb, "USD", "Asset:Cash_USD").net_balance,
        dec("3800.00")
    );

    // At 2026-01-31 AsRestated: COGS auto-closed to 0.00 and Retained_USD reflects -300.00
    assert_eq!(
        balance_of(&jan_restated_tb, "USD", "Expense:COGS_USD").net_balance,
        dec("0.00")
    );
    assert_eq!(
        balance_of(&jan_restated_tb, "USD", "Equity:Retained_USD").net_balance,
        dec("2500.00")
    );
    assert_eq!(
        balance_of(&jan_restated_tb, "USD", "Asset:Cash_USD").net_balance,
        dec("3500.00")
    );

    // Pre-closing Income Statement at 2026-01-31 still shows the restated COGS impact
    let jan_reported_fs = ledger.financial_statements(jan_cutoff, QueryMode::AsReported);
    let jan_restated_fs = ledger.financial_statements(jan_cutoff, QueryMode::AsRestated);
    assert!(jan_reported_fs.is_balanced);
    assert!(jan_restated_fs.is_balanced);
    assert_eq!(
        jan_reported_fs.income_statement["USD"].net_income,
        dec("2800.00")
    );
    assert_eq!(
        jan_restated_fs.income_statement["USD"].net_income,
        dec("2500.00")
    );

    // At 2026-02-10: neither mode leaks January's adjusted COGS into February
    for mode in [QueryMode::AsRestated, QueryMode::AsReported] {
        let feb_tb = ledger.trial_balance(feb_cutoff, mode);
        let feb_fs = ledger.financial_statements(feb_cutoff, mode);
        assert!(feb_tb.is_balanced);
        assert!(feb_fs.is_balanced);
        assert_eq!(
            balance_of(&feb_tb, "USD", "Expense:COGS_USD").net_balance,
            dec("0.00")
        );
        assert_eq!(
            balance_of(&feb_tb, "USD", "Revenue:Sales").net_balance,
            dec("1500.00")
        );
        assert_eq!(
            balance_of(&feb_tb, "USD", "Equity:Retained_USD").net_balance,
            dec("2500.00")
        );
        let feb_cogs = feb_fs.income_statement["USD"]
            .flow_accounts
            .iter()
            .find(|a| a.account == "Expense:COGS_USD")
            .expect("Expense:COGS_USD present");
        assert_eq!(feb_cogs.net_balance, dec("0.00"));
        assert_eq!(feb_fs.income_statement["USD"].net_income, dec("1500.00"));
    }
}

#[test]
fn test_ok_demo_file() {
    let demo_src = include_str!("../../../examples/demo.qyd");
    let program = compile(demo_src).expect("examples/demo.qyd must compile with zero errors");
    assert_eq!(program.stats.units, 4);
    assert_eq!(program.stats.accounts, 14);
    assert_eq!(program.stats.transactions, 6);
    assert_eq!(program.stats.adjustments, 1);
    assert_eq!(program.stats.closes, 1);

    let ledger = evaluate(&program);
    let tb = ledger.trial_balance(None, QueryMode::AsRestated);
    assert!(tb.is_balanced);

    assert_eq!(
        balance_of(&tb, "USD", "Asset:Cash_USD").net_balance,
        dec("10490.00")
    );
    assert_eq!(
        balance_of(&tb, "EUR", "Asset:Cash_EUR").net_balance,
        dec("1400.00")
    );
    assert_eq!(
        balance_of(&tb, "SYP", "Asset:Cash_SYP").net_balance,
        dec("5000000")
    );
    assert_eq!(
        balance_of(&tb, "KG", "Asset:Inventory_KG").net_balance,
        dec("125.500")
    );
    assert_eq!(
        balance_of(&tb, "USD", "Equity:Retained_USD").net_balance,
        dec("2500.00")
    );
    assert_eq!(
        balance_of(&tb, "USD", "Expense:COGS_USD").net_balance,
        dec("0.00")
    );
    assert_eq!(
        balance_of(&tb, "EUR", "Equity:Retained_EUR").net_balance,
        dec("500.00")
    );

    let feb_fs = ledger.financial_statements(None, QueryMode::AsRestated);
    assert!(feb_fs.is_balanced);
    let feb_cogs = feb_fs.income_statement["USD"]
        .flow_accounts
        .iter()
        .find(|a| a.account == "Expense:COGS_USD")
        .expect("Expense:COGS_USD present");
    assert_eq!(feb_cogs.net_balance, dec("0.00"));
    assert_eq!(feb_fs.income_statement["USD"].net_income, dec("1500.00"));

    let jan_reported = ledger.financial_statements(Some(date(2026, 1, 31)), QueryMode::AsReported);
    let jan_restated = ledger.financial_statements(Some(date(2026, 1, 31)), QueryMode::AsRestated);
    assert!(jan_reported.is_balanced);
    assert!(jan_restated.is_balanced);
    assert_eq!(
        jan_reported.income_statement["USD"].net_income,
        dec("2800.00")
    );
    assert_eq!(
        jan_restated.income_statement["USD"].net_income,
        dec("2500.00")
    );
}

#[test]
fn test_err_adjust_flow_missing_close_target() {
    let src = format!(
        r#"{}
tx "Jan USD sale" effective 2026-01-10 recorded 2026-01-10 {{
    debit  Asset:Cash_USD 100.00 USD;
    credit Revenue:Sales  100.00 USD;
}}
close period 2026-01-31 recorded 2026-01-31 into Equity:Retained_USD;
adjust "Retroactive EUR sale" effective 2026-01-20 recorded 2026-02-05 {{
    debit  Asset:Cash_EUR    50.00 EUR;
    credit Revenue:Sales_EUR 50.00 EUR;
}}
"#,
        base_prelude()
    );
    let errs = expect_compile_err(&src);
    assert!(
        errs.iter().any(|e| matches!(
            e,
            QaydError::MissingCloseTargetForUnit { unit, .. } if unit == "EUR"
        )),
        "expected MissingCloseTargetForUnit(EUR), got: {errs:?}"
    );
}

#[test]
fn test_ok_query_mode_json_serialization() {
    let rep_json = serde_json::to_string(&QueryMode::AsReported).expect("serialize reported");
    let res_json = serde_json::to_string(&QueryMode::AsRestated).expect("serialize restated");
    assert_eq!(rep_json, "\"reported\"");
    assert_eq!(res_json, "\"restated\"");

    let rep_back: QueryMode = serde_json::from_str(&rep_json).expect("deserialize reported");
    let res_back: QueryMode = serde_json::from_str(&res_json).expect("deserialize restated");
    assert_eq!(rep_back, QueryMode::AsReported);
    assert_eq!(res_back, QueryMode::AsRestated);

    let program = compile(include_str!("../../../examples/demo.qyd")).expect("demo compiles");
    let ledger = evaluate(&program);
    let tb = ledger.trial_balance(Some(date(2026, 1, 31)), QueryMode::AsRestated);
    let fs = ledger.financial_statements(Some(date(2026, 1, 31)), QueryMode::AsReported);
    let tb_val = serde_json::to_value(&tb).expect("tb json");
    let fs_val = serde_json::to_value(&fs).expect("fs json");
    assert_eq!(tb_val["mode"], "restated");
    assert_eq!(fs_val["mode"], "reported");
}
