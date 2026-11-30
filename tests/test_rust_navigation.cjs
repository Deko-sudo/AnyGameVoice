'use strict';
// Run on an isolated local studio. API responses are fixtures, never real games or providers.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {chromium} = require(process.env.AGV_PLAYWRIGHT_MODULE || 'playwright');
const names = ['dialogue', 'voices', 'jobs', 'research'];

async function visuallyEqual(browser, left, right) {
  if (left.equals(right)) return true;
  const page = await browser.newPage();
  try {
    return await page.evaluate(async ([a, b]) => {
      const load = src => new Promise((resolve, reject) => {
        const image = new Image(); image.onload = () => resolve(image); image.onerror = reject; image.src = src;
      });
      const images = await Promise.all([load(a), load(b)]);
      if (images[0].width !== images[1].width || images[0].height !== images[1].height) return false;
      const canvas = document.createElement('canvas');
      canvas.width = images[0].width; canvas.height = images[0].height;
      const context = canvas.getContext('2d');
      const pixels = images.map(image => { context.drawImage(image, 0, 0); return context.getImageData(0, 0, canvas.width, canvas.height).data; });
      let changed = 0, largest = 0;
      for (let i = 0; i < pixels[0].length; i += 4) {
        let delta = 0;
        for (let c = 0; c < 4; c++) delta = Math.max(delta, Math.abs(pixels[0][i + c] - pixels[1][i + c]));
        if (delta) { changed++; largest = Math.max(largest, delta); }
      }
      // Chromium can vary a few anti-aliased pixels by up to two color units.
      return changed <= 4 && largest <= 2;
    }, [left, right].map(image => `data:image/png;base64,${image.toString('base64')}`));
  } finally { await page.close(); }
}

async function main() {
  const url = new URL(process.env.AGV_UI_URL || '');
  if (!['localhost', '127.0.0.1', '[::1]'].includes(url.hostname)) throw new Error('AGV_UI_URL must point to localhost');
  const options = {};
  if (process.env.AGV_CHROMIUM_EXECUTABLE) options.executablePath = process.env.AGV_CHROMIUM_EXECUTABLE;
  if (process.env.AGV_CHROMIUM_NO_SANDBOX === '1') options.args = ['--no-sandbox'];
  const browser = await chromium.launch(options);
  try {
    for (const width of [390, 1280]) {
      const screenshots = {};
      for (const mode of ['rust', 'legacy']) {
        const context = await browser.newContext({viewport: {width, height: 900}, locale: 'ru-RU'});
        await context.addInitScript(() => localStorage.setItem('agv-welcome-seen-v3', '1'));
        const page = await context.newPage();
        const errors = [];
        page.on('pageerror', error => errors.push(error.message));
        await page.route('**/api/studio/**', route => {
          const endpoint = route.request().url();
          const data = endpoint.includes('/voices') ? {voices: [], engines: {}, translation_languages: {}} :
            endpoint.includes('/games') ? {games: [], libraries: [], folder_shortcuts: []} :
            endpoint.includes('/models/plan') ? {hardware: {}, tts: [], research: [], searches: []} :
            endpoint.includes('/cloud/rankings/russian') ? {models: [], state: 'offline'} : {};
          return route.fulfill({json: data});
        });
        await page.route('**/assets/rust-ui-loader.js', async route => {
          if (mode !== 'legacy') return route.continue();
          const response = await route.fetch();
          const source = await response.text();
          assert.ok(source.includes('await rust.boot_studio();'));
          return route.fulfill({response, body: source.replace('await rust.boot_studio();', "await rust.boot_studio(); rust.unmount_navigation(); await import('/assets/navigation-baseline-fixture.js');")});
        });
        await page.route('**/assets/navigation-baseline-fixture.js', route => route.fulfill({contentType: 'text/javascript', path: path.join(__dirname, 'ui_rust_parity', 'navigation-baseline-fixture.js')}));
        await page.goto(url.origin, {waitUntil: 'load'});
        await page.waitForFunction(() => document.querySelectorAll('.material-select-trigger').length === 3);
        await page.waitForFunction(() => typeof window.setTab === 'function');
        await page.waitForFunction(() => document.querySelectorAll('#dub-direction option').length === 1);
        screenshots[mode] = [];
        for (const name of names) {
          await page.locator(`[data-tab="${name}"]`).click();
          const actual = await page.evaluate(() => ({
            tab: document.querySelector('[data-tab][aria-current="page"]').dataset.tab,
            panels: ['dialogue', 'voices', 'jobs', 'research'].map(name => !document.getElementById(`${name}-panel`).hidden),
            active: Array.from(document.querySelectorAll('[data-tab]')).map(button => ({active: button.classList.contains('active'), current: button.getAttribute('aria-current')}))
          }));
          assert.equal(actual.tab, name, `${mode} ${name} state`);
          assert.deepEqual(actual.panels, names.map(item => item === name), `${mode} ${name} panels`);
          assert.deepEqual(actual.active, names.map(item => ({active: item === name, current: item === name ? 'page' : null})), `${mode} ${name} accessibility`);
          screenshots[mode].push(await page.screenshot({animations: 'disabled'}));
        }
        await page.evaluate(() => setTab('dialogue'));
        assert.equal(await page.evaluate(() => document.querySelector('[data-tab][aria-current="page"]').dataset.tab), 'dialogue');
        assert.equal(await page.locator('#dialogue-panel').isVisible(), true);
        await page.locator('[data-tab="jobs"]').focus();
        await page.keyboard.press('Enter');
        assert.equal(await page.locator('#jobs-panel').isVisible(), true);
        await page.locator('[data-tab="dialogue"]').focus();
        await page.keyboard.press('Space');
        assert.equal(await page.locator('#dialogue-panel').isVisible(), true);
        if (mode === 'rust') {
          await page.evaluate(async () => {
            const rust = await import('/assets/rust-ui/anygamevoice_ui.js');
            rust.mount_navigation(); rust.mount_navigation();
            window.__navCalls = 0;
            const observer = new MutationObserver(records => { window.__navCalls += records.length; });
            observer.observe(document.querySelector('[data-tab="voices"]'), {attributes: true, attributeFilter: ['aria-current']});
          });
          await page.locator('[data-tab="voices"]').click();
          assert.equal(await page.evaluate(() => window.__navCalls), 1, 'repeated mount must not duplicate handlers');
        }
        assert.deepEqual(errors, [], `${mode} page errors`);
        await context.close();
      }
      for (let i = 0; i < names.length; i++) {
        const legacyMatches = await visuallyEqual(browser, screenshots.rust[i], screenshots.legacy[i]);
        if (!legacyMatches) {
          for (const mode of ['rust', 'legacy']) fs.writeFileSync(path.join(os.tmpdir(), `agv-navigation-${width}-${names[i]}-${mode}.png`), screenshots[mode][i]);
        }
        assert.ok(legacyMatches, `${width}px ${names[i]} Rust and legacy screenshots differ`);
      }
      console.log(`${width}px: four tabs, keyboard navigation, programmatic navigation and idempotent mount match`);
    }
  } finally { await browser.close(); }
}
main().catch(error => { console.error(error); process.exitCode = 1; });
