'use strict';

const $ = id => document.getElementById(id);
const statusNames = {running: 'Идёт генерация', queued: 'В очереди', cancelling: 'Останавливаем запись',
  done: 'Озвучка создана', partial: 'Часть реплик требует внимания', failed: 'Генерация не завершена', cancelled: 'Генерация остановлена'};
const activeStatuses = new Set(['running', 'queued', 'cancelling']);
let pollTimer;

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}
function icon(name) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('aria-hidden', 'true');
  const use = document.createElementNS('http://www.w3.org/2000/svg', 'use');
  use.setAttribute('href', `#i-${name}`); svg.append(use); return svg;
}
function notice(text, kind = '') {
  $('notice').textContent = text; $('notice').className = `notice ${kind}`;
  $('notice').hidden = !text; $('notice').setAttribute('role', kind === 'error' ? 'alert' : 'status');
}
function friendlyError(error) {
  const message = error.message || String(error);
  const translations = [
    ['Game folder does not exist.', 'Папка игры не найдена. Проверьте полный путь.'],
    ['Choose a Piper .onnx model before generating audio.', 'Выберите файл модели Piper (.onnx).'],
    ['Piper also needs the matching .onnx.json file beside the model.', 'Рядом с моделью нужен файл с тем же именем и окончанием .onnx.json.'],
    ['Choose an output folder outside the game folder.', 'Укажите папку результата вне каталога игры.'],
    ['A batch is already running. Wait or cancel it first.', 'Уже идёт генерация. Дождитесь завершения или остановите её.'],
    ['Synthesis is busy. Wait for the current job.', 'Сейчас идёт запись. Дождитесь её завершения.']
  ];
  if (message === 'Failed to fetch' || message.includes('NetworkError')) return 'Нет связи с локальной студией. Проверьте, что сервер приложения запущен.';
  if (message.startsWith('No supported dialogue found')) return 'Поддерживаемые диалоги не найдены. Нужны открытые сценарии .rpy, RPG Maker JSON или Godot .dialogue. Архивы .rpa и .rpyc пока не поддерживаются.';
  if (message.startsWith('Output conflict:')) return 'В папке результата уже есть файлы, происхождение или целостность которых не удалось подтвердить. Выберите другую папку результата или переместите существующие файлы, затем повторите запуск.';
  if (message.includes('not installed')) return 'Выбранный движок синтеза не установлен. Выберите доступный движок или установите его зависимости.';
  return translations.find(([source]) => source === message)?.[1] || message;
}
async function responseError(response) {
  let detail;
  try { detail = (await response.json()).detail; } catch { /* Use the HTTP status below. */ }
  if (Array.isArray(detail)) detail = detail.map(issue => {
    const field = issue.loc?.at(-1);
    if (field === 'strength') return 'Сила переноса тембра (strength) должна быть числом от 0 до 1.';
    return `${field || 'Поле'}: ${issue.msg}`;
  }).join('; ');
  const error = new Error(typeof detail === 'string' ? detail : `Ошибка запроса (${response.status}).`);
  error.status = response.status;
  throw error;
}
async function api(path, body) {
  const response = await fetch(path, body === undefined ? {} : {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify(body)});
  if (!response.ok) await responseError(response);
  return response.json();
}
function selectedVoice() { return $('voice-select').value || $('voice-path').value.trim(); }
function synthesisParams(voice = selectedVoice()) {
  return {engine: $('tts-engine').value, voice, emotion: $('voice-emotion').value, language: $('voice-language').value};
}
function settings() {
  return {schema: 'anygamevoice-project', version: 1, automatic: !!$('auto-mode')?.checked, renpy_sdk: $('renpy-sdk').value.trim(), path: studioRust.game_path() || $('game-path').value.trim(), out: $('output-path').value.trim(),
    ...synthesisParams(), ...dubbingSettings(), voice_blend: studioRust.voice_blend(), workers: Number($('worker-count').value), character_voices: studioRust.assignments(), demo: studioRust.is_demo(), studio_context: window.agvModels?.snapshot() || {}};
}
function updateControls() {
  const occupied = studioRust.is_busy() || studioRust.setup_busy() || studioRust.is_loading() || running();
  const engine = $('tts-engine').value;
  const needsVoice = engine === 'piper' || engine === 'xtts';
  const hasVoice = !!selectedVoice() || (studioRust.roster().length > 0 && studioRust.roster().every(c => !!studioRust.assigned_voice(c.name)));
  $('generate-button-text').textContent = $('auto-mode')?.checked ? 'Создать автоматически' : 'Создать озвучку';
  $('generate-button').disabled = occupied || !studioRust.line_count() || !studioRust.engines()[engine] || (needsVoice && !hasVoice) || !$('output-path').value.trim();
  $('auto-selected').hidden = $('auto-mode').checked || !['renpy', 'source_lostcoast'].includes(studioRust.game_engine());
  if ($('auto-mode').checked && studioRust.line_count() && !occupied) $('generate-button').disabled = false;
  $('dub-connect').disabled = occupied;
  $('dub-text').disabled = occupied || !studioRust.line_count() || !$('dub-direction').value || !$('output-path').value.trim();
  $('dub-trial').disabled = $('generate-button').disabled;
  for (const field of ['dub-direction','dub-provider','dub-model','dub-endpoint','dub-format','dub-key']) $(field).disabled = occupied;
  syncDubbing();
  window.syncMaterialSelects?.();
  $('auto-selected').disabled = $('generate-button').disabled;
  $('preview-button').disabled = occupied || !studioRust.engines()[engine] || (needsVoice && !selectedVoice());
  for (const id of ['extract-button', 'browse-game', 'demo-button', 'demo-empty', 'demo-side', 'new-project', 'import-project']) $(id).disabled = occupied;
  for (const id of ['tts-engine', 'voice-select', 'voice-path', 'voice-language', 'voice-emotion', 'output-path', 'worker-count', 'game-path']) $(id).disabled = occupied;
  if ($('dub-direction').value) {
    $('voice-language').value = $('dub-direction').value;
    $('voice-language').disabled = true;
  }
  document.querySelectorAll('.character-model input,.character-model select').forEach(node => { node.disabled = occupied; });
  document.querySelectorAll('.play-button').forEach(node => { node.disabled = occupied || (!studioRust.engines()[engine] && node.dataset.hasAudio !== '1'); });
  $('project-json-open').disabled = occupied;
  $('save-project').disabled = !studioRust.game_path() || studioRust.is_loading();
  document.dispatchEvent(new Event('agv:controls'));
  $('cancel-button').hidden = !running(); $('cancel-button').disabled = studioRust.current_job()?.status === 'cancelling';
  $('generate-label').textContent = running() ? 'Запись выполняется на компьютере' : studioRust.line_count() ? `${studioRust.line_count()} реплик · WAV + манифест` : studioRust.game_path() ? 'Нужны извлечённые реплики' : 'Откройте игру для начала';
}
function renderVoiceOptions() {
  const selected = selectedVoice(); const engine = $('tts-engine').value;
  $('voice-select').replaceChildren(new Option('Указать путь к модели', ''));
  studioRust.voices().filter(v => v.engine === engine).forEach(v => $('voice-select').add(new Option(`${v.name}${v.language ? ` · ${v.language}` : ''}`, v.path)));
  $('voice-select').value = studioRust.voices().some(v => v.path === selected && v.engine === engine) ? selected : '';
  $('voice-path').value = selected; $('voice-path').hidden = !!$('voice-select').value;
  $('engine-hint').textContent = studioRust.engines()[engine] ? 'Движок доступен на этом компьютере; модель проверяется пробной записью.' : ({piper:'Piper не установлен. Установите piper-tts перед генерацией.',xtts:'XTTS не установлен. Назначить образцы можно сейчас; для синтеза нужен движок.',silero:'Silero не установлен.',bark:'Bark не установлен.'})[engine];
  $('voice-hint').textContent = engine === 'piper' ? 'Нужны .onnx и .onnx.json рядом. Модели из папки models/ появятся в списке.' : engine === 'xtts' ? 'Укажите WAV-образец голоса для клонирования.' : engine === 'silero' ? 'Текущий адаптер Silero использует английскую модель. Голос: en_0.' : 'Укажите пресет Bark или оставьте поле пустым.';
  $('voice-path').placeholder = engine === 'piper' ? '/путь/к/голосу.onnx' : engine === 'xtts' ? '/путь/к/образцу.wav' : engine === 'silero' ? 'en_0' : 'v2/en_speaker_6';
  if (engine === 'silero' && !$('dub-direction').value) $('voice-language').value = 'en';
  renderCharacters(); updateControls();
}
function preserveManualChoice() {
  if ($('auto-mode').checked) {
    $('auto-mode').checked = false;
    $('auto-mode').dispatchEvent(new Event('change'));
  }
}
function renderCharacters() {
  studioRust.render_characters(studioRust.voices());
}
async function refreshVoices() {
  const data = await api('/api/studio/voices'); studioRust.set_voices(data.voices); studioRust.set_engines(data.engines);
  loadDubbingLanguages(data.translation_languages);
  renderVoiceOptions();
}
async function openDemo() {
  if (running() || studioRust.is_busy() || studioRust.setup_busy() || studioRust.is_loading()) return;
  try { const demo = await api(`/api/studio/demo?sdk=${encodeURIComponent($('renpy-sdk').value.trim())}`); $('game-path').value = demo.path; await loadGame(true, {out: demo.out}); }
  catch (error) { notice(friendlyError(error), 'error'); if (friendlyError(error).includes('SDK')) window.agvSetup?.offer('demo'); }
}
function downloadJson(data, filename) {
  const url = URL.createObjectURL(new Blob([JSON.stringify(data, null, 2)], {type: 'application/json'}));
  const anchor = el('a'); anchor.href = url; anchor.download = filename; document.body.append(anchor); anchor.click(); anchor.remove(); setTimeout(() => URL.revokeObjectURL(url), 1000);
}
function renderJob() {
  if (studioRust.current_job()) window.agvAuto?.job(studioRust.current_job());
  const box = $('jobs-content'); box.replaceChildren(); const job = studioRust.current_job();
  if (!job) { const empty = el('div', 'job-empty'); empty.append(el('h3', '', 'Студия готова к записи'), el('p', '', 'Выберите модель голоса и папку результата. Готовые реплики будут доступны для прослушивания.')); box.append(empty); return; }
  const heading = job.text_only && job.status === 'done' ? 'Перевод готов' :
    job.text_only && job.status === 'running' ? 'Переводим реплики' : statusNames[job.status] || job.status;
  box.append(el('h3', 'job-status-heading', heading));
  const processed = (job.succeeded || 0) + (job.failed || 0);
  box.append(el('p', 'job-summary', job.total ? `${job.succeeded} из ${job.total} реплик готовы · Ошибок: ${job.failed || 0}${job.cached ? ` · Из кэша: ${job.cached}` : ''}` : activeStatuses.has(job.status) ? 'Проверяем модель и сценарии…' : 'Запись не началась.'));
  if (running()) {
    const progress = el('progress', 'job-content-progress'); progress.max = job.total || 1;
    if (job.total) progress.value = processed; else progress.removeAttribute('value');
    progress.setAttribute('aria-label', 'Готовность реплик'); box.append(progress);
    box.append(el('p', 'job-help', job.status === 'cancelling' ? 'Остановимся после текущих реплик. Готовое аудио сохранится.' : 'Можно перейти к другим разделам. После остановки повторный запуск использует готовые файлы.'));
  }
  if (job.error) box.append(el('div', 'notice error', friendlyError(new Error(job.error))));
  if (job.result) {
    if (job.result.trial) {
      box.append(el('h3', '', 'Пробный дубляж'), el('p', 'field-hint', 'Сравните перевод с оригиналом и послушайте запись. Для нового варианта выберите другую модель перевода или другой голос.'));
      for (const row of job.result.lines) {
        box.append(el('p', '', row.metadata?.original_text || row.text));
        if (row.metadata?.original_text) box.append(el('p', '', row.text));
        if (row.status === 'done') {
          const player = el('audio'); player.controls = true; player.preload = 'none';
          player.setAttribute('aria-label', 'Запись: ' + row.text);
          player.src = `/api/studio/mod/${job.id}/audio/${row.id}`; box.append(player);
        }
      }
    }
    const location = el('details', 'job-location');
    location.append(el('summary', '', 'Где сохранены файлы'), el('p', 'job-path', job.result.out));
    if (job.result.installation?.path) location.append(el('p', 'job-path', job.result.installation.path));
    box.append(location);
    const failures = job.result.lines.filter(line => line.status === 'failed');
    if (failures.length) {
      const errors = el('ul', 'job-errors'); failures.slice(0, 20).forEach(line => errors.append(el('li', '', `${speakerName(line.speaker)} · ${line.source_file}: ${line.error}`))); box.append(errors);
    }
    const installation = job.result.installation;
    const installedName = installation?.engine === 'renpy' ? 'Ren’Py' : 'Lost Coast';
    if (!job.result.trial && !job.text_only) box.append(el('p', 'job-help', installation?.status === 'installed' ? installation.verification?.status === 'ok' ? `Озвучка ${installedName} установлена и проверена. Перезапустите игру. Исходные файлы сохранены.` : 'Мод установлен, но проверка не подтверждена. Нажмите «Проверить озвучку».' : installation?.status === 'disabled' ? installation.note : 'WAV-файлы и отчёт сохранены. Для этой игры подключение аудио выполняется отдельно.'));
    if (installation?.error) box.append(el('p', 'notice error', friendlyError(new Error(installation.error))));
    if (installation?.status === 'installed') {
      const playGame = el('button', 'button primary', `Запустить ${installedName}`);
      playGame.addEventListener('click', async () => {
        playGame.disabled = true;
        try { const response = await api(`/api/studio/mod/${job.id}/launch`, {}); notice(response.note, 'success'); }
        catch (error) { notice(friendlyError(error), 'error'); }
        finally { playGame.disabled = false; }
      }); box.append(playGame);
      const verify = el('button', 'button secondary', 'Проверить озвучку');
      verify.disabled = studioRust.is_busy() || running();
      verify.addEventListener('click', async () => {
        if (studioRust.is_busy() || running()) return;
        studioRust.set_busy(true); updateControls(); verify.disabled = true;
        try {
          const response = await api(`/api/studio/mod/${job.id}/verify`, {});
          job.result.installation = response.installation; job.status = job.result.status = response.status;
          renderJob();
          notice(response.installation.error || 'Проверка мода пройдена. Файлы соответствуют сценарию.', response.installation.error ? 'error' : 'success');
        } catch (error) { notice(friendlyError(error), 'error'); }
        finally { studioRust.set_busy(false); updateControls(); verify.disabled = false; }
      }); box.append(verify);
      const disable = el('button', 'text-link', 'Отключить озвучку');
      disable.addEventListener('click', async () => {
        if (studioRust.is_busy() || running()) return;
        studioRust.set_busy(true); updateControls(); disable.disabled = true;
        try {
          job.result.installation = await api(`/api/studio/mod/${job.id}/disable`, {});
          renderJob(); notice(job.result.installation.note, 'success');
        } catch (error) { notice(friendlyError(error), 'error'); }
        finally { studioRust.set_busy(false); updateControls(); disable.disabled = false; }
      });
      box.append(disable);
    }
    const folder = el('button', 'button secondary', 'Открыть папку результата');
    folder.addEventListener('click', async () => {
      folder.disabled = true;
      try { await api(`/api/studio/mod/${job.id}/open-folder`, {}); }
      catch (error) { notice(friendlyError(error), 'error'); }
      finally { folder.disabled = false; }
    }); box.append(folder);
    const actions = el('div', 'job-result-actions'); const manifest = el('button', 'button secondary', 'Скачать манифест'); manifest.prepend(icon('download'));
    manifest.addEventListener('click', () => downloadJson(job.result, 'anygamevoice.json')); actions.append(manifest);
    if (job.text_only) {
      const read = el('button', 'button secondary', 'Посмотреть перевод');
      read.addEventListener('click', () => { setView('all'); setTab('dialogue'); });
      actions.append(read);
    } else if (job.succeeded) { const listen = el('button', 'button secondary', 'К готовым репликам'); listen.addEventListener('click', () => { setView('ready'); setTab('dialogue'); }); actions.append(listen); }
    box.append(actions);
  }
  $('mini-progress').hidden = false;
  $('progress').max = job.total || 1; if (job.total) $('progress').value = processed; else if (activeStatuses.has(job.status)) $('progress').removeAttribute('value'); else $('progress').value = 0;
  $('progress-label').textContent = job.total ? `${job.succeeded}/${job.total} готовы${job.failed ? ` · ${job.failed} ошибок` : ''}` : statusNames[job.status];
  $('project-state').textContent = job.text_only ? heading : running() ? 'Идёт запись' : job.status === 'done' ? 'Аудио готово' : 'Диалоги извлечены';
  $('job-indicator').hidden = !running(); updateControls();
}
async function pollJob(id) {
  try {
    const job = await api(`/api/studio/mod/${id}`);
    if (studioRust.current_job()?.id !== id) return;
    studioRust.set_job(job); studioRust.replace_results(job.result?.lines || [], job.id); renderJob(); renderLines();
    if (activeStatuses.has(job.status)) pollTimer = setTimeout(() => pollJob(id), 1000);
    else if (job.text_only && job.status === 'done') notice('Перевод сохранён. Откройте «Диалоги», чтобы прочитать реплики.', 'success');
    else notice(job.status === 'done' ? job.result?.installation?.verification?.status === 'ok' ? 'Озвучка установлена и проверена. Можно запускать игру.' : 'Аудиофайлы созданы. Готовые реплики можно прослушать в таблице.' : job.error ? friendlyError(new Error(job.error)) : statusNames[job.status], job.status === 'done' ? 'success' : job.status === 'failed' || job.status === 'partial' ? 'error' : '');
  } catch (error) {
    if (studioRust.current_job()?.id !== id) return;
    notice(`${friendlyError(error)} Повторим проверку статуса через несколько секунд.`, 'error'); pollTimer = setTimeout(() => pollJob(id), 4000);
  }
}
async function generate(trial = false, textOnly = false) {
  if ($(textOnly ? 'dub-text' : 'generate-button').disabled) return;
  studioRust.set_busy(true); updateControls(); notice('Подготавливаем генерацию…');
  try {
    const data = await api('/api/studio/mod', {...settings(), ...dubbingRequest(trial), text_only: textOnly});
    studioRust.set_job({id: data.job_id, text_only: textOnly, status: 'running', total: 0, succeeded: 0, failed: 0});
    window.agvAuto?.remember(data.job_id);
    setTab('jobs'); renderJob(); await pollJob(data.job_id);
  } catch (error) { notice(friendlyError(error), 'error'); }
  finally { studioRust.set_busy(false); updateControls(); }
}
function resetProject() {
  if (running() || studioRust.is_busy() || studioRust.setup_busy() || studioRust.is_loading()) return;
  window.agvModels?.reset(); window.agvAuto?.reset();
  studioRust.set_voice_blend(defaultVoiceBlend());
  studioRust.set_preferred_target();
  setDubbing({translate_to:'ru', ...window.agvModels?.translationDefaults()});
  studioRust.invalidate_project(); clearTimeout(pollTimer); studioRust.replace_lines([]); studioRust.set_roster([], false); studioRust.replace_assignments(); studioRust.set_game_path(''); studioRust.set_game_engine(''); studioRust.set_job(null);
  $('project-title').textContent = 'Начните новую историю.'; $('heading-kicker').textContent = 'ВАША ИГРА. ВАШИ ГОЛОСА.';
  $('project-description').textContent = 'Превратите игровые диалоги в озвучку — на своём компьютере.'; $('crumb').textContent = 'Новый проект';
  $('engine-badge').replaceChildren(icon('wave'), el('span', '', 'Аудиостудия'));
  for (const id of ['stat-lines', 'stat-characters', 'stat-files', 'nav-lines', 'nav-characters']) $(id).textContent = '—';
  for (const id of ['game-path', 'output-path', 'line-search']) $(id).value = '';
  $('project-state').textContent = 'Ожидает игру'; $('dialogue-caption').textContent = 'Здесь начинается озвучка';
  for (const id of ['table-wrap', 'table-toolbar', 'table-footer', 'mini-progress', 'job-indicator', 'audio-player']) $(id).hidden = true;
  $('audio').pause(); $('empty-state').hidden = false; notice(''); renderCharacters(); renderJob(); setView('all'); setTab('dialogue'); updateControls(); $('game-path').focus();
}

for (const id of ['demo-button', 'demo-empty', 'demo-side']) $(id).addEventListener('click', openDemo);
$('tts-engine').addEventListener('change', () => { studioRust.replace_assignments(); $('voice-select').value = ''; $('voice-path').value = ''; renderVoiceOptions(); });
$('voice-select').addEventListener('change', () => {
  $('voice-path').hidden = !!$('voice-select').value; if ($('voice-select').value) $('voice-path').value = $('voice-select').value;
  const language = studioRust.voices().find(voice => voice.path === selectedVoice())?.language?.split(/[_-]/)[0];
  if (language && [...$('voice-language').options].some(option => option.value === language)) $('voice-language').value = language;
  updateControls();
});
for (const id of ['voice-path', 'output-path', 'voice-language', 'voice-emotion']) $(id).addEventListener('input', updateControls);
$('generate-button').addEventListener('click', () => { if ($('auto-mode').checked) window.agvAuto?.start(); else generate(); });
$('cancel-button').addEventListener('click', async () => { try { await api(`/api/studio/mod/${studioRust.current_job().id}/cancel`, {}); studioRust.current_job().status = 'cancelling'; renderJob(); } catch (error) { notice(friendlyError(error), 'error'); } });
$('new-project').addEventListener('click', resetProject);
$('save-project').addEventListener('click', () => { downloadJson(settings(), 'anygamevoice-project.json'); notice('Настройки проекта сохранены. Их можно открыть кнопкой «Открыть проект».', 'success'); });
$('import-project').addEventListener('click', () => $('project-file').click());
async function validateProjectJson(raw) {
  if (raw.length > 1000000) throw new Error('Файл проекта слишком большой.');
  let data;
  try { data = JSON.parse(raw); }
  catch { throw new Error('Проверьте синтаксис JSON: кавычки, запятые и скобки.'); }
  if (data?.schema !== 'anygamevoice-project' || data.version !== 1 || typeof data.path !== 'string' || !['piper', 'xtts', 'silero', 'bark'].includes(data.engine)) throw new Error('Выберите JSON-файл настроек, сохранённый AnyGameVoice.');
  for (const key of ['out', 'voice', 'emotion', 'language']) if (typeof data[key] !== 'string') throw new Error('В файле проекта отсутствуют обязательные настройки.');
  if (!data.character_voices || typeof data.character_voices !== 'object' || Array.isArray(data.character_voices) || Object.values(data.character_voices).some(v => typeof v !== 'string')) throw new Error('Некорректные назначения голосов.');
  delete data.api_key;
  if (data.base_url && !safeDubbingEndpoint(data.base_url)) throw new Error('Укажите HTTP(S)-адрес API без ключей и параметров.');
  data.voice_blend = await api('/api/studio/project/voice-blend', data.voice_blend ?? defaultVoiceBlend());
  return data;
}

async function applyProjectJson(data) {
  if (typeof data.renpy_sdk === 'string') $('renpy-sdk').value = data.renpy_sdk;
  $('auto-mode').checked = data.automatic === true; $('manual-settings').open = !$('auto-mode').checked;
  setDubbing(data);
  $('game-path').value = data.path; $('tts-engine').value = data.engine; $('voice-path').value = data.voice; $('voice-select').value = '';
  $('voice-emotion').value = data.emotion; $('voice-language').value = data.language;
  $('worker-count').value = [1, 2, 4].includes(data.workers) ? data.workers : 2;
  studioRust.set_voice_blend(data.voice_blend);
  renderVoiceOptions();
  if (data.path.trim()) await loadGame(Boolean(data.demo), data);
  else updateControls();
}

$('project-file').addEventListener('change', async event => {
  const file = event.target.files[0]; if (!file) return;
  try {
    if (file.size > 1000000) throw new Error('Файл проекта слишком большой.');
    await applyProjectJson(await validateProjectJson(await file.text()));
  } catch (error) { notice(friendlyError(error), 'error'); } finally { event.target.value = ''; }
});

$('project-json-open').addEventListener('click', () => {
  $('project-json-text').value = JSON.stringify(settings(), null, 2);
  $('project-json-error').hidden = true;
  $('project-json-dialog').showModal();
});
async function useProjectEditor(download) {
  const errorText = $('project-json-error');
  errorText.hidden = true;
  $('project-json-apply').disabled = $('project-json-download').disabled = true;
  try {
    const data = await validateProjectJson($('project-json-text').value);
    if (!$('project-json-dialog').open) return;
    if (download) {
      downloadJson(data, 'anygamevoice-project.json');
    } else {
      if (studioRust.game_path() && !data.path.trim()) throw new Error('Оставьте путь к открытой игре или создайте новый проект.');
      $('project-json-dialog').close();
      await applyProjectJson(data);
      if (!data.path.trim() || studioRust.game_path() === data.path) notice('Настройки JSON применены.', 'success');
    }
  } catch (error) {
    errorText.textContent = friendlyError(error); errorText.hidden = false;
  } finally {
    $('project-json-apply').disabled = $('project-json-download').disabled = false;
  }
}
$('project-json-download').addEventListener('click', () => useProjectEditor(true));
$('project-json-apply').addEventListener('click', () => useProjectEditor(false));
$('scan-hardware').addEventListener('click', async () => {
  if (!$('game-path').value.trim()) { notice('Сначала укажите папку игры.', 'error'); return; }
  $('scan-hardware').disabled = true;
  try { const data = await api('/api/studio/scan', {path: $('game-path').value.trim()}); $('hardware-result').textContent = `${data.hardware.ram_gb} ГБ RAM · ${data.hardware.cpu_count} потоков · GPU: ${data.hardware.gpu}. Рекомендован ${data.recommend.engine}.`; }
  catch (error) { notice(friendlyError(error), 'error'); } finally { $('scan-hardware').disabled = false; }
});
async function initialize() {
  try { await api('/api/studio/health'); $('connection-label').textContent = 'Работает на вашем ПК'; await refreshVoices(); await window.agvAuto?.restore(); await window.agvSetup?.restore(); window.agvModels?.welcomeOnStartup(); }
  catch (error) { $('connection-dot').classList.add('offline'); $('connection-label').textContent = 'Нет связи со студией'; notice(friendlyError(error), 'error'); }
  updateControls();
}
window.agvInitializeStudio = initialize;

window.agvClearJob = () => { studioRust.set_job(null); clearTimeout(pollTimer); };
