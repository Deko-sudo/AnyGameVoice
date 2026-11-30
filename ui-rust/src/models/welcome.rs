use super::*;

fn retain(id: &str, value: &str) -> Result<(), JsValue> {
    let select = by_id(id)?.dyn_into::<HtmlSelectElement>()?;
    let mut available = false;
    for i in 0..select.options().length() {
        if let Some(o) = select.options().item(i) {
            if text(&o, "value") == value && !flag(&o, "disabled") {
                available = true;
                break;
            }
        }
    }
    sv(id, if available { value } else { "" })
}
pub(super) fn explain_research() -> Result<(), JsValue> {
    let d = draft();
    let model = v("welcome-research");
    if text(&d, "mode") == "cloud" {
        let id = text(&d, "cloudProvider");
        let r = providers::result(&id);
        hide("welcome-cloud-card", id != "openrouter" || model.is_empty())?;
        if id == "openrouter" && !model.is_empty() {
            by_id("welcome-cloud-card")?
                .set_attribute("href", &format!("https://openrouter.ai/{model}"))?;
        }
        let message = if !r.is_truthy() && (read(|s| s.provider_scan) || id.starts_with("oc:")) {
            "Получаем список моделей…"
        } else if text(&r, "catalog") == "default_only" {
            "Для этого аккаунта доступна настройка по умолчанию в Claude Code. Точный список смотрите через /model."
        } else if text(&r, "catalog") == "fallback" {
            "Каталог не ответил. Показаны варианты OpenRouter для справки."
        } else if rows(&r, "models").is_empty() && id != "custom" {
            "Модели не получены. Можно вернуться к выбору провайдера."
        } else if id == "custom" && text(&get(&d, "custom"), "apiFormat") != "openai_chat" {
            "Эта модель будет использоваться для перевода реплик."
        } else if ["openrouter", "custom"].contains(&id.as_str()) {
            "Эту модель можно использовать для перевода и исследования игры."
        } else if id.starts_with("oc:") {
            "Эта модель будет использоваться для перевода через OpenCode."
        } else {
            "Модель сохранится в настройках. Исследование через этот клиент ещё не подключено."
        };
        return txt("welcome-research-note", message);
    }
    hide("welcome-cloud-card", true)?;
    let item = find(&plan(), "research", &model);
    let suggested = providers::suggestion();
    let message = if item.is_truthy() {
        if flag(&item, "installed") {
            "Модель обнаружена в Ollama. Запуск ещё не проверен.".into()
        } else {
            format!(
                "Для запуска установите модель командой {}.",
                text(&item, "install_command")
            )
        }
    } else if read(|s| s.pending) {
        "Проверяем установленные модели…".into()
    } else if suggested.is_truthy() {
        format!(
            "Рекомендуем {}. Модель можно выбрать позже.",
            text(&suggested, "name")
        )
    } else {
        "Подходящая локальная LLM пока не найдена. Можно выбрать облако или продолжить без LLM."
            .into()
    };
    txt("welcome-research-note", &message)
}
fn explain_voice() -> Result<(), JsValue> {
    let voice = find(&plan(), "tts", &v("welcome-voice"));
    txt(
        "welcome-voice-note",
        if flag(&voice, "cloning") {
            if flag(&voice, "installed") {
                "После открытия игры назначьте образец голоса персонажу."
            } else {
                "Для клонирования установите XTTS и назначьте образец голоса персонажу."
            }
        } else if flag(&voice, "installed") {
            "Голос обнаружен на компьютере. Проверьте язык перед записью."
        } else {
            "Голос можно настроить после открытия игры."
        },
    )
}
pub(super) fn render() -> Result<(), JsValue> {
    let d = draft();
    let cloud = text(&d, "mode") == "cloud";
    let phase = step();
    for name in ["mode", "provider", "llm", "voice"] {
        hide(&format!("welcome-{name}-panel"), phase != name)?;
    }
    hide("welcome-later", phase != "mode")?;
    hide("welcome-back", phase == "mode")?;
    hide("welcome-continue", phase == "mode")?;
    disabled("welcome-continue", false)?;
    txt(
        "welcome-continue",
        if phase == "voice" {
            "Перейти в студию"
        } else {
            "Далее"
        },
    )?;
    let (title, description) = match phase.as_str() {
        "provider" => (
            "Выберите провайдера",
            "Используйте установленный клиент, бесплатные модели или свой API.".into(),
        ),
        "llm" => (
            "Выберите LLM",
            if cloud {
                format!("Провайдер: {}", providers::name(&text(&d, "cloudProvider")))
            } else {
                "Выберите локальную модель для работы с текстом и исследования игры.".into()
            },
        ),
        "voice" => (
            "Выберите модель озвучки",
            if cloud {
                "На этом шаге можно выбрать локальный голос. Облачная озвучка ещё не подключена."
                    .into()
            } else {
                "Выберите обычный голос Piper или клонирование по образцу с XTTS.".into()
            },
        ),
        _ => (
            "Добро пожаловать в AnyGameVoice",
            "Где будут работать ваши модели?".into(),
        ),
    };
    txt("welcome-title", title)?;
    txt("welcome-description", &description)?;
    providers::comparison()?;
    if phase == "provider" {
        providers::render()?;
    }
    if phase == "llm" {
        hide("welcome-model-search-field", !cloud)?;
        hide("welcome-local-models", cloud)?;
        hide("welcome-research", !cloud)?;
        hide("welcome-research-label", !cloud)?;
        txt(
            "welcome-research-label",
            if cloud {
                "Облачная LLM"
            } else {
                "Локальная LLM"
            },
        )?;
        let parent = clear("welcome-research")?;
        option(&parent, "Выбрать позже", "", false)?;
        if cloud {
            let query = v("welcome-model-search").trim().to_lowercase();
            for m in providers::ordered(rows(
                &providers::result(&text(&d, "cloudProvider")),
                "models",
            )) {
                if !format!("{} {}", text(&m, "name"), text(&m, "id"))
                    .to_lowercase()
                    .contains(&query)
                    && text(&m, "id") != text(&d, "cloudResearch")
                {
                    continue;
                }
                let rank = providers::model_score(&m);
                let mut label = vec![text(&m, "name")];
                if rank.is_truthy() {
                    label.push(format!("Arena №{}", number(&rank, "rank")));
                }
                if flag(&m, "free") {
                    label.push("бесплатно".into());
                }
                option(&parent, &label.join(" · "), &text(&m, "id"), false)?;
            }
        } else {
            for item in rows(&plan(), "research") {
                let status = if text(&item, "fit") != "recommended" {
                    fit(&item)
                } else if flag(&item, "installed") {
                    "установлена"
                } else {
                    "нужно установить"
                };
                option(
                    &parent,
                    &format!("{} · {status}", text(&item, "name")),
                    &text(&item, "id"),
                    !research_option(&item),
                )?;
            }
        }
        retain(
            "welcome-research",
            &text(&d, if cloud { "cloudResearch" } else { "research" }),
        )?;
        if !cloud {
            render_local()?;
        }
        let custom = cloud && text(&d, "cloudProvider") == "custom";
        hide("welcome-custom-model-field", !custom)?;
        sv(
            "welcome-custom-model",
            &if custom {
                text(&d, "cloudResearch")
            } else {
                String::new()
            },
        )?;
        hide(
            "welcome-refresh",
            cloud || plan().is_truthy() || read(|s| s.pending),
        )?;
        explain_research()?;
    }
    if phase == "voice" {
        let parent = clear("welcome-voice")?;
        option(&parent, "Настроить позже · автоподбор Piper", "", false)?;
        for item in rows(&plan(), "tts") {
            if text(&item, "engine") == "piper" && text(&item, "fit") == "unsupported" {
                continue;
            }
            let status = if text(&item, "fit") != "recommended" {
                fit(&item)
            } else if flag(&item, "installed") {
                "установлена"
            } else {
                "нужно установить"
            };
            option(
                &parent,
                &format!("{} · {status}", text(&item, "name")),
                &text(&item, "id"),
                !voice_option(&item),
            )?;
        }
        retain("welcome-voice", &text(&d, "voice"))?;
        hide(
            "welcome-install",
            !rows(&plan(), "tts").iter().any(|i| {
                text(i, "engine") == "piper"
                    && text(i, "fit") == "recommended"
                    && !flag(i, "installed")
            }),
        )?;
        explain_voice()?;
    }
    Ok(())
}
fn render_local() -> Result<(), JsValue> {
    let list = clear("welcome-local-list")?;
    let query = v("welcome-local-search").trim().to_lowercase();
    let mut items: Vec<_> = rows(&plan(), "research")
        .into_iter()
        .filter(|i| {
            format!("{} {}", text(i, "name"), text(i, "id"))
                .to_lowercase()
                .contains(&query)
        })
        .collect();
    let suggested = providers::suggestion();
    let rec = clear("welcome-local-recommendation")?;
    if suggested.is_truthy() {
        let measured = providers::local_score(&suggested);
        let count = rows(&plan(), "research")
            .iter()
            .filter(|i| research_option(i) && providers::local_score(i).is_truthy())
            .count();
        let basis = if flag(&suggested, "installed") {
            "Уже установлена и проходит оценку памяти."
        } else if measured.is_truthy() && count >= 2 {
            "Лучший результат IFBench среди подходящих моделей с оценками."
        } else {
            "Подходит по оценке свободной памяти. Выбрана наиболее новая доступная серия."
        };
        node(
            &rec,
            "strong",
            "",
            &format!("Рекомендуем {}", text(&suggested, "name")),
        )?;
        node(
            &rec,
            "small",
            "",
            &format!("{basis} {}", text(&suggested, "reason")),
        )?;
        node(
            &rec,
            "small",
            "",
            "Оценка приблизительная. Скорость и ускорение GPU нужно проверить запуском.",
        )?;
    } else if !read(|s| s.pending) && plan().is_truthy() {
        node(&rec, "strong", "", "Подходящая модель не найдена")?;
        node(
            &rec,
            "small",
            "",
            "Проверьте свободную память и место на диске или выберите облачный режим.",
        )?;
    }
    items.sort_by_key(|i| {
        (
            !flag(i, "installed"),
            text(i, "id") != text(&suggested, "id"),
        )
    });
    txt(
        "welcome-local-status",
        &if read(|s| s.pending) {
            "Проверяем Ollama и установленные модели…".into()
        } else if !flag(&get(&plan(), "ollama"), "available") {
            first(
                text(&get(&plan(), "ollama"), "reason"),
                "Проверка Ollama недоступна.",
            )
        } else {
            format!(
                "Найдено установленных моделей: {}.",
                rows(&plan(), "research")
                    .iter()
                    .filter(|i| flag(i, "installed"))
                    .count()
            )
        },
    )?;
    if items.is_empty() && !read(|s| s.pending) {
        node(&list, "p", "field-hint", "Модели не найдены.")?;
    }
    for i in items {
        let label = node(&list, "label", "local-model-card", "")?;
        let radio = node(&label, "input", "", "")?;
        radio.set_attribute("type", "radio")?;
        radio.set_attribute("name", "welcome-local-model")?;
        radio.set_attribute("value", &text(&i, "id"))?;
        set(
            &radio,
            "checked",
            text(&draft(), "research") == text(&i, "id"),
        )?;
        set(&radio, "disabled", !research_option(&i))?;
        let body = node(&label, "span", "", "")?;
        let status = if flag(&i, "installed") {
            "Установлена"
        } else {
            "Доступна для установки"
        };
        let memory = if get(&i, "memory_gb").is_null() || get(&i, "memory_gb").is_undefined() {
            String::new()
        } else {
            format!(" · ≈ {} ГБ RAM", number(&i, "memory_gb"))
        };
        node(&body, "strong", "", &text(&i, "name"))?;
        node(
            &body,
            "small",
            "",
            &format!("{status} · {}{memory}", fit(&i)),
        )?;
        let measured = providers::local_score(&i);
        if measured.is_truthy() {
            let verified = if flag(&measured, "verified") {
                "проверено"
            } else if flag(&measured, "self_reported") {
                "данные автора"
            } else {
                "источник не подтверждён"
            };
            node(
                &body,
                "small",
                "",
                &format!(
                    "IFBench · {}% · {} · {verified} · LLM Stats",
                    number(&measured, "score"),
                    text(&measured, "date")
                ),
            )?;
        } else {
            let arena = providers::model_score(&i);
            if arena.is_truthy() {
                node(
                    &body,
                    "small",
                    "",
                    &format!(
                        "Arena · русский текст №{} · {}",
                        number(&arena, "rank"),
                        text(&read(|s| s.rankings.clone()), "published")
                    ),
                )?;
            }
        }
        if flag(&i, "manual_only") || text(&i, "fit") != "recommended" {
            node(&body, "small", "", &text(&i, "reason"))?;
        }
    }
    Ok(())
}
pub(super) fn show_step(phase: &str) -> Result<(), JsValue> {
    write(|s| s.step = phase.into());
    render()?;
    focus("welcome-title")
}
pub(super) fn open_welcome() -> Result<(), JsValue> {
    if occupied() || doc().query_selector("dialog[open]")?.is_some() {
        return Ok(());
    }
    let small = web_sys::window()
        .unwrap()
        .match_media("(max-width: 440px), (max-height: 500px)")?
        .is_some_and(|m| m.matches());
    set(&by_id("welcome-comparison")?, "open", !small)?;
    let current = if !checked("auto-mode") {
        rows(&plan(), "tts")
            .into_iter()
            .find(|i| {
                text(i, "engine") == v("tts-engine")
                    && (flag(i, "cloning")
                        || text(i, "voice") == studio::selected_voice().unwrap_or_default())
            })
            .unwrap_or(JsValue::UNDEFINED)
    } else {
        JsValue::UNDEFINED
    };
    let p = preferences();
    let d = object(&[
        ("mode", "local".into()),
        ("research", "".into()),
        ("cloudResearch", "".into()),
        (
            "cloudProvider",
            if !text(&p, "cloudResearch").is_empty() {
                "openrouter"
            } else {
                ""
            }
            .into(),
        ),
    ])?;
    if p.is_object() {
        for k in Object::keys(&Object::from(p.clone())).iter() {
            set(
                &d,
                &k.as_string().unwrap_or_default(),
                get(&p, &k.as_string().unwrap_or_default()),
            )?;
        }
    }
    set(&d, "voice", first(text(&current, "id"), text(&p, "voice")))?;
    write(|s| {
        s.draft = d.clone();
        s.draft_revision += 1;
        s.step = "mode".into();
    });
    let custom = get(&d, "custom");
    sv("welcome-custom-name", &text(&custom, "name"))?;
    sv("welcome-custom-url", &text(&custom, "baseUrl"))?;
    sv(
        "welcome-custom-format",
        &first(text(&custom, "apiFormat"), "openai_chat"),
    )?;
    for id in [
        "welcome-custom-key",
        "welcome-openrouter-key",
        "welcome-provider-search",
    ] {
        sv(id, "")?;
    }
    for id in ["welcome-providers-connected", "welcome-providers-free"] {
        check(id, false)?;
    }
    by_id("welcome-provider-list")?.set_scroll_top(0);
    render()?;
    let dialog = dialog("welcome-dialog")?;
    dialog.set_return_value("");
    dialog.show_modal()
}
fn continue_step() -> Result<(), JsValue> {
    let phase = step();
    let d = draft();
    if phase == "provider" {
        sv("welcome-model-search", "")?;
        let id = text(&d, "cloudProvider");
        match id.as_str() {
            "custom" => spawn(providers::open_custom(false)),
            "openrouter" => spawn(providers::open_router()),
            "" => (),
            _ => {
                show_step("llm")?;
                if id.starts_with("oc:") {
                    spawn(providers::load_opencode(id));
                }
            }
        }
        return Ok(());
    }
    if phase == "llm" {
        let id = text(&d, "cloudProvider");
        let model = find(
            &providers::result(&id),
            "models",
            &text(&d, "cloudResearch"),
        );
        dv(
            "cloudModelName",
            first(text(&model, "name"), text(&d, "cloudResearch")),
        )?;
        return show_step("voice");
    }
    dv("voice", v("welcome-voice"))?;
    let p = preferences();
    if text(&p, "cloudProvider") != text(&d, "cloudProvider")
        || text(&get(&p, "custom"), "baseUrl") != text(&get(&d, "custom"), "baseUrl")
    {
        sv("research-key", "")?;
    }
    let saved = Object::assign(&Object::new(), d.unchecked_ref());
    write(|s| s.preferences = saved.into());
    let defaults = translation_defaults()?;
    set(&defaults, "translate_to", v("dub-direction"))?;
    dubbing::set_dubbing(defaults)?;
    if let Some(storage) = web_sys::window().unwrap().local_storage().ok().flatten() {
        if let Ok(json) = js_sys::JSON::stringify(&preferences()) {
            let _ = storage.set_item("agv-start-models-v1", &String::from(json));
        }
    }
    choose_voice(&text(&preferences(), "voice"))?;
    render_research_options(true)?;
    research_description()?;
    dialog("welcome-dialog")?.close();
    Ok(())
}
pub(super) fn listeners() -> Result<Vec<Listener>, JsValue> {
    let mut list = vec![
        Listener::new(by_id("welcome-open")?, "click", |_| open_welcome())?,
        Listener::new(by_id("welcome-back")?, "click", |_| {
            let p = if step() == "voice" {
                "llm"
            } else if step() == "llm" && text(&draft(), "mode") == "cloud" {
                "provider"
            } else {
                "mode"
            };
            show_step(p)
        })?,
        Listener::new(by_id("welcome-continue")?, "click", |_| continue_step())?,
    ];
    list.push(Listener::new(by_id("welcome-dialog")?, "click", |e| {
        let Some(target) = e.target().and_then(|e| e.dyn_into::<Element>().ok()) else {
            return Ok(());
        };
        if let Some(card) = target.closest("[data-welcome-mode]")? {
            let mode = card.get_attribute("data-welcome-mode").unwrap_or_default();
            dv("mode", mode.clone())?;
            if mode == "cloud" {
                show_step("provider")?;
                spawn(providers::scan());
                spawn(providers::load_comparison());
            } else {
                if text(&draft(), "research").is_empty()
                    && !text(&plan(), "selected_research").is_empty()
                {
                    dv("research", text(&plan(), "selected_research"))?;
                }
                show_step("llm")?;
                if !read(|s| s.local_scores.is_truthy()) {
                    spawn(providers::load_local_scores(String::new()));
                }
                if !read(|s| s.rankings.is_truthy()) {
                    spawn(providers::load_comparison());
                }
            }
        } else if let Some(b) = target.closest("[data-ranking-model]")? {
            dv(
                "cloudResearch",
                b.get_attribute("data-ranking-model").unwrap_or_default(),
            )?;
            sv("welcome-model-search", "")?;
            render()?;
            focus("welcome-research")?;
        }
        Ok(())
    })?);
    list.push(Listener::new(
        by_id("welcome-provider-panel")?,
        "change",
        |e| {
            let Some(input) = e
                .target()
                .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
            else {
                return Ok(());
            };
            if input.name() != "welcome-provider" {
                return Ok(());
            }
            if input.value() != text(&draft(), "cloudProvider") {
                dv("cloudResearch", "")?;
            }
            dv("cloudProvider", input.value())?;
            txt("welcome-provider-status", "")?;
            providers::render()
        },
    )?);
    list.push(Listener::new(
        by_id("welcome-provider-refresh")?,
        "click",
        |_| {
            spawn(providers::scan());
            Ok(())
        },
    )?);
    list.push(Listener::new(
        by_id("welcome-provider-login")?,
        "click",
        |_| {
            spawn(providers::login());
            Ok(())
        },
    )?);
    for id in [
        "welcome-provider-search",
        "welcome-providers-connected",
        "welcome-providers-free",
    ] {
        list.push(Listener::new(by_id(id)?, "input", |_| {
            by_id("welcome-provider-list")?.set_scroll_top(0);
            providers::render()
        })?);
    }
    for id in ["welcome-model-search", "welcome-local-search"] {
        list.push(Listener::new(by_id(id)?, "input", |_| render())?);
    }
    list.push(Listener::new(
        by_id("local-ratings-connect")?,
        "click",
        |_| {
            spawn(providers::load_local_scores(
                v("local-ratings-key").trim().into(),
            ));
            Ok(())
        },
    )?);
    list.push(Listener::new(
        by_id("welcome-local-list")?,
        "change",
        |e| {
            let Some(i) = e
                .target()
                .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
            else {
                return Ok(());
            };
            if i.name() == "welcome-local-model" {
                dv("research", i.value())?;
                sv("welcome-research", &i.value())?;
                explain_research()?;
            }
            Ok(())
        },
    )?);
    list.push(Listener::new(
        by_id("welcome-custom-manual")?,
        "click",
        |_| {
            spawn(providers::open_custom(true));
            Ok(())
        },
    )?);
    list.push(Listener::new(by_id("welcome-research")?, "change", |_| {
        let key = if text(&draft(), "mode") == "cloud" {
            "cloudResearch"
        } else {
            "research"
        };
        dv(key, v("welcome-research"))?;
        if !flag(&by_id("welcome-custom-model-field")?, "hidden") {
            sv("welcome-custom-model", &text(&draft(), key))?;
        }
        explain_research()
    })?);
    list.push(Listener::new(
        by_id("welcome-custom-model")?,
        "input",
        |_| dv("cloudResearch", v("welcome-custom-model").trim()),
    )?);
    list.push(Listener::new(by_id("welcome-voice")?, "change", |_| {
        dv("voice", v("welcome-voice"))?;
        explain_voice()
    })?);
    list.push(Listener::new(by_id("welcome-catalog")?, "click", |_| {
        write(|s| s.catalog_from_welcome = true);
        dialog("welcome-dialog")?.close_with_return_value("detour");
        by_id("choose-models")?.dyn_into::<HtmlElement>()?.click();
        Ok(())
    })?);
    list.push(Listener::new(by_id("welcome-install")?, "click", |_| {
        dialog("welcome-dialog")?.close_with_return_value("detour");
        spawn(async {
            crate::setup::setup_offer(JsValue::NULL, true)
                .await
                .map(|_| ())
        });
        Ok(())
    })?);
    list.push(Listener::new(by_id("welcome-dialog")?, "close", |_| {
        for id in ["welcome-custom-key", "welcome-openrouter-key"] {
            sv(id, "")?;
        }
        if dialog("welcome-dialog")?.return_value() == "detour" {
            return Ok(());
        }
        write(|s| s.seen = true);
        if let Some(storage) = web_sys::window().unwrap().local_storage().ok().flatten() {
            let _ = storage.set_item("agv-welcome-seen-v3", "1");
        }
        Ok(())
    })?);
    Ok(list)
}
