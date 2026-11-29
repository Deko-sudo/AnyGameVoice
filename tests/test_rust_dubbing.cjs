'use strict';
// This uses a local studio and mocks API responses; no game or provider is contacted.
const assert = require('node:assert/strict');
const {chromium} = require(process.env.AGV_PLAYWRIGHT_MODULE || 'playwright');

async function main() {
  const url = new URL(process.env.AGV_UI_URL || '');
  if (!['localhost', '127.0.0.1', '[::1]'].includes(url.hostname)) throw new Error('AGV_UI_URL must point to localhost');
  const launch = {};
  if (process.env.AGV_CHROMIUM_EXECUTABLE) launch.executablePath = process.env.AGV_CHROMIUM_EXECUTABLE;
  if (process.env.AGV_CHROMIUM_NO_SANDBOX === '1') launch.args = ['--no-sandbox'];
  const browser = await chromium.launch(launch);
  try {
    const page = await browser.newPage({viewport: {width: 1280, height: 900}});
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.addInitScript(() => localStorage.setItem('agv-welcome-seen-v3', '1'));
    await page.route('**/api/studio/**', route => {
      const endpoint = route.request().url();
      const data = endpoint.includes('/voices') ? {voices: [], engines: {piper: true}, translation_languages: {en: 'Английский', ru: 'Русский', fr: 'Французский'}} :
        endpoint.includes('/games') ? {games: [], libraries: [], folder_shortcuts: []} :
        endpoint.includes('/models/plan') ? {hardware: {}, tts: [], research: [], searches: []} :
        endpoint.includes('/cloud/rankings/russian') ? {models: [], state: 'offline'} : {};
      return route.fulfill({json: data});
    });
    await page.goto(url.origin);
    await page.waitForFunction(() => typeof window.dubbingRequest === 'function' && document.querySelectorAll('#dub-direction option').length === 4);
    const endpointChecks = await page.evaluate(() => [
      safeDubbingEndpoint('https://example.invalid/v1'), safeDubbingEndpoint('http://localhost:4000'),
      safeDubbingEndpoint('ftp://example.invalid'), safeDubbingEndpoint('https://x:y@example.invalid/v1'),
      safeDubbingEndpoint('https://example.invalid/v1?key=1'), safeDubbingEndpoint('https://example.invalid/#secret'), safeDubbingEndpoint('invalid')
    ]);
    assert.deepEqual(endpointChecks, ['https://example.invalid/v1', 'http://localhost:4000', '', '', '', '', '']);
    await page.evaluate(() => setDubbing({translate_to: 'fr', source_lang: 'en', provider: 'custom', translation_model: ' model-a ', api_format: 'gemini', base_url: 'https://example.invalid/v1'}));
    assert.deepEqual(await page.evaluate(() => dubbingSettings()), {source_lang: 'en', translate_to: 'fr', provider: 'custom', translation_model: 'model-a', api_format: 'gemini', base_url: 'https://example.invalid/v1'});
    assert.equal(await page.locator('#dub-custom').isVisible(), true);
    await page.locator('#dub-key').fill(' session-secret ');
    await page.evaluate(() => { studioRust.replace_lines(Array.from({length: 4}, (_, i) => ({source_file: 'script.rpy', speaker: 'e', text: 'Test', line_no: i + 1}))); });
    let message;
    page.once('dialog', async dialog => { message = dialog.message(); await dialog.accept(); });
    const request = await page.evaluate(() => dubbingRequest(true));
    assert.match(message, /до 3 реплик/);
    assert.deepEqual(request, {source_lang: 'en', translate_to: 'fr', provider: 'custom', translation_model: 'model-a', api_format: 'gemini', base_url: 'https://example.invalid/v1', trial: true, api_key: 'session-secret', language_subdir: true});
    assert.equal('api_key' in await page.evaluate(() => dubbingSettings()), false);
    page.once('dialog', dialog => dialog.dismiss());
    assert.match(await page.evaluate(() => { try { dubbingRequest(false); return ''; } catch (e) { return e.message; } }), /отменён/);
    await page.evaluate(() => setDubbing({translate_to: 'ru', provider: 'ollama', translation_model: 'local'}));
    assert.deepEqual(await page.evaluate(() => dubbingRequest(false)), {source_lang: 'auto', translate_to: 'ru', provider: 'ollama', translation_model: 'local', api_format: 'openai_chat', base_url: '', trial: false, api_key: '', language_subdir: false});
    await page.evaluate(() => setDubbing({translate_to: '', provider: 'ollama'}));
    assert.deepEqual(await page.evaluate(() => dubbingRequest(true)), {trial: true});
    await page.evaluate(() => setDubbing({translate_to: 'ru', provider: 'custom', translation_model: 'm', base_url: 'https://example.invalid/?key=secret'}));
    assert.match(await page.evaluate(() => { try { dubbingRequest(false); return ''; } catch (e) { return e.message; } }), /HTTP\(S\)/);
    await page.evaluate(() => { document.getElementById('dub-key').value = 'old-secret'; document.getElementById('dub-model').value = 'old-model'; const select = document.getElementById('dub-provider'); select.value = 'opencode'; select.dispatchEvent(new Event('input', {bubbles: true})); });
    assert.equal(await page.inputValue('#dub-key'), '');
    assert.equal(await page.inputValue('#dub-model'), '');
    assert.deepEqual(errors, []);
    console.log('Rust dubbing: language, provider, URL, confirmation, secret handling and request construction passed');
    await page.close();
    const failed = await browser.newPage();
    await failed.route('**/anygamevoice_ui_bg.wasm', route => route.abort());
    await failed.goto(url.origin);
    await failed.waitForFunction(() => !document.getElementById('notice').hidden);
    assert.match(await failed.locator('#notice').innerText(), /Не удалось запустить интерфейс/);
    console.log('Unavailable WASM displays an explicit startup error');
  } finally { await browser.close(); }
}
main().catch(error => { console.error(error); process.exitCode = 1; });
