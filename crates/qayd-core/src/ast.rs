use crate::span::{Span, Spanned};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Root AST node representing a complete Qayd source file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Program {
    pub statements: Vec<Statement>,
}

/// Top-level statement in a Qayd program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Statement {
    UnitDecl(UnitDecl),
    AccountDecl(AccountDecl),
    CostCenterDecl(CostCenterDecl),
    IndexDecl(IndexDecl),
    IndexRate(IndexRateStmt),
    Transaction(TxStmt),
    Adjust(TxStmt),
    Close(CloseStmt),
}

/// Unit declaration: `unit USD : currency(2);`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitDecl {
    pub name: Spanned<String>,
    pub kind: UnitKind,
    pub precision: Spanned<i64>,
    pub span: Span,
}

/// Kind of quantitative unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UnitKind {
    Currency,
    Commodity,
}

impl fmt::Display for UnitKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Currency => write!(f, "currency"),
            Self::Commodity => write!(f, "commodity"),
        }
    }
}

/// Cost center declaration: `cost_center Bakery;`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CostCenterDecl {
    pub name: Spanned<String>,
    pub span: Span,
}

/// Inflation index declaration: `index CPI for USD;`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexDecl {
    pub name: Spanned<String>,
    pub unit: Spanned<String>,
    pub span: Span,
}

/// Inflation index observation: `index_rate CPI 2026-01-01 100.00;`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexRateStmt {
    pub index: Spanned<String>,
    pub date: Spanned<String>,
    pub raw_rate: String,
    pub rate_span: Span,
    pub span: Span,
}

/// Optional account constraint or monetary classification modifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountModifier {
    NonNegative,
    Monetary,
    NonMonetary,
}

impl fmt::Display for AccountModifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonNegative => write!(f, "non_negative"),
            Self::Monetary => write!(f, "monetary"),
            Self::NonMonetary => write!(f, "non_monetary"),
        }
    }
}

/// Account declaration: `account Asset:Cash_USD : Stock<USD> normal debit monetary non_negative;`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountDecl {
    pub path: Spanned<String>,
    pub account_type: AccountType,
    pub span: Span,
}

/// Account classification type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccountType {
    Stock {
        unit: Spanned<String>,
        normal: Side,
        modifiers: Vec<Spanned<AccountModifier>>,
    },
    Flow {
        unit: Spanned<String>,
        normal: Side,
        modifiers: Vec<Spanned<AccountModifier>>,
    },
    Clearing,
}

/// Bookkeeping entry side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Debit,
    Credit,
}

impl fmt::Display for Side {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Debit => write!(f, "debit"),
            Self::Credit => write!(f, "credit"),
        }
    }
}

/// Transaction or retroactive adjustment block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TxStmt {
    pub description: Spanned<String>,
    pub effective: Spanned<String>,
    pub recorded: Spanned<String>,
    pub postings: Vec<Posting>,
    pub span: Span,
}

/// Individual posting line inside a `tx` or `adjust` block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Posting {
    Direct {
        side: Side,
        account: Spanned<String>,
        amount: Amount,
        cost_center: Option<Spanned<String>>,
        span: Span,
    },
    Exchange {
        from: Amount,
        to: Amount,
        via: Spanned<String>,
        span: Span,
    },
}

/// Literal quantity paired with its declared unit identifier.
/// `raw_value` preserves any leading minus sign and exact fractional digits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Amount {
    pub raw_value: String,
    pub value_span: Span,
    pub unit: Spanned<String>,
    pub span: Span,
}

/// Period close statement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloseStmt {
    pub effective: Spanned<String>,
    pub recorded: Spanned<String>,
    pub targets: Vec<Spanned<String>>,
    pub span: Span,
}
