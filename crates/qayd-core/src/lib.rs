#![forbid(unsafe_code)]

//! Pure core compiler, static type checker, and bi-temporal ledger engine for Qayd.

pub mod ast;
pub mod checker;
pub mod error;
pub mod ledger;
pub mod lexer;
pub mod parser;
pub mod span;

pub use ast::{
    AccountDecl, AccountModifier, AccountType, Amount, CloseStmt, CostCenterDecl, IndexDecl,
    IndexRateStmt, Posting, Program, Side, Statement, TxStmt, UnitDecl, UnitKind,
};
pub use checker::{
    AccountInfo, AccountKind, CheckedPosting, CheckedProgram, EntryKind, IndexInfo, LedgerEntry,
    MonetaryClass, ProgramStats, UnitInfo,
};
pub use error::QaydError;
pub use ledger::{
    AccountBalance, CostCenterReport, FinancialStatements, InflationReport, Ledger, QueryMode,
    ReportOptions, TrialBalance, UnitBalanceSheet, UnitIncomeStatement, UnitTrialBalance,
};
pub use span::{Position, Span, Spanned};

/// Lexes and parses Qayd source text into an AST.
pub fn parse(source: &str) -> Result<Program, Vec<QaydError>> {
    let tokens = lexer::tokenize(source)?;
    parser::parse_tokens(tokens)
}

/// Lexes, parses, and statically type-checks Qayd source text.
pub fn compile(source: &str) -> Result<CheckedProgram, Vec<QaydError>> {
    let program = parse(source)?;
    checker::check_program(&program)
}

/// Constructs a bi-temporal ledger execution engine from a verified program.
pub fn evaluate(program: &CheckedProgram) -> Ledger {
    Ledger::new(program.clone())
}
