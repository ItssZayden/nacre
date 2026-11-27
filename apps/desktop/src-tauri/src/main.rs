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

/// Ajoute la WebView de l'interface dans la fenêtre, sur toute sa surface.
fn attach_webview(window: &tauri::Window, background: tauri::window::Color) -> tauri::Result<()> {
    let webview =
        tauri::webview::WebviewBuilder::new("main", tauri::WebviewUrl::App("index.html".into()))
            .background_color(background)
            .auto_resize();
    let size = window.inner_size()?;
    window.add_child(webview, tauri::PhysicalPosition::new(0, 0), size)?;
    Ok(())
}

fn main() {
    // `let _ =` : on ignore volontairement le résultat. `set` échoue seulement
    // si la valeur existe déjà, ce qui est impossible au début de `main`.
    let _ = STARTED_AT.set(Instant::now());

    tauri::Builder::default()
        // Démarrage en deux temps (voir docs/mesures/demarrage.md) :
        // 1. une fenêtre native vide, avec la couleur de fond du thème, visible
        //    en quelques millisecondes ;
        // 2. la WebView (≈ 0,5 à 1 s à créer) est ajoutée ensuite, une fois la
        //    boucle d'événements lancée, pour que la fenêtre ait le temps
        //    de se peindre.
        .setup(|app| {
            mark("setup");
            let window = tauri::window::WindowBuilder::new(app, "main")
                .title("Nacre")
                .inner_size(1200.0, 800.0)
                .min_inner_size(600.0, 400.0)
                .build()?;
            let background = match window.theme() {
                Ok(tauri::Theme::Light) => tauri::window::Color(0xfa, 0xfa, 0xf8, 0xff),
                _ => tauri::window::Color(0x1e, 0x1e, 0x22, 0xff),
            };
            window.set_background_color(Some(background))?;
            mark("window_visible");

            // `move` : la fermeture prend possession de `window` (ownership),
            // car elle s'exécutera plus tard, après la fin de `setup`.
            app.handle().run_on_main_thread(move || {
                mark("webview_start");
                if let Err(err) = attach_webview(&window, background) {
                    eprintln!("échec de création de la WebView : {err}");
                    std::process::exit(1);
                }
                mark("webview_built");
            })?;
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
