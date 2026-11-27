import { mount } from "svelte";
import { invoke } from "@tauri-apps/api/core";
import App from "./App.svelte";
import "./app.css";

const target = document.getElementById("app");
if (!target) throw new Error("élément #app introuvable dans index.html");

mount(App, { target });

// Signale au Rust que l'interface est réellement affichée.
// Deux `requestAnimationFrame` : le premier arrive avant la peinture, le
// second juste après. On mesure donc « pixels à l'écran », pas « JS chargé ».
requestAnimationFrame(() => {
  requestAnimationFrame(() => {
    void invoke("startup_ready");
  });
});
