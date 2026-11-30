/**
 * @param {string} path
 * @param {any} body
 * @returns {Promise<any>}
 */
function api2(path, body) {
    const ptr0 = passStringToWasm0(path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.api(ptr0, len0, body);
    return ret;
}
export { api2 as api }

/**
 * @param {any} data
 * @returns {Promise<void>}
 */
export function apply_project_json(data) {
    const ret = wasm.apply_project_json(data);
    return ret;
}

/**
 * @param {string} speaker
 * @param {string} voice
 */
export function assign_voice(speaker, voice) {
    const ptr0 = passStringToWasm0(speaker, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ptr1 = passStringToWasm0(voice, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    wasm.assign_voice(ptr0, len0, ptr1, len1);
}

/**
 * @param {string} speaker
 * @returns {string}
 */
export function assigned_voice(speaker) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ptr0 = passStringToWasm0(speaker, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.assigned_voice(ptr0, len0);
        deferred2_0 = ret[0];
        deferred2_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

/**
 * @returns {object}
 */
export function assignments() {
    const ret = wasm.assignments();
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * @param {any} data
 */
export function auto_issue(data) {
    const ret = wasm.auto_issue(data);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {any} data
 */
export function auto_job(data) {
    const ret = wasm.auto_job(data);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {any} context
 * @returns {Promise<void>}
 */
export function auto_loaded(context) {
    const ret = wasm.auto_loaded(context);
    return ret;
}

export function auto_prepare() {
    const ret = wasm.auto_prepare();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function auto_reset() {
    const ret = wasm.auto_reset();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @returns {Promise<void>}
 */
export function auto_restore() {
    const ret = wasm.auto_restore();
    return ret;
}

/**
 * @param {boolean} use_selection
 * @param {boolean} trial
 * @returns {Promise<void>}
 */
export function auto_start(use_selection, trial) {
    const ret = wasm.auto_start(use_selection, trial);
    return ret;
}

/**
 * @returns {Promise<void>}
 */
export function boot_studio() {
    const ret = wasm.boot_studio();
    return ret;
}

export function clear_job() {
    wasm.clear_job();
}

/**
 * @returns {any}
 */
export function current_job() {
    const ret = wasm.current_job();
    return ret;
}

/**
 * @returns {any}
 */
export function default_voice_blend() {
    const ret = wasm.default_voice_blend();
    return ret;
}

/**
 * @param {any} value
 * @param {string} filename
 */
export function download_json(value, filename) {
    const ptr0 = passStringToWasm0(filename, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.download_json(value, ptr0, len0);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {boolean} trial
 * @returns {any}
 */
export function dubbing_request(trial) {
    const ret = wasm.dubbing_request(trial);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * @returns {any}
 */
export function dubbing_settings() {
    const ret = wasm.dubbing_settings();
    return ret;
}

/**
 * @param {string} tag
 * @param {string | null | undefined} class_name
 * @param {any} value
 * @returns {Element}
 */
export function el(tag, class_name, value) {
    const ptr0 = passStringToWasm0(tag, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    var ptr1 = isLikeNone(class_name) ? 0 : passStringToWasm0(class_name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    var len1 = WASM_VECTOR_LEN;
    const ret = wasm.el(ptr0, len0, ptr1, len1, value);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * @returns {any}
 */
export function engines() {
    const ret = wasm.engines();
    return ret;
}

/**
 * @param {string} name
 * @returns {any}
 */
export function first_speaker_line(name) {
    const ptr0 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.first_speaker_line(ptr0, len0);
    return ret;
}

/**
 * @param {any} error
 * @returns {string}
 */
export function friendly_error(error) {
    let deferred1_0;
    let deferred1_1;
    try {
        const ret = wasm.friendly_error(error);
        deferred1_0 = ret[0];
        deferred1_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
    }
}

/**
 * @returns {string}
 */
export function game_engine() {
    let deferred1_0;
    let deferred1_1;
    try {
        const ret = wasm.game_engine();
        deferred1_0 = ret[0];
        deferred1_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
    }
}

/**
 * @returns {string}
 */
export function game_path() {
    let deferred1_0;
    let deferred1_1;
    try {
        const ret = wasm.game_path();
        deferred1_0 = ret[0];
        deferred1_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
    }
}

/**
 * @param {boolean} trial
 * @param {boolean} text_only
 * @returns {Promise<void>}
 */
function generate2(trial, text_only) {
    const ret = wasm.generate(trial, text_only);
    return ret;
}
export { generate2 as generate }

/**
 * @param {string} name
 * @returns {Element}
 */
function icon2(name) {
    const ptr0 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.icon(ptr0, len0);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}
export { icon2 as icon }

/**
 * @returns {Promise<void>}
 */
export function initialize_studio() {
    const ret = wasm.initialize_studio();
    return ret;
}

export function invalidate_project() {
    wasm.invalidate_project();
}

/**
 * @returns {boolean}
 */
export function is_busy() {
    const ret = wasm.is_busy();
    return ret !== 0;
}

/**
 * @returns {boolean}
 */
export function is_demo() {
    const ret = wasm.is_demo();
    return ret !== 0;
}

/**
 * @returns {boolean}
 */
export function is_loading() {
    const ret = wasm.is_loading();
    return ret !== 0;
}

/**
 * @returns {number}
 */
export function line_count() {
    const ret = wasm.line_count();
    return ret >>> 0;
}

/**
 * @param {any} languages
 */
export function load_dubbing_languages(languages) {
    wasm.load_dubbing_languages(languages);
}

/**
 * @returns {Promise<void>}
 */
export function load_dubbing_opencode() {
    const ret = wasm.load_dubbing_opencode();
    return ret;
}

/**
 * @param {boolean} demo
 * @param {any} restored
 * @returns {Promise<void>}
 */
export function load_game(demo, restored) {
    const ret = wasm.load_game(demo, restored);
    return ret;
}

/**
 * @param {string} id
 * @returns {any}
 */
export function lookup(id) {
    const ptr0 = passStringToWasm0(id, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.lookup(ptr0, len0);
    return ret;
}

/**
 * @param {string} engine
 * @param {string} voice
 */
export function mark_model_verified(engine, voice) {
    const ptr0 = passStringToWasm0(engine, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ptr1 = passStringToWasm0(voice, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    const ret = wasm.mark_model_verified(ptr0, len0, ptr1, len1);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {any} context
 * @returns {Promise<void>}
 */
export function models_on_game_loaded(context) {
    const ret = wasm.models_on_game_loaded(context);
    return ret;
}

/**
 * @returns {any}
 */
export function models_snapshot() {
    const ret = wasm.models_snapshot();
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

export function mount_appearance() {
    const ret = wasm.mount_appearance();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function mount_automatic() {
    const ret = wasm.mount_automatic();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function mount_cast() {
    const ret = wasm.mount_cast();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function mount_dialogue() {
    const ret = wasm.mount_dialogue();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function mount_dubbing() {
    const ret = wasm.mount_dubbing();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function mount_jobs() {
    const ret = wasm.mount_jobs();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function mount_material_selects() {
    const ret = wasm.mount_material_selects();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function mount_models() {
    const ret = wasm.mount_models();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function mount_navigation() {
    const ret = wasm.mount_navigation();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function mount_picker() {
    const ret = wasm.mount_picker();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function mount_player() {
    const ret = wasm.mount_player();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function mount_project_io() {
    const ret = wasm.mount_project_io();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function mount_setup() {
    const ret = wasm.mount_setup();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function mount_studio() {
    const ret = wasm.mount_studio();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {any} value
 * @param {string | null} [kind]
 */
function notice2(value, kind) {
    var ptr0 = isLikeNone(kind) ? 0 : passStringToWasm0(kind, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    var len0 = WASM_VECTOR_LEN;
    const ret = wasm.notice(value, ptr0, len0);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}
export { notice2 as notice }

export function open_connection_picker() {
    const ret = wasm.open_connection_picker();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @returns {Promise<void>}
 */
export function open_demo() {
    const ret = wasm.open_demo();
    return ret;
}

/**
 * @param {number} id
 * @returns {Promise<void>}
 */
export function poll_job(id) {
    const ret = wasm.poll_job(id);
    return ret;
}

/**
 * @returns {string | undefined}
 */
export function preferred_target() {
    const ret = wasm.preferred_target();
    let v1;
    if (ret[0] !== 0) {
        v1 = getStringFromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
    }
    return v1;
}

export function preserve_manual_choice() {
    const ret = wasm.preserve_manual_choice();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {any} line
 * @param {boolean} force_synthesis
 * @returns {Promise<void>}
 */
export function preview_audio(line, force_synthesis) {
    const ret = wasm.preview_audio(line, force_synthesis);
    return ret;
}

/**
 * @returns {string}
 */
export function preview_text() {
    let deferred1_0;
    let deferred1_1;
    try {
        const ret = wasm.preview_text();
        deferred1_0 = ret[0];
        deferred1_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
    }
}

export function refresh_dubbing_voices() {
    wasm.refresh_dubbing_voices();
}

/**
 * @returns {Promise<void>}
 */
export function refresh_voices() {
    const ret = wasm.refresh_voices();
    return ret;
}

/**
 * @param {number} id
 */
export function remember_job(id) {
    wasm.remember_job(id);
}

/**
 * @param {Array<any>} voices
 */
export function render_characters(voices) {
    const ret = wasm.render_characters(voices);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function render_job() {
    const ret = wasm.render_job();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function render_lines() {
    const ret = wasm.render_lines();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function render_studio_characters() {
    const ret = wasm.render_studio_characters();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function render_voice_options() {
    const ret = wasm.render_voice_options();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {object | null} [values]
 */
export function replace_assignments(values) {
    wasm.replace_assignments(isLikeNone(values) ? 0 : addToExternrefTable0(values));
}

/**
 * @param {Array<any>} rows
 */
export function replace_lines(rows) {
    wasm.replace_lines(rows);
}

/**
 * @param {Array<any>} rows
 * @param {number} job_id
 */
export function replace_results(rows, job_id) {
    wasm.replace_results(rows, job_id);
}

export function reset_models() {
    const ret = wasm.reset_models();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function reset_project() {
    const ret = wasm.reset_project();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {Response} response
 * @returns {Promise<any>}
 */
export function response_error(response) {
    const ret = wasm.response_error(response);
    return ret;
}

/**
 * @param {any} line
 * @returns {any}
 */
export function result_for(line) {
    const ret = wasm.result_for(line);
    return ret;
}

/**
 * @returns {Array<any>}
 */
export function roster() {
    const ret = wasm.roster();
    return ret;
}

/**
 * @returns {boolean}
 */
export function running() {
    const ret = wasm.running();
    return ret !== 0;
}

/**
 * @param {string} input
 * @returns {string}
 */
export function safe_dubbing_endpoint(input) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ptr0 = passStringToWasm0(input, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.safe_dubbing_endpoint(ptr0, len0);
        deferred2_0 = ret[0];
        deferred2_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

/**
 * @returns {string}
 */
export function selected_voice() {
    let deferred2_0;
    let deferred2_1;
    try {
        const ret = wasm.selected_voice();
        var ptr1 = ret[0];
        var len1 = ret[1];
        if (ret[3]) {
            ptr1 = 0; len1 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred2_0 = ptr1;
        deferred2_1 = len1;
        return getStringFromWasm0(ptr1, len1);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

/**
 * @param {boolean} value
 */
export function set_busy(value) {
    wasm.set_busy(value);
}

/**
 * @param {any} settings
 */
export function set_dubbing(settings) {
    const ret = wasm.set_dubbing(settings);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {any} value
 */
export function set_engines(value) {
    wasm.set_engines(value);
}

/**
 * @param {string} engine
 */
export function set_game_engine(engine) {
    const ptr0 = passStringToWasm0(engine, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    wasm.set_game_engine(ptr0, len0);
}

/**
 * @param {string} path
 */
export function set_game_path(path) {
    const ptr0 = passStringToWasm0(path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    wasm.set_game_path(ptr0, len0);
}

/**
 * @param {any} value
 */
export function set_job(value) {
    wasm.set_job(value);
}

/**
 * The active button and panel are the public navigation state.
 * @param {string} tab
 */
export function set_navigation_tab(tab) {
    const ptr0 = passStringToWasm0(tab, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.set_navigation_tab(ptr0, len0);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {string | null} [value]
 */
export function set_preferred_target(value) {
    var ptr0 = isLikeNone(value) ? 0 : passStringToWasm0(value, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    var len0 = WASM_VECTOR_LEN;
    wasm.set_preferred_target(ptr0, len0);
}

/**
 * @param {Array<any>} characters
 * @param {boolean} demo
 */
export function set_roster(characters, demo) {
    wasm.set_roster(characters, demo);
}

/**
 * @param {boolean} value
 */
export function set_setup_busy(value) {
    wasm.set_setup_busy(value);
}

/**
 * @param {string} view
 */
export function set_view(view) {
    const ptr0 = passStringToWasm0(view, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.set_view(ptr0, len0);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {any} value
 */
export function set_voice_blend(value) {
    wasm.set_voice_blend(value);
}

/**
 * @param {Array<any>} value
 */
export function set_voices(value) {
    wasm.set_voices(value);
}

/**
 * @returns {any}
 */
function settings2() {
    const ret = wasm.settings();
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}
export { settings2 as settings }

/**
 * @returns {boolean}
 */
export function setup_busy() {
    const ret = wasm.setup_busy();
    return ret !== 0;
}

/**
 * @param {any} next
 * @param {boolean} manual
 * @returns {Promise<void>}
 */
export function setup_offer(next, manual) {
    const ret = wasm.setup_offer(next, manual);
    return ret;
}

/**
 * @returns {Promise<void>}
 */
export function setup_restore() {
    const ret = wasm.setup_restore();
    return ret;
}

/**
 * @param {string} speaker
 * @returns {string}
 */
export function speaker_name(speaker) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ptr0 = passStringToWasm0(speaker, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.speaker_name(ptr0, len0);
        deferred2_0 = ret[0];
        deferred2_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

export function start() {
    wasm.start();
}

export function sync_dubbing() {
    const ret = wasm.sync_dubbing();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

export function sync_material_selects() {
    wasm.sync_material_selects();
}

/**
 * @param {any} voice
 * @returns {any}
 */
export function synthesis_params(voice) {
    const ret = wasm.synthesis_params(voice);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * @returns {any}
 */
export function translation_defaults() {
    const ret = wasm.translation_defaults();
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * @param {string} provider
 * @param {string} endpoint
 * @returns {string}
 */
export function translation_token(provider, endpoint) {
    let deferred3_0;
    let deferred3_1;
    try {
        const ptr0 = passStringToWasm0(provider, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(endpoint, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ret = wasm.translation_token(ptr0, len0, ptr1, len1);
        deferred3_0 = ret[0];
        deferred3_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred3_0, deferred3_1, 1);
    }
}

export function unmount_material_selects() {
    wasm.unmount_material_selects();
}

export function unmount_navigation() {
    wasm.unmount_navigation();
}

export function update_controls() {
    const ret = wasm.update_controls();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {string} provider
 */
export function update_dubbing_models(provider) {
    const ptr0 = passStringToWasm0(provider, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.update_dubbing_models(ptr0, len0);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {string} raw
 * @returns {Promise<any>}
 */
export function validate_project_json(raw) {
    const ptr0 = passStringToWasm0(raw, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.validate_project_json(ptr0, len0);
    return ret;
}

/**
 * @returns {any}
 */
export function voice_blend() {
    const ret = wasm.voice_blend();
    return ret;
}

/**
 * @returns {Array<any>}
 */
export function voices() {
    const ret = wasm.voices();
    return ret;
}

export function welcome_on_startup() {
    const ret = wasm.welcome_on_startup();
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbg_String_de289a541e7b9ac2: function(arg0, arg1) {
            const ret = String(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_boolean_get_edaed31a367ce1bd: function(arg0) {
            const v = arg0;
            const ret = typeof(v) === 'boolean' ? v : undefined;
            return isLikeNone(ret) ? 0xFFFFFF : ret ? 1 : 0;
        },
        __wbg___wbindgen_debug_string_8a447059637473e2: function(arg0, arg1) {
            const ret = debugString(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_is_falsy_863e44ed68df4b26: function(arg0) {
            const ret = !arg0;
            return ret;
        },
        __wbg___wbindgen_is_function_acc5528be2b923f2: function(arg0) {
            const ret = typeof(arg0) === 'function';
            return ret;
        },
        __wbg___wbindgen_is_null_6d937fbfb6478470: function(arg0) {
            const ret = arg0 === null;
            return ret;
        },
        __wbg___wbindgen_is_object_0beba4a1980d3eea: function(arg0) {
            const val = arg0;
            const ret = typeof(val) === 'object' && val !== null;
            return ret;
        },
        __wbg___wbindgen_is_string_1fca8072260dd261: function(arg0) {
            const ret = typeof(arg0) === 'string';
            return ret;
        },
        __wbg___wbindgen_is_undefined_721f8decd50c87a3: function(arg0) {
            const ret = arg0 === undefined;
            return ret;
        },
        __wbg___wbindgen_jsval_eq_4e8c38722cb8ff51: function(arg0, arg1) {
            const ret = arg0 === arg1;
            return ret;
        },
        __wbg___wbindgen_number_get_1cc01dd708740256: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'number' ? obj : undefined;
            getDataViewMemory0().setFloat64(arg0 + 8 * 1, isLikeNone(ret) ? 0 : ret, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, !isLikeNone(ret), true);
        },
        __wbg___wbindgen_rethrow_858623e73c3311dc: function(arg0) {
            throw arg0;
        },
        __wbg___wbindgen_string_get_71bb4348194e31f0: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'string' ? obj : undefined;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_throw_ea4887a5f8f9a9db: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbg__wbg_cb_unref_33c39e13d73b25f6: function(arg0) {
            arg0._wbg_cb_unref();
        },
        __wbg_activeElement_39e967783d67360b: function(arg0) {
            const ret = arg0.activeElement;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_addEventListener_a0c968d11ddaf9cb: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            arg0.addEventListener(getStringFromWasm0(arg1, arg2), arg3, arg4 !== 0);
        }, arguments); },
        __wbg_addEventListener_ea90bc131475777e: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            arg0.addEventListener(getStringFromWasm0(arg1, arg2), arg3);
        }, arguments); },
        __wbg_add_74e5c7afa1496d10: function() { return handleError(function (arg0, arg1) {
            arg0.add(arg1);
        }, arguments); },
        __wbg_add_af6cf10f53edb446: function() { return handleError(function (arg0, arg1, arg2) {
            arg0.add(getStringFromWasm0(arg1, arg2));
        }, arguments); },
        __wbg_agvClearJob_a72d3b8cac18c86b: function() {
            agvClearJob();
        },
        __wbg_all_b988a4a835695b1c: function(arg0) {
            const ret = Promise.all(arg0);
            return ret;
        },
        __wbg_altKey_7412dd64f8c921c7: function(arg0) {
            const ret = arg0.altKey;
            return ret;
        },
        __wbg_api_c052ff2a65a24629: function(arg0, arg1, arg2) {
            const ret = api(getStringFromWasm0(arg0, arg1), arg2);
            return ret;
        },
        __wbg_api_c45cd07ee38088c1: function(arg0, arg1, arg2) {
            const ret = api(getStringFromWasm0(arg0, arg1), arg2);
            return ret;
        },
        __wbg_api_dff97e17f4e15413: function(arg0, arg1) {
            const ret = api(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_appendChild_acb7691406591783: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.appendChild(arg1);
            return ret;
        }, arguments); },
        __wbg_append_17b32656697bafcf: function() { return handleError(function (arg0, arg1, arg2) {
            arg0.append(getStringFromWasm0(arg1, arg2));
        }, arguments); },
        __wbg_apply_b37ddce350829e95: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.apply(arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_assign_51ee8a7e3ceecbbb: function(arg0, arg1) {
            const ret = Object.assign(arg0, arg1);
            return ret;
        },
        __wbg_blob_af2b5a37451c62ea: function() { return handleError(function (arg0) {
            const ret = arg0.blob();
            return ret;
        }, arguments); },
        __wbg_body_c94f9310613c153b: function(arg0) {
            const ret = arg0.body;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_bottom_6429c9694099777e: function(arg0) {
            const ret = arg0.bottom;
            return ret;
        },
        __wbg_call_0e855b388e315e17: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = arg0.call(arg1, arg2, arg3);
            return ret;
        }, arguments); },
        __wbg_call_5575218572ead796: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.call(arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_call_8e98ed2f3c86c4b5: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.call(arg1);
            return ret;
        }, arguments); },
        __wbg_checked_55b8214328709363: function(arg0) {
            const ret = arg0.checked;
            return ret;
        },
        __wbg_children_f58aedd6c5c81971: function(arg0) {
            const ret = arg0.children;
            return ret;
        },
        __wbg_classList_58709a5793901814: function(arg0) {
            const ret = arg0.classList;
            return ret;
        },
        __wbg_click_7041a732c15425d9: function(arg0) {
            arg0.click();
        },
        __wbg_clientX_7d645a0b265349f0: function(arg0) {
            const ret = arg0.clientX;
            return ret;
        },
        __wbg_clientY_558c61970f6b424a: function(arg0) {
            const ret = arg0.clientY;
            return ret;
        },
        __wbg_close_dce5c51c46d0b0fe: function(arg0) {
            arg0.close();
        },
        __wbg_close_fb2a1a67b39f0c57: function(arg0, arg1, arg2) {
            arg0.close(getStringFromWasm0(arg1, arg2));
        },
        __wbg_closest_36aba08ae599365a: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.closest(getStringFromWasm0(arg1, arg2));
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        }, arguments); },
        __wbg_confirm_5dfe89a6fe29c068: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.confirm(getStringFromWasm0(arg1, arg2));
            return ret;
        }, arguments); },
        __wbg_contains_aeb13d2d343b24e8: function(arg0, arg1) {
            const ret = arg0.contains(arg1);
            return ret;
        },
        __wbg_createElementNS_9b91843f9092dfaf: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            const ret = arg0.createElementNS(arg1 === 0 ? undefined : getStringFromWasm0(arg1, arg2), getStringFromWasm0(arg3, arg4));
            return ret;
        }, arguments); },
        __wbg_createElement_9e23ac95e40e302c: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.createElement(getStringFromWasm0(arg1, arg2));
            return ret;
        }, arguments); },
        __wbg_createObjectURL_d8fd80787743974d: function() { return handleError(function (arg0, arg1) {
            const ret = URL.createObjectURL(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_createTextNode_f1aff30c8f1e7fff: function(arg0, arg1, arg2) {
            const ret = arg0.createTextNode(getStringFromWasm0(arg1, arg2));
            return ret;
        },
        __wbg_crypto_11864911be58079d: function() { return handleError(function (arg0) {
            const ret = arg0.crypto;
            return ret;
        }, arguments); },
        __wbg_ctrlKey_00097886a21597a7: function(arg0) {
            const ret = arg0.ctrlKey;
            return ret;
        },
        __wbg_defineProperty_dd5714f3b0f24fc5: function(arg0, arg1, arg2) {
            const ret = Object.defineProperty(arg0, arg1, arg2);
            return ret;
        },
        __wbg_deleteProperty_46503cf4081bd53c: function() { return handleError(function (arg0, arg1) {
            const ret = Reflect.deleteProperty(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_disabled_4d10e594e793ca07: function(arg0) {
            const ret = arg0.disabled;
            return ret;
        },
        __wbg_disabled_54546106326f45bd: function(arg0) {
            const ret = arg0.disabled;
            return ret;
        },
        __wbg_disabled_70fb2f7cb87be889: function(arg0) {
            const ret = arg0.disabled;
            return ret;
        },
        __wbg_disconnect_ea95ca528b233b21: function(arg0) {
            arg0.disconnect();
        },
        __wbg_dispatchEvent_ba2bd0c05d922867: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.dispatchEvent(arg1);
            return ret;
        }, arguments); },
        __wbg_documentElement_5d581c1ea469f028: function(arg0) {
            const ret = arg0.documentElement;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_document_2634180a4c694068: function(arg0) {
            const ret = arg0.document;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_encodeURIComponent_963d3e9b36ef7fe1: function(arg0, arg1) {
            const ret = encodeURIComponent(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_entries_c261c3fa1f281256: function(arg0) {
            const ret = Object.entries(arg0);
            return ret;
        },
        __wbg_error_933f449d72fef598: function(arg0) {
            console.error(arg0);
        },
        __wbg_fetch_2d913f7108d17a24: function(arg0, arg1, arg2) {
            const ret = arg0.fetch(getStringFromWasm0(arg1, arg2));
            return ret;
        },
        __wbg_fetch_d8c50740ea23b248: function(arg0, arg1, arg2, arg3) {
            const ret = arg0.fetch(getStringFromWasm0(arg1, arg2), arg3);
            return ret;
        },
        __wbg_files_e8965ead04936623: function(arg0) {
            const ret = arg0.files;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_firstChild_464bcbc28a75f770: function(arg0) {
            const ret = arg0.firstChild;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_focus_7e3072d5759fe7f1: function() { return handleError(function (arg0, arg1) {
            arg0.focus(arg1);
        }, arguments); },
        __wbg_focus_c80921c19b28520b: function() { return handleError(function (arg0) {
            arg0.focus();
        }, arguments); },
        __wbg_format_86e15a44b3f4bcd9: function(arg0) {
            const ret = arg0.format;
            return ret;
        },
        __wbg_friendlyError_7239e4ea5ab6e2cc: function(arg0, arg1) {
            const ret = friendlyError(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_fromEntries_26aca66be3435a45: function() { return handleError(function (arg0) {
            const ret = Object.fromEntries(arg0);
            return ret;
        }, arguments); },
        __wbg_from_50138b2ca136f50c: function(arg0) {
            const ret = Array.from(arg0);
            return ret;
        },
        __wbg_generate_9158c97f60c48fb9: function(arg0, arg1) {
            const ret = generate(arg0 !== 0, arg1 !== 0);
            return ret;
        },
        __wbg_getAttribute_9f23675ef6df0d6b: function(arg0, arg1, arg2, arg3) {
            const ret = arg1.getAttribute(getStringFromWasm0(arg2, arg3));
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_getBoundingClientRect_bf4a017da5494fc9: function(arg0) {
            const ret = arg0.getBoundingClientRect();
            return ret;
        },
        __wbg_getElementById_c7aba6b93b34bf01: function(arg0, arg1, arg2) {
            const ret = arg0.getElementById(getStringFromWasm0(arg1, arg2));
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_getItem_f2b45bf1b0166c48: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = arg1.getItem(getStringFromWasm0(arg2, arg3));
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_get_197a3fe98f169e38: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return ret;
        },
        __wbg_get_37b48b8fa52d1f2c: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_get_4414cb29e67ef2c6: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_get_dddb90ff5d27a080: function() { return handleError(function (arg0, arg1) {
            const ret = Reflect.get(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_get_unchecked_54a4374c38e08460: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return ret;
        },
        __wbg_hasChildNodes_d26e38d4595ad394: function(arg0) {
            const ret = arg0.hasChildNodes();
            return ret;
        },
        __wbg_has_4f060fe202ad7e87: function() { return handleError(function (arg0, arg1) {
            const ret = Reflect.has(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_hash_4305f8862e6bb2e2: function(arg0, arg1) {
            const ret = arg1.hash;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_hidden_e4f23145ad7db5f9: function(arg0) {
            const ret = arg0.hidden;
            return ret;
        },
        __wbg_hostname_e7d09d5ffccb1014: function(arg0, arg1) {
            const ret = arg1.hostname;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_href_89fd90f57ce3f430: function(arg0, arg1) {
            const ret = arg1.href;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_icon_4dbfe06dd0db5415: function(arg0, arg1) {
            const ret = icon(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_icon_54713b5894ead612: function(arg0, arg1) {
            const ret = icon(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_innerHeight_742725147e79c377: function() { return handleError(function (arg0) {
            const ret = arg0.innerHeight;
            return ret;
        }, arguments); },
        __wbg_innerWidth_6d134a0538e862f4: function() { return handleError(function (arg0) {
            const ret = arg0.innerWidth;
            return ret;
        }, arguments); },
        __wbg_insertBefore_d1c9b9c881ae2c96: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.insertBefore(arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_instanceof_Blob_204c5c5bad0fb849: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Blob;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Element_7cd17aeb1babd05e: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Element;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_HtmlAudioElement_a8ec73c1f1f7d7cf: function(arg0) {
            let result;
            try {
                result = arg0 instanceof HTMLAudioElement;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_HtmlButtonElement_ed9bdefa1c407160: function(arg0) {
            let result;
            try {
                result = arg0 instanceof HTMLButtonElement;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_HtmlDetailsElement_d3fac87d2042377b: function(arg0) {
            let result;
            try {
                result = arg0 instanceof HTMLDetailsElement;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_HtmlDialogElement_787ef44689f8a7e5: function(arg0) {
            let result;
            try {
                result = arg0 instanceof HTMLDialogElement;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_HtmlElement_c91c44c5fc58a478: function(arg0) {
            let result;
            try {
                result = arg0 instanceof HTMLElement;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_HtmlFormElement_b14830b11267ca71: function(arg0) {
            let result;
            try {
                result = arg0 instanceof HTMLFormElement;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_HtmlInputElement_5a4ec7d390cf0cfc: function(arg0) {
            let result;
            try {
                result = arg0 instanceof HTMLInputElement;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_HtmlOptionElement_2bb0c030f060be3f: function(arg0) {
            let result;
            try {
                result = arg0 instanceof HTMLOptionElement;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_HtmlProgressElement_356ceebb59a7dd39: function(arg0) {
            let result;
            try {
                result = arg0 instanceof HTMLProgressElement;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_HtmlSelectElement_dcf326cd531e9e5d: function(arg0) {
            let result;
            try {
                result = arg0 instanceof HTMLSelectElement;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_HtmlTextAreaElement_05bc8f4c2eb533f6: function(arg0) {
            let result;
            try {
                result = arg0 instanceof HTMLTextAreaElement;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_KeyboardEvent_617021fade3fdb24: function(arg0) {
            let result;
            try {
                result = arg0 instanceof KeyboardEvent;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_MouseEvent_ab244bbcc1b2f28a: function(arg0) {
            let result;
            try {
                result = arg0 instanceof MouseEvent;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Node_ff6e8aacb9c8831b: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Node;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Object_60be3eaa7a661141: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Object;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Promise_4614a0df6220bf3f: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Promise;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Response_79948c98d1d2ba75: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Response;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_StorageEvent_b81dfac13fca27a0: function(arg0) {
            let result;
            try {
                result = arg0 instanceof StorageEvent;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Window_0d356b88a2f77c42: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Window;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_isArray_145a34fd0a38d37b: function(arg0) {
            const ret = Array.isArray(arg0);
            return ret;
        },
        __wbg_isComposing_e3709163a95a2477: function(arg0) {
            const ret = arg0.isComposing;
            return ret;
        },
        __wbg_isConnected_3df2438114f2dc75: function(arg0) {
            const ret = arg0.isConnected;
            return ret;
        },
        __wbg_isInteger_67f04bda09aaaf99: function(arg0) {
            const ret = Number.isInteger(arg0);
            return ret;
        },
        __wbg_is_de5b366c746e004c: function(arg0, arg1) {
            const ret = Object.is(arg0, arg1);
            return ret;
        },
        __wbg_item_668a48adee49f9c6: function(arg0, arg1) {
            const ret = arg0.item(arg1 >>> 0);
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_item_6d4abf714f45eeed: function(arg0, arg1) {
            const ret = arg0.item(arg1 >>> 0);
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_json_5cf67278312c1da8: function() { return handleError(function (arg0) {
            const ret = arg0.json();
            return ret;
        }, arguments); },
        __wbg_key_42ca7a3f0dabf443: function(arg0, arg1) {
            const ret = arg1.key;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_key_d6b3d2cce3d41872: function(arg0, arg1) {
            const ret = arg1.key;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_keys_e2132f5645c137bf: function(arg0) {
            const ret = Object.keys(arg0);
            return ret;
        },
        __wbg_left_fd8e5732a10e0137: function(arg0) {
            const ret = arg0.left;
            return ret;
        },
        __wbg_length_c6054974c0a6cdb9: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_length_c8008cc78dda140a: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_length_cdb7e33c932b9ab8: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_length_f7d417ff7066e5e2: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_loadGame_5d41f27b983b864e: function() {
            const ret = loadGame();
            return ret;
        },
        __wbg_localStorage_8daa25c913870d2f: function() { return handleError(function (arg0) {
            const ret = arg0.localStorage;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        }, arguments); },
        __wbg_localeCompare_80588387fec0b3be: function(arg0, arg1, arg2, arg3, arg4) {
            const ret = arg0.localeCompare(getStringFromWasm0(arg1, arg2), arg3, arg4);
            return ret;
        },
        __wbg_location_31d6a0d86e2de805: function(arg0) {
            const ret = arg0.location;
            return ret;
        },
        __wbg_matchMedia_049ef5c8f8f904f2: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.matchMedia(getStringFromWasm0(arg1, arg2));
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        }, arguments); },
        __wbg_matches_2bd4c7873cbdbc9d: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.matches(getStringFromWasm0(arg1, arg2));
            return ret;
        }, arguments); },
        __wbg_matches_a4c6202857b1dac9: function(arg0) {
            const ret = arg0.matches;
            return ret;
        },
        __wbg_metaKey_1c2847b62ad062c1: function(arg0) {
            const ret = arg0.metaKey;
            return ret;
        },
        __wbg_name_545c6844c2918203: function(arg0, arg1) {
            const ret = arg1.name;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_new_26880d0ec07a54ec: function() { return handleError(function (arg0, arg1) {
            const ret = new URL(getStringFromWasm0(arg0, arg1));
            return ret;
        }, arguments); },
        __wbg_new_2e117a478906f062: function() {
            const ret = new Object();
            return ret;
        },
        __wbg_new_36e147a8ced3c6e0: function() {
            const ret = new Array();
            return ret;
        },
        __wbg_new_47ab770c8bd3b6bb: function(arg0) {
            const ret = new Date(arg0);
            return ret;
        },
        __wbg_new_a311cf47027600cc: function() { return handleError(function (arg0, arg1) {
            const ret = new Event(getStringFromWasm0(arg0, arg1));
            return ret;
        }, arguments); },
        __wbg_new_e2f02923c6fbd28a: function(arg0, arg1) {
            const ret = new Intl.NumberFormat(arg0, arg1);
            return ret;
        },
        __wbg_new_e66a4b7758dd2e5c: function(arg0, arg1) {
            const ret = new Error(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_new_ec28f7ea007e46c3: function() { return handleError(function (arg0) {
            const ret = new MutationObserver(arg0);
            return ret;
        }, arguments); },
        __wbg_new_f85beb941dc6d8aa: function(arg0, arg1) {
            try {
                var state0 = {a: arg0, b: arg1};
                var cb0 = (arg0, arg1) => {
                    const a = state0.a;
                    state0.a = 0;
                    try {
                        return wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke___js_sys_650a2d256f4e7cd5___Function_fn_wasm_bindgen_fe2675cbcb1d1b8e___JsValue_____wasm_bindgen_fe2675cbcb1d1b8e___sys__Undefined___js_sys_650a2d256f4e7cd5___Function_fn_wasm_bindgen_fe2675cbcb1d1b8e___JsValue_____wasm_bindgen_fe2675cbcb1d1b8e___sys__Undefined_______true_(a, state0.b, arg0, arg1);
                    } finally {
                        state0.a = a;
                    }
                };
                const ret = new Promise(cb0);
                return ret;
            } finally {
                state0.a = 0;
            }
        },
        __wbg_new_typed_00a409eb4ec4f2d9: function(arg0, arg1) {
            try {
                var state0 = {a: arg0, b: arg1};
                var cb0 = (arg0, arg1) => {
                    const a = state0.a;
                    state0.a = 0;
                    try {
                        return wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke___js_sys_650a2d256f4e7cd5___Function_fn_wasm_bindgen_fe2675cbcb1d1b8e___JsValue_____wasm_bindgen_fe2675cbcb1d1b8e___sys__Undefined___js_sys_650a2d256f4e7cd5___Function_fn_wasm_bindgen_fe2675cbcb1d1b8e___JsValue_____wasm_bindgen_fe2675cbcb1d1b8e___sys__Undefined_______true_(a, state0.b, arg0, arg1);
                    } finally {
                        state0.a = a;
                    }
                };
                const ret = new Promise(cb0);
                return ret;
            } finally {
                state0.a = 0;
            }
        },
        __wbg_new_with_event_init_dict_ebf44f1943961f46: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = new Event(getStringFromWasm0(arg0, arg1), arg2);
            return ret;
        }, arguments); },
        __wbg_new_with_str_sequence_and_options_b67a6653749e1791: function() { return handleError(function (arg0, arg1) {
            const ret = new Blob(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_new_with_text_and_value_9e438231d9f161b4: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = new Option(getStringFromWasm0(arg0, arg1), getStringFromWasm0(arg2, arg3));
            return ret;
        }, arguments); },
        __wbg_nextSibling_d25dacde974cb36f: function(arg0) {
            const ret = arg0.nextSibling;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_notice_409a75f3c4c9375a: function(arg0, arg1) {
            notice(getStringFromWasm0(arg0, arg1));
        },
        __wbg_notice_eec4aa5f3375870a: function(arg0, arg1, arg2, arg3) {
            notice(getStringFromWasm0(arg0, arg1), getStringFromWasm0(arg2, arg3));
        },
        __wbg_now_d2e0afbad4edbe82: function() {
            const ret = Date.now();
            return ret;
        },
        __wbg_observe_b076951300441762: function() { return handleError(function (arg0, arg1, arg2) {
            arg0.observe(arg1, arg2);
        }, arguments); },
        __wbg_of_3ed679d45555e384: function(arg0, arg1) {
            const ret = Array.of(arg0, arg1);
            return ret;
        },
        __wbg_of_51c0e8373c6186de: function(arg0, arg1, arg2, arg3) {
            const ret = Array.of(arg0, arg1, arg2, arg3);
            return ret;
        },
        __wbg_of_62183ea089c00bfa: function(arg0) {
            const ret = Array.of(arg0);
            return ret;
        },
        __wbg_ok_c962da6f1a034d81: function(arg0) {
            const ret = arg0.ok;
            return ret;
        },
        __wbg_openDemo_0422a77cf762ed78: function() {
            const ret = openDemo();
            return ret;
        },
        __wbg_open_f784d3ae9bcbb680: function(arg0) {
            const ret = arg0.open;
            return ret;
        },
        __wbg_options_949e9e29797fc930: function(arg0) {
            const ret = arg0.options;
            return ret;
        },
        __wbg_parentNode_31eaeb2d9a747844: function(arg0) {
            const ret = arg0.parentNode;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_parse_1f9d3f9cbc8a7da2: function() { return handleError(function (arg0, arg1) {
            const ret = JSON.parse(getStringFromWasm0(arg0, arg1));
            return ret;
        }, arguments); },
        __wbg_password_a4dc783198813432: function(arg0, arg1) {
            const ret = arg1.password;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_pause_bd1f5c8385bcf851: function() { return handleError(function (arg0) {
            arg0.pause();
        }, arguments); },
        __wbg_play_c8fdeac25fcc3b91: function() { return handleError(function (arg0) {
            const ret = arg0.play();
            return ret;
        }, arguments); },
        __wbg_pollJob_1a07b8aefa2cd078: function(arg0) {
            const ret = pollJob(arg0 >>> 0);
            return ret;
        },
        __wbg_prepend_93060cd4d2fc4139: function() { return handleError(function (arg0, arg1) {
            arg0.prepend(arg1);
        }, arguments); },
        __wbg_preserveManualChoice_28e27ba1437042ca: function() {
            preserveManualChoice();
        },
        __wbg_preventDefault_c047d3e292b08cc4: function(arg0) {
            arg0.preventDefault();
        },
        __wbg_protocol_ad52d5fb3ed8f8e7: function(arg0, arg1) {
            const ret = arg1.protocol;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_push_f724b5db8acf89d2: function(arg0, arg1) {
            const ret = arg0.push(arg1);
            return ret;
        },
        __wbg_querySelectorAll_f4d40dffc25ed93d: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.querySelectorAll(getStringFromWasm0(arg1, arg2));
            return ret;
        }, arguments); },
        __wbg_querySelectorAll_ffda3c891a9eb29a: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.querySelectorAll(getStringFromWasm0(arg1, arg2));
            return ret;
        }, arguments); },
        __wbg_querySelector_1f3658f4b48e268b: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.querySelector(getStringFromWasm0(arg1, arg2));
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        }, arguments); },
        __wbg_querySelector_45b96634e7f85460: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.querySelector(getStringFromWasm0(arg1, arg2));
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        }, arguments); },
        __wbg_queueMicrotask_1c9b3800e321a967: function(arg0) {
            const ret = arg0.queueMicrotask;
            return ret;
        },
        __wbg_queueMicrotask_311744e534a929a3: function(arg0) {
            queueMicrotask(arg0);
        },
        __wbg_randomUUID_822c0c4294814d5b: function(arg0, arg1) {
            const ret = arg1.randomUUID();
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_refreshVoices_e310e1e484006a2d: function() {
            const ret = refreshVoices();
            return ret;
        },
        __wbg_removeAttribute_f13ae85cfd9fbd58: function() { return handleError(function (arg0, arg1, arg2) {
            arg0.removeAttribute(getStringFromWasm0(arg1, arg2));
        }, arguments); },
        __wbg_removeEventListener_c6782a9c30557d31: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            arg0.removeEventListener(getStringFromWasm0(arg1, arg2), arg3);
        }, arguments); },
        __wbg_removeEventListener_c82e19c28fb77da9: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            arg0.removeEventListener(getStringFromWasm0(arg1, arg2), arg3, arg4 !== 0);
        }, arguments); },
        __wbg_removeItem_dbf2a2abce661547: function() { return handleError(function (arg0, arg1, arg2) {
            arg0.removeItem(getStringFromWasm0(arg1, arg2));
        }, arguments); },
        __wbg_removeProperty_2015da6fd4077af0: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = arg1.removeProperty(getStringFromWasm0(arg2, arg3));
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_remove_627151898f1aafc8: function(arg0) {
            arg0.remove();
        },
        __wbg_renderCharacters_0dfecf346808b3e4: function() {
            renderCharacters();
        },
        __wbg_renderJob_546202f3288a5453: function() {
            renderJob();
        },
        __wbg_renderVoiceOptions_92428f79c81255fe: function() {
            renderVoiceOptions();
        },
        __wbg_reportValidity_a997edc593b46137: function(arg0) {
            const ret = arg0.reportValidity();
            return ret;
        },
        __wbg_resetProject_39098def1fca7d8b: function() {
            resetProject();
        },
        __wbg_reset_24f11cb3bf740e02: function(arg0) {
            arg0.reset();
        },
        __wbg_resolve_d82363d90af6928a: function(arg0) {
            const ret = Promise.resolve(arg0);
            return ret;
        },
        __wbg_responseError_5a22e2f71d623ada: function(arg0) {
            const ret = responseError(arg0);
            return ret;
        },
        __wbg_returnValue_79c0f7b64b0d9bc2: function(arg0, arg1) {
            const ret = arg1.returnValue;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_revokeObjectURL_f8e75e321c6e13b8: function() { return handleError(function (arg0, arg1) {
            URL.revokeObjectURL(getStringFromWasm0(arg0, arg1));
        }, arguments); },
        __wbg_right_fc518353dba6d472: function(arg0) {
            const ret = arg0.right;
            return ret;
        },
        __wbg_scrollIntoView_57aa9ca23ec70bcb: function(arg0, arg1) {
            arg0.scrollIntoView(arg1);
        },
        __wbg_scrollTop_818b1b5ffcca6314: function(arg0) {
            const ret = arg0.scrollTop;
            return ret;
        },
        __wbg_search_15207b35b594af69: function(arg0, arg1) {
            const ret = arg1.search;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_search_d469a2f675de811e: function() { return handleError(function (arg0, arg1) {
            const ret = arg1.search;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_selectedIndex_bcdf1b55b5517f68: function(arg0) {
            const ret = arg0.selectedIndex;
            return ret;
        },
        __wbg_selectedVoice_088adf5876641070: function(arg0) {
            const ret = selectedVoice();
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_selected_e7a291f0fc8b0a40: function(arg0) {
            const ret = arg0.selected;
            return ret;
        },
        __wbg_sessionStorage_301393bfe20bac9d: function() { return handleError(function (arg0) {
            const ret = arg0.sessionStorage;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        }, arguments); },
        __wbg_setAttribute_8bccfbabf2a83682: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            arg0.setAttribute(getStringFromWasm0(arg1, arg2), getStringFromWasm0(arg3, arg4));
        }, arguments); },
        __wbg_setCustomValidity_49d405e02a8eb967: function(arg0, arg1, arg2) {
            arg0.setCustomValidity(getStringFromWasm0(arg1, arg2));
        },
        __wbg_setItem_ab73a1e4497df37e: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            arg0.setItem(getStringFromWasm0(arg1, arg2), getStringFromWasm0(arg3, arg4));
        }, arguments); },
        __wbg_setProperty_da5e4438a912e787: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            arg0.setProperty(getStringFromWasm0(arg1, arg2), getStringFromWasm0(arg3, arg4));
        }, arguments); },
        __wbg_setTimeout_8afa0b5ed243c77d: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.setTimeout(arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_set_4564f7dc44fcb0c9: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = Reflect.set(arg0, arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_set_attributes_bc79f12e60a21c98: function(arg0, arg1) {
            arg0.attributes = arg1 !== 0;
        },
        __wbg_set_block_64ae314d52894288: function(arg0, arg1) {
            arg0.block = __wbindgen_enum_ScrollLogicalPosition[arg1];
        },
        __wbg_set_body_97c25d1c0051cb04: function(arg0, arg1) {
            arg0.body = arg1;
        },
        __wbg_set_bubbles_71aa2467e8a17c02: function(arg0, arg1) {
            arg0.bubbles = arg1 !== 0;
        },
        __wbg_set_checked_2e84be7380b2115f: function(arg0, arg1) {
            arg0.checked = arg1 !== 0;
        },
        __wbg_set_child_list_3582df4815162069: function(arg0, arg1) {
            arg0.childList = arg1 !== 0;
        },
        __wbg_set_className_19e05f9bbe754550: function(arg0, arg1, arg2) {
            arg0.className = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_controls_6cd8d0a9ca869c85: function(arg0, arg1) {
            arg0.controls = arg1 !== 0;
        },
        __wbg_set_disabled_e36a62aa12d3a7f4: function(arg0, arg1) {
            arg0.disabled = arg1 !== 0;
        },
        __wbg_set_disabled_f64245a003492b27: function(arg0, arg1) {
            arg0.disabled = arg1 !== 0;
        },
        __wbg_set_headers_6751c09a8e579ff7: function(arg0, arg1) {
            arg0.headers = arg1;
        },
        __wbg_set_hidden_5304c3dfbc94f3b5: function(arg0, arg1) {
            arg0.hidden = arg1 !== 0;
        },
        __wbg_set_id_ee963d49b4125c0b: function(arg0, arg1, arg2) {
            arg0.id = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_max_63e6c08bab114c52: function(arg0, arg1) {
            arg0.max = arg1;
        },
        __wbg_set_method_1120482abe0934aa: function(arg0, arg1, arg2) {
            arg0.method = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_open_e9772479dd417d52: function(arg0, arg1) {
            arg0.open = arg1 !== 0;
        },
        __wbg_set_placeholder_7a391ee8d2940acc: function(arg0, arg1, arg2) {
            arg0.placeholder = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_preload_a2b49869a882d3b3: function(arg0, arg1, arg2) {
            arg0.preload = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_prevent_scroll_f0543bad81b4a3fd: function(arg0, arg1) {
            arg0.preventScroll = arg1 !== 0;
        },
        __wbg_set_returnValue_5fabaabcbe7d2687: function(arg0, arg1, arg2) {
            arg0.returnValue = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_scrollTop_c1f9ff533a90a4bf: function(arg0, arg1) {
            arg0.scrollTop = arg1;
        },
        __wbg_set_selectedIndex_45eec0e339cc5de1: function(arg0, arg1) {
            arg0.selectedIndex = arg1;
        },
        __wbg_set_src_0607a8a2daae555f: function(arg0, arg1, arg2) {
            arg0.src = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_subtree_5c14367b4268dd6e: function(arg0, arg1) {
            arg0.subtree = arg1 !== 0;
        },
        __wbg_set_tabIndex_380f377228ce9c44: function(arg0, arg1) {
            arg0.tabIndex = arg1;
        },
        __wbg_set_textContent_5c5fef072bd24f7a: function(arg0, arg1, arg2) {
            arg0.textContent = arg1 === 0 ? undefined : getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_title_213afc5ef71b175e: function(arg0, arg1, arg2) {
            arg0.title = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_type_3194793b7f2a05be: function(arg0, arg1, arg2) {
            arg0.type = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_type_35dc47d1006c0f81: function(arg0, arg1, arg2) {
            arg0.type = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_type_87874bfb756e8ae7: function(arg0, arg1, arg2) {
            arg0.type = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_value_318efd8713f75bad: function(arg0, arg1, arg2) {
            arg0.value = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_value_3cd64c88136b460c: function(arg0, arg1, arg2) {
            arg0.value = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_value_e0797580c5721167: function(arg0, arg1, arg2) {
            arg0.value = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_value_f914e6de0b025112: function(arg0, arg1) {
            arg0.value = arg1;
        },
        __wbg_settings_191cc099e7f0090e: function() {
            const ret = settings();
            return ret;
        },
        __wbg_showModal_d36bab7c29f07c83: function() { return handleError(function (arg0) {
            arg0.showModal();
        }, arguments); },
        __wbg_size_3a5e8d210d038789: function(arg0) {
            const ret = arg0.size;
            return ret;
        },
        __wbg_slice_ef60d96e2155320d: function(arg0, arg1, arg2) {
            const ret = arg0.slice(arg1 >>> 0, arg2 >>> 0);
            return ret;
        },
        __wbg_static_accessor_GLOBAL_THIS_2fee5048bcca5938: function() {
            const ret = typeof globalThis === 'undefined' ? null : globalThis;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_GLOBAL_ce44e66a4935da8c: function() {
            const ret = typeof global === 'undefined' ? null : global;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_SELF_44f6e0cb5e67cdad: function() {
            const ret = typeof self === 'undefined' ? null : self;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_WINDOW_168f178805d978fe: function() {
            const ret = typeof window === 'undefined' ? null : window;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_status_0053aa6239760447: function(arg0) {
            const ret = arg0.status;
            return ret;
        },
        __wbg_stringify_747a843de2eb6359: function() { return handleError(function (arg0) {
            const ret = JSON.stringify(arg0);
            return ret;
        }, arguments); },
        __wbg_stringify_7dcd14ed836805c8: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = JSON.stringify(arg0, arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_style_f00fbf31e0a68f0e: function(arg0) {
            const ret = arg0.style;
            return ret;
        },
        __wbg_synthesisParams_2edec0cfe045670d: function(arg0, arg1) {
            const ret = synthesisParams(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_tagName_182eab6178d346bd: function(arg0, arg1) {
            const ret = arg1.tagName;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_target_4387d5c508f1ecbd: function(arg0) {
            const ret = arg0.target;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_textContent_a5497fd4d40a66b5: function(arg0, arg1) {
            const ret = arg1.textContent;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_text_7b7ec84ea57c93fc: function(arg0) {
            const ret = arg0.text();
            return ret;
        },
        __wbg_then_05edfc8a4fea5106: function(arg0, arg1, arg2) {
            const ret = arg0.then(arg1, arg2);
            return ret;
        },
        __wbg_then_591b6b3a75ee817a: function(arg0, arg1) {
            const ret = arg0.then(arg1);
            return ret;
        },
        __wbg_toFixed_99afbe24236a6f23: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.toFixed(arg1);
            return ret;
        }, arguments); },
        __wbg_toLocaleLowerCase_8c50a39f0ea980e9: function(arg0, arg1, arg2) {
            const ret = arg0.toLocaleLowerCase(arg1 === 0 ? undefined : getStringFromWasm0(arg1, arg2));
            return ret;
        },
        __wbg_toLocaleString_3b48f1c76cb65e7a: function(arg0, arg1, arg2, arg3) {
            const ret = arg0.toLocaleString(getStringFromWasm0(arg1, arg2), arg3);
            return ret;
        },
        __wbg_toUpperCase_c7b374025836e544: function(arg0) {
            const ret = arg0.toUpperCase();
            return ret;
        },
        __wbg_toggle_c40c1e8d78761c5d: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = arg0.toggle(getStringFromWasm0(arg1, arg2), arg3 !== 0);
            return ret;
        }, arguments); },
        __wbg_top_b0669fa399851b2e: function(arg0) {
            const ret = arg0.top;
            return ret;
        },
        __wbg_type_a9ee9cb21dfaeeb6: function(arg0, arg1) {
            const ret = arg1.type;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_updateControls_9b3516e254cfe405: function() {
            updateControls();
        },
        __wbg_username_c59488cfed01f4d1: function(arg0, arg1) {
            const ret = arg1.username;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_value_1686b2f0ffb64a18: function(arg0, arg1) {
            const ret = arg1.value;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_value_18f5592a194a3ef2: function(arg0, arg1) {
            const ret = arg1.value;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_value_59eeb4e31fed2c4b: function(arg0, arg1) {
            const ret = arg1.value;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_value_ff800d3e83a70237: function(arg0, arg1) {
            const ret = arg1.value;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_values_ba31f237ef843b12: function(arg0) {
            const ret = Object.values(arg0);
            return ret;
        },
        __wbg_width_a86bcd32bd998060: function(arg0) {
            const ret = arg0.width;
            return ret;
        },
        __wbindgen_cast_0000000000000001: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref, NamedExternref("MutationObserver")], shim_idx: 360, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke___wasm_bindgen_fe2675cbcb1d1b8e___JsValue__web_sys_4a5a05a832da29ec___features__gen_MutationObserver__MutationObserver______true_);
            return ret;
        },
        __wbindgen_cast_0000000000000002: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 845, ret: Result(Unit), inner_ret: Some(Result(Unit)) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke___wasm_bindgen_fe2675cbcb1d1b8e___JsValue__core_608f92abc48d28da___result__Result_____wasm_bindgen_fe2675cbcb1d1b8e___JsError___true_);
            return ret;
        },
        __wbindgen_cast_0000000000000003: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("Event")], shim_idx: 362, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke___web_sys_4a5a05a832da29ec___features__gen_Event__Event______true_);
            return ret;
        },
        __wbindgen_cast_0000000000000004: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [], shim_idx: 364, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke_______true_);
            return ret;
        },
        __wbindgen_cast_0000000000000005: function(arg0) {
            // Cast intrinsic for `F64 -> Externref`.
            const ret = arg0;
            return ret;
        },
        __wbindgen_cast_0000000000000006: function(arg0, arg1) {
            // Cast intrinsic for `Ref(String) -> Externref`.
            const ret = getStringFromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            const offset = table.grow(4);
            table.set(0, undefined);
            table.set(offset + 0, undefined);
            table.set(offset + 1, null);
            table.set(offset + 2, true);
            table.set(offset + 3, false);
        },
    };
    return {
        __proto__: null,
        "./anygamevoice_ui_bg.js": import0,
    };
}

function wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke_______true_(arg0, arg1) {
    wasm.wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke_______true_(arg0, arg1);
}

function wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke___web_sys_4a5a05a832da29ec___features__gen_Event__Event______true_(arg0, arg1, arg2) {
    wasm.wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke___web_sys_4a5a05a832da29ec___features__gen_Event__Event______true_(arg0, arg1, arg2);
}

function wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke___wasm_bindgen_fe2675cbcb1d1b8e___JsValue__core_608f92abc48d28da___result__Result_____wasm_bindgen_fe2675cbcb1d1b8e___JsError___true_(arg0, arg1, arg2) {
    const ret = wasm.wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke___wasm_bindgen_fe2675cbcb1d1b8e___JsValue__core_608f92abc48d28da___result__Result_____wasm_bindgen_fe2675cbcb1d1b8e___JsError___true_(arg0, arg1, arg2);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

function wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke___wasm_bindgen_fe2675cbcb1d1b8e___JsValue__web_sys_4a5a05a832da29ec___features__gen_MutationObserver__MutationObserver______true_(arg0, arg1, arg2, arg3) {
    wasm.wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke___wasm_bindgen_fe2675cbcb1d1b8e___JsValue__web_sys_4a5a05a832da29ec___features__gen_MutationObserver__MutationObserver______true_(arg0, arg1, arg2, arg3);
}

function wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke___js_sys_650a2d256f4e7cd5___Function_fn_wasm_bindgen_fe2675cbcb1d1b8e___JsValue_____wasm_bindgen_fe2675cbcb1d1b8e___sys__Undefined___js_sys_650a2d256f4e7cd5___Function_fn_wasm_bindgen_fe2675cbcb1d1b8e___JsValue_____wasm_bindgen_fe2675cbcb1d1b8e___sys__Undefined_______true_(arg0, arg1, arg2, arg3) {
    wasm.wasm_bindgen_fe2675cbcb1d1b8e___convert__closures_____invoke___js_sys_650a2d256f4e7cd5___Function_fn_wasm_bindgen_fe2675cbcb1d1b8e___JsValue_____wasm_bindgen_fe2675cbcb1d1b8e___sys__Undefined___js_sys_650a2d256f4e7cd5___Function_fn_wasm_bindgen_fe2675cbcb1d1b8e___JsValue_____wasm_bindgen_fe2675cbcb1d1b8e___sys__Undefined_______true_(arg0, arg1, arg2, arg3);
}


const __wbindgen_enum_ScrollLogicalPosition = ["start", "center", "end", "nearest"];

function addToExternrefTable0(obj) {
    const idx = wasm.__externref_table_alloc();
    wasm.__wbindgen_externrefs.set(idx, obj);
    return idx;
}

const CLOSURE_DTORS = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(state => wasm.__wbindgen_destroy_closure(state.a, state.b));

function debugString(val) {
    // primitive types
    const type = typeof val;
    if (type == 'number' || type == 'boolean' || val == null) {
        return  `${val}`;
    }
    if (type == 'string') {
        return `"${val}"`;
    }
    if (type == 'symbol') {
        const description = val.description;
        if (description == null) {
            return 'Symbol';
        } else {
            return `Symbol(${description})`;
        }
    }
    if (type == 'function') {
        const name = val.name;
        if (typeof name == 'string' && name.length > 0) {
            return `Function(${name})`;
        } else {
            return 'Function';
        }
    }
    // objects
    if (Array.isArray(val)) {
        const length = val.length;
        let debug = '[';
        if (length > 0) {
            debug += debugString(val[0]);
        }
        for(let i = 1; i < length; i++) {
            debug += ', ' + debugString(val[i]);
        }
        debug += ']';
        return debug;
    }
    // Test for built-in
    const builtInMatches = /\[object ([^\]]+)\]/.exec(toString.call(val));
    let className;
    if (builtInMatches && builtInMatches.length > 1) {
        className = builtInMatches[1];
    } else {
        // Failed to match the standard '[object ClassName]'
        return toString.call(val);
    }
    if (className == 'Object') {
        // we're a user defined class or Object
        // JSON.stringify avoids problems with cycles, and is generally much
        // easier than looping through ownProperties of `val`.
        try {
            return 'Object(' + JSON.stringify(val) + ')';
        } catch (_) {
            return 'Object';
        }
    }
    // errors
    if (val instanceof Error) {
        return `${val.name}: ${val.message}\n${val.stack}`;
    }
    // TODO we could test for more things here, like `Set`s and `Map`s.
    return className;
}

let cachedDataViewMemory0 = null;
function getDataViewMemory0() {
    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer.detached === true || (cachedDataViewMemory0.buffer.detached === undefined && cachedDataViewMemory0.buffer !== wasm.memory.buffer)) {
        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
    }
    return cachedDataViewMemory0;
}

function getStringFromWasm0(ptr, len) {
    return decodeText(ptr >>> 0, len);
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function handleError(f, args) {
    try {
        return f.apply(this, args);
    } catch (e) {
        const idx = addToExternrefTable0(e);
        wasm.__wbindgen_exn_store(idx);
    }
}

function isLikeNone(x) {
    return x === undefined || x === null;
}

function makeMutClosure(arg0, arg1, f) {
    const state = { a: arg0, b: arg1, cnt: 1 };
    const real = (...args) => {

        // First up with a closure we increment the internal reference
        // count. This ensures that the Rust closure environment won't
        // be deallocated while we're invoking it.
        state.cnt++;
        const a = state.a;
        state.a = 0;
        try {
            return f(a, state.b, ...args);
        } finally {
            state.a = a;
            real._wbg_cb_unref();
        }
    };
    real._wbg_cb_unref = () => {
        if (--state.cnt === 0) {
            wasm.__wbindgen_destroy_closure(state.a, state.b);
            state.a = 0;
            CLOSURE_DTORS.unregister(state);
        }
    };
    CLOSURE_DTORS.register(real, state, state);
    return real;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_externrefs.get(idx);
    wasm.__externref_table_dealloc(idx);
    return value;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true, fatal: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(ptr, len) {
    numBytesDecoded += len;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true, fatal: true });
        cachedTextDecoder.decode();
        numBytesDecoded = len;
    }
    return cachedTextDecoder.decode(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedDataViewMemory0 = null;
    cachedUint8ArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = module.ok && expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;


    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('anygamevoice_ui_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };
