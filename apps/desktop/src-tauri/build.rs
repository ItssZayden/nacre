//! Script exécuté avant la compilation : Tauri y prépare la config,
//! les icônes et les permissions (capabilities).

fn main() {
    tauri_build::build();
}
