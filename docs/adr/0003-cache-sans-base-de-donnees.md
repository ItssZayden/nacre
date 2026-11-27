# ADR-0003 : Cache jetable sans base de données
- Statut : proposé
- Date : 2026-11-27

## Contexte
Démarrage < 300 ms avec 10 000 notes. Relire et parser 10 000 fichiers prend trop de temps. Le prompt interdit une base de données comme stockage, et cite `bincode`/`rkyv`.

## Options
| Option | Pour | Contre |
|---|---|---|
| **`rkyv` ≥ 0.8.18 + `mmap`** | lecture zéro copie (quelques ms), aucune dépendance native | format lié à nos structures (acceptable : cache jetable) ; 5 avis mémoire en 2026, tous corrigés en 0.8.17 → **toujours valider** l'archive |
| `postcard` | maintenu, compact, simple | désérialisation complète : ~50 à 100 ms pour 10 000 notes (à mesurer) |
| `bincode` | simple | **écarté** : projet arrêté, avis RUSTSEC-2025-0141 « unmaintained », la 3.0.0 ne contient aucun code |
| SQLite comme cache | requêtes flexibles | dépendance C, ressemble à une base de données (confusion avec le principe) |

## Décision
`rkyv` avec validation (`bytecheck`). Repli sur `postcard` si `rkyv` pose problème. Un benchmark compare les deux en tâche 1.3.

## Conséquences
- En-tête versionné ; toute différence → reconstruction silencieuse en fond.
- Écriture du cache : à la fermeture et toutes les 5 minutes si changé (écriture atomique).
- Supprimer `.nacre/cache/` ne perd aucune donnée (test automatique).
- `cargo deny` impose `rkyv >= 0.8.18`.
