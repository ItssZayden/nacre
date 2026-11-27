# ADR-0006 : Fusion des modifications concurrentes — CRDT Yrs ou fusion à 3 voies
- Statut : **accepté — option C** (fusion à 3 voies d'abord, Yrs plus tard seulement si besoin)
- Date : 2026-11-27 (validé le 2026-11-27)

## Contexte
Trois cas à couvrir, sans perte :
1. même note dans deux fenêtres ou panneaux ;
2. note modifiée dans Nacre **et** dans un éditeur externe ;
3. coffre synchronisé par l'utilisateur (Syncthing, cloud, USB) → copies de conflit (`note.sync-conflict-….md`, `note (conflicted copy).md`).

Contrainte : coût nul sur la frappe (< 8 ms).

### Observation clé
- **Cas 1** : rien à fusionner si toutes les vues partagent **un seul** état dans le processus. C'est notre architecture (ARCHITECTURE.md §3.3).
- **Cas 2** : l'éditeur externe écrit du texte brut. Un CRDT ne sait pas ce qu'il a fait : il faut **calculer un diff** entre la base et le nouveau fichier. C'est exactement une fusion à 3 voies.
- **Cas 3** : deux fichiers texte, il faut un ancêtre commun. Le CRDT aide **seulement si** `.nacre/crdt/` est aussi synchronisé et à jour sur les deux appareils. Sinon, il faut aussi un diff.

## Options

### Option A — Fusion à 3 voies basée sur une « base »
- Pour chaque note ouverte ou récemment écrite, Nacre garde la **base** : le dernier contenu qu'il a lu ou écrit (`.nacre/merge/<NoteId>.base.md`, ou en mémoire).
- Changement externe → `merge3(base, version_nacre, version_disque)` avec `diffy` (MIT/Apache) ou `similar` 3.x (Apache-2.0). Diff par lignes, puis par mots pour les lignes en conflit.
- Copie de conflit de synchro → ancêtre = l'instantané le plus récent **antérieur aux deux** versions, sinon la base, sinon fusion à 2 voies marquée.
- Conflit réel (même ligne modifiée des deux côtés) : on garde **les deux** textes avec des marqueurs lisibles + alerte dans l'UI. Jamais de perte.
- Coût sur la frappe : **zéro**. Stockage : un fichier texte par note.

### Option B — CRDT Yrs (0.28, MIT)
- Chaque note ouverte a un `Y.Doc` ; chaque frappe devient une opération ; état dans `.nacre/crdt/<NoteId>.ydoc` (format binaire Yjs v1, documenté par Yjs).
- Changement externe → diff → opérations Yrs (comme A, avec une couche en plus).
- Copies de conflit → fusion parfaite **si** les états CRDT des deux appareils sont là.
- Coûts : quelques µs par frappe (acceptable), mais l'historique grossit (tombes) : une note de 100 000 mots éditée longtemps peut peser plusieurs Mo → compaction nécessaire. Deux sources de vérité possibles (`.md` et `.ydoc`) à garder cohérentes.

### Option C — A maintenant, B plus tard si besoin
A en phase 2 derrière un trait `MergeStrategy`. Yrs seulement si les tests de charge montrent des pertes ou trop de conflits. C'est aussi la voie vers une future synchro temps réel.

## Décision
**Option C**, validée le 2026-11-27.

## Justification
**Option C.** A couvre les trois cas sans perte, sans coût sur la frappe, avec un format trivial. Le prompt exige « CRDT `Yrs` (demandé) » : ce serait un **écart volontaire**, d'où ta validation.

Conséquence : la crate `nacre-crdt` devient `nacre-merge`.

## Tests prévus (quelle que soit l'option)
- `proptest` : pour toute base B et modifications aléatoires X et Y sur des zones disjointes, la fusion contient toutes les modifications de X et de Y ; sur des zones communes, les deux textes restent présents.
- Scénarios : éditeur externe pendant la frappe ; Syncthing simulé ; 1 000 fusions sur une note de 100 000 mots (temps mesuré).
