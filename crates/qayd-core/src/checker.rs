use crate::ast::{
    AccountDecl, AccountType, Amount, CloseStmt, Posting, Program, Side, Statement, TxStmt,
    UnitDecl, UnitKind,
};
use crate::error::QaydError;
use crate::span::Span;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::str::FromStr;

/// Classification of a declared account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccountKind {
    Stock,
    Flow,
    Clearing,
}

/// Type-checked metadata for a declared unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitInfo {
    pub name: String,
    pub kind: UnitKind,
    pub precision: u32,
    pub span: Span,
}

/// Type-checked metadata for a declared account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountInfo {
    pub path: String,
    pub kind: AccountKind,
    pub unit: Option<String>,
    pub normal_side: Option<Side>,
    pub span: Span,
}

/// Kind of validated ledger entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    Transaction,
    Adjustment,
    PeriodClose,
    AdjustmentClose,
}

/// Validated, desugared posting ready for execution in the ledger engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckedPosting {
    pub side: Side,
    pub account: String,
    pub unit: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub amount: Decimal,
    pub span: Span,
}

/// Validated ledger entry representing a transaction, adjustment, or generated period close.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub kind: EntryKind,
    pub description: String,
    pub effective: NaiveDate,
    pub recorded: NaiveDate,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed_epoch: Option<NaiveDate>,
    pub postings: Vec<CheckedPosting>,
    pub span: Span,
}

/// Summary statistics for a compiled Qayd program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ProgramStats {
    pub units: usize,
    pub accounts: usize,
    pub transactions: usize,
    pub adjustments: usize,
    pub closes: usize,
}

/// Result of compiling and statically verifying a Qayd program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckedProgram {
    pub units: BTreeMap<String, UnitInfo>,
    pub accounts: BTreeMap<String, AccountInfo>,
    pub entries: Vec<LedgerEntry>,
    pub last_closed_epoch: Option<NaiveDate>,
    pub stats: ProgramStats,
}

/// Runs all static linear, dimensional, precision, and bi-temporal checks over an AST.
pub fn check_program(program: &Program) -> Result<CheckedProgram, Vec<QaydError>> {
    let mut checker = Checker::new();
    checker.run(program)
}

/// Rescales `value` up to at least `target_scale` fractional digits without panicking.
pub(crate) fn with_min_scale(value: Decimal, target_scale: u32) -> Decimal {
    let mut out = value;
    if out.scale() < target_scale {
        let diff = target_scale - out.scale();
        if let Some(factor) = 10_i128.checked_pow(diff) {
            if let Some(scaled) = out.mantissa().checked_mul(factor) {
                if let Ok(res) = Decimal::try_from_i128_with_scale(scaled, target_scale) {
                    out = res;
                }
            }
        }
    }
    out
}

struct ValidatedAmount {
    unit: String,
    value: Decimal,
}

struct Checker {
    units: BTreeMap<String, UnitInfo>,
    accounts: BTreeMap<String, AccountInfo>,
    entries: Vec<LedgerEntry>,
    last_closed_epoch: Option<NaiveDate>,
    closed_epochs: BTreeMap<NaiveDate, BTreeMap<String, String>>,
    stats: ProgramStats,
    errors: Vec<QaydError>,
}

impl Checker {
    fn new() -> Self {
        Self {
            units: BTreeMap::new(),
            accounts: BTreeMap::new(),
            entries: Vec::new(),
            last_closed_epoch: None,
            closed_epochs: BTreeMap::new(),
            stats: ProgramStats::default(),
            errors: Vec::new(),
        }
    }

    fn run(&mut self, program: &Program) -> Result<CheckedProgram, Vec<QaydError>> {
        for stmt in &program.statements {
            match stmt {
                Statement::UnitDecl(decl) => self.check_unit_decl(decl),
                Statement::AccountDecl(decl) => self.check_account_decl(decl),
                Statement::Transaction(tx) => self.check_tx_stmt(tx, false),
                Statement::Adjust(adj) => self.check_tx_stmt(adj, true),
                Statement::Close(close) => self.check_close_stmt(close),
            }
        }

        self.stats.units = self.units.len();
        self.stats.accounts = self.accounts.len();

        if self.errors.is_empty() {
            Ok(CheckedProgram {
                units: std::mem::take(&mut self.units),
                accounts: std::mem::take(&mut self.accounts),
                entries: std::mem::take(&mut self.entries),
                last_closed_epoch: self.last_closed_epoch,
                stats: self.stats,
            })
        } else {
            Err(std::mem::take(&mut self.errors))
        }
    }

    fn check_unit_decl(&mut self, decl: &UnitDecl) {
        if let Some(prev) = self.units.get(&decl.name.value) {
            self.errors.push(QaydError::DuplicateUnit {
                unit: decl.name.value.clone(),
                span: decl.name.span,
                previous_span: prev.span,
            });
            return;
        }

        if !(0..=8).contains(&decl.precision.value) {
            self.errors.push(QaydError::InvalidUnitPrecision {
                unit: decl.name.value.clone(),
                precision: decl.precision.value,
                span: decl.precision.span,
            });
            return;
        }

        let precision = decl.precision.value as u32;
        self.units.insert(
            decl.name.value.clone(),
            UnitInfo {
                name: decl.name.value.clone(),
                kind: decl.kind,
                precision,
                span: decl.span,
            },
        );
    }

    fn check_account_decl(&mut self, decl: &AccountDecl) {
        if let Some(prev) = self.accounts.get(&decl.path.value) {
            self.errors.push(QaydError::DuplicateAccount {
                account: decl.path.value.clone(),
                span: decl.path.span,
                previous_span: prev.span,
            });
            return;
        }

        let (kind, unit, normal_side) = match &decl.account_type {
            AccountType::Stock { unit, normal } => {
                if !self.units.contains_key(&unit.value) {
                    self.errors.push(QaydError::UndefinedUnit {
                        unit: unit.value.clone(),
                        span: unit.span,
                    });
                    return;
                }
                (AccountKind::Stock, Some(unit.value.clone()), Some(*normal))
            }
            AccountType::Flow { unit, normal } => {
                if !self.units.contains_key(&unit.value) {
                    self.errors.push(QaydError::UndefinedUnit {
                        unit: unit.value.clone(),
                        span: unit.span,
                    });
                    return;
                }
                (AccountKind::Flow, Some(unit.value.clone()), Some(*normal))
            }
            AccountType::Clearing => (AccountKind::Clearing, None, None),
        };

        self.accounts.insert(
            decl.path.value.clone(),
            AccountInfo {
                path: decl.path.value.clone(),
                kind,
                unit,
                normal_side,
                span: decl.span,
            },
        );
    }

    fn validate_date(&mut self, raw: &str, span: Span) -> Option<NaiveDate> {
        let bytes = raw.as_bytes();
        let valid_shape = bytes.len() == 10
            && bytes[4] == b'-'
            && bytes[7] == b'-'
            && bytes[0..4].iter().all(u8::is_ascii_digit)
            && bytes[5..7].iter().all(u8::is_ascii_digit)
            && bytes[8..10].iter().all(u8::is_ascii_digit);
        if !valid_shape {
            self.errors.push(QaydError::InvalidDate {
                raw: raw.to_string(),
                span,
            });
            return None;
        }

        let year = raw[0..4].parse::<i32>().ok()?;
        let month = raw[5..7].parse::<u32>().ok()?;
        let day = raw[8..10].parse::<u32>().ok()?;
        match NaiveDate::from_ymd_opt(year, month, day) {
            Some(date) => Some(date),
            None => {
                self.errors.push(QaydError::InvalidDate {
                    raw: raw.to_string(),
                    span,
                });
                None
            }
        }
    }

    fn validate_amount(&mut self, amount: &Amount) -> Option<ValidatedAmount> {
        let Some(unit_info) = self.units.get(&amount.unit.value).cloned() else {
            self.errors.push(QaydError::UndefinedUnit {
                unit: amount.unit.value.clone(),
                span: amount.unit.span,
            });
            return None;
        };

        let Ok(parsed) = Decimal::from_str(&amount.raw_value) else {
            self.errors.push(QaydError::ParseError {
                message: format!("invalid decimal literal `{}`", amount.raw_value),
                span: amount.value_span,
            });
            return None;
        };

        if parsed <= Decimal::ZERO {
            self.errors.push(QaydError::NonPositiveAmount {
                amount: amount.raw_value.clone(),
                span: amount.value_span,
            });
            return None;
        }

        let actual_precision = count_fractional_digits(&amount.raw_value);
        if actual_precision > unit_info.precision {
            self.errors.push(QaydError::PrecisionOverflow {
                unit: unit_info.name,
                max_precision: unit_info.precision,
                actual_precision,
                amount: amount.raw_value.clone(),
                span: amount.value_span,
            });
            return None;
        }

        Some(ValidatedAmount {
            unit: unit_info.name,
            value: with_min_scale(parsed, unit_info.precision),
        })
    }

    fn check_tx_stmt(&mut self, stmt: &TxStmt, is_adjust: bool) {
        let effective = self.validate_date(&stmt.effective.value, stmt.effective.span);
        let recorded = self.validate_date(&stmt.recorded.value, stmt.recorded.span);

        let mut had_error = effective.is_none() || recorded.is_none();

        if let (Some(eff), Some(rec)) = (effective, recorded) {
            if is_adjust {
                match self.last_closed_epoch {
                    None => {
                        self.errors.push(QaydError::InvalidAdjustmentPeriod {
                            effective: eff,
                            closed_through: None,
                            span: stmt.effective.span,
                        });
                        had_error = true;
                    }
                    Some(closed) => {
                        if eff > closed {
                            self.errors.push(QaydError::InvalidAdjustmentPeriod {
                                effective: eff,
                                closed_through: Some(closed),
                                span: stmt.effective.span,
                            });
                            had_error = true;
                        }
                        if rec <= closed {
                            self.errors.push(QaydError::InvalidAdjustmentRecordDate {
                                recorded: rec,
                                closed_through: closed,
                                span: stmt.recorded.span,
                            });
                            had_error = true;
                        }
                    }
                }
            } else if let Some(closed) = self.last_closed_epoch {
                if eff <= closed {
                    self.errors.push(QaydError::ClosedPeriodViolation {
                        effective: eff,
                        closed_through: closed,
                        span: stmt.effective.span,
                    });
                    had_error = true;
                }
            }
        }

        if stmt.postings.is_empty() {
            self.errors.push(QaydError::EmptyTransaction {
                description: stmt.description.value.clone(),
                span: stmt.span,
            });
            return;
        }

        let mut checked_postings = Vec::new();
        let mut had_posting_error = false;

        for posting in &stmt.postings {
            match posting {
                Posting::Direct {
                    side,
                    account,
                    amount,
                    span,
                } => {
                    let validated_amount = self.validate_amount(amount);
                    let account_info = self.accounts.get(&account.value).cloned();

                    let Some(acc) = account_info else {
                        self.errors.push(QaydError::UndefinedAccount {
                            account: account.value.clone(),
                            span: account.span,
                        });
                        had_posting_error = true;
                        continue;
                    };

                    if acc.kind == AccountKind::Clearing {
                        self.errors.push(QaydError::DirectClearingPosting {
                            account: account.value.clone(),
                            span: *span,
                        });
                        had_posting_error = true;
                        continue;
                    }

                    if let Some(expected_unit) = &acc.unit {
                        if self.units.contains_key(&amount.unit.value)
                            && *expected_unit != amount.unit.value
                        {
                            self.errors.push(QaydError::DimensionMismatch {
                                account: account.value.clone(),
                                expected_unit: expected_unit.clone(),
                                actual_unit: amount.unit.value.clone(),
                                span: amount.unit.span,
                            });
                            had_posting_error = true;
                            continue;
                        }
                    }

                    let Some(val) = validated_amount else {
                        had_posting_error = true;
                        continue;
                    };

                    checked_postings.push(CheckedPosting {
                        side: *side,
                        account: acc.path,
                        unit: val.unit,
                        amount: val.value,
                        span: *span,
                    });
                }
                Posting::Exchange {
                    from,
                    to,
                    via,
                    span,
                } => {
                    let validated_from = self.validate_amount(from);
                    let validated_to = self.validate_amount(to);

                    let account_info = self.accounts.get(&via.value).cloned();
                    let clearing_ok = match account_info {
                        None => {
                            self.errors.push(QaydError::UndefinedAccount {
                                account: via.value.clone(),
                                span: via.span,
                            });
                            false
                        }
                        Some(acc) if acc.kind != AccountKind::Clearing => {
                            self.errors.push(QaydError::InvalidClearingAccount {
                                account: via.value.clone(),
                                span: via.span,
                            });
                            false
                        }
                        Some(_) => true,
                    };

                    let same_unit = from.unit.value == to.unit.value
                        && self.units.contains_key(&from.unit.value);
                    if same_unit {
                        self.errors.push(QaydError::SameCurrencyExchange {
                            unit: from.unit.value.clone(),
                            span: *span,
                        });
                    }

                    if let (Some(f), Some(t), true, false) =
                        (validated_from, validated_to, clearing_ok, same_unit)
                    {
                        // Selinger's trading account rule desugaring:
                        // exchange v1 u1 -> v2 u2 via C
                        //   ==> debit C v1 u1; credit C v2 u2;
                        checked_postings.push(CheckedPosting {
                            side: Side::Debit,
                            account: via.value.clone(),
                            unit: f.unit,
                            amount: f.value,
                            span: *span,
                        });
                        checked_postings.push(CheckedPosting {
                            side: Side::Credit,
                            account: via.value.clone(),
                            unit: t.unit,
                            amount: t.value,
                            span: *span,
                        });
                    } else {
                        had_posting_error = true;
                    }
                }
            }
        }

        if had_posting_error {
            had_error = true;
        } else if checked_postings.len() < 2 {
            self.errors.push(QaydError::EmptyTransaction {
                description: stmt.description.value.clone(),
                span: stmt.span,
            });
            had_error = true;
        } else {
            let mut residuals: BTreeMap<String, Decimal> = BTreeMap::new();
            for p in &checked_postings {
                let entry = residuals.entry(p.unit.clone()).or_insert(Decimal::ZERO);
                match p.side {
                    Side::Debit => *entry += p.amount,
                    Side::Credit => *entry -= p.amount,
                }
            }

            for (unit, diff) in residuals {
                if diff != Decimal::ZERO {
                    let precision = self.units.get(&unit).map(|u| u.precision).unwrap_or(0);
                    self.errors.push(QaydError::UnbalancedTransaction {
                        unit,
                        difference: with_min_scale(diff, precision),
                        span: stmt.span,
                    });
                    had_error = true;
                }
            }
        }

        if !had_error {
            if let (Some(eff), Some(rec)) = (effective, recorded) {
                if is_adjust {
                    let mut flow_net_debit: BTreeMap<String, Decimal> = BTreeMap::new();
                    for p in &checked_postings {
                        if let Some(acc) = self.accounts.get(&p.account) {
                            if acc.kind == AccountKind::Flow {
                                let bal = flow_net_debit
                                    .entry(p.account.clone())
                                    .or_insert(Decimal::ZERO);
                                match p.side {
                                    Side::Debit => *bal += p.amount,
                                    Side::Credit => *bal -= p.amount,
                                }
                            }
                        }
                    }

                    let mut non_zero_by_unit: BTreeMap<String, Vec<(String, Decimal)>> =
                        BTreeMap::new();
                    for (acc_path, net_debit) in flow_net_debit {
                        if net_debit != Decimal::ZERO {
                            if let Some(unit) =
                                self.accounts.get(&acc_path).and_then(|a| a.unit.clone())
                            {
                                non_zero_by_unit
                                    .entry(unit)
                                    .or_default()
                                    .push((acc_path, net_debit));
                            }
                        }
                    }

                    let auto_close = if !non_zero_by_unit.is_empty() {
                        if let Some((epoch_date, epoch_targets)) = self
                            .closed_epochs
                            .range(eff..)
                            .next()
                            .map(|(d, t)| (*d, t.clone()))
                        {
                            let (adj_closing_postings, had_missing_target) = self
                                .build_closing_postings(
                                    non_zero_by_unit,
                                    &epoch_targets,
                                    stmt.span,
                                );
                            if had_missing_target {
                                return;
                            }
                            Some((epoch_date, adj_closing_postings))
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                    self.stats.adjustments += 1;
                    self.entries.push(LedgerEntry {
                        kind: EntryKind::Adjustment,
                        description: stmt.description.value.clone(),
                        effective: eff,
                        recorded: rec,
                        closed_epoch: None,
                        postings: checked_postings,
                        span: stmt.span,
                    });
                    if let Some((epoch_date, adj_closing_postings)) = auto_close {
                        self.entries.push(LedgerEntry {
                            kind: EntryKind::AdjustmentClose,
                            description: format!(
                                "Auto-close adjustment: {}",
                                stmt.description.value
                            ),
                            effective: eff,
                            recorded: rec,
                            closed_epoch: Some(epoch_date),
                            postings: adj_closing_postings,
                            span: stmt.span,
                        });
                    }
                } else {
                    self.stats.transactions += 1;
                    self.entries.push(LedgerEntry {
                        kind: EntryKind::Transaction,
                        description: stmt.description.value.clone(),
                        effective: eff,
                        recorded: rec,
                        closed_epoch: None,
                        postings: checked_postings,
                        span: stmt.span,
                    });
                }
            }
        }
    }

    fn check_close_stmt(&mut self, stmt: &CloseStmt) {
        let effective = self.validate_date(&stmt.effective.value, stmt.effective.span);
        let recorded = self.validate_date(&stmt.recorded.value, stmt.recorded.span);

        let mut had_error = effective.is_none() || recorded.is_none();

        if let (Some(eff), Some(rec)) = (effective, recorded) {
            if let Some(prev) = self.last_closed_epoch {
                if eff <= prev {
                    self.errors.push(QaydError::InvalidCloseOrder {
                        effective: eff,
                        previous_closed: prev,
                        span: stmt.effective.span,
                    });
                    had_error = true;
                }
            }
            if rec < eff {
                self.errors.push(QaydError::InvalidCloseRecordDate {
                    effective: eff,
                    recorded: rec,
                    span: stmt.recorded.span,
                });
                had_error = true;
            }
        }

        let mut targets_by_unit: BTreeMap<String, String> = BTreeMap::new();
        for target in &stmt.targets {
            let Some(acc) = self.accounts.get(&target.value).cloned() else {
                self.errors.push(QaydError::UndefinedAccount {
                    account: target.value.clone(),
                    span: target.span,
                });
                had_error = true;
                continue;
            };

            if acc.kind != AccountKind::Stock {
                self.errors.push(QaydError::InvalidCloseTarget {
                    account: target.value.clone(),
                    reason: format!("expected a Stock account, found {:?}", acc.kind),
                    span: target.span,
                });
                had_error = true;
                continue;
            }

            if let Some(unit) = acc.unit {
                if let Some(existing) = targets_by_unit.get(&unit) {
                    self.errors.push(QaydError::InvalidCloseTarget {
                        account: target.value.clone(),
                        reason: format!(
                            "duplicate close target for unit `{unit}` (already closing into `{existing}`)"
                        ),
                        span: target.span,
                    });
                    had_error = true;
                } else {
                    targets_by_unit.insert(unit, acc.path);
                }
            }
        }

        let Some(d_eff) = effective else {
            return;
        };
        let Some(d_rec) = recorded else {
            return;
        };

        // Compute net debit balance for every Flow account as of d_eff.
        let mut flow_net_debit: BTreeMap<String, Decimal> = BTreeMap::new();
        for entry in &self.entries {
            if entry.effective <= d_eff {
                for p in &entry.postings {
                    if let Some(acc) = self.accounts.get(&p.account) {
                        if acc.kind == AccountKind::Flow {
                            let bal = flow_net_debit
                                .entry(p.account.clone())
                                .or_insert(Decimal::ZERO);
                            match p.side {
                                Side::Debit => *bal += p.amount,
                                Side::Credit => *bal -= p.amount,
                            }
                        }
                    }
                }
            }
        }

        let mut non_zero_by_unit: BTreeMap<String, Vec<(String, Decimal)>> = BTreeMap::new();
        for (acc_path, net_debit) in flow_net_debit {
            if net_debit != Decimal::ZERO {
                if let Some(unit) = self.accounts.get(&acc_path).and_then(|a| a.unit.clone()) {
                    non_zero_by_unit
                        .entry(unit)
                        .or_default()
                        .push((acc_path, net_debit));
                }
            }
        }

        let (closing_postings, had_missing_target) =
            self.build_closing_postings(non_zero_by_unit, &targets_by_unit, stmt.span);
        if had_missing_target {
            had_error = true;
        }

        if !had_error {
            self.entries.push(LedgerEntry {
                kind: EntryKind::PeriodClose,
                description: format!("Close period {d_eff}"),
                effective: d_eff,
                recorded: d_rec,
                closed_epoch: Some(d_eff),
                postings: closing_postings,
                span: stmt.span,
            });
            self.closed_epochs.insert(d_eff, targets_by_unit);
            self.last_closed_epoch = Some(d_eff);
            self.stats.closes += 1;
        }
    }

    fn build_closing_postings(
        &mut self,
        non_zero_by_unit: BTreeMap<String, Vec<(String, Decimal)>>,
        targets_by_unit: &BTreeMap<String, String>,
        span: Span,
    ) -> (Vec<CheckedPosting>, bool) {
        let mut closing_postings = Vec::new();
        let mut had_missing_target = false;

        for (unit, accounts) in non_zero_by_unit {
            let precision = self.units.get(&unit).map(|u| u.precision).unwrap_or(0);
            let Some(target_account) = targets_by_unit.get(&unit) else {
                // Net flow balance expressed as credit minus debit (retained earnings impact).
                let net_balance: Decimal = accounts.iter().map(|(_, nd)| -*nd).sum();
                self.errors.push(QaydError::MissingCloseTargetForUnit {
                    unit,
                    balance: with_min_scale(net_balance, precision),
                    span,
                });
                had_missing_target = true;
                continue;
            };

            let mut closing_diff = Decimal::ZERO; // sum(closing debits) - sum(closing credits)
            for (flow_acc, net_debit) in accounts {
                if net_debit > Decimal::ZERO {
                    let amt = with_min_scale(net_debit, precision);
                    closing_postings.push(CheckedPosting {
                        side: Side::Credit,
                        account: flow_acc,
                        unit: unit.clone(),
                        amount: amt,
                        span,
                    });
                    closing_diff -= amt;
                } else {
                    let amt = with_min_scale(-net_debit, precision);
                    closing_postings.push(CheckedPosting {
                        side: Side::Debit,
                        account: flow_acc,
                        unit: unit.clone(),
                        amount: amt,
                        span,
                    });
                    closing_diff += amt;
                }
            }

            if closing_diff > Decimal::ZERO {
                closing_postings.push(CheckedPosting {
                    side: Side::Credit,
                    account: target_account.clone(),
                    unit,
                    amount: with_min_scale(closing_diff, precision),
                    span,
                });
            } else if closing_diff < Decimal::ZERO {
                closing_postings.push(CheckedPosting {
                    side: Side::Debit,
                    account: target_account.clone(),
                    unit,
                    amount: with_min_scale(-closing_diff, precision),
                    span,
                });
            }
        }

        (closing_postings, had_missing_target)
    }
}

fn count_fractional_digits(raw: &str) -> u32 {
    match raw.split_once('.') {
        Some((_, frac)) => frac.len() as u32,
        None => 0,
    }
}
