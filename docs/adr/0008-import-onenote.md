# ADR-0008 : Import OneNote
- Statut : proposé
- Date : 2026-11-27

## Contexte
Importer des carnets OneNote sans compte Microsoft. Phase 2.

## Options
| Option | Pour | Contre |
|---|---|---|
| **`onenote_parser` 2.x** (MPL-2.0) | pur Rust ; depuis la 2.0 (août 2026) lit les `.one`/`.onetoc2` du **bureau** (MS-ONESTORE) **et** les fichiers téléchargés depuis OneDrive ; `.onepkg` via la fonction `onepkg` | lecture seule ; MPL-2.0 (copyleft par fichier : OK comme dépendance, à autoriser dans `deny.toml`) ; ancien avis de traversée de chemin (corrigé en 1.1.1) |
| API Microsoft Graph | complet | compte Microsoft + réseau : interdit par le prompt |
| Demander un export PDF/DOCX à l'utilisateur | simple | perte de structure, pénible |

## Décision
`onenote_parser` ≥ 2.1 avec la fonction `onepkg`. Conversion en Markdown : pages → notes, sections → dossiers, images et pièces jointes → `attachments/`.

## Conséquences
- Le rapport d'import liste ce qui n'est pas converti : encre (dessin à main levée), mises en page libres (blocs positionnés), équations, enregistrements audio intégrés selon le cas.
- Encre : option future → convertir en `*.drawing.svg` si les données de traits sont lisibles.
- Tests avec de vrais carnets d'exemple (à créer, sans données personnelles) dans `tests/fixtures/onenote/`.
- Chemins des sections et pages assainis (voir SECURITE.md §5).
