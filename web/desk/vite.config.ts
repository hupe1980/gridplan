import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

// The build is committed and compiled into gridpland, so its files have fixed names.
export default defineConfig({
  plugins: [react(), tailwindcss()],
  server: { host: "127.0.0.1", proxy: { "/api": { target: "http://127.0.0.1:8090", changeOrigin: true } } },
  build: {
    modulePreload: false,
    assetsInlineLimit: 0,
    rolldownOptions: { output: { entryFileNames: "assets/desk.js", assetFileNames: "assets/desk[extname]" } },
  },
});
