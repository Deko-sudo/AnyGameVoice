// This loader is transitional glue; the remaining studio modules are migrated in stages.
function loadScript(src) {
  return new Promise((resolve, reject) => {
    const script = document.createElement('script');
    script.src = src;
    script.onload = resolve;
    script.onerror = () => reject(new Error(`Не удалось загрузить ${src}`));
    document.head.append(script);
  });
}
try {
  const rust = await import('./rust-ui/anygamevoice_ui.js');
  await rust.default();
  Object.assign(window, {
    studioRust: rust,
    speakerName: rust.speaker_name,
    setView: rust.set_view,
    renderLines: rust.render_lines,
    setTab: rust.set_navigation_tab,
    loadDubbingLanguages: rust.load_dubbing_languages,
    setDubbing: rust.set_dubbing,
    safeDubbingEndpoint: rust.safe_dubbing_endpoint,
    dubbingSettings: rust.dubbing_settings,
    syncDubbing: rust.sync_dubbing,
    dubbingRequest: rust.dubbing_request,
  });
  for (const src of ['/assets/studio.js?v=0.1.1-20', '/assets/model-studio.js?v=0.1.1-32', '/assets/automatic.js?v=0.1.1-15', '/assets/setup-components.js?v=0.1.1-13']) await loadScript(src);
  rust.mount_cast();
  rust.mount_dialogue();
  rust.mount_navigation();
  rust.mount_dubbing();
  await window.agvInitializeStudio();
} catch (error) {
  console.error('Не удалось запустить интерфейс Rust.', error);
  const notice = document.getElementById('notice');
  if (notice) { notice.textContent = 'Не удалось запустить интерфейс. Обновите страницу или проверьте установку приложения.'; notice.hidden = false; notice.setAttribute('role', 'alert'); }
}
