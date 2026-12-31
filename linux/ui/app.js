const invoke = (...args) => window.__TAURI__.core.invoke(...args);

const $ = (id) => document.getElementById(id);
const state = { snap: null, poll: null };

function fmtTime(totalSec) {
  const s = Math.max(0, Math.floor(totalSec));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = s % 60;
  return `${String(h).padStart(2,'0')}:${String(m).padStart(2,'0')}:${String(sec).padStart(2,'0')}`;
}
function fmtDur(sec) {
  if (!sec || sec <= 0) return '  /  ∞ (NO TIME LIMIT)';
  return `  /  ${fmtTime(sec)}`;
}
function parseHms(h, m, s) {
  const hh = Number(h || 0), mm = Number(m || 0), ss = Number(s || 0);
  if (![hh,mm,ss].every(Number.isFinite)) return null;
  if (hh < 0 || hh > 999 || mm < 0 || mm > 59 || ss < 0 || ss > 59) return null;
  const total = hh*3600 + mm*60 + ss;
  return total;
}
function setTheme(theme) {
  document.documentElement.dataset.theme = theme === 'Light' ? 'light' : 'dark';
}

function ringPath(ratio) {
  ratio = Math.max(0, Math.min(1, ratio));
  if (ratio <= 0) return '';
  if (ratio >= 0.9999) {
    return `M 27 4 A 23 23 0 1 1 26.999 4 Z`;
  }
  const angle = (-90 + 360 * ratio) * Math.PI / 180;
  const x = 27 + 23 * Math.cos(angle);
  const y = 27 + 23 * Math.sin(angle);
  const large = ratio > 0.5 ? 1 : 0;
  return `M 27 4 A 23 23 0 ${large} 1 ${x.toFixed(3)} ${y.toFixed(3)}`;
}

const KEY_LAYOUT = [
  ['ESC','F1','F2','F3','F4','F5','F6','F7','F8','F9','F10','F11','F12'],
  ['~','1','2','3','4','5','6','7','8','9','0','-','=','BACKSPACE'],
  ['TAB','Q','W','E','R','T','Y','U','I','O','P','[',']','\\'],
  ['CAPSLOCK','A','S','D','F','G','H','J','K','L',';','\'','ENTER'],
  ['SHIFT','Z','X','C','V','B','N','M',',','.','/','SHIFT'],
  ['CTRL','WIN','ALT','SPACE','ALT','MENU','CTRL','LEFT','UP','DOWN','RIGHT'],
];
const WIDE = new Set(['BACKSPACE','TAB','CAPSLOCK','ENTER','SHIFT','SPACE']);
const WIDER = new Set(['BACKSPACE','CAPSLOCK','ENTER','SPACE']);

function keyVk(label) {
  const t = label.toUpperCase();
  if (t.length === 1 && t >= 'A' && t <= 'Z') return t.charCodeAt(0);
  if (t.length === 1 && t >= '0' && t <= '9') return 0x30 + (t.charCodeAt(0) - 48);
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(t)) return 0x70 + (parseInt(t.slice(1),10) - 1);
  const map = {ESC:0x1B,SPACE:0x20,ENTER:0x0D,TAB:0x09,BACKSPACE:0x08,DEL:0x2E,LEFT:0x25,UP:0x26,RIGHT:0x27,DOWN:0x28,HOME:0x24,END:0x23,PAGEUP:0x21,PAGEDOWN:0x22,INSERT:0x2D,CAPSLOCK:0x14,NUMLOCK:0x90,SCROLLLOCK:0x91,PRINTSCREEN:0x2C,PAUSE:0x13,CTRL:0x11,SHIFT:0x10,ALT:0x12,WIN:0x5B,MENU:0x5D,'-':0xBD,'=':0xBB,'[':0xDB,']':0xDD,'\\':0xDC,';':0xBA,"'":0xDE,',':0xBC,'.':0xBE,'/':0xBF,'~':0xC0};
  return map[t] || 0;
}

function renderKeyboard() {
  const root = $('keyboardViz');
  root.innerHTML = '';
  for (const row of KEY_LAYOUT) {
    const rowEl = document.createElement('div');
    rowEl.className = 'key-row';
    for (const label of row) {
      const el = document.createElement('div');
      el.className = 'keycap';
      if (WIDER.has(label)) el.classList.add('wider');
      else if (WIDE.has(label)) el.classList.add('wide');
      if (label === 'SPACE') el.classList.add('space');
      el.textContent = label === 'SPACE' ? 'SPACE' : label;
      el.dataset.vk = String(keyVk(label));
      rowEl.appendChild(el);
    }
    root.appendChild(rowEl);
  }
}

function renderSpamKeys() {
  const root = $('spamKeys');
  root.innerHTML = '';
  const labels = ['A','B','C','D','E','F','G','H','I','J','K','L','M','N','O','P','Q','R','S','T','U','V','W','X','Y','Z','0','1','2','3','4','5','6','7','8','9','F1','F2','F3','F4','F5','F6','F7','F8','F9','F10','F11','F12','SPACE','ENTER','TAB','ESC','UP','DOWN','LEFT','RIGHT','SHIFT','CTRL','ALT'];
  for (const label of labels) {
    const vk = keyVk(label);
    const btn = document.createElement('button');
    btn.className = 'btn target-btn';
    btn.dataset.targetType = 'key';
    btn.dataset.targetValue = String(vk);
    btn.textContent = label;
    btn.addEventListener('click', () => toggleTarget('key', vk));
    root.appendChild(btn);
  }
}

async function toggleTarget(type, value) {
  try { state.snap = await invoke('toggle_target', { targetType: type, value: Number(value) }); render(); }
  catch (e) { showError(e); }
}

function showError(e) {
  const msg = typeof e === 'string' ? e : (e?.message || JSON.stringify(e));
  $('macroStatus').textContent = `●  ${msg}`;
  $('macroStatus').style.color = '#ff7f8a';
  console.error(e);
}

function currentSettingsPatch() {
  const loopMode = $('loopCount').checked ? 'count' : 'infinite';
  const clickOrder = $('seqRadio').checked ? 'inSequence' : 'simultaneous';
  const duration = parseHms($('durH').value, $('durM').value, $('durS').value);
  const clickerDuration = $('timerRadio').checked ? (parseHms($('clickH').value, $('clickM').value, $('clickS').value) || 0) : 0;
  return {
    recordKey: $('recordKey').value.trim() || 'F6',
    playbackKey: $('playbackKey').value.trim() || 'F8',
    abortKey: $('abortKey').value.trim() || 'ESC',
    startKey: $('startKeyBox').value.trim() || 'F6',
    stopKey: $('stopKeyBox').value.trim() || 'ESC',
    theme: document.documentElement.dataset.theme === 'light' ? 'Light' : 'Dark',
    duration: duration == null ? 0 : duration,
    loopMode,
    loopCount: Math.max(1, parseInt($('loopCountBox').value || '1', 10) || 1),
    speed: parseFloat($('speedSlider').value || '1') || 1,
    recordMouseMovement: $('recordMouseMovement').checked,
    recordClicksScrolls: $('recordClicksScrolls').checked,
    recordKeyboard: $('recordKeyboard').checked,
    cps: Math.max(1, Math.min(100, parseInt($('cpsBox').value || '10', 10) || 10)),
    turbo: $('turboCheck').checked,
    clickerDuration,
    clickOrder,
    hotkeysEnabled: $('hotkeysEnabled').checked,
  };
}

async function pushSettings() {
  try {
    state.snap = await invoke('update_settings', { patch: currentSettingsPatch() });
    render();
  } catch (e) { showError(e); }
}

function pick(obj, ...keys) {
  for (const k of keys) { if (obj && obj[k] !== undefined) return obj[k]; }
  return undefined;
}
function normSettings(s) {
  s = s || {};
  return {
    recordKey: pick(s,'recordKey','Record') ?? 'F6',
    playbackKey: pick(s,'playbackKey','Playback') ?? 'F8',
    abortKey: pick(s,'abortKey','Abort') ?? 'ESC',
    startKey: pick(s,'startKey','Start') ?? 'F6',
    stopKey: pick(s,'stopKey','Stop') ?? 'ESC',
    theme: pick(s,'theme','Theme') ?? 'Dark',
    duration: Number(pick(s,'duration','Duration') ?? 3600),
    loopMode: pick(s,'loopMode','LoopMode') ?? 'infinite',
    loopCount: Number(pick(s,'loopCount','LoopCount') ?? 1),
    speed: Number(pick(s,'speed','Speed') ?? 1),
    recordMouseMovement: pick(s,'recordMouseMovement','RecordMouseMovement') !== false,
    recordClicksScrolls: pick(s,'recordClicksScrolls','RecordClicksScrolls') !== false,
    recordKeyboard: pick(s,'recordKeyboard','RecordKeyboard') !== false,
    cps: Number(pick(s,'cps','Cps') ?? 10),
    turbo: !!pick(s,'turbo','Turbo'),
    clickerDuration: Number(pick(s,'clickerDuration','ClickerDuration') ?? 0),
    clickOrder: pick(s,'clickOrder','ClickOrder') ?? 'simultaneous',
    targets: pick(s,'targets','Targets') ?? [],
    hotkeysEnabled: pick(s,'hotkeysEnabled','HotkeysEnabled') !== false,
  };
}

function render() {
  const snap = state.snap;
  if (!snap) return;
  try {
  const s = normSettings(snap.settings);
  setTheme(s.theme);

  // mode tabs
  $('macroView').classList.toggle('hidden', snap.mode !== 'macro');
  $('clickView').classList.toggle('hidden', snap.mode !== 'clicker');
  $('macroTab').classList.toggle('active', snap.mode === 'macro');
  $('clickTab').classList.toggle('active', snap.mode === 'clicker');

  // timer/status
  $('timerText').textContent = fmtTime(Math.floor((snap.elapsedMs || 0) / 1000));
  const durSec = snap.durationSec ?? s.duration;
  $('durationText').textContent = fmtDur(durSec);
  $('macroStatus').textContent = snap.status || '●  IDLE / READY';
  $('macroStatus').style.color = snap.phase === 'recording' ? '#ff8f9a' : (snap.phase === 'playing' || snap.phase === 'clicking' ? '#70efae' : '#52d896');
  $('readyBadge').textContent = snap.phase === 'recording' ? '● RECORDING' : (snap.phase === 'playing' ? '● PLAYING' : (snap.phase === 'paused' ? '● PAUSED' : (snap.phase === 'clicking' ? '● CLICKING' : '● READY')));
  $('clickStatusBig').textContent = snap.phase === 'clicking' ? 'RUNNING' : (snap.status.includes('TIME') ? 'TIME UP' : 'READY');
  $('clickIdle').textContent = snap.phase === 'clicking' ? `●  CLICKING · ${Math.floor((snap.elapsedMs||0)/1000)}s` : (snap.status || '●  IDLE / READY');

  // ring
  const elapsedSec = (snap.elapsedMs || 0) / 1000;
  const ratio = durSec > 0 ? elapsedSec / durSec : 0;
  $('ringProgress').setAttribute('d', ringPath(ratio));

  // settings fields (don't fight focused input)
  const ae = document.activeElement;
  const setIfIdle = (id, val) => { const el = $(id); if (el !== ae) el.value = val; };
  const setCheck = (id, val) => { const el = $(id); if (el !== ae) el.checked = !!val; };
  setIfIdle('recordKey', s.recordKey);
  setIfIdle('playbackKey', s.playbackKey);
  setIfIdle('abortKey', s.abortKey);
  setIfIdle('startKeyBox', s.startKey);
  setIfIdle('stopKeyBox', s.stopKey);
  setIfIdle('loopCountBox', String(s.loopCount));
  if ($('speedSlider') !== ae) $('speedSlider').value = String(s.speed);
  $('speedText').textContent = `${Number(s.speed).toFixed(1)}x${Math.abs(s.speed-1) < 0.001 ? ' (Normal)' : ''}`;
  setCheck('recordMouseMovement', s.recordMouseMovement);
  setCheck('recordClicksScrolls', s.recordClicksScrolls);
  setCheck('recordKeyboard', s.recordKeyboard);
  setCheck('hotkeysEnabled', s.hotkeysEnabled);
  const lm = String(s.loopMode).toLowerCase();
  $('loopInf').checked = (lm === 'infinite' || lm === 'onepass');
  $('loopCount').checked = lm === 'count';
  if ($('cpsBox') !== ae) $('cpsBox').value = String(s.cps);
  if ($('cpsSlider') !== ae) $('cpsSlider').value = String(s.cps);
  setCheck('turboCheck', s.turbo);
  $('intervalText').textContent = s.turbo ? 'Interval: 1 ms (turbo)' : `Interval: ${Math.max(1, Math.round(1000/Math.max(1,s.cps)))} ms`;
  $('unlimitedRadio').checked = !s.clickerDuration || s.clickerDuration <= 0;
  $('timerRadio').checked = s.clickerDuration > 0;
  const co = String(s.clickOrder).toLowerCase();
  $('simRadio').checked = co !== 'insequence';
  $('seqRadio').checked = co === 'insequence';

  // duration display fields when not focused
  if (durSec > 0) {
    const h = Math.floor(durSec/3600), m = Math.floor((durSec%3600)/60), sec = durSec%60;
    setIfIdle('durH', String(h).padStart(2,'0'));
    setIfIdle('durM', String(m).padStart(2,'0'));
    setIfIdle('durS', String(sec).padStart(2,'0'));
  }

  // labels
  $('recordKeyLabel').textContent = s.recordKey;
  $('playKeyLabel').textContent = s.playbackKey;
  $('startKeyLabel').textContent = s.startKey;
  $('stopKeyLabel').textContent = s.stopKey;
  $('startHint').textContent = `Press ${s.startKey} to start clicking`;
  $('stopHint').textContent = `Press ${s.stopKey} to stop · move pointer to target after Start`;
  $('recordBadge').textContent = `RECORD: ${s.recordKey}`;
  $('playbackBadge').textContent = `PLAY: ${s.playbackKey}`;
  $('abortBadge').textContent = `${s.abortKey} · ABORT`;

  // keyboard highlights
  const active = new Set((snap.activeKeys || []).map(Number));
  const hotkeys = new Set((snap.hotkeys || []).map((x) => keyVk(String(x))));
  // also mark configured hotkeys
  [s.recordKey,s.playbackKey,s.abortKey,s.startKey,s.stopKey,'F9'].forEach(k => hotkeys.add(keyVk(k)));
  document.querySelectorAll('.keycap').forEach((el) => {
    const vk = Number(el.dataset.vk || 0);
    el.classList.toggle('active', active.has(vk));
    el.classList.toggle('hot', hotkeys.has(vk));
  });

  // mouse highlights
  const mouse = new Set((snap.activeMouse || []).map(Number));
  $('mouseLeft').classList.toggle('mouse-active', mouse.has(1));
  $('mouseRight').classList.toggle('mouse-active', mouse.has(2));
  $('mouseWheel').classList.toggle('mouse-active', mouse.has(6));
  const mid = mouse.has(3);
  $('mouseVisual').querySelector('.mouse-scroll-track').style.background = mid ? '#2f8f5f' : '#0b1420';
  $('mouseSide4').classList.toggle('mouse-active', mouse.has(4));
  $('mouseSide5').classList.toggle('mouse-active', mouse.has(5));

  // target buttons
  const selected = new Set((snap.selectedTargets || []).map(t => `${t.type}:${t.value}`));
  document.querySelectorAll('.target-btn').forEach((btn) => {
    const key = `${btn.dataset.targetType}:${btn.dataset.targetValue}`;
    btn.classList.toggle('active', selected.has(key));
  });
  const labels = (snap.selectedTargets || []).map(t => {
    if (t.type === 'mouse') return ({1:'LEFT CLICK',2:'RIGHT CLICK',3:'MIDDLE CLICK',4:'M4 SIDE',5:'M5 SIDE',6:'SCROLL UP'})[t.value] || `MOUSE ${t.value}`;
    return keyLabel(t.value);
  });
  $('selectedSummary').textContent = `Selected: ${labels.length ? labels.join(', ') : 'none'}`;

  renderHistory(snap.history || []);
  } catch (e) { console.error('render failed', e, snap); }
}

function keyLabel(vk) {
  if (vk >= 65 && vk <= 90) return String.fromCharCode(vk);
  if (vk >= 48 && vk <= 57) return String.fromCharCode(vk);
  if (vk >= 0x70 && vk <= 0x87) return `F${vk - 0x70 + 1}`;
  const map = {27:'ESC',32:'SPACE',13:'ENTER',9:'TAB',8:'BACKSPACE',46:'DEL',37:'LEFT',38:'UP',39:'RIGHT',40:'DOWN',16:'SHIFT',17:'CTRL',18:'ALT',91:'WIN'};
  return map[vk] || `VK${vk}`;
}

function renderHistory(items) {
  const root = $('historyList');
  root.innerHTML = '';
  if (!items.length) {
    const empty = document.createElement('div');
    empty.className = 'muted small';
    empty.textContent = 'No saved macros yet. Use Save Current to add one.';
    root.appendChild(empty);
    return;
  }
  for (const item of items) {
    const row = document.createElement('div');
    row.className = 'history-row';
    const name = document.createElement('div');
    name.innerHTML = `<div class="history-name"></div><div class="history-meta"></div>`;
    name.querySelector('.history-name').textContent = item.name;
    name.querySelector('.history-meta').textContent = `${item.inputCount} inputs · ${item.duration}s`;
    const run = button('▶ Run', 'btn small');
    run.onclick = async () => { try { await pushSettings(); state.snap = await invoke('start_playback', { path: item.path }); render(); } catch(e){ showError(e); } };
    const rename = button('Rename', 'btn small');
    rename.onclick = async () => {
      const next = prompt('Rename macro:', item.name);
      if (!next) return;
      try { await invoke('rename_macro', { path: item.path, name: next }); await refresh(); } catch(e){ showError(e); }
    };
    const del = button('Delete', 'btn small');
    del.onclick = async () => {
      if (!confirm(`Delete "${item.name}"?`)) return;
      try { await invoke('delete_macro', { path: item.path }); await refresh(); } catch(e){ showError(e); }
    };
    const meta = document.createElement('div');
    meta.className = 'history-meta';
    meta.textContent = item.path.split('/').pop() || '';
    row.append(name, meta, run, rename, del);
    root.appendChild(row);
  }
}

function button(text, cls) {
  const b = document.createElement('button');
  b.className = cls;
  b.textContent = text;
  return b;
}

async function refresh() {
  try {
    state.snap = await invoke('snapshot');
    render();
  } catch (e) { console.error('refresh failed', e); }
}

async function bind() {
  $('macroTab').onclick = async () => { state.snap = await invoke('set_mode', { mode: 'macro' }); render(); };
  $('clickTab').onclick = async () => { state.snap = await invoke('set_mode', { mode: 'clicker' }); render(); };

  $('themeBtn').onclick = async () => {
    const next = document.documentElement.dataset.theme === 'light' ? 'Dark' : 'Light';
    setTheme(next);
    await pushSettings();
  };

  $('resetBtn').onclick = async () => {
    if (!confirm('Reset settings to defaults? Saved macro history is kept.')) return;
    state.snap = await invoke('reset_settings');
    render();
  };

  $('minBtn').onclick = () => window.__TAURI__.window.getCurrentWindow().minimize();
  $('closeBtn').onclick = async () => { try { await invoke('quit_app'); } catch { window.close(); } };

  $('noLimitBtn').onclick = async () => { $('durH').value='00'; $('durM').value='00'; $('durS').value='00'; await pushSettings(); };
  $('setDurationBtn').onclick = pushSettings;
  $('timerResetBtn').onclick = async () => { await refresh(); };

  $('recordBtn').onclick = async () => {
    await pushSettings();
    const snap = state.snap;
    state.snap = snap.phase === 'recording' ? await invoke('stop_recording') : await invoke('start_recording');
    render();
  };
  $('playBtn').onclick = async () => {
    await pushSettings();
    const snap = state.snap;
    state.snap = (snap.phase === 'playing' || snap.phase === 'paused') ? await invoke('stop_action') : await invoke('start_playback', { path: null });
    render();
  };
  $('pauseBtn').onclick = async () => { state.snap = await invoke('toggle_pause'); render(); };
  $('forceBtn').onclick = async () => { state.snap = await invoke('stop_action'); render(); };

  $('saveMacroBtn').onclick = async () => {
    const name = prompt('Macro name:', `Macro ${new Date().toLocaleString()}`);
    if (name === null) return;
    try {
      await invoke('save_macro', { name });
      await refresh();
      $('macroStatus').textContent = '●  SAVED';
    } catch (e) { showError(e); }
  };

  // clicker
  $('startClickBtn').onclick = async () => { await pushSettings(); state.snap = await invoke('start_clicker'); render(); };
  $('stopClickBtn').onclick = async () => { state.snap = await invoke('stop_action'); render(); };
  $('cpsDown').onclick = async () => { $('cpsBox').value = String(Math.max(1, (parseInt($('cpsBox').value||'10',10)||10)-1)); $('cpsSlider').value=$('cpsBox').value; await pushSettings(); };
  $('cpsUp').onclick = async () => { $('cpsBox').value = String(Math.min(100, (parseInt($('cpsBox').value||'10',10)||10)+1)); $('cpsSlider').value=$('cpsBox').value; await pushSettings(); };
  $('cpsSlider').oninput = () => { $('cpsBox').value = $('cpsSlider').value; $('intervalText').textContent = $('turboCheck').checked ? 'Interval: 1 ms (turbo)' : `Interval: ${Math.max(1, Math.round(1000/Math.max(1,parseInt($('cpsSlider').value,10))))} ms`; };
  $('cpsSlider').onchange = pushSettings;
  $('cpsBox').onchange = async () => { $('cpsSlider').value = $('cpsBox').value; await pushSettings(); };
  $('speedSlider').oninput = () => { $('speedText').textContent = `${Number($('speedSlider').value).toFixed(1)}x${Math.abs(Number($('speedSlider').value)-1)<0.001?' (Normal)':''}`; };
  $('speedSlider').onchange = pushSettings;

  // settings changes
  for (const id of ['recordKey','playbackKey','abortKey','startKeyBox','stopKeyBox','loopCountBox','recordMouseMovement','recordClicksScrolls','recordKeyboard','loopInf','loopCount','turboCheck','unlimitedRadio','timerRadio','simRadio','seqRadio','clickH','clickM','clickS','hotkeysEnabled']) {
    const el = $(id);
    el.addEventListener('change', pushSettings);
  }

  // mouse target buttons
  document.querySelectorAll('[data-target-type="mouse"]').forEach((btn) => {
    btn.addEventListener('click', () => toggleTarget('mouse', Number(btn.dataset.targetValue)));
  });
}

async function main() {
  renderKeyboard();
  renderSpamKeys();
  await bind();
  await refresh();
  // Push snapshots immediately on state changes; light poll keeps the timer smooth.
  try {
    await window.__TAURI__.event.listen('state-changed', (event) => {
      if (event.payload) { state.snap = event.payload; render(); }
    });
  } catch (e) { console.error('state event listen failed', e); }
  state.poll = setInterval(refresh, 500);
  try {
    const info = await invoke('app_info');
    $('backendText').textContent = `IN: ${info.captureBackend} · OUT: ${info.backend} · ${info.sessionType} · ${info.configDir}`;
    $('versionText').textContent = `v${info.version}`;
  } catch (e) {
    $('backendText').textContent = 'Backend info unavailable';
  }
  try {
    const diag = await invoke('backend_diagnostics');
    const notice = $('setupNotice');
    if (diag.hint) {
      notice.textContent = `Setup: ${diag.hint} (evdev: ${diag.evdevDevices}, uinput: ${diag.uinputWritable ? 'ready' : 'blocked'}, X11: ${diag.x11Display ? 'yes' : 'no'})`;
      notice.classList.remove('hidden');
    } else {
      notice.classList.add('hidden');
    }
  } catch (e) { console.error('diagnostics failed', e); }
}

document.addEventListener('DOMContentLoaded', main);
