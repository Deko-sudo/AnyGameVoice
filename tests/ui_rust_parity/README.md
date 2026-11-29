# Rust UI parity: три меню дубляжа

Ветка `opencode/rust-ui-parity`, база `6a0030f2ba7dc84ec6eaf3f718449967df5d299d`.
Тест сравнивает Rust/WASM, прежний `material-select.js` и fallback при прерванной загрузке WASM в одном браузере и одном коммите. Продуктовые файлы не меняются.

## Запуск

Из корня своего checkout:

```sh
ROOT=$PWD
STATIC=${TMPDIR:-/tmp}/agv-ui-static-$$
mkdir -p "$STATIC"
ln -sfn "$ROOT/ui" "$STATIC/assets"
ln -sfn "$ROOT/ui/index.html" "$STATIC/index.html"
python3 -m http.server 8139 --bind 127.0.0.1 --directory "$STATIC"
```

В другом терминале:

```sh
cd tests/ui_rust_parity
npm ci
npx playwright install chromium   # только если браузер ещё не установлен
AGV_UI_URL=http://127.0.0.1:8139/ npm test
```

Быстрый проверочный прогон: `AGV_UI_URL=... npm run test:quick` (только Rust, 1280×900, тёмная тема).
`AGV_CHROMIUM_EXECUTABLE` позволяет указать уже установленный Chromium без фиксации пути в коде. Порт 8000 и пользовательский сервер не используются. Все запросы `/api/studio/*` подменяются локальными фикстурами; внешний адрес из тестового JSON не запрашивается.

Версии последнего прогона: Node `v26.13.1`, Playwright `1.64.0`, Chromium `155.0.8059.12`. Тест печатает их при каждом запуске.

## Покрытие

| Проверка | Статус |
| --- | --- |
| Режимы Rust / legacy / fallback: создание меню, 21 язык, нужная реализация | прошло |
| Выбор мышью: нативный `select`, видимое значение, `voice-language`, `dub-summary`, ровно одно `input`/`change` после повторного открытия | прошло |
| Arrow/Home/End/Enter/Escape, закрытие и возврат фокуса кнопке | прошло |
| `dub-provider=custom`, появление и выбор `dub-format` | прошло |
| Импорт подготовленного JSON и `setDubbing()` — синхронизация нативных и видимых значений | прошло |
| Disabled-состояние (`state.busy` + `updateControls()`) и работа после `reload()` | прошло |
| 320/390/1280/1920 px: нет горизонтальной прокрутки, меню в viewport, прокрутка 21 пункта, открытие внизу экрана, выравнивание с кнопкой | прошло |
| Тёмная и светлая темы: скриншоты открытого меню Rust и legacy побайтово совпали | прошло |
| Нет непредвиденных JS- и HTTP-ошибок; ожидаемый лог ошибки WASM в fallback отделён | прошло |

Итог последнего полного прогона: **88 passed, 0 failed, 0 warnings**.

Артефакты: `/tmp/agv-rust-parity-F2t8ta/report.json`, `dark-rust.png`, `dark-legacy.png`, `light-rust.png`, `light-legacy.png` в той же директории. Путь печатается в конце каждого прогона; при необходимости его можно задать через `TMPDIR`.

## Ограничения

- Fallback: ожидаются сообщения `Rust UI unavailable...` и `Failed to load resource: net::ERR_FAILED`, вызванные намеренным прерыванием WASM;любые другие console/page errors проваливают тест.
- Disabled проверяется через состояние `state.busy` и `updateControls()`, а не через реальную генерацию.
- Импорт JSON использует пустой `path`, чтобы не вызывать чтение игры; реальные игры, голоса и облачные провайдеры не задействованы.
- Сравнение скриншотов побайтовое в одной среде; отдельного анализа пикселей нет. DOM Rust отличается атрибутом `data-index` у пунктов меню — это реализационное различие, а не найденный дефект.
- Дефектов продуктового кода при проверке не обнаружено.
