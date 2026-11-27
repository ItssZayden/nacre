//! Chemin d'un fichier **à l'intérieur** d'un coffre.
//!
//! Pourquoi un type dédié plutôt qu'une simple `String` ?
//! Parce qu'un chemin venant de l'extérieur (lien dans une note, archive
//! d'import, interface) peut être piégé : `../../.bashrc`, `C:\Windows`…
//! Un `VaultPath` est validé **une seule fois**, à sa création. Ensuite,
//! le compilateur garantit que tout code qui reçoit un `VaultPath` reçoit un
//! chemin sûr. C'est le principe « parse, don't validate ».

use std::fmt;

use thiserror::Error;

/// Chemin relatif, normalisé, qui ne peut pas sortir du coffre.
///
/// Forme garantie : segments séparés par `/`, sans segment vide, sans `.`
/// ni `..`, sans `:` ni caractère nul. Exemple : `cours/rust/ownership.md`.
// `derive` demande au compilateur d'écrire ces traits pour nous :
// - `Clone` : copie explicite avec `.clone()` ;
// - `PartialEq`, `Eq`, `Hash` : comparaison et utilisation comme clé de `HashMap` ;
// - `PartialOrd`, `Ord` : tri (utile pour l'arbre de fichiers).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VaultPath(
    // `Box<str>` plutôt que `String` : 16 octets au lieu de 24, et pas de
    // capacité réservée en trop. Un chemin ne change jamais après sa création,
    // et on en gardera des dizaines de milliers dans l'index.
    Box<str>,
);

/// Raisons pour lesquelles un chemin est refusé.
///
/// Les messages sont destinés aux développeurs. L'interface affichera un
/// texte traduit (Fluent) à partir de la variante (tâche 1.0.7).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum VaultPathError {
    /// Le chemin ne contient aucun segment utile.
    #[error("path is empty")]
    Empty,
    /// Le chemin commence par `/` ou `\` : il sortirait du coffre.
    #[error("path must be relative to the vault")]
    Absolute,
    /// Le chemin contient `.` ou `..`.
    #[error("forbidden path segment: {0:?}")]
    ForbiddenSegment(String),
    /// Le chemin contient un caractère interdit (`:` ou caractère nul).
    #[error("forbidden character in path: {0:?}")]
    ForbiddenChar(char),
}

impl VaultPath {
    /// Valide et normalise un chemin brut.
    ///
    /// Accepte `/` et `\` comme séparateurs (Windows), et ignore les
    /// séparateurs doublés (`a//b` devient `a/b`).
    ///
    /// # Erreurs
    /// Renvoie une [`VaultPathError`] si le chemin pourrait sortir du coffre.
    //
    // `&str` : on *emprunte* le texte (pas de copie, l'appelant le garde).
    // `Result<Self, VaultPathError>` : soit un `VaultPath` (Ok), soit une
    // erreur (Err). Rust oblige l'appelant à traiter les deux cas.
    pub fn new(raw: &str) -> Result<Self, VaultPathError> {
        if raw.starts_with(['/', '\\']) {
            return Err(VaultPathError::Absolute);
        }
        // `:` couvre les lettres de lecteur (`C:`) et les flux alternatifs
        // NTFS (`note.md:secret`). Obsidian interdit aussi `:` dans les noms.
        if let Some(c) = raw.chars().find(|c| matches!(c, ':' | '\0')) {
            return Err(VaultPathError::ForbiddenChar(c));
        }

        let mut normalized = String::with_capacity(raw.len());
        for segment in raw.split(['/', '\\']).filter(|s| !s.is_empty()) {
            if segment == "." || segment == ".." {
                return Err(VaultPathError::ForbiddenSegment(segment.to_owned()));
            }
            if !normalized.is_empty() {
                normalized.push('/');
            }
            normalized.push_str(segment);
        }

        if normalized.is_empty() {
            return Err(VaultPathError::Empty);
        }
        Ok(Self(normalized.into_boxed_str()))
    }

    /// Le chemin normalisé, avec `/` comme séparateur.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Le dernier segment : le nom du fichier avec son extension.
    #[must_use]
    pub fn file_name(&self) -> &str {
        // `rsplit` part de la fin. Un `VaultPath` n'est jamais vide, donc il y a
        // toujours au moins un segment ; `unwrap_or` évite quand même un `unwrap`.
        self.0.rsplit('/').next().unwrap_or(&self.0)
    }
}

// `Display` permet d'écrire `format!("{path}")` ou `println!("{path}")`.
impl fmt::Display for VaultPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

// `#[cfg(test)]` : ce module est compilé seulement pour `cargo test`.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepte_un_chemin_simple() {
        let p = VaultPath::new("cours/rust.md").unwrap();
        assert_eq!(p.as_str(), "cours/rust.md");
        assert_eq!(p.file_name(), "rust.md");
    }

    #[test]
    fn normalise_les_separateurs_windows_et_doubles() {
        let p = VaultPath::new("cours\\rust//ownership.md/").unwrap();
        assert_eq!(p.as_str(), "cours/rust/ownership.md");
    }

    #[test]
    fn garde_l_unicode_et_les_espaces() {
        let p = VaultPath::new("Idées/Été 2026 🌞.md").unwrap();
        assert_eq!(p.file_name(), "Été 2026 🌞.md");
    }

    #[test]
    fn refuse_de_remonter_hors_du_coffre() {
        assert_eq!(
            VaultPath::new("notes/../../secret"),
            Err(VaultPathError::ForbiddenSegment("..".into()))
        );
        assert_eq!(
            VaultPath::new("./note.md"),
            Err(VaultPathError::ForbiddenSegment(".".into()))
        );
    }

    #[test]
    fn refuse_les_chemins_absolus() {
        assert_eq!(VaultPath::new("/etc/passwd"), Err(VaultPathError::Absolute));
        assert_eq!(
            VaultPath::new("\\\\serveur\\partage"),
            Err(VaultPathError::Absolute)
        );
        assert_eq!(
            VaultPath::new("C:\\Windows"),
            Err(VaultPathError::ForbiddenChar(':'))
        );
    }

    #[test]
    fn refuse_les_flux_ntfs_et_le_caractere_nul() {
        assert_eq!(
            VaultPath::new("note.md:cache"),
            Err(VaultPathError::ForbiddenChar(':'))
        );
        assert_eq!(
            VaultPath::new("no\0te.md"),
            Err(VaultPathError::ForbiddenChar('\0'))
        );
    }

    #[test]
    fn refuse_les_chemins_vides() {
        assert_eq!(VaultPath::new(""), Err(VaultPathError::Empty));
    }

    #[test]
    fn display_affiche_le_chemin_normalise() {
        let p = VaultPath::new("a\\b.md").unwrap();
        assert_eq!(format!("{p}"), "a/b.md");
    }
}
