use chrono::NaiveDate;
use clap::{Parser, Subcommand, ValueEnum};
use qayd_core::{
    compile, evaluate, AccountBalance, FinancialStatements, QaydError, QueryMode, ReportOptions,
    TrialBalance,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, Parser)]
#[command(
    name = "qayd",
    version,
    about = "Qayd v0.2 accounting compiler and bi-temporal ledger CLI"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Lex, parse, and statically type-check a Qayd (.qyd) file
    Check {
        /// Path to the .qyd source file
        file: PathBuf,
    },
    /// Compute and print the multi-unit Trial Balance
    TrialBalance {
        /// Path to the .qyd source file
        file: PathBuf,
        /// Bi-temporal cutoff date (YYYY-MM-DD); defaults to max date in program
        #[arg(long = "as-of")]
        as_of: Option<String>,
        /// Bi-temporal query mode
        #[arg(long, value_enum, default_value_t = ModeArg::Reported)]
        mode: ModeArg,
        /// Output format
        #[arg(long, value_enum, default_value_t = FormatArg::Table)]
        format: FormatArg,
    },
    /// Generate Balance Sheet and Income Statement financial reports
    Report {
        /// Path to the .qyd source file
        file: PathBuf,
        /// Bi-temporal cutoff date (YYYY-MM-DD); defaults to max date in program
        #[arg(long = "as-of")]
        as_of: Option<String>,
        /// Bi-temporal query mode
        #[arg(long, value_enum, default_value_t = ModeArg::Reported)]
        mode: ModeArg,
        /// Output format
        #[arg(long, value_enum, default_value_t = FormatArg::Table)]
        format: FormatArg,
        /// Include active-period Income Statement breakdown by cost center
        #[arg(long = "by-cost-center")]
        by_cost_center: bool,
        /// Run Constant Purchasing Power (CPP) inflation audit using the named index
        #[arg(long = "inflation-index")]
        inflation_index: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ModeArg {
    Reported,
    Restated,
}

impl From<ModeArg> for QueryMode {
    fn from(value: ModeArg) -> Self {
        match value {
            ModeArg::Reported => Self::AsReported,
            ModeArg::Restated => Self::AsRestated,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum FormatArg {
    Table,
    Json,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(()) => ExitCode::from(1),
    }
}

fn run(cli: Cli) -> Result<(), ()> {
    match cli.command {
        Commands::Check { file } => {
            let source = read_source(&file)?;
            match compile(&source) {
                Ok(program) => {
                    let s = program.stats;
                    println!(
                        "OK {} ({} units, {} accounts, {} cost centers, {} indexes, {} transactions, {} adjustments, {} closes)",
                        file.display(),
                        s.units,
                        s.accounts,
                        s.cost_centers,
                        s.indexes,
                        s.transactions,
                        s.adjustments,
                        s.closes
                    );
                    Ok(())
                }
                Err(errors) => {
                    print_diagnostics(&file, &source, &errors);
                    Err(())
                }
            }
        }
        Commands::TrialBalance {
            file,
            as_of,
            mode,
            format,
        } => {
            let source = read_source(&file)?;
            let parsed_date = parse_as_of(as_of.as_deref())?;
            match compile(&source) {
                Ok(program) => {
                    let ledger = evaluate(&program);
                    let tb = ledger.trial_balance(parsed_date, mode.into());
                    match format {
                        FormatArg::Table => print_trial_balance_table(&tb),
                        FormatArg::Json => print_json(&tb)?,
                    }
                    Ok(())
                }
                Err(errors) => {
                    print_diagnostics(&file, &source, &errors);
                    Err(())
                }
            }
        }
        Commands::Report {
            file,
            as_of,
            mode,
            format,
            by_cost_center,
            inflation_index,
        } => {
            let source = read_source(&file)?;
            let parsed_date = parse_as_of(as_of.as_deref())?;
            match compile(&source) {
                Ok(program) => {
                    let ledger = evaluate(&program);
                    let options = ReportOptions {
                        by_cost_center,
                        inflation_index: inflation_index.as_deref(),
                    };
                    match ledger.financial_statements_with_options(
                        parsed_date,
                        mode.into(),
                        options,
                    ) {
                        Ok(fs_report) => {
                            match format {
                                FormatArg::Table => print_financial_statements_table(&fs_report),
                                FormatArg::Json => print_json(&fs_report)?,
                            }
                            Ok(())
                        }
                        Err(err) => {
                            print_diagnostics(&file, &source, &[err]);
                            Err(())
                        }
                    }
                }
                Err(errors) => {
                    print_diagnostics(&file, &source, &errors);
                    Err(())
                }
            }
        }
    }
}

fn read_source(path: &Path) -> Result<String, ()> {
    fs::read_to_string(path).map_err(|err| {
        eprintln!("error: failed to read `{}`: {err}", path.display());
    })
}

fn parse_as_of(raw: Option<&str>) -> Result<Option<NaiveDate>, ()> {
    let Some(text) = raw else {
        return Ok(None);
    };
    NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .map(Some)
        .map_err(|_| {
            eprintln!("error: invalid --as-of date `{text}` (expected YYYY-MM-DD)");
        })
}

fn print_json<T: serde::Serialize>(value: &T) -> Result<(), ()> {
    match serde_json::to_string_pretty(value) {
        Ok(json) => {
            println!("{json}");
            Ok(())
        }
        Err(err) => {
            eprintln!("error: failed to serialize JSON output: {err}");
            Err(())
        }
    }
}

fn print_diagnostics(path: &Path, source: &str, errors: &[QaydError]) {
    let lines: Vec<&str> = source.lines().collect();
    for err in errors {
        if let Some(span) = err.span() {
            eprintln!(
                "error[{}]: {} ({}:{}:{})",
                err.kind_name(),
                err,
                path.display(),
                span.start.line,
                span.start.column
            );
            if span.start.line > 0 {
                if let Some(line_text) = lines.get(span.start.line - 1) {
                    let gutter = format!("{}", span.start.line);
                    let pad = " ".repeat(gutter.len());
                    let col_pad = " ".repeat(span.start.column.saturating_sub(1));
                    let caret_len = if span.start.line == span.end.line
                        && span.end.column > span.start.column
                    {
                        span.end.column - span.start.column
                    } else {
                        1
                    };
                    let carets = "^".repeat(caret_len);
                    eprintln!("  {pad} |");
                    eprintln!("  {gutter} | {line_text}");
                    eprintln!("  {pad} | {col_pad}{carets}");
                }
            }
        } else {
            eprintln!("error[{}]: {} ({})", err.kind_name(), err, path.display());
        }
    }
    eprintln!(
        "Compilation failed with {} error{}.",
        errors.len(),
        if errors.len() == 1 { "" } else { "s" }
    );
}

fn mode_label(mode: QueryMode) -> &'static str {
    match mode {
        QueryMode::AsReported => "reported",
        QueryMode::AsRestated => "restated",
    }
}

fn print_trial_balance_table(tb: &TrialBalance) {
    let as_of = tb
        .as_of
        .map(|d| d.to_string())
        .unwrap_or_else(|| "none".to_string());
    println!(
        "Trial Balance (as_of: {as_of}, mode: {}, balanced: {})",
        mode_label(tb.mode),
        tb.is_balanced
    );
    println!();

    for unit_tb in tb.by_unit.values() {
        println!(
            "=== Unit: {} (precision: {}, balanced: {}) ===",
            unit_tb.unit, unit_tb.precision, unit_tb.is_balanced
        );
        println!(
            "{:<26} {:<10} {:>14} {:>14} {:>14}",
            "Account", "Kind", "Debit", "Credit", "Net Balance"
        );
        println!("{}", "-".repeat(82));
        for acc in &unit_tb.accounts {
            print_balance_row(acc);
        }
        println!("{}", "-".repeat(82));
        println!(
            "{:<37} {:>14} {:>14}",
            "TOTAL", unit_tb.total_debits, unit_tb.total_credits
        );
        println!();
    }
}

fn print_financial_statements_table(fs_report: &FinancialStatements) {
    let as_of = fs_report
        .as_of
        .map(|d| d.to_string())
        .unwrap_or_else(|| "none".to_string());
    println!(
        "Financial Statements (as_of: {as_of}, mode: {}, balanced: {})",
        mode_label(fs_report.mode),
        fs_report.is_balanced
    );
    println!();

    println!("--- BALANCE SHEET ---");
    for bs in fs_report.balance_sheet.values() {
        println!("Unit: {}", bs.unit);
        println!(
            "{:<26} {:<10} {:>14} {:>14} {:>14}",
            "Account", "Kind", "Debit", "Credit", "Net Balance"
        );
        println!("{}", "-".repeat(82));
        for acc in &bs.stock_accounts {
            print_balance_row(acc);
        }
        for acc in &bs.clearing_accounts {
            print_balance_row(acc);
        }
        println!(
            "  Stock Debit-Normal Net: {} | Credit-Normal Net: {} | Clearing Net Debit: {}",
            bs.total_debit_normal_net, bs.total_credit_normal_net, bs.clearing_net_debit
        );
        println!();
    }

    println!("--- INCOME STATEMENT ---");
    for is in fs_report.income_statement.values() {
        println!("Unit: {}", is.unit);
        println!(
            "{:<26} {:<10} {:>14} {:>14} {:>14}",
            "Account", "Kind", "Debit", "Credit", "Net Balance"
        );
        println!("{}", "-".repeat(82));
        for acc in &is.flow_accounts {
            print_balance_row(acc);
        }
        println!(
            "  Revenue: {} | Expenses: {} | Net Income: {}",
            is.total_revenue, is.total_expenses, is.net_income
        );
        println!();
    }

    if let Some(centers) = &fs_report.cost_center_report {
        println!("--- COST CENTER INCOME BREAKDOWN ---");
        println!(
            "{:<8} {:<20} {:>14} {:>14} {:>14}",
            "Unit", "Cost Center", "Revenues", "Expenses", "Net Income"
        );
        println!("{}", "-".repeat(74));
        for row in centers {
            println!(
                "{:<8} {:<20} {:>14} {:>14} {:>14}",
                row.unit, row.cost_center, row.revenues, row.expenses, row.net_income
            );
        }
        println!();
    }

    if let Some(inf) = &fs_report.inflation_report {
        println!(
            "--- CPP INFLATION & CAPITAL EROSION AUDIT (Index: {}, Unit: {}, As Of: {}, Rate: {}) ---",
            inf.index, inf.unit, inf.as_of, inf.cutoff_index_rate
        );
        println!(
            "  Nominal Net Monetary Position:  {:>14}",
            inf.nominal_net_monetary_position
        );
        println!(
            "  Restated Net Monetary Position: {:>14}",
            inf.restated_net_monetary_position
        );
        println!(
            "  Net Monetary Gain / (Loss):     {:>14}",
            inf.net_monetary_gain_loss
        );
        println!(
            "  Nominal Net Income:             {:>14}",
            inf.nominal_net_income
        );
        println!(
            "  Restated Operating Profit:      {:>14}",
            inf.restated_operating_profit
        );
        println!(
            "  Real Comprehensive Profit:      {:>14}",
            inf.real_comprehensive_profit
        );
        println!(
            "  Nominal Equity Base:            {:>14}",
            inf.nominal_equity_base
        );
        println!(
            "  Restated Equity Baseline:       {:>14}",
            inf.restated_equity_baseline
        );
        println!(
            "  Capital Maintenance Gap:        {:>14}",
            inf.capital_maintenance_gap
        );
        println!(
            "  Silent Capital Erosion:         {:>14}",
            inf.silent_capital_erosion
        );
        println!();
    }
}

fn print_balance_row(acc: &AccountBalance) {
    println!(
        "{:<26} {:<10} {:>14} {:>14} {:>14}",
        acc.account,
        format!("{:?}", acc.kind).to_lowercase(),
        acc.debit_total,
        acc.credit_total,
        acc.net_balance
    );
}
