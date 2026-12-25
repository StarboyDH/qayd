/* tslint:disable */
/* eslint-disable */

/**
 * Lexes, parses, and type-checks Qayd source text, returning `{ ok, stats | errors }`.
 */
export function check_qayd(source: string): any;

/**
 * Compiles and evaluates Qayd source text, returning Trial Balance and Financial Statements JSON.
 */
export function run_qayd(source: string, as_of?: string | null, mode?: string | null): any;

/**
 * Compiles and evaluates Qayd source text with v0.2 options (`as_of`, `mode`, `by_cost_center`, `inflation_index`).
 */
export function run_qayd_with_options(source: string, options: any): any;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly check_qayd: (a: number, b: number) => any;
    readonly run_qayd: (a: number, b: number, c: number, d: number, e: number, f: number) => any;
    readonly run_qayd_with_options: (a: number, b: number, c: any) => any;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
