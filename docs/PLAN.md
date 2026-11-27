# Plan de développement

> Statut : proposition (phase 0). Une tâche = une demi-journée maximum. Chaque tâche se termine par : le code compile, `cargo test` passe, `cargo clippy -- -D warnings` passe, et une note « comment vérifier toi-même ».

Notation : **CA** = critères d'acceptation.

---

## Phase 1 — MVP bureau

### 1.0 Fondations

| # | Tâche | CA |
|---|---|---|
| 1.0.1 | Workspace Cargo vide, `rust-toolchain.toml`, `nacre-core` avec un test | `cargo test` vert ; `cargo fmt --check` vert |
| 1.0.2 | `deny.toml` (licences MIT, Apache-2.0, BSD, ISC, Zlib, CC0, Unicode, MPL-2.0 ; avis RustSec bloquants) + CI GitHub Actions minimale 3 OS (fmt, clippy, test, deny) | CI verte sur Windows, macOS, Linux |
| 1.0.3 | **Spike démarrage** : app Tauri 2 + Svelte 5 vide, mesure processus → `editor-ready` sur les 3 OS | rapport chiffré dans `docs/mesures/demarrage.md` ; décision go/no-go sur 300 ms — ✅ **fait** (Windows) : objectif redéfini, PERFORMANCE.md §2 bis ; macOS/Linux à mesurer |
| 1.0.4 | **Spike frappe** : CodeMirror 6 nu dans Tauri, note de 100 000 mots, mesure keydown → peinture | rapport chiffré ; < 8 ms ou plan d'action |
| 1.0.5 | Générateur de coffre `cargo xtask gen-vault --notes N --seed S` | 10 000 notes en < 10 s ; sortie identique pour un même seed |
| 1.0.6 | Squelette `nacre-app` + première commande IPC typée (`specta`) + types TS générés | une commande appelée depuis Svelte, test d'intégration Rust |
| 1.0.7 | `tracing` + gestion d'erreurs (`thiserror`/`anyhow` → erreur IPC traduisible) | erreur affichée en français et en anglais |

### 1.1 Modèle et extraction Markdown

| # | Tâche | CA |
|---|---|---|
| 1.1.1 | Types `nacre-core` : `NoteId`, `VaultPath` (chemin relatif validé), `Link`, `Tag`, `Task`, `BlockRef` | tests unitaires ; `VaultPath` refuse `..` et chemins absolus (proptest) |
| 1.1.2 | Frontmatter : lecture + **réécriture chirurgicale** d'une clé | aller-retour octet pour octet sur 20 fichiers réels ; proptest |
| 1.1.3 | Extracteur rapide : wikilinks (toutes formes), liens Markdown | tests de cas limites (code, échappement) ; bench > 200 Mo/s |
| 1.1.4 | Extracteur : tags, titres, `^bloc`, tâches (deux syntaxes) | tests ; même bench |
| 1.1.5 | Résolution des liens (chemin, nom unique, alias, ambiguïté) | tests avec doublons de noms |

### 1.2 Stockage

| # | Tâche | CA |
|---|---|---|
| 1.2.1 | Écriture atomique (temp + `fsync` + rename ; Windows : `ReplaceFileW` via `std::fs::rename`) | test de coupure simulée : jamais de fichier partiel |
| 1.2.2 | Parcours du coffre parallèle (`ignore` crate) avec règles d'exclusion | 10 000 fichiers listés en < 100 ms |
| 1.2.3 | `config.toml` du coffre (lecture, valeurs par défaut, version) | tests |
| 1.2.4 | Surveillance `notify` + debouncer ; ignore nos propres écritures | modification externe détectée < 500 ms ; nos écritures ignorées |
| 1.2.5 | Corbeille : supprimer, lister, restaurer, vider, purge à N jours | tests ; restauration au chemin d'origine (ou renommage si occupé) |

### 1.3 Index en mémoire et cache

| # | Tâche | CA |
|---|---|---|
| 1.3.1 | `VaultIndex` : notes, liens sortants, rétroliens | tests ; bench construction 10 000 notes |
| 1.3.2 | Tags (`roaring`), tâches, propriétés | tests |
| 1.3.3 | Indexation complète parallèle (`rayon`) + publication `ArcSwap` | < 2 s pour 10 000 notes (index mémoire seul) |
| 1.3.4 | Mise à jour incrémentale d'une note | < 5 ms ; cohérence vérifiée par proptest (incrémental == complet) |
| 1.3.5 | Cache `rkyv` + validation + bench contre `postcard` | démarrage index < 20 ms ; supprimer le cache ne casse rien |
| 1.3.6 | Validation du cache au démarrage (taille/mtime/hash) | fichier modifié hors app → réindexé |

### 1.4 Recherche

| # | Tâche | CA |
|---|---|---|
| 1.4.1 | Parseur de requêtes (grammaire de MODELE-DONNEES.md §5) | proptest : jamais de panique ; aller-retour |
| 1.4.2 | Schéma Tantivy + indexation | 10 000 notes indexées en < 3 s |
| 1.4.3 | Exécution : texte (Tantivy) ∩ filtres (mémoire) | bench < 30 ms (p95) |
| 1.4.4 | Extraits + surlignage | tests |
| 1.4.5 | Ouverture rapide floue (`nucleo-matcher`) | < 10 ms par frappe sur 50 000 titres |

### 1.5 Instantanés

| # | Tâche | CA |
|---|---|---|
| 1.5.1 | Création `zstd` (max 1 / 10 min / note + à la fermeture) | tests avec horloge simulée |
| 1.5.2 | Rétention (24 h / 30 j / hebdo / taille max) | tests avec horloge simulée |
| 1.5.3 | Lister, lire, restaurer | restauration = nouvel instantané de la version actuelle avant |

### 1.6 Interface : coquille

| # | Tâche | CA |
|---|---|---|
| 1.6.1 | Mise en page : gauche / centre / droite repliables | navigation clavier ; focus visible |
| 1.6.2 | i18n Fluent (FR + EN), fichiers `.ftl` partagés | aucune chaîne en dur (lint maison) |
| 1.6.3 | Thèmes clair / sombre / système, variables CSS | bascule sans rechargement |
| 1.6.4 | Arbre de fichiers virtualisé (50 000 entrées) | défilement 60 i/s ; ouverture dossier < 16 ms |
| 1.6.5 | Glisser-déposer et renommage dans l'arbre | met à jour les liens (voir 1.8.3) |
| 1.6.6 | Onglets | ouvrir, fermer, réordonner, restaurer à la relance |
| 1.6.7 | Panneaux divisés (côte à côte, haut/bas), glisser des onglets | une note dans deux panneaux = un seul état |
| 1.6.8 | Palette de commandes (`Ctrl/Cmd+P`) | registre de commandes, recherche floue |
| 1.6.9 | Ouverture rapide (`Ctrl/Cmd+O`) | relié à 1.4.5 |
| 1.6.10 | Panneau de recherche + aide de syntaxe | résultats pendant la frappe |
| 1.6.11 | Panneau des tags avec compteurs, tri de l'arbre | |

### 1.7 Éditeur

| # | Tâche | CA |
|---|---|---|
| 1.7.1 | CodeMirror + Markdown + cycle d'édition (changements différés vers Rust, sauvegarde auto) | crash simulé → au plus 2 s de frappe perdue (journal de récupération) |
| 1.7.2 | Rendu en direct : titres, gras/italique, liens, code inline | syntaxe cachée hors curseur ; < 8 ms |
| 1.7.3 | Rendu en direct : listes et tâches cochables | cocher modifie le texte |
| 1.7.4 | Blocs de code colorés (langages à la demande) | aucun langage chargé au démarrage |
| 1.7.5 | Callouts Obsidian | `> [!note]`, `[!warning]`, `[!tip]`, repliables `-` / `+` |
| 1.7.6 | Notes de bas de page | aperçu au survol |
| 1.7.7 | Images : `![[img.png\|300]]`, coller, glisser, redimensionner | fichier dans `attachments/` ; miniature en fond |
| 1.7.8 | Tableaux : rendu hors curseur | |
| 1.7.9 | Tableaux : édition (lignes, colonnes, alignement) | tests vitest du modèle de tableau |
| 1.7.10 | Mode Vim (lazy) | activable sans redémarrer |
| 1.7.11 | Compteur mots/caractères/temps de lecture (barre d'état) | calcul différé, pas sur le chemin de frappe |

### 1.8 Liens

| # | Tâche | CA |
|---|---|---|
| 1.8.1 | Autocomplétion `[[` (notes, titres `#`, blocs `^`) + création si absente | < 10 ms par frappe |
| 1.8.2 | Panneau rétroliens + extraits + mentions non liées (lazy) | |
| 1.8.3 | Renommage sûr : aperçu des liens modifiés + confirmation + application atomique par fichier | test : 500 liens réécrits, aucun autre octet changé |
| 1.8.4 | Liens vers un bloc : `^id` ajouté automatiquement, aperçu au survol | |

### 1.9 Export

| # | Tâche | CA |
|---|---|---|
| 1.9.1 | AST `comrak` + extensions Obsidian | tests insta |
| 1.9.2 | Export Markdown (liens résolus ou conservés, pièces jointes copiées) | tests insta |
| 1.9.3 | Export HTML autonome (CSS + images intégrées, `ammonia`) | tests insta ; aucun script dans la sortie |
| 1.9.4 | Typst : `World` maison, polices embarquées, échappement | proptest : aucune injection ; mesure de la taille ajoutée au binaire |
| 1.9.5 | Markdown → Typst (titres, listes, tableaux, code `syntect`, images, callouts, notes) | tests insta + documents difficiles |
| 1.9.6 | Thèmes Classique / Moderne / Académique + numéros de page + options de métadonnées | 3 PDF de référence |
| 1.9.7 | Tâche de fond : progression, annulation | annulation < 200 ms |

### 1.10 Finitions de phase

| # | Tâche | CA |
|---|---|---|
| 1.10.1 | Benchmarks complets de la section 7 + `gungraun` en CI | tableau des résultats dans `docs/mesures/` |
| 1.10.2 | Test de charge : 10 000 notes, 1 h d'opérations aléatoires | zéro crash, zéro perte (comparaison avec un modèle) |
| 1.10.3 | Vérification compatibilité Obsidian (coffre créé par Nacre ouvert dans Obsidian) | liste de contrôle signée |
| 1.10.4 | Installateurs bureau non signés en CI (MSI/NSIS, DMG, AppImage/deb/rpm) | taille < 20 Mo |
| 1.10.5 | Documentation de phase + démo écrite | |

---

## Phase 2 — V1

Chaque bloc sera détaillé en tâches d'une demi-journée **au début de la phase 2**, avec ce que la phase 1 nous aura appris. Estimation entre parenthèses (nombre de demi-journées).

| Bloc | Contenu | CA principal |
|---|---|---|
| 2.1 Coffres multiples (3) | liste, changement rapide, un index par coffre | changement < 300 ms |
| 2.2 Coffre chiffré (12) | `nacre-crypto`, format v1, création, déverrouillage, verrouillage auto, récupération, conversion | proptest aller-retour ; vecteurs de test ; bench ouverture note < 30 ms |
| 2.3 Modèles + commande slash (5) | variables, `{{cursor}}`, menu `/` filtrable | |
| 2.4 Mermaid (2) | iframe sandbox, lazy, SVG pour l'export | aucun JS Mermaid avant le premier bloc |
| 2.5 Correcteur (4) | `spellbook` en fond, dictionnaires, dictionnaire perso | frappe toujours < 8 ms |
| 2.6 Écriture longue (2) | objectif de mots, mode concentration | |
| 2.7 Raccourcis (3) | `keybindings.toml`, écran, conflits | |
| 2.8 Vue graphe (6) | `sigma` WebGL, mise en page dans un Worker, filtres, local/global | 10 000 nœuds à 60 i/s (à mesurer tôt) |
| 2.9 Vues base de données (10) | `*.view.toml`, tableau, kanban, liste, calendrier, édition du frontmatter | rendu virtualisé |
| 2.10 Canvas (10) | JSON Canvas, cartes, groupes, flèches | 1 000 cartes à 60 i/s |
| 2.11 Tâches (8) | `nacre-tasks`, vue globale, rappels, notifications, barre système | rappel reçu fenêtre fermée ; relance depuis la barre système < 100 ms (PERFORMANCE.md §2 bis) |
| 2.12 Capture rapide (3) | raccourci global, fenêtre pré-créée | < 100 ms |
| 2.13 Exports (8) | site statique, DOCX, TXT, PNG, portées multiples, parallèles | tests insta |
| 2.14 Imports (12) | Obsidian, Notion (ZIP/CSV → notes + `.view.toml`), OneNote, Markdown/texte, aperçu, rapport | archives piégées refusées |
| 2.15 Fusion à 3 voies (6) | `nacre-merge` : base par note, `merge3` (`diffy`), copies de conflit Syncthing/cloud, marqueurs + alerte UI (ADR-0006) | proptest « aucune perte » ; frappe toujours < 8 ms |
| 2.16 Statistiques (3) | `nacre-stats`, heatmap | |
| 2.17 Thèmes perso (2) | `theme.css`, variables documentées | |
| 2.18 Distribution (5) | installateurs signés, updater signé opt-in | aucune requête réseau sans accord (test pare-feu) |

## Phase 3 — V1.5

| Bloc | Contenu | CA principal |
|---|---|---|
| 3.1 Android (10) | build, UI tactile, barre Markdown, accès au coffre | ouverture note < 30 ms sur un téléphone moyen |
| 3.2 iOS (10) | build, accès fichiers (dossier de l'app + Fichiers), TestFlight documenté | |
| 3.3 Extension navigateur (6) | WebExtension + hôte Native Messaging | permissions minimales |
| 3.4 Capture d'écran annotée (5) | `xcap`, flèche, rectangle, texte, flou | |
| 3.5 Notes vocales + Whisper (8) | `cpal`, `whisper-rs` (dépôt Codeberg), téléchargement consenti | rien ne quitte l'appareil |
| 3.6 Dessin (6) | `*.drawing.svg` + traits JSON | lisible dans un navigateur |
| 3.7 PDF annotables (6) | ADR-0010 | PDF d'origine inchangé (hash) |
| 3.8 Audio/vidéo (2) | lecteur HTML5, fichiers locaux | |
| 3.9 Flashcards FSRS (6) | `nacre-srs`, syntaxe, session, format ouvert | |
| 3.10 Diaporama (3) | `---`, plein écran, export PDF | |
| 3.11 Recherche sémantique (8) | ADR-0007 | jamais sur le chemin du démarrage |
