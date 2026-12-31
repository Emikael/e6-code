import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react()],
  // `tauri.conf.json` names this port, so another one would open an empty window.
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  // The WebKit of macOS 26, the minimum version.
  build: { target: "safari26" },
});
