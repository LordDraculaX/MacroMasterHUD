const { invoke } = window.__TAURI__.core;
const { open } = window.__TAURI__.dialog;

const $ = (id) => document.getElementById(id);

function showInfo(info) {
  $('mName').textContent = info.name || '—';
  $('mDuration').textContent = `${info.duration}s`;
  $('mEvents').textContent = String(info.eventCount);
  $('mInputs').textContent = String(info.inputCount);
  const warnings = $('warnings');
  warnings.innerHTML = '';
  for (const w of info.warnings || []) {
    const div = document.createElement('div');
    div.textContent = `⚠ ${w}`;
    warnings.appendChild(div);
  }
  if (info.hasEndMarker === false) {
    const div = document.createElement('div');
    div.textContent = '⚠ No terminal end marker (Kind 8)';
    warnings.appendChild(div);
  }
  return `OK · ${info.inputCount} inputs · ${info.eventCount} events`;
}

function showError(text) {
  $('status').textContent = text;
}

$('themeBtn').addEventListener('click', () => {
  const root = document.documentElement;
  const light = root.dataset.theme === 'light';
  root.dataset.theme = light ? 'dark' : 'light';
  $('themeBtn').textContent = light ? 'LIGHT' : 'DARK';
});

$('browseBtn').addEventListener('click', async () => {
  const path = await open({
    multiple: false,
    filters: [{ name: 'Macro JSON', extensions: ['json'] }],
  });
  if (path) $('pathInput').value = path;
});

$('loadBtn').addEventListener('click', async () => {
  const path = $('pathInput').value.trim();
  if (!path) return showError('Select a macro file first');
  try {
    const info = await invoke('load_macro_file', { path });
    $('status').textContent = showInfo(info);
  } catch (err) {
    showError(`ERROR: ${err}`);
  }
});

$('validateBtn').addEventListener('click', async () => {
  try {
    const info = await invoke('validate_macro_text', { text: $('jsonInput').value });
    $('jsonResult').textContent = showInfo(info);
  } catch (err) {
    $('jsonResult').textContent = `ERROR: ${err}`;
  }
});

$('playBtn').addEventListener('click', async () => {
  const path = $('pathInput').value.trim();
  if (!path) return showError('Select a macro file first');
  try {
    await invoke('start_playback', { path });
    $('status').textContent = 'PLAYING…';
  } catch (err) {
    showError(`ERROR: ${err}`);
  }
});

$('stopBtn').addEventListener('click', () => invoke('stop_playback'));

setInterval(async () => {
  try {
    const status = await invoke('playback_status');
    if (status && status !== 'IDLE') $('status').textContent = status;
  } catch (_) { /* app shutting down */ }
}, 400);

(async () => {
  try {
    const info = await invoke('app_info');
    $('backend').textContent = `${info.sessionType.toUpperCase()} · ${info.backend}`;
    $('version').textContent = `v${info.version}`;
  } catch (err) {
    $('backend').textContent = `Backend error: ${err}`;
  }
})();
