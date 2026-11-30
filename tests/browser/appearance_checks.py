"""All 120 palettes, custom colors, persistence, search and storage synchronization."""
from io import BytesIO
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile
import os
import subprocess

from playwright.sync_api import expect, sync_playwright
from project_parity import BASELINE, Fixture, ROOT, studio
from png_compare import equivalent


def exercise(browser, base):
    fixture = Fixture()
    with browser.new_context(viewport=dict(width=1280, height=900)) as context:
        context.add_init_script("localStorage.setItem('agv-welcome-seen-v3','1')")
        page = context.new_page()
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        context.route("**/api/studio/**", lambda r: r.fulfill(json=fixture.reply(r.request.url.split('/api/studio/')[1], r.request.post_data_json) or {}))
        page.goto(base)
        expect(page.locator("#appearance-current")).to_have_text("Ирис")
        page.locator("#appearance-button").click()
        expect(page.locator("#theme-grid input")).to_have_count(120)
        palette_values = page.evaluate("""() => {
            const rows = [];
            for (const mode of ['light', 'dark']) {
                const choice = document.querySelector(`[name=studio-mode][value=${mode}]`);
                choice.checked = true; choice.dispatchEvent(new Event('change', {bubbles: true}));
                for (const input of document.querySelectorAll('#theme-grid input')) {
                    input.checked = true; input.dispatchEvent(new Event('change', {bubbles: true}));
                    const style = getComputedStyle(document.documentElement);
                    rows.push([input.value, mode, style.getPropertyValue('--md-primary').trim(),
                        style.getPropertyValue('--md-surface').trim(), document.querySelector('meta[name=theme-color]').content]);
                }
            }
            return rows;
        }""")
        page.locator("#theme-search").fill("иРиС")
        expect(page.locator("#theme-grid label:visible")).to_have_count(1)
        page.locator("#theme-search").fill("absent fixture")
        expect(page.locator("#theme-search-empty")).to_be_visible()
        page.locator("#theme-search").fill("")
        page.locator(".custom-theme summary").click()
        page.locator("#custom-theme-name").fill("Ирис")
        page.locator("#custom-theme-form button").click()
        assert page.locator("#custom-theme-name").evaluate("e => e.validationMessage") == "Введите уникальное название темы."
        page.locator("#custom-theme-name").fill("Fixture Violet")
        page.locator("#custom-theme-color").fill("#be427d")
        page.locator("#custom-theme-form button").click()
        expect(page.locator("#palette-count")).to_have_text("121")
        expect(page.locator("#appearance-current")).to_have_text("Fixture Violet")
        custom = page.locator("html").get_attribute("data-theme")
        assert custom.startswith("user-")
        images = {}
        for mode in ("light", "dark"):
            page.locator(f'[name=studio-mode][value="{mode}"]').locator("..").click()
            page.evaluate("document.fonts.ready")
            for width in (320, 375, 390, 768, 1280, 1920):
                page.set_viewport_size(dict(width=width, height=900))
                page.mouse.move(0, 0)
                images[mode, width] = page.locator("#appearance-dialog").screenshot(animations="disabled")
        page.reload()
        expect(page.locator("#appearance-current")).to_have_text("Fixture Violet")
        expect(page.locator("html")).to_have_attribute("data-theme", custom)
        page.locator("#appearance-button").click()
        page.locator("#custom-theme-remove").click()
        expect(page.locator("#palette-count")).to_have_text("120")
        expect(page.locator("#appearance-current")).to_have_text("Ирис")
        page.locator("#appearance-reset").click()
        page.emulate_media(color_scheme="dark")
        expect(page.locator("html")).to_have_attribute("data-mode", "dark")
        page.emulate_media(color_scheme="light")
        expect(page.locator("html")).to_have_attribute("data-mode", "light")
        page.evaluate("""() => {
            localStorage.setItem('anygamevoice.appearance.v1', JSON.stringify({theme:'ocean',mode:'dark',custom:[]}));
            dispatchEvent(new StorageEvent('storage', {key:'anygamevoice.appearance.v1'}));
        }""")
        expect(page.locator("#appearance-current")).to_have_text("Океан")
        page.evaluate("""() => {
            localStorage.setItem('anygamevoice.appearance.v1', JSON.stringify({theme:'bad',mode:'bad',custom:[{id:'bad',name:'bad',seed:'invalid'}]}));
            dispatchEvent(new StorageEvent('storage', {key:'anygamevoice.appearance.v1'}));
        }""")
        expect(page.locator("#appearance-current")).to_have_text("Ирис")
        expect(page.locator("#palette-count")).to_have_text("120")
        assert not errors, errors
        return palette_values, images


def main():
    with TemporaryDirectory(prefix="agv-appearance-") as tmp, sync_playwright() as playwright:
        tmp = Path(tmp)
        stable = tmp / "stable"
        with ZipFile(BytesIO(subprocess.check_output(["git", "archive", "--format=zip", BASELINE], cwd=ROOT))) as archive:
            archive.extractall(stable)
        browser = playwright.chromium.launch(executable_path=os.getenv("AGV_CHROMIUM_EXECUTABLE"))
        try:
            results = []
            for name, root in (("rollback", stable), ("rust", ROOT)):
                scratch = tmp / name
                scratch.mkdir()
                with studio(root, scratch) as base:
                    results.append(exercise(browser, base))
                print(name, "120 themes, custom theme, reload and cross-tab sync passed", flush=True)
            assert results[0][0] == results[1][0], "Palette values differ"
            assert all(equivalent(png, results[1][1][key]) for key, png in results[0][1].items()), "Appearance screenshots differ"
            print("Matching 240 palette modes and 12 custom-theme screenshots", flush=True)
        finally:
            browser.close()


if __name__ == "__main__":
    main()
