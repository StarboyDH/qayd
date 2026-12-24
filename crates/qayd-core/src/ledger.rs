use crate::ast::Side;
use crate::checker::{
    with_min_scale, AccountKind, CheckedPosting, CheckedProgram, EntryKind, LedgerEntry,
    MonetaryClass,
};
use crate::error::QaydError;
use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Bi-temporal query mode controlling which timeline `as_of` filters against.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QueryMode {
    /// Includes all entries where `recorded <= as_of`.
    #[serde(rename = "reported")]
    AsReported,
    /// Includes all entries where `effective <= as_of`.
    #[serde(rename = "restated")]
    AsRestated,
}

/// Optional extensions for financial statement generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReportOptions<'a> {
    pub by_cost_center: bool,
    pub inflation_index: Option<&'a str>,
}

/// Single account row in a trial balance or financial statement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountBalance {
    pub account: String,
    pub kind: AccountKind,
    pub unit: String,
    pub normal_side: Option<Side>,
    #[serde(with = "rust_decimal::serde::str")]
    pub debit_total: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub credit_total: Decimal,
    /// Signed balance respecting `normal_side` (`debit - credit` for debit-normal and Clearing,
    /// `credit - debit` for credit-normal).
    #[serde(with = "rust_decimal::serde::str")]
    pub net_balance: Decimal,
}

/// Per-unit section of a trial balance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitTrialBalance {
    pub unit: String,
    pub precision: u32,
    pub accounts: Vec<AccountBalance>,
    #[serde(with = "rust_decimal::serde::str")]
    pub total_debits: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub total_credits: Decimal,
    pub is_balanced: bool,
}

/// Complete multi-unit trial balance report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialBalance {
    pub as_of: Option<NaiveDate>,
    pub mode: QueryMode,
    pub by_unit: BTreeMap<String, UnitTrialBalance>,
    pub is_balanced: bool,
}

/// Per-unit Balance Sheet section (`Stock` + active `Clearing` accounts).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitBalanceSheet {
    pub unit: String,
    pub precision: u32,
    pub stock_accounts: Vec<AccountBalance>,
    pub clearing_accounts: Vec<AccountBalance>,
    #[serde(with = "rust_decimal::serde::str")]
    pub total_debit_normal_net: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub total_credit_normal_net: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub clearing_net_debit: Decimal,
}

/// Per-unit Income Statement section (`Flow` accounts).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitIncomeStatement {
    pub unit: String,
    pub precision: u32,
    pub flow_accounts: Vec<AccountBalance>,
    #[serde(with = "rust_decimal::serde::str")]
    pub total_revenue: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub total_expenses: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub net_income: Decimal,
}

/// Active-period Income Statement breakdown for a single `(unit, cost_center)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CostCenterReport {
    pub unit: String,
    pub cost_center: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub revenues: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub expenses: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub net_income: Decimal,
}

/// Constant Purchasing Power (CPP) inflation audit report for a single index and unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InflationReport {
    pub index: String,
    pub unit: String,
    pub as_of: NaiveDate,
    #[serde(with = "rust_decimal::serde::str")]
    pub cutoff_index_rate: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub nominal_net_monetary_position: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub restated_net_monetary_position: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub net_monetary_gain_loss: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub nominal_net_income: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub restated_operating_profit: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub real_comprehensive_profit: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub nominal_equity_base: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub restated_equity_baseline: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub capital_maintenance_gap: Decimal,
    pub silent_capital_erosion: bool,
}

/// Combined Balance Sheet and Income Statement financial report with optional v0.2 analytics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinancialStatements {
    pub as_of: Option<NaiveDate>,
    pub mode: QueryMode,
    pub balance_sheet: BTreeMap<String, UnitBalanceSheet>,
    pub income_statement: BTreeMap<String, UnitIncomeStatement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_center_report: Option<Vec<CostCenterReport>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inflation_report: Option<InflationReport>,
    pub is_balanced: bool,
}

/// Bi-temporal execution and reporting engine over a verified `CheckedProgram`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ledger {
    program: CheckedProgram,
}

impl Ledger {
    /// Creates a new ledger engine from a statically verified program.
    pub fn new(program: CheckedProgram) -> Self {
        Self { program }
    }

    /// Returns a reference to the underlying checked program.
    pub fn program(&self) -> &CheckedProgram {
        &self.program
    }

    /// Returns the maximum effective or recorded date present in the ledger, if any.
    pub fn max_date(&self) -> Option<NaiveDate> {
        self.program
            .entries
            .iter()
            .flat_map(|e| [e.effective, e.recorded])
            .max()
    }

    /// Looks up the index rate on `date` using exact match or deterministic linear interpolation.
    /// Returns `QaydError::IndexOutOfRange` when `date` falls outside observed bounds.
    pub fn lookup_index(&self, index: &str, date: NaiveDate) -> Result<Decimal, QaydError> {
        let info = self
            .program
            .indexes
            .get(index)
            .ok_or_else(|| QaydError::UndefinedIndex {
                index: index.to_string(),
                span: None,
            })?;

        if let Some(&exact) = info.rates.get(&date) {
            return Ok(exact);
        }

        let earlier = info.rates.range(..=date).next_back();
        let later = info.rates.range(date..).next();
        let (Some((d1, r1)), Some((d2, r2))) = (earlier, later) else {
            return Err(QaydError::IndexOutOfRange {
                index: index.to_string(),
                date,
            });
        };

        let elapsed = Decimal::from((date - *d1).num_days());
        let span_days = Decimal::from((*d2 - *d1).num_days());
        Ok(*r1 + ((*r2 - *r1) * elapsed) / span_days)
    }

    /// Computes the per-unit Trial Balance as of `as_of` (defaults to `max_date`) under `mode`.
    pub fn trial_balance(&self, as_of: Option<NaiveDate>, mode: QueryMode) -> TrialBalance {
        let resolved_as_of = as_of.or_else(|| self.max_date());
        let totals = self.accumulate(resolved_as_of, mode, false);

        let mut by_unit = BTreeMap::new();
        for (unit_name, unit_info) in &self.program.units {
            let precision = unit_info.precision;
            let mut accounts = Vec::new();
            let mut total_debits = Decimal::ZERO;
            let mut total_credits = Decimal::ZERO;

            for acc_info in self.program.accounts.values() {
                let include = match acc_info.kind {
                    AccountKind::Stock | AccountKind::Flow => {
                        acc_info.unit.as_deref() == Some(unit_name.as_str())
                    }
                    AccountKind::Clearing => {
                        totals.contains_key(&(unit_name.clone(), acc_info.path.clone()))
                    }
                };
                if !include {
                    continue;
                }

                let (raw_dr, raw_cr) = totals
                    .get(&(unit_name.clone(), acc_info.path.clone()))
                    .copied()
                    .unwrap_or((Decimal::ZERO, Decimal::ZERO));
                let debit_total = with_min_scale(raw_dr, precision);
                let credit_total = with_min_scale(raw_cr, precision);
                let net_balance = compute_net(acc_info.normal_side, debit_total, credit_total);

                total_debits += debit_total;
                total_credits += credit_total;

                accounts.push(AccountBalance {
                    account: acc_info.path.clone(),
                    kind: acc_info.kind,
                    unit: unit_name.clone(),
                    normal_side: acc_info.normal_side,
                    debit_total,
                    credit_total,
                    net_balance: with_min_scale(net_balance, precision),
                });
            }

            let total_debits = with_min_scale(total_debits, precision);
            let total_credits = with_min_scale(total_credits, precision);
            let is_balanced = total_debits == total_credits;

            by_unit.insert(
                unit_name.clone(),
                UnitTrialBalance {
                    unit: unit_name.clone(),
                    precision,
                    accounts,
                    total_debits,
                    total_credits,
                    is_balanced,
                },
            );
        }

        let is_balanced = by_unit.values().all(|u| u.is_balanced);
        TrialBalance {
            as_of: resolved_as_of,
            mode,
            by_unit,
            is_balanced,
        }
    }

    /// Computes Balance Sheet and Income Statement reports as of `as_of` under `mode`.
    pub fn financial_statements(
        &self,
        as_of: Option<NaiveDate>,
        mode: QueryMode,
    ) -> FinancialStatements {
        self.financial_statements_with_options(as_of, mode, ReportOptions::default())
            .expect("default financial statement options never fail")
    }

    /// Computes financial statements with optional cost-center breakdown and CPP inflation audit.
    pub fn financial_statements_with_options(
        &self,
        as_of: Option<NaiveDate>,
        mode: QueryMode,
        options: ReportOptions<'_>,
    ) -> Result<FinancialStatements, QaydError> {
        let resolved_as_of = as_of.or_else(|| self.max_date());
        let tb = self.trial_balance(resolved_as_of, mode);
        let pre_close_totals = self.accumulate(resolved_as_of, mode, true);

        let mut balance_sheet = BTreeMap::new();
        let mut income_statement = BTreeMap::new();

        for (unit_name, unit_tb) in &tb.by_unit {
            let precision = unit_tb.precision;

            let mut stock_accounts = Vec::new();
            let mut clearing_accounts = Vec::new();
            let mut total_debit_normal_net = Decimal::ZERO;
            let mut total_credit_normal_net = Decimal::ZERO;
            let mut clearing_net_debit = Decimal::ZERO;

            for acc in &unit_tb.accounts {
                match acc.kind {
                    AccountKind::Stock => {
                        match acc.normal_side {
                            Some(Side::Debit) => total_debit_normal_net += acc.net_balance,
                            Some(Side::Credit) => total_credit_normal_net += acc.net_balance,
                            None => {}
                        }
                        stock_accounts.push(acc.clone());
                    }
                    AccountKind::Clearing => {
                        clearing_net_debit += acc.debit_total - acc.credit_total;
                        clearing_accounts.push(acc.clone());
                    }
                    AccountKind::Flow => {}
                }
            }

            balance_sheet.insert(
                unit_name.clone(),
                UnitBalanceSheet {
                    unit: unit_name.clone(),
                    precision,
                    stock_accounts,
                    clearing_accounts,
                    total_debit_normal_net: with_min_scale(total_debit_normal_net, precision),
                    total_credit_normal_net: with_min_scale(total_credit_normal_net, precision),
                    clearing_net_debit: with_min_scale(clearing_net_debit, precision),
                },
            );

            let mut flow_accounts = Vec::new();
            let mut total_revenue = Decimal::ZERO;
            let mut total_expenses = Decimal::ZERO;

            for acc_info in self.program.accounts.values() {
                if acc_info.kind != AccountKind::Flow
                    || acc_info.unit.as_deref() != Some(unit_name.as_str())
                {
                    continue;
                }

                let (raw_dr, raw_cr) = pre_close_totals
                    .get(&(unit_name.clone(), acc_info.path.clone()))
                    .copied()
                    .unwrap_or((Decimal::ZERO, Decimal::ZERO));
                let debit_total = with_min_scale(raw_dr, precision);
                let credit_total = with_min_scale(raw_cr, precision);
                let net_balance = with_min_scale(
                    compute_net(acc_info.normal_side, debit_total, credit_total),
                    precision,
                );

                match acc_info.normal_side {
                    Some(Side::Credit) => total_revenue += net_balance,
                    Some(Side::Debit) => total_expenses += net_balance,
                    None => {}
                }

                flow_accounts.push(AccountBalance {
                    account: acc_info.path.clone(),
                    kind: acc_info.kind,
                    unit: unit_name.clone(),
                    normal_side: acc_info.normal_side,
                    debit_total,
                    credit_total,
                    net_balance,
                });
            }

            let total_revenue = with_min_scale(total_revenue, precision);
            let total_expenses = with_min_scale(total_expenses, precision);
            let net_income = with_min_scale(total_revenue - total_expenses, precision);

            income_statement.insert(
                unit_name.clone(),
                UnitIncomeStatement {
                    unit: unit_name.clone(),
                    precision,
                    flow_accounts,
                    total_revenue,
                    total_expenses,
                    net_income,
                },
            );
        }

        let cost_center_report = if options.by_cost_center {
            Some(self.compute_cost_center_report(resolved_as_of, mode))
        } else {
            None
        };

        let inflation_report = if let Some(index_name) = options.inflation_index {
            Some(self.compute_inflation_report(resolved_as_of, mode, index_name)?)
        } else {
            None
        };

        Ok(FinancialStatements {
            as_of: resolved_as_of,
            mode,
            balance_sheet,
            income_statement,
            cost_center_report,
            inflation_report,
            is_balanced: tb.is_balanced,
        })
    }

    fn active_period_flow_postings(
        &self,
        as_of: Option<NaiveDate>,
        mode: QueryMode,
    ) -> Vec<(NaiveDate, &CheckedPosting)> {
        let last_prior_close_epoch = self
            .program
            .entries
            .iter()
            .filter(|e| e.kind == EntryKind::PeriodClose && entry_included(e, as_of, mode, true))
            .filter_map(|e| e.closed_epoch)
            .max();

        let mut postings = Vec::new();
        for entry in &self.program.entries {
            if !matches!(entry.kind, EntryKind::Transaction | EntryKind::Adjustment) {
                continue;
            }
            if !entry_included(entry, as_of, mode, true) {
                continue;
            }
            if last_prior_close_epoch.is_some_and(|ep| entry.effective <= ep) {
                continue;
            }
            for p in &entry.postings {
                if self
                    .program
                    .accounts
                    .get(&p.account)
                    .is_some_and(|a| a.kind == AccountKind::Flow)
                {
                    postings.push((entry.effective, p));
                }
            }
        }
        postings
    }

    fn compute_cost_center_report(
        &self,
        as_of: Option<NaiveDate>,
        mode: QueryMode,
    ) -> Vec<CostCenterReport> {
        let mut grouped: BTreeMap<(String, String), (Decimal, Decimal)> = BTreeMap::new();

        for (_, p) in self.active_period_flow_postings(as_of, mode) {
            let Some(acc_info) = self.program.accounts.get(&p.account) else {
                continue;
            };
            let cc = p
                .cost_center
                .clone()
                .unwrap_or_else(|| "Unallocated".to_string());
            let slot = grouped
                .entry((p.unit.clone(), cc))
                .or_insert((Decimal::ZERO, Decimal::ZERO));
            match (acc_info.normal_side, p.side) {
                (Some(Side::Credit), Side::Credit) => slot.0 += p.amount,
                (Some(Side::Credit), Side::Debit) => slot.0 -= p.amount,
                (Some(Side::Debit), Side::Debit) => slot.1 += p.amount,
                (Some(Side::Debit), Side::Credit) => slot.1 -= p.amount,
                (None, _) => {}
            }
        }

        grouped
            .into_iter()
            .map(|((unit, cost_center), (raw_rev, raw_exp))| {
                let precision = self
                    .program
                    .units
                    .get(&unit)
                    .map(|u| u.precision)
                    .unwrap_or(0);
                let revenues = with_min_scale(raw_rev, precision);
                let expenses = with_min_scale(raw_exp, precision);
                let net_income = with_min_scale(revenues - expenses, precision);
                CostCenterReport {
                    unit,
                    cost_center,
                    revenues,
                    expenses,
                    net_income,
                }
            })
            .collect()
    }

    fn compute_inflation_report(
        &self,
        as_of: Option<NaiveDate>,
        mode: QueryMode,
        index_name: &str,
    ) -> Result<InflationReport, QaydError> {
        let index_info =
            self.program
                .indexes
                .get(index_name)
                .ok_or_else(|| QaydError::UndefinedIndex {
                    index: index_name.to_string(),
                    span: None,
                })?;
        let unit = index_info.unit.clone();
        let precision = self
            .program
            .units
            .get(&unit)
            .map(|u| u.precision)
            .unwrap_or(2);

        let cutoff = as_of
            .or_else(|| index_info.rates.keys().next_back().copied())
            .ok_or_else(|| QaydError::IndexOutOfRange {
                index: index_name.to_string(),
                date: NaiveDate::from_ymd_opt(1970, 1, 1).expect("valid epoch"),
            })?;
        let i_t = self.lookup_index(index_name, cutoff)?;

        let mut nominal_net_monetary_position = Decimal::ZERO;
        let mut restated_net_monetary_position = Decimal::ZERO;
        let mut nominal_equity_base = Decimal::ZERO;
        let mut restated_equity_baseline = Decimal::ZERO;

        for entry in &self.program.entries {
            if !matches!(entry.kind, EntryKind::Transaction | EntryKind::Adjustment) {
                continue;
            }
            if !entry_included(entry, Some(cutoff), mode, false) {
                continue;
            }

            for p in &entry.postings {
                if p.unit != unit {
                    continue;
                }
                let Some(acc) = self.program.accounts.get(&p.account) else {
                    continue;
                };
                if acc.kind != AccountKind::Stock {
                    continue;
                }

                match acc.monetary_class {
                    Some(MonetaryClass::Monetary) => {
                        let i_d = self.lookup_index(index_name, entry.effective)?;
                        let m = match p.side {
                            Side::Debit => p.amount,
                            Side::Credit => -p.amount,
                        };
                        nominal_net_monetary_position += m;
                        restated_net_monetary_position += restate_amount(m, i_t, i_d);
                    }
                    Some(MonetaryClass::NonMonetary) if acc.normal_side == Some(Side::Credit) => {
                        let i_d = self.lookup_index(index_name, entry.effective)?;
                        let eq_delta = match p.side {
                            Side::Credit => p.amount,
                            Side::Debit => -p.amount,
                        };
                        nominal_equity_base += eq_delta;
                        restated_equity_baseline += restate_amount(eq_delta, i_t, i_d);
                    }
                    _ => {}
                }
            }
        }

        let mut nominal_net_income = Decimal::ZERO;
        let mut restated_operating_profit = Decimal::ZERO;

        for (eff_date, p) in self.active_period_flow_postings(Some(cutoff), mode) {
            if p.unit != unit {
                continue;
            }
            let i_d = self.lookup_index(index_name, eff_date)?;
            let flow_delta = match p.side {
                Side::Credit => p.amount,
                Side::Debit => -p.amount,
            };
            nominal_net_income += flow_delta;
            restated_operating_profit += restate_amount(flow_delta, i_t, i_d);
        }

        let net_monetary_gain_loss = nominal_net_monetary_position - restated_net_monetary_position;
        let real_comprehensive_profit = restated_operating_profit + net_monetary_gain_loss;
        let capital_maintenance_gap = restated_equity_baseline - nominal_equity_base;

        let nominal_net_income_r = round_unit(nominal_net_income, precision);
        let real_comprehensive_profit_r = round_unit(real_comprehensive_profit, precision);
        let silent_capital_erosion =
            nominal_net_income_r > Decimal::ZERO && real_comprehensive_profit_r < Decimal::ZERO;

        Ok(InflationReport {
            index: index_name.to_string(),
            unit,
            as_of: cutoff,
            cutoff_index_rate: round_unit(i_t, precision),
            nominal_net_monetary_position: round_unit(nominal_net_monetary_position, precision),
            restated_net_monetary_position: round_unit(restated_net_monetary_position, precision),
            net_monetary_gain_loss: round_unit(net_monetary_gain_loss, precision),
            nominal_net_income: nominal_net_income_r,
            restated_operating_profit: round_unit(restated_operating_profit, precision),
            real_comprehensive_profit: real_comprehensive_profit_r,
            nominal_equity_base: round_unit(nominal_equity_base, precision),
            restated_equity_baseline: round_unit(restated_equity_baseline, precision),
            capital_maintenance_gap: round_unit(capital_maintenance_gap, precision),
            silent_capital_erosion,
        })
    }

    fn accumulate(
        &self,
        as_of: Option<NaiveDate>,
        mode: QueryMode,
        exclude_close_on_as_of: bool,
    ) -> BTreeMap<(String, String), (Decimal, Decimal)> {
        let mut totals: BTreeMap<(String, String), (Decimal, Decimal)> = BTreeMap::new();

        for entry in &self.program.entries {
            if !entry_included(entry, as_of, mode, exclude_close_on_as_of) {
                continue;
            }
            for p in &entry.postings {
                let slot = totals
                    .entry((p.unit.clone(), p.account.clone()))
                    .or_insert((Decimal::ZERO, Decimal::ZERO));
                match p.side {
                    Side::Debit => slot.0 += p.amount,
                    Side::Credit => slot.1 += p.amount,
                }
            }
        }

        totals
    }
}

fn restate_amount(amount: Decimal, i_t: Decimal, i_d: Decimal) -> Decimal {
    amount
        .checked_mul(i_t)
        .map(|product| product / i_d)
        .unwrap_or_else(|| amount * (i_t / i_d))
}

fn round_unit(value: Decimal, precision: u32) -> Decimal {
    with_min_scale(
        value.round_dp_with_strategy(precision, RoundingStrategy::MidpointNearestEven),
        precision,
    )
}

fn entry_included(
    entry: &LedgerEntry,
    as_of: Option<NaiveDate>,
    mode: QueryMode,
    exclude_close_on_as_of: bool,
) -> bool {
    let Some(cutoff) = as_of else {
        return true;
    };
    let entry_date = match mode {
        QueryMode::AsReported => entry.recorded,
        QueryMode::AsRestated => entry.effective,
    };
    if entry_date > cutoff {
        return false;
    }
    if exclude_close_on_as_of {
        if entry.kind == EntryKind::PeriodClose && entry_date == cutoff {
            return false;
        }
        if entry.kind == EntryKind::AdjustmentClose
            && mode == QueryMode::AsRestated
            && entry.closed_epoch.is_some_and(|ep| ep >= cutoff)
        {
            return false;
        }
    }
    true
}

fn compute_net(normal_side: Option<Side>, debit: Decimal, credit: Decimal) -> Decimal {
    match normal_side {
        Some(Side::Credit) => credit - debit,
        Some(Side::Debit) | None => debit - credit,
    }
}
