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
    openDemo: rust.open_demo, resetProject: rust.reset_project,
    generate: rust.generate, renderJob: rust.render_job, pollJob: rust.poll_job, agvClearJob: rust.clear_job,
    $: rust.lookup, el: rust.el, icon: rust.icon, notice: rust.notice, friendlyError: rust.friendly_error,
    api: rust.api, responseError: rust.response_error, selectedVoice: rust.selected_voice,
    synthesisParams: rust.synthesis_params, settings: rust.settings, updateControls: rust.update_controls,
    renderVoiceOptions: rust.render_voice_options, preserveManualChoice: rust.preserve_manual_choice,
    renderCharacters: rust.render_studio_characters, refreshVoices: rust.refresh_voices,
    downloadJson: rust.download_json,
    agvSetup: {offer: rust.setup_offer, restore: rust.setup_restore},
    agvAuto: {start: rust.auto_start, remember: rust.remember_job, restore: rust.auto_restore,
      prepare: rust.auto_prepare, issue: rust.auto_issue, loaded: rust.auto_loaded,
      job: rust.auto_job, reset: rust.auto_reset},
    running: rust.running,
    preview: rust.preview_audio,
    defaultVoiceBlend: rust.default_voice_blend,
    loadGame: rust.load_game,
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
  rust.mount_studio();
  await loadScript('/assets/model-studio.js?v=0.1.1-32');
  rust.mount_jobs();
  rust.mount_project_io();
  rust.mount_setup();
  rust.mount_automatic();
  rust.mount_player();
  rust.mount_picker();
  rust.mount_cast();
  rust.mount_dialogue();
  rust.mount_navigation();
  rust.mount_dubbing();
  await rust.initialize_studio();
} catch (error) {
  console.error('Не удалось запустить интерфейс Rust.', error);
  const notice = document.getElementById('notice');
  if (notice) { notice.textContent = 'Не удалось запустить интерфейс. Обновите страницу или проверьте установку приложения.'; notice.hidden = false; notice.setAttribute('role', 'alert'); }
}
