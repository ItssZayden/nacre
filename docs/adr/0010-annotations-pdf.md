# ADR-0010 : Annotations PDF dans un fichier à côté
- Statut : proposé (décision déjà prise dans le prompt)
- Date : 2026-11-27

## Contexte
Surligner et commenter un PDF sans jamais le modifier. Phase 3.

## Décision
- Affichage : `pdfjs-dist` (Apache-2.0, ~133 Ko gzip + un worker) chargé à la demande, avec sa couche texte, `isEvalSupported: false`.
- Annotations : `fichier.pdf.annotations.json` à côté du PDF.

```json
{
  "format": 1,
  "pdf_sha256": "…",
  "annotations": [
    { "id": "01JD…", "page": 3, "kind": "highlight", "color": "yellow",
      "rects": [[72.0, 540.2, 310.5, 552.8]],
      "quote": "texte surligné", "comment": "à revoir", "created": "2026-11-27T10:00:00Z" }
  ]
}
```

- Coordonnées en points PDF (indépendantes du zoom). `quote` permet de retrouver l'annotation si le PDF change (empreinte différente → recherche du texte).
- Liens : `[[fichier.pdf#page=3]]` et `[[fichier.pdf#^01JD…]]` (une annotation).

## Conséquences
- Lisible par d'autres outils ; export futur possible en annotations PDF standard (sur une **copie**).
- Annotations incluses dans la recherche plein texte (champ `body` d'un document virtuel lié au PDF).
