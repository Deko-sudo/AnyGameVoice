"""Exercise game and SDK selection, recovery and request races on localhost."""
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import parse_qs, urlsplit
import os

from playwright.sync_api import expect, sync_playwright
from project_parity import Fixture, ROOT, studio

LIBRARY = "/fixture/SteamLibrary/steamapps/common"


class PickerFixture(Fixture):
    def __init__(self):
        super().__init__()
        self.prepared = []
        self.held_folder = None
        self.held_initial_folder = None
        self.hold_initial_folder = False
        self.held_games = None
        self.hold_games = False
        self.games_mode = "found"
        self.discovery_count = 0

    @staticmethod
    def folders(path):
        return {"path": path or "/fixture", "parent": "/fixture" if path else None,
                "folders": [{"name": "Signal", "path": LIBRARY + "/Signal"}] if path == LIBRARY else []}

    def intercept(self, route):
        url = urlsplit(route.request.url)
        if not url.path.startswith("/api/studio/"):
            return route.continue_()
        path = url.path.removeprefix("/api/studio/")
        if path == "games":
            self.discovery_count += 1
            if self.hold_games:
                self.held_games = route
                self.hold_games = False
                return
            if self.games_mode == "error":
                return route.fulfill(status=500, json={"detail": "Discovery unavailable"})
            return route.fulfill(json=self.games())
        if path == "folders":
            folder = parse_qs(url.query).get("path", [""])[0]
            if not folder and self.hold_initial_folder:
                self.held_initial_folder = route
                self.hold_initial_folder = False
                return
            if folder == "/slow":
                self.held_folder = route
                return
            if folder == "/denied":
                return route.fulfill(status=400, json={"detail": "Access denied"})
            return route.fulfill(json=self.folders(folder))
        if path == "prepare":
            self.prepared.append(route.request.post_data_json["path"])
            return route.fulfill(json={"ready": False, "issue": "Fixture selected", "candidates": []})
        data = super().reply(path, route.request.post_data_json)
        route.fulfill(json=data or {"detail": "offline fixture"}, status=200 if data is not None else 503)

    def games(self):
        return {"games": [] if self.games_mode == "empty" else [
            {"appid": 20, "name": "Zulu", "path": LIBRARY + "/Zulu"},
            {"appid": 1, "name": "Alpha", "path": LIBRARY + "/Alpha", "source": "GOG"},
            {"appid": 340, "name": "Lost Coast", "path": LIBRARY + "/Lost Coast"}],
            "libraries": [LIBRARY], "folder_shortcuts": [{"name": "Steam Library", "path": LIBRARY}]}


def exercise(browser, base):
    fixture = PickerFixture()
    with browser.new_context(viewport={"width": 1280, "height": 900}) as context:
        context.add_init_script("localStorage.setItem('agv-welcome-seen-v3','1')")
        page = context.new_page()
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        context.route("**/api/studio/**", fixture.intercept)
        page.goto(base)
        expect(page.locator("#steam-games")).to_have_text("Выбрать из библиотеки (3)")
        # Repeated mounting must not start a second discovery or add event handlers.
        page.evaluate("studioRust.mount_picker(); studioRust.mount_picker()")
        assert fixture.discovery_count == 1
        page.locator("#extract-button").click()
        expect(page.locator("#folder-path")).to_have_value(LIBRARY)
        expect(page.locator("#folder-shortcuts")).to_contain_text("Steam Library")
        page.locator("#folder-list").get_by_role("button", name="Signal").click()
        expect(page.locator("#folder-path")).to_have_value(LIBRARY + "/Signal")
        page.locator("#folder-up").click()
        expect(page.locator("#folder-path")).to_have_value("/fixture")
        path = page.locator("#folder-path")

        def navigate(value):
            path.fill(value)
            path.press("Enter")
            if value not in ("/slow", "/denied"):
                expect(page.locator("#folder-select")).to_be_enabled()

        navigate("/denied")
        expect(page.locator("#folder-error")).to_contain_text("Access denied")
        expect(page.locator("#folder-select")).to_be_disabled()
        navigate("/slow")
        expect(page.locator("#folder-select")).to_be_disabled()
        navigate("/latest & signal")
        expect(path).to_have_value("/latest & signal")
        stale = fixture.held_folder
        stale.fulfill(json=fixture.folders("/slow"))
        page.wait_for_function("document.getElementById('folder-path').value === '/latest & signal'")
        expect(page.locator("#folder-error")).to_be_hidden()
        page.locator("#folder-select").click()
        expect(page.locator("#folder-picker")).not_to_be_visible()
        expect(page.locator("#notice")).to_have_text("Fixture selected")
        assert fixture.prepared == ["/latest & signal"]

        # A failed late request must not repaint a reopened dialog.
        page.locator("#browse-game").click()
        expect(path).to_have_value(LIBRARY)
        navigate("/slow")
        page.keyboard.press("Escape")
        expect(page.locator("#folder-picker")).not_to_be_visible()
        expect(page.locator("#browse-game")).to_be_focused()
        page.locator("#browse-game").click()
        expect(path).to_have_value(LIBRARY)
        fixture.held_folder.fulfill(status=500, json={"detail": "Old failed request"})
        expect(page.locator("#folder-error")).to_be_hidden()

        # User navigation while libraries are still loading takes priority.
        page.keyboard.press("Escape")
        fixture.hold_games = True
        page.locator("#browse-game").click()
        navigate("/manual")
        expect(path).to_have_value("/manual")
        fixture.held_games.fulfill(json=fixture.games())
        expect(path).to_have_value("/manual")
        page.keyboard.press("Escape")

        # The same folder dialog saves an SDK and does not open it as a game.
        page.locator("#manual-settings").evaluate("(d) => d.open = true")
        fixture.hold_initial_folder = True
        page.locator("#browse-sdk").click()
        expect(page.locator("#folder-picker-title")).to_have_text("Выберите папку Ren’Py SDK")
        path.fill("/fixture/renpy-sdk")
        expect(page.locator("#folder-select")).to_be_disabled()
        # An initial listing arriving during typing must not replace the new path.
        assert fixture.held_initial_folder is not None
        fixture.held_initial_folder.fulfill(json=fixture.folders(""))
        expect(path).to_have_value("/fixture/renpy-sdk")
        expect(page.locator("#folder-list")).to_contain_text("Нажмите Enter")
        path.press("Enter")
        expect(page.locator("#folder-select")).to_be_enabled()
        page.locator("#folder-select").click()
        expect(page.locator("#renpy-sdk")).to_have_value("/fixture/renpy-sdk")
        assert page.evaluate("localStorage.getItem('agv-renpy-sdk')") == "/fixture/renpy-sdk"
        assert len(fixture.prepared) == 1

        page.locator("#steam-games").click()
        expect(page.locator("#steam-list button")).to_have_count(3)
        expect(page.locator("#steam-list button").first).to_contain_text("Lost Coast")
        page.locator("#steam-filter").fill("ALPHA")
        expect(page.locator("#steam-list button")).to_have_count(1)
        page.locator("#steam-filter").fill("missing")
        expect(page.locator("#steam-list")).to_have_text("По этому названию игр нет.")
        page.locator("#steam-filter").fill("ALPHA")
        page.locator("#steam-list button").click()
        expect(page.locator("#notice")).to_have_text("Fixture selected")
        assert fixture.prepared == ["/latest & signal", LIBRARY + "/Alpha"]
        page.locator("#steam-games").click()
        expect(page.locator("#steam-list button")).to_have_count(3)
        page.keyboard.press("Escape")
        expect(page.locator("#steam-games")).to_be_focused()

        fixture.games_mode = "error"
        fixture.hold_games = True
        page.locator("#steam-games").click()
        page.keyboard.press("Escape")
        page.locator("#steam-games").click()
        fixture.held_games.fulfill(status=500, json={"detail": "Discovery unavailable"})
        expect(page.locator("#steam-list")).to_contain_text("Discovery unavailable")
        page.keyboard.press("Escape")
        fixture.games_mode = "empty"
        page.locator("#steam-games").click()
        expect(page.locator("#steam-list")).to_contain_text("Игры не найдены")
        page.keyboard.press("Escape")
        assert not errors, errors
        print("Folder, Steam and SDK selection, recovery, focus and stale response checks passed", flush=True)


def main():
    with TemporaryDirectory(prefix="agv-picker-") as tmp, sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=os.getenv("AGV_CHROMIUM_EXECUTABLE"))
        try:
            with studio(ROOT, Path(tmp)) as base:
                exercise(browser, base)
        finally:
            browser.close()


if __name__ == "__main__":
    main()
