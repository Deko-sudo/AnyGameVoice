"""Project file compatibility, validation, editor recovery and secret exclusion."""
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import urlsplit
import json
import os

from playwright.sync_api import expect, sync_playwright
from project_parity import Fixture, GAME, ROOT, studio


def exercise(browser, base):
    fixture = Fixture()
    payloads = []
    with browser.new_context() as context:
        context.add_init_script("localStorage.setItem('agv-welcome-seen-v3','1')")
        page = context.new_page()
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))

        def intercept(route):
            path = urlsplit(route.request.url).path.removeprefix("/api/studio/")
            body = route.request.post_data_json
            if body is not None:
                payloads.append(body)
            if path == "project/voice-blend" and isinstance(body, dict) and body.get("strength", 0) > 1:
                return route.fulfill(status=422, json={"detail": [{"loc": ["body", "strength"], "msg": "must be <= 1"}]})
            data = fixture.reply(path, body)
            route.fulfill(json=data or {"detail": "offline fixture"}, status=200 if data is not None else 503)

        context.route("**/api/studio/**", intercept)
        page.goto(base)
        expect(page.locator("#dub-direction option")).to_have_count(3)
        valid = {"schema": "anygamevoice-project", "version": 1, "path": "", "engine": "piper",
                 "voice": "", "out": "/fixture/result", "emotion": "neutral", "language": "ru",
                 "character_voices": {"__proto__": "/fixture/special.onnx"}, "workers": 4}

        def upload(source):
            page.locator("#project-file").set_input_files({
                "name": "project.json", "mimeType": "application/json", "buffer": source.encode(),
            })

        for source, expected in [
            ("{", "Проверьте синтаксис JSON"),
            (json.dumps(dict(valid, schema="other")), "Выберите JSON-файл"),
            (json.dumps(dict(valid, character_voices=[])), "Некорректные назначения"),
            (json.dumps(dict(valid, voice_blend={"strength": 1.5})), "Сила переноса тембра"),
            (json.dumps(dict(valid, character_voices={"mira": 1})), "Некорректные назначения"),
            (json.dumps(dict(valid, base_url="https://example.invalid/?key=secret")), "Укажите HTTP(S)-адрес"),
            (" " * 1_000_001, "Файл проекта слишком большой"),
        ]:
            upload(source)
            expect(page.locator("#notice")).to_contain_text(expected)
            expect(page.locator("#project-file")).to_have_value("")

        upload(json.dumps(valid))
        expect(page.locator("#worker-count")).to_have_value("4")
        expect(page.locator("#dub-options")).to_be_hidden()
        page.evaluate("studioRust.mount_project_io(); studioRust.mount_project_io()")
        page.locator("#project-json-open").click()
        editor = page.locator("#project-json-text")
        editor.fill("{")
        page.locator("#project-json-apply").click()
        expect(page.locator("#project-json-error")).to_contain_text("Проверьте синтаксис JSON")
        expect(page.locator("#project-json-apply")).to_be_enabled()
        editor.fill(json.dumps(dict(valid, api_key="test-secret")))
        with page.expect_download() as saved:
            page.locator("#project-json-download").click()
        downloaded = json.loads(saved.value.path().read_bytes())
        assert downloaded["character_voices"]["__proto__"] == "/fixture/special.onnx"
        assert "api_key" not in downloaded
        assert downloaded["voice_blend"]["strength"] == 0.95
        page.locator("#project-json-apply").click()
        expect(page.locator("#project-json-dialog")).not_to_be_visible()
        expect(page.locator("#notice")).to_have_text("Настройки JSON применены.")

        upload(json.dumps(dict(valid, path=GAME)))
        expect(page.locator("#stat-lines")).to_have_text("8")
        page.locator("#project-json-open").click()
        editor.fill(json.dumps(valid))
        page.locator("#project-json-apply").click()
        expect(page.locator("#project-json-error")).to_contain_text("Оставьте путь к открытой игре")
        expect(page.locator("#project-json-dialog")).to_be_visible()
        assert "test-secret" not in json.dumps(payloads)
        assert not errors, errors
        print("Old projects, invalid JSON, size limit, editor recovery, special character names and secret exclusion passed", flush=True)


def main():
    with TemporaryDirectory(prefix="agv-project-files-") as tmp, sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=os.getenv("AGV_CHROMIUM_EXECUTABLE"))
        try:
            with studio(ROOT, Path(tmp)) as base:
                exercise(browser, base)
        finally:
            browser.close()


if __name__ == "__main__":
    main()
