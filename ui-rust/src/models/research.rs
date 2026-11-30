use super::*;

pub(super) fn render_report() -> Result<(), JsValue> {
    let report = read(|s| s.report.clone());
    let parent = clear("research-results")?;
    hide("research-results", !report.is_truthy())?;
    if !report.is_truthy() {
        return Ok(());
    }
    node(&parent, "h3", "", "Предварительный отчёт")?;
    node(&parent, "p", "research-summary", &text(&report, "summary"))?;
    node(&parent, "p", "field-hint", &text(&report, "note"))?;
    let cast = rows(&report, "cast");
    let sources = rows(&report, "sources");
    if cast.is_empty() {
        node(
            &parent,
            "p",
            "",
            "Подтверждённые выдержкой соответствия актёров не найдены. Добавьте другой источник.",
        )?;
    }
    for (index, finding) in cast.iter().enumerate() {
        let row = node(&parent, "article", "cast-finding", "")?;
        node(
            &row,
            "strong",
            "",
            &format!(
                "{} → {}",
                text(finding, "character"),
                text(finding, "actor")
            ),
        )?;
        node(
            &row,
            "span",
            "model-fit-label",
            "Кандидат · проверьте роль и издание",
        )?;
        node(&row, "blockquote", "", &text(finding, "evidence"))?;
        for id in rows(finding, "source_ids") {
            if let Some(source) = sources.iter().find(|s| get(s, "id") == id) {
                link(
                    &row,
                    "research-source-link",
                    &text(source, "title"),
                    &text(source, "url"),
                )?;
            }
        }
        let b = node(&row, "button", "text-link", "Добавить образец этого актёра")?;
        b.set_attribute("data-finding", &index.to_string())?;
    }
    let samples = rows(&report, "samples");
    if !samples.is_empty() {
        node(&parent, "h3", "", "Реплики для сравнения")?;
        for (index, sample) in samples.iter().enumerate() {
            let b = node(&parent, "button", "research-sample", "")?;
            b.set_attribute("data-sample", &index.to_string())?;
            node(
                &b,
                "strong",
                "",
                &cast::speaker_name(&text(sample, "speaker")),
            )?;
            node(&b, "span", "", &text(sample, "text"))?;
        }
    }
    let details = node(&parent, "details", "research-all-sources", "")?;
    node(
        &details,
        "summary",
        "",
        &format!("Источники · {}", sources.len()),
    )?;
    for source in sources {
        link(
            &details,
            "research-source-link",
            &text(&source, "title"),
            &text(&source, "url"),
        )?;
    }
    Ok(())
}
async fn run_research() -> Result<(), JsValue> {
    let sources = Array::new();
    let url = v("research-source-url").trim().to_string();
    let snippet = v("research-source-text").trim().to_string();
    if !url.is_empty() || !snippet.is_empty() {
        if url.is_empty() || snippet.is_empty() {
            return txt(
                "research-state",
                "Для своего источника нужны и ссылка, и выдержка.",
            );
        }
        sources.push(&object(&[
            ("title", "Источник пользователя".into()),
            ("url", url.into()),
            ("snippet", snippet.into()),
        ])?);
    }
    if v("research-search") == "none" && sources.length() == 0 {
        return txt(
            "research-state",
            "Добавьте ссылку и выдержку или выберите настроенный интернет-поиск.",
        );
    }
    let cloud = active_cloud();
    let request = object(&[
        ("path", project::game_path().into()),
        ("title", v("research-title-input").trim().into()),
        ("model", v("research-model").into()),
        ("search", v("research-search").into()),
        ("sources", sources.into()),
    ])?;
    if cloud.is_truthy() {
        let provider = text(&cloud, "cloudProvider");
        let url = if provider == "custom" {
            text(&get(&cloud, "custom"), "baseUrl")
        } else {
            String::new()
        };
        set(&request, "model", text(&cloud, "cloudResearch"))?;
        set(&request, "provider", provider.clone())?;
        set(&request, "base_url", url.clone())?;
        set(
            &request,
            "api_key",
            first(
                v("research-key").trim().into(),
                translation_token(&provider, &url),
            ),
        )?;
    }
    player::set_busy(true);
    studio::update_controls()?;
    txt(
        "research-state",
        "Исследуем источники. Это может занять несколько минут…",
    )?;
    let outcome = async {
        let report = api("/api/studio/research", request).await?;
        write(|s| s.report = report.clone());
        render_report()?;
        txt(
            "research-state",
            &format!(
                "Отчёт готов. Кандидатов: {}. Реплик для сравнения: {}.",
                rows(&report, "cast").len(),
                rows(&report, "samples").len()
            ),
        )
    }
    .await;
    player::set_busy(false);
    studio::update_controls()?;
    if let Err(e) = outcome {
        txt("research-state", &studio::friendly_error(e))?;
    }
    Ok(())
}
async fn apply_reference() -> Result<(), JsValue> {
    let character = v("reference-character");
    if !cast::roster().iter().any(|c| text(&c, "name") == character) {
        return Ok(());
    }
    let path = v("reference-path").trim().to_string();
    let protected = checked("reference-protected");
    player::set_busy(true);
    studio::update_controls()?;
    let outcome = async {
        let data = api(
            "/api/studio/reference/validate",
            object(&[("path", path.into())])?,
        )
        .await?;
        if v("tts-engine") != "xtts" {
            cast::replace_assignments(None);
        }
        sv("tts-engine", "xtts")?;
        sv("voice-select", "")?;
        sv("voice-path", "")?;
        let path = text(&data, "path");
        cast::assign_voice(character.clone(), path.clone());
        let blend = project::voice_blend();
        if protected {
            let list = Array::from(&get(&blend, "protected_voices"));
            if !list.iter().any(|i| i.as_string().as_deref() == Some(&path)) {
                list.push(&path.clone().into());
                set(&blend, "protected_voices", list)?;
            }
        }
        studio::preserve_manual_choice()?;
        let reference = object(&[
            ("actor", v("reference-actor").trim().into()),
            ("path", path.into()),
            ("duration", get(&data, "duration")),
        ])?;
        write(|s| s.references.insert(character.clone(), reference));
        studio::render_voice_options()?;
        let mut message = format!(
            "{}: образец {} с назначен. {}",
            cast::speaker_name(&character),
            number(&data, "duration"),
            if flag(&project::engines(), "xtts") {
                "Сравните пробную запись с оригиналом."
            } else {
                "Для синтеза ещё нужен установленный XTTS; готовность не подтверждена."
            }
        );
        if protected
            && get(&blend, "strength").as_f64().unwrap_or(1.0) < 1.0
            && !flag(&blend, "base_voice")
        {
            message.push_str(" Укажите WAV с другим голосом в «Настройки JSON» (base_voice).");
        }
        txt("reference-state", &message)?;
        txt("recommended-voice", "XTTS v2 · образцы актёров")?;
        txt(
            "recommended-voice-note",
            "Назначен образец персонажу; остальные голоса задаются отдельно",
        )
    }
    .await;
    player::set_busy(false);
    studio::update_controls()?;
    if let Err(e) = outcome {
        txt("reference-state", &studio::friendly_error(e))?;
    }
    Ok(())
}
pub(super) fn listeners() -> Result<Vec<Listener>, JsValue> {
    Ok(vec![
        Listener::new(by_id("research-form")?, "submit", |e| {
            e.prevent_default();
            if !flag(&by_id("run-research")?, "disabled") {
                spawn(run_research());
            }
            Ok(())
        })?,
        Listener::new(by_id("reference-form")?, "submit", |e| {
            e.prevent_default();
            if !flag(&by_id("apply-reference")?, "disabled") {
                spawn(apply_reference());
            }
            Ok(())
        })?,
        Listener::new(by_id("research-results")?, "click", |e| {
            let Some(target) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
                return Ok(());
            };
            if let Some(button) = target.closest("[data-finding]")? {
                if let Some(finding) = button
                    .get_attribute("data-finding")
                    .and_then(|s| s.parse::<usize>().ok())
                    .and_then(|n| rows(&read(|s| s.report.clone()), "cast").get(n).cloned())
                {
                    sv("reference-actor", &text(&finding, "actor"))?;
                    let name = text(&finding, "character").to_lowercase();
                    if let Some(character) = cast::roster().iter().find(|c| {
                        text(c, "name").to_lowercase() == name
                            || cast::speaker_name(&text(c, "name")).to_lowercase() == name
                    }) {
                        sv("reference-character", &text(&character, "name"))?;
                    }
                    focus("reference-path")?;
                }
            } else if let Some(button) = target.closest("[data-sample]")? {
                if let Some(sample) = button
                    .get_attribute("data-sample")
                    .and_then(|s| s.parse::<usize>().ok())
                    .and_then(|n| rows(&read(|s| s.report.clone()), "samples").get(n).cloned())
                {
                    crate::player::launch_preview(sample, true);
                }
            }
            Ok(())
        })?,
    ])
}
