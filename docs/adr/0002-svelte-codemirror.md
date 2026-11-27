# ADR-0002 : Svelte 5 + CodeMirror 6
- Statut : proposé (décision déjà prise dans le prompt)
- Date : 2026-11-27

## Contexte
L'éditeur doit tenir 8 ms par frappe sur une note de 100 000 mots, avec un rendu en direct style Obsidian et un mode Vim.

## Options éditeur
| Option | Pour | Contre |
|---|---|---|
| **CodeMirror 6** | rendu virtualisé, texte = Markdown brut (pas de conversion), parse incrémental Lezer, mode Vim mûr, c'est ce qu'utilise Obsidian | le rendu en direct est à construire (décorations) |
| ProseMirror / Tiptap / Milkdown | WYSIWYG confortable | modèle en arbre : aller-retour Markdown imparfait (perte de mise en forme), plus lent sur de très gros documents |
| Lexical | rapide | même problème d'aller-retour Markdown |

## Options UI
Svelte 5 (runes) : compile en JS minimal, pas de DOM virtuel, petit bundle. Solid serait équivalent en vitesse ; Svelte est plus lisible pour un débutant.

## Décision
CodeMirror 6 + Svelte 5 + Vite. Types TypeScript générés depuis Rust (`specta` + `tauri-specta`).

## Conséquences
- Le rendu en direct est un ensemble d'extensions CodeMirror maison (`ui/src/editor/live-preview/`), une par élément (titres, liens, tâches, tableaux, callouts…).
- Les tableaux éditables sont le point le plus difficile : widget de bloc qui remplace le tableau hors curseur. Tâche dédiée et tests.
- On peut s'inspirer de projets open source, sans copier de code sous licence incompatible.
