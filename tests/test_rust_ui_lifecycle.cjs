// Run against an isolated studio using AGV_UI_URL and a local Playwright installation.
const assert = require('node:assert/strict');
const { chromium } = require(process.env.AGV_PLAYWRIGHT_MODULE || 'playwright');

async function main() {
  const url = process.env.AGV_UI_URL;
  if (!url) throw new Error('Set AGV_UI_URL to an isolated local studio.');
  const parsed = new URL(url);
  if (!['localhost', '127.0.0.1', '[::1]'].includes(parsed.hostname)) {
    throw new Error('AGV_UI_URL must point to localhost.');
  }

  const options = {};
  if (process.env.AGV_CHROMIUM_EXECUTABLE) options.executablePath = process.env.AGV_CHROMIUM_EXECUTABLE;
  if (process.env.AGV_CHROMIUM_NO_SANDBOX === '1') options.args = ['--no-sandbox'];
  const browser = await chromium.launch(options);
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.addInitScript(() => localStorage.setItem('agv-welcome-seen-v3', '1'));
    await page.route('**/api/studio/games', route => route.fulfill({ json: { games: [], libraries: [] } }));
    await page.route('**/api/studio/cloud/**', route => route.fulfill({ status: 503, json: { detail: 'offline test' } }));
    await page.goto(parsed.origin);
    await page.waitForFunction(() =>
      document.querySelectorAll('#dub-direction option').length === 21 &&
      document.querySelectorAll('.material-select-trigger').length === 3
    );
    await page.evaluate(async () => {
      window.rustModule = await import('/assets/rust-ui/anygamevoice_ui.js');
      window.inputCount = 0;
      document.getElementById('dub-direction').addEventListener('input', () => window.inputCount++);
    });

    for (let cycle = 0; cycle < 4; cycle++) {
      await page.evaluate(() => {
        window.rustModule.mount_material_selects();
        window.rustModule.mount_material_selects();
      });
      assert.equal(await page.locator('.material-select-trigger').count(), 3);
      assert.equal(await page.locator('.material-select-menu').count(), 3);
      await page.locator('#dub-direction + button').click();
      const name = cycle % 2 ? 'Русский' : 'Английский';
      await page.locator('#dub-direction-menu').getByRole('option', { name, exact: true }).click();
      assert.equal(await page.evaluate(() => window.inputCount), cycle + 1);

      const value = await page.inputValue('#dub-direction');
      await page.evaluate(() => {
        window.detachedMenu = document.getElementById('dub-direction-menu');
        window.rustModule.unmount_material_selects();
        window.rustModule.unmount_material_selects();
        window.detachedMenu.querySelector('[role=option]').click();
      });
      assert.equal(await page.evaluate(() => window.inputCount), cycle + 1);
      assert.equal(await page.locator('.material-select-trigger').count(), 0);
      assert.equal(await page.locator('.material-select-menu').count(), 0);
      assert.equal(await page.locator('#dub-direction').isVisible(), true);
      assert.equal(await page.inputValue('#dub-direction'), value);
      await page.evaluate(() => window.rustModule.mount_material_selects());
      assert.equal(await page.locator('#dub-direction + button').innerText(), name);
    }

    await page.evaluate(() => {
      const module = window.rustModule;
      module.unmount_material_selects();
      window.priorSync = () => 42;
      window.syncMaterialSelects = window.priorSync;
      const select = document.getElementById('dub-format');
      const parent = select.parentNode;
      const next = select.nextSibling;
      select.remove();
      let failed = false;
      try {
        module.mount_material_selects();
      } catch (error) {
        failed = String(error).includes('dub-format');
      }
      if (!failed || document.querySelectorAll('.material-select-trigger').length ||
          document.querySelectorAll('.material-select-menu').length ||
          window.syncMaterialSelects !== window.priorSync) {
        throw new Error('Partial initialization left state behind.');
      }
      parent.insertBefore(select, next);
      module.mount_material_selects();
      module.unmount_material_selects();
      if (window.syncMaterialSelects !== window.priorSync) {
        throw new Error('The previous sync callback was not restored.');
      }
      delete window.syncMaterialSelects;
      module.mount_material_selects();
    });
    assert.equal(await page.locator('.material-select-trigger').count(), 3);
    await page.locator('#dub-direction + button').click();
    await page.evaluate(() => window.rustModule.unmount_material_selects());
    assert.equal(await page.evaluate(() => document.activeElement.id), 'dub-direction');
    await page.evaluate(() => window.rustModule.mount_material_selects());
    assert.deepEqual(errors, []);
    console.log('Rust UI lifecycle passed: four mount/unmount cycles and initialization failure recovery.');
  } finally {
    await browser.close();
  }
}

main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
