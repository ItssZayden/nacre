# Performance

> Statut : proposition (phase 0). La vitesse est la priorité n° 1.

## 1. Méthode

1. **Mesurer avant d'optimiser.** Chaque optimisation a un benchmark avant/après et une ligne dans `docs/architecture/optimisations.md`.
2. **Budget par fonction.** Chaque chemin critique a un budget (section 3). Un dépassement est un bug.
3. **Machine de référence** (décision du 2026-11-27) : le PC du mainteneur — Intel Core i7-1355U (10 cœurs / 12 fils), 16 Go de RAM, SSD NVMe, Windows 11. Elle est un peu plus rapide qu'une « machine moyenne » (Core i5-1135G7 ou Ryzen 5 5500U, 8 Go). Donc, **sur cette machine, chaque budget en temps est réduit de 20 %** :

   | Mesure | Objectif du prompt | Objectif sur la machine de référence |
   |---|---|---|
   | Démarrage | < 300 ms | < 240 ms |
   | Ouverture d'une note | < 30 ms | < 24 ms |
   | Latence de frappe | < 8 ms | < 6,4 ms |
   | Recherche plein texte | < 30 ms | < 24 ms |
   | Ouverture rapide | < 10 ms / frappe | < 8 ms / frappe |
   | Indexation complète | < 5 s | < 4 s |
   | Mise à jour d'index | < 50 ms | < 40 ms |
   | Fenêtre de capture | < 100 ms | < 80 ms |
   | Export PDF 10 pages | < 1 s | < 0,8 s |

   La mémoire et la taille de l'installateur ne changent pas (elles ne dépendent pas de la vitesse du processeur).
4. **Coffres de test** générés par `xtask gen-vault --notes 10000 --seed 42` : notes de taille réaliste (médiane 300 mots, quelques notes de 100 000 mots), 5 liens et 2 tags par note en moyenne, 10 % de notes avec tâches, frontmatter varié, Unicode et emoji.

## 2. Objectifs (section 7 du prompt) et comment on les mesure

| Mesure | Objectif | Outil de mesure | Phase |
|---|---|---|---|
| Démarrage à froid (cache présent) | < 300 ms | horodatage processus → événement `editor-ready` émis par le front ; 20 lancements, médiane et p95 | 1 |
| Ouverture d'une note | < 30 ms | clic → premier rendu (`performance.mark`) | 1 |
| Latence de frappe (note de 100 000 mots) | < 8 ms | `keydown` → peinture suivante, test Playwright/CDP sur la WebView | 1 |
| Recherche plein texte | < 30 ms | `criterion` sur `nacre-search` + mesure IPC bout en bout | 1 |
| Ouverture rapide | < 10 ms / frappe | `criterion` (flou sur 50 000 titres) | 1 |
| Indexation complète | < 5 s | `criterion` sur `nacre-index` + `nacre-search`, coffre 10 000 | 1 |
| Mise à jour d'index | < 50 ms | `criterion` : modifier une note → index cohérent | 1 |
| Fenêtre de capture | < 100 ms | raccourci → fenêtre visible (fenêtre pré-créée cachée) | 2 |
| Mémoire au repos | < 150 Mo | voir section 5 | 1 |
| Export PDF 10 pages | < 1 s | `criterion` sur `nacre-export` (Typst déjà initialisé) + mesure à froid séparée | 1 |
| Installateur | < 20 Mo | taille des artefacts en CI | 1 |

Les mêmes mesures tournent aussi sur un coffre de **50 000 notes** (objectif : rester « instantané », budgets × 2 tolérés au maximum, à confirmer).

## 3. Budgets détaillés

### Démarrage (cible 300 ms)

| Étape | Budget |
|---|---|
| Processus Rust + init Tauri | 40 ms |
| `mmap` + validation d'en-tête du cache `rkyv` | 10 ms |
| Création WebView + chargement du bundle | 150 ms (**inconnu principal**) |
| Montage Svelte + CodeMirror + arbre | 50 ms |
| `note_open` de la dernière note | 20 ms |
| Marge | 30 ms |

### Frappe (cible 8 ms)

Tout se passe dans la WebView. Le Rust n'est **pas** sur ce chemin.
- CodeMirror ne dessine que les lignes visibles.
- Les décorations du rendu en direct sont calculées **seulement pour la zone visible** (`ViewPlugin` + `visibleRanges`).
- Pas de travail synchrone lourd dans les écouteurs de mise à jour. Le correcteur, le compteur de mots et l'envoi au Rust sont différés (`requestIdleCallback` ou minuterie).

### Recherche (cible 30 ms)

| Étape | Budget |
|---|---|
| Parse de la requête | < 0,1 ms |
| Filtres mémoire (roaring) | < 2 ms |
| Tantivy (top 50) | < 15 ms |
| Extraits + surlignage (top 20 seulement) | < 5 ms |
| IPC + rendu liste virtualisée | < 8 ms |

### Indexation complète (cible 5 s pour 10 000 notes)

- Lecture des fichiers et extraction en parallèle (`rayon`) : environ 0,1 ms par note × 10 000 / 8 fils ≈ 0,15 s.
- Tantivy : un `IndexWriter` multi-fils, 200 Mo de tampon, un seul `commit` à la fin.
- L'interface reste utilisable : l'index mémoire est publié par étapes (`ArcSwap`), la recherche plein texte affiche « indexation en cours (x %) ».

## 4. Techniques retenues

| Technique | Où | Gain attendu |
|---|---|---|
| Cache `rkyv` + `mmap` (zéro copie) | démarrage | pas de désérialisation |
| `NoteKey: u32` + chaînes partagées (`Arc<str>`) | index | moins de mémoire, moins de copies |
| `roaring` pour les ensembles | filtres, tags | intersections en microsecondes |
| `ArcSwap` pour publier l'index | lecture sans verrou | pas d'attente pendant la réindexation |
| Changements (diffs) sur l'IPC | édition | pas d'envoi de la note entière |
| Listes virtualisées | arbre, résultats, vues | coût indépendant du nombre d'éléments |
| `import()` dynamique | front | bundle de démarrage petit |
| Fenêtre de capture pré-créée et cachée | capture | < 100 ms |
| `mimalloc` comme allocateur (à mesurer) | Rust | souvent 5 à 15 % plus rapide |
| Profil release : `lto = "fat"`, `codegen-units = 1`, `opt-level = 3`, `panic = "abort"`, `strip = true` | binaire | vitesse et taille |

## 5. Mémoire

Point délicat : la WebView (WebView2 sous Windows, WebKitGTK sous Linux) lance **plusieurs processus**. Une WebView vide consomme déjà souvent 60 à 120 Mo au total.

Définition (validée le 2026-11-27) : « Mémoire au repos » = somme de la mémoire privée (Private Working Set) du processus Nacre **et** de ses processus WebView enfants, coffre de 10 000 notes ouvert, une note ouverte, après 60 s sans action.

Budget : Rust ≤ 50 Mo (index ≈ 30 Mo + Tantivy mmap non compté), WebView ≤ 100 Mo. Objectif : 150 Mo. Si la mesure de la tâche 1.0.3 montre que la WebView seule dépasse ce budget, le plafond passe à 200 Mo (décision du 2026-11-27).

## 6. Benchmarks et CI

- **Local :** `criterion` (`cargo bench`), rapports HTML.
- **CI :** les runners GitHub partagés varient de ±10 à 20 %. Un seuil de 5 % avec `criterion` y donnerait de faux échecs. Proposition :
  - en CI (Linux), mesurer en **nombre d'instructions** avec `gungraun` (nouveau nom de `iai-callgrind`, basé sur Valgrind), stable à < 1 %, seuil 5 % ;
  - les mesures en temps réel (`criterion`, démarrage, frappe) tournent en CI pour tendance, avec un seuil large (20 %) ;
  - la vérification stricte des budgets en temps réel se fait sur la machine de référence avant chaque version.
- Front : `vitest bench` pour les fonctions pures ; Playwright via CDP (Windows) pour la frappe et l'ouverture.

## 7. Profilage

- Rust : `cargo flamegraph` (Linux/macOS), `samply` (toutes plateformes, recommandé sous Windows), `tracing` + `tracing-chrome` pour les traces.
- Front : onglet Performance des DevTools (WebView2 les expose en mode dev).
