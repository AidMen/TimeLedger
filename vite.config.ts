import { defineConfig } from 'vite';
export default defineConfig({ base: './', server: { port: 1420, strictPort: true }, test: { environment: 'node' } });
