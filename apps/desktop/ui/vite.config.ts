import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

// Config Vite pour Tauri : port fixe (Tauri s'y connecte en mode dev) et
// sortie ciblant les WebView récentes (pas de code de compatibilité inutile).
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
  },
  build: {
    target: "es2022",
    // Les rapports de taille aident à tenir le budget du bundle de démarrage.
    reportCompressedSize: true,
  },
});
