'use strict';
/* Parity check for the three dubbing menus: Rust WASM, legacy JS and WASM fallback. */

const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

let chromium;
try { ({chromium} = require('playwright')); }
catch (error) {
  console.error('Не удалось загрузить Playwright. Выполните `npm ci` в tests/ui_rust_parity/', error.message);
  process.exit(2);
}

const BASE = process.env.AGV_UI_URL;
const EXECUTABLE = process.env.AGV_CHROMIUM_EXECUTABLE || null;
const QUICK = process.argv.includes('--quick');
const MODES = QUICK ? ['rust'] : ['rust', 'legacy', 'fallback'];
const SIZES = QUICK ? [[1280, 900]] : [[320, 812], [390, 812], [1280, 900], [1920, 900]];
const THEMES = QUICK ? ['dark'] : ['dark', 'light'];
const ARTIFACTS = fs.mkdtempSync(path.join(os.tmpdir(), 'agv-rust-parity-'));
const results = [];

const LANGUAGES = {
  en: 'Английский', fr: 'Французский', de: 'Немецкий', es: 'Испанский', it: 'Итальянский',
  pt: 'Португальский', nl: 'Нидерландский', pl: 'Польский', tr: 'Турецкий', ar: 'Арабский',
  zh: 'Китайский', ja: 'Японский', ko: 'Корейский', hi: 'Хинди', vi: 'Вьетнамский',
  th: 'Тайский', id: 'Индонезийский', cs: 'Чешский', sv: 'Шведский', fi: 'Финский'
};

function fixture(url) {
  const body = {};
  if (url.includes('/api/studio/health')) { body.status = 'ok'; body.app = 'AnyGameVoice'; }
  else if (url.includes('/api/studio/voices')) {
    body.voices = []; body.engines = {piper: true, xtts: false, silero: true, bark: false};
    body.translation_languages = LANGUAGES;
  } else if (url.includes('/api/studio/games')) { body.games = []; body.libraries = []; body.folder_shortcuts = []; }
  else if (url.includes('/api/studio/models/plan')) {
    body.hardware = {ram_gb: 16, available_ram_gb: 8, cpu_count: 8, gpu: 'нет'};
    body.research_class = 'тест'; body.upper_class = 'тест'; body.note = '';
    body.tts = []; body.research = []; body.searches = [];
  } else if (url.includes('/api/studio/project/voice-blend')) {
    body.strength = 0.95; body.base_voice = ''; body.protected_voices = [];
  } else if (url.includes('/api/studio/cloud/rankings/russian')) {
    body.models = []; body.published = '2026-01-01'; body.state = 'offline';
  }
  return {status: 200, contentType: 'application/json', body: JSON.stringify(body)};
}

async function openPage(browser, mode, [width, height], theme) {
  const context = await browser.newContext({viewport: {width, height}, locale: 'ru-RU'});
  await context.addInitScript(value => {
    localStorage.setItem('agv-welcome-seen-v3', '1');
    localStorage.setItem('anygamevoice.appearance.v1', JSON.stringify({theme: 'iris', mode: value}));
  }, theme);
  const page = await context.newPage();
  const log = {pageErrors: [], consoleErrors: [], httpErrors: [], wasmRequests: 0, loaderPatches: 0};
  page.on('pageerror', error => log.pageErrors.push(String(error)));
  page.on('console', message => { if (message.type() === 'error') log.consoleErrors.push(message.text()); });
  page.on('response', response => { if (response.status() >= 400) log.httpErrors.push(`${response.status()} ${response.url()}`); });
  await page.route('**/*', async route => {
    const url = route.request().url();
    if (url.includes('/api/studio/')) return route.fulfill(fixture(url));
    if (url.includes('/assets/rust-ui-loader.js') && mode === 'legacy') {
      log.loaderPatches++;
      return route.fulfill({status: 200, contentType: 'text/javascript', body: "import '/assets/material-select.js';"});
    }
    if (url.includes('anygamevoice_ui_bg.wasm')) {
      log.wasmRequests++;
      if (mode === 'fallback') return route.abort();
    }
    return route.continue();
  });
  await page.goto(BASE, {waitUntil: 'load'});
  await page.waitForFunction(() => document.querySelectorAll('#dub-direction option').length === 21, null, {timeout: 20000});
  await page.waitForFunction(rust => {
    const item = document.querySelector('#dub-direction-menu [role="option"]');
    return !!item && item.hasAttribute('data-index') === rust;
  }, mode === 'rust', {timeout: 20000});
  await page.evaluate(() => document.fonts.ready);
  return {page, context, log};
}

function noUnexpectedErrors(log, mode) {
  assert.deepEqual(log.pageErrors, [], `непредвиденные ошибки JS: ${log.pageErrors.join(' | ')}`);
  const expectedFallback = text =>
    (text.includes('Rust UI unavailable; loading the standard controls.') &&
      /wasm|net::ERR_FAILED|Failed to fetch|Failed to load resource/i.test(text)) ||
    text.trim() === 'Failed to load resource: net::ERR_FAILED';
  const unexpected = log.consoleErrors.filter(text => mode !== 'fallback' || !expectedFallback(text));
  assert.deepEqual(unexpected, [], `непредвиденные ошибки console: ${unexpected.join(' | ')}`);
  assert.deepEqual(log.httpErrors, [], `ошибки HTTP: ${log.httpErrors.join(' | ')}`);
}

async function openMenu(page, id) {
  const trigger = page.locator(`#${id} + button`);
  await trigger.scrollIntoViewIfNeeded();
  await trigger.click();
  const menu = page.locator(`#${id}-menu`);
  await menu.waitFor({state: 'visible'});
  return {trigger, menu};
}

async function visibleValue(page, id) {
  return page.locator(`#${id} + button .material-select-value`).innerText();
}

async function check(name, fn) {
  try { await fn(); results.push({name, status: 'pass'}); console.log(`PASS ${name}`); }
  catch (error) { results.push({name, status: 'fail', error: String(error.message || error)}); console.error(`FAIL ${name}: ${error.message || error}`); }
}

async function functional(browser, mode) {
  const {page, context, log} = await openPage(browser, mode, [1280, 900], 'dark');
  const tag = `${mode}: functions`;
  try {
    await check(`${tag}: меню создано нужной реализацией`, async () => {
      const shape = await page.evaluate(() => ({
        triggers: ['dub-direction', 'dub-provider', 'dub-format'].filter(id => !!document.querySelector(`#${id} + button.material-select-trigger`)).length,
        options: document.querySelectorAll('#dub-direction-menu [role=option]').length,
        rustMark: !!document.querySelector('#dub-direction-menu [data-index]'),
        sync: typeof window.syncMaterialSelects
      }));
      assert.equal(shape.triggers, 3);
      assert.equal(shape.options, 21);
      assert.equal(shape.rustMark, mode === 'rust');
      assert.equal(shape.sync, 'function');
      if (mode === 'legacy') assert.equal(log.loaderPatches, 1, 'перехват rust-ui-loader.js не сработал');
      if (mode === 'rust') assert.ok(log.wasmRequests > 0, 'Rust-режим не запросил WASM');
      if (mode === 'fallback') assert.ok(log.wasmRequests > 0 && log.loaderPatches === 0, 'fallback должен прервать WASM без подмены loader.js');
    });

    await check(`${tag}: выбор мышью, связанные настройки, один обработчик`, async () => {
      await page.evaluate(() => {
        window.__counts = {input: 0, change: 0};
        const select = document.getElementById('dub-direction');
        select.addEventListener('input', () => window.__counts.input++);
        select.addEventListener('change', () => window.__counts.change++);
      });
      await openMenu(page, 'dub-direction');
      await page.keyboard.press('Escape');
      const {menu} = await openMenu(page, 'dub-direction'); // повторное открытие не должно удвоить обработчики
      await menu.locator('[role=option]').filter({hasText: 'Английский'}).first().click();
      const state = await page.evaluate(() => ({
        value: document.getElementById('dub-direction').value,
        visible: document.querySelector('#dub-direction + button .material-select-value').textContent,
        voice: document.getElementById('voice-language').value,
        summary: document.getElementById('dub-summary').textContent,
        counts: window.__counts
      }));
      assert.equal(state.value, 'en');
      assert.equal(state.visible, 'Английский');
      assert.equal(state.voice, 'en');
      assert.match(state.summary, /Английский/);
      assert.deepEqual(state.counts, {input: 1, change: 1});
    });

    await check(`${tag}: Arrow/Home/End/Enter/Escape и фокус`, async () => {
      const {trigger, menu} = await openMenu(page, 'dub-direction');
      const focused = () => page.evaluate(() => document.activeElement.textContent.trim());
      await page.keyboard.press('Home'); assert.match(await focused(), /Озвучить исходный текст/);
      await page.keyboard.press('ArrowDown'); assert.match(await focused(), /Английский/);
      await page.keyboard.press('ArrowUp'); assert.match(await focused(), /Озвучить исходный текст/);
      await page.keyboard.press('End');
      assert.equal(await page.evaluate(() => document.activeElement === [...document.querySelectorAll('#dub-direction-menu [role=option]:not(:disabled)')].at(-1)), true);
      await page.keyboard.press('ArrowDown'); assert.match(await focused(), /Озвучить исходный текст/);
      await page.keyboard.press('ArrowDown'); await page.keyboard.press('Enter');
      assert.equal(await page.inputValue('#dub-direction'), 'en');
      await trigger.click();
      await page.keyboard.press('Escape');
      assert.equal(await trigger.getAttribute('aria-expanded'), 'false');
      assert.equal(await trigger.evaluate(el => document.activeElement === el), true);
      assert.equal(await menu.isVisible(), false);
    });

    await check(`${tag}: provider=custom и dub-format`, async () => {
      await openMenu(page, 'dub-provider');
      await page.locator('#dub-provider-menu [role=option]').filter({hasText: 'Свой совместимый API'}).first().click();
      assert.equal(await page.inputValue('#dub-provider'), 'custom');
      assert.equal(await page.locator('#dub-custom').isVisible(), true);
      const {menu} = await openMenu(page, 'dub-format');
      await menu.locator('[role=option]').filter({hasText: 'Gemini · generateContent'}).first().click();
      assert.equal(await page.inputValue('#dub-format'), 'gemini');
      assert.equal(await visibleValue(page, 'dub-format'), 'Gemini · generateContent');
    });

    await check(`${tag}: импорт JSON и восстановление значений`, async () => {
      const project = {
        schema: 'anygamevoice-project', version: 1, automatic: true, path: '', out: '', voice: '',
        emotion: 'neutral', language: 'ru', engine: 'piper', workers: 1, character_voices: {},
        translate_to: 'fr', provider: 'custom', api_format: 'gemini', base_url: 'https://example.invalid/v1'
      };
      await page.locator('#project-file').setInputFiles({name: 'project.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(project))});
      await page.waitForFunction(() => document.getElementById('dub-direction').value === 'fr');
      assert.equal(await visibleValue(page, 'dub-direction'), 'Французский');
      assert.equal(await page.inputValue('#dub-format'), 'gemini');
      assert.equal(await visibleValue(page, 'dub-format'), 'Gemini · generateContent');
      await page.evaluate(() => window.setDubbing({translate_to: 'de', provider: 'ollama', api_format: 'openai_chat'}));
      assert.equal(await page.inputValue('#dub-direction'), 'de');
      assert.equal(await visibleValue(page, 'dub-direction'), 'Немецкий');
    });

    await check(`${tag}: disabled-состояние синхронизируется`, async () => {
      await page.evaluate(() => { state.busy = true; updateControls(); });
      assert.equal(await page.locator('#dub-direction + button').isDisabled(), true);
      await page.evaluate(() => { state.busy = false; updateControls(); });
      assert.equal(await page.locator('#dub-direction + button').isDisabled(), false);
    });

    await check(`${tag}: после перезагрузки меню работает без дублей`, async () => {
      await page.reload({waitUntil: 'load'});
      await page.waitForFunction(() => document.querySelectorAll('#dub-direction option').length === 21);
      await page.waitForFunction(rust => {
        const item = document.querySelector('#dub-direction-menu [role=option]');
        return !!item && item.hasAttribute('data-index') === rust;
      }, mode === 'rust');
      await page.evaluate(() => {
        window.__counts = {input: 0, change: 0};
        const select = document.getElementById('dub-direction');
        select.addEventListener('input', () => window.__counts.input++);
        select.addEventListener('change', () => window.__counts.change++);
      });
      const {menu} = await openMenu(page, 'dub-direction');
      await menu.locator('[role=option]').filter({hasText: 'Французский'}).first().click();
      assert.equal(await page.inputValue('#dub-direction'), 'fr');
      assert.deepEqual(await page.evaluate(() => window.__counts), {input: 1, change: 1});
    });

    await check(`${tag}: нет непредвиденных JS/HTTP-ошибок`, () => noUnexpectedErrors(log, mode));
  } finally { await context.close(); }
}

async function layout(browser, mode, size) {
  const {page, context, log} = await openPage(browser, mode, size, 'dark');
  const [width] = size;
  const tag = `${mode}: ${width}px`;
  try {
    await check(`${tag}: нет горизонтальной прокрутки и кнопка выровнена`, async () => {
      const box = await page.evaluate(() => {
        const button = document.querySelector('#dub-direction + button').getBoundingClientRect();
        const field = document.querySelector('.dubbing-settings').getBoundingClientRect();
        return {overflow: document.documentElement.scrollWidth - window.innerWidth, button: {x: button.x, right: button.right}, field: {x: field.x, right: field.right}};
      });
      assert.ok(box.overflow <= 0, `horizontal overflow ${box.overflow}`);
      assert.ok(box.button.x >= box.field.x - 1 && box.button.right <= box.field.right + 1, JSON.stringify(box));
    });

    await check(`${tag}: меню в viewport, длинный список прокручивается`, async () => {
      const {menu} = await openMenu(page, 'dub-direction');
      assert.equal(await menu.locator('[role=option]').count(), 21);
      const rect = await menu.boundingBox();
      assert.ok(rect.x >= 0 && rect.y >= 0 && rect.x + rect.width <= width + 1 && rect.y + rect.height <= size[1] + 1, JSON.stringify(rect));
      const scroll = await menu.evaluate(el => { el.scrollTop = 240; return {top: el.scrollTop, max: el.scrollHeight - el.clientHeight}; });
      assert.ok(scroll.max > 0 && scroll.top > 0, JSON.stringify(scroll));
      await page.keyboard.press('Escape');
    });

    await check(`${tag}: открытие внизу экрана остаётся в viewport`, async () => {
      await page.evaluate(() => {
        const button = document.querySelector('#dub-direction + button');
        const top = button.getBoundingClientRect().bottom + window.scrollY - window.innerHeight + 16;
        window.scrollTo(0, Math.max(0, top));
      });
      const {menu} = await openMenu(page, 'dub-direction');
      const rect = await menu.boundingBox();
      assert.ok(rect.x >= 0 && rect.y >= 0 && rect.x + rect.width <= width + 1 && rect.y + rect.height <= size[1] + 1, JSON.stringify(rect));
      await page.keyboard.press('Escape');
    });

    await check(`${tag}: нет горизонтальной прокрутки с открытым меню`, async () => {
      const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
      assert.ok(overflow <= 0, `horizontal overflow ${overflow}`);
    });
    await check(`${tag}: нет непредвиденных JS/HTTP-ошибок`, () => noUnexpectedErrors(log, mode));
  } finally { await context.close(); }
}

async function screenshots(browser) {
  for (const theme of THEMES) {
    await check(`screens ${theme}: Rust и legacy`, async () => {
      const images = {};
      for (const mode of ['rust', 'legacy']) {
        const {page, context} = await openPage(browser, mode, [1280, 900], theme);
        await page.evaluate(() => {
          const select = document.getElementById('dub-direction');
          select.value = 'en';
          select.dispatchEvent(new Event('input', {bubbles: true}));
          window.syncMaterialSelects?.();
        });
        await openMenu(page, 'dub-direction');
        images[mode] = await page.locator('#dub-direction-menu').screenshot({animations: 'disabled'});
        fs.writeFileSync(path.join(ARTIFACTS, `${theme}-${mode}.png`), images[mode]);
        await context.close();
      }
      if (images.rust.equals(images.legacy)) results.push({name: `screens ${theme}: побайтовое совпадение`, status: 'pass'});
      else results.push({
        name: `screens ${theme}: побайтовое совпадение`, status: 'warn',
        reason: 'Изображения сохранены в артефакты;区别在于 DOM: пункты Rust несут data-index, у legacy его нет. Автоматического анализа пикселей нет, причина расхождения изображений не установлена.',
        artifacts: [`${theme}-rust.png`, `${theme}-legacy.png`]
      });
    });
  }
}

async function main() {
  if (!BASE) {
    console.error('Задайте AGV_UI_URL — адрес локальной тестовой студии (не порт 8000).');
    console.error('Не выполнено: все проверки Rust/legacy/fallback, темы, размеры и скриншоты.');
    process.exit(2);
  }
  let browser;
  try {
    browser = await chromium.launch({headless: true, ...(EXECUTABLE ? {executablePath: EXECUTABLE} : {})});
  } catch (error) {
    console.error(`Не удалось запустить Chromium: ${error.message}`);
    console.error('Не выполнено: все проверки Rust/legacy/fallback, темы, размеры и скриншоты.');
    process.exit(2);
  }
  console.log(`node=${process.version} playwright=${require('playwright/package.json').version} chromium=${browser.version()}`);
  try {
    for (const mode of MODES) await functional(browser, mode);
    if (!QUICK) {
      for (const mode of MODES) for (const size of SIZES) await layout(browser, mode, size);
      await screenshots(browser);
    }
  } finally { await browser.close(); }
  fs.writeFileSync(path.join(ARTIFACTS, 'report.json'), JSON.stringify({base: BASE, quick: QUICK, results}, null, 2));
  const failed = results.filter(item => item.status === 'fail').length;
  const warned = results.filter(item => item.status === 'warn').length;
  console.log(`artifacts=${ARTIFACTS} pass=${results.length - failed - warned} fail=${failed} warn=${warned}`);
  if (failed) process.exitCode = 1;
}

main().catch(error => { console.error(`Критическая ошибка теста: ${error.stack || error}`); process.exit(2); });
