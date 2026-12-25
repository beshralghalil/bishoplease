import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vitest/config';

// Set by `tauri android dev` so a phone can reach this computer.
const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    // Not `localhost`: some VPNs swallow IPv6, and the window then stays white for minutes.
    host: host ?? '127.0.0.1',
    watch: { ignored: ['**/src-tauri/**', '**/crates/**', '**/target/**'] },
  },
  // Without `css`, imported styles are empty in tests.
  test: { include: ['src/**/*.test.ts'], css: true },
});
