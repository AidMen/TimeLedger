import './style.css';
import { api, type State } from './api';
import { duration, stopwatch } from './format';
const root = document.querySelector<HTMLDivElement>('#app')!;
const floating = new URLSearchParams(location.search).has('floating');
let state: State = { active_task_id: null, active_started_at: null, tasks: [] };
let error = '';
let date = new Date().toLocaleDateString('en-CA');
function el<K extends keyof HTMLElementTagNameMap>(tag: K, text?: string): HTMLElementTagNameMap[K] { const x = document.createElement(tag); if (text !== undefined) x.textContent = text; return x; }
function button(label: string, action: () => void | Promise<void>, className = '') { const b = el('button', label); b.className = className; b.addEventListener('click', () => { Promise.resolve(action()).catch(showError); }); return b; }
function showError(e: unknown) { error = String(e); const target = document.querySelector('#message'); if (target) target.textContent = error; }
async function refresh() { state = await api.state(); render(); }
function current() { return state.tasks.find(t => t.id === state.active_task_id); }
async function switchTask() {
 const names = state.tasks.filter(t => !t.archived).map(t => t.title);
 const chosen = prompt(`Switch task: enter an existing title or a new title.\n\n${names.join('\n')}`);
 if (!chosen?.trim()) return;
 const existing = state.tasks.find(t => t.title.toLocaleLowerCase() === chosen.trim().toLocaleLowerCase() && !t.archived);
 const task = existing ?? await api.create(chosen.trim());
 await api.start(task.id); await refresh();
}
function timerPanel() {
 const box = el('section'); box.className = 'timer-card';
 const label = el('div', current()?.title ?? 'No task running'); label.className = 'task-label'; box.append(label);
 const clock = el('div', '00:00:00'); clock.className = 'clock'; clock.id = 'clock'; box.append(clock);
 const actions = el('div'); actions.className = 'actions';
 actions.append(button('⇄ Switch', switchTask, 'primary'));
 if (state.active_task_id) actions.append(button('Ⅱ Pause', async () => { await api.pause(); await refresh(); }));
 if (floating) actions.append(button('Open main', () => api.showMain()));
 else actions.append(button('Floating timer', () => api.showFloating()));
 box.append(actions); return box;
}
function tick() { const clock = document.querySelector('#clock'); if (!clock) return; const started = state.active_started_at ? Date.parse(state.active_started_at) : NaN; clock.textContent = Number.isFinite(started) ? stopwatch(Date.now() - started) : '00:00:00'; }
async function renderBill(container: HTMLElement) {
 try {
  const bill = await api.day(date);
  const heading = el('h2', `Daily bill · ${bill.date}`); container.append(heading);
  const summary = el('p', `Recorded ${duration(bill.total_ms)} · Target ${duration(bill.target_minutes * 60000)} · Difference ${duration(Math.abs(bill.total_ms - bill.target_minutes * 60000))} ${bill.total_ms >= bill.target_minutes * 60000 ? 'over' : 'under'}`); container.append(summary);
  const table = el('table'); const head = el('tr'); ['Task','Time'].forEach(s => head.append(el('th',s))); table.append(head);
  for (const row of bill.rows) { const tr = el('tr'); tr.append(el('td',row.title),el('td',duration(row.duration_ms))); table.append(tr); } container.append(table);
  container.append(button('Export CSV', async () => { const csv = await api.exportDay(date); const blob = new Blob([csv], {type:'text/csv;charset=utf-8'}); const url=URL.createObjectURL(blob); const a=el('a'); a.href=url; a.download=`timeledger-${date}.csv`; a.click(); setTimeout(()=>URL.revokeObjectURL(url),1000); }));
 } catch(e) { showError(e); }
}
async function renderSchedule(container: HTMLElement) {
 const minutes = await api.schedule(); const box=el('section'); box.append(el('h2','Expected working hours'));
 const fields: HTMLInputElement[]=[];
 ['Monday','Tuesday','Wednesday','Thursday','Friday','Saturday','Sunday'].forEach((day,i)=>{ const label=el('label',day); const input=el('input'); input.type='number'; input.min='0'; input.max='1440'; input.step='15'; input.value=String(minutes[i]); input.setAttribute('aria-label',`${day} expected minutes`); label.append(input); fields.push(input); box.append(label); });
 box.append(button('Save schedule', async()=>{const values=fields.map(f=>Number(f.value)); if(values.some(n=>!Number.isInteger(n)||n<0||n>1440)) throw Error('Expected minutes must be between 0 and 1440'); await api.setSchedule(values); await refresh();},'primary')); container.append(box);
}
function render() {
 root.replaceChildren(); const shell=el('main'); shell.className=floating?'floating':'main';
 if (!floating) { shell.append(el('h1','TimeLedger'),el('p','Local work tracking')); }
 shell.append(timerPanel());
 if (!floating) {
  const entry=el('section'); entry.append(el('h2','Tasks')); const input=el('input'); input.placeholder='New task title'; input.setAttribute('aria-label','New task title'); entry.append(input,button('Add task',async()=>{if(!input.value.trim())return;await api.create(input.value.trim());await refresh();}));
  const list=el('div'); list.className='task-list'; for(const t of state.tasks.filter(t=>!t.archived)) list.append(button(`${t.title} ${state.active_task_id===t.id?'●':''}`,async()=>{await api.start(t.id);await refresh();})); entry.append(list); shell.append(entry);
  const bill=el('section'); const picker=el('input'); picker.type='date'; picker.value=date; picker.setAttribute('aria-label','Bill date'); picker.addEventListener('change',()=>{date=picker.value;refresh().catch(showError);}); bill.append(picker); shell.append(bill); renderBill(bill).catch(showError);
  const schedule=el('section'); shell.append(schedule); renderSchedule(schedule).catch(showError);
 }
 const message=el('p',error); message.id='message'; message.setAttribute('role','alert'); shell.append(message); root.append(shell); tick();
}
refresh().catch(showError); setInterval(tick, 500);
