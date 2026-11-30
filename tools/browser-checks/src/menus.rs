use crate::driver::{compare, fixture, Browser, Result};
use serde_json::{json, Value};

fn languages() -> Value {
    json!({"en":"Английский","fr":"Французский","de":"Немецкий","es":"Испанский","it":"Итальянский",
        "pt":"Португальский","nl":"Нидерландский","pl":"Польский","tr":"Турецкий","ar":"Арабский",
        "zh":"Китайский","ja":"Японский","ko":"Корейский","hi":"Хинди","vi":"Вьетнамский",
        "th":"Тайский","id":"Индонезийский","cs":"Чешский","sv":"Шведский","fi":"Финский"})
}

fn ready(browser: &mut Browser, legacy: bool) -> Result<()> {
    browser.wait("() => document.querySelectorAll('#dub-direction option').length === 21")?;
    browser.wait(&format!("() => {{const item=document.querySelector('#dub-direction-menu [role=option]');return !!item && item.hasAttribute('data-index') === {};}}",!legacy))?;
    browser.eval("document.fonts.ready")?;
    Ok(())
}

fn open(browser: &mut Browser, legacy: bool, width: u32, height: u32, theme: &str) -> Result<()> {
    browser.open(
        fixture(languages()),
        width,
        height,
        Some(theme),
        legacy.then_some("material-select-baseline.js"),
        false,
    )?;
    ready(browser, legacy)
}

fn visible(browser: &mut Browser, id: &str) -> Result<Value> {
    browser.value("text", &format!("#{id} + button .material-select-value"))
}

pub fn lifecycle(browser: &mut Browser) -> Result<()> {
    let mut lifecycle_languages = languages();
    lifecycle_languages.as_object_mut().unwrap().remove("fi");
    lifecycle_languages["ru"] = json!("Русский");
    browser.open(fixture(lifecycle_languages), 1280, 900, None, None, false)?;
    browser.wait("() => document.querySelectorAll('#dub-direction option').length === 21 && document.querySelectorAll('.material-select-trigger').length === 3")?;
    browser.eval("async () => {window.rustModule=await import('/assets/rust-ui/anygamevoice_ui.js');window.inputCount=0;document.getElementById('dub-direction').addEventListener('input',()=>window.inputCount++);}")?;
    for cycle in 0..4 {
        browser.eval(
            "() => {rustModule.mount_material_selects();rustModule.mount_material_selects();}",
        )?;
        assert_eq!(browser.value("count", ".material-select-trigger")?, 3);
        assert_eq!(browser.value("count", ".material-select-menu")?, 3);
        browser.menu("dub-direction")?;
        let name = if cycle % 2 == 0 {
            "Английский"
        } else {
            "Русский"
        };
        browser.choose("dub-direction", name)?;
        assert_eq!(browser.eval("() => window.inputCount")?, cycle + 1);
        let selected = browser.value("value", "#dub-direction")?;
        browser.eval("() => {window.detachedMenu=document.getElementById('dub-direction-menu');rustModule.unmount_material_selects();rustModule.unmount_material_selects();detachedMenu.querySelector('[role=option]').click();}")?;
        assert_eq!(
            browser.eval("() => window.inputCount")?,
            cycle + 1,
            "Detached menu retained handlers"
        );
        assert_eq!(browser.value("count", ".material-select-trigger")?, 0);
        assert_eq!(browser.value("count", ".material-select-menu")?, 0);
        assert_eq!(browser.value("visible", "#dub-direction")?, true);
        assert_eq!(browser.value("value", "#dub-direction")?, selected);
        browser.eval("() => rustModule.mount_material_selects()")?;
        assert_eq!(browser.value("text", "#dub-direction + button")?, name);
    }
    let restored=browser.eval(r#"() => {
        const module=window.rustModule;
        module.unmount_material_selects();
        window.priorSync=()=>42;
        window.syncMaterialSelects=window.priorSync;
        const select=document.getElementById('dub-format'), parent=select.parentNode, next=select.nextSibling;
        select.remove();
        let failed=false;
        try {module.mount_material_selects();} catch(error) {failed=String(error).includes('dub-format');}
        const result={failed,triggers:document.querySelectorAll('.material-select-trigger').length,
            menus:document.querySelectorAll('.material-select-menu').length,prior:window.syncMaterialSelects===window.priorSync};
        parent.insertBefore(select,next);
        module.mount_material_selects();module.unmount_material_selects();
        result.restored=window.syncMaterialSelects===window.priorSync;
        delete window.syncMaterialSelects;
        module.mount_material_selects();
        return result;
    }"#)?;
    assert_eq!(
        restored,
        json!({"failed":true,"triggers":0,"menus":0,"prior":true,"restored":true})
    );
    assert_eq!(browser.value("count", ".material-select-trigger")?, 3);
    browser.menu("dub-direction")?;
    browser.eval("() => rustModule.unmount_material_selects()")?;
    assert_eq!(
        browser.eval("() => document.activeElement.id")?,
        "dub-direction"
    );
    browser.eval("() => rustModule.mount_material_selects()")?;
    browser.errors(false)?;
    println!("PASS lifecycle: four mount/unmount cycles, detached handlers, failed initialization cleanup, callback restoration and focus");
    Ok(())
}

fn functional(browser: &mut Browser, legacy: bool) -> Result<()> {
    open(browser, legacy, 1280, 900, "dark")?;
    let shape=browser.eval(r#"() => ({
        triggers:['dub-direction','dub-provider','dub-format'].filter(id=>!!document.querySelector(`#${id} + button.material-select-trigger`)).length,
        options:document.querySelectorAll('#dub-direction-menu [role=option]').length,
        rustMark:!!document.querySelector('#dub-direction-menu [data-index]'),sync:typeof window.syncMaterialSelects
    })"#)?;
    assert_eq!(
        shape,
        json!({"triggers":3,"options":21,"rustMark":!legacy,"sync":"function"})
    );
    let logs = browser.call(json!({"op":"logs"}))?;
    if legacy {
        assert_eq!(logs["loader_patches"], 1);
    } else {
        assert!(logs["wasm_requests"].as_u64().unwrap() > 0);
    }

    browser.eval("() => {window.__counts={input:0,change:0};const select=document.getElementById('dub-direction');select.addEventListener('input',()=>__counts.input++);select.addEventListener('change',()=>__counts.change++);}")?;
    browser.menu("dub-direction")?;
    browser.close_menu()?;
    browser.menu("dub-direction")?;
    browser.choose("dub-direction", "Английский")?;
    assert_eq!(browser.value("value", "#dub-direction")?, "en");
    assert_eq!(visible(browser, "dub-direction")?, "Английский");
    assert_eq!(browser.value("value", "#voice-language")?, "en");
    assert!(browser
        .value("text", "#dub-summary")?
        .as_str()
        .unwrap()
        .contains("Английский"));
    assert_eq!(
        browser.eval("() => window.__counts")?,
        json!({"input":1,"change":1})
    );

    browser.menu("dub-direction")?;
    for (key, expected) in [
        ("Home", "Озвучить исходный текст"),
        ("ArrowDown", "Английский"),
        ("ArrowUp", "Озвучить исходный текст"),
    ] {
        browser.key(key)?;
        assert!(
            browser
                .eval("() => document.activeElement.textContent.trim()")?
                .as_str()
                .unwrap()
                .contains(expected),
            "Keyboard {key}"
        );
    }
    browser.key("End")?;
    assert_eq!(browser.eval("() => document.activeElement===[...document.querySelectorAll('#dub-direction-menu [role=option]:not(:disabled)')].at(-1)")?,true);
    browser.key("ArrowDown")?;
    assert!(browser
        .eval("() => document.activeElement.textContent.trim()")?
        .as_str()
        .unwrap()
        .contains("Озвучить исходный текст"));
    browser.key("ArrowDown")?;
    browser.key("Enter")?;
    browser.wait_for_closed_menus()?;
    assert_eq!(browser.value("value", "#dub-direction")?, "en");
    browser.menu("dub-direction")?;
    browser.close_menu()?;
    assert_eq!(
        browser.call(
            json!({"op":"attribute","target":"#dub-direction + button","name":"aria-expanded"})
        )?,
        "false"
    );
    assert_eq!(
        browser.eval(
            "() => document.activeElement===document.querySelector('#dub-direction + button')"
        )?,
        true
    );
    assert_eq!(browser.value("visible", "#dub-direction-menu")?, false);

    browser.menu("dub-provider")?;
    browser.choose("dub-provider", "Свой совместимый API")?;
    assert_eq!(browser.value("value", "#dub-provider")?, "custom");
    assert_eq!(browser.value("visible", "#dub-custom")?, true);
    browser.menu("dub-format")?;
    browser.choose("dub-format", "Gemini · generateContent")?;
    assert_eq!(browser.value("value", "#dub-format")?, "gemini");
    assert_eq!(visible(browser, "dub-format")?, "Gemini · generateContent");
    browser.call(json!({"op":"file","target":"#project-file","data":{
        "schema":"anygamevoice-project","version":1,"automatic":true,"path":"","out":"","voice":"",
        "emotion":"neutral","language":"ru","engine":"piper","workers":1,"character_voices":{},
        "translate_to":"fr","provider":"custom","api_format":"gemini","base_url":"https://example.invalid/v1"
    }}))?;
    browser.wait("() => document.getElementById('dub-direction').value==='fr'")?;
    assert_eq!(visible(browser, "dub-direction")?, "Французский");
    assert_eq!(browser.value("value", "#dub-format")?, "gemini");
    assert_eq!(visible(browser, "dub-format")?, "Gemini · generateContent");
    browser
        .eval("() => setDubbing({translate_to:'de',provider:'ollama',api_format:'openai_chat'})")?;
    assert_eq!(browser.value("value", "#dub-direction")?, "de");
    assert_eq!(visible(browser, "dub-direction")?, "Немецкий");
    for busy in [true, false] {
        browser.eval(&format!(
            "() => {{studioRust.set_busy({busy});updateControls();}}"
        ))?;
        assert_eq!(browser.value("disabled", "#dub-direction + button")?, busy);
    }
    browser.call(json!({"op":"reload"}))?;
    ready(browser, legacy)?;
    browser.eval("() => {window.__counts={input:0,change:0};const select=document.getElementById('dub-direction');select.addEventListener('input',()=>__counts.input++);select.addEventListener('change',()=>__counts.change++);}")?;
    browser.menu("dub-direction")?;
    browser.choose("dub-direction", "Французский")?;
    assert_eq!(browser.value("value", "#dub-direction")?, "fr");
    assert_eq!(
        browser.eval("() => window.__counts")?,
        json!({"input":1,"change":1})
    );
    browser.errors(true)?;
    println!("PASS menus {}: rendering, mouse, keyboard, event counts, provider/API format, project import, programmatic values, busy state and reload",if legacy {"historical"} else {"Rust"});
    Ok(())
}

fn in_view(rect: &Value, width: u32, height: u32) {
    let number = |key| rect[key].as_f64().unwrap();
    assert!(
        number("x") >= 0.0
            && number("y") >= 0.0
            && number("x") + number("width") <= f64::from(width) + 1.0
            && number("y") + number("height") <= f64::from(height) + 1.0,
        "Menu outside {width}x{height}: {rect}"
    );
}

fn layout(browser: &mut Browser, legacy: bool, width: u32, height: u32) -> Result<()> {
    open(browser, legacy, width, height, "dark")?;
    let aligned = browser.eval(
        r#"() => {
        const button=document.querySelector('#dub-direction + button').getBoundingClientRect();
        const field=document.querySelector('.dubbing-settings').getBoundingClientRect();
        return {overflow:document.documentElement.scrollWidth-window.innerWidth,
            left:button.x-field.x,right:field.right-button.right};
    }"#,
    )?;
    assert!(
        aligned["overflow"].as_f64().unwrap() <= 0.0
            && aligned["left"].as_f64().unwrap() >= -1.0
            && aligned["right"].as_f64().unwrap() >= -1.0,
        "Misaligned field: {aligned}"
    );
    browser.menu("dub-direction")?;
    assert_eq!(
        browser.value("count", "#dub-direction-menu [role=option]")?,
        21
    );
    in_view(
        &browser.value("bounds", "#dub-direction-menu")?,
        width,
        height,
    );
    let scroll=browser.eval("() => {const menu=document.getElementById('dub-direction-menu');menu.scrollTop=240;return {top:menu.scrollTop,max:menu.scrollHeight-menu.clientHeight};}")?;
    assert!(
        scroll["max"].as_f64().unwrap() > 0.0 && scroll["top"].as_f64().unwrap() > 0.0,
        "Long menu did not scroll: {scroll}"
    );
    browser.close_menu()?;
    browser.eval("() => {const button=document.querySelector('#dub-direction + button');const top=button.getBoundingClientRect().bottom+window.scrollY-window.innerHeight+16;window.scrollTo(0,Math.max(0,top));}")?;
    browser.menu("dub-direction")?;
    in_view(
        &browser.value("bounds", "#dub-direction-menu")?,
        width,
        height,
    );
    assert!(
        browser
            .eval("() => document.documentElement.scrollWidth-window.innerWidth")?
            .as_f64()
            .unwrap()
            <= 0.0
    );
    browser.close_menu()?;
    browser.errors(true)?;
    println!(
        "PASS layout {} {width}px: alignment, viewport, scrolling and bottom-edge opening",
        if legacy { "historical" } else { "Rust" }
    );
    Ok(())
}

pub fn parity(browser: &mut Browser, quick: bool) -> Result<()> {
    functional(browser, false)?;
    if quick {
        return Ok(());
    }
    functional(browser, true)?;
    for legacy in [false, true] {
        for (width, height) in [(320, 812), (390, 812), (1280, 900), (1920, 900)] {
            layout(browser, legacy, width, height)?;
        }
    }
    for theme in ["dark", "light"] {
        let mut images = Vec::new();
        for legacy in [false, true] {
            open(browser, legacy, 1280, 900, theme)?;
            browser.eval("() => {const select=document.getElementById('dub-direction');select.value='en';select.dispatchEvent(new Event('input',{bubbles:true}));window.syncMaterialSelects?.();}")?;
            browser.menu("dub-direction")?;
            images.push(browser.screenshot(
                Some("#dub-direction-menu"),
                &format!(
                    "menus-{theme}-{}.png",
                    if legacy { "historical" } else { "rust" }
                ),
            )?);
            browser.errors(true)?;
        }
        compare(&images[0], &images[1])?;
        println!("PASS {theme} menu screenshots: historical comparison with strict pixel bounds");
    }
    Ok(())
}
