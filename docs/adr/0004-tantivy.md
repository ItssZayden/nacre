# ADR-0004 : Tantivy pour le plein texte
- Statut : proposé
- Date : 2026-11-27

## Contexte
Recherche plein texte < 30 ms sur 10 000 à 50 000 notes, phrases exactes, surlignage.

## Options
| Option | Pour | Contre |
|---|---|---|
| **Tantivy 0.27** | très rapide, positions (phrases), surlignage, mature, MIT | +3 à 5 Mo au binaire (à mesurer), index sur disque |
| Index inversé maison | petit | des mois de travail pour égaler Tantivy |
| Recherche linéaire en mémoire (`memchr`) | simple, zéro index | ~100 à 300 ms sur 50 000 notes ; mémoire = tout le texte |
| `milli` (Meilisearch) | tolérance aux fautes | lourd, basé sur LMDB (C) |

## Décision
Tantivy pour le texte. Les filtres structurés restent dans l'index mémoire (voir MODELE-DONNEES.md §4).

## Conséquences
- La recherche floue des **titres** (ouverture rapide) n'utilise pas Tantivy : `nucleo-matcher` (celui de l'éditeur Helix) sur la liste des titres en mémoire.
- Index dans `.nacre/cache/tantivy/` (jetable) ; en `RamDirectory` pour un coffre chiffré.
