use super::*;
use wasm_bindgen_futures::{future_to_promise, JsFuture};

pub(super) const CLOUD_MODELS: [(&str, &str); 4] = [
    ("openrouter/free", "Бесплатный · Free Models Router"),
    ("deepseek/deepseek-v3.2", "Экономичный · DeepSeek V3.2"),
    (
        "google/gemini-3-flash-preview",
        "Средний · Gemini 3 Flash Preview",
    ),
    ("anthropic/claude-sonnet-4", "Дорогой · Claude Sonnet 4"),
];
pub(super) fn result(id: &str) -> JsValue {
    read(|s| s.results.get(id).cloned().unwrap_or(JsValue::UNDEFINED))
}
fn put(id: &str, value: JsValue) {
    write(|s| {
        if !s.results.contains_key(id) {
            s.result_order.push(id.into());
        }
        s.results.insert(id.into(), value);
    });
}
fn status(id: &str) -> &'static str {
    match id {
        "connected" => "Подключение найдено",
        "subscription" => "Вход через аккаунт подтверждён",
        "api_key" => "API-ключ принят",
        "key_required" => "Нужен API-ключ",
        "auth_failed" => "API-ключ отклонён",
        "not_signed_in" => "Вход не найден",
        "not_installed" => "Клиент не установлен",
        _ => "Статус входа неизвестен",
    }
}
pub(super) fn name(id: &str) -> String {
    if id == "custom" {
        first(text(&get(&draft(), "custom"), "name"), "Свой провайдер")
    } else {
        read(|s| {
            s.providers
                .iter()
                .find(|p| text(p, "id") == id)
                .map(|p| text(p, "name"))
                .unwrap_or_else(|| id.into())
        })
    }
}
fn needs_login(p: &JsValue) -> bool {
    text(p, "source") == "opencode" && text(p, "status") != "connected"
}
fn subscription(r: &JsValue, id: &str) -> String {
    match text(r, "subscription").as_str() {
        "active" => {
            let p = text(r, "plan");
            let label = p
                .chars()
                .next()
                .map(|c| c.to_uppercase().to_string() + &p[c.len_utf8()..])
                .unwrap_or_else(|| "активна".into());
            format!("Подписка {label}")
        }
        "none" if id == "opencode" => "Без подписки Go".into(),
        "none" => "Бесплатный тариф".into(),
        _ => String::new(),
    }
}
fn limits(r: &JsValue) -> Result<String, JsValue> {
    if let Some(n) = get(r, "remaining_usd").as_f64().filter(|n| n.is_finite()) {
        return Ok(format!("Остаток по лимиту ключа: ${n:.2}"));
    }
    let mut list = vec![];
    for w in rows(r, "windows") {
        let minutes = get(&w, "minutes").as_f64().unwrap_or(0.0);
        let prefix = if text(&w, "window") == "monthly" {
            "Месяц · ".into()
        } else if minutes == 10080.0 {
            "Неделя · ".into()
        } else if minutes == 300.0 {
            "5 часов · ".into()
        } else if minutes != 0.0 {
            format!("{} мин · ", number(&w, "minutes"))
        } else {
            String::new()
        };
        let reset = if let Some(n) = get(&w, "resets_at").as_f64().filter(|n| *n != 0.0) {
            let date = js_sys::Date::new(&(n * 1000.0).into());
            let options = object(&[("dateStyle", "short".into()), ("timeStyle", "short".into())])?;
            format!(", сброс {}", date.to_locale_string("ru-RU", &options))
        } else {
            String::new()
        };
        list.push(format!(
            "{prefix}осталось {}%{reset}",
            (100.0 - get(&w, "used_percent").as_f64().unwrap_or(f64::NAN)).round()
        ));
    }
    if let Some(n) = get(r, "remaining_budget_usd")
        .as_f64()
        .filter(|n| n.is_finite())
    {
        list.push(format!("Остаток бюджета OpenCode: ${n:.2}"));
    }
    Ok(list.join(" / "))
}
fn score_key(name: &str) -> String {
    name.to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}
pub(super) fn local_score(item: &JsValue) -> JsValue {
    rows(&read(|s| s.local_scores.clone()), "models")
        .into_iter()
        .find(|m| {
            score_key(&text(m, "name")) == score_key(&text(item, "name"))
                || score_key(&text(m, "name")) == score_key(&text(item, "id"))
        })
        .unwrap_or(JsValue::UNDEFINED)
}
pub(super) fn suggestion() -> JsValue {
    let p = plan();
    let installed = find(&p, "research", &text(&p, "selected_research"));
    if installed.is_truthy() {
        return installed;
    }
    let mut ranked: Vec<_> = rows(&p, "research")
        .into_iter()
        .filter(|i| research_option(i) && local_score(i).is_truthy())
        .collect();
    if ranked.len() >= 2 {
        ranked.sort_by(|a, b| {
            get(&local_score(b), "score")
                .as_f64()
                .unwrap_or(0.0)
                .total_cmp(&get(&local_score(a), "score").as_f64().unwrap_or(0.0))
        });
        ranked.remove(0)
    } else {
        find(&p, "research", &text(&p, "suggested_research"))
    }
}
pub(super) fn model_score(model: &JsValue) -> JsValue {
    let name = text(model, "name");
    let name = name
        .split_once(": ")
        .map(|(_, n)| n.trim_start())
        .unwrap_or(&name);
    let name = if name.to_ascii_lowercase().ends_with(" (free)") {
        &name[..name.len() - 7]
    } else {
        name
    };
    let id = text(model, "id");
    let id = id
        .rsplit('/')
        .next()
        .unwrap_or("")
        .trim_end_matches(":free");
    let ranking = read(|s| s.rankings.clone());
    let rows = rows(&ranking, "models");
    rows.iter()
        .find(|m| score_key(&text(m, "name")) == score_key(name))
        .or_else(|| {
            rows.iter()
                .find(|m| score_key(&text(m, "name")) == score_key(id))
        })
        .cloned()
        .unwrap_or(JsValue::UNDEFINED)
}
fn rank(model: &JsValue) -> f64 {
    get(&model_score(model), "rank")
        .as_f64()
        .unwrap_or(f64::INFINITY)
}
pub(super) fn ordered(mut models: Vec<JsValue>) -> Vec<JsValue> {
    models.sort_by(|a, b| rank(a).total_cmp(&rank(b)));
    models
}
fn price(n: f64) -> Result<String, JsValue> {
    let options = object(&[("maximumFractionDigits", 4.into())])?;
    let locales = Array::of1(&"ru-RU".into());
    let formatter = js_sys::Intl::NumberFormat::new(&locales, options.unchecked_ref());
    Ok(formatter
        .format()
        .call1(&JsValue::UNDEFINED, &n.into())?
        .as_string()
        .unwrap_or_default())
}
fn access(id: &str, r: &JsValue, m: &JsValue) -> Result<String, JsValue> {
    let applies = ["codex", "claude"].contains(&id) || text(m, "id").starts_with("opencode-go/");
    let access = if id == "openrouter" {
        status(&text(r, "status")).into()
    } else if applies {
        first(subscription(r, id), status(&text(r, "status")))
    } else if text(m, "id").starts_with("opencode/") && !flag(m, "free") {
        "Оплата по использованию".into()
    } else if text(r, "status") == "connected" {
        "Найдена в подключённом клиенте".into()
    } else {
        String::new()
    };
    let p = if flag(m, "free") {
        "Бесплатная модель".into()
    } else if let (Some(i), Some(o)) = (
        get(m, "input_price_usd").as_f64(),
        get(m, "output_price_usd").as_f64(),
    ) {
        if i.is_finite() && o.is_finite() {
            format!("${} / ${}", price(i)?, price(o)?)
        } else {
            String::new()
        }
    } else {
        String::new()
    };
    Ok([access, p]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · "))
}
pub(super) fn comparison() -> Result<(), JsValue> {
    let visible =
        text(&draft(), "mode") == "cloud" && ["provider", "llm"].contains(&step().as_str());
    hide("welcome-comparison", !visible)?;
    if !visible {
        return Ok(());
    }
    let list = clear("welcome-ranking-models")?;
    let rankings = read(|s| s.rankings.clone());
    let ranking_models = rows(&rankings, "models");
    if ranking_models.is_empty() {
        return txt(
            "welcome-ranking-status",
            if read(|s| s.ranking_pending) {
                "Загружаем рейтинг русского текста…"
            } else {
                "Рейтинг сейчас недоступен. Выбор модели работает по каталогу провайдера."
            },
        );
    }
    let id = text(&draft(), "cloudProvider");
    let phase = step();
    let mut items = vec![];
    for provider in read(|s| s.result_order.clone()) {
        if phase == "llm" && provider != id || provider == "custom" && id != "custom" {
            continue;
        }
        let r = result(&provider);
        for m in rows(&r, "models") {
            let score = model_score(&m);
            if score.is_truthy() {
                items.push((provider.clone(), r.clone(), m, score));
            }
        }
    }
    items.sort_by(|a, b| {
        get(&a.3, "rank")
            .as_f64()
            .unwrap_or(f64::INFINITY)
            .total_cmp(&get(&b.3, "rank").as_f64().unwrap_or(f64::INFINITY))
    });
    let best = items.first();
    let connected = items.iter().find(|i| {
        ["connected", "subscription", "api_key"].contains(&text(&i.1, "status").as_str())
    });
    let free = items.iter().find(|i| flag(&i.2, "free"));
    type RankedModel = (String, JsValue, JsValue, JsValue);
    let mut shortlist: Vec<(&RankedModel, Vec<&str>)> = vec![];
    for (item, label) in [
        (best, "По рейтингу"),
        (connected, "В подключённых каталогах"),
        (free, "Из бесплатных"),
    ] {
        if let Some(item) = item {
            if let Some((_, labels)) = shortlist
                .iter_mut()
                .find(|(other, _)| other.0 == item.0 && text(&other.2, "id") == text(&item.2, "id"))
            {
                labels.push(label);
            } else {
                shortlist.push((item, vec![label]));
            }
        }
    }
    let date = text(&rankings, "published")
        .split('-')
        .rev()
        .collect::<Vec<_>>()
        .join(".");
    let source = if text(&rankings, "state") == "offline" {
        "Последний сохранённый рейтинг"
    } else {
        "Рейтинг Arena"
    };
    let suffix = if read(|s| s.provider_scan) {
        " Сверяем модели провайдеров…"
    } else if best.is_none() {
        " Совпадений с каталогом пока нет."
    } else if phase == "provider" && connected.is_none() {
        " Среди подключённых моделей совпадений пока нет."
    } else {
        ""
    };
    txt(
        "welcome-ranking-status",
        &format!(
            "{source} от {date}. Лидер — {}.{suffix}",
            text(&ranking_models[0], "name")
        ),
    )?;
    for (item, labels) in shortlist {
        let row = node(&list, "li", "", "")?;
        let body = node(&row, "span", "", "")?;
        node(&body, "strong", "", &text(&item.2, "name"))?;
        let mut labels: Vec<String> = labels.into_iter().map(Into::into).collect();
        labels.push(name(&item.0));
        labels.push(access(&item.0, &item.1, &item.2)?);
        node(
            &body,
            "small",
            "",
            &labels
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · "),
        )?;
        let rank = node(&row, "span", "", "")?;
        node(
            &rank,
            "small",
            "",
            &format!(
                "№{} · {}",
                number(&item.3, "rank"),
                number(&item.3, "score")
            ),
        )?;
        if phase == "llm" {
            let b = node(&rank, "button", "text-link", "Выбрать")?;
            b.set_attribute("type", "button")?;
            b.set_attribute("aria-label", &format!("Выбрать {}", text(&item.2, "name")))?;
            b.set_attribute("data-ranking-model", &text(&item.2, "id"))?;
        }
    }
    Ok(())
}
pub(super) async fn load_comparison() -> Result<(), JsValue> {
    if read(|s| s.ranking_pending) {
        return Ok(());
    }
    write(|s| s.ranking_pending = true);
    comparison()?;
    match api("/api/studio/cloud/rankings/russian", JsValue::UNDEFINED).await {
        Ok(r) => write(|s| s.rankings = r),
        Err(_) => {
            if !read(|s| s.rankings.is_truthy()) {
                write(|s| s.rankings = Object::new().into());
            }
        }
    }
    write(|s| s.ranking_pending = false);
    if open() {
        welcome::render()?;
    }
    Ok(())
}
fn card(provider: &JsValue) -> Result<Element, JsValue> {
    let id = text(provider, "id");
    let r = result(&id);
    let label = new("label", "welcome-provider", "")?;
    let radio = node(&label, "input", "", "")?;
    radio.set_attribute("type", "radio")?;
    radio.set_attribute("name", "welcome-provider")?;
    radio.set_attribute("value", &id)?;
    set(
        &radio,
        "disabled",
        get(provider, "installed").as_bool() == Some(false),
    )?;
    set(&radio, "checked", text(&draft(), "cloudProvider") == id)?;
    let body = node(&label, "span", "", "")?;
    node(&body, "strong", "", &text(provider, "name"))?;
    let mut hints = vec![];
    if id == "custom" {
        hints.push("Свой API · адрес, формат и модель".into());
    }
    if text(provider, "source") == "opencode" {
        let methods = rows(provider, "methods");
        hints.push(
            if text(provider, "status") == "connected" {
                "Подключён в OpenCode"
            } else if methods
                .iter()
                .any(|v| v.as_string().as_deref() == Some("oauth"))
            {
                "Вход через аккаунт в OpenCode"
            } else if methods
                .iter()
                .any(|v| v.as_string().as_deref() == Some("key"))
            {
                "API-ключ в OpenCode"
            } else {
                "Настройка через OpenCode"
            }
            .into(),
        );
    }
    if flag(provider, "free_options") && get(provider, "installed").as_bool() != Some(false) {
        hints.push("Есть бесплатные модели".into());
    }
    if get(provider, "installed").as_bool() == Some(false) {
        hints.push("Клиент не установлен".into());
    } else if !text(&r, "status").is_empty() && !flag(provider, "source") {
        hints.push(status(&text(&r, "status")).into());
    } else if read(|s| s.provider_scan) && !flag(provider, "source") && id != "custom" {
        hints.push("Проверяем доступ…".into());
    } else if flag(provider, "installed") {
        hints.push("Клиент найден".into());
    }
    let sub = subscription(&r, &id);
    if !sub.is_empty() {
        hints.push(sub);
    } else if !text(&r, "plan").is_empty() {
        hints.push(format!("Тариф {}", text(&r, "plan").to_uppercase()));
    }
    node(&body, "small", "", &hints.join(" · "))?;
    Ok(label)
}
pub(super) fn render() -> Result<(), JsValue> {
    let box_ = by_id("welcome-provider-list")?;
    let scroll = box_.scroll_top();
    let active = doc().active_element();
    let focus = active
        .filter(|e| text(e, "name") == "welcome-provider")
        .map(|e| text(&e, "value"));
    let providers = read(|s| s.providers.clone());
    let clients: Vec<_> = providers
        .iter()
        .filter(|p| {
            get(p, "installed").as_bool().is_some() && get(p, "can_select").as_bool() != Some(false)
        })
        .collect();
    let detected: Vec<_> = providers
        .iter()
        .filter(|p| get(p, "can_select").as_bool() == Some(false) && flag(p, "installed"))
        .collect();
    let query = v("welcome-provider-search").trim().to_lowercase();
    let connected = checked("welcome-providers-connected");
    let free = checked("welcome-providers-free");
    let matching: Vec<_> = providers
        .iter()
        .filter(|p| get(p, "installed").as_bool().is_none())
        .filter(|p| {
            let id = text(p, "id");
            let status = first(text(p, "status"), text(&result(&id), "status"));
            format!("{} {id}", text(p, "name"))
                .to_lowercase()
                .contains(&query)
                && (!connected
                    || ["connected", "subscription", "api_key"].contains(&status.as_str()))
                && (!free || flag(p, "free_options"))
        })
        .collect();
    let parent = clear("welcome-client-list")?;
    for p in clients {
        parent.append_child(&card(p)?.into())?;
    }
    hide("welcome-detected", detected.is_empty())?;
    let parent = clear("welcome-detected-list")?;
    for p in detected {
        let status_ = text(&result(&text(p, "id")), "status");
        node(
            &parent,
            "li",
            "",
            &if !status_.is_empty() && status_ != "unknown" {
                format!("{} · {}", text(p, "name"), status(&status_))
            } else {
                text(p, "name")
            },
        )?;
    }
    clear("welcome-custom-provider")?.append_child(
        &card(&object(&[
            ("id", "custom".into()),
            ("name", "Свой провайдер".into()),
        ])?)?
        .into(),
    )?;
    box_.set_text_content(None);
    for p in &matching {
        box_.append_child(&card(p)?.into())?;
    }
    txt(
        "welcome-provider-count",
        &if matching.is_empty() {
            String::new()
        } else {
            matching.len().to_string()
        },
    )?;
    if matching.is_empty() {
        node(
            &box_,
            "p",
            "field-hint",
            if read(|s| s.provider_scan) {
                "Загружаем провайдеров…"
            } else {
                "По этим фильтрам ничего не найдено."
            },
        )?;
    }
    box_.set_scroll_top(scroll);
    let choices =
        by_id("welcome-provider-panel")?.query_selector_all("input[name=welcome-provider]")?;
    let mut chosen = String::new();
    for n in 0..choices.length() {
        if let Some(e) = choices.item(n) {
            if focus.as_ref().is_some_and(|v| *v == text(&e, "value")) {
                let options = web_sys::FocusOptions::new();
                options.set_prevent_scroll(true);
                e.unchecked_ref::<HtmlElement>()
                    .focus_with_options(&options)?;
            }
            if flag(&e, "checked") && !flag(&e, "disabled") {
                chosen = text(&e, "value");
            }
        }
    }
    hide("welcome-custom-fields", chosen != "custom")?;
    hide("welcome-openrouter-fields", chosen != "openrouter")?;
    let selected = providers
        .iter()
        .find(|p| text(p, "id") == chosen)
        .cloned()
        .unwrap_or(JsValue::UNDEFINED);
    hide("welcome-provider-site", text(&selected, "url").is_empty())?;
    if !text(&selected, "url").is_empty() {
        by_id("welcome-provider-site")?.set_attribute("href", &text(&selected, "url"))?;
    }
    hide(
        "welcome-provider-login",
        chosen.is_empty() || text(&selected, "source") != "opencode",
    )?;
    disabled("welcome-provider-login", read(|s| s.opencode_login))?;
    txt(
        "welcome-provider-login",
        if needs_login(&selected) {
            "Подключить через OpenCode"
        } else {
            "Сменить вход в OpenCode"
        },
    )?;
    let r = result(&text(&selected, "id"));
    let r = if !r.is_truthy()
        && ["oc:opencode", "oc:opencode-go"].contains(&text(&selected, "id").as_str())
    {
        result("opencode")
    } else {
        r
    };
    hide(
        "welcome-provider-detail",
        chosen.is_empty() || chosen == "custom",
    )?;
    if !chosen.is_empty() && chosen != "custom" {
        let subscription = subscription(
            &r,
            if chosen.starts_with("oc:opencode") {
                "opencode"
            } else {
                &chosen
            },
        );
        let hint = if chosen == "openrouter" {
            "Подключение по ключу API"
        } else {
            "Подписка пока не подтверждена"
        };
        txt(
            "welcome-provider-detail",
            &[first(subscription, hint), limits(&get(&r, "limits"))?]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · "),
        )?;
    }
    disabled(
        "welcome-continue",
        read(|s| s.custom_probe || s.opencode_login || s.router_connection)
            || chosen.is_empty()
            || (needs_login(&selected) && !flag(&selected, "free_options")),
    )
}
pub(super) async fn scan() -> Result<(), JsValue> {
    if read(|s| s.provider_scan) {
        return Ok(());
    }
    txt(
        "welcome-provider-status",
        "Ищем установленные клиенты и проверяем доступ…",
    )?;
    disabled("welcome-provider-refresh", true)?;
    write(|s| s.provider_scan = true);
    let outcome=async {let response=api("/api/studio/cloud/providers",JsValue::UNDEFINED).await?;let installed:Vec<_>=Array::from(&response).iter().collect();let has_opencode=installed.iter().any(|p|text(p,"id")=="opencode"&&flag(p,"installed"));let extra=read(|s|s.providers.iter().filter(|p|has_opencode&&text(p,"source")=="opencode").cloned().collect::<Vec<_>>());write(|s|s.providers=installed.iter().cloned().chain(extra).collect());
        let tasks=Array::new();let originals=installed.clone();tasks.push(&future_to_promise(async move {if !has_opencode{return Ok(false.into());}let outcome=async {let catalog=api("/api/studio/cloud/opencode/catalog",JsValue::UNDEFINED).await?;let catalog=Array::from(&catalog);if catalog.length()==0{return Ok(false);}let top=["oc:opencode","oc:openai","oc:anthropic","oc:google","oc:github-copilot","oc:openrouter","oc:opencode-go"];let tagged:Vec<_>=catalog.iter().collect();for p in &tagged{if text(p,"id")=="oc:openrouter"{set(p,"name","OpenRouter · OpenCode")?;}}let mut all=originals;for id in top {if let Some(p)=tagged.iter().find(|p|text(p,"id")==id){all.push(p.clone());}}all.extend(tagged.into_iter().filter(|p|!top.contains(&text(p,"id").as_str())));write(|s|s.providers=all);if open()&&step()=="provider"{render()?;}Ok::<_,JsValue>(true)}.await;Ok(outcome.unwrap_or(false).into())}));
        if step()=="provider"{render()?;}
        for p in installed.into_iter().filter(|p|get(p,"installed").as_bool()!=Some(false)&&(get(p,"can_select").as_bool()!=Some(false)||flag(p,"account_probe"))){tasks.push(&future_to_promise(async move{let id=text(&p,"id");let key=read(|s|s.router_key.clone());let result=if id=="openrouter"&&!key.is_empty(){api("/api/studio/cloud/openrouter/connect",object(&[("api_key",key.into())])?).await}else{api(&format!("/api/studio/cloud/providers/{id}/inspect"),Object::new().into()).await};put(&id,result.unwrap_or(object(&[("status","unknown".into()),("models",Array::new().into())])?));if open()&&["provider","llm"].contains(&step().as_str()){welcome::render()?;}Ok(JsValue::UNDEFINED)}));}
        let values=JsFuture::from(js_sys::Promise::all(&tasks)).await?;let catalog=Array::from(&values).get(0).is_truthy();txt("welcome-provider-status",if !has_opencode{"Для каталога интеграций установите OpenCode. OpenRouter и свой API доступны здесь."}else if !catalog{"OpenCode не отдал каталог интеграций. Можно обновить список или подключить свой API."}else{""})
    }.await;
    if outcome.is_err() {
        txt(
            "welcome-provider-status",
            "Проверка провайдеров недоступна. Повторите её или укажите свой API.",
        )?;
    }
    write(|s| s.provider_scan = false);
    disabled("welcome-provider-refresh", false)?;
    if open() && ["provider", "llm"].contains(&step().as_str()) {
        welcome::render()?;
    }
    Ok(())
}
pub(super) async fn login() -> Result<(), JsValue> {
    let id = text(&draft(), "cloudProvider");
    if !id.starts_with("oc:") || read(|s| s.opencode_login) {
        return Ok(());
    }
    write(|s| s.opencode_login = true);
    render()?;
    let result = api(
        &format!(
            "/api/studio/cloud/opencode/{}/login",
            js_sys::encode_uri_component(&id[3..])
        ),
        Object::new().into(),
    )
    .await;
    txt(
        "welcome-provider-status",
        &match result {
            Ok(_) => "Завершите вход в окне OpenCode, затем нажмите «Обновить статусы».".into(),
            Err(e) => studio::friendly_error(e),
        },
    )?;
    write(|s| s.opencode_login = false);
    if open() && step() == "provider" {
        render()?;
    }
    Ok(())
}
pub(super) async fn load_opencode(id: String) -> Result<(), JsValue> {
    write(|s| {
        s.results.remove(&id);
        s.result_order.retain(|i| i != &id);
    });
    let result = api(
        &format!(
            "/api/studio/cloud/opencode/{}/models",
            js_sys::encode_uri_component(&id[3..])
        ),
        JsValue::UNDEFINED,
    )
    .await
    .unwrap_or(object(&[
        ("models", Array::new().into()),
        ("status", "unknown".into()),
    ])?);
    put(&id, result);
    if open() && step() == "llm" && text(&draft(), "cloudProvider") == id {
        welcome::render()?;
    }
    Ok(())
}
fn still_current(revision: u64, id: &str) -> bool {
    read(|s| s.draft_revision == revision)
        && open()
        && step() == "provider"
        && text(&draft(), "cloudProvider") == id
}
pub(super) async fn open_router() -> Result<(), JsValue> {
    let key = v("welcome-openrouter-key").trim().to_string();
    if key.is_empty() {
        return welcome::show_step("llm");
    }
    let revision = read(|s| s.draft_revision);
    write(|s| s.router_connection = true);
    txt("welcome-provider-status", "Проверяем ключ OpenRouter…")?;
    render()?;
    let outcome=async{let r=api("/api/studio/cloud/openrouter/connect",object(&[("api_key",key.clone().into())])?).await?;if !still_current(revision,"openrouter"){return Ok(());}put("openrouter",r.clone());if text(&r,"status")!="api_key"{return txt("welcome-provider-status",if text(&r,"status")=="auth_failed"{"OpenRouter отклонил ключ. Проверьте его или откройте каталог без ключа."}else{"Не удалось проверить ключ. Можно повторить попытку или открыть каталог без ключа."});}write(|s|s.router_key=key);txt("welcome-provider-status","")?;welcome::show_step("llm")}.await;
    if read(|s| s.draft_revision) == revision {
        sv("welcome-openrouter-key", "")?;
        if let Err(e) = outcome {
            txt("welcome-provider-status", &studio::friendly_error(e))?;
        }
    }
    write(|s| s.router_connection = false);
    if open() && step() == "provider" {
        render()?;
    }
    Ok(())
}
fn custom_url(value: &str) -> Result<String, JsValue> {
    let url = web_sys::Url::new(value)
        .map_err(|_| js_sys::Error::new("Укажите корректный базовый URL."))?;
    let local = ["localhost", "127.0.0.1", "[::1]"].contains(&url.hostname().as_str());
    if (url.protocol() != "https:" && !(url.protocol() == "http:" && local))
        || !url.username().is_empty()
        || !url.password().is_empty()
        || !url.search().is_empty()
        || !url.hash().is_empty()
    {
        return Err(js_sys::Error::new(
            "Нужен HTTPS или HTTP на localhost. Укажите URL без пароля и параметров.",
        )
        .into());
    }
    Ok(url.href().trim_end_matches('/').into())
}
pub(super) async fn open_custom(manual: bool) -> Result<(), JsValue> {
    if read(|s| s.custom_probe) {
        return Ok(());
    }
    let revision = read(|s| s.draft_revision);
    let key = v("welcome-custom-key").trim().to_string();
    txt("welcome-provider-status", "")?;
    let outcome = async {
        let url = custom_url(v("welcome-custom-url").trim())?;
        let name = first(v("welcome-custom-name").trim().into(), "Свой провайдер");
        let format = v("welcome-custom-format");
        write(|s| s.custom_probe = true);
        disabled("welcome-continue", true)?;
        disabled("welcome-custom-manual", true)?;
        if !manual && format == "openai_chat" {
            txt("welcome-provider-status", "Проверяем каталог моделей…")?;
        }
        let r = if manual || format != "openai_chat" {
            object(&[
                ("status", "unknown".into()),
                ("models", Array::new().into()),
                ("catalog", "manual".into()),
            ])?
        } else {
            api(
                "/api/studio/cloud/custom/models",
                object(&[
                    ("base_url", url.clone().into()),
                    ("api_key", key.clone().into()),
                ])?,
            )
            .await?
        };
        if !still_current(revision, "custom") {
            return Ok(());
        }
        let old = get(&draft(), "custom");
        if text(&old, "baseUrl") != url || first(text(&old, "apiFormat"), "openai_chat") != format {
            dv("cloudResearch", "")?;
        }
        dv(
            "custom",
            object(&[
                ("name", name.into()),
                ("baseUrl", url.clone().into()),
                ("apiFormat", format.into()),
            ])?,
        )?;
        write(|s| {
            if !key.is_empty() || s.custom_key.as_ref().is_none_or(|(u, _)| u != &url) {
                s.custom_key = Some((url, key));
            }
        });
        put("custom", r);
        txt("welcome-provider-status", "")?;
        welcome::show_step("llm")
    }
    .await;
    if read(|s| s.draft_revision) == revision {
        sv("welcome-custom-key", "")?;
        if let Err(e) = outcome {
            txt("welcome-provider-status", &studio::friendly_error(e))?;
        }
    }
    write(|s| s.custom_probe = false);
    disabled("welcome-custom-manual", false)?;
    if open() && step() == "provider" {
        render()?;
    }
    Ok(())
}
pub(super) async fn load_local_scores(key: String) -> Result<(), JsValue> {
    if read(|s| s.local_pending) {
        return Ok(());
    }
    write(|s| s.local_pending = true);
    disabled("local-ratings-connect", true)?;
    txt("local-ratings-status", "Загружаем оценки LLM Stats…")?;
    let outcome = api(
        "/api/studio/models/local-ranking",
        object(&[("api_key", key.into())])?,
    )
    .await;
    let message = match outcome {
        Ok(r) => {
            let state = text(&r, "state");
            write(|s| s.local_scores = r);
            match state.as_str() {
                "key_required" => "Для онлайн-оценок нужен бесплатный ключ LLM Stats.",
                "auth_failed" => "Ключ не принят. Проверьте его и попробуйте снова.",
                "empty" => "Оценки IFBench пока не найдены.",
                "online" => "Оценки IFBench загружены. Data by LLM Stats.",
                _ => "Не удалось получить оценки. Попробуйте позже.",
            }
        }
        Err(_) => "Не удалось получить оценки. Попробуйте позже.",
    };
    txt("local-ratings-status", message)?;
    sv("local-ratings-key", "")?;
    disabled("local-ratings-connect", false)?;
    write(|s| s.local_pending = false);
    if open() && step() == "llm" && text(&draft(), "mode") == "local" {
        welcome::render()?;
    }
    Ok(())
}
