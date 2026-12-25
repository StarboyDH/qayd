import init, { run_qayd_with_options } from './pkg/qayd_wasm.js';
import { GUIDE_CONTENT, formatQaydError, getLabel } from './i18n.js';
import { PRESETS, STARTER_EXAMPLE } from './presets.js';

const STORAGE_LANG_KEY = 'qayd-playground-lang';
const TAB_IDS = ['trial-balance', 'statements', 'cost-centers', 'inflation'];
const DEBOUNCE_MS = 150;

const state = {
  lang: loadInitialLang(),
  presetId: PRESETS[0].id,
  asOf: PRESETS[0].defaults.asOf,
  mode: PRESETS[0].defaults.mode,
  byCostCenter: PRESETS[0].defaults.byCostCenter,
  inflationIndex: PRESETS[0].defaults.inflationIndex,
  activeTab: PRESETS[0].defaults.tab,
  wasmReady: false,
  wasmError: null,
  lastResult: null,
  errorHighlightLine: null,
  debounceTimer: null,
  toastTimer: null,
  lastGutterKey: '',
  gutterRaf: null,
};

const els = {
  brandName: document.getElementById('brand-name'),
  brandSubtitle: document.getElementById('brand-subtitle'),
  versionBadge: document.getElementById('version-badge'),
  presetLabel: document.getElementById('preset-label'),
  presetSelect: document.getElementById('preset-select'),
  guideBtn: document.getElementById('guide-btn'),
  guideBtnLabel: document.getElementById('guide-btn-label'),
  copyBtn: document.getElementById('copy-btn'),
  copyBtnLabel: document.getElementById('copy-btn-label'),
  shareBtn: document.getElementById('share-btn'),
  shareBtnLabel: document.getElementById('share-btn-label'),
  resetBtn: document.getElementById('reset-btn'),
  resetBtnLabel: document.getElementById('reset-btn-label'),
  langGroup: document.getElementById('lang-group'),
  langEn: document.getElementById('lang-en'),
  langAr: document.getElementById('lang-ar'),
  githubLabel: document.getElementById('github-label'),
  editorTitle: document.getElementById('editor-title'),
  editorHint: document.getElementById('editor-hint'),
  cursorPos: document.getElementById('cursor-pos'),
  lineGutter: document.getElementById('line-gutter'),
  editor: document.getElementById('code-editor'),
  editorMirror: document.getElementById('editor-mirror'),
  statusBadge: document.getElementById('status-badge'),
  statusStats: document.getElementById('status-stats'),
  asOfLabel: document.getElementById('as-of-label'),
  asOfInput: document.getElementById('as-of-input'),
  clearDateBtn: document.getElementById('clear-date-btn'),
  modeLabel: document.getElementById('mode-label'),
  modeReported: document.getElementById('mode-reported'),
  modeRestated: document.getElementById('mode-restated'),
  costCentersToggle: document.getElementById('cost-centers-toggle'),
  costCentersLabel: document.getElementById('cost-centers-label'),
  inflationIndexLabel: document.getElementById('inflation-index-label'),
  inflationIndexSelect: document.getElementById('inflation-index-select'),
  errorView: document.getElementById('error-view'),
  resultsView: document.getElementById('results-view'),
  tablist: document.getElementById('output-tablist'),
  erosionTabDot: document.getElementById('erosion-tab-dot'),
  guideDialog: document.getElementById('guide-dialog'),
  guideDialogTitle: document.getElementById('guide-dialog-title'),
  guideDialogSubtitle: document.getElementById('guide-dialog-subtitle'),
  guideCloseX: document.getElementById('guide-close-x'),
  guideDialogBody: document.getElementById('guide-dialog-body'),
  guideLoadStarterBtn: document.getElementById('guide-load-starter-btn'),
  guideCloseBtn: document.getElementById('guide-close-btn'),
  footerKernel: document.getElementById('footer-kernel'),
  footerAuthor: document.getElementById('footer-author'),
  footerLicense: document.getElementById('footer-license'),
  toast: document.getElementById('toast'),
  tabLabels: {
    'trial-balance': document.getElementById('tab-label-trial-balance'),
    statements: document.getElementById('tab-label-statements'),
    'cost-centers': document.getElementById('tab-label-cost-centers'),
    inflation: document.getElementById('tab-label-inflation'),
  },
  tabs: Object.fromEntries(
    TAB_IDS.map((id) => [id, document.getElementById(`tab-${id}`)]),
  ),
  panels: Object.fromEntries(
    TAB_IDS.map((id) => [id, document.getElementById(`panel-${id}`)]),
  ),
  contents: Object.fromEntries(
    TAB_IDS.map((id) => [id, document.getElementById(`content-${id}`)]),
  ),
};

function t(key, vars) {
  return getLabel(state.lang, key, vars);
}

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = String(text);
  return node;
}

function loadInitialLang() {
  try {
    const saved = localStorage.getItem(STORAGE_LANG_KEY);
    if (saved === 'en' || saved === 'ar') return saved;
  } catch {
    // Ignore storage access errors in restricted environments.
  }
  return 'en';
}

function saveLang(lang) {
  try {
    localStorage.setItem(STORAGE_LANG_KEY, lang);
  } catch {
    // Ignore storage access errors.
  }
}

function encodeSharePayload(payload) {
  const json = JSON.stringify(payload);
  const bytes = new TextEncoder().encode(json);
  let binary = '';
  const chunkSize = 0x8000;
  for (let i = 0; i < bytes.length; i += chunkSize) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunkSize));
  }
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function decodeSharePayload(hash) {
  if (!hash || !hash.startsWith('#')) return null;
  const params = new URLSearchParams(hash.slice(1));
  const raw = params.get('q');
  if (!raw) return null;
  try {
    const padded = raw.replace(/-/g, '+').replace(/_/g, '/');
    const padLen = (4 - (padded.length % 4)) % 4;
    const binary = atob(padded + '='.repeat(padLen));
    const bytes = Uint8Array.from(binary, (c) => c.charCodeAt(0));
    const text = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
    const parsed = JSON.parse(text);
    if (typeof parsed !== 'object' || parsed === null || typeof parsed.code !== 'string') {
      return null;
    }
    return parsed;
  } catch {
    return null;
  }
}

function showToast(message) {
  els.toast.textContent = message;
  els.toast.hidden = false;
  clearTimeout(state.toastTimer);
  state.toastTimer = setTimeout(() => {
    els.toast.hidden = true;
  }, 2400);
}

function applyLanguage() {
  document.documentElement.lang = state.lang;
  document.documentElement.dir = state.lang === 'ar' ? 'rtl' : 'ltr';
  document.title = t('pageTitle');

  els.brandName.textContent = t('brandName');
  els.brandSubtitle.textContent = t('brandSubtitle');
  els.versionBadge.textContent = t('versionBadge');
  els.presetLabel.textContent = t('presetLabel');
  els.langGroup.setAttribute('aria-label', t('langGroupLabel'));
  els.langEn.setAttribute('aria-pressed', String(state.lang === 'en'));
  els.langAr.setAttribute('aria-pressed', String(state.lang === 'ar'));

  els.guideBtnLabel.textContent = t('guideBtn');
  els.copyBtnLabel.textContent = t('copyBtn');
  els.shareBtnLabel.textContent = t('shareBtn');
  els.resetBtnLabel.textContent = t('resetBtn');
  els.githubLabel.textContent = t('githubLabel');

  els.editorTitle.textContent = t('editorTitle');
  els.editor.setAttribute('aria-label', t('editorAriaLabel'));
  els.editorHint.textContent = t('editorHint');

  els.asOfLabel.textContent = t('asOfLabel');
  els.clearDateBtn.textContent = t('clearDate');
  els.clearDateBtn.setAttribute('aria-label', t('clearDateAria'));
  els.modeLabel.textContent = t('modeLabel');
  els.modeReported.textContent = t('modeReported');
  els.modeRestated.textContent = t('modeRestated');
  els.costCentersLabel.textContent = t('costCentersToggle');
  els.inflationIndexLabel.textContent = t('inflationIndexLabel');

  els.tablist.setAttribute('aria-label', t('outputTabsLabel'));
  els.tabLabels['trial-balance'].textContent = t('tabTrialBalance');
  els.tabLabels.statements.textContent = t('tabStatements');
  els.tabLabels['cost-centers'].textContent = t('tabCostCenters');
  els.tabLabels.inflation.textContent = t('tabInflation');
  els.erosionTabDot.setAttribute('aria-label', t('erosionDotTitle'));
  els.erosionTabDot.setAttribute('title', t('erosionDotTitle'));

  els.footerKernel.textContent = t('footerKernel');
  els.footerAuthor.textContent = t('footerAuthor');
  els.footerLicense.textContent = t('footerLicense');

  populatePresetSelect();
  renderGuideModal();
  syncIndexOptions(els.editor.value);
  updateCursorReadout();
  renderCurrentState();
  updateGutter(true);
}

function populatePresetSelect() {
  const options = [];
  if (state.presetId === 'starter') {
    const starterOpt = document.createElement('option');
    starterOpt.value = 'starter';
    starterOpt.textContent = t('starterPresetLabel');
    starterOpt.disabled = true;
    starterOpt.hidden = true;
    starterOpt.selected = true;
    options.push(starterOpt);
  }
  for (const preset of PRESETS) {
    const opt = document.createElement('option');
    opt.value = preset.id;
    opt.textContent = t(preset.titleKey);
    opt.selected = preset.id === state.presetId;
    options.push(opt);
  }
  els.presetSelect.replaceChildren(...options);
}

function renderGuideModal() {
  const content = GUIDE_CONTENT[state.lang] ?? GUIDE_CONTENT.en;
  els.guideDialogTitle.textContent = content.title;
  els.guideDialogSubtitle.textContent = content.subtitle;
  els.guideCloseX.setAttribute('aria-label', t('guideCloseAria'));
  els.guideLoadStarterBtn.textContent = t('guideLoadStarterBtn');
  els.guideCloseBtn.textContent = t('guideCloseBtn');

  const nodes = [];
  for (const step of content.steps) {
    const section = el('section', 'guide-step');
    const pre = el('pre', 'guide-code');
    pre.setAttribute('dir', 'ltr');
    const code = document.createElement('code');
    code.textContent = step.code;
    pre.append(code);
    section.append(
      el('h3', 'guide-step-title', step.heading),
      el('p', 'guide-step-body', step.body),
      pre,
    );
    nodes.push(section);
  }

  const rulesCard = el('section', 'guide-rules-card');
  const rulesList = el('ol', 'guide-rules-list');
  for (const rule of content.rules) {
    const li = document.createElement('li');
    li.append(el('strong', '', `${rule.title}: `), document.createTextNode(rule.body));
    rulesList.append(li);
  }
  rulesCard.append(el('h3', 'guide-rules-title', content.rulesHeading), rulesList);
  nodes.push(rulesCard);

  if (content.advanced) {
    const details = el('details', 'guide-advanced');
    const summary = el('summary', 'guide-advanced-summary');
    const chevron = el('span', 'guide-advanced-chevron', '▸');
    chevron.setAttribute('aria-hidden', 'true');
    summary.append(
      chevron,
      el('span', 'guide-advanced-summary-text', content.advanced.summary),
    );
    if (content.advanced.hint) {
      summary.append(el('span', 'guide-advanced-badge', content.advanced.hint));
    }

    const list = el('div', 'guide-advanced-list');
    for (const item of content.advanced.items) {
      const card = el('article', 'guide-advanced-item');
      const pre = el('pre', 'guide-code');
      pre.setAttribute('dir', 'ltr');
      const code = document.createElement('code');
      code.textContent = item.code;
      pre.append(code);
      card.append(
        el('h4', 'guide-advanced-item-title', item.title),
        el('p', 'guide-step-body', item.body),
        pre,
      );
      list.append(card);
    }

    details.append(summary, list);
    nodes.push(details);
  }

  els.guideDialogBody.replaceChildren(...nodes);
}

function openGuideModal() {
  renderGuideModal();
  if (!els.guideDialog.open) {
    els.guideDialog.showModal();
  }
}

function closeGuideModal({ restoreFocus = true } = {}) {
  if (els.guideDialog.open) {
    els.guideDialog.close();
  }
  if (restoreFocus) {
    els.guideBtn.focus();
  }
}

function loadStarterExample() {
  closeGuideModal({ restoreFocus: false });
  state.presetId = 'starter';
  state.asOf = '';
  state.mode = 'restated';
  state.byCostCenter = true;
  state.inflationIndex = '';
  state.errorHighlightLine = null;

  els.editor.value = STARTER_EXAMPLE;
  populatePresetSelect();
  syncControlInputs();
  updateGutter(true);
  updateCursorReadout();
  selectTab('statements');
  compileNow();
  showToast(t('starterLoadedToast'));
  els.editor.focus();
}

function detectIndexes(source) {
  const found = [];
  const seen = new Set();
  for (const rawLine of source.split('\n')) {
    const line = rawLine.replace(/\/\/.*$/, '');
    const match = /\bindex\s+([A-Z][A-Z0-9_]*)\s+for\s+[A-Z][A-Z0-9_]*\s*;/.exec(line);
    if (match && !seen.has(match[1])) {
      seen.add(match[1]);
      found.push(match[1]);
    }
  }
  return found;
}

function syncIndexOptions(source) {
  const indexes = detectIndexes(source);
  if (state.inflationIndex && !indexes.includes(state.inflationIndex)) {
    state.inflationIndex = '';
  }

  const opts = [];
  const noneOpt = document.createElement('option');
  noneOpt.value = '';
  noneOpt.textContent = t('indexNone');
  noneOpt.selected = state.inflationIndex === '';
  opts.push(noneOpt);

  for (const idx of indexes) {
    const opt = document.createElement('option');
    opt.value = idx;
    opt.textContent = idx;
    opt.selected = state.inflationIndex === idx;
    opts.push(opt);
  }
  els.inflationIndexSelect.replaceChildren(...opts);
  els.inflationIndexSelect.value = state.inflationIndex;
}

function syncControlInputs() {
  els.asOfInput.value = state.asOf;
  els.clearDateBtn.hidden = !state.asOf;
  els.modeReported.setAttribute('aria-pressed', String(state.mode === 'reported'));
  els.modeRestated.setAttribute('aria-pressed', String(state.mode === 'restated'));
  els.costCentersToggle.checked = state.byCostCenter;
  syncIndexOptions(els.editor.value);
}

function selectTab(tabId, { moveFocus = false } = {}) {
  if (!TAB_IDS.includes(tabId)) return;
  state.activeTab = tabId;
  for (const id of TAB_IDS) {
    const active = id === tabId;
    const tab = els.tabs[id];
    const panel = els.panels[id];
    tab.setAttribute('aria-selected', String(active));
    tab.tabIndex = active ? 0 : -1;
    panel.hidden = !active;
    if (active) {
      panel.setAttribute('tabindex', '0');
      if (moveFocus) tab.focus();
      tab.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    } else {
      panel.removeAttribute('tabindex');
    }
  }
}

function loadPreset(presetId, { announce = false } = {}) {
  const preset = PRESETS.find((p) => p.id === presetId) ?? PRESETS[0];
  state.presetId = preset.id;
  state.asOf = preset.defaults.asOf;
  state.mode = preset.defaults.mode;
  state.byCostCenter = preset.defaults.byCostCenter;
  state.inflationIndex = preset.defaults.inflationIndex;
  state.errorHighlightLine = null;

  els.presetSelect.value = preset.id;
  els.editor.value = preset.code;
  syncControlInputs();
  updateGutter();
  updateCursorReadout();
  selectTab(preset.defaults.tab);
  compileNow();
  if (announce) showToast(t('resetToast'));
}

function getCursorLineCol() {
  const pos = els.editor.selectionStart ?? 0;
  const before = els.editor.value.slice(0, pos);
  const lines = before.split('\n');
  return { line: lines.length, col: lines[lines.length - 1].length + 1 };
}

function updateCursorReadout() {
  const { line, col } = getCursorLineCol();
  els.cursorPos.textContent = t('cursorPos', { line, col });
  updateGutterActiveLine(line);
}

function updateGutterActiveLine(activeLine) {
  const spans = els.lineGutter.children;
  for (let i = 0; i < spans.length; i += 1) {
    const lineNum = i + 1;
    spans[i].classList.toggle('active', lineNum === activeLine);
    spans[i].classList.toggle('error-highlight', lineNum === state.errorHighlightLine);
  }
}

function updateGutter(force = false) {
  const text = els.editor.value;
  const lines = text.split('\n');
  const cs = getComputedStyle(els.editor);
  const padLeft = Number.parseFloat(cs.paddingLeft) || 0;
  const padRight = Number.parseFloat(cs.paddingRight) || 0;
  const contentWidth = Math.max(0, els.editor.clientWidth - padLeft - padRight);
  const key = `${contentWidth.toFixed(2)}|${text}`;
  const { line: activeLine } = getCursorLineCol();

  if (!force && key === state.lastGutterKey) {
    updateGutterActiveLine(activeLine);
    els.lineGutter.scrollTop = els.editor.scrollTop;
    return;
  }
  state.lastGutterKey = key;

  let heights = null;
  if (contentWidth > 0 && els.editorMirror) {
    els.editorMirror.style.width = `${contentWidth}px`;
    const mirrorNodes = [];
    for (const line of lines) {
      const div = document.createElement('div');
      div.className = 'editor-mirror-line';
      div.textContent = line.length === 0 ? '\u200b' : line;
      mirrorNodes.push(div);
    }
    els.editorMirror.replaceChildren(...mirrorNodes);
    heights = mirrorNodes.map((n) => n.getBoundingClientRect().height);
  }

  const gutterNodes = [];
  for (let i = 1; i <= lines.length; i += 1) {
    const span = document.createElement('span');
    span.className = 'gutter-line';
    if (i === activeLine) span.classList.add('active');
    if (i === state.errorHighlightLine) span.classList.add('error-highlight');
    if (heights) {
      span.style.height = `${heights[i - 1]}px`;
    }
    span.textContent = String(i);
    gutterNodes.push(span);
  }
  els.lineGutter.replaceChildren(...gutterNodes);
  els.lineGutter.scrollTop = els.editor.scrollTop;
}

function scheduleCompile() {
  clearTimeout(state.debounceTimer);
  state.debounceTimer = setTimeout(() => {
    compileNow();
  }, DEBOUNCE_MS);
}

function compileNow() {
  if (!state.wasmReady) {
    renderCurrentState();
    return;
  }

  const source = els.editor.value;
  syncIndexOptions(source);

  const options = {
    as_of: state.asOf || null,
    mode: state.mode,
    by_cost_center: state.byCostCenter,
    inflation_index: state.inflationIndex || null,
  };

  try {
    state.lastResult = run_qayd_with_options(source, options);
    state.wasmError = null;
  } catch (err) {
    state.lastResult = null;
    state.wasmError = err instanceof Error ? err.message : String(err);
  }
  renderCurrentState();
}

function renderCurrentState() {
  if (!state.wasmReady) {
    els.statusBadge.className = state.wasmError
      ? 'status-badge status-err'
      : 'status-badge status-loading';
    els.statusBadge.textContent = state.wasmError ? t('statusLoadFailed') : t('statusLoading');
    els.statusStats.replaceChildren();
    if (state.wasmError) {
      els.resultsView.hidden = true;
      els.errorView.hidden = false;
      const card = el('div', 'error-card');
      card.append(
        el('strong', 'error-heading', t('statusLoadFailed')),
        el('p', 'error-message', `${t('wasmInitErrBody')} (${state.wasmError})`),
      );
      els.errorView.replaceChildren(card);
    }
    return;
  }

  if (state.wasmError) {
    els.statusBadge.className = 'status-badge status-err';
    els.statusBadge.textContent = t('statusFailedOne');
    els.statusStats.replaceChildren();
    els.resultsView.hidden = true;
    els.errorView.hidden = false;
    const card = el('div', 'error-card');
    card.append(el('p', 'error-message', state.wasmError));
    els.errorView.replaceChildren(card);
    return;
  }

  const result = state.lastResult;
  if (!result) return;

  if (!result.ok) {
    els.erosionTabDot.hidden = true;
    const errors = Array.isArray(result.errors)
      ? result.errors
      : [{ kind: 'Error', message: result.error ?? 'Unknown error' }];
    els.statusBadge.className = 'status-badge status-err';
    els.statusBadge.textContent =
      errors.length === 1
        ? t('statusFailedOne')
        : t('statusFailedMany', { count: errors.length });
    els.statusStats.replaceChildren();

    els.resultsView.hidden = true;
    els.errorView.hidden = false;
    renderErrors(errors);
    return;
  }

  state.errorHighlightLine = null;
  updateGutterActiveLine(getCursorLineCol().line);

  els.statusBadge.className = 'status-badge status-ok';
  els.statusBadge.textContent = t('statusCompiledOk');
  renderStats(result.stats);

  const hasErosion = Boolean(result.financial_statements?.inflation_report?.silent_capital_erosion);
  els.erosionTabDot.hidden = !hasErosion;

  els.errorView.hidden = true;
  els.resultsView.hidden = false;

  renderTrialBalance(result.trial_balance);
  renderFinancialStatements(result.financial_statements);
  renderCostCenters(result.financial_statements);
  renderInflationAudit(result.financial_statements);
}

function renderStats(stats) {
  if (!stats) {
    els.statusStats.replaceChildren();
    return;
  }
  const items = [
    t('stat_units', { n: stats.units }),
    t('stat_accounts', { n: stats.accounts }),
    t('stat_cost_centers', { n: stats.cost_centers }),
    t('stat_indexes', { n: stats.indexes }),
    t('stat_transactions', { n: stats.transactions }),
    t('stat_adjustments', { n: stats.adjustments }),
    t('stat_closes', { n: stats.closes }),
  ];
  els.statusStats.replaceChildren(...items.map((label) => el('span', 'stat-pill', label)));
}

function renderErrors(errors) {
  const header = el('div', 'error-header');
  header.append(
    el(
      'h3',
      'error-heading',
      errors.length === 1
        ? t('errorHeadingOne')
        : t('errorHeadingMany', { count: errors.length }),
    ),
    el('p', 'error-subheading', t('errorSubheading')),
  );

  const list = el('div', 'error-list');
  for (const err of errors) {
    const hasSpan = Boolean(err.span?.start?.line);
    const card = document.createElement(hasSpan ? 'button' : 'div');
    card.className = hasSpan ? 'error-card clickable' : 'error-card';
    if (hasSpan) {
      card.type = 'button';
      card.addEventListener('click', () => jumpToSpan(err.span));
    }

    const top = el('div', 'error-card-top');
    top.append(el('span', 'err-kind-badge', err.kind ?? 'Error'));
    if (hasSpan) {
      top.append(
        el(
          'span',
          'err-loc-badge',
          t('lineColBadge', { line: err.span.start.line, col: err.span.start.column }),
        ),
        el('span', 'err-jump-hint', t('jumpHint')),
      );
    } else {
      top.append(el('span', 'err-loc-badge', t('noLocationBadge')));
    }

    card.append(top, el('p', 'error-message', formatQaydError(err, state.lang)));
    list.append(card);
  }

  els.errorView.replaceChildren(header, list);
}

function offsetForLineCol(text, line, col) {
  const lines = text.split('\n');
  const clampedLine = Math.max(1, Math.min(line, lines.length));
  let offset = 0;
  for (let i = 0; i < clampedLine - 1; i += 1) {
    offset += lines[i].length + 1;
  }
  const lineLen = lines[clampedLine - 1].length;
  const clampedCol = Math.max(1, Math.min(col, lineLen + 1));
  return { offset: offset + (clampedCol - 1), line: clampedLine, lineLen };
}

function jumpToSpan(span) {
  const text = els.editor.value;
  const startInfo = offsetForLineCol(text, span.start.line, span.start.column);
  let endOffset = startInfo.offset;

  if (span.end?.line && span.end?.column) {
    const endInfo = offsetForLineCol(text, span.end.line, span.end.column);
    if (endInfo.offset > startInfo.offset) {
      endOffset = endInfo.offset;
    }
  }
  if (endOffset === startInfo.offset) {
    endOffset = startInfo.offset + Math.max(1, startInfo.lineLen - (span.start.column - 1));
  }

  state.errorHighlightLine = startInfo.line;
  els.editor.focus();
  els.editor.setSelectionRange(startInfo.offset, Math.min(endOffset, text.length));

  const computed = getComputedStyle(els.editor);
  const lineHeight = Number.parseFloat(computed.lineHeight) || 21.45;
  const padTop = Number.parseFloat(computed.paddingTop) || 0;
  const gutterLine = els.lineGutter.children[startInfo.line - 1];
  const targetTop = gutterLine
    ? Math.max(0, gutterLine.offsetTop - padTop - lineHeight * 3)
    : Math.max(0, (startInfo.line - 4) * lineHeight);
  els.editor.scrollTop = targetTop;
  els.lineGutter.scrollTop = targetTop;
  updateCursorReadout();
}

function formatKindNormal(acc) {
  const kindLabel = t(`kind_${acc.kind}`);
  if (!acc.normal_side) return kindLabel;
  return `${kindLabel} / ${t(`normal_${acc.normal_side}`)}`;
}

function isNegativeDecimal(val) {
  return typeof val === 'string' && val.startsWith('-') && /[1-9]/.test(val);
}

function isPositiveDecimal(val) {
  return typeof val === 'string' && !val.startsWith('-') && /[1-9]/.test(val);
}

function createMetaBar(asOf, mode) {
  const bar = el('div', 'section-meta-bar');
  bar.append(
    el('span', 'meta-chip', t('asOfMeta', { date: asOf ?? t('latestDateLabel') })),
    el('span', 'meta-chip', mode === 'restated' ? t('modeRestated') : t('modeReported')),
  );
  return bar;
}

function buildAccountTable(accounts, captionText, footerRow) {
  const wrapper = el('div', 'table-wrapper');
  wrapper.tabIndex = 0;
  wrapper.setAttribute('role', 'region');
  wrapper.setAttribute('aria-label', captionText);

  const table = el('table', 'data-table');
  const thead = document.createElement('thead');
  const headRow = document.createElement('tr');
  const headers = [
    { text: t('colAccount'), num: false },
    { text: t('colTypeNormal'), num: false },
    { text: t('colDebits'), num: true },
    { text: t('colCredits'), num: true },
    { text: t('colNetBalance'), num: true },
  ];
  for (const h of headers) {
    const th = el('th', h.num ? 'num' : '', h.text);
    th.scope = 'col';
    headRow.append(th);
  }
  thead.append(headRow);
  table.append(thead);

  const tbody = document.createElement('tbody');
  if (accounts.length === 0) {
    const tr = document.createElement('tr');
    const td = el('td', 'unallocated-label', t('noUnitRows'));
    td.colSpan = 5;
    tr.append(td);
    tbody.append(tr);
  } else {
    for (const acc of accounts) {
      const tr = document.createElement('tr');
      const nameTh = el('th', 'mono', acc.account);
      nameTh.scope = 'row';
      const typeTd = document.createElement('td');
      typeTd.append(el('span', 'kind-tag', formatKindNormal(acc)));
      const netClass = isNegativeDecimal(acc.net_balance) ? 'num num-neg' : 'num';
      tr.append(
        nameTh,
        typeTd,
        el('td', 'num', acc.debit_total),
        el('td', 'num', acc.credit_total),
        el('td', netClass, acc.net_balance),
      );
      tbody.append(tr);
    }
  }
  table.append(tbody);

  if (footerRow) {
    const tfoot = document.createElement('tfoot');
    const tr = document.createElement('tr');
    const labelTh = el('th', '', t('colTotal'));
    labelTh.scope = 'row';
    labelTh.colSpan = 2;
    const statusTd = document.createElement('td');
    statusTd.append(
      el(
        'span',
        footerRow.isBalanced ? 'pill-balanced' : 'pill-unbalanced',
        footerRow.isBalanced ? t('balancedBadge') : t('unbalancedBadge'),
      ),
    );
    tr.append(
      labelTh,
      el('td', 'num', footerRow.debits),
      el('td', 'num', footerRow.credits),
      statusTd,
    );
    tfoot.append(tr);
    table.append(tfoot);
  }

  wrapper.append(table);
  return wrapper;
}

function renderTrialBalance(tb) {
  const container = els.contents['trial-balance'];
  if (!tb || !tb.by_unit) {
    container.replaceChildren(el('p', 'empty-state-body', t('emptyLedgerHint')));
    return;
  }

  const children = [createMetaBar(tb.as_of, tb.mode)];
  for (const unitTb of Object.values(tb.by_unit)) {
    const card = el('article', 'unit-card');
    const header = el('div', 'unit-card-header');
    header.append(el('h3', 'unit-card-title', t('unitLabel', { unit: unitTb.unit })));

    const meta = el('div', 'unit-card-meta');
    meta.append(
      el('span', 'mono', t('precisionMeta', { precision: unitTb.precision })),
      el(
        'span',
        unitTb.is_balanced ? 'pill-balanced' : 'pill-unbalanced',
        unitTb.is_balanced ? t('balancedBadge') : t('unbalancedBadge'),
      ),
    );
    header.append(meta);

    card.append(
      header,
      buildAccountTable(unitTb.accounts, `${t('tabTrialBalance')} ${unitTb.unit}`, {
        debits: unitTb.total_debits,
        credits: unitTb.total_credits,
        isBalanced: unitTb.is_balanced,
      }),
    );
    children.push(card);
  }

  container.replaceChildren(...children);
}

function renderFinancialStatements(fs) {
  const container = els.contents.statements;
  if (!fs) {
    container.replaceChildren(el('p', 'empty-state-body', t('emptyLedgerHint')));
    return;
  }

  const children = [createMetaBar(fs.as_of, fs.mode)];

  // Balance Sheet
  const bsGroup = el('section', 'statement-group');
  const bsHeader = el('div', 'statement-group-header');
  bsHeader.append(
    el('h3', 'statement-group-title', t('balanceSheetHeading')),
    el('span', 'statement-group-sub', t('balanceSheetSub')),
  );
  bsGroup.append(bsHeader);

  for (const bs of Object.values(fs.balance_sheet ?? {})) {
    const card = el('article', 'unit-card');
    const header = el('div', 'unit-card-header');
    header.append(el('h4', 'unit-card-title', t('unitLabel', { unit: bs.unit })));
    const combined = [...(bs.stock_accounts ?? []), ...(bs.clearing_accounts ?? [])];
    const strip = el('div', 'card-summary-strip');
    const dSpan = el('span');
    dSpan.append(`${t('stockDebitNet')}: `, el('strong', '', `${bs.total_debit_normal_net} ${bs.unit}`));
    const cSpan = el('span');
    cSpan.append(`${t('stockCreditNet')}: `, el('strong', '', `${bs.total_credit_normal_net} ${bs.unit}`));
    const clSpan = el('span');
    clSpan.append(`${t('clearingNetDebit')}: `, el('strong', '', `${bs.clearing_net_debit} ${bs.unit}`));
    strip.append(dSpan, cSpan, clSpan);

    card.append(header, buildAccountTable(combined, `${t('balanceSheetHeading')} ${bs.unit}`), strip);
    bsGroup.append(card);
  }
  children.push(bsGroup);

  // Income Statement
  const isGroup = el('section', 'statement-group');
  const isHeader = el('div', 'statement-group-header');
  isHeader.append(
    el('h3', 'statement-group-title', t('incomeStatementHeading')),
    el('span', 'statement-group-sub', t('incomeStatementSub')),
  );
  isGroup.append(isHeader);

  for (const is of Object.values(fs.income_statement ?? {})) {
    const card = el('article', 'unit-card');
    const header = el('div', 'unit-card-header');
    header.append(el('h4', 'unit-card-title', t('unitLabel', { unit: is.unit })));
    const strip = el('div', 'card-summary-strip');
    const rSpan = el('span');
    rSpan.append(`${t('colRevenues')}: `, el('strong', '', `${is.total_revenue} ${is.unit}`));
    const eSpan = el('span');
    eSpan.append(`${t('colExpenses')}: `, el('strong', '', `${is.total_expenses} ${is.unit}`));
    const nSpan = el('span');
    const netEl = el('strong', isNegativeDecimal(is.net_income) ? 'num-neg' : 'num-pos', `${is.net_income} ${is.unit}`);
    nSpan.append(`${t('colNetIncome')}: `, netEl);
    strip.append(rSpan, eSpan, nSpan);

    card.append(header, buildAccountTable(is.flow_accounts ?? [], `${t('incomeStatementHeading')} ${is.unit}`), strip);
    isGroup.append(card);
  }
  children.push(isGroup);

  container.replaceChildren(...children);
}

function parseScaledBigInt(decStr, scale) {
  const neg = decStr.startsWith('-');
  const clean = neg ? decStr.slice(1) : decStr;
  const [intPart = '0', fracPart = ''] = clean.split('.');
  const padded = fracPart.padEnd(scale, '0').slice(0, scale);
  const val = BigInt(`${intPart}${padded}`);
  return neg ? -val : val;
}

function formatScaledBigInt(val, scale) {
  const neg = val < 0n;
  const abs = neg ? -val : val;
  const s = abs.toString().padStart(scale + 1, '0');
  const formatted = scale === 0 ? s : `${s.slice(0, -scale)}.${s.slice(-scale)}`;
  return neg ? `-${formatted}` : formatted;
}

function renderCostCenters(fs) {
  const container = els.contents['cost-centers'];

  if (!state.byCostCenter) {
    const empty = el('div', 'empty-state');
    empty.append(
      el('h3', 'empty-state-title', t('costCenterDisabledTitle')),
      el('p', 'empty-state-body', t('costCenterDisabledBody')),
    );
    const btn = el('button', 'btn btn-primary-soft', t('enableCostCentersBtn'));
    btn.type = 'button';
    btn.addEventListener('click', () => {
      state.byCostCenter = true;
      els.costCentersToggle.checked = true;
      compileNow();
    });
    const actions = el('div', 'empty-state-actions');
    actions.append(btn);
    empty.append(actions);
    container.replaceChildren(empty);
    return;
  }

  const rows = fs?.cost_center_report ?? [];
  if (rows.length === 0) {
    const empty = el('div', 'empty-state');
    empty.append(
      el('h3', 'empty-state-title', t('costCenterEmptyTitle')),
      el('p', 'empty-state-body', t('costCenterEmptyBody')),
    );
    container.replaceChildren(empty);
    return;
  }

  const byUnit = Object.groupBy(rows, (r) => r.unit);
  const children = [createMetaBar(fs.as_of, fs.mode)];

  for (const unit of Object.keys(byUnit).toSorted()) {
    const unitRows = byUnit[unit];
    const isStatement = fs.income_statement?.[unit];
    const scale = isStatement?.precision ?? 2;

    let totalRev = 0n;
    let totalExp = 0n;
    let totalNet = 0n;

    const card = el('article', 'unit-card');
    const header = el('div', 'unit-card-header');
    header.append(el('h3', 'unit-card-title', t('unitLabel', { unit })));

    const wrapper = el('div', 'table-wrapper');
    wrapper.tabIndex = 0;
    wrapper.setAttribute('role', 'region');
    wrapper.setAttribute('aria-label', `${t('tabCostCenters')} ${unit}`);

    const table = el('table', 'data-table');
    const thead = document.createElement('thead');
    const hr = document.createElement('tr');
    for (const h of [
      { text: t('colCostCenter'), num: false },
      { text: t('colRevenues'), num: true },
      { text: t('colExpenses'), num: true },
      { text: t('colNetIncome'), num: true },
    ]) {
      const th = el('th', h.num ? 'num' : '', h.text);
      th.scope = 'col';
      hr.append(th);
    }
    thead.append(hr);
    table.append(thead);

    const tbody = document.createElement('tbody');
    for (const r of unitRows) {
      totalRev += parseScaledBigInt(r.revenues, scale);
      totalExp += parseScaledBigInt(r.expenses, scale);
      totalNet += parseScaledBigInt(r.net_income, scale);

      const tr = document.createElement('tr');
      const isUnalloc = r.cost_center === 'Unallocated';
      const ccTh = el(
        'th',
        isUnalloc ? 'unallocated-label' : '',
        isUnalloc ? t('unallocatedLabel') : r.cost_center,
      );
      ccTh.scope = 'row';
      const netCls = isNegativeDecimal(r.net_income)
        ? 'num num-neg'
        : isPositiveDecimal(r.net_income)
          ? 'num num-pos'
          : 'num';
      tr.append(
        ccTh,
        el('td', 'num', r.revenues),
        el('td', 'num', r.expenses),
        el('td', netCls, r.net_income),
      );
      tbody.append(tr);
    }
    table.append(tbody);

    const sumRevStr = formatScaledBigInt(totalRev, scale);
    const sumExpStr = formatScaledBigInt(totalExp, scale);
    const sumNetStr = formatScaledBigInt(totalNet, scale);

    const tfoot = document.createElement('tfoot');
    const fr = document.createElement('tr');
    const totalTh = el('th', '', t('colTotal'));
    totalTh.scope = 'row';
    fr.append(
      totalTh,
      el('td', 'num', sumRevStr),
      el('td', 'num', sumExpStr),
      el('td', 'num', sumNetStr),
    );
    tfoot.append(fr);
    table.append(tfoot);
    wrapper.append(table);

    const expectedNet = isStatement ? parseScaledBigInt(isStatement.net_income, scale) : totalNet;
    const diff = totalNet - expectedNet;
    const strip = el('div', 'card-summary-strip');
    strip.append(
      el(
        'span',
        diff === 0n ? 'reconcile-ok' : 'reconcile-bad',
        diff === 0n
          ? t('reconciledLabel', { value: sumNetStr, unit })
          : t('reconciliationMismatch', { value: formatScaledBigInt(diff, scale), unit }),
      ),
    );

    card.append(header, wrapper, strip);
    children.push(card);
  }

  container.replaceChildren(...children);
}

function renderInflationAudit(fs) {
  const container = els.contents.inflation;
  const inf = fs?.inflation_report;

  if (!inf) {
    const empty = el('div', 'empty-state');
    empty.append(
      el('h3', 'empty-state-title', t('inflationEmptyTitle')),
      el('p', 'empty-state-body', t('inflationEmptyBody')),
    );
    const actions = el('div', 'empty-state-actions');
    const detected = detectIndexes(els.editor.value);
    if (detected.length > 0) {
      const btn = el(
        'button',
        'btn btn-primary-soft',
        t('inflationSelectFirstBtn', { index: detected[0] }),
      );
      btn.type = 'button';
      btn.addEventListener('click', () => {
        state.inflationIndex = detected[0];
        els.inflationIndexSelect.value = detected[0];
        compileNow();
      });
      actions.append(btn);
    } else {
      const btn = el('button', 'btn btn-primary-soft', t('inflationLoadPresetBtn'));
      btn.type = 'button';
      btn.addEventListener('click', () => loadPreset('inflation_costing'));
      actions.append(btn);
    }
    empty.append(actions);
    container.replaceChildren(empty);
    return;
  }

  const children = [];

  const banner = el(
    'div',
    inf.silent_capital_erosion ? 'audit-banner audit-banner-danger' : 'audit-banner audit-banner-safe',
  );
  banner.append(
    el(
      'h3',
      'audit-banner-title',
      inf.silent_capital_erosion ? t('erosionAlertTitle') : t('capitalPreservedTitle'),
    ),
    el(
      'p',
      'audit-banner-body',
      inf.silent_capital_erosion
        ? t('erosionAlertBody', {
            nominal: inf.nominal_net_income,
            nmgl: inf.net_monetary_gain_loss,
            real: inf.real_comprehensive_profit,
            unit: inf.unit,
          })
        : t('capitalPreservedBody', {
            real: inf.real_comprehensive_profit,
            nominal: inf.nominal_net_income,
            rate: inf.cutoff_index_rate,
            unit: inf.unit,
          }),
    ),
  );
  children.push(banner);

  children.push(
    el(
      'p',
      'meta-chip',
      t('cppMetaLine', {
        index: inf.index,
        unit: inf.unit,
        date: inf.as_of,
        rate: inf.cutoff_index_rate,
      }),
    ),
  );

  const metrics = [
    { key: 'metricNominalMonetary', value: inf.nominal_net_monetary_position },
    { key: 'metricRestatedMonetary', value: inf.restated_net_monetary_position },
    {
      key: 'metricNmgl',
      value: inf.net_monetary_gain_loss,
      tone: isNegativeDecimal(inf.net_monetary_gain_loss)
        ? 'danger'
        : isPositiveDecimal(inf.net_monetary_gain_loss)
          ? 'accent'
          : '',
    },
    { key: 'metricNominalIncome', value: inf.nominal_net_income },
    { key: 'metricRestatedProfit', value: inf.restated_operating_profit },
    {
      key: 'metricRealProfit',
      value: inf.real_comprehensive_profit,
      tone: isNegativeDecimal(inf.real_comprehensive_profit)
        ? 'danger'
        : isPositiveDecimal(inf.real_comprehensive_profit)
          ? 'accent'
          : '',
    },
    { key: 'metricNominalEquity', value: inf.nominal_equity_base },
    { key: 'metricRestatedEquity', value: inf.restated_equity_baseline },
    { key: 'metricCapitalGap', value: inf.capital_maintenance_gap },
  ];

  const grid = el('div', 'metrics-grid');
  for (const m of metrics) {
    const cls = m.tone ? `metric-card highlight-${m.tone}` : 'metric-card';
    const card = el('div', cls);
    const valRow = el('div', 'metric-value-row');
    const valCls =
      m.tone === 'danger'
        ? 'metric-value num-neg'
        : m.tone === 'accent'
          ? 'metric-value num-pos'
          : 'metric-value';
    valRow.append(el('span', valCls, m.value), el('span', 'metric-unit', inf.unit));
    card.append(el('span', 'metric-label', t(m.key)), valRow);
    grid.append(card);
  }
  children.push(grid);

  container.replaceChildren(...children);
}

function bindEvents() {
  els.langEn.addEventListener('click', () => {
    state.lang = 'en';
    saveLang('en');
    applyLanguage();
  });

  els.langAr.addEventListener('click', () => {
    state.lang = 'ar';
    saveLang('ar');
    applyLanguage();
  });

  els.presetSelect.addEventListener('change', (e) => {
    loadPreset(e.target.value);
  });

  els.resetBtn.addEventListener('click', () => {
    if (state.presetId === 'starter') {
      loadStarterExample();
    } else {
      loadPreset(state.presetId, { announce: true });
    }
  });

  els.guideBtn.addEventListener('click', openGuideModal);
  els.guideCloseX.addEventListener('click', () => closeGuideModal());
  els.guideCloseBtn.addEventListener('click', () => closeGuideModal());
  els.guideLoadStarterBtn.addEventListener('click', loadStarterExample);
  els.guideDialog.addEventListener('click', (e) => {
    if (e.target === els.guideDialog) {
      closeGuideModal();
    }
  });
  els.guideDialog.addEventListener('close', () => {
    if (document.activeElement === document.body) {
      els.guideBtn.focus();
    }
  });

  els.copyBtn.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(els.editor.value);
      els.copyBtnLabel.textContent = t('copiedBtn');
      showToast(t('copyToast'));
      setTimeout(() => {
        els.copyBtnLabel.textContent = t('copyBtn');
      }, 1600);
    } catch {
      showToast(t('copyFailToast'));
    }
  });

  els.shareBtn.addEventListener('click', async () => {
    const payload = {
      code: els.editor.value,
      asOf: state.asOf,
      mode: state.mode,
      byCostCenter: state.byCostCenter,
      inflationIndex: state.inflationIndex,
      tab: state.activeTab,
    };
    const encoded = encodeSharePayload(payload);
    const url = new URL(window.location.href);
    url.hash = `q=${encoded}`;
    history.replaceState(null, '', url.toString());
    try {
      await navigator.clipboard.writeText(url.toString());
      els.shareBtnLabel.textContent = t('sharedBtn');
      showToast(t('shareToast'));
      setTimeout(() => {
        els.shareBtnLabel.textContent = t('shareBtn');
      }, 1600);
    } catch {
      showToast(t('copyFailToast'));
    }
  });

  els.editor.addEventListener('input', () => {
    state.errorHighlightLine = null;
    updateGutter();
    updateCursorReadout();
    scheduleCompile();
  });

  els.editor.addEventListener('scroll', () => {
    els.lineGutter.scrollTop = els.editor.scrollTop;
  });

  for (const evt of ['click', 'keyup', 'select']) {
    els.editor.addEventListener(evt, updateCursorReadout);
  }

  els.editor.addEventListener('keydown', (e) => {
    if (e.key !== 'Tab') return;
    e.preventDefault();
    const start = els.editor.selectionStart;
    const end = els.editor.selectionEnd;
    const value = els.editor.value;

    if (e.shiftKey) {
      const lineStart = value.lastIndexOf('\n', Math.max(0, start - 1)) + 1;
      const prefix = value.slice(lineStart, lineStart + 4);
      const removeLen = prefix.match(/^ {1,4}/)?.[0].length ?? 0;
      if (removeLen > 0) {
        els.editor.value = value.slice(0, lineStart) + value.slice(lineStart + removeLen);
        els.editor.selectionStart = Math.max(lineStart, start - removeLen);
        els.editor.selectionEnd = Math.max(lineStart, end - removeLen);
        updateGutter();
        updateCursorReadout();
        scheduleCompile();
      }
      return;
    }

    els.editor.value = `${value.slice(0, start)}    ${value.slice(end)}`;
    els.editor.selectionStart = start + 4;
    els.editor.selectionEnd = start + 4;
    updateGutter();
    updateCursorReadout();
    scheduleCompile();
  });

  els.asOfInput.addEventListener('change', (e) => {
    state.asOf = e.target.value;
    els.clearDateBtn.hidden = !state.asOf;
    compileNow();
  });

  els.clearDateBtn.addEventListener('click', () => {
    state.asOf = '';
    els.asOfInput.value = '';
    els.clearDateBtn.hidden = true;
    compileNow();
  });

  els.modeReported.addEventListener('click', () => {
    if (state.mode === 'reported') return;
    state.mode = 'reported';
    syncControlInputs();
    compileNow();
  });

  els.modeRestated.addEventListener('click', () => {
    if (state.mode === 'restated') return;
    state.mode = 'restated';
    syncControlInputs();
    compileNow();
  });

  els.costCentersToggle.addEventListener('change', (e) => {
    state.byCostCenter = e.target.checked;
    compileNow();
  });

  els.inflationIndexSelect.addEventListener('change', (e) => {
    state.inflationIndex = e.target.value;
    compileNow();
  });

  for (const id of TAB_IDS) {
    els.tabs[id].addEventListener('click', () => selectTab(id));
  }

  els.tablist.addEventListener('keydown', (e) => {
    const idx = TAB_IDS.indexOf(state.activeTab);
    if (idx === -1) return;
    const isRtl = document.documentElement.dir === 'rtl';
    let nextIdx = null;
    if (e.key === 'ArrowRight') nextIdx = (idx + (isRtl ? -1 : 1) + TAB_IDS.length) % TAB_IDS.length;
    if (e.key === 'ArrowLeft') nextIdx = (idx + (isRtl ? 1 : -1) + TAB_IDS.length) % TAB_IDS.length;
    if (e.key === 'Home') nextIdx = 0;
    if (e.key === 'End') nextIdx = TAB_IDS.length - 1;
    if (nextIdx !== null) {
      e.preventDefault();
      selectTab(TAB_IDS[nextIdx], { moveFocus: true });
    }
  });

  if (typeof ResizeObserver !== 'undefined') {
    const ro = new ResizeObserver(() => {
      cancelAnimationFrame(state.gutterRaf);
      state.gutterRaf = requestAnimationFrame(() => updateGutter());
    });
    ro.observe(els.editor);
  }
}

async function boot() {
  populatePresetSelect();
  bindEvents();

  const shared = decodeSharePayload(window.location.hash);
  if (shared) {
    els.editor.value = shared.code;
    state.asOf = typeof shared.asOf === 'string' ? shared.asOf : '';
    state.mode = shared.mode === 'reported' ? 'reported' : 'restated';
    state.byCostCenter = Boolean(shared.byCostCenter);
    state.inflationIndex = typeof shared.inflationIndex === 'string' ? shared.inflationIndex : '';
    state.activeTab = TAB_IDS.includes(shared.tab) ? shared.tab : 'statements';
    syncControlInputs();
    updateGutter(true);
    selectTab(state.activeTab);
  } else {
    const preset = PRESETS[0];
    els.editor.value = preset.code;
    syncControlInputs();
    updateGutter(true);
    selectTab(preset.defaults.tab);
  }

  applyLanguage();
  document.fonts?.ready?.then(() => updateGutter(true));

  try {
    await init();
    state.wasmReady = true;
    compileNow();
  } catch (err) {
    state.wasmReady = false;
    state.wasmError = err instanceof Error ? err.message : String(err);
    renderCurrentState();
  }
}

boot();
