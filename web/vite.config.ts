import { defineConfig } from 'vite';
import { wasmNoticesPlugin } from './scripts/wasm-notices.ts';

export default defineConfig({
  // Support deployment under a nested static path.
  base: './',
  build: {
    assetsInlineLimit: 0,
    sourcemap: false,
    license: { fileName: 'THIRD-PARTY-NOTICES-npm.md' },
  },
  plugins: [wasmNoticesPlugin()],
  worker: {
    format: 'es',
  },
});
