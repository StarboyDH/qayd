use crate::ast::Side;
use crate::checker::{with_min_scale, AccountKind, CheckedProgram, EntryKind, LedgerEntry};
use chrono::NaiveDate;
use rust_decimal::Decimal;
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

/// Combined Balance Sheet and Income Statement financial report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinancialStatements {
    pub as_of: Option<NaiveDate>,
    pub mode: QueryMode,
    pub balance_sheet: BTreeMap<String, UnitBalanceSheet>,
    pub income_statement: BTreeMap<String, UnitIncomeStatement>,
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

        FinancialStatements {
            as_of: resolved_as_of,
            mode,
            balance_sheet,
            income_statement,
            is_balanced: tb.is_balanced,
        }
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
