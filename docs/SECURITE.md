# Sécurité

> Statut : proposition (phase 0).

## 1. Modèle de menaces simple

| # | Menace | Exemple | Protection |
|---|---|---|---|
| M1 | Vol ou perte de l'appareil, disque lu par un tiers | portable volé | coffre chiffré (phase 2) ; sinon, chiffrement disque de l'OS (documenté) |
| M2 | Contenu malveillant dans une note | `<script>` dans du HTML, lien `javascript:`, SVG piégé | rendu nettoyé (`ammonia` côté Rust, DOMPurify côté front), CSP stricte |
| M3 | Archive d'import piégée | ZIP Notion avec `../../.bashrc`, bombe de décompression | chemins normalisés et confinés, limites de taille et de nombre de fichiers |
| M4 | Mermaid / SVG / PDF qui exécute du code | diagramme avec code injecté | Mermaid dans une iframe `sandbox` sans `allow-same-origin` ; pdf.js avec `isEvalSupported: false` |
| M5 | Fuite réseau | une image distante `![](https://…)` trahit l'ouverture d'une note | images distantes **bloquées par défaut**, activables par l'utilisateur |
| M6 | Extension navigateur abusée | une page web envoie des commandes à Nacre | Native Messaging seulement ; l'hôte accepte une liste fermée d'actions (« ajouter à Inbox ») ; ID d'extension vérifié |
| M7 | Modèle téléchargé altéré | Whisper ou embeddings remplacés | URL fixe en HTTPS + empreinte SHA-256 inscrite dans le binaire |
| M8 | Mise à jour malveillante | faux serveur de mise à jour | signature du plugin updater de Tauri (clé publique dans le binaire) |
| M9 | Fuite de secrets | mot de passe dans les logs, en swap | `secrecy` + `zeroize`, pas de secret dans `tracing`, pas de `Debug` sur les secrets |
| M10 | Dépendance compromise | crate piratée | `cargo deny`, `Cargo.lock` versionné, `cargo vet` à étudier |

Hors périmètre : un attaquant qui contrôle déjà la session de l'utilisateur pendant que le coffre est ouvert (keylogger, lecture de la mémoire). Le guide utilisateur le dit clairement.

## 2. Durcissement de Tauri

- **Capabilities Tauri 2** : la fenêtre principale a seulement les commandes Nacre. Pas de plugin `fs` ni `shell` exposé au front.
- **CSP** : `default-src 'self'; img-src 'self' asset: data: blob:; style-src 'self' 'unsafe-inline'; script-src 'self'; connect-src ipc: http://ipc.localhost; frame-src 'self' blob:`. Aucune origine distante.
- Accès aux pièces jointes par le protocole `asset:` limité au dossier du coffre ouvert (scope dynamique).
- Liens externes : ouverts dans le navigateur de l'OS après confirmation si le schéma n'est pas `http(s)` ou `mailto`.
- `#![forbid(unsafe_code)]` dans toutes nos crates.

## 3. Coffre chiffré (phase 2)

### 3.1 Hiérarchie des clés

```
mot de passe ──Argon2id(sel, m, t, p)──► KEK_mdp ──┐
                                                    ├─ enveloppe ─► clé maîtresse (32 octets aléatoires)
clé de récupération ──Argon2id──► KEK_recup ───────┘                     │
                                                                          ├─ HKDF-SHA256("nacre file v1") ─► clé fichiers
                                                                          └─ HKDF-SHA256("nacre names v1") ─► clé noms (si option)
```

- La clé maîtresse est enveloppée **deux fois** : une fois par le mot de passe, une fois par la clé de récupération.
- Changer le mot de passe = ré-envelopper la clé maîtresse. Aucun fichier n'est re-chiffré.
- Clé de récupération : 24 mots (BIP-39, liste de mots publique) ou 32 caractères base32 groupés. Affichée une seule fois.
- Paramètres Argon2id calibrés à la création (~0,5 s sur la machine), minimum `m = 64 Mio, t = 3, p = 1`. Enregistrés avec le sel.

### 3.2 `vault.key.json`

```json
{
  "format": 1,
  "kdf": { "alg": "argon2id", "v": 19, "m_kib": 65536, "t": 3, "p": 1 },
  "slots": [
    { "kind": "password", "salt": "base64…", "nonce": "base64…", "wrapped_key": "base64…" },
    { "kind": "recovery", "salt": "base64…", "nonce": "base64…", "wrapped_key": "base64…" }
  ],
  "options": { "encrypt_names": false }
}
```

L'enveloppe utilise XChaCha20-Poly1305. Un mauvais mot de passe échoue à la vérification du tag : pas besoin de stocker une empreinte du mot de passe.

## 4. Format d'un fichier chiffré (v1)

Chaque fichier (note, pièce jointe, instantané) devient `nom.ext.nacre` (ou un nom chiffré, voir 4.2).

### 4.1 Petits fichiers (< 1 Mio) : un seul bloc

```
octets  contenu
0..6    magique "NACREC" (6 octets ASCII)
6       version = 1
7       mode = 0 (bloc unique)
8..32   nonce XChaCha20 (24 octets, aléatoire à chaque écriture)
32..    texte chiffré + tag Poly1305 (16 octets)
```

Données associées (AAD) = en-tête (octets 0..32) + **chemin relatif du fichier**. Si quelqu'un échange deux fichiers sur le disque, le déchiffrement échoue.

> Point ouvert : avec le chemin dans l'AAD, un renommage oblige à re-chiffrer le fichier. C'est rapide (un fichier), mais il faut le savoir. Alternative : mettre le `NoteId` dans l'AAD.

### 4.2 Gros fichiers (pièces jointes, vidéos) : flux par segments

Mode 1 = « STREAM » (construction de Hoang-Reyhanitabar-Rogaway-Vizár, comme `age`) : segments de 64 Kio, chacun chiffré avec un nonce dérivé (préfixe aléatoire + compteur + drapeau « dernier segment »). Avantages : lecture d'une partie d'une vidéo sans tout déchiffrer, mémoire constante. La crate `aead` fournit `stream::EncryptorBE32`.

### 4.3 Noms de fichiers et dossiers : décision à prendre

| Option | Avantage | Inconvénient |
|---|---|---|
| A. Noms en clair (recommandé pour v1) | arbre lisible, simple, rapide, compatible outils de synchro | les titres des notes et la structure fuient |
| B. Noms chiffrés (AES-SIV / XChaCha + base32) | rien ne fuit sauf la taille et le nombre | complexe, noms longs (limite 255 octets), pas de lecture partielle de l'arbre |

Décision (validée le 2026-11-27) : **A en phase 2**, option B étudiée plus tard. Le guide utilisateur explique la fuite.

### 4.4 Index et cache d'un coffre chiffré

Recommandation (voir [ADR-0012](adr/0012-index-coffre-chiffre.md)) : index **en mémoire seulement**. L'index mémoire de 10 000 notes se reconstruit en ~1 à 2 s (déchiffrement parallèle). Tantivy utilise `RamDirectory`. Rien de clair sur le disque, aucune clé de plus à gérer. Si la mesure dépasse le budget, passer au cache chiffré (fichier unique `cache.nacre`).

### 4.5 Verrouillage

- Verrouillage manuel, et automatique après N minutes d'inactivité (réglable).
- Au verrouillage : la clé maîtresse est effacée (`zeroize`), les tampons de notes vidés, l'index mémoire libéré, l'UI vidée.
- Limite connue (documentée) : la WebView garde du texte en mémoire JavaScript qu'on ne peut pas effacer de façon garantie. On recharge la WebView au verrouillage pour limiter ce risque.

## 5. Import : règles

- Chaque chemin d'archive est normalisé (`..`, chemins absolus, lettres de lecteur, liens symboliques refusés).
- Le chemin final doit rester **dans** le dossier cible (vérifié après normalisation).
- Limites : taille décompressée totale (défaut 10 Go), taux de compression (> 100:1 suspect), nombre de fichiers.
- Tests avec des archives piégées dans `tests/fixtures/malicious/`.

## 6. Réseau

Nacre n'ouvre **aucune** connexion sans action explicite. Liste exhaustive des connexions possibles, chacune derrière un accord :
1. vérification de mise à jour (si acceptée) ;
2. téléchargement d'un modèle (embeddings, Whisper) ;
3. images distantes dans une note (si activé) ;
4. ouverture d'un lien dans le navigateur de l'OS.

Un test CI lance l'application sous un pare-feu qui bloque tout et vérifie qu'aucune tentative de connexion n'a lieu au démarrage.

## 7. Divulgation des failles

`SECURITY.md` : adresse de contact (à fournir par toi), délai de réponse, versions supportées. Utiliser les « GitHub Security Advisories » privées.
