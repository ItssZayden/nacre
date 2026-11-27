# Architecture de Nacre

> Statut : proposition (phase 0). À valider avant tout code.

## 1. Vue d'ensemble

Nacre a deux couches :

- **Le cœur Rust** fait tout le travail : lire et écrire les fichiers, indexer, chercher, chiffrer, exporter.
- **L'interface web** (Svelte 5 + CodeMirror 6, dans la WebView de Tauri) affiche les données et envoie des commandes.

L'interface ne touche jamais le disque. Elle parle au cœur uniquement par l'IPC de Tauri.

```
┌──────────────────────────── Processus Nacre ────────────────────────────┐
│                                                                          │
│  WebView (UI)                         Rust                               │
│  ┌──────────────────────┐   IPC     ┌───────────────────────────────┐    │
│  │ Svelte 5             │ ───────►  │ apps/desktop/src-tauri        │    │
│  │  ├ CodeMirror 6      │ commandes │  (commandes #[tauri::command])│    │
│  │  ├ arbre virtualisé  │           │            │                  │    │
│  │  ├ palette, recherche│ ◄───────  │            ▼                  │    │
│  │  └ modules lazy      │ événements│ nacre-app (façade)            │    │
│  │    (graphe, canvas,  │ + canaux  │  ├ nacre-storage  ── disque   │    │
│  │     mermaid, pdf.js) │           │  ├ nacre-index    ── mémoire  │    │
│  └──────────────────────┘           │  ├ nacre-search   ── Tantivy  │    │
│                                     │  ├ nacre-snapshots            │    │
│                                     │  ├ nacre-export   ── Typst    │    │
│                                     │  └ … (crypto, merge, tasks)   │    │
│                                     └───────────────────────────────┘    │
└──────────────────────────────────────────────────────────────────────────┘
```

## 2. Les crates et leurs dépendances

Les flèches vont toujours dans un seul sens. Pas de cycle.

```
                        nacre-core          (types purs, zéro I/O)
                       ▲    ▲     ▲
            ┌──────────┘    │     └───────────┐
     nacre-storage     nacre-crypto      nacre-markdown*
            ▲    ▲          ▲                 ▲
            │    └──────────┤                 │
  nacre-index  nacre-snapshots  nacre-merge  nacre-search  nacre-export
            ▲        ▲            ▲            ▲             ▲
            └────────┴─────┬──────┴────────────┴─────────────┘
                       nacre-app   (façade, orchestration, tâches de fond)
                           ▲
                   apps/desktop/src-tauri  (commandes IPC fines)
```

\* `nacre-markdown` est une **crate ajoutée** par rapport au prompt. Elle contient le parseur maison des éléments Obsidian (wikilinks, `^bloc`, tags, tâches, callouts). Plusieurs crates en ont besoin (index, export, import). Sans elle, on dupliquerait ce code ou on mettrait de l'I/O dans `core`. Voir [ADR-0011](adr/0011-crate-nacre-markdown.md).

| Crate | Rôle | Phase |
|---|---|---|
| `nacre-core` | `Note`, `NoteId`, `VaultPath`, `Link`, `BlockRef`, `Tag`, `Task`, `Frontmatter`, erreurs communes | 1 |
| `nacre-markdown` | Extraction rapide : liens, blocs, tags, tâches, titres, frontmatter. Pas de rendu. | 1 |
| `nacre-storage` | Écriture atomique, liste des fichiers, corbeille, surveillance (`notify`), config du coffre | 1 |
| `nacre-index` | Index en mémoire (liens, rétroliens, tags, tâches, propriétés) + cache disque | 1 |
| `nacre-search` | Tantivy, parseur de requêtes, recherche floue des titres | 1 (sémantique : 3) |
| `nacre-snapshots` | Instantanés `zstd`, rétention | 1 |
| `nacre-export` | Markdown, HTML, PDF/PNG (Typst), DOCX, site statique | 1 et 2 |
| `nacre-crypto` | Coffre chiffré | 2 |
| `nacre-merge` | Fusion à 3 voies des modifications concurrentes (remplace `nacre-crdt`, voir [ADR-0006](adr/0006-fusion-crdt-vs-3-voies.md)) | 2 |
| `nacre-import` | Obsidian, Notion, OneNote, dossiers Markdown | 2 |
| `nacre-tasks` | Échéances, priorités, planification des rappels | 2 |
| `nacre-stats` | Statistiques, heatmap | 2 |
| `nacre-capture` | Capture d'écran, audio, Whisper | 3 |
| `nacre-srs` | Flashcards FSRS | 3 |
| `nacre-app` | Façade unique utilisée par Tauri | 1 |

Règle : une crate de phase 2 ou 3 n'est **pas créée** avant sa phase. On évite le code mort.

## 3. Frontière front / Rust

### 3.1 Principes

1. **Le Rust possède l'état.** Le front garde seulement l'état d'affichage (onglets ouverts, position du curseur, thème).
2. **Commandes fines.** Une commande = une action métier claire. Pas de commande générique « exécute ça ».
3. **Envoyer des différences, pas des documents.** Pendant la frappe, le front envoie des *changements* (positions + texte inséré), pas la note entière.
4. **Données volumineuses par canal.** Les gros résultats (arbre de 50 000 fichiers, graphe) passent par `tauri::ipc::Channel` en morceaux, ou en binaire (`tauri::ipc::Response`), jamais en un seul JSON géant.
5. **Tout est typé des deux côtés.** Les types TypeScript sont générés depuis Rust avec `specta` + `tauri-specta`. Une erreur de type casse la compilation, pas l'application.

### 3.2 Commandes IPC (phase 1)

| Domaine | Commande | Entrée → Sortie |
|---|---|---|
| Coffre | `vault_open` | chemin → `VaultInfo` (nb de notes, état de l'index) |
| | `vault_tree` | dossier, profondeur → liste plate paginée (pour l'arbre virtualisé) |
| Note | `note_open` | `NoteId` ou chemin → texte + version |
| | `note_apply_changes` | id, version, liste de changements → nouvelle version |
| | `note_create` | dossier, titre, modèle? → `NoteId` |
| | `note_rename_preview` | id, nouveau nom → liste des liens à modifier |
| | `note_rename_apply` | id du plan d'aperçu → résultat |
| | `note_delete` | id → déplacement dans la corbeille |
| Liens | `backlinks` | id → rétroliens + extraits |
| | `unlinked_mentions` | id → mentions (calcul paresseux) |
| | `link_complete` | préfixe → 20 meilleures notes/titres/blocs |
| | `block_ensure_id` | id note, position → `^id-bloc` (ajouté si absent) |
| Recherche | `search` | requête, limite → résultats + surlignage |
| | `quick_open` | texte → 50 meilleurs titres (flou) |
| Tags | `tags_list` | → tags + compteurs |
| Historique | `snapshots_list`, `snapshot_read`, `snapshot_restore` | |
| Corbeille | `trash_list`, `trash_restore`, `trash_empty` | |
| Export | `export_start` | portée, format, options → id de tâche (progression par canal) |
| | `export_cancel` | id de tâche |
| Index | `index_rebuild` | → progression par canal |

Événements Rust → front : `note-changed-externally`, `index-progress`, `vault-tree-changed`, `task-progress`.

### 3.3 Cycle d'édition d'une note

```
Frappe ─► CodeMirror (état local, rendu immédiat, < 8 ms)
           │  (regroupement : 300 ms sans frappe OU 2 s max)
           ▼
   note_apply_changes(id, version, changements)
           │
           ▼
   nacre-app : applique au tampon Rust (ropey) ─► écriture atomique (debounce)
           │                                    ─► index incrémental (fond)
           │                                    ─► instantané si > 10 min
           ▼
   renvoie nouvelle version (le front ne re-télécharge rien)
```

La frappe ne fait **jamais** d'aller-retour IPC bloquant. CodeMirror est la source de vérité pendant la frappe. Le Rust reçoit les changements en différé.

Deux panneaux sur la même note partagent **un seul** état CodeMirror (une seule source, plusieurs vues). Il n'y a donc rien à fusionner dans ce cas.

## 4. Fils d'exécution (threads)

| Travail | Où | Pourquoi |
|---|---|---|
| Commandes IPC courtes (< 5 ms) | fil appelant de Tauri | pas de coût de planification |
| I/O disque, surveillance | `tokio` (runtime de Tauri) | attente non bloquante |
| Indexation complète, export multiple | `rayon` | utilise tous les cœurs |
| Tâches de fond longues (sémantique, miniatures, correcteur) | file `rayon` dédiée de **basse priorité**, taille limitée | ne vole pas le CPU à la frappe |

Règle : un appel `rayon` depuis `tokio` passe par `tokio::task::spawn_blocking` ou un canal. On ne bloque jamais le runtime asynchrone.

## 5. Chargement à la demande

Démarrage = le minimum pour afficher l'arbre et la dernière note ouverte.

| Élément | Chargé quand | Comment |
|---|---|---|
| Cœur UI + CodeMirror de base + Markdown | démarrage | bundle principal < 250 Ko gzip (objectif) |
| Mode Vim | réglage activé | `import()` dynamique |
| Langages de code | premier bloc de ce langage visible | `@codemirror/language-data` (lazy) |
| Mermaid | premier bloc `mermaid` visible | `import()` + rendu dans une iframe sandbox |
| pdf.js | ouverture d'un PDF | `import()` + worker |
| Graphe, canvas, vues base de données | ouverture de la vue | `import()` |
| Index Tantivy | après affichage de l'éditeur | ouverture en fond (le cache mémoire suffit pour l'ouverture rapide) |
| Correcteur (`spellbook`) | 2 s après le démarrage, en fond | dictionnaire chargé une fois |
| Typst + polices | premier export PDF/PNG | initialisation paresseuse (`OnceLock`) |
| Embeddings, Whisper | jamais sans accord | téléchargement explicite |

## 6. Démarrage (cache présent)

```
t=0       lancement processus, init Tauri (≈ 20 ms)
t≈120ms   fenêtre native visible, fond du thème       ── objectif < 300 ms
          ├─ fil principal : création WebView2 (≈ 480 à 900 ms)
          └─ autre fil : lire config, mmap du cache (rkyv), lire la dernière note
t≈560ms   page chargée, Svelte monté, note affichée   ── objectif < 600 ms
fond      vérifier le cache : comparer (taille, mtime) de chaque fichier
          réindexer seulement les fichiers changés
          ouvrir Tantivy, lancer le correcteur
```

Le spike 1.0.3 a montré que la création de WebView2 fixe le temps de démarrage. Voir [mesures/demarrage.md](mesures/demarrage.md) et [PERFORMANCE.md](PERFORMANCE.md) §2 bis. Les lancements suivants seront quasi instantanés : Nacre reste actif dans la barre système (phase 2), et rouvrir la fenêtre ne recrée pas WebView2.

## 7. Gestion des erreurs et logs

- Bibliothèques : `thiserror`, une énumération d'erreurs par crate.
- `nacre-app` et le binaire : `anyhow` pour le contexte, converti en erreur sérialisable (code + message traduisible) avant l'IPC.
- Logs : `tracing`, fichier tournant dans le dossier de logs de l'OS. Jamais de contenu de note ni de secret dans les logs.

## 8. Plateformes

| Fonction | Bureau | Mobile |
|---|---|---|
| Barre système, raccourci global | oui | non (remplacé par widget / partage, phase 3) |
| Surveillance des fichiers | `notify` | limitée (iOS : pas d'accès à un dossier arbitraire ; rescan à l'ouverture) |
| Native Messaging | oui | non |
| Capture d'écran (`xcap`) | oui | non (API du système) |

Les différences restent dans `apps/desktop/src-tauri` derrière des `#[cfg(...)]`. Les crates métier ignorent la plateforme.
