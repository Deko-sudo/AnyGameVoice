"""Check retries, cancellation and restart recovery in the automatic workflow."""
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import urlsplit
import os

from playwright.sync_api import expect, sync_playwright
from project_parity import Fixture, GAME, ROOT, studio


class WorkflowFixture(Fixture):
    def __init__(self):
        super().__init__()
        self.fail_next = True
        self.attempts = []
        self.finished = {}
        self.cancelled = []

    def intercept(self, route):
        path = urlsplit(route.request.url).path.removeprefix("/api/studio/")
        if path == "auto":
            self.attempts.append(route.request.post_data_json)
            if self.fail_next:
                self.fail_next = False
                return route.fulfill(status=500, json={"detail": "Fixture start failed"})
            response = super().reply(path, route.request.post_data_json)
            job_id = response["job_id"]
            self.finished[job_id] = self.jobs[job_id]
            self.jobs[job_id] = dict(self.jobs[job_id], result=None, status="running", stage="synthesis", succeeded=0)
            return route.fulfill(json=response)
        if path.endswith("/cancel"):
            job_id = int(path.split("/")[1])
            self.cancelled.append(job_id)
            self.jobs[job_id] = dict(self.jobs[job_id], status="cancelled")
            return route.fulfill(json={"status": "cancelling"})
        data = super().reply(path, route.request.post_data_json)
        route.fulfill(json=data or {"detail": "offline fixture"}, status=200 if data is not None else 503)


def exercise(browser, base):
    fixture = WorkflowFixture()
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
        page.locator("#dub-trial").click()
        expect(page.locator("#auto-title")).to_have_text("Автоматический запуск остановлен")
        expect(page.locator("#auto-retry")).to_be_enabled()
        page.locator("#auto-retry").click()
        expect(page.locator("#cancel-button")).to_be_visible()
        page.locator("#cancel-button").click()
        expect(page.locator("#jobs-content")).to_contain_text("Генерация остановлена")
        assert fixture.cancelled == [1]
        page.locator("#auto-retry").click()
        expect(page.locator("#cancel-button")).to_be_visible()
        fixture.jobs[2] = fixture.finished[2]
        expect(page.locator("#jobs-panel audio")).to_have_count(3)
        assert len(fixture.attempts) == 3
        assert all(attempt["trial"] and attempt["translate_to"] == "ru" for attempt in fixture.attempts)
        page.reload()
        expect(page.locator("#jobs-panel audio")).to_have_count(3)
        fixture.jobs[2] = dict(fixture.jobs[2], game_path="/fixture/Other")
        page.reload()
        expect(page.locator("#auto-title")).to_have_text("Проект восстановлен")
        expect(page.locator("#auto-retry")).to_be_enabled()
        expect(page.locator("#game-path")).to_have_value(GAME)
        assert not errors, errors
        print("Automatic start error, retry, cancellation, trial intent and restart recovery passed", flush=True)


def main():
    with TemporaryDirectory(prefix="agv-workflow-") as tmp, sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=os.getenv("AGV_CHROMIUM_EXECUTABLE"))
        try:
            with studio(ROOT, Path(tmp)) as base:
                exercise(browser, base)
        finally:
            browser.close()


if __name__ == "__main__":
    main()
