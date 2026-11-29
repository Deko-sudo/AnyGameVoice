"""Check component installation consent, progress, cancellation and reload recovery."""
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import urlsplit
import os

from playwright.sync_api import expect, sync_playwright
from project_parity import Fixture, ROOT, studio


class SetupFixture(Fixture):
    def __init__(self):
        super().__init__()
        self.installs = []
        self.cancel_calls = 0
        self.cancel_error = True
        self.ready = False
        self.task_id = ""
        self.task_count = 0
        self.fail_voices_once = False
        self.task_status = "running"
        self.missing = False

    def plan(self):
        return {"supported": True, "ready": self.ready, "reason": "", "note": "Fixture plan",
                "download_bytes": 1048576, "components": [
                    {"id": "voice", "name": "Fixture voice", "needed": not self.ready, "estimated": False,
                     "download_bytes": 1048576, "license": "Fixture license", "note": "Fixture note",
                     "source": "https://huggingface.co/example/fixture"}]}

    def intercept(self, route):
        path = urlsplit(route.request.url).path.removeprefix("/api/studio/")
        if path == "setup/plan":
            return route.fulfill(json=self.plan())
        if path == "setup":
            self.installs.append(route.request.post_data_json)
            self.task_count += 1
            self.task_id = f"{self.task_count:032x}"
            self.task_status = "running"
            return route.fulfill(json={"task_id": self.task_id})
        if path.startswith("setup/") and path.endswith("/cancel"):
            assert path.split("/")[1] == self.task_id
            self.cancel_calls += 1
            if self.cancel_error:
                self.cancel_error = False
                return route.fulfill(status=500, json={"detail": "Fixture cancellation failed"})
            self.task_status = "cancelled"
            return route.fulfill(json={"status": "cancelling"})
        if path.startswith("setup/"):
            assert path.split("/")[1] == self.task_id
            if self.missing:
                return route.fulfill(status=404, json={"detail": "Unknown setup"})
            return route.fulfill(json={"id": self.task_id, "status": self.task_status, "stage": "downloading",
                                       "component": "Fixture voice", "received": 524288, "total": 1048576,
                                       "result": {"sdk": "/fixture/sdk", "language": "ru", "preview_duration": 1.25}
                                       if self.task_status == "done" else None})
        if path == "voices" and self.fail_voices_once:
            self.fail_voices_once = False
            return route.fulfill(status=500, json={"detail": "Temporary catalog failure"})
        data = super().reply(path, route.request.post_data_json)
        route.fulfill(json=data or {"detail": "offline fixture"}, status=200 if data is not None else 503)


def exercise(browser, base):
    fixture = SetupFixture()
    with browser.new_context() as context:
        context.add_init_script("localStorage.setItem('agv-welcome-seen-v3','1')")
        page = context.new_page()
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        context.route("**/api/studio/**", fixture.intercept)
        page.goto(base)
        expect(page.locator("#dub-direction option")).to_have_count(3)
        page.locator("#setup-button").click()
        expect(page.locator("#setup-list")).to_contain_text("1.0 МБ")
        assert fixture.installs == []
        page.evaluate("studioRust.mount_setup(); studioRust.mount_setup()")
        page.locator("#setup-install").click()
        expect(page.locator("#setup-progress")).to_have_attribute("value", "524288")
        expect(page.locator("#setup-button")).to_be_disabled()
        assert len(fixture.installs) == 1
        assert fixture.installs[0]["components"] == ["voice"]
        assert fixture.installs[0]["allow_downloads"] is True
        page.reload()
        expect(page.locator("#setup-dialog")).to_be_visible()
        expect(page.locator("#setup-progress")).to_have_attribute("value", "524288")
        page.locator("#setup-cancel").click()
        expect(page.locator("#setup-status")).to_have_text("Fixture cancellation failed")
        expect(page.locator("#setup-cancel")).to_be_enabled()
        page.locator("#setup-cancel").click()
        expect(page.locator("#setup-cancel")).to_be_hidden()
        expect(page.locator("#setup-button")).to_be_enabled()
        assert fixture.cancel_calls == 2
        assert page.evaluate("sessionStorage.getItem('agv-component-setup')") is None

        page.get_by_role("button", name="Закрыть подготовку компонентов").click()
        page.locator("#setup-button").click()
        page.locator("#setup-install").click()
        expect(page.locator("#setup-progress")).to_be_visible()
        fixture.ready = True
        fixture.fail_voices_once = True
        fixture.task_status = "done"
        expect(page.locator("#setup-status")).to_contain_text("Temporary catalog failure")
        assert page.evaluate("sessionStorage.getItem('agv-component-setup')") is not None
        expect(page.locator("#setup-status")).to_have_text("Компоненты готовы. Пробная запись 1.3 с выполнена.")
        expect(page.locator("#setup-install")).to_be_disabled()
        assert page.evaluate("localStorage.getItem('agv-renpy-sdk')") == "/fixture/sdk"
        assert page.evaluate("sessionStorage.getItem('agv-component-setup')") is None
        assert len(fixture.installs) == 2
        assert fixture.requests == []

        page.get_by_role("button", name="Закрыть подготовку компонентов").click()
        fixture.ready = False
        page.locator("#setup-button").click()
        page.locator("#setup-install").click()
        expect(page.locator("#setup-progress")).to_be_visible()
        fixture.missing = True
        expect(page.locator("#setup-status")).to_contain_text("Сервер перезапущен")
        expect(page.locator("#setup-button")).to_be_enabled()
        assert page.evaluate("sessionStorage.getItem('agv-component-setup')") is None
        assert not errors, errors
        print("Setup consent, progress, reload, cancellation error, success and server restart checks passed", flush=True)


def main():
    with TemporaryDirectory(prefix="agv-setup-") as tmp, sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=os.getenv("AGV_CHROMIUM_EXECUTABLE"))
        try:
            with studio(ROOT, Path(tmp)) as base:
                exercise(browser, base)
        finally:
            browser.close()


if __name__ == "__main__":
    main()
