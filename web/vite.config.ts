import { defineConfig } from 'vite';
import { wasmNoticesPlugin } from './scripts/wasm-notices.ts';

export default defineConfig({
  // Relative URLs keep the built demo working below a nested static path.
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
