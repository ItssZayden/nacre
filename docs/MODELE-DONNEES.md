# Modèle de données

> Statut : proposition (phase 0).

Règle d'or : **les fichiers du coffre sont la seule source de vérité.** Tout le reste (index, cache, état de fusion) se reconstruit depuis ces fichiers. Exceptions : les instantanés, la corbeille et les données de révision des flashcards. Ce sont des données utilisateur, mais dans des formats ouverts.

## 1. Le coffre sur le disque

```
MonCoffre/
├─ **/*.md                     notes (source de vérité)
├─ **/*.canvas                 JSON Canvas (phase 2)
├─ **/*.view.toml              vues base de données (phase 2)
├─ attachments/                pièces jointes (nom configurable)
├─ templates/                  modèles (phase 2)
└─ .nacre/
   ├─ config.toml              réglages du coffre (versionné, lisible)
   ├─ cache/                   JETABLE : supprimable à tout moment
   │  ├─ index.rkyv            instantané de l'index mémoire
   │  ├─ tantivy/              index plein texte
   │  └─ thumbs/               miniatures d'images
   ├─ snapshots/<NoteId>/      historique (zstd)
   ├─ merge/                   base de fusion par note (voir ADR-0006)
   ├─ trash/                   corbeille
   ├─ srs/                     révisions flashcards (phase 3)
   └─ vault.key.json           coffre chiffré seulement (phase 2)
```

Nacre ignore aussi `.obsidian/`, `.git/`, `.trash/` et les motifs de `config.toml` (`ignore = [...]`).

## 2. Une note

### 2.1 Fichier

- Encodage UTF-8. Fins de ligne conservées telles quelles (LF ou CRLF : on ne change pas le fichier sans raison).
- Frontmatter YAML optionnel entre deux lignes `---`.
- Le corps est du Markdown GFM + extensions Obsidian.

### 2.2 Identité d'une note : `NoteId`

Le prompt demande un ULID dans le frontmatter. Problème : ajouter `id:` à chaque note **modifie les fichiers** d'un coffre Obsidian ouvert directement. Décision (validée le 2026-11-27) :

- Nacre **n'écrit pas** d'`id` de lui-même dans une note existante.
- Nacre écrit un `id` seulement quand il en a besoin de façon durable : création d'une note par Nacre, premier instantané, premier lien vers un bloc depuis une autre note.
- Sans `id` dans le fichier, Nacre utilise un identifiant interne stable, gardé dans le cache et suivi lors des renommages faits *dans* Nacre.

### 2.3 Frontmatter reconnu

| Clé | Type | Rôle |
|---|---|---|
| `id` | ULID (chaîne) | identité stable |
| `tags` | liste ou chaîne | tags |
| `aliases` | liste | autres noms pour les wikilinks (compatible Obsidian) |
| `created` | date ISO 8601 | création (sinon : date du fichier) |
| autres | libre | propriétés pour les vues et `prop:` |

Types de propriétés déduits : texte, nombre, booléen, date, liste. Une propriété inconnue est conservée **exactement** à la réécriture (on modifie le YAML de façon chirurgicale, pas en re-sérialisant tout le bloc).

### 2.4 Éléments extraits du corps

| Élément | Syntaxe | Notes |
|---|---|---|
| Lien | `[[Note]]`, `[[Note\|alias]]`, `[[Note#Titre]]`, `[[Note#^bloc]]` | résolution : chemin exact, puis nom unique, puis alias |
| Intégration | `![[image.png\|300]]`, `![[Note]]` | |
| Lien Markdown | `[texte](chemin.md)` | aussi indexé comme lien |
| Bloc | `^id-bloc` en fin de paragraphe | id : 6 caractères `[a-z0-9]` générés |
| Tag | `#tag`, `#tag/sous-tag` | pas dans le code ni les titres `#` |
| Tâche | `- [ ] texte 📅 2026-12-01 ⏫` ou `due:… priority:… remind:…` | voir 2.5 |
| Titre | `#` à `######` | plan + liens `#Titre` |

### 2.5 Tâches : quelle syntaxe Nacre écrit-il ?

Nacre **lit** les deux syntaxes. Il doit en **écrire** une quand l'utilisateur fixe une date dans l'interface. Proposition : écrire la syntaxe emoji (compatible plugin Tasks d'Obsidian), configurable dans `config.toml` (`tasks.write_format = "emoji" | "text"`).

| Champ | Emoji | Texte |
|---|---|---|
| échéance | `📅 2026-12-01` | `due:2026-12-01` |
| rappel | `⏰ 2026-11-30 09:00` | `remind:2026-11-30T09:00` |
| priorité haute / moyenne / basse | `⏫` / `🔼` / `🔽` | `priority:high/medium/low` |
| terminée le | `✅ 2026-11-28` | `done:2026-11-28` |

## 3. Index en mémoire (`nacre-index`)

Objectif : répondre en microsecondes aux rétroliens, à l'autocomplétion et aux filtres.

```rust
// Esquisse, pas le code final.
struct VaultIndex {
    notes:      Vec<NoteMeta>,              // indexé par NoteKey (u32)
    by_path:    HashMap<Box<str>, NoteKey>,
    by_name:    HashMap<Box<str>, SmallVec<[NoteKey; 1]>>, // nom sans extension, minuscule
    links_out:  Vec<Vec<LinkRef>>,           // par note
    links_in:   Vec<Vec<NoteKey>>,           // rétroliens, recalculés à la volée
    tags:       HashMap<Box<str>, RoaringBitmap>, // tag → ensemble de notes
    tasks:      Vec<TaskRef>,
    props:      HashMap<Box<str>, HashMap<PropValue, RoaringBitmap>>,
}
struct NoteMeta { path, title, id: Option<Ulid>, mtime, size, hash: u64, words: u32, headings, blocks }
```

- `NoteKey` = entier `u32` compact. On ne copie pas les chaînes partout.
- Ensembles de notes en `roaring` (bitmaps compressées) : intersections `tag:` ∩ `path:` très rapides.
- Mémoire estimée : environ 2 à 4 Ko par note → 20 à 40 Mo pour 10 000 notes. À mesurer.

### Cache sur disque

- Fichier `index.rkyv` : l'index sérialisé avec `rkyv` (lecture zéro copie via `mmap`). `bincode` est écarté : voir le rapport d'audit des crates dans [RISQUES.md](RISQUES.md).
- En-tête : version du format, version de Nacre, empreinte de la config. Si une valeur change → cache ignoré et reconstruit.
- Validation au démarrage, en fond : comparer `(taille, mtime)` de chaque fichier avec le cache. Si différent, relire et comparer le `hash` (xxh3) avant de réindexer.

## 4. Schéma Tantivy (`nacre-search`)

| Champ | Type Tantivy | Options |
|---|---|---|
| `key` | u64 | FAST, STORED (lien vers `NoteKey`) |
| `path` | text | tokeniseur `raw` + préfixes (pour `path:cours/`) |
| `title` | text | tokeniseur multilingue + `ngram` pour le flou, boost ×3 |
| `body` | text | tokeniseur simple + minuscule + suppression des accents (`AsciiFolding`), positions (phrases exactes) |
| `tags` | text | `raw`, multi-valué |
| `created`, `updated` | date | FAST, INDEXED |

Les filtres structurés (`prop:`, `task:`, `priority:`, `due:`, `has:task`) sont évalués par **l'index mémoire**, pas Tantivy. Tantivy ne fait que le texte. Le résultat final = intersection des deux.

Pas de racinisation (stemming) au départ : elle dépend de la langue et peut surprendre. Option à ajouter plus tard si on la demande.

## 5. Langage de requête

Grammaire (EBNF simplifiée) :

```
requete   = ou ;
ou        = et { "OR" et } ;
et        = unaire { unaire } ;              (* espace = ET *)
unaire    = [ "-" ] primaire ;
primaire  = "(" ou ")" | filtre | phrase | mot ;
filtre    = cle ":" valeur ;
cle       = "tag" | "path" | "title" | "prop" | "has" | "task"
          | "priority" | "due" | "created" | "updated" ;
valeur    = [ "<" | ">" | "<=" | ">=" ] ( mot | phrase | date | duree ) | nom "=" mot ;
duree     = nombre ( "d" | "w" | "m" ) ;     (* updated:7d *)
```

Le parseur ne plante jamais : une entrée invalide devient une recherche texte simple + un avertissement. Tests `proptest` : « tout texte produit une requête ou une erreur, jamais de panique » et « afficher(parser(x)) se re-parse à l'identique ».

## 6. Formats ouverts propres à Nacre

Chaque format a : un numéro de version, une spécification dans `docs/architecture/formats/`, et des tests d'aller-retour.

### 6.1 `config.toml`
```toml
format = 1
attachments_dir = "attachments"
ignore = ["node_modules/**"]
[tasks]
write_format = "emoji"
[snapshots]
max_size_mb = 500
[trash]
retention_days = 30
```

### 6.2 Instantanés
`.nacre/snapshots/<NoteId>/<horodatage-UTC>.md.zst` — le contenu brut de la note, compressé `zstd`. Le nom du fichier porte la date. Un fichier `index.json` à côté garde le chemin de la note à chaque instantané. Aucun format binaire maison : `zstd -d` suffit pour relire.

### 6.3 Corbeille
`.nacre/trash/<ULID>/` contient le fichier d'origine + `meta.json` :
```json
{ "format": 1, "original_path": "cours/rust.md", "deleted_at": "2026-11-27T10:00:00Z" }
```

### 6.4 Vue base de données (`*.view.toml`, phase 2)
```toml
format = 1
query = "path:projets/ has:prop:status"
layout = "kanban"            # table | kanban | list | calendar
group_by = "status"
[[columns]]
prop = "status"
[[columns]]
prop = "due"
sort = "asc"
```

### 6.5 Base de fusion (phase 2)
Décidé dans l'[ADR-0006](adr/0006-fusion-crdt-vs-3-voies.md) (fusion à 3 voies) : `.nacre/merge/<NoteId>.base.md` = dernier contenu écrit ou lu par Nacre. Simple fichier texte, jetable comme le cache : sans lui, la fusion utilise l'instantané le plus proche.

### 6.6 Fichiers chiffrés (phase 2)
Voir [SECURITE.md](SECURITE.md), section 4.
