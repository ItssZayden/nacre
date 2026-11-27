# ADR-0007 : Recherche sémantique locale
- Statut : proposé
- Date : 2026-11-27

## Contexte
Trouver des notes par le sens, hors ligne, sans ralentir le démarrage. Modèle téléchargé seulement après accord. Phase 3.

## Options moteur
| Option | Pour | Contre |
|---|---|---|
| **`candle` (Hugging Face, MIT/Apache)** | 100 % Rust, pas de binaire C++, compile pour mobile | un peu plus lent que ONNX Runtime sur CPU |
| `fastembed` (Apache-2.0), fonctions par défaut | API simple, modèles prêts | par défaut, tire `ort` (ONNX Runtime C++) et **télécharge ses binaires à la compilation** ; lourd, difficile sur mobile |
| `fastembed` avec le backend candle | API simple + pur Rust | dépend de la maturité de ce backend (à vérifier) |

## Options modèle (multilingue, petit)
- `multilingual-e5-small` (≈ 118 M paramètres, 384 dimensions) : bon en français.
- `paraphrase-multilingual-MiniLM-L12-v2` (384 dimensions) : plus ancien, solide.
Taille quantifiée : environ 120 Mo (à confirmer). Affichée avant téléchargement, SHA-256 vérifiée.

## Décision
`candle` direct (ou `fastembed` avec `default-features = false` + backend candle si mûr). Modèle par défaut : `multilingual-e5-small`.

- Découpage des notes en passages (~256 tokens), un vecteur par passage.
- Stockage : `.nacre/cache/embeddings.bin` (vecteurs `f32` ou `i8` quantifiés, en-tête versionné). Jetable.
- Recherche : force brute (produit scalaire) vectorisée. 10 000 notes × ~3 passages × 384 dims ≈ 11 M multiplications → < 5 ms. Index ANN (HNSW) seulement si un benchmark le justifie à 50 000 notes.
- Calcul en fond, basse priorité, seulement les notes modifiées, pause pendant la frappe.

## Conséquences
- Aucune dépendance C++ dans l'installateur.
- Le modèle n'est jamais dans l'installateur.
- Désactivable : désactiver supprime aussi le cache des vecteurs.
