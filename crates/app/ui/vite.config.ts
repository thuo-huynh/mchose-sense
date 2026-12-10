/// <reference types="vitest/config" />
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

// The Tauri window loads the built files; `npm run dev` serves them for a browser preview.
export default defineConfig({
  plugins: [react(), tailwindcss()],
  // The mouse photo lives beside the Rust crate: served as /<file>.png.
  publicDir: "../assets",
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build: { target: "es2022", outDir: "dist", emptyOutDir: true, chunkSizeWarningLimit: 800 },
  test: { globals: true, environment: "jsdom", setupFiles: ["./src/test-setup.ts"], css: false },
});
