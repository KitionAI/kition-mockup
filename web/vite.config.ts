import { fileURLToPath } from 'node:url'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

// The kit package is served from wherever a host puts it, so every asset path is relative.
export default defineConfig({
  base: './',
  plugins: [react()],
  resolve: {
    // @kition/base may be linked from a kition-base checkout (KITION_LINK=1); one React for the page.
    dedupe: ['react', 'react-dom'],
  },
  optimizeDeps: {
    exclude: ['@kition/base'],
    // @kition/base's editor reaches a CommonJS shim (through Tessera's UI library); excluded above,
    // it is not scanned, so the shim is named here to be converted for the browser.
    include: ['@kition/base > use-sync-external-store/shim'],
  },
  worker: { format: 'es' },
  server: {
    port: 5196,
    // The kition-base and kition-tessera checkouts KITION_LINK=1 links.
    fs: { allow: [fileURLToPath(new URL('..', import.meta.url)), fileURLToPath(new URL('../../kition-base', import.meta.url)), fileURLToPath(new URL('../../kition-tessera', import.meta.url))] },
  },
  build: {
    outDir: 'dist',
    rollupOptions: { input: { index: fileURLToPath(new URL('index.html', import.meta.url)), dev: fileURLToPath(new URL('dev.html', import.meta.url)) } },
  },
})
