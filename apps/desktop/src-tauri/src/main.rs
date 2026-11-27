//! Point d'entrée de l'application de bureau Nacre.
//!
//! Pour l'instant (tâche 1.0.3), l'app affiche une coquille vide et sait
//! mesurer son propre temps de démarrage. Voir `docs/mesures/demarrage.md`.

// En release sous Windows, pas de fenêtre de console noire derrière l'app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::OnceLock;
use std::time::Instant;

/// Instant du début de `main`, fixé une seule fois.
///
/// `OnceLock` : une variable globale qu'on remplit une fois, de façon sûre
/// même si plusieurs fils d'exécution la lisent (Rust interdit les globales
/// modifiables « nues », car elles causent des bugs difficiles).
static STARTED_AT: OnceLock<Instant> = OnceLock::new();

/// Variable d'environnement qui active le mode mesure.
const BENCH_ENV: &str = "NACRE_BENCH_STARTUP";

fn bench_enabled() -> bool {
    std::env::var_os(BENCH_ENV).is_some()
}

/// En mode mesure, écrit une étape du démarrage : `NACRE_MARK <nom>=<ms>`.
fn mark(step: &str) {
    if let (true, Some(start)) = (bench_enabled(), STARTED_AT.get()) {
        println!(
            "NACRE_MARK {step}={:.1}",
            start.elapsed().as_secs_f64() * 1000.0
        );
    }
}

/// Appelée par l'interface quand ses pixels sont à l'écran.
///
/// En mode mesure : écrit le temps écoulé depuis `main` sur la sortie
/// standard, puis quitte. Sinon : ne fait rien.
// `#[tauri::command]` génère le code qui rend cette fonction appelable
// depuis le JavaScript avec `invoke("startup_ready")`.
#[tauri::command]
fn startup_ready(app: tauri::AppHandle) {
    if !bench_enabled() {
        return;
    }
    if let Some(start) = STARTED_AT.get() {
        println!(
            "NACRE_READY_MS={:.1}",
            start.elapsed().as_secs_f64() * 1000.0
        );
    }
    app.exit(0);
}

fn main() {
    // `let _ =` : on ignore volontairement le résultat. `set` échoue seulement
    // si la valeur existe déjà, ce qui est impossible au début de `main`.
    let _ = STARTED_AT.set(Instant::now());

    tauri::Builder::default()
        // Étapes intermédiaires : fenêtre créée, puis chargement de la page.
        .setup(|_app| {
            mark("setup");
            Ok(())
        })
        .on_page_load(|_webview, payload| match payload.event() {
            tauri::webview::PageLoadEvent::Started => mark("page_started"),
            tauri::webview::PageLoadEvent::Finished => mark("page_finished"),
        })
        .invoke_handler(tauri::generate_handler![startup_ready])
        .run(tauri::generate_context!())
        // `expect` est accepté ici : sans fenêtre, l'app ne peut rien faire
        // d'utile, et le message aide à comprendre la cause.
        .expect("impossible de démarrer l'application Tauri");
}
