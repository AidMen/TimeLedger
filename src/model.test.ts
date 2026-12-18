import { describe, it, expect } from 'vitest';
import { fresh, startTask, pause, dayTotal, interrupt, classify } from './model';
describe('ledger transitions', () => {
 it('switches without overlapping segments', () => { const d=fresh(); d.tasks=[{id:'a',title:'A',archived:false},{id:'b',title:'B',archived:false}]; startTask(d,'a',100); startTask(d,'b',200); pause(d,300); expect(d.segments.map(s=>[s.start,s.end])).toEqual([[100,200],[200,300]]); });
 it('excludes uncertainty until classified', () => { const d=fresh(); d.tasks=[{id:'a',title:'A',archived:false}]; const date='2026-12-17'; const t=new Date(`${date}T09:00:00`).getTime(); startTask(d,'a',t); interrupt(d,t+60000,'gap'); expect(dayTotal(d,date).get('a')).toBeUndefined(); classify(d,d.interruptions[0].id,true); expect(dayTotal(d,date).get('a')).toBe(60000); });
});
