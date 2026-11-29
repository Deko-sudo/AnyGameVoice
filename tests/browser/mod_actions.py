"""Exercise finished mod actions without launching a game or touching its files."""
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import urlsplit
import json
import os

from playwright.sync_api import expect, sync_playwright
from project_parity import Fixture, GAME, ROOT, studio


class ModFixture(Fixture):
    def __init__(self):
        super().__init__()
        self.actions = []
        self.verify_error = True

    def intercept(self, route):
        path = urlsplit(route.request.url).path.removeprefix("/api/studio/")
        if path.startswith("mod/") and path.split("/")[-1] in ("verify", "disable", "launch", "open-folder"):
            action = path.split("/")[-1]
            self.actions.append(action)
            if action == "verify":
                if self.verify_error:
                    self.verify_error = False
                    return route.fulfill(status=500, json={"detail": "Fixture verification failed"})
                return route.fulfill(json={"status": "done", "installation": self.jobs[1]["result"]["installation"]})
            if action == "disable":
                return route.fulfill(json={"engine": "renpy", "status": "disabled", "note": "Fixture disabled"})
            return route.fulfill(json={"note": "Fixture launch" if action == "launch" else "Fixture folder"})
        data = super().reply(path, route.request.post_data_json)
        if path == "auto":
            self.jobs[1]["result"]["installation"] = {"engine": "renpy", "status": "installed", "path": "/fixture/mod",
                                                     "verification": {"status": "ok"}}
        route.fulfill(json=data or {"detail": "offline fixture"}, status=200 if data is not None else 503)


def exercise(browser, base):
    fixture = ModFixture()
    with browser.new_context() as context:
        context.add_init_script("localStorage.setItem('agv-welcome-seen-v3','1')")
        page = context.new_page()
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        context.route("**/api/studio/**", fixture.intercept)
        page.goto(base)
        expect(page.locator("#dub-direction option")).to_have_count(3)
        page.locator("#game-path").fill(GAME)
        page.locator("#game-path").press("Enter")
        expect(page.locator("#stat-lines")).to_have_text("8")
        page.locator("#dub-model").fill("fixture-model")
        page.locator("#generate-button").click()
        verify = page.get_by_role("button", name="Проверить озвучку", exact=True)
        expect(verify).to_be_enabled()
        verify.click()
        expect(page.locator("#notice")).to_have_text("Fixture verification failed")
        expect(verify).to_be_enabled()
        verify.click()
        expect(page.locator("#notice")).to_have_text("Проверка мода пройдена. Файлы соответствуют сценарию.")
        expect(verify).to_be_enabled()
        page.get_by_role("button", name="Открыть папку результата").click()
        page.get_by_role("button", name="Запустить Ren’Py", exact=True).click()
        expect(page.locator("#notice")).to_have_text("Fixture launch")
        with page.expect_download() as saved:
            page.get_by_role("button", name="Скачать манифест").click()
        assert json.loads(saved.value.path().read_bytes())["installation"]["status"] == "installed"
        page.get_by_role("button", name="Отключить озвучку").click()
        expect(page.locator("#auto-title")).to_have_text("Мод отключён")
        expect(page.locator("#notice")).to_have_text("Fixture disabled")
        expect(verify).to_have_count(0)
        assert fixture.actions == ["verify", "verify", "open-folder", "launch", "disable"]
        assert not errors, errors
        print("Mod verification retry, repeated verification, folder, launch, manifest and disable checks passed", flush=True)


def main():
    with TemporaryDirectory(prefix="agv-mod-actions-") as tmp, sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=os.getenv("AGV_CHROMIUM_EXECUTABLE"))
        try:
            with studio(ROOT, Path(tmp)) as base:
                exercise(browser, base)
        finally:
            browser.close()


if __name__ == "__main__":
    main()
