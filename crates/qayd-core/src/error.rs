use crate::span::Span;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Structured compile-time or query-time error emitted by Qayd.
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum QaydError {
    #[error("[{span}] lex error: {message}")]
    LexError { message: String, span: Span },

    #[error("[{span}] parse error: {message}")]
    ParseError { message: String, span: Span },

    #[error("[{span}] duplicate unit `{unit}` (previously declared at {previous_span})")]
    DuplicateUnit {
        unit: String,
        span: Span,
        previous_span: Span,
    },

    #[error("[{span}] duplicate account `{account}` (previously declared at {previous_span})")]
    DuplicateAccount {
        account: String,
        span: Span,
        previous_span: Span,
    },

    #[error("[{span}] undefined unit `{unit}`")]
    UndefinedUnit { unit: String, span: Span },

    #[error("[{span}] undefined account `{account}`")]
    UndefinedAccount { account: String, span: Span },

    #[error("[{span}] invalid precision {precision} for unit `{unit}` (must be 0..=8)")]
    InvalidUnitPrecision {
        unit: String,
        precision: i64,
        span: Span,
    },

    #[error("[{span}] precision overflow for `{amount}` in unit `{unit}` (max {max_precision} fractional digits, got {actual_precision})")]
    PrecisionOverflow {
        unit: String,
        max_precision: u32,
        actual_precision: u32,
        amount: String,
        span: Span,
    },

    #[error("[{span}] amount `{amount}` must be strictly positive")]
    NonPositiveAmount { amount: String, span: Span },

    #[error("[{span}] invalid calendar date `{raw}`")]
    InvalidDate { raw: String, span: Span },

    #[error("[{span}] dimension mismatch on account `{account}`: expected unit `{expected_unit}`, got `{actual_unit}`")]
    DimensionMismatch {
        account: String,
        expected_unit: String,
        actual_unit: String,
        span: Span,
    },

    #[error("[{span}] direct posting to Clearing account `{account}` is forbidden; use `exchange` instead")]
    DirectClearingPosting { account: String, span: Span },

    #[error(
        "[{span}] account `{account}` is not declared as Clearing and cannot be used in `exchange`"
    )]
    InvalidClearingAccount { account: String, span: Span },

    #[error("[{span}] cannot exchange unit `{unit}` into itself")]
    SameCurrencyExchange { unit: String, span: Span },

    #[error(
        "[{span}] transaction `{description}` must contain at least 2 postings after desugaring"
    )]
    EmptyTransaction { description: String, span: Span },

    #[error("[{span}] unbalanced transaction for unit `{unit}`: net debit minus credit residual is {difference}")]
    UnbalancedTransaction {
        unit: String,
        #[serde(with = "rust_decimal::serde::str")]
        difference: Decimal,
        span: Span,
    },

    #[error("[{span}] transaction effective date {effective} falls within closed period (closed through {closed_through})")]
    ClosedPeriodViolation {
        effective: NaiveDate,
        closed_through: NaiveDate,
        span: Span,
    },

    #[error("[{span}] adjustment effective date {effective} must fall within a closed period (closed through {closed_through:?})")]
    InvalidAdjustmentPeriod {
        effective: NaiveDate,
        closed_through: Option<NaiveDate>,
        span: Span,
    },

    #[error("[{span}] adjustment recorded date {recorded} must be strictly after closed period {closed_through}")]
    InvalidAdjustmentRecordDate {
        recorded: NaiveDate,
        closed_through: NaiveDate,
        span: Span,
    },

    #[error("[{span}] close period effective date {effective} must be strictly after previously closed period {previous_closed}")]
    InvalidCloseOrder {
        effective: NaiveDate,
        previous_closed: NaiveDate,
        span: Span,
    },

    #[error("[{span}] close period recorded date {recorded} must be on or after effective date {effective}")]
    InvalidCloseRecordDate {
        effective: NaiveDate,
        recorded: NaiveDate,
        span: Span,
    },

    #[error("[{span}] invalid close target `{account}`: {reason}")]
    InvalidCloseTarget {
        account: String,
        reason: String,
        span: Span,
    },

    #[error(
        "[{span}] missing close target for unit `{unit}` with non-zero flow balance {balance}"
    )]
    MissingCloseTargetForUnit {
        unit: String,
        #[serde(with = "rust_decimal::serde::str")]
        balance: Decimal,
        span: Span,
    },

    #[error(
        "[{span}] modifier `{modifier}` is only valid on Stock accounts (invalid on `{account}`)"
    )]
    InvalidAccountModifier {
        account: String,
        modifier: String,
        span: Span,
    },

    #[error("[{span}] duplicate modifier `{modifier}` on account `{account}` (previously specified at {previous_span})")]
    DuplicateAccountModifier {
        account: String,
        modifier: String,
        span: Span,
        previous_span: Box<Span>,
    },

    #[error("[{span}] account `{account}` cannot be declared both `monetary` and `non_monetary`")]
    ConflictingAccountModifiers { account: String, span: Span },

    #[error("[{span}] non_negative constraint violated on account `{account}` on {date}: end-of-day balance is {balance}")]
    NegativeBalanceViolation {
        account: String,
        date: NaiveDate,
        #[serde(with = "rust_decimal::serde::str")]
        balance: Decimal,
        span: Span,
    },

    #[error("[{span}] duplicate cost center `{name}` (previously declared at {previous_span})")]
    DuplicateCostCenter {
        name: String,
        span: Span,
        previous_span: Span,
    },

    #[error("[{span}] undefined cost center `{name}`")]
    UndefinedCostCenter { name: String, span: Span },

    #[error("[{span}] duplicate index `{index}` (previously declared at {previous_span})")]
    DuplicateIndex {
        index: String,
        span: Span,
        previous_span: Span,
    },

    #[error("undefined index `{index}`")]
    UndefinedIndex {
        index: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        span: Option<Span>,
    },

    #[error("[{span}] index rate `{rate}` for `{index}` must be strictly positive")]
    NonPositiveIndexRate {
        index: String,
        rate: String,
        span: Span,
    },

    #[error("[{span}] duplicate index rate for `{index}` on {date} (previously declared at {previous_span})")]
    DuplicateIndexRate {
        index: String,
        date: NaiveDate,
        span: Span,
        previous_span: Span,
    },

    #[error("index `{index}` has no rate covering date {date} (extrapolation is forbidden)")]
    IndexOutOfRange { index: String, date: NaiveDate },
}

impl QaydError {
    /// Returns the source span associated with this error, if applicable.
    pub const fn span(&self) -> Option<Span> {
        match self {
            Self::LexError { span, .. }
            | Self::ParseError { span, .. }
            | Self::DuplicateUnit { span, .. }
            | Self::DuplicateAccount { span, .. }
            | Self::UndefinedUnit { span, .. }
            | Self::UndefinedAccount { span, .. }
            | Self::InvalidUnitPrecision { span, .. }
            | Self::PrecisionOverflow { span, .. }
            | Self::NonPositiveAmount { span, .. }
            | Self::InvalidDate { span, .. }
            | Self::DimensionMismatch { span, .. }
            | Self::DirectClearingPosting { span, .. }
            | Self::InvalidClearingAccount { span, .. }
            | Self::SameCurrencyExchange { span, .. }
            | Self::EmptyTransaction { span, .. }
            | Self::UnbalancedTransaction { span, .. }
            | Self::ClosedPeriodViolation { span, .. }
            | Self::InvalidAdjustmentPeriod { span, .. }
            | Self::InvalidAdjustmentRecordDate { span, .. }
            | Self::InvalidCloseOrder { span, .. }
            | Self::InvalidCloseRecordDate { span, .. }
            | Self::InvalidCloseTarget { span, .. }
            | Self::MissingCloseTargetForUnit { span, .. }
            | Self::InvalidAccountModifier { span, .. }
            | Self::DuplicateAccountModifier { span, .. }
            | Self::ConflictingAccountModifiers { span, .. }
            | Self::NegativeBalanceViolation { span, .. }
            | Self::DuplicateCostCenter { span, .. }
            | Self::UndefinedCostCenter { span, .. }
            | Self::DuplicateIndex { span, .. }
            | Self::NonPositiveIndexRate { span, .. }
            | Self::DuplicateIndexRate { span, .. } => Some(*span),
            Self::UndefinedIndex { span, .. } => *span,
            Self::IndexOutOfRange { .. } => None,
        }
    }

    /// Returns the canonical variant name of this error.
    pub const fn kind_name(&self) -> &'static str {
        match self {
            Self::LexError { .. } => "LexError",
            Self::ParseError { .. } => "ParseError",
            Self::DuplicateUnit { .. } => "DuplicateUnit",
            Self::DuplicateAccount { .. } => "DuplicateAccount",
            Self::UndefinedUnit { .. } => "UndefinedUnit",
            Self::UndefinedAccount { .. } => "UndefinedAccount",
            Self::InvalidUnitPrecision { .. } => "InvalidUnitPrecision",
            Self::PrecisionOverflow { .. } => "PrecisionOverflow",
            Self::NonPositiveAmount { .. } => "NonPositiveAmount",
            Self::InvalidDate { .. } => "InvalidDate",
            Self::DimensionMismatch { .. } => "DimensionMismatch",
            Self::DirectClearingPosting { .. } => "DirectClearingPosting",
            Self::InvalidClearingAccount { .. } => "InvalidClearingAccount",
            Self::SameCurrencyExchange { .. } => "SameCurrencyExchange",
            Self::EmptyTransaction { .. } => "EmptyTransaction",
            Self::UnbalancedTransaction { .. } => "UnbalancedTransaction",
            Self::ClosedPeriodViolation { .. } => "ClosedPeriodViolation",
            Self::InvalidAdjustmentPeriod { .. } => "InvalidAdjustmentPeriod",
            Self::InvalidAdjustmentRecordDate { .. } => "InvalidAdjustmentRecordDate",
            Self::InvalidCloseOrder { .. } => "InvalidCloseOrder",
            Self::InvalidCloseRecordDate { .. } => "InvalidCloseRecordDate",
            Self::InvalidCloseTarget { .. } => "InvalidCloseTarget",
            Self::MissingCloseTargetForUnit { .. } => "MissingCloseTargetForUnit",
            Self::InvalidAccountModifier { .. } => "InvalidAccountModifier",
            Self::DuplicateAccountModifier { .. } => "DuplicateAccountModifier",
            Self::ConflictingAccountModifiers { .. } => "ConflictingAccountModifiers",
            Self::NegativeBalanceViolation { .. } => "NegativeBalanceViolation",
            Self::DuplicateCostCenter { .. } => "DuplicateCostCenter",
            Self::UndefinedCostCenter { .. } => "UndefinedCostCenter",
            Self::DuplicateIndex { .. } => "DuplicateIndex",
            Self::UndefinedIndex { .. } => "UndefinedIndex",
            Self::NonPositiveIndexRate { .. } => "NonPositiveIndexRate",
            Self::DuplicateIndexRate { .. } => "DuplicateIndexRate",
            Self::IndexOutOfRange { .. } => "IndexOutOfRange",
        }
    }
}
