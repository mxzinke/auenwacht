import { defineConfig } from 'vite'

export default defineConfig({
  base: './',
  server: { port: 5173, strictPort: true, watch: { ignored: ['**/.local/**', '**/target/**', '**/src-tauri/**'] } },
  build: {
    target: 'es2022',
    // Keep the large, rarely changed renderer separate from the game code.
    rolldownOptions: {
      output: {
        codeSplitting: { groups: [{ name: 'three', test: /node_modules[\\/]three[\\/]/ }] },
      },
    },
    chunkSizeWarningLimit: 600,
  },
})
