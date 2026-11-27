# Risques, contradictions, points ouverts et noms

> Statut : phase 0. Vérifications faites le 2026-11-27 (crates.io, RustSec/OSV, npm, recherche web).

## 1. Noms pour l'application

**Nom choisi le 2026-11-27 : Nacre.** Le nom de code « Plume » était déjà pris par une application de notes local-first (github.com/nuttyartist/plume-public, renommée Daino Notes) et par Plume Menubar Note sur Mac. Toute la documentation utilise maintenant `Nacre`, les crates `nacre-*` et le dossier `.nacre/`.

| Nom | Sens | État |
|---|---|---|
| **Feuillet** | feuille de papier, page d'un cahier | libre partout (aucune app, aucune crate, aucun dépôt notable) |
| **Sillon** | trace, piste d'idées | libre côté notes (une petite app audio Mac porte ce nom) |
| **Galet** | petit, lisse, calme | libre côté notes (une app bien-être : galet.app) |
| **Lierre** | plante qui relie (liens entre notes) | libre ; plus dur à prononcer en anglais |
| **Ardoise** | tableau d'écriture | risqué : un thème Obsidian et l'app « Ardoise DB » existent |

Écartés car pris par une app de notes ou d'écriture : Calame, Carnet, Scriptorium, Vélin. Risqués : Glose, Marginalia, Folia, Encre, Palimpseste.

Ma recommandation : **Feuillet** ou **Sillon**. Avant le choix final : recherche de marque (INPI, EUIPO) et disponibilité du domaine, à faire par toi.

### 2e série : noms plus originaux (style « Obsidian » / « Notion »)

| Nom | Image | État |
|---|---|---|
| **Nacre** | la perle se forme couche par couche, comme le savoir | libre (seule une crate de CAO porte ce nom) |
| **Méandre** / Meander | le chemin sinueux entre les idées liées | libre |
| **Galène** | minéral brillant, cristal des premières radios | presque libre (un serveur de visioconférence français) |
| **Alluvion** | les dépôts du fleuve rendent la terre fertile | libre |
| **Lichen** | deux organismes qui vivent comme un seul | presque libre (un dépôt GitHub sans étoile) |

Pris : Basalt, Opal, Lapis (une app de notes Markdown avec graphe !), Hypha, Strata, Noema, Mneme, Jasper, Axiom. Risqués : Mica, Silex, Agate, Calcite, Trame, Tessera, Kairos, Sédiment.

Choix : **Nacre**. Reste à faire par toi : recherche de marque (INPI, EUIPO) et nom de domaine.

## 2. Risques principaux

| # | Risque | Gravité | Mesure |
|---|---|---|---|
| R1 | **Démarrage < 300 ms** : la création de la WebView (surtout WebView2 à froid et WebKitGTK) peut à elle seule prendre 150 à 400 ms | ~~haute~~ **arrivé** | **Confirmé le 2026-11-27** (spike 1.0.3) : WebView2 prend ≈ 480 à 900 ms, aucun réglage ne le réduit. Objectif redéfini (PERFORMANCE.md §2 bis) : fenêtre < 300 ms, éditeur < 600 ms, relance quasi instantanée via la barre système. Reste à mesurer : macOS et Linux |
| R2 | **Mémoire < 150 Mo** : WebView2 lance plusieurs processus (60 à 120 Mo à vide) | haute | définition précise de la mesure (PERFORMANCE.md §5) à valider ; mesure en 1.0.3 |
| R3 | **Installateur < 20 Mo** : Tauri + Tantivy + Typst + polices + Mermaid (~160 Ko gzip) + pdf.js + spellbook + dictionnaires | moyenne | mesure à chaque ajout ; dictionnaires et polices supplémentaires téléchargeables |
| R4 | **Rendu en direct + tableaux éditables** dans CodeMirror : beaucoup de travail, bugs subtils de curseur | haute | une extension par élément, tests vitest, tableaux en dernier |
| R5 | **Frappe < 8 ms sur 100 000 mots** avec décorations | moyenne | décorations limitées à la zone visible ; spike 1.0.4 |
| R6 | **Mobile** : accès aux dossiers sur iOS (bac à sable), pas de surveillance de fichiers fiable, builds C++ (Whisper) difficiles, Tauri mobile moins mûr que le bureau | haute | phase 3 ; Whisper et sémantique peut-être absents sur mobile au début |
| R7 | **CRDT** : coût mémoire, deux sources de vérité, complexité | moyenne | ADR-0006 recommande la fusion à 3 voies |
| R8 | **OneNote** : `onenote_parser` 2.x lit maintenant les fichiers du bureau et `.onepkg`, mais l'encre et les mises en page libres ne se convertissent pas | moyenne | rapport d'import clair ; fichiers d'exemple réels pour tester |
| R9 | **Typst** : API 0.x, changements cassants à chaque version | moyenne | version épinglée, mise à jour = tâche dédiée avec tests insta |
| R10 | **Benchmarks en CI** : bruit de ±10–20 % sur les runners partagés, faux échecs à 5 % | moyenne | `gungraun` (instructions) en CI, temps réel sur machine de référence |
| R11 | **Tests bout en bout** : `tauri-driver` ne marche pas sous macOS | faible | `@wdio/tauri-service` ou tests e2e Windows/Linux seulement |
| R12 | **Taille du projet** : le prompt décrit l'équivalent de plusieurs années de travail d'une équipe | haute | phases strictes ; la phase 1 seule représente ~90 demi-journées |
| R13 | **Dépendances avec avis fréquents** : `ammonia`, `tokio`, `rkyv`, `zstd` | faible | versions minimales imposées par `cargo deny` |

## 3. Résultat de l'audit des crates

- ❌ **`bincode`** : abandonné (RUSTSEC-2025-0141), la 3.0.0 ne contient aucun code. Remplacé par `rkyv` (zéro copie) ou `postcard` (ADR-0003).
- ⚠️ **`iai-callgrind`** : renommé **`gungraun`**.
- ⚠️ **`syntect`** : activer `regex-fancy` (pur Rust), pas `yaml-load` (tire `yaml-rust`, abandonné). Les fonctions « dump » tirent `bincode 1` : à autoriser dans `deny.toml` ou à éviter.
- ⚠️ **`fastembed`** : par défaut, tire ONNX Runtime (C++) et le télécharge à la compilation. Préférer `candle` (ADR-0007).
- ⚠️ **`whisper-rs`** : dépôt GitHub archivé, déplacé sur Codeberg. Liaison C++ (whisper.cpp).
- ⚠️ **`tauri-driver`** : pas de macOS.
- ℹ️ Licences MPL-2.0 (copyleft par fichier, compatible comme dépendance) : `spellbook`, `onenote_parser`. À autoriser dans `deny.toml`.
- ℹ️ Licences Apache-2.0 (garder les fichiers NOTICE) : `typst`, `fastembed`, `similar`, `insta`, `xcap`, `cpal`, `pdfjs-dist`, `@fluent/bundle`.
- ✅ Toutes les autres crates citées sont maintenues et compatibles MIT.

## 4. Contradictions et zones floues du prompt

| # | Point | Proposition |
|---|---|---|
| C1 | « Aucune IA générative » mais **Whisper** est un modèle génératif (il produit du texte) | le traiter comme la recherche sémantique : exception locale, optionnelle, consentie. **Réglé** |
| C2 | « Fusion CRDT `Yrs` (demandé) » mais aussi « propose l'option à 3 voies si elle suffit » | **réglé** : ADR-0006 accepté, 3 voies d'abord |
| C3 | ULID `id` dans le frontmatter **vs** « ouvrir directement un coffre Obsidian » sans modifier les fichiers | `id` écrit seulement quand c'est nécessaire (MODELE-DONNEES.md §2.2) — **réglé** |
| C4 | Deux syntaxes de tâches : laquelle Nacre **écrit** ? | emoji par défaut, configurable |
| C5 | « Phase 1 : tous les objectifs de la section 7 tenus » mais certains objectifs concernent la phase 2 (capture < 100 ms) | en phase 1, seulement les objectifs des fonctions de phase 1 |
| C6 | « Machine moyenne » non définie | **réglé** : ton PC avec une marge de 20 % (PERFORMANCE.md §1) |
| C7 | « Mémoire au repos » : avec ou sans les processus WebView ? | avec (plus honnête) ; budget peut-être à relever à ~200 Mo — **réglé** |
| C8 | Coffre chiffré : les **noms** de fichiers sont-ils chiffrés ? | non en phase 2 (SECURITE.md §4.3) — **réglé** |
| C9 | « Aucun réseau sans action » vs images distantes dans les notes | bloquées par défaut |
| C10 | `PLAN.md` : tâches d'une demi-journée pour les phases 1 à 3 | phase 1 détaillée maintenant ; phases 2 et 3 en blocs estimés, détaillés au début de chaque phase (ce qu'on apprend en phase 1 changera les détails) |
| C11 | Crate `nacre-crdt` | **réglé** : renommée `nacre-merge` |
| C12 | Nouvelle crate `nacre-markdown` | ADR-0011 |
| C13 | « Rappels même fenêtre fermée » : il faut que Nacre reste actif en barre système, donc ~mémoire permanente | documenter ; option « lancer au démarrage de l'OS » désactivée par défaut |
| C14 | Signature macOS = compte Apple Developer payant (99 $/an), certificat Windows payant | ce coût est pour toi, pas pour les utilisateurs : compatible avec « aucun abonnement » |

## 5. Questions pour toi (bloquantes avant la phase 1)

1. ~~**Nom** de l'application~~ → **Réglé le 2026-11-27 : Nacre.**
2. ~~**ADR-0006** : fusion à 3 voies d'abord (option C) ou Yrs dès le départ ?~~ → **Réglé le 2026-11-27 : option C.**
3. **`id` dans le frontmatter** : écrit seulement si nécessaire (recommandé) ou toujours ? → **Réglé le 2026-11-27 : oui.** (seulement si nécessaire)
4. **Mémoire** : mesure avec les processus WebView, et budget relevé à 200 Mo si la mesure le montre ? → **Réglé le 2026-11-27 : oui.**
5. **Whisper** accepté comme exception à « aucune IA générative » ? → **Réglé le 2026-11-27 : oui.**
6. Coffre chiffré : **noms en clair** en phase 2 ? → **Réglé le 2026-11-27 : oui.**
7. **Machine de référence** : la tienne ? (Donne-moi processeur, RAM, disque.) → **Réglé le 2026-11-27 : ton PC (i7-1355U, 16 Go, NVMe), budgets réduits de 20 %.**
