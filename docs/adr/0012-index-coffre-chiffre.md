# ADR-0012 : Index d'un coffre chiffré en mémoire
- Statut : proposé
- Date : 2026-11-27

## Contexte
Le prompt demande de choisir : index du coffre chiffré en mémoire seulement, ou chiffré sur disque.

## Options
| Option | Démarrage (10 000 notes) | Sécurité | Complexité |
|---|---|---|---|
| **En mémoire seulement** | déchiffrer + indexer tout : ~1 à 2 s en fond (l'éditeur s'ouvre avant) | rien sur disque | faible |
| Cache chiffré sur disque | ~50 ms (un fichier à déchiffrer) | dépend du chiffrement du cache | moyenne : Tantivy écrit plein de fichiers → `Directory` chiffré maison |

## Décision
En mémoire seulement en phase 2. On déchiffre d'abord la dernière note ouverte : l'éditeur reste instantané. La recherche affiche « indexation » pendant 1 à 2 s.

## Conséquences
- Dans un coffre chiffré, l'objectif de 300 ms vaut pour l'éditeur, pas pour la recherche complète. Limite documentée.
- Si les mesures déçoivent : cache unique `cache.nacre` (index mémoire `rkyv` chiffré), Tantivy toujours en RAM.
