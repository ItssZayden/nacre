# Décisions d'architecture (ADR)

Un ADR = une décision importante, avec son contexte, les options et les conséquences. Format court inspiré de Michael Nygard.

Statuts : `proposé` → `accepté` (après ta validation) → éventuellement `remplacé par ADR-XXXX`.

| N° | Titre | Statut |
|---|---|---|
| [0001](0001-tauri-2.md) | Tauri 2 comme framework | proposé |
| [0002](0002-svelte-codemirror.md) | Svelte 5 + CodeMirror 6 | proposé |
| [0003](0003-cache-sans-base-de-donnees.md) | Cache jetable sans base de données | proposé |
| [0004](0004-tantivy.md) | Tantivy pour le plein texte | proposé |
| [0005](0005-typst-export.md) | Typst intégré pour PDF et PNG | proposé |
| [0006](0006-fusion-crdt-vs-3-voies.md) | Fusion : CRDT Yrs ou fusion à 3 voies | **accepté** (3 voies d'abord) |
| [0007](0007-recherche-semantique.md) | Recherche sémantique locale | proposé |
| [0008](0008-import-onenote.md) | Import OneNote | proposé |
| [0009](0009-native-messaging.md) | Extension navigateur par Native Messaging | proposé |
| [0010](0010-annotations-pdf.md) | Annotations PDF dans un fichier à côté | proposé |
| [0011](0011-crate-nacre-markdown.md) | Nouvelle crate `nacre-markdown` | proposé |
| [0012](0012-index-coffre-chiffre.md) | Index d'un coffre chiffré en mémoire | proposé |

Modèle pour un nouvel ADR :

```markdown
# ADR-XXXX : Titre
- Statut : proposé
- Date : AAAA-MM-JJ
## Contexte
## Options
## Décision
## Conséquences
```
