# ADR-0011 : Nouvelle crate `nacre-markdown`
- Statut : proposé (ajout par rapport au prompt)
- Date : 2026-11-27

## Contexte
L'index, la recherche, l'export, l'import et les tâches doivent tous extraire liens, blocs, tags, tâches et frontmatter. `nacre-core` doit rester sans I/O et petit.

## Options
| Option | Pour | Contre |
|---|---|---|
| **Crate dédiée `nacre-markdown`** | un seul parseur, testé et benchmarké une fois | une crate de plus |
| Dans `nacre-core` | moins de crates | `core` grossit, dépend de `comrak` |
| Dans `nacre-index` | proche de l'usage | l'export dépendrait de l'index |

## Décision
`nacre-markdown`, dépend seulement de `nacre-core`. Deux niveaux :
1. **Extracteur rapide** maison (une passe, `memchr`, sans arbre) pour l'indexation : liens, tags, tâches, blocs, titres. Objectif : > 200 Mo/s.
2. **AST complet** `comrak` + extensions Obsidian, pour l'export seulement.

## Conséquences
- Les deux niveaux doivent être d'accord : test `proptest` qui compare les liens trouvés par 1 et par 2.
