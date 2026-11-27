# ADR-0009 : Extension navigateur par Native Messaging
- Statut : proposé (décision déjà prise dans le prompt)
- Date : 2026-11-27

## Contexte
L'extension (Chrome, Firefox, Edge) envoie une page, une sélection ou un lien à Nacre, sans serveur HTTP local. Phase 3.

## Options
| Option | Pour | Contre |
|---|---|---|
| **Native Messaging** | pas de port ouvert, le navigateur lance l'hôte, seule l'extension autorisée parle | un manifeste d'hôte par navigateur (registre Windows, JSON sous macOS/Linux) |
| Serveur HTTP local | simple | n'importe quel site peut tenter de l'appeler ; interdit par le prompt |
| Schéma d'URL `nacre://` | aucun manifeste | taille limitée, pas de réponse, confirmation du navigateur à chaque fois |

## Décision
Native Messaging. Un petit binaire hôte `nacre-native-host` reçoit le message JSON (stdin, longueur sur 4 octets), le valide, et le transmet à Nacre par un canal local (named pipe sous Windows, socket Unix ailleurs) protégé par un jeton. Si Nacre est fermé, l'hôte écrit dans `Inbox.md` directement (écriture atomique).

## Conséquences
- L'installateur enregistre les manifestes (`allowed_origins` = ID fixe de l'extension).
- Conversion HTML → Markdown dans l'extension (Readability + Turndown).
- Actions acceptées : `append_inbox`, `create_note`. Rien d'autre.
- Pas de version mobile.
