import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  // Fixed, because src-tauri/tauri.conf.json points at it.
  server: { port: 5183, strictPort: true, host: '127.0.0.1', watch: { ignored: ['**/src-tauri/**'] } },
  build: { target: 'safari16.4' },
  // A test reads app.css to check it against the theme copies.
  test: { css: { include: [/app\.css/] } },
});
