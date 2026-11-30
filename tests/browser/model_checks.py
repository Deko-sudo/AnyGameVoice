"""Model wizard, providers, research and voice references, without external calls.

Run the identical flow against the rollback tag and the Rust application.
"""
from io import BytesIO
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import urlsplit
from zipfile import ZipFile
import json
import os
import subprocess

from playwright.sync_api import expect, sync_playwright
from png_compare import equivalent
from project_parity import BASELINE, Fixture, GAME, ROOT, studio


def model(id, name, **extra):
    return dict(id=id, name=name, fit="recommended", installed=True, manual_only=False,
                reason="Fixture recommendation", memory_gb=4, license="Apache-2.0",
                install_command="ollama pull fixture", **extra)


class Models(Fixture):
    def __init__(self):
        super().__init__()
        self.calls = []

    def reply(self, path, body):
        self.calls.append((path, body))
        voice = model("piper-local", "Piper Fixture", engine="piper", voice="/fixture/local.onnx",
                      cloning=False, **{"class": "voice"})
        local = model("fixture:4b", "Fixture 4B", **{"class": "4B"})
        if path == "models/plan":
            return dict(tts=[voice, dict(voice, id="xtts", name="XTTS v2", installed=False,
                                        engine="xtts", voice="", cloning=True)],
                        research=[local, dict(local, id="fixture:8b", name="Fixture 8B", installed=False)],
                        selected_tts=voice, selected_research=local["id"], suggested_research="fixture:8b",
                        hardware=dict(ram_gb=32, available_ram_gb=20, cpu_count=8, gpu="CPU"),
                        research_class="8B", upper_class="14B", note="Fixture estimate",
                        searches=[], ollama=dict(available=True))
        if path == "models/local-ranking":
            return dict(state="online", models=[dict(name="Fixture 4B", score=51, date="2026-11-01", verified=True),
                                               dict(name="Fixture 8B", score=67, date="2026-11-01", self_reported=True)])
        if path == "cloud/providers":
            return [dict(id="openrouter", name="OpenRouter", free_options=True, url="https://openrouter.ai"),
                    dict(id="opencode", name="OpenCode", installed=True, can_select=False, account_probe=True),
                    dict(id="codex", name="Codex", installed=True),
                    dict(id="claude", name="Claude Code", installed=False)]
        if path == "cloud/opencode/catalog":
            return [dict(id="oc:openai", name="OpenAI", source="opencode", methods=["oauth"], status="connected"),
                    dict(id="oc:github-copilot", name="GitHub Copilot", source="opencode", methods=["oauth"], status="not_signed_in"),
                    dict(id="oc:opencode", name="OpenCode Zen", source="opencode", methods=["key"], status="not_signed_in", free_options=True)]
        if path == "cloud/rankings/russian":
            return dict(state="online", published="2026-11-01", models=[dict(name="Fixture Cloud", rank=1, score=1420)])
        cloud = dict(id="fixture/cloud", name="Fixture Cloud", free=True)
        if path.startswith("cloud/providers/"):
            provider = path.split("/")[2]
            models = [dict(cloud, free=False, input_price_usd=.123456, output_price_usd=.5)] if provider == "opencode" else [cloud]
            return dict(status="key_required" if provider == "openrouter" else "connected", subscription="active",
                        plan="plus", limits=dict(windows=[dict(minutes=300, used_percent=25, resets_at=1796000000)], remaining_budget_usd=3.5), models=models)
        if path == "cloud/openrouter/connect":
            return dict(status="api_key" if body["api_key"] == "test-router" else "auth_failed", models=[cloud])
        if path.startswith("cloud/opencode/") and path.endswith("/models"):
            return dict(status="connected", models=[cloud])
        if path.startswith("cloud/opencode/") and path.endswith("/login"):
            return dict(started=True)
        if path == "cloud/custom/models":
            return dict(status="api_key", models=[cloud])
        if path == "research":
            return dict(summary="Fixture report", note="Fixture evidence", cast=[dict(character="mira", actor="Fixture Actor",
                        evidence="Fixture quote", source_ids=["one"])], sources=[dict(id="one", title="Fixture source", url="https://example.invalid/cast")],
                        samples=[dict(speaker="mira", text="Signal 1", source_file="script.rpy", line_no=1)])
        if path == "reference/validate":
            return dict(path=body["path"], duration=6.5)
        return super().reply(path, body)


def exercise(browser, base, label="current"):
    def shots(name, selector):
        images = {}
        page.evaluate("document.fonts.ready")
        for mode in ("light", "dark"):
            page.emulate_media(color_scheme=mode)
            for width in (320, 375, 390, 768, 1280, 1920):
                page.set_viewport_size(dict(width=width, height=900))
                page.mouse.move(0, 0)
                expect(page.locator("html")).to_have_attribute("data-mode", mode)
                images[width, mode] = page.locator(selector).screenshot(animations="disabled")
                evidence = os.getenv("AGV_PARITY_EVIDENCE")
                if evidence:
                    folder = Path(evidence) / label
                    folder.mkdir(parents=True, exist_ok=True)
                    (folder / f"{name}-{width}-{mode}.png").write_bytes(images[width, mode])
        page.set_viewport_size(dict(width=1280, height=900))
        return images
    fixture = Models()
    with browser.new_context(viewport=dict(width=1280, height=900), locale="ru-RU") as context:
        page = context.new_page()
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))

        def intercept(route):
            path = urlsplit(route.request.url).path.removeprefix("/api/studio/")
            result = fixture.reply(path, route.request.post_data_json)
            route.fulfill(json=result if result is not None else dict(detail="Fixture unavailable"),
                          status=200 if result is not None else 503)

        context.route("**/api/studio/**", intercept)
        context.route("https://**/*", lambda r: r.abort())
        page.goto(base)
        expect(page.locator("#welcome-dialog")).to_be_visible()
        expect(page.locator("#welcome-catalog")).to_be_enabled()
        images = {"mode": shots("mode", "#welcome-dialog")}
        page.locator('[data-welcome-mode="cloud"]').click()
        expect(page.locator('#welcome-provider-list input[value="oc:openai"]')).to_be_visible()
        expect(page.locator("#welcome-provider-refresh")).to_be_enabled()
        expect(page.locator("#welcome-ranking-status")).to_contain_text("Fixture Cloud")
        expect(page.locator("#welcome-ranking-models")).to_contain_text("$0,1235 / $0,5")
        page.locator('#welcome-provider-list input[value="oc:opencode"]').check()
        expect(page.locator("#welcome-provider-detail")).to_contain_text("осталось 75%")
        expect(page.locator("#welcome-provider-detail")).to_contain_text("$3.50")
        page.locator('#welcome-provider-list input[value="oc:github-copilot"]').check()
        expect(page.locator("#welcome-continue")).to_be_disabled()
        page.locator("#welcome-provider-login").click()
        expect(page.locator("#welcome-provider-status")).to_contain_text("Завершите вход")
        page.locator('#welcome-provider-list input[value="openrouter"]').check()
        page.locator("#welcome-openrouter-key").fill("wrong-test-key")
        page.locator("#welcome-continue").click()
        expect(page.locator("#welcome-provider-status")).to_contain_text("отклонил ключ")
        expect(page.locator("#welcome-openrouter-key")).to_have_value("")
        images["provider"] = shots("provider", "#welcome-dialog")
        page.locator("#welcome-openrouter-key").fill("test-router")
        page.locator("#welcome-continue").click()
        expect(page.locator("#welcome-title")).to_have_text("Выберите LLM")
        page.locator("#welcome-research").select_option("fixture/cloud")
        images["llm"] = shots("llm", "#welcome-dialog")
        page.locator("#welcome-continue").click()
        page.locator("#welcome-voice").select_option("piper-local")
        images["voice"] = shots("voice", "#welcome-dialog")
        page.locator("#welcome-continue").click()
        expect(page.locator("#welcome-dialog")).not_to_be_visible()
        expect(page.locator("#dub-provider")).to_have_value("openrouter")
        expect(page.locator("#dub-model")).to_have_value("fixture/cloud")
        stored = page.evaluate("JSON.parse(localStorage.getItem('agv-start-models-v1'))")
        assert "test-router" not in json.dumps(stored)
        assert page.evaluate("agvModels.translationToken('openrouter', '')") == "test-router"

        project = dict(schema="anygamevoice-project", version=1, path=GAME, engine="piper", voice="/fixture/local.onnx",
                       out="/fixture/result", language="ru", emotion="neutral", workers=1, character_voices={})
        page.locator("#project-file").set_input_files(dict(name="fixture.json", mimeType="application/json", buffer=json.dumps(project).encode()))
        expect(page.locator("#stat-lines")).to_have_text("8")
        page.locator('[data-tab="research"]').click()
        page.locator("#research-model").select_option("agv:cloud")
        page.locator("#research-source-url").fill("https://example.invalid/cast")
        page.locator("#research-source-text").fill("Fixture quote")
        page.locator("#run-research").click()
        expect(page.locator("#research-state")).to_contain_text("Отчёт готов")
        images["report"] = shots("report", "#research-results")
        page.locator(".cast-finding button").click()
        expect(page.locator("#reference-actor")).to_have_value("Fixture Actor")
        page.locator("#reference-path").fill("/fixture/actor.wav")
        page.locator("#reference-protected").check()
        page.locator("#apply-reference").click()
        expect(page.locator("#reference-state")).to_contain_text("6.5 с назначен")
        with page.expect_download() as download:
            page.locator("#save-project").click()
        saved = json.loads(download.value.path().read_bytes())
        assert saved["voice_blend"]["protected_voices"] == ["/fixture/actor.wav"]
        assert saved["studio_context"]["references"]["mira"]["actor"] == "Fixture Actor"
        assert saved["character_voices"]["mira"] == "/fixture/actor.wav"

        page.locator("#welcome-open").click()
        page.locator('[data-welcome-mode="local"]').click()
        expect(page.locator("#local-ratings-status")).to_contain_text("загружены")
        images["local"] = shots("local", "#welcome-dialog")
        page.locator('#welcome-local-list input[value="fixture:4b"]').check()
        page.locator("#welcome-catalog").click()
        expect(page.locator("#model-picker")).to_be_visible()
        images["catalog"] = shots("catalog", "#model-picker")
        page.locator('#model-picker input[value="fixture:8b"]').check()
        page.locator("#model-picker").get_by_role("button", name="Готово", exact=True).click()
        expect(page.locator('#welcome-local-list input[value="fixture:8b"]')).to_be_checked()
        page.locator("#welcome-continue").click()
        page.locator("#welcome-continue").click()

        for api_format in ("openai_chat", "openai_responses", "anthropic", "gemini", "ollama"):
            page.locator("#welcome-open").click()
            page.locator('[data-welcome-mode="cloud"]').click()
            page.locator('#welcome-custom-provider input').check()
            page.locator("#welcome-custom-name").fill("Fixture Custom")
            page.locator("#welcome-custom-url").fill("https://api.example.invalid/v1")
            page.locator("#welcome-custom-format").select_option(api_format)
            page.locator("#welcome-custom-key").fill("test-custom")
            page.locator("#welcome-continue").click()
            expect(page.locator("#welcome-title")).to_have_text("Выберите LLM")
            expect(page.locator("#welcome-custom-key")).to_have_value("")
            page.locator("#welcome-custom-model").fill("fixture-manual")
            page.locator("#welcome-continue").click()
            page.locator("#welcome-continue").click()
            expect(page.locator("#dub-format")).to_have_value(api_format)
            expect(page.locator("#dub-model")).to_have_value("fixture-manual")
            assert page.evaluate("agvModels.translationToken('custom', 'https://api.example.invalid/v1')") == "test-custom"
            assert "test-custom" not in page.evaluate("localStorage.getItem('agv-start-models-v1')")
        assert not errors, errors
        meaningful = [(path, body) for path, body in fixture.calls if path in ("research", "reference/validate", "cloud/custom/models")]
        return images, meaningful, saved


def main():
    with TemporaryDirectory(prefix="agv-model-parity-") as tmp, sync_playwright() as playwright:
        tmp = Path(tmp)
        stable = tmp / "stable"
        with ZipFile(BytesIO(subprocess.check_output(["git", "archive", "--format=zip", BASELINE], cwd=ROOT))) as archive:
            archive.extractall(stable)
        browser = playwright.chromium.launch(executable_path=os.getenv("AGV_CHROMIUM_EXECUTABLE"))
        try:
            results = []
            for label, root in (("rollback", stable), ("rust", ROOT)):
                scratch = tmp / label
                scratch.mkdir()
                with studio(root, scratch) as base:
                    results.append(exercise(browser, base, label))
                print(label, "model wizard, research, references and five API formats passed", flush=True)
            assert results[0][1:] == results[1][1:], "Model requests or project references differ"
            different = [(name, key) for name, shots in results[0][0].items() for key, png in shots.items()
                         if not equivalent(png, results[1][0][name][key])]
            if different:
                from png_compare import pixels
                for name, key in different:
                    a_png, b_png = results[0][0][name][key], results[1][0][name][key]
                    Path(f"/tmp/agv-{name}-{key[0]}-{key[1]}-before.png").write_bytes(a_png)
                    Path(f"/tmp/agv-{name}-{key[0]}-{key[1]}-after.png").write_bytes(b_png)
                    shape, a = pixels(a_png)
                    other, b = pixels(b_png)
                    changed = {i // shape[2] for i, (x, y) in enumerate(zip(a, b)) if x != y}
                    print(name, key, shape, other, len(changed), max(abs(x-y) for x,y in zip(a,b)), flush=True)
            assert not different, f"Model screenshots differ: {different}"
            print("Matching model requests and 84 model wizard/research screenshots", flush=True)
        finally:
            browser.close()


if __name__ == "__main__":
    main()
