import { defineConfig } from 'vite';

export default defineConfig({
  // Relative URLs keep the built demo working below a nested static path.
  base: './',
  build: {
    assetsInlineLimit: 0,
    sourcemap: false,
  },
  worker: {
    format: 'es',
  },
});
