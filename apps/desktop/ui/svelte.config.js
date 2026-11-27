import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

// Permet d'écrire du TypeScript dans les fichiers .svelte.
export default {
  preprocess: vitePreprocess(),
};
