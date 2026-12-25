export const PRESETS = [
  {
    id: 'inflation_costing',
    titleKey: 'preset_inflation_costing',
    defaults: {
      asOf: '',
      mode: 'restated',
      byCostCenter: true,
      inflationIndex: 'CPI',
      tab: 'statements',
    },
    code: `// Qayd v0.2 Showcase: Non-negative constraints, Cost Centers, and CPP Inflation Accounting

unit USD : currency(2);

cost_center Bakery;
cost_center Packaging;

index CPI for USD;
index_rate CPI 2026-01-01 100.00;
index_rate CPI 2026-01-31 110.00;

// Cash is monetary (loses purchasing power during inflation) and strictly non-negative.
account Asset:Cash_USD     : Stock<USD> normal debit  monetary non_negative;
// Equity capital is non-monetary (sets the purchasing-power maintenance baseline).
account Equity:Capital_USD : Stock<USD> normal credit non_monetary;

account Revenue:Sales_USD    : Flow<USD> normal credit;
account Expense:Supplies_USD : Flow<USD> normal debit;
account Expense:Rent_USD     : Flow<USD> normal debit;

// 2026-01-01 (CPI = 100.00): Capital injection
tx "Initial capital injection" effective 2026-01-01 recorded 2026-01-01 {
    debit  Asset:Cash_USD     10000.00 USD;
    credit Equity:Capital_USD 10000.00 USD;
}

// 2026-01-16 (CPI = 105.00 via exact linear interpolation): Departmental sales
tx "Mid-month departmental sales" effective 2026-01-16 recorded 2026-01-16 {
    debit  Asset:Cash_USD    1050.00 USD;
    credit Revenue:Sales_USD  630.00 USD @Bakery;
    credit Revenue:Sales_USD  420.00 USD @Packaging;
}

// 2026-01-31 (CPI = 110.00): Allocated packaging supplies + unallocated rent
// Result: +800.00 nominal net income, -1050.00 monetary loss, -200.00 real comprehensive profit
// (silent capital erosion = true, capital maintenance gap = 1000.00 USD).
tx "Month-end operating expenses" effective 2026-01-31 recorded 2026-01-31 {
    debit  Expense:Supplies_USD 150.00 USD @Packaging;
    debit  Expense:Rent_USD     100.00 USD;
    credit Asset:Cash_USD       250.00 USD;
}
`,
  },
  {
    id: 'multicurrency_bitemporal',
    titleKey: 'preset_multicurrency_bitemporal',
    defaults: {
      asOf: '2026-01-31',
      mode: 'reported',
      byCostCenter: false,
      inflationIndex: '',
      tab: 'statements',
    },
    code: `// Qayd v0.1 Demo: Multi-currency, commodity, period close, and retroactive adjustment

unit USD : currency(2);
unit EUR : currency(2);
unit SYP : currency(0);
unit KG  : commodity(3);

// Balance Sheet (Stock) accounts
account Asset:Cash_USD     : Stock<USD> normal debit;
account Asset:Cash_EUR     : Stock<EUR> normal debit;
account Asset:Cash_SYP     : Stock<SYP> normal debit;
account Asset:Inventory_KG : Stock<KG>  normal debit;

account Equity:Capital_USD  : Stock<USD> normal credit;
account Equity:Capital_SYP  : Stock<SYP> normal credit;
account Equity:Retained_USD : Stock<USD> normal credit;
account Equity:Retained_EUR : Stock<EUR> normal credit;

// Income Statement (Flow) accounts
account Revenue:Sales_USD : Flow<USD> normal credit;
account Revenue:Sales_EUR : Flow<EUR> normal credit;
account Expense:COGS_USD  : Flow<USD> normal debit;
account Expense:Rent_USD  : Flow<USD> normal debit;

// Selinger trading / clearing accounts
account Trading:FX        : Clearing;
account Trading:Inventory : Clearing;

// January 2026 operating activity
tx "Initial capital injection" effective 2026-01-01 recorded 2026-01-01 {
    debit  Asset:Cash_USD     10000.00 USD;
    credit Equity:Capital_USD 10000.00 USD;
    debit  Asset:Cash_SYP     5000000  SYP;
    credit Equity:Capital_SYP 5000000  SYP;
}

tx "Purchase coffee beans inventory" effective 2026-01-05 recorded 2026-01-05 {
    debit    Asset:Inventory_KG 125.500 KG;
    credit   Asset:Cash_USD     2510.00 USD;
    exchange 2510.00 USD -> 125.500 KG via Trading:Inventory;
}

tx "Convert USD to EUR" effective 2026-01-10 recorded 2026-01-10 {
    debit    Asset:Cash_EUR 900.00  EUR;
    credit   Asset:Cash_USD 1000.00 USD;
    exchange 1000.00 USD -> 900.00 EUR via Trading:FX;
}

tx "January wholesale sales" effective 2026-01-20 recorded 2026-01-20 {
    debit  Asset:Cash_USD    4000.00 USD;
    credit Revenue:Sales_USD 4000.00 USD;
    debit  Asset:Cash_EUR    500.00  EUR;
    credit Revenue:Sales_EUR 500.00  EUR;
}

tx "January rent expense" effective 2026-01-28 recorded 2026-01-28 {
    debit  Expense:Rent_USD 1200.00 USD;
    credit Asset:Cash_USD   1200.00 USD;
}

// Close January 2026, sweeping Flow<USD> and Flow<EUR> into Retained Earnings
close period 2026-01-31 recorded 2026-01-31 into Equity:Retained_USD, Equity:Retained_EUR;

// Retroactive adjustment recorded in February but effective in closed January period
adjust "Accrued January COGS adjustment" effective 2026-01-31 recorded 2026-02-05 {
    debit  Expense:COGS_USD 300.00 USD;
    credit Asset:Cash_USD   300.00 USD;
}

// Open February 2026 operating activity
tx "February retail sales" effective 2026-02-10 recorded 2026-02-10 {
    debit  Asset:Cash_USD    1500.00 USD;
    credit Revenue:Sales_USD 1500.00 USD;
}
`,
  },
  {
    id: 'err_negative_cash',
    titleKey: 'preset_err_negative_cash',
    defaults: {
      asOf: '',
      mode: 'restated',
      byCostCenter: true,
      inflationIndex: '',
      tab: 'statements',
    },
    code: `// Error Demo: Temporal non_negative Violation
// Even though Cash ends positive on Jan 10 (+300.00 USD), Qayd rejects the
// intermediate -200.00 USD overdraft on Jan 05 at compile time.

unit USD : currency(2);

account Asset:Cash_USD     : Stock<USD> normal debit non_negative;
account Equity:Capital_USD : Stock<USD> normal credit;
account Expense:Operations : Flow<USD>  normal debit;

tx "Opening capital" effective 2026-01-01 recorded 2026-01-01 {
    debit  Asset:Cash_USD     1000.00 USD;
    credit Equity:Capital_USD 1000.00 USD;
}

// Spend 1200.00 USD when only 1000.00 USD is available -> NegativeBalanceViolation
tx "Premature supplier payout" effective 2026-01-05 recorded 2026-01-05 {
    debit  Expense:Operations 1200.00 USD;
    credit Asset:Cash_USD     1200.00 USD;
}

// Later deposit MUST NOT mask the earlier negative balance on Jan 05
tx "Customer deposit" effective 2026-01-10 recorded 2026-01-10 {
    debit  Asset:Cash_USD     500.00 USD;
    credit Equity:Capital_USD 500.00 USD;
}
`,
  },
  {
    id: 'err_unbalanced_mismatch',
    titleKey: 'preset_err_unbalanced_mismatch',
    defaults: {
      asOf: '',
      mode: 'restated',
      byCostCenter: true,
      inflationIndex: '',
      tab: 'statements',
    },
    code: `// Error Demo: Unbalanced Entry & Currency Dimension Mismatch

unit USD : currency(2);
unit EUR : currency(2);

account Asset:Cash_USD     : Stock<USD> normal debit;
account Asset:Cash_EUR     : Stock<EUR> normal debit;
account Equity:Capital_USD : Stock<USD> normal credit;

// Error 1: UnbalancedTransaction (debit 100.00 != credit 99.99)
tx "Rounding drift" effective 2026-01-02 recorded 2026-01-02 {
    debit  Asset:Cash_USD     100.00 USD;
    credit Equity:Capital_USD  99.99 USD;
}

// Error 2: DimensionMismatch (EUR posted directly to Stock<USD> account)
tx "Wrong currency account" effective 2026-01-03 recorded 2026-01-03 {
    debit  Asset:Cash_USD 50.00 EUR;
    credit Asset:Cash_EUR 50.00 EUR;
}
`,
  },
];

export const STARTER_EXAMPLE = `// Qayd Starter Ledger: 3 simple transactions
// Net Income = 1500.00 USD | Cash = 6500.00 USD

unit USD : currency(2);

account Asset:Cash     : Stock<USD> normal debit non_negative;
account Equity:Capital : Stock<USD> normal credit;
account Revenue:Sales  : Flow<USD>  normal credit;
account Expense:Rent   : Flow<USD>  normal debit;

tx "Initial Capital"
    effective 2026-01-01
    recorded  2026-01-01 {
        debit  Asset:Cash     5000.00 USD;
        credit Equity:Capital 5000.00 USD;
}

tx "January Rent"
    effective 2026-01-05
    recorded  2026-01-05 {
        debit  Expense:Rent 1000.00 USD;
        credit Asset:Cash   1000.00 USD;
}

tx "First Sales"
    effective 2026-01-10
    recorded  2026-01-10 {
        debit  Asset:Cash    2500.00 USD;
        credit Revenue:Sales 2500.00 USD;
}
`;
