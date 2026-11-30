"""Run the same project workflow on the rollback tag and the current checkout.

Run with the application dependencies, Python Playwright and Chromium installed:
    python tests/browser/project_parity.py
Set AGV_CHROMIUM_EXECUTABLE to use an existing compatible Chromium binary.
"""
from contextlib import contextmanager
from io import BytesIO
import os
import json
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
import time
from urllib.parse import parse_qs, urlsplit
from urllib.request import urlopen
import wave
from zipfile import ZipFile

from playwright.sync_api import expect, sync_playwright
from png_compare import equivalent

ROOT = Path(__file__).resolve().parents[2]
TAG = "stable-before-rust-ui-722835d"
BASELINE = "722835d09db955e1299c97ebdbf307549ec48bba"
GAME = "/fixture/Signal"
OUTPUT = "/fixture/result"
LINES = [
    dict(speaker="mira" if i % 2 else "lev", text=f"Signal {i}", source_file="script.rpy", line_no=i)
    for i in range(1, 9)
]


@contextmanager
def studio(root, scratch):
    # Uvicorn picks and holds a free loopback port for the child's entire lifetime.
    log = scratch / "server.log"
    with log.open("wb") as stream:
        process = subprocess.Popen(
            [sys.executable, "-B", "-m", "uvicorn", "app.ui_server:create_app", "--factory",
             "--host", "127.0.0.1", "--port", "0"], cwd=root, stdout=stream, stderr=stream,
            env={**os.environ, "ANYGAMEVOICE_HOME": str(scratch / "state"), "NO_COLOR": "1"},
        )
        try:
            for _ in range(200):
                msg = log.read_text(errors="replace")
                match = re.search(r"Uvicorn running on (http://127\.0\.0\.1:\d+)", msg)
                if match:
                    base = match[1]
                    with urlopen(base + "/api/health", timeout=5) as response:
                        assert response.status == 200
                    break
                if process.poll() is not None:
                    raise RuntimeError(msg)
                time.sleep(0.05)
            else:
                raise RuntimeError(f"Studio did not start: {msg}")
            yield base
        finally:
            process.terminate()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()


class Fixture:
    def __init__(self):
        self.requests = []
        self.jobs = {}
        self.previews = []
        self.preview_error = False
        self.played = []

    def reply(self, path, body):
        if path == "health":
            return {"status": "ok"}
        if path == "voices":
            return {"engines": {"piper": True}, "voices": [{"path": "/fixture/local.onnx", "name": "Local Voice", "engine": "piper", "language": "ru_RU"}], "translation_languages": {"ru": "Русский", "en": "Английский"}}
        if path == "models/plan":
            return {"tts": [], "research": [], "searches": [], "hardware": {"ram_gb": 16, "cpu_count": 4, "gpu": "CPU"}}
        if path == "games":
            return {"games": [{"name": "Signal", "path": GAME, "source": "Steam"}], "libraries": ["/fixture"], "folder_shortcuts": [{"name": "Steam Library", "path": "/fixture"}]}
        if path in ("extract", "prepare"):
            assert body["path"] == GAME
            return {"ready": True, "path": GAME, "engine": "renpy", "lines": LINES, "total": len(LINES),
                    "characters": [{"name": name, "count": 4} for name in ("mira", "lev")],
                    "suggested_out": OUTPUT, "language": "en", "install_supported": True}
        if path == "setup/plan":
            return {"supported": True, "ready": False, "note": "Fixture plan", "download_bytes": 1048576,
                    "components": [{"id": "voice", "name": "Fixture voice", "needed": True,
                                    "download_bytes": 1048576, "license": "Fixture license",
                                    "note": "Fixture note", "source": "https://huggingface.co/example/fixture"}]}
        if path == "project/voice-blend":
            return body
        if path in ("auto", "mod"):
            self.requests.append((path, body))
            job_id = len(self.requests)
            trial, text_only = body.get("trial", False), body.get("text_only", False)
            rows = [dict(line, id=f"item{i}", text=f"Сигнал {i}", status="translated" if text_only else "done",
                         metadata={"original_text": line["text"], "translated_to": "ru"}, filename=f"{i}.wav")
                    for i, line in enumerate(LINES[:3] if trial else LINES, 1)]
            result = dict(status="done", game_path=GAME, out=OUTPUT, lines=rows, trial=trial,
                          text_only=text_only, total=len(rows), succeeded=len(rows), cached=0, failed=0)
            self.jobs[job_id] = dict(result, id=job_id, result=result, stage="complete")
            return {"job_id": job_id, "settings": {"path": GAME, "out": OUTPUT, "engine": "piper",
                    "language": "ru", "voice": "", "emotion": "neutral", "workers": 1, "character_voices": {}}}
        if re.fullmatch(r"mod/\d+", path):
            return self.jobs[int(path.split("/")[1])]
        return None


def silence():
    buffer = BytesIO()
    with wave.open(buffer, "wb") as audio:
        audio.setparams((1, 2, 8000, 0, "NONE", "not compressed"))
        audio.writeframes(bytes(1600))
    return buffer.getvalue()


def component_screens(page, component):
    shots = {}
    page.evaluate("document.fonts.ready")
    for mode in ("light", "dark"):
        page.emulate_media(color_scheme=mode)
        for width in (320, 375, 390, 768, 1280, 1920):
            page.set_viewport_size({"width": width, "height": 900})
            page.mouse.move(0, 0)
            expect(page.locator("html")).to_have_attribute("data-mode", mode)
            png = page.locator(component).screenshot(animations="disabled")
            shots[width, mode] = png
    page.set_viewport_size({"width": 1280, "height": 900})
    return shots


def character_project(page, fixture):
    page.locator('[data-tab="voices"]').click()
    select = page.get_by_label("Голос: mira", exact=True)
    custom = page.get_by_label("Путь голоса: mira", exact=True)
    page.locator("#auto-mode").check()
    select.select_option("__custom")
    expect(page.locator("#auto-mode")).not_to_be_checked()
    custom.fill("/fixture/mira.onnx")
    custom.press("Tab")
    page.get_by_label("Голос: lev", exact=True).select_option("/fixture/local.onnx")
    with page.expect_response(lambda r: r.url.endswith("/api/studio/preview")):
        page.get_by_role("button", name="Прослушать голос: mira").click()
    preview = fixture.previews[-1]
    assert (preview["text"], preview["voice"]) == ("Signal 1", "/fixture/mira.onnx")
    with page.expect_download() as download:
        page.locator("#save-project").click()
    data = json.loads(download.value.path().read_bytes())
    assert data["character_voices"] == {"mira": "/fixture/mira.onnx", "lev": "/fixture/local.onnx"}
    page.locator("#new-project").click()
    expect(page.locator("#stat-lines")).to_have_text("—")
    page.locator("#project-file").set_input_files({
        "name": "fixture.json", "mimeType": "application/json", "buffer": json.dumps(data).encode(),
    })
    expect(page.locator("#stat-lines")).to_have_text("8")
    page.locator('[data-tab="voices"]').click()
    expect(custom).to_have_value("/fixture/mira.onnx")
    expect(select).to_have_value("__custom")
    expect(page.get_by_label("Голос: lev", exact=True)).to_have_value("/fixture/local.onnx")
    return data


def exercise(browser, base):
    fixture = Fixture()
    with browser.new_context(viewport={"width": 1280, "height": 900}, locale="ru-RU") as context:
        context.add_init_script("""localStorage.setItem('agv-welcome-seen-v3','1');
            window.revokedAudio = [];
            const revoke = URL.revokeObjectURL.bind(URL);
            URL.revokeObjectURL = url => { window.revokedAudio.push(url); revoke(url); };""")
        page = context.new_page()
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))

        def route_request(route):
            address = route.request.url
            if not address.startswith(base + "/"):
                route.abort()
            elif "/api/studio/" in address:
                path = urlsplit(address).path.removeprefix("/api/studio/")
                if path == "folders":
                    selected = parse_qs(urlsplit(address).query).get("path", ["/fixture"])[0]
                    route.fulfill(json={"path": selected, "parent": "/fixture" if selected != "/fixture" else None,
                                        "folders": [{"name": "Signal", "path": GAME}] if selected == "/fixture" else []})
                    return
                if path == "preview":
                    fixture.previews.append(route.request.post_data_json)
                    if fixture.preview_error:
                        route.fulfill(status=500, json={"detail": "Synthesis fixture failed"})
                        return
                    route.fulfill(body=silence(), content_type="audio/wav")
                    return
                if re.fullmatch(r"mod/\d+/audio/item\d+", path):
                    fixture.played.append(path)
                    route.fulfill(body=silence(), content_type="audio/wav")
                    return
                data = fixture.reply(path, route.request.post_data_json)
                route.fulfill(json=data if data is not None else {"detail": "offline fixture"},
                              status=200 if data is not None else 503)
            else:
                route.continue_()

        context.route("**/*", route_request)
        page.goto(base)
        expect(page.locator("#dub-direction option")).to_have_count(3)
        page.locator("#extract-button").click()
        expect(page.locator("#folder-path")).to_have_value("/fixture")
        folder_images = component_screens(page, "#folder-picker")
        page.locator("#folder-list").get_by_role("button", name="Signal").click()
        expect(page.locator("#folder-path")).to_have_value(GAME)
        page.locator("#folder-select").click()
        expect(page.locator("#stat-lines")).to_have_text("8")
        rows = page.locator("#dialogue-body tr")
        expect(rows).to_have_count(6)
        page.locator("#next-page").click()
        expect(rows).to_have_count(2)
        expect(rows.first.locator(".line-number")).to_have_text("07")
        page.locator("#speaker-filter").select_option("lev")
        expect(rows).to_have_count(4)
        page.locator("#line-search").fill("sIgNaL 8")
        expect(rows).to_have_count(1)
        expect(rows.first.locator("button")).to_have_attribute("aria-label", "Прослушать реплику 8")
        fixture.preview_error = True
        rows.first.get_by_role("button").click()
        expect(page.locator("#notice")).to_have_text("Synthesis fixture failed")
        expect(rows.first.get_by_role("button")).to_be_enabled()
        fixture.preview_error = False
        rows.first.get_by_role("button").click()
        expect(page.locator("#audio")).to_have_attribute("src", re.compile("^blob:"))
        preview_url = page.locator("#audio").get_attribute("src")
        assert [req["text"] for req in fixture.previews] == ["Signal 8", "Signal 8"]
        page.locator("#line-search").fill("absent")
        expect(page.locator("#no-matches")).to_be_visible()
        page.locator("#speaker-filter").select_option("")
        page.locator("#line-search").fill("")
        snapshots = [rows.all_text_contents()]
        images = {"table": component_screens(page, "#table-wrap"), "folder": folder_images}
        page.locator("#dub-model").fill("fixture-model")
        page.locator("#dub-trial").click()
        expect(page.locator("#jobs-panel audio")).to_have_count(3)
        images["trial"] = component_screens(page, "#jobs-panel")
        page.locator('[data-tab="dialogue"]').click()
        page.locator('[data-view="ready"]').click()
        expect(rows).to_have_count(3)
        snapshots.append(rows.all_text_contents())
        badge = rows.first.locator(".line-state.done")
        snapshots.append(badge.evaluate("""badge => [
            getComputedStyle(badge).color, getComputedStyle(badge.querySelector('i')).backgroundColor
        ]"""))
        rows.nth(1).get_by_role("button").click()
        expect(page.locator("#audio")).to_have_attribute("src", "/api/studio/mod/1/audio/item2")
        assert len(fixture.previews) == 2
        assert preview_url in page.evaluate("window.revokedAudio")
        page.locator("#auto-mode").uncheck()
        page.locator("#dub-text").click()
        expect(page.locator("#jobs-content")).to_contain_text("Перевод готов")
        page.reload()
        expect(page.locator("#jobs-content")).to_contain_text("Перевод готов")
        expect(page.locator("#dub-model")).to_have_value("fixture-model")
        images["translation"] = component_screens(page, "#jobs-panel")
        page.get_by_role("button", name="Посмотреть перевод").click()
        expect(rows.first.locator(".translated-line")).to_have_attribute("lang", "ru")
        expect(rows.first.locator("button")).to_have_count(0)
        snapshots.append(rows.all_text_contents())
        project = character_project(page, fixture)
        page.locator("#setup-button").click()
        expect(page.locator("#setup-dialog")).to_be_visible()
        images["setup"] = component_screens(page, "#setup-dialog")
        assert not errors, errors
        assert [path for path, _ in fixture.requests] == ["auto", "mod"]
        trial, translation = (body for _, body in fixture.requests)
        assert trial["trial"] and translation["text_only"]
        assert all(b["translate_to"] == "ru" and b["translation_model"] == "fixture-model" for b in (trial, translation))
        return (snapshots, project), fixture.requests, images


def main():
    commit = subprocess.check_output(["git", "rev-parse", TAG + "^{}"], cwd=ROOT, text=True).strip()
    assert commit == BASELINE, f"Unexpected rollback commit {commit}"
    with TemporaryDirectory(prefix="agv-parity-") as tmp, sync_playwright() as playwright:
        tmp = Path(tmp)
        stable = tmp / "stable"
        archive = subprocess.check_output(["git", "archive", "--format=zip", commit], cwd=ROOT)
        with ZipFile(BytesIO(archive)) as source:
            source.extractall(stable)
        browser = playwright.chromium.launch(executable_path=os.getenv("AGV_CHROMIUM_EXECUTABLE"))
        try:
            results = []
            for label, root in (("rollback", stable), ("current", ROOT)):
                scratch = tmp / label
                scratch.mkdir()
                with studio(root, scratch) as base:
                    results.append(exercise(browser, base))
                print(label, "startup, table, trial, translation and reload passed", flush=True)
            assert results[0][:2] == results[1][:2], "Rendered rows or requests differ from rollback"
            different = [(name, key) for name, shots in results[0][2].items()
                         for key, png in shots.items() if not equivalent(png, results[1][2][name][key])]
            if different:
                evidence = Path(os.getenv("AGV_PARITY_EVIDENCE", "/tmp/agv-parity-evidence"))
                evidence.mkdir(parents=True, exist_ok=True)
                for name, (width, mode) in different:
                    for index, label in enumerate(("rollback", "current")):
                        (evidence / f"{name}-{width}-{mode}-{label}.png").write_bytes(results[index][2][name][width, mode])
                print(f"Screenshot evidence: {evidence}", flush=True)
            assert not different, f"Table screenshots differ for {different}"
            print("Matching requests, rows and 60 studio screenshots", flush=True)
        finally:
            browser.close()


if __name__ == "__main__":
    main()
