import { invoke } from '@tauri-apps/api/core';
export interface Task { id: string; title: string; archived: boolean }
export interface State { active_task_id: string | null; active_started_at: string | null; tasks: Task[] }
export interface Row { task_id: string; title: string; duration_ms: number }
export interface DayBill { date: string; rows: Row[]; total_ms: number; target_minutes: number }
export const api = {
 state: () => invoke<State>('get_state'),
 create: (title: string) => invoke<Task>('create_task', { title }),
 start: (taskId: string) => invoke<void>('start_task', { taskId }),
 pause: () => invoke<void>('pause_task'),
 day: (date: string) => invoke<DayBill>('get_day_bill', { date }),
 schedule: () => invoke<number[]>('get_schedule'),
 setSchedule: (minutes: number[]) => invoke<void>('set_schedule', { minutes }),
 exportDay: (date: string) => invoke<string>('export_day_csv', { date }),
 showMain: () => invoke<void>('show_main'),
 showFloating: () => invoke<void>('show_floating'),
};
