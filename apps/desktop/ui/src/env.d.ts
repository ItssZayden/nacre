// Dit à TypeScript qu'un import `./X.svelte` renvoie un composant Svelte.
declare module "*.svelte" {
  import type { Component } from "svelte";
  const component: Component;
  export default component;
}
