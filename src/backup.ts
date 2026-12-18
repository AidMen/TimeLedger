import type { Ledger } from './model';
interface Writable { write(data: string): Promise<void>; close(): Promise<void> }
interface FileHandle { createWritable(): Promise<Writable> }
interface DirectoryHandle { getFileHandle(name: string, options: { create: boolean }): Promise<FileHandle>; requestPermission(options: { mode: 'readwrite' }): Promise<PermissionState> }
interface PickerWindow extends Window { showDirectoryPicker?: () => Promise<DirectoryHandle> }
let directory: DirectoryHandle | null = null;
export async function chooseDirectory() { const picker = (window as PickerWindow).showDirectoryPicker; if (!picker) throw Error('Directory backup requires Chromium File System Access support'); directory = await picker(); }
export async function backup(db: Ledger) { if (!directory) throw Error('Select a backup directory first'); if (await directory.requestPermission({ mode: 'readwrite' }) !== 'granted') throw Error('Backup directory permission denied'); const stamp = new Date().toISOString().slice(0, 10); const handle = await directory.getFileHandle(`timeledger-${stamp}.json`, { create: true }); const stream = await handle.createWritable(); await stream.write(JSON.stringify(db, null, 2)); await stream.close(); }
export function hasDirectory() { return directory !== null; }
export function download(db: Ledger) { const blob = new Blob([JSON.stringify(db, null, 2)], { type: 'application/json' }); const url = URL.createObjectURL(blob); const a = document.createElement('a'); a.href = url; a.download = `timeledger-${new Date().toISOString().slice(0,10)}.json`; a.click(); setTimeout(() => URL.revokeObjectURL(url), 1000); }
