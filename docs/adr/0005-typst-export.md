# ADR-0005 : Typst intégré pour PDF et PNG
- Statut : proposé (décision déjà prise dans le prompt)
- Date : 2026-11-27

## Contexte
Export PDF de qualité, < 1 s pour 10 pages, sans programme externe, avec thèmes et numéros de page.

## Options
| Option | Pour | Contre |
|---|---|---|
| **Typst (crates `typst`, `typst-pdf`, `typst-render`, 0.15)** | qualité typographique, rapide, thèmes = fichiers `.typ` lisibles, PNG via `typst-render` | API 0.x (changements cassants à chaque version) ; ajoute du poids au binaire (compilateur + polices) ; Apache-2.0 (fichier NOTICE à garder) |
| Impression PDF de la WebView | gratuit, rendu = HTML | pas d'API d'impression PDF fiable sur toutes les WebView, pas de numéros de page propres |
| `printpdf` / `genpdf` | petit | mise en page à écrire à la main |
| Pandoc / LaTeX externe | référence | programme externe, énorme |

## Décision
Typst intégré, version **épinglée** (`=0.15.x`). Pipeline : Markdown → AST `comrak` → source Typst (code généré, échappé) → PDF / PNG.

## Conséquences
- Un trait `World` maison : polices embarquées (2 ou 3 familles libres, sous-ensembles), images lues depuis le coffre, aucun accès réseau (pas de paquets `@preview` téléchargés).
- Initialisation paresseuse : Typst n'est chargé qu'au premier export.
- Taille : mesurer l'impact sur l'installateur dès la tâche 1.9. Si le budget de 20 Mo saute, option : polices téléchargées à la demande.
- Mise à jour de Typst = tâche dédiée avec tests `insta`.
- Tout texte utilisateur passe par une fonction d'échappement testée (`proptest`) : une note ne doit jamais injecter du code Typst.
