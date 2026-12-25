export const TRANSLATIONS = {
  en: {
    pageTitle: 'Qayd Playground — Statically Typed Accounting Compiler',
    brandName: 'Qayd',
    brandSubtitle: 'Accounting Compiler & Bi-Temporal Ledger',
    versionBadge: 'v0.2',
    presetLabel: 'Preset',
    preset_inflation_costing: 'Silent Capital Erosion & Cost Centers (v0.2)',
    preset_multicurrency_bitemporal: 'Multi-Currency & Bi-Temporal Ledger (v0.1)',
    preset_err_negative_cash: 'Error Demo: Hidden Negative Cash Violation',
    preset_err_unbalanced_mismatch: 'Error Demo: Unbalanced & Currency Mismatch',
    langGroupLabel: 'Interface language',
    copyBtn: 'Copy',
    copiedBtn: 'Copied',
    shareBtn: 'Share',
    sharedBtn: 'Link Copied',
    resetBtn: 'Reset',
    githubLabel: 'GitHub',
    guideBtn: 'Quick Guide',
    guideCloseAria: 'Close quick guide',
    guideCloseBtn: 'Close',
    guideLoadStarterBtn: 'Load Starter Example',
    starterPresetLabel: 'Starter Example (Quick Guide)',
    starterLoadedToast: 'Starter example loaded into editor.',
    copyToast: 'Source code copied to clipboard.',
    copyFailToast: 'Clipboard permission denied. Select and copy manually.',
    shareToast: 'Shareable playground link copied to clipboard.',
    resetToast: 'Reset to preset defaults.',
    editorTitle: 'ledger.qyd',
    editorAriaLabel: 'Qayd source code editor',
    editorHint: 'Tab = 4 spaces',
    cursorPos: 'Ln {line}, Col {col}',
    statusLoading: 'Loading qayd-wasm kernel…',
    statusLoadFailed: 'Failed to load WebAssembly module',
    statusCompiledOk: 'Compiled OK',
    statusFailedOne: 'Compilation Failed (1 error)',
    statusFailedMany: 'Compilation Failed ({count} errors)',
    stat_units: '{n} units',
    stat_accounts: '{n} accounts',
    stat_cost_centers: '{n} cost centers',
    stat_indexes: '{n} indexes',
    stat_transactions: '{n} tx',
    stat_adjustments: '{n} adj',
    stat_closes: '{n} closes',
    asOfLabel: 'As-Of',
    clearDate: 'Clear',
    clearDateAria: 'Clear as-of cutoff date',
    modeLabel: 'Mode',
    modeReported: 'As Reported',
    modeRestated: 'As Restated',
    costCentersToggle: 'Cost Centers',
    inflationIndexLabel: 'Index',
    indexNone: 'None',
    outputTabsLabel: 'Ledger output views',
    tabTrialBalance: 'Trial Balance',
    tabStatements: 'Financial Statements',
    tabCostCenters: 'Cost Centers',
    tabInflation: 'Inflation Audit (CPP)',
    erosionDotTitle: 'Silent capital erosion detected',
    errorHeadingOne: '1 Compiler / Evaluation Error',
    errorHeadingMany: '{count} Compiler / Evaluation Errors',
    errorSubheading: 'Click any diagnostic with a line badge to jump directly to the source location.',
    lineColBadge: 'Line {line}, Col {col}',
    noLocationBadge: 'Query error',
    jumpHint: 'Jump to line',
    colAccount: 'Account',
    colTypeNormal: 'Type / Normal',
    colDebits: 'Debits',
    colCredits: 'Credits',
    colNetBalance: 'Net Balance',
    colTotal: 'Total',
    colCostCenter: 'Cost Center',
    colUnit: 'Unit',
    colRevenues: 'Revenues',
    colExpenses: 'Expenses',
    colNetIncome: 'Net Income',
    unitLabel: 'Unit {unit}',
    precisionMeta: 'Precision {precision}',
    balancedBadge: 'Balanced',
    unbalancedBadge: 'Unbalanced',
    kind_stock: 'Stock',
    kind_flow: 'Flow',
    kind_clearing: 'Clearing',
    normal_debit: 'debit',
    normal_credit: 'credit',
    balanceSheetHeading: 'Balance Sheet',
    balanceSheetSub: 'Stock & Clearing accounts',
    incomeStatementHeading: 'Income Statement',
    incomeStatementSub: 'Active-period Flow accounts',
    asOfMeta: 'As of {date}',
    latestDateLabel: 'latest',
    stockDebitNet: 'Debit-Normal Net',
    stockCreditNet: 'Credit-Normal Net',
    clearingNetDebit: 'Clearing Net Debit',
    unallocatedLabel: 'Unallocated',
    reconciledLabel: 'Reconciled with Income Statement Net Income ({value} {unit})',
    reconciliationMismatch: 'Variance vs Income Statement ({value} {unit})',
    costCenterDisabledTitle: 'Cost center breakdown is paused',
    costCenterDisabledBody: 'Enable the Cost Centers toggle above to group active-period Flow accounts by @CostCenter tag.',
    enableCostCentersBtn: 'Enable Cost Centers',
    costCenterEmptyTitle: 'No active-period Flow postings',
    costCenterEmptyBody: 'Post transactions touching Flow accounts (optionally tagged with @Department) to inspect cost-center profitability.',
    inflationEmptyTitle: 'No inflation index selected',
    inflationEmptyBody: 'Choose a declared index from the Index dropdown above to run a Constant Purchasing Power (CPP) audit and detect silent capital erosion.',
    inflationSelectFirstBtn: 'Audit with {index}',
    inflationLoadPresetBtn: 'Load v0.2 Erosion Preset',
    erosionAlertTitle: 'Silent Capital Erosion Detected',
    erosionAlertBody: 'Nominal Net Income is positive ({nominal} {unit}), but after accounting for {nmgl} {unit} in Net Monetary Gain/Loss, Real Comprehensive Profit is negative ({real} {unit}). Purchasing power is eroding despite reported profit.',
    capitalPreservedTitle: 'Capital Preserved',
    capitalPreservedBody: 'Real Comprehensive Profit ({real} {unit}) shows no silent erosion relative to reported Nominal Net Income ({nominal} {unit}) at index rate {rate}.',
    cppMetaLine: 'Index: {index} · Unit: {unit} · As of: {date} · Cutoff Rate: {rate}',
    metricNominalMonetary: 'Nominal Net Monetary Position',
    metricRestatedMonetary: 'Restated Net Monetary Position',
    metricNmgl: 'Net Monetary Gain / (Loss)',
    metricNominalIncome: 'Nominal Net Income',
    metricRestatedProfit: 'Restated Operating Profit',
    metricRealProfit: 'Real Comprehensive Profit',
    metricNominalEquity: 'Nominal Equity Base',
    metricRestatedEquity: 'Restated Equity Baseline',
    metricCapitalGap: 'Capital Maintenance Gap',
    wasmInitErrBody: 'Could not initialize ./pkg/qayd_wasm_bg.wasm. Serve playground/ over HTTP (not file://) and verify the WASM bundle exists.',
    footerKernel: 'Running client-side via qayd-wasm v0.2.0 — zero backend, zero floating-point.',
    footerAuthor: 'Oscar Dahbar',
    footerLicense: 'MIT License',
    emptyLedgerHint: 'Start writing a Qayd ledger on the left or choose a preset from the toolbar.',
    noUnitRows: 'No accounts in this section.',
  },
  ar: {
    pageTitle: 'ساحة تجربة قيد — مترجم محاسبي ذو أنماط ساكنة',
    brandName: 'قيد',
    brandSubtitle: 'مترجم محاسبي ودفتر أستاذ ثنائي الزمن',
    versionBadge: 'v0.2',
    presetLabel: 'النموذج',
    preset_inflation_costing: 'تآكل رأس المال الصامت ومراكز التكلفة (v0.2)',
    preset_multicurrency_bitemporal: 'العملات المتعددة والدفتر ثنائي الزمن (v0.1)',
    preset_err_negative_cash: 'مثال خطأ: كشف الرصيد النقدي السالب المخفي',
    preset_err_unbalanced_mismatch: 'مثال خطأ: قيد غير متوازن وتضارب عملات',
    langGroupLabel: 'لغة الواجهة',
    copyBtn: 'نسخ',
    copiedBtn: 'تم النسخ',
    shareBtn: 'مشاركة',
    sharedBtn: 'نُسخ الرابط',
    resetBtn: 'إعادة ضبط',
    githubLabel: 'GitHub',
    guideBtn: 'دليل سريع',
    guideCloseAria: 'إغلاق الدليل السريع',
    guideCloseBtn: 'إغلاق',
    guideLoadStarterBtn: 'جرّب هذا المثال البسيط',
    starterPresetLabel: 'مثال بسيط (الدليل السريع)',
    starterLoadedToast: 'تم تحميل المثال البسيط في المحرر.',
    copyToast: 'تم نسخ الكود إلى الحافظة.',
    copyFailToast: 'تعذّر الوصول للحافظة. حدّد النص وانسخه يدوياً.',
    shareToast: 'تم نسخ رابط المشاركة إلى الحافظة.',
    resetToast: 'تمت إعادة ضبط النموذج إلى الإعدادات الافتراضية.',
    editorTitle: 'ledger.qyd',
    editorAriaLabel: 'محرر كود قيد',
    editorHint: 'Tab = 4 مسافات',
    cursorPos: 'سطر {line}، عمود {col}',
    statusLoading: 'جارٍ تحميل نواة qayd-wasm…',
    statusLoadFailed: 'تعذّر تحميل وحدة WebAssembly',
    statusCompiledOk: 'نجحت الترجمة',
    statusFailedOne: 'فشلت الترجمة (خطأ واحد)',
    statusFailedMany: 'فشلت الترجمة ({count} أخطاء)',
    stat_units: '{n} وحدات',
    stat_accounts: '{n} حسابات',
    stat_cost_centers: '{n} مراكز تكلفة',
    stat_indexes: '{n} مؤشرات',
    stat_transactions: '{n} قيود',
    stat_adjustments: '{n} تسويات',
    stat_closes: '{n} إقفالات',
    asOfLabel: 'حتى تاريخ',
    clearDate: 'مسح',
    clearDateAria: 'مسح تاريخ القطع',
    modeLabel: 'الوضع',
    modeReported: 'كما أُبلغ عنه',
    modeRestated: 'بعد إعادة العرض',
    costCentersToggle: 'مراكز التكلفة',
    inflationIndexLabel: 'المؤشر',
    indexNone: 'بدون',
    outputTabsLabel: 'تبويبات مخرجات الدفتر',
    tabTrialBalance: 'ميزان المراجعة',
    tabStatements: 'القوائم المالية',
    tabCostCenters: 'مراكز التكلفة',
    tabInflation: 'تدقيق التضخم (CPP)',
    erosionDotTitle: 'تم رصد تآكل صامت لرأس المال',
    errorHeadingOne: 'خطأ واحد في الترجمة / التقييم',
    errorHeadingMany: '{count} أخطاء في الترجمة / التقييم',
    errorSubheading: 'انقر على أي بطاقة خطأ تحتوي على رقم سطر للانتقال مباشرةً إليه في المحرر.',
    lineColBadge: 'سطر {line}، عمود {col}',
    noLocationBadge: 'خطأ استعلام',
    jumpHint: 'انتقل للسطر',
    colAccount: 'الحساب',
    colTypeNormal: 'النوع / الطبيعة',
    colDebits: 'مدين',
    colCredits: 'دائن',
    colNetBalance: 'صافي الرصيد',
    colTotal: 'الإجمالي',
    colCostCenter: 'مركز التكلفة',
    colUnit: 'الوحدة',
    colRevenues: 'الإيرادات',
    colExpenses: 'المصروفات',
    colNetIncome: 'صافي الدخل',
    unitLabel: 'الوحدة {unit}',
    precisionMeta: 'الدقة {precision}',
    balancedBadge: 'متوازن',
    unbalancedBadge: 'غير متوازن',
    kind_stock: 'رصيد (Stock)',
    kind_flow: 'تدفق (Flow)',
    kind_clearing: 'مقاصة (Clearing)',
    normal_debit: 'مدين',
    normal_credit: 'دائن',
    balanceSheetHeading: 'الميزانية العمومية',
    balanceSheetSub: 'حسابات الأرصدة والمقاصة',
    incomeStatementHeading: 'قائمة الدخل',
    incomeStatementSub: 'حسابات التدفق للفترة المفتوحة',
    asOfMeta: 'حتى تاريخ {date}',
    latestDateLabel: 'الأحدث',
    stockDebitNet: 'صافي الطبيعة المدينة',
    stockCreditNet: 'صافي الطبيعة الدائنة',
    clearingNetDebit: 'صافي مدين المقاصة',
    unallocatedLabel: 'غير موزّع',
    reconciledLabel: 'مطابق تماماً لصافي الدخل في قائمة الدخل ({value} {unit})',
    reconciliationMismatch: 'فرق عن قائمة الدخل ({value} {unit})',
    costCenterDisabledTitle: 'تحليل مراكز التكلفة متوقف',
    costCenterDisabledBody: 'فعّل خيار مراكز التكلفة أعلاه لتجميع حسابات التدفق للفترة المفتوحة حسب وسم @CostCenter.',
    enableCostCentersBtn: 'تفعيل مراكز التكلفة',
    costCenterEmptyTitle: 'لا توجد قيود تدفق في الفترة المفتوحة',
    costCenterEmptyBody: 'سجّل قيوداً تمس حسابات التدفق (مع وسم @Department اختيارياً) لعرض ربحية مراكز التكلفة.',
    inflationEmptyTitle: 'لم يتم اختيار مؤشر تضخم',
    inflationEmptyBody: 'اختر مؤشراً مُعرَّفاً من قائمة المؤشر أعلاه لتشغيل تدقيق القوة الشرائية الثابتة (CPP) وكشف التآكل الصامت لرأس المال.',
    inflationSelectFirstBtn: 'تدقيق باستخدام {index}',
    inflationLoadPresetBtn: 'تحميل نموذج تآكل رأس المال (v0.2)',
    erosionAlertTitle: 'تحذير: تآكل صامت لرأس المال',
    erosionAlertBody: 'صافي الدخل الاسمي موجب ({nominal} {unit})، ولكن بعد احتساب أرباح/خسائر القوة الشرائية النقدية ({nmgl} {unit})، يصبح الربح الشامل الحقيقي سالباً ({real} {unit}). رأس المال يتآكل بصمت رغم الأرباح الاسمية المعلنة.',
    capitalPreservedTitle: 'رأس المال محفوظ',
    capitalPreservedBody: 'يُظهر الربح الشامل الحقيقي ({real} {unit}) عدم وجود تآكل صامت مقارنة بصافي الدخل الاسمي ({nominal} {unit}) عند قيمة المؤشر {rate}.',
    cppMetaLine: 'المؤشر: {index} · الوحدة: {unit} · حتى تاريخ: {date} · قيمة المؤشر: {rate}',
    metricNominalMonetary: 'صافي المركز النقدي الاسمي',
    metricRestatedMonetary: 'صافي المركز النقدي المعدَّل',
    metricNmgl: 'أرباح / (خسائر) القوة الشرائية النقدية',
    metricNominalIncome: 'صافي الدخل الاسمي',
    metricRestatedProfit: 'الربح التشغيلي المعدَّل',
    metricRealProfit: 'الربح الشامل الحقيقي',
    metricNominalEquity: 'قاعدة حقوق الملكية الاسمية',
    metricRestatedEquity: 'خط أساس حقوق الملكية المعدَّل',
    metricCapitalGap: 'فجوة المحافظة على رأس المال',
    wasmInitErrBody: 'تعذّر تهيئة ملف ‎./pkg/qayd_wasm_bg.wasm. شغّل مجلد playground/ عبر خادم HTTP (وليس file://) وتأكد من وجود ملفات WASM.',
    footerKernel: 'يعمل بالكامل داخل المتصفح عبر qayd-wasm v0.2.0 — بلا خادم وبلا أعداد عشرية عائمة.',
    footerAuthor: 'Oscar Dahbar',
    footerLicense: 'رخصة MIT',
    emptyLedgerHint: 'ابدأ بكتابة دفتر قيد في المحرر أو اختر نموذجاً من الشريط العلوي.',
    noUnitRows: 'لا توجد حسابات في هذا القسم.',
  },
};

export const GUIDE_CONTENT = {
  en: {
    title: 'Quick Guide — Write Your First Qayd Ledger',
    subtitle: 'Learn Qayd’s 3 core building blocks and compile-time safety rules in 1 minute.',
    steps: [
      {
        heading: '1. Declare Currencies & Units (unit)',
        body: 'Declare every currency or commodity with its fixed decimal precision (0 to 8 fractional digits). Qayd uses 128-bit fixed-point decimals — never floating-point.',
        code: `unit USD : currency(2);\nunit SYP : currency(0);\nunit KG  : commodity(3);`,
      },
      {
        heading: '2. Define Chart of Accounts (account)',
        body: 'Use Stock for permanent Balance Sheet accounts (assets, liabilities, equity) and Flow for temporary Income Statement accounts (revenues, expenses). Specify normal debit or normal credit, and optionally add non_negative on Stock accounts to block negative cash or inventory balances on any date.',
        code: `account Asset:Cash     : Stock<USD> normal debit non_negative;\naccount Equity:Capital : Stock<USD> normal credit;\naccount Revenue:Sales  : Flow<USD>  normal credit;\naccount Expense:Rent   : Flow<USD>  normal debit;`,
      },
      {
        heading: '3. Record Journal Entries (tx)',
        body: 'Provide a quoted description, the economic effective date and bookkeeping recorded date, then list balanced debit and credit postings inside { }.',
        code: `tx "Initial Capital"\n    effective 2026-01-01\n    recorded  2026-01-01 {\n        debit  Asset:Cash     5000.00 USD;\n        credit Equity:Capital 5000.00 USD;\n}`,
      },
    ],
    rulesHeading: '3 Golden Rules Enforced at Compile Time',
    rules: [
      {
        title: 'Strict Balance',
        body: 'Total debits must exactly equal total credits independently for every unit inside each transaction.',
      },
      {
        title: 'Positive Amounts & Matching Units',
        body: 'Every amount must be strictly greater than 0 (debit / credit governs direction), and postings must match their account’s declared unit.',
      },
      {
        title: 'Semicolons (;)',
        body: 'End every unit, account, and posting line inside { } with a semicolon (;). Do not place a semicolon after the closing } of a tx block.',
      },
    ],
    advanced: {
      summary: 'Advanced Operations (Period Close, Adjustments, FX, Cost Centers & Inflation)',
      hint: '5 optional constructs',
      items: [
        {
          title: 'Period Closing (close period)',
          body: 'Closes a financial period, zeroes all Flow accounts, and rolls net income into one or more Stock target accounts (comma-separated for multi-currency). Ends with a semicolon (;) and locks the period against regular tx entries.',
          code: `close period 2026-01-31\n    recorded 2026-02-01\n    into Equity:Retained;`,
        },
        {
          title: 'Retroactive Adjustments (adjust)',
          body: 'Amends a previously closed period without silently mutating history (effective <= closed_date and recorded > closed_date). Any Flow delta automatically rolls into that period’s closing Stock target; no semicolon after }, and changes toggle visibly between As Reported and As Restated.',
          code: `adjust "Late COGS invoice for Jan"\n    effective 2026-01-28\n    recorded  2026-02-05 {\n        debit  Expense:COGS 300.00 USD;\n        credit Asset:Cash   300.00 USD;\n}`,
        },
        {
          title: 'Multi-Currency Conversion (exchange)',
          body: 'Converts between two distinct units via a Clearing account so every currency stays strictly balanced on its own.',
          code: `account Trading:FX : Clearing;\n// Inside a tx block:\nexchange 1000.00 USD -> 900.00 EUR via Trading:FX;`,
        },
        {
          title: 'Cost Centers (cost_center & @Tag)',
          body: 'Declare analytical departments upfront and tag postings with @Name for per-center profitability.',
          code: `cost_center Bakery;\n// Inside a tx block:\ndebit Expense:Materials 2000.00 USD @Bakery;`,
        },
        {
          title: 'Inflation & Capital Maintenance (index, index_rate, monetary / non_monetary)',
          body: 'Classify Stock accounts and supply dated index readings to detect silent capital erosion under Constant Purchasing Power (CPP).',
          code: `index CPI for USD;\nindex_rate CPI 2026-01-01 100.00;\nindex_rate CPI 2026-01-31 110.00;\naccount Asset:Cash : Stock<USD> normal debit non_negative monetary;`,
        },
      ],
    },
  },
  ar: {
    title: 'دليل سريع — اكتب أول دفتر بلغة قيد',
    subtitle: 'تعلّم اللبنات الثلاث الأساسية وقواعد الأمان المحاسبي في دقيقة واحدة.',
    steps: [
      {
        heading: '1. عرّف العملة أو الوحدة (unit)',
        body: 'عرّف كل عملة أو سلعة بدقتها العشرية الثابتة (من 0 إلى 8 خانات). تعتمد قيد أعداداً عشرية ثابتة بدقة 128 بت دون أي فواصل عائمة.',
        code: `unit USD : currency(2);\nunit SYP : currency(0);\nunit KG  : commodity(3);`,
      },
      {
        heading: '2. أنشئ شجرة الحسابات (account)',
        body: 'استخدم Stock لحسابات الميزانية العمومية الدائمة (الأصول، الالتزامات، حقوق الملكية)، وFlow لحسابات قائمة الدخل المؤقتة (الإيرادات، المصروفات). حدّد الطبيعة normal debit (مدين) أو normal credit (دائن)، وأضف non_negative اختيارياً لحسابات Stock لمنع الرصيد السالب في أي تاريخ.',
        code: `account Asset:Cash     : Stock<USD> normal debit non_negative;\naccount Equity:Capital : Stock<USD> normal credit;\naccount Revenue:Sales  : Flow<USD>  normal credit;\naccount Expense:Rent   : Flow<USD>  normal debit;`,
      },
      {
        heading: '3. سجّل القيود اليومية (tx)',
        body: 'أضف وصف القيد بين علامتي اقتباس، وحدّد تاريخ السريان الاقتصادي (effective) وتاريخ التسجيل الدفتري (recorded)، ثم أدرج بنود المدين (debit) والدائن (credit) المتوازنة داخل { }.',
        code: `tx "Initial Capital"\n    effective 2026-01-01\n    recorded  2026-01-01 {\n        debit  Asset:Cash     5000.00 USD;\n        credit Equity:Capital 5000.00 USD;\n}`,
      },
    ],
    rulesHeading: '3 قواعد ذهبية يتأكد منها المترجم تلقائياً',
    rules: [
      {
        title: 'التوازن الصارم',
        body: 'يجب أن يتساوى مجموع المدين مع مجموع الدائن تماماً لكل وحدة على حدة داخل كل قيد.',
      },
      {
        title: 'مبالغ موجبة ووحدات متطابقة',
        body: 'يجب أن يكون كل مبلغ موجباً تماماً (> 0)، حيث يحدّد debit / credit الاتجاه، ولا يُسمح بخلط العملات داخل الحساب الواحد.',
      },
      {
        title: 'الفاصلة المنقوطة (;)',
        body: 'أنهِ كل سطر unit وaccount وكل بند داخل { } بفاصلة منقوطة (;). لا تضع فاصلة منقوطة بعد القوس المغلق } لكتلة tx.',
      },
    ],
    advanced: {
      summary: 'عمليات متقدمة (إقفال الفترة، التسويات، الصرف، مراكز التكلفة والتضخم)',
      hint: '5 تراكيب اختيارية',
      items: [
        {
          title: 'إقفال الفترة المالية (close period)',
          body: 'يُقفل الفترة المالية ويُصفّر جميع حسابات التدفق (Flow) ويرحّل صافي الدخل إلى حساب رصيد (Stock) واحد أو أكثر (مفصولة بفواصل عند تعدد العملات). ينتهي بفاصلة منقوطة (;) ويمنع تسجيل قيود tx عادية في الفترة المقفلة.',
          code: `close period 2026-01-31\n    recorded 2026-02-01\n    into Equity:Retained;`,
        },
        {
          title: 'التسويات بأثر رجعي (adjust)',
          body: 'تُعدّل فترة مقفلة سابقاً دون تعديل صامت للتاريخ (effective <= تاريخ الإقفال وrecorded > تاريخ الإقفال)، ويُرحَّل أي فرق في حسابات Flow تلقائياً إلى حساب إقفال تلك الفترة. لا توضع فاصلة منقوطة بعد }، ويظهر أثرها بوضوح عند التبديل بين «كما أُبلغ عنه» و«بعد إعادة العرض».',
          code: `adjust "Late COGS invoice for Jan"\n    effective 2026-01-28\n    recorded  2026-02-05 {\n        debit  Expense:COGS 300.00 USD;\n        credit Asset:Cash   300.00 USD;\n}`,
        },
        {
          title: 'تحويل العملات المتعددة (exchange)',
          body: 'يحوّل بين وحدتين مختلفتين عبر حساب مقاصة (Clearing) بحيث تبقى كل عملة متوازنة تماماً بشكل مستقل.',
          code: `account Trading:FX : Clearing;\n// Inside a tx block:\nexchange 1000.00 USD -> 900.00 EUR via Trading:FX;`,
        },
        {
          title: 'مراكز التكلفة (cost_center ووسم @Tag)',
          body: 'عرّف الأقسام التحليلية مسبقاً ثم أضف الوسم @Name على البنود لقياس ربحية كل مركز تكلفة على حدة.',
          code: `cost_center Bakery;\n// Inside a tx block:\ndebit Expense:Materials 2000.00 USD @Bakery;`,
        },
        {
          title: 'التضخم والمحافظة على رأس المال (index وindex_rate وmonetary / non_monetary)',
          body: 'صنّف حسابات Stock إلى نقدية (monetary) أو غير نقدية (non_monetary) وأضف قراءات المؤشر لتدقيق القوة الشرائية الثابتة (CPP) وكشف التآكل الصامت لرأس المال.',
          code: `index CPI for USD;\nindex_rate CPI 2026-01-01 100.00;\nindex_rate CPI 2026-01-31 110.00;\naccount Asset:Cash : Stock<USD> normal debit non_negative monetary;`,
        },
      ],
    },
  },
};

export function getLabel(lang, key, vars = {}) {
  const dict = TRANSLATIONS[lang] ?? TRANSLATIONS.en;
  const template = dict[key] ?? TRANSLATIONS.en[key] ?? key;
  return template.replace(/\{(\w+)\}/g, (_, name) =>
    Object.hasOwn(vars, name) ? String(vars[name]) : `{${name}}`,
  );
}

export function formatQaydError(err, lang = 'en') {
  const isAr = lang === 'ar';
  const kind = err?.kind ?? 'Error';

  switch (kind) {
    case 'LexError':
      return isAr ? `خطأ معجمي: ${err.message}` : `Lex error: ${err.message}`;
    case 'ParseError':
      return isAr ? `خطأ نحوي: ${err.message}` : `Parse error: ${err.message}`;
    case 'DuplicateUnit':
      return isAr
        ? `الوحدة «${err.unit}» معرّفة مسبقاً.`
        : `Duplicate unit \`${err.unit}\`.`;
    case 'DuplicateAccount':
      return isAr
        ? `الحساب «${err.account}» معرّف مسبقاً.`
        : `Duplicate account \`${err.account}\`.`;
    case 'UndefinedUnit':
      return isAr
        ? `الوحدة «${err.unit}» غير معرّفة.`
        : `Undefined unit \`${err.unit}\`.`;
    case 'UndefinedAccount':
      return isAr
        ? `الحساب «${err.account}» غير معرّف.`
        : `Undefined account \`${err.account}\`.`;
    case 'InvalidUnitPrecision':
      return isAr
        ? `دقة غير صالحة (${err.precision}) للوحدة «${err.unit}»؛ يجب أن تكون بين 0 و 8.`
        : `Invalid precision ${err.precision} for unit \`${err.unit}\` (must be 0..=8).`;
    case 'PrecisionOverflow':
      return isAr
        ? `تجاوز دقة الكسور للمبلغ «${err.amount}» بالوحدة «${err.unit}» (الحد الأقصى ${err.max_precision} خانات، الموجود ${err.actual_precision}).`
        : `Precision overflow for \`${err.amount}\` in \`${err.unit}\` (max ${err.max_precision} decimals, got ${err.actual_precision}).`;
    case 'NonPositiveAmount':
      return isAr
        ? `المبلغ «${err.amount}» يجب أن يكون موجباً تماماً (> 0).`
        : `Amount \`${err.amount}\` must be strictly positive.`;
    case 'InvalidDate':
      return isAr
        ? `تاريخ غير صالح في التقويم الميلادي: «${err.raw}».`
        : `Invalid calendar date \`${err.raw}\`.`;
    case 'DimensionMismatch':
      return isAr
        ? `تضارب في الوحدة على الحساب «${err.account}»: المتوقع «${err.expected_unit}» لكن ورد «${err.actual_unit}».`
        : `Dimension mismatch on \`${err.account}\`: expected \`${err.expected_unit}\`, got \`${err.actual_unit}\`.`;
    case 'DirectClearingPosting':
      return isAr
        ? `لا يُسمح بالقيد المباشر على حساب المقاصة «${err.account}»؛ استخدم \`exchange\` بدلاً من ذلك.`
        : `Direct posting to Clearing account \`${err.account}\` is forbidden; use \`exchange\`.`;
    case 'InvalidClearingAccount':
      return isAr
        ? `الحساب «${err.account}» ليس من نوع Clearing ولا يصلح للاستخدام في \`exchange\`.`
        : `Account \`${err.account}\` is not declared as Clearing and cannot be used in \`exchange\`.`;
    case 'SameCurrencyExchange':
      return isAr
        ? `لا يمكن مبادلة الوحدة «${err.unit}» بنفسها.`
        : `Cannot exchange unit \`${err.unit}\` into itself.`;
    case 'EmptyTransaction':
      return isAr
        ? `القيد «${err.description}» يجب أن يحتوي على بندين على الأقل بعد فك \`exchange\`.`
        : `Transaction "${err.description}" must contain at least 2 postings after desugaring.`;
    case 'UnbalancedTransaction':
      return isAr
        ? `قيد غير متوازن للوحدة «${err.unit}»: الفرق (مدين - دائن) = ${err.difference}.`
        : `Unbalanced transaction for \`${err.unit}\`: debit minus credit residual is ${err.difference}.`;
    case 'ClosedPeriodViolation':
      return isAr
        ? `تاريخ السريان ${err.effective} يقع داخل فترة مقفلة (مقفلة حتى ${err.closed_through}).`
        : `Transaction effective date ${err.effective} falls within closed period (closed through ${err.closed_through}).`;
    case 'InvalidAdjustmentPeriod':
      return isAr
        ? `تاريخ سريان التسوية ${err.effective} يجب أن يقع داخل فترة مقفلة.`
        : `Adjustment effective date ${err.effective} must fall within a closed period.`;
    case 'InvalidAdjustmentRecordDate':
      return isAr
        ? `تاريخ تسجيل التسوية ${err.recorded} يجب أن يكون بعد تاريخ الإقفال ${err.closed_through}.`
        : `Adjustment recorded date ${err.recorded} must be strictly after closed period ${err.closed_through}.`;
    case 'InvalidCloseOrder':
      return isAr
        ? `تاريخ إقفال الفترة ${err.effective} يجب أن يكون بعد آخر فترة مقفلة (${err.previous_closed}).`
        : `Close effective date ${err.effective} must be strictly after previous close (${err.previous_closed}).`;
    case 'InvalidCloseRecordDate':
      return isAr
        ? `تاريخ تسجيل الإقفال ${err.recorded} يجب أن يساوي أو يلي تاريخ السريان ${err.effective}.`
        : `Close recorded date ${err.recorded} must be on or after effective date ${err.effective}.`;
    case 'InvalidCloseTarget':
      return isAr
        ? `حساب الإقفال «${err.account}» غير صالح: ${err.reason}.`
        : `Invalid close target \`${err.account}\`: ${err.reason}.`;
    case 'MissingCloseTargetForUnit':
      return isAr
        ? `لا يوجد حساب إقفال للوحدة «${err.unit}» مع رصيد تدفق غير صفري (${err.balance}).`
        : `Missing close target for unit \`${err.unit}\` with non-zero flow balance ${err.balance}.`;
    case 'InvalidAccountModifier':
      return isAr
        ? `المعدِّل «${err.modifier}» صالح فقط لحسابات الأرصدة (Stock)، وليس على «${err.account}».`
        : `Modifier \`${err.modifier}\` is only valid on Stock accounts (invalid on \`${err.account}\`).`;
    case 'DuplicateAccountModifier':
      return isAr
        ? `تكرار المعدِّل «${err.modifier}» على الحساب «${err.account}».`
        : `Duplicate modifier \`${err.modifier}\` on account \`${err.account}\`.`;
    case 'ConflictingAccountModifiers':
      return isAr
        ? `لا يمكن وسم الحساب «${err.account}» بصفتي \`monetary\` و \`non_monetary\` معاً.`
        : `Account \`${err.account}\` cannot be both \`monetary\` and \`non_monetary\`.`;
    case 'NegativeBalanceViolation':
      return isAr
        ? `مخالفة قيد عدم السالبية على الحساب «${err.account}» بتاريخ ${err.date}: وصل رصيد نهاية اليوم إلى ${err.balance}.`
        : `non_negative violated on \`${err.account}\` on ${err.date}: end-of-day balance is ${err.balance}.`;
    case 'DuplicateCostCenter':
      return isAr
        ? `مركز التكلفة «${err.name}» معرّف مسبقاً.`
        : `Duplicate cost center \`${err.name}\`.`;
    case 'UndefinedCostCenter':
      return isAr
        ? `مركز التكلفة «${err.name}» غير معرّف.`
        : `Undefined cost center \`${err.name}\`.`;
    case 'DuplicateIndex':
      return isAr
        ? `المؤشر «${err.index}» معرّف مسبقاً.`
        : `Duplicate index \`${err.index}\`.`;
    case 'UndefinedIndex':
      return isAr
        ? `المؤشر «${err.index}» غير معرّف.`
        : `Undefined index \`${err.index}\`.`;
    case 'NonPositiveIndexRate':
      return isAr
        ? `قيمة المؤشر «${err.rate}» للمؤشر «${err.index}» يجب أن تكون موجبة تماماً.`
        : `Index rate \`${err.rate}\` for \`${err.index}\` must be strictly positive.`;
    case 'DuplicateIndexRate':
      return isAr
        ? `قيمة مكررة للمؤشر «${err.index}» بتاريخ ${err.date}.`
        : `Duplicate index rate for \`${err.index}\` on ${err.date}.`;
    case 'IndexOutOfRange':
      return isAr
        ? `المؤشر «${err.index}» لا يغطي التاريخ ${err.date} (الاستقراء الخارجي ممنوع).`
        : `Index \`${err.index}\` has no rate covering ${err.date} (extrapolation is forbidden).`;
    default:
      return err?.message ?? JSON.stringify(err);
  }
}
