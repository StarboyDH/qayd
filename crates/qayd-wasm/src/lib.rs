#![forbid(unsafe_code)]

use chrono::NaiveDate;
use qayd_core::{
    compile, evaluate, FinancialStatements, ProgramStats, QaydError, QueryMode, ReportOptions,
    TrialBalance,
};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

/// Serializable options passed to `run_qayd_with_options`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunOptions {
    pub as_of: Option<String>,
    pub mode: Option<String>,
    #[serde(default)]
    pub by_cost_center: bool,
    pub inflation_index: Option<String>,
}

/// Serializable response returned by `check_qayd`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CheckResponse {
    Ok { ok: bool, stats: ProgramStats },
    Err { ok: bool, errors: Vec<QaydError> },
}

/// Serializable response returned by `run_qayd` and `run_qayd_with_options`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RunResponse {
    Ok {
        ok: bool,
        stats: ProgramStats,
        trial_balance: TrialBalance,
        financial_statements: Box<FinancialStatements>,
    },
    Err {
        ok: bool,
        errors: Vec<QaydError>,
    },
    InputErr {
        ok: bool,
        error: String,
    },
}

/// Pure Rust implementation backing `check_qayd`.
pub fn check_qayd_impl(source: &str) -> CheckResponse {
    match compile(source) {
        Ok(program) => CheckResponse::Ok {
            ok: true,
            stats: program.stats,
        },
        Err(errors) => CheckResponse::Err { ok: false, errors },
    }
}

/// Pure Rust implementation backing `run_qayd` (v0.1 signature preserved).
pub fn run_qayd_impl(source: &str, as_of: Option<String>, mode: Option<String>) -> RunResponse {
    run_qayd_with_options_impl(
        source,
        RunOptions {
            as_of,
            mode,
            by_cost_center: false,
            inflation_index: None,
        },
    )
}

/// Pure Rust implementation backing `run_qayd_with_options`.
pub fn run_qayd_with_options_impl(source: &str, options: RunOptions) -> RunResponse {
    let parsed_as_of = match options.as_of.as_deref() {
        Some(raw) if !raw.is_empty() => match NaiveDate::parse_from_str(raw, "%Y-%m-%d") {
            Ok(d) => Some(d),
            Err(_) => {
                return RunResponse::InputErr {
                    ok: false,
                    error: format!("invalid as_of date `{raw}` (expected YYYY-MM-DD)"),
                };
            }
        },
        _ => None,
    };

    let parsed_mode = match options.mode.as_deref() {
        None | Some("") | Some("reported") => QueryMode::AsReported,
        Some("restated") => QueryMode::AsRestated,
        Some(other) => {
            return RunResponse::InputErr {
                ok: false,
                error: format!("invalid mode `{other}` (expected `reported` or `restated`)"),
            };
        }
    };

    let inflation_index = options.inflation_index.as_deref().filter(|s| !s.is_empty());

    match compile(source) {
        Ok(program) => {
            let stats = program.stats;
            let ledger = evaluate(&program);
            let trial_balance = ledger.trial_balance(parsed_as_of, parsed_mode);
            let report_opts = ReportOptions {
                by_cost_center: options.by_cost_center,
                inflation_index,
            };
            match ledger.financial_statements_with_options(parsed_as_of, parsed_mode, report_opts) {
                Ok(financial_statements) => RunResponse::Ok {
                    ok: true,
                    stats,
                    trial_balance,
                    financial_statements: Box::new(financial_statements),
                },
                Err(err) => RunResponse::Err {
                    ok: false,
                    errors: vec![err],
                },
            }
        }
        Err(errors) => RunResponse::Err { ok: false, errors },
    }
}

fn to_js_value<T: Serialize>(value: &T) -> JsValue {
    let serializer = serde_wasm_bindgen::Serializer::json_compatible();
    value
        .serialize(&serializer)
        .unwrap_or_else(|err| JsValue::from_str(&format!("serialization error: {err}")))
}

/// Lexes, parses, and type-checks Qayd source text, returning `{ ok, stats | errors }`.
#[wasm_bindgen]
pub fn check_qayd(source: &str) -> JsValue {
    to_js_value(&check_qayd_impl(source))
}

/// Compiles and evaluates Qayd source text, returning Trial Balance and Financial Statements JSON.
#[wasm_bindgen]
pub fn run_qayd(source: &str, as_of: Option<String>, mode: Option<String>) -> JsValue {
    to_js_value(&run_qayd_impl(source, as_of, mode))
}

/// Compiles and evaluates Qayd source text with v0.2 options (`as_of`, `mode`, `by_cost_center`, `inflation_index`).
#[wasm_bindgen]
pub fn run_qayd_with_options(source: &str, options: JsValue) -> JsValue {
    let parsed_opts = if options.is_undefined() || options.is_null() {
        RunOptions::default()
    } else {
        match serde_wasm_bindgen::from_value::<RunOptions>(options) {
            Ok(opts) => opts,
            Err(err) => {
                return to_js_value(&RunResponse::InputErr {
                    ok: false,
                    error: format!("invalid options: {err}"),
                });
            }
        }
    };
    to_js_value(&run_qayd_with_options_impl(source, parsed_opts))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_check_ok_and_err() {
        let ok = check_qayd_impl("unit USD : currency(2);");
        assert!(matches!(ok, CheckResponse::Ok { ok: true, stats } if stats.units == 1));

        let err = check_qayd_impl("unit USD : currency(9);");
        assert!(matches!(err, CheckResponse::Err { ok: false, errors } if !errors.is_empty()));
    }

    #[test]
    fn wasm_run_demo_and_invalid_args() {
        let demo = include_str!("../../../examples/demo.qyd");
        let resp = run_qayd_impl(demo, Some("2026-01-31".into()), Some("restated".into()));
        assert!(matches!(
            resp,
            RunResponse::Ok {
                ok: true,
                ref trial_balance,
                ..
            } if trial_balance.is_balanced
        ));

        let bad_date = run_qayd_impl(demo, Some("not-a-date".into()), None);
        assert!(matches!(bad_date, RunResponse::InputErr { ok: false, .. }));

        let bad_mode = run_qayd_impl(demo, None, Some("bogus".into()));
        assert!(matches!(bad_mode, RunResponse::InputErr { ok: false, .. }));
    }

    #[test]
    fn test_v02_ok_wasm_options() {
        let src = include_str!("../../../examples/inflation_and_costing.qyd");
        let resp = run_qayd_with_options_impl(
            src,
            RunOptions {
                as_of: Some("2026-01-31".into()),
                mode: Some("restated".into()),
                by_cost_center: true,
                inflation_index: Some("CPI".into()),
            },
        );
        let json = serde_json::to_value(&resp).expect("serialize response");
        assert_eq!(json["ok"], true);
        assert!(json["financial_statements"]["cost_center_report"].is_array());
        assert_eq!(
            json["financial_statements"]["inflation_report"]["silent_capital_erosion"],
            true
        );
        assert_eq!(
            json["financial_statements"]["inflation_report"]["nominal_net_income"],
            "800.00"
        );
        assert_eq!(
            json["financial_statements"]["inflation_report"]["real_comprehensive_profit"],
            "-200.00"
        );
    }
}
