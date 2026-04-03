/* tslint:disable */
/* eslint-disable */

export class Agent {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
}

export class Game {
    free(): void;
    [Symbol.dispose](): void;
    add_agent(): void;
    agent_count(): number;
    clear_memory(): void;
    constructor(canvas_id: string);
    remove_agent(): void;
    set_glow_size(value: number): void;
    set_memory_blend(value: boolean): void;
    set_memory_decay(value: number): void;
    set_speed_multiplier(value: number): void;
    set_trail_length(value: number): void;
    tick(delta: number): void;
    toggle_memory_blend(): void;
}

export function main(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_agent_free: (a: number, b: number) => void;
    readonly __wbg_game_free: (a: number, b: number) => void;
    readonly game_add_agent: (a: number) => void;
    readonly game_agent_count: (a: number) => number;
    readonly game_clear_memory: (a: number) => void;
    readonly game_new: (a: number, b: number) => number;
    readonly game_remove_agent: (a: number) => void;
    readonly game_set_glow_size: (a: number, b: number) => void;
    readonly game_set_memory_blend: (a: number, b: number) => void;
    readonly game_set_memory_decay: (a: number, b: number) => void;
    readonly game_set_speed_multiplier: (a: number, b: number) => void;
    readonly game_set_trail_length: (a: number, b: number) => void;
    readonly game_tick: (a: number, b: number) => void;
    readonly game_toggle_memory_blend: (a: number) => void;
    readonly main: () => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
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
