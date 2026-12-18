export type Kind = 'start' | 'pause' | 'switch' | 'idle' | 'locked' | 'active' | 'gap' | 'classification';
export interface Task { id: string; title: string; archived: boolean }
export interface Event { id: string; kind: Kind; at: number; taskId?: string; detail?: string }
export interface Segment { id: string; taskId: string; start: number; end: number; status: 'work' | 'excluded' | 'uncertain'; reason?: string }
export interface Interruption { id: string; start: number; end: number; reason: string; resolved: boolean }
export interface Ledger { version: 1; tasks: Task[]; events: Event[]; segments: Segment[]; interruptions: Interruption[]; activeTaskId: string | null; activeSince: number | null; schedule: number[]; updatedAt: number }
export const fresh = (): Ledger => ({ version: 1, tasks: [], events: [], segments: [], interruptions: [], activeTaskId: null, activeSince: null, schedule: [480,480,480,480,480,0,0], updatedAt: Date.now() });
export const id = () => crypto.randomUUID();
export function closeActive(db: Ledger, at: number, status: Segment['status'] = 'work', reason?: string) {
  if (db.activeTaskId && db.activeSince !== null && at > db.activeSince) db.segments.push({ id: id(), taskId: db.activeTaskId, start: db.activeSince, end: at, status, reason });
  db.activeSince = null; db.activeTaskId = null;
}
export function startTask(db: Ledger, taskId: string, at: number) {
  if (!db.tasks.some(t => t.id === taskId && !t.archived)) throw Error('Task unavailable');
  if (db.activeTaskId === taskId) return;
  const wasActive = !!db.activeTaskId;
  closeActive(db, at); db.activeTaskId = taskId; db.activeSince = at;
  db.events.push({ id: id(), kind: wasActive ? 'switch' : 'start', at, taskId });
}
export function pause(db: Ledger, at: number) { if (!db.activeTaskId) return; closeActive(db, at); db.events.push({ id: id(), kind: 'pause', at }); }
export function interrupt(db: Ledger, at: number, reason: string) {
  if (!db.activeTaskId || db.activeSince === null) return;
  const since = db.activeSince;
  if (at <= since) return;
  closeActive(db, at, 'uncertain', reason);
  db.interruptions.push({ id: id(), start: since, end: at, reason, resolved: false });
  db.events.push({ id: id(), kind: reason === 'gap' ? 'gap' : reason === 'locked' ? 'locked' : 'idle', at, detail: reason });
}
export function classify(db: Ledger, interruptionId: string, include: boolean) {
  const item = db.interruptions.find(i => i.id === interruptionId);
  if (!item || item.resolved) return;
  for (const segment of db.segments) if (segment.status === 'uncertain' && segment.start === item.start && segment.end === item.end) segment.status = include ? 'work' : 'excluded';
  item.resolved = true; db.events.push({ id: id(), kind: 'classification', at: Date.now(), detail: `${interruptionId}:${include ? 'work' : 'excluded'}` });
}
export function dayTotal(db: Ledger, date: string, now = Date.now()) {
  const from = new Date(`${date}T00:00:00`).getTime(); const to = new Date(`${date}T00:00:00`); to.setDate(to.getDate() + 1); const until = to.getTime();
  const rows = new Map<string, number>();
  const segments = [...db.segments]; if (db.activeTaskId && db.activeSince !== null) segments.push({ id: 'live', taskId: db.activeTaskId, start: db.activeSince, end: now, status: 'work' });
  for (const s of segments) { if (s.status !== 'work') continue; const ms = Math.max(0, Math.min(s.end, until) - Math.max(s.start, from)); if (ms) rows.set(s.taskId, (rows.get(s.taskId) ?? 0) + ms); }
  return rows;
}
