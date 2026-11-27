//! Types métier de Nacre.
//!
//! Cette crate ne fait **aucune** entrée/sortie (pas de disque, pas de réseau).
//! Elle contient seulement des types et des règles. Résultat : elle est rapide
//! à compiler, facile à tester, et toutes les autres crates peuvent en dépendre.

// `mod` déclare un module (un fichier `vault_path.rs` à côté de celui-ci).
// `pub use` ré-exporte ses types : on écrit `nacre_core::VaultPath`
// au lieu de `nacre_core::vault_path::VaultPath`.
mod vault_path;

pub use vault_path::{VaultPath, VaultPathError};
