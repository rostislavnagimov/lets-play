import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
  plugins: [svelte()],
  build: {
    outDir: '../templates',
    emptyOutDir: false,
    lib: {
      entry: 'src/main.js',
      name: 'Islands',
      fileName: () => 'islands.js',
      formats: ['iife'],
    },
    rollupOptions: {
      output: {
        assetFileNames: 'islands.css',
      },
    },
  },
});