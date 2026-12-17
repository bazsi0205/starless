import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// @ts-expect-error a @types/node nincs telepítve a launcherben
import process from "node:process";

const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [react()],

  // Tauri-specifikus beállítások:
  // 1. ne takarja el a Vite a Rust hibákat,
  // 2. fix port, hogy a Tauri devUrl működjön,
  // 3. a `src-tauri` mappa figyelésének kihagyása.
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
}));
