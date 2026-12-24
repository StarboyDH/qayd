use crate::ast::{
    AccountDecl, AccountModifier, AccountType, Amount, CloseStmt, CostCenterDecl, IndexDecl,
    IndexRateStmt, Posting, Program, Side, Statement, TxStmt, UnitDecl, UnitKind,
};
use crate::error::QaydError;
use crate::span::{Span, Spanned};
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

/// Monetary vs. non-monetary classification for Constant Purchasing Power (CPP) accounting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MonetaryClass {
    Monetary,
    NonMonetary,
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
    pub non_negative: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monetary_class: Option<MonetaryClass>,
    pub span: Span,
}

/// Type-checked inflation index declaration and dated observations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexInfo {
    pub name: String,
    pub unit: String,
    pub rates: BTreeMap<NaiveDate, Decimal>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_center: Option<String>,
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
    pub cost_centers: usize,
    pub indexes: usize,
    pub transactions: usize,
    pub adjustments: usize,
    pub closes: usize,
}

/// Result of compiling and statically verifying a Qayd program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckedProgram {
    pub units: BTreeMap<String, UnitInfo>,
    pub accounts: BTreeMap<String, AccountInfo>,
    pub cost_centers: BTreeMap<String, Span>,
    pub indexes: BTreeMap<String, IndexInfo>,
    pub entries: Vec<LedgerEntry>,
    pub last_closed_epoch: Option<NaiveDate>,
    pub stats: ProgramStats,
}

/// Runs all static linear, dimensional, precision, temporal, and bi-temporal checks over an AST.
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

type FlowKey = (String, Option<String>);
type NonZeroFlowByUnit = BTreeMap<String, Vec<(FlowKey, Decimal)>>;

struct Checker {
    units: BTreeMap<String, UnitInfo>,
    accounts: BTreeMap<String, AccountInfo>,
    cost_centers: BTreeMap<String, Span>,
    indexes: BTreeMap<String, IndexInfo>,
    index_rate_spans: BTreeMap<(String, NaiveDate), Span>,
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
            cost_centers: BTreeMap::new(),
            indexes: BTreeMap::new(),
            index_rate_spans: BTreeMap::new(),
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
                Statement::CostCenterDecl(decl) => self.check_cost_center_decl(decl),
                Statement::IndexDecl(decl) => self.check_index_decl(decl),
                Statement::IndexRate(stmt) => self.check_index_rate_stmt(stmt),
                Statement::Transaction(tx) => self.check_tx_stmt(tx, false),
                Statement::Adjust(adj) => self.check_tx_stmt(adj, true),
                Statement::Close(close) => self.check_close_stmt(close),
            }
        }

        // Verify chronological non-negative balance invariants after all entries and closes.
        self.check_non_negative_constraints();

        self.stats.units = self.units.len();
        self.stats.accounts = self.accounts.len();
        self.stats.cost_centers = self.cost_centers.len();
        self.stats.indexes = self.indexes.len();

        if self.errors.is_empty() {
            Ok(CheckedProgram {
                units: std::mem::take(&mut self.units),
                accounts: std::mem::take(&mut self.accounts),
                cost_centers: std::mem::take(&mut self.cost_centers),
                indexes: std::mem::take(&mut self.indexes),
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

    fn check_cost_center_decl(&mut self, decl: &CostCenterDecl) {
        if let Some(&prev_span) = self.cost_centers.get(&decl.name.value) {
            self.errors.push(QaydError::DuplicateCostCenter {
                name: decl.name.value.clone(),
                span: decl.name.span,
                previous_span: prev_span,
            });
            return;
        }

        self.cost_centers.insert(decl.name.value.clone(), decl.span);
    }

    fn check_index_decl(&mut self, decl: &IndexDecl) {
        if let Some(prev) = self.indexes.get(&decl.name.value) {
            self.errors.push(QaydError::DuplicateIndex {
                index: decl.name.value.clone(),
                span: decl.name.span,
                previous_span: prev.span,
            });
            return;
        }

        if !self.units.contains_key(&decl.unit.value) {
            self.errors.push(QaydError::UndefinedUnit {
                unit: decl.unit.value.clone(),
                span: decl.unit.span,
            });
            return;
        }

        self.indexes.insert(
            decl.name.value.clone(),
            IndexInfo {
                name: decl.name.value.clone(),
                unit: decl.unit.value.clone(),
                rates: BTreeMap::new(),
                span: decl.span,
            },
        );
    }

    fn check_index_rate_stmt(&mut self, stmt: &IndexRateStmt) {
        let index_exists = self.indexes.contains_key(&stmt.index.value);
        if !index_exists {
            self.errors.push(QaydError::UndefinedIndex {
                index: stmt.index.value.clone(),
                span: Some(stmt.index.span),
            });
        }

        let date = self.validate_date(&stmt.date.value, stmt.date.span);

        let rate = match Decimal::from_str(&stmt.raw_rate) {
            Ok(val) if val > Decimal::ZERO => Some(val),
            Ok(_) => {
                self.errors.push(QaydError::NonPositiveIndexRate {
                    index: stmt.index.value.clone(),
                    rate: stmt.raw_rate.clone(),
                    span: stmt.rate_span,
                });
                None
            }
            Err(_) => {
                self.errors.push(QaydError::ParseError {
                    message: format!("invalid index rate literal `{}`", stmt.raw_rate),
                    span: stmt.rate_span,
                });
                None
            }
        };

        if !index_exists {
            return;
        }
        let (Some(d), Some(r)) = (date, rate) else {
            return;
        };

        let key = (stmt.index.value.clone(), d);
        if let Some(&prev_span) = self.index_rate_spans.get(&key) {
            self.errors.push(QaydError::DuplicateIndexRate {
                index: stmt.index.value.clone(),
                date: d,
                span: stmt.date.span,
                previous_span: prev_span,
            });
            return;
        }

        if let Some(info) = self.indexes.get_mut(&stmt.index.value) {
            info.rates.insert(d, r);
            self.index_rate_spans.insert(key, stmt.span);
        }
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

        let (kind, unit, normal_side, non_negative, monetary_class) = match &decl.account_type {
            AccountType::Stock {
                unit,
                normal,
                modifiers,
            } => {
                if !self.units.contains_key(&unit.value) {
                    self.errors.push(QaydError::UndefinedUnit {
                        unit: unit.value.clone(),
                        span: unit.span,
                    });
                    return;
                }
                let Some((non_neg, mon_class)) =
                    self.validate_stock_modifiers(&decl.path.value, modifiers)
                else {
                    return;
                };
                (
                    AccountKind::Stock,
                    Some(unit.value.clone()),
                    Some(*normal),
                    non_neg,
                    mon_class,
                )
            }
            AccountType::Flow {
                unit,
                normal,
                modifiers,
            } => {
                let mut had_error = false;
                if !self.units.contains_key(&unit.value) {
                    self.errors.push(QaydError::UndefinedUnit {
                        unit: unit.value.clone(),
                        span: unit.span,
                    });
                    had_error = true;
                }
                for m in modifiers {
                    self.errors.push(QaydError::InvalidAccountModifier {
                        account: decl.path.value.clone(),
                        modifier: m.value.to_string(),
                        span: m.span,
                    });
                    had_error = true;
                }
                if had_error {
                    return;
                }
                (
                    AccountKind::Flow,
                    Some(unit.value.clone()),
                    Some(*normal),
                    false,
                    None,
                )
            }
            AccountType::Clearing => (AccountKind::Clearing, None, None, false, None),
        };

        self.accounts.insert(
            decl.path.value.clone(),
            AccountInfo {
                path: decl.path.value.clone(),
                kind,
                unit,
                normal_side,
                non_negative,
                monetary_class,
                span: decl.span,
            },
        );
    }

    fn validate_stock_modifiers(
        &mut self,
        account: &str,
        modifiers: &[Spanned<AccountModifier>],
    ) -> Option<(bool, Option<MonetaryClass>)> {
        let mut seen_non_neg: Option<Span> = None;
        let mut seen_monetary: Option<Span> = None;
        let mut seen_non_monetary: Option<Span> = None;
        let mut had_error = false;

        for m in modifiers {
            match m.value {
                AccountModifier::NonNegative => {
                    if let Some(prev) = seen_non_neg {
                        self.errors.push(QaydError::DuplicateAccountModifier {
                            account: account.to_string(),
                            modifier: m.value.to_string(),
                            span: m.span,
                            previous_span: Box::new(prev),
                        });
                        had_error = true;
                    } else {
                        seen_non_neg = Some(m.span);
                    }
                }
                AccountModifier::Monetary => {
                    if let Some(prev) = seen_monetary {
                        self.errors.push(QaydError::DuplicateAccountModifier {
                            account: account.to_string(),
                            modifier: m.value.to_string(),
                            span: m.span,
                            previous_span: Box::new(prev),
                        });
                        had_error = true;
                    } else if seen_non_monetary.is_some() {
                        self.errors.push(QaydError::ConflictingAccountModifiers {
                            account: account.to_string(),
                            span: m.span,
                        });
                        had_error = true;
                    } else {
                        seen_monetary = Some(m.span);
                    }
                }
                AccountModifier::NonMonetary => {
                    if let Some(prev) = seen_non_monetary {
                        self.errors.push(QaydError::DuplicateAccountModifier {
                            account: account.to_string(),
                            modifier: m.value.to_string(),
                            span: m.span,
                            previous_span: Box::new(prev),
                        });
                        had_error = true;
                    } else if seen_monetary.is_some() {
                        self.errors.push(QaydError::ConflictingAccountModifiers {
                            account: account.to_string(),
                            span: m.span,
                        });
                        had_error = true;
                    } else {
                        seen_non_monetary = Some(m.span);
                    }
                }
            }
        }

        if had_error {
            return None;
        }

        let monetary_class = if seen_monetary.is_some() {
            Some(MonetaryClass::Monetary)
        } else if seen_non_monetary.is_some() {
            Some(MonetaryClass::NonMonetary)
        } else {
            None
        };
        Some((seen_non_neg.is_some(), monetary_class))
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
                    cost_center,
                    span,
                } => {
                    let validated_amount = self.validate_amount(amount);
                    let account_info = self.accounts.get(&account.value).cloned();

                    let resolved_cc = if let Some(cc) = cost_center {
                        if self.cost_centers.contains_key(&cc.value) {
                            Some(cc.value.clone())
                        } else {
                            self.errors.push(QaydError::UndefinedCostCenter {
                                name: cc.value.clone(),
                                span: cc.span,
                            });
                            had_posting_error = true;
                            None
                        }
                    } else {
                        None
                    };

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
                        cost_center: resolved_cc,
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
                            cost_center: None,
                            span: *span,
                        });
                        checked_postings.push(CheckedPosting {
                            side: Side::Credit,
                            account: via.value.clone(),
                            unit: t.unit,
                            amount: t.value,
                            cost_center: None,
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
                    let flow_net_debit = self.collect_flow_net_debit(&checked_postings);
                    let non_zero_by_unit = self.group_non_zero_flow_by_unit(flow_net_debit);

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

    fn collect_flow_net_debit(&self, postings: &[CheckedPosting]) -> BTreeMap<FlowKey, Decimal> {
        let mut flow_net_debit: BTreeMap<FlowKey, Decimal> = BTreeMap::new();
        for p in postings {
            if let Some(acc) = self.accounts.get(&p.account) {
                if acc.kind == AccountKind::Flow {
                    let bal = flow_net_debit
                        .entry((p.account.clone(), p.cost_center.clone()))
                        .or_insert(Decimal::ZERO);
                    match p.side {
                        Side::Debit => *bal += p.amount,
                        Side::Credit => *bal -= p.amount,
                    }
                }
            }
        }
        flow_net_debit
    }

    fn group_non_zero_flow_by_unit(
        &self,
        flow_net_debit: BTreeMap<FlowKey, Decimal>,
    ) -> NonZeroFlowByUnit {
        let mut non_zero_by_unit: NonZeroFlowByUnit = BTreeMap::new();
        for (key, net_debit) in flow_net_debit {
            if net_debit != Decimal::ZERO {
                if let Some(unit) = self.accounts.get(&key.0).and_then(|a| a.unit.clone()) {
                    non_zero_by_unit
                        .entry(unit)
                        .or_default()
                        .push((key, net_debit));
                }
            }
        }
        non_zero_by_unit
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

        // Compute net debit balance for every (Flow account, cost center) as of d_eff.
        let mut flow_net_debit: BTreeMap<FlowKey, Decimal> = BTreeMap::new();
        for entry in &self.entries {
            if entry.effective <= d_eff {
                for p in &entry.postings {
                    if let Some(acc) = self.accounts.get(&p.account) {
                        if acc.kind == AccountKind::Flow {
                            let bal = flow_net_debit
                                .entry((p.account.clone(), p.cost_center.clone()))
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

        let non_zero_by_unit = self.group_non_zero_flow_by_unit(flow_net_debit);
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
        non_zero_by_unit: NonZeroFlowByUnit,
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
            for ((flow_acc, cost_center), net_debit) in accounts {
                if net_debit > Decimal::ZERO {
                    let amt = with_min_scale(net_debit, precision);
                    closing_postings.push(CheckedPosting {
                        side: Side::Credit,
                        account: flow_acc,
                        unit: unit.clone(),
                        amount: amt,
                        cost_center,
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
                        cost_center,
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
                    cost_center: None,
                    span,
                });
            } else if closing_diff < Decimal::ZERO {
                closing_postings.push(CheckedPosting {
                    side: Side::Debit,
                    account: target_account.clone(),
                    unit,
                    amount: with_min_scale(-closing_diff, precision),
                    cost_center: None,
                    span,
                });
            }
        }

        (closing_postings, had_missing_target)
    }

    fn check_non_negative_constraints(&mut self) {
        let mut violations = Vec::new();

        for acc in self.accounts.values() {
            if acc.kind != AccountKind::Stock || !acc.non_negative {
                continue;
            }
            let precision = acc
                .unit
                .as_deref()
                .and_then(|u| self.units.get(u))
                .map(|u| u.precision)
                .unwrap_or(0);

            let mut by_date: BTreeMap<NaiveDate, Vec<&CheckedPosting>> = BTreeMap::new();
            for entry in &self.entries {
                for p in &entry.postings {
                    if p.account == acc.path {
                        by_date.entry(entry.effective).or_default().push(p);
                    }
                }
            }

            let mut running_balance = Decimal::ZERO;
            for (date, postings) in by_date {
                let mut offending_span = postings[0].span;
                let mut saw_reduction = false;

                for p in postings {
                    let delta =
                        match (acc.normal_side, p.side) {
                            (Some(Side::Credit), Side::Credit)
                            | (Some(Side::Debit), Side::Debit) => p.amount,
                            (Some(Side::Credit), Side::Debit)
                            | (Some(Side::Debit), Side::Credit) => -p.amount,
                            (None, Side::Debit) => p.amount,
                            (None, Side::Credit) => -p.amount,
                        };
                    if delta < Decimal::ZERO {
                        offending_span = p.span;
                        saw_reduction = true;
                    } else if !saw_reduction {
                        offending_span = p.span;
                    }
                    running_balance += delta;
                }

                if running_balance < Decimal::ZERO {
                    violations.push(QaydError::NegativeBalanceViolation {
                        account: acc.path.clone(),
                        date,
                        balance: with_min_scale(running_balance, precision),
                        span: offending_span,
                    });
                    break;
                }
            }
        }

        self.errors.extend(violations);
    }
}

fn count_fractional_digits(raw: &str) -> u32 {
    match raw.split_once('.') {
        Some((_, frac)) => frac.len() as u32,
        None => 0,
    }
}
