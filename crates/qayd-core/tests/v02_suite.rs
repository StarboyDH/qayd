use chrono::NaiveDate;
use qayd_core::{compile, evaluate, QaydError, QueryMode, ReportOptions};
use rust_decimal::Decimal;
use std::str::FromStr;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).expect("valid decimal literal")
}

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("valid date")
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

// ============================================================================
// A. Mandatory v0.2 Negative Rejection Matrix (12 exact scenarios)
// ============================================================================

#[test]
fn test_v02_err_negative_cash_balance() {
    let src = r#"
unit USD : currency(2);
account Asset:Cash_USD     : Stock<USD> normal debit non_negative;
account Equity:Capital_USD : Stock<USD> normal credit;
account Expense:Rent       : Flow<USD>  normal debit;

tx "Capital" effective 2026-01-01 recorded 2026-01-01 {
    debit  Asset:Cash_USD     1000.00 USD;
    credit Equity:Capital_USD 1000.00 USD;
}
tx "Overspend" effective 2026-01-10 recorded 2026-01-10 {
    debit  Expense:Rent   1200.00 USD;
    credit Asset:Cash_USD 1200.00 USD;
}
"#;
    let errs = expect_compile_err(src);
    assert!(
        errs.iter().any(|e| matches!(
            e,
            QaydError::NegativeBalanceViolation { account, date: d, balance, .. }
            if account == "Asset:Cash_USD" && *d == date(2026, 1, 10) && *balance == dec("-200.00")
        )),
        "expected NegativeBalanceViolation(Asset:Cash_USD, 2026-01-10, -200.00), got: {errs:?}"
    );
}

#[test]
fn test_v02_err_temporal_negative_masked_by_later_deposit() {
    let src = r#"
unit USD : currency(2);
account Asset:Cash_USD     : Stock<USD> normal debit non_negative;
account Equity:Capital_USD : Stock<USD> normal credit;
account Expense:Rent       : Flow<USD>  normal debit;

tx "Spend before deposit" effective 2026-01-05 recorded 2026-01-05 {
    debit  Expense:Rent   500.00 USD;
    credit Asset:Cash_USD 500.00 USD;
}
tx "Later deposit" effective 2026-01-10 recorded 2026-01-10 {
    debit  Asset:Cash_USD     1000.00 USD;
    credit Equity:Capital_USD 1000.00 USD;
}
"#;
    let errs = expect_compile_err(src);
    assert!(
        errs.iter().any(|e| matches!(
            e,
            QaydError::NegativeBalanceViolation { account, date: d, balance, .. }
            if account == "Asset:Cash_USD" && *d == date(2026, 1, 5) && *balance == dec("-500.00")
        )),
        "expected NegativeBalanceViolation on 2026-01-05 (-500.00), got: {errs:?}"
    );
}

#[test]
fn test_v02_err_modifier_on_flow_account() {
    let src = r#"
unit USD : currency(2);
account Expense:Rent : Flow<USD> normal debit non_negative;
"#;
    let errs = expect_compile_err(src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::InvalidAccountModifier { .. })),
        "expected InvalidAccountModifier, got: {errs:?}"
    );
}

#[test]
fn test_v02_err_conflicting_monetary_modifiers() {
    let src = r#"
unit USD : currency(2);
account Asset:Cash_USD : Stock<USD> normal debit monetary non_monetary;
"#;
    let errs = expect_compile_err(src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::ConflictingAccountModifiers { .. })),
        "expected ConflictingAccountModifiers, got: {errs:?}"
    );
}

#[test]
fn test_v02_err_duplicate_modifier() {
    let src = r#"
unit USD : currency(2);
account Asset:Cash_USD : Stock<USD> normal debit non_negative non_negative;
"#;
    let errs = expect_compile_err(src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::DuplicateAccountModifier { .. })),
        "expected DuplicateAccountModifier, got: {errs:?}"
    );
}

#[test]
fn test_v02_err_undefined_cost_center() {
    let src = r#"
unit USD : currency(2);
account Asset:Cash_USD : Stock<USD> normal debit;
account Expense:Rent   : Flow<USD>  normal debit;

tx "Ghost dept expense" effective 2026-01-01 recorded 2026-01-01 {
    debit  Expense:Rent   100.00 USD @GhostDept;
    credit Asset:Cash_USD 100.00 USD;
}
"#;
    let errs = expect_compile_err(src);
    assert!(
        errs.iter().any(
            |e| matches!(e, QaydError::UndefinedCostCenter { name, .. } if name == "GhostDept")
        ),
        "expected UndefinedCostCenter(GhostDept), got: {errs:?}"
    );
}

#[test]
fn test_v02_err_duplicate_cost_center() {
    let src = r#"
cost_center Bakery;
cost_center Bakery;
"#;
    let errs = expect_compile_err(src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::DuplicateCostCenter { name, .. } if name == "Bakery")),
        "expected DuplicateCostCenter(Bakery), got: {errs:?}"
    );
}

#[test]
fn test_v02_err_duplicate_index() {
    let src = r#"
unit USD : currency(2);
index CPI for USD;
index CPI for USD;
"#;
    let errs = expect_compile_err(src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::DuplicateIndex { index, .. } if index == "CPI")),
        "expected DuplicateIndex(CPI), got: {errs:?}"
    );
}

#[test]
fn test_v02_err_undefined_index_rate() {
    let src = r#"
index_rate CPI 2026-01-01 100.00;
"#;
    let errs = expect_compile_err(src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::UndefinedIndex { index, .. } if index == "CPI")),
        "expected UndefinedIndex(CPI), got: {errs:?}"
    );
}

#[test]
fn test_v02_err_non_positive_index_rate() {
    let src = r#"
unit USD : currency(2);
index CPI for USD;
index_rate CPI 2026-01-01 0.00;
"#;
    let errs = expect_compile_err(src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::NonPositiveIndexRate { index, .. } if index == "CPI")),
        "expected NonPositiveIndexRate(CPI), got: {errs:?}"
    );
}

#[test]
fn test_v02_err_duplicate_index_rate_date() {
    let src = r#"
unit USD : currency(2);
index CPI for USD;
index_rate CPI 2026-01-01 100.00;
index_rate CPI 2026-01-01 101.00;
"#;
    let errs = expect_compile_err(src);
    assert!(
        errs.iter()
            .any(|e| matches!(e, QaydError::DuplicateIndexRate { index, .. } if index == "CPI")),
        "expected DuplicateIndexRate(CPI), got: {errs:?}"
    );
}

#[test]
fn test_v02_err_index_out_of_range() {
    let src = r#"
unit USD : currency(2);
index CPI for USD;
index_rate CPI 2026-01-10 100.00;
index_rate CPI 2026-01-31 110.00;

account Asset:Cash_USD     : Stock<USD> normal debit monetary;
account Equity:Capital_USD : Stock<USD> normal credit non_monetary;

tx "Too early for CPI" effective 2026-01-01 recorded 2026-01-01 {
    debit  Asset:Cash_USD     1000.00 USD;
    credit Equity:Capital_USD 1000.00 USD;
}
"#;
    let program = compile(src).expect("program itself is statically valid");
    let ledger = evaluate(&program);
    let err = ledger
        .financial_statements_with_options(
            Some(date(2026, 1, 31)),
            QueryMode::AsRestated,
            ReportOptions {
                by_cost_center: false,
                inflation_index: Some("CPI"),
            },
        )
        .expect_err("expected IndexOutOfRange error");
    assert!(
        matches!(err, QaydError::IndexOutOfRange { ref index, date: d } if index == "CPI" && d == date(2026, 1, 1)),
        "expected IndexOutOfRange(CPI, 2026-01-01), got: {err:?}"
    );
}

// ============================================================================
// B. Mandatory v0.2 Positive Integration Tests
// ============================================================================

#[test]
fn test_v02_ok_same_day_non_negative_order() {
    let src = r#"
unit USD : currency(2);
account Asset:Cash_USD     : Stock<USD> normal debit non_negative;
account Equity:Capital_USD : Stock<USD> normal credit;
account Expense:Rent       : Flow<USD>  normal debit;

tx "Spend first same day" effective 2026-01-05 recorded 2026-01-05 {
    debit  Expense:Rent   500.00 USD;
    credit Asset:Cash_USD 500.00 USD;
}
tx "Deposit later same day" effective 2026-01-05 recorded 2026-01-05 {
    debit  Asset:Cash_USD     1000.00 USD;
    credit Equity:Capital_USD 1000.00 USD;
}
"#;
    let program = compile(src).expect("same-day net +500.00 must compile cleanly");
    let ledger = evaluate(&program);
    let tb = ledger.trial_balance(None, QueryMode::AsRestated);
    assert!(tb.is_balanced);
    let cash = tb.by_unit["USD"]
        .accounts
        .iter()
        .find(|a| a.account == "Asset:Cash_USD")
        .expect("Cash_USD present");
    assert_eq!(cash.net_balance, dec("500.00"));
}

#[test]
fn test_v02_ok_cost_center_reconciliation() {
    let src = r#"
unit USD : currency(2);
cost_center Bakery;
cost_center Packaging;

account Asset:Cash_USD  : Stock<USD> normal debit;
account Revenue:Sales   : Flow<USD>  normal credit;
account Expense:Direct  : Flow<USD>  normal debit;
account Expense:Rent    : Flow<USD>  normal debit;

tx "Bakery activity" effective 2026-01-10 recorded 2026-01-10 {
    debit  Asset:Cash_USD 700.00 USD;
    credit Revenue:Sales  700.00 USD @Bakery;
}
tx "Bakery expense" effective 2026-01-11 recorded 2026-01-11 {
    debit  Expense:Direct 200.00 USD @Bakery;
    credit Asset:Cash_USD 200.00 USD;
}
tx "Packaging activity" effective 2026-01-12 recorded 2026-01-12 {
    debit  Asset:Cash_USD 400.00 USD;
    credit Revenue:Sales  400.00 USD @Packaging;
}
tx "Packaging expense" effective 2026-01-13 recorded 2026-01-13 {
    debit  Expense:Direct 150.00 USD @Packaging;
    credit Asset:Cash_USD 150.00 USD;
}
tx "Unallocated overhead" effective 2026-01-15 recorded 2026-01-15 {
    debit  Expense:Rent   100.00 USD;
    credit Asset:Cash_USD 100.00 USD;
}
"#;
    let program = compile(src).expect("cost center program must compile");
    let ledger = evaluate(&program);
    let fs = ledger
        .financial_statements_with_options(
            None,
            QueryMode::AsRestated,
            ReportOptions {
                by_cost_center: true,
                inflation_index: None,
            },
        )
        .expect("financial statements must succeed");

    let rows = fs.cost_center_report.expect("cost_center_report present");
    let find = |name: &str| {
        rows.iter()
            .find(|r| r.unit == "USD" && r.cost_center == name)
            .unwrap_or_else(|| panic!("missing cost center {name}"))
    };

    assert_eq!(find("Bakery").net_income, dec("500.00"));
    assert_eq!(find("Packaging").net_income, dec("250.00"));
    assert_eq!(find("Unallocated").net_income, dec("-100.00"));

    let sum_net: Decimal = rows
        .iter()
        .filter(|r| r.unit == "USD")
        .map(|r| r.net_income)
        .sum();
    assert_eq!(sum_net, fs.income_statement["USD"].net_income);
    assert_eq!(sum_net, dec("650.00"));
}

#[test]
fn test_v02_ok_silent_capital_erosion() {
    let src = r#"
unit USD : currency(2);
index CPI for USD;
index_rate CPI 2026-01-01 100.00;
index_rate CPI 2026-01-31 110.00;

account Asset:Cash_USD : Stock<USD> normal debit  monetary non_negative;
account Equity:Capital : Stock<USD> normal credit non_monetary;
account Revenue:Sales  : Flow<USD>  normal credit;

tx "Capital injection" effective 2026-01-01 recorded 2026-01-01 {
    debit  Asset:Cash_USD 10000.00 USD;
    credit Equity:Capital 10000.00 USD;
}
tx "Cash sales" effective 2026-01-31 recorded 2026-01-31 {
    debit  Asset:Cash_USD 800.00 USD;
    credit Revenue:Sales  800.00 USD;
}
"#;
    let program = compile(src).expect("silent capital erosion program must compile");
    let ledger = evaluate(&program);
    let fs = ledger
        .financial_statements_with_options(
            Some(date(2026, 1, 31)),
            QueryMode::AsRestated,
            ReportOptions {
                by_cost_center: false,
                inflation_index: Some("CPI"),
            },
        )
        .expect("inflation report must succeed");

    let inf = fs.inflation_report.expect("inflation_report present");
    assert_eq!(inf.nominal_net_income, dec("800.00"));
    assert_eq!(inf.net_monetary_gain_loss, dec("-1000.00"));
    assert_eq!(inf.restated_operating_profit, dec("800.00"));
    assert_eq!(inf.real_comprehensive_profit, dec("-200.00"));
    assert_eq!(inf.capital_maintenance_gap, dec("1000.00"));
    assert!(inf.silent_capital_erosion);
}

#[test]
fn test_v02_ok_index_linear_interpolation() {
    let src = r#"
unit USD : currency(2);
index CPI for USD;
index_rate CPI 2026-01-01 100.00;
index_rate CPI 2026-01-21 120.00;

account Asset:Cash_USD : Stock<USD> normal debit  monetary non_negative;
account Equity:Capital : Stock<USD> normal credit non_monetary;
account Revenue:Sales  : Flow<USD>  normal credit;

tx "Capital injection" effective 2026-01-01 recorded 2026-01-01 {
    debit  Asset:Cash_USD 1000.00 USD;
    credit Equity:Capital 1000.00 USD;
}
tx "Midpoint sale" effective 2026-01-11 recorded 2026-01-11 {
    debit  Asset:Cash_USD 110.00 USD;
    credit Revenue:Sales  110.00 USD;
}
"#;
    let program = compile(src).expect("interpolation program must compile");
    let ledger = evaluate(&program);

    let interpolated = ledger
        .lookup_index("CPI", date(2026, 1, 11))
        .expect("midpoint lookup must succeed");
    assert_eq!(interpolated, dec("110.00"));

    let fs = ledger
        .financial_statements_with_options(
            Some(date(2026, 1, 21)),
            QueryMode::AsRestated,
            ReportOptions {
                by_cost_center: false,
                inflation_index: Some("CPI"),
            },
        )
        .expect("inflation report must succeed");
    let inf = fs.inflation_report.expect("inflation_report present");
    // 110.00 * (120.00 / 110.00) = 120.00 exact operating profit restatement
    assert_eq!(inf.restated_operating_profit, dec("120.00"));
    // 1000*(120/100) + 110*(120/110) = 1200 + 120 = 1320; nominal = 1110 -> NMGL = -210.00
    assert_eq!(inf.net_monetary_gain_loss, dec("-210.00"));
    assert_eq!(inf.real_comprehensive_profit, dec("-90.00"));
    assert!(inf.silent_capital_erosion);
}

#[test]
fn test_v02_ok_inflation_and_costing_example() {
    let src = include_str!("../../../examples/inflation_and_costing.qyd");
    let program = compile(src).expect("examples/inflation_and_costing.qyd must compile");
    assert_eq!(program.stats.cost_centers, 2);
    assert_eq!(program.stats.indexes, 1);

    let ledger = evaluate(&program);
    let fs = ledger
        .financial_statements_with_options(
            None,
            QueryMode::AsRestated,
            ReportOptions {
                by_cost_center: true,
                inflation_index: Some("CPI"),
            },
        )
        .expect("example report must succeed");
    assert!(fs.is_balanced);

    let cc = fs.cost_center_report.expect("cost_center_report present");
    let cc_sum: Decimal = cc.iter().map(|r| r.net_income).sum();
    assert_eq!(cc_sum, fs.income_statement["USD"].net_income);
    assert_eq!(cc_sum, dec("800.00"));

    let inf = fs.inflation_report.expect("inflation_report present");
    assert_eq!(inf.nominal_net_income, dec("800.00"));
    assert_eq!(inf.restated_operating_profit, dec("850.00"));
    assert_eq!(inf.net_monetary_gain_loss, dec("-1050.00"));
    assert_eq!(inf.real_comprehensive_profit, dec("-200.00"));
    assert_eq!(inf.capital_maintenance_gap, dec("1000.00"));
    assert!(inf.silent_capital_erosion);
}
