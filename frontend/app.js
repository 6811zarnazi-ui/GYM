const invoke = window.__TAURI__.core.invoke;
const $ = (id) => document.getElementById(id);
const form = $('workout-form');

function escapeHtml(value) {
  return String(value).replace(/[&<>"']/g, (c) => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
}
function formatDate(value) {
  const [y,m,d] = value.split('-').map(Number);
  return new Intl.DateTimeFormat('id-ID',{day:'numeric',month:'short',year:'numeric'}).format(new Date(y,m-1,d));
}
function render(data) {
  $('sessions').textContent = data.total_sessions;
  $('entries').textContent = data.total_entries;
  $('volume').textContent = Math.round(data.total_volume).toLocaleString('id-ID') + ' kg';
  $('history-count').textContent = data.workouts.length + ' item';
  const list = $('history-list');
  if (!data.workouts.length) {
    list.innerHTML = '<div class="empty">Belum ada latihan.<br>Mulai dengan mencatat sesi pertamamu.</div>';
    return;
  }
  list.innerHTML = data.workouts.map((w,i) => `
    <article class="workout">
      <div class="workout-main">
        <div class="date">${formatDate(w.date)}</div>
        <h3>${escapeHtml(w.exercise)}</h3>
        <div class="meta">${w.sets} set × ${w.reps} rep × ${Number(w.weight_kg).toLocaleString('id-ID')} kg · Volume ${Math.round(w.sets*w.reps*w.weight_kg).toLocaleString('id-ID')} kg</div>
        ${w.notes ? `<div class="notes">${escapeHtml(w.notes)}</div>` : ''}
      </div>
      <button class="delete" data-index="${i}" title="Hapus latihan" aria-label="Hapus latihan">×</button>
    </article>`).join('');
  list.querySelectorAll('.delete').forEach(button => button.addEventListener('click', async () => {
    if (!confirm('Hapus catatan latihan ini?')) return;
    try { render(await invoke('delete_workout',{index:Number(button.dataset.index)})); }
    catch (error) { showStatus(String(error), true); }
  }));
}
function showStatus(message, error=false) {
  $('status').textContent = message;
  $('status').style.color = error ? 'var(--red)' : 'var(--green)';
}
async function refresh() {
  try { render(await invoke('get_dashboard')); }
  catch (error) { showStatus('Gagal memuat data: ' + error, true); }
}
form.addEventListener('submit', async (event) => {
  event.preventDefault();
  const save = $('save');
  save.disabled = true;
  showStatus('Menyimpan latihan…');
  try {
    const data = await invoke('add_workout', {
      exercise: $('exercise').value,
      sets: Number($('sets').value),
      reps: Number($('reps').value),
      weightKg: Number($('weight').value),
      notes: $('notes').value
    });
    render(data);
    form.reset();
    showStatus('Latihan berhasil disimpan.');
  } catch (error) { showStatus(String(error), true); }
  finally { save.disabled = false; }
});
refresh();