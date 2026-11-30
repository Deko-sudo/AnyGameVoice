use crate::driver::{fixture, Browser, Result};
use serde_json::json;

pub fn run(browser: &mut Browser) -> Result<()> {
    browser.open(
        fixture(json!({"en":"Английский","ru":"Русский","fr":"Французский"})),
        1280,
        900,
        None,
        None,
        false,
    )?;
    browser.wait("() => typeof window.dubbingRequest === 'function' && document.querySelectorAll('#dub-direction option').length === 4")?;
    assert_eq!(browser.eval(r#"() => [
        safeDubbingEndpoint('https://example.invalid/v1'),safeDubbingEndpoint('http://localhost:4000'),
        safeDubbingEndpoint('ftp://example.invalid'),safeDubbingEndpoint('https://x:y@example.invalid/v1'),
        safeDubbingEndpoint('https://example.invalid/v1?key=1'),safeDubbingEndpoint('https://example.invalid/#secret'),safeDubbingEndpoint('invalid')
    ]"#)?, json!(["https://example.invalid/v1","http://localhost:4000","","","","",""]));
    browser.eval("() => setDubbing({translate_to:'fr',source_lang:'en',provider:'custom',translation_model:' model-a ',api_format:'gemini',base_url:'https://example.invalid/v1'})")?;
    let settings = json!({"source_lang":"en","translate_to":"fr","provider":"custom","translation_model":"model-a","api_format":"gemini","base_url":"https://example.invalid/v1"});
    assert_eq!(browser.eval("() => dubbingSettings()")?, settings);
    assert_eq!(browser.value("visible", "#dub-custom")?, true);
    browser.call(json!({"op":"fill","target":"#dub-key","value":" session-secret "}))?;
    browser.eval("() => studioRust.replace_lines(Array.from({length:4},(_,i)=>({source_file:'script.rpy',speaker:'e',text:'Test',line_no:i+1})))")?;
    browser.call(json!({"op":"dialog","accept":true}))?;
    let request = browser.eval("() => dubbingRequest(true)")?;
    let mut expected = settings;
    expected["trial"] = json!(true);
    expected["api_key"] = json!("session-secret");
    expected["language_subdir"] = json!(true);
    assert_eq!(request, expected);
    let logs = browser.call(json!({"op":"logs"}))?;
    assert!(logs["dialogs"][0].as_str().unwrap().contains("до 3 реплик"));
    assert!(browser
        .eval("() => dubbingSettings()")?
        .get("api_key")
        .is_none());
    browser.call(json!({"op":"dialog","accept":false}))?;
    let cancelled = browser
        .eval("() => {try {dubbingRequest(false); return '';} catch(e) {return e.message;}}")?;
    assert!(cancelled.as_str().unwrap().contains("отменён"));
    browser.eval(
        "() => setDubbing({translate_to:'ru',provider:'ollama',translation_model:'local'})",
    )?;
    assert_eq!(
        browser.eval("() => dubbingRequest(false)")?,
        json!({"source_lang":"auto","translate_to":"ru","provider":"ollama","translation_model":"local","api_format":"openai_chat","base_url":"","trial":false,"api_key":"","language_subdir":false})
    );
    browser.eval("() => setDubbing({translate_to:'',provider:'ollama'})")?;
    assert_eq!(
        browser.eval("() => dubbingRequest(true)")?,
        json!({"trial":true})
    );
    browser.eval("() => setDubbing({translate_to:'ru',provider:'custom',translation_model:'m',base_url:'https://example.invalid/?key=secret'})")?;
    let invalid = browser
        .eval("() => {try {dubbingRequest(false); return '';} catch(e) {return e.message;}}")?;
    assert!(invalid.as_str().unwrap().contains("HTTP(S)"));
    browser.eval("() => {document.getElementById('dub-key').value='old-secret';document.getElementById('dub-model').value='old-model';const select=document.getElementById('dub-provider');select.value='opencode';select.dispatchEvent(new Event('input',{bubbles:true}));}")?;
    assert_eq!(browser.value("value", "#dub-key")?, "");
    assert_eq!(browser.value("value", "#dub-model")?, "");
    browser.errors(false)?;
    println!("PASS dubbing: language/provider settings, endpoint validation, confirmations, session-only secrets and request construction");
    browser.open(fixture(json!({})), 1280, 900, None, None, true)?;
    browser.wait("() => !document.getElementById('notice').hidden")?;
    assert!(browser
        .value("text", "#notice")?
        .as_str()
        .unwrap()
        .contains("Не удалось запустить интерфейс"));
    println!("PASS unavailable WebAssembly: explicit startup error");
    Ok(())
}
