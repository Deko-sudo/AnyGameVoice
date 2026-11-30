use crate::driver::{compare, fixture, Browser, Result};
use serde_json::json;

pub fn run(browser: &mut Browser) -> Result<()> {
    let names = ["dialogue", "voices", "jobs", "research"];
    for width in [390, 1280] {
        let mut images = Vec::new();
        for legacy in [false, true] {
            let mode = if legacy { "legacy" } else { "rust" };
            browser.open(
                fixture(json!({})),
                width,
                900,
                None,
                legacy.then_some("navigation-baseline-fixture.js"),
                false,
            )?;
            browser.wait("() => document.querySelectorAll('.material-select-trigger').length === 3 && typeof window.setTab === 'function' && document.querySelectorAll('#dub-direction option').length === 1")?;
            let mut screenshots = Vec::new();
            for name in names {
                browser.action("click", format!("[data-tab='{name}']"))?;
                let state = browser.eval(r#"() => ({
                    tab: document.querySelector('[data-tab][aria-current="page"]').dataset.tab,
                    panels: ['dialogue','voices','jobs','research'].map(name => !document.getElementById(`${name}-panel`).hidden),
                    active: Array.from(document.querySelectorAll('[data-tab]')).map(button => ({active:button.classList.contains('active'),current:button.getAttribute('aria-current')}))
                })"#)?;
                assert_eq!(state["tab"], name, "{mode} selected tab");
                assert_eq!(
                    state["panels"],
                    json!(names.map(|item| item == name)),
                    "{mode} visible panels"
                );
                assert_eq!(state["active"], json!(names.map(|item| json!({"active":item==name,"current":if item==name {Some("page")} else {None}}))), "{mode} navigation accessibility");
                screenshots.push(
                    browser.screenshot(None, &format!("navigation-{width}-{name}-{mode}.png"))?,
                );
            }
            browser.eval("() => setTab('dialogue')")?;
            assert_eq!(
                browser.eval(
                    "() => document.querySelector('[data-tab][aria-current=page]').dataset.tab"
                )?,
                "dialogue"
            );
            assert_eq!(browser.value("visible", "#dialogue-panel")?, true);
            browser.action("focus", "[data-tab=jobs]")?;
            browser.key("Enter")?;
            assert_eq!(browser.value("visible", "#jobs-panel")?, true);
            browser.action("focus", "[data-tab=dialogue]")?;
            browser.key("Space")?;
            assert_eq!(browser.value("visible", "#dialogue-panel")?, true);
            if !legacy {
                browser.eval(r#"async () => {
                    const rust = await import('/assets/rust-ui/anygamevoice_ui.js');
                    rust.mount_navigation(); rust.mount_navigation();
                    window.__navCalls = 0;
                    const observer = new MutationObserver(records => {window.__navCalls += records.length;});
                    observer.observe(document.querySelector('[data-tab=voices]'),{attributes:true,attributeFilter:['aria-current']});
                }"#)?;
                browser.action("click", "[data-tab=voices]")?;
                assert_eq!(
                    browser.eval("() => window.__navCalls")?,
                    1,
                    "Repeated mounting duplicated navigation handlers"
                );
            }
            browser.errors(false)?;
            images.push(screenshots);
        }
        for (rust, legacy) in images[0].iter().zip(&images[1]) {
            compare(rust, legacy)?;
        }
        println!("PASS navigation {width}px: four tabs, accessibility, keyboard, programmatic navigation, idempotent mounting and historical screenshots");
    }
    Ok(())
}
