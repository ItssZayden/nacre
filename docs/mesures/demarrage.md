# Mesure du démarrage — spike 1.0.3

- Date : 2026-11-27
- Machine : machine de référence (i7-1355U, 16 Go, NVMe, Windows 11), sur secteur, mode « Utilisation normale »
- WebView2 : 158.0.4370.33 · Tauri 2.12 · Svelte 5.59 · Vite 8.4
- Build : `cargo tauri build --no-bundle` (profil release : LTO fat, codegen-units 1)
- App mesurée : coquille vide (3 colonnes, aucun contenu), 13 Ko de JS gzip
- Script : `scripts/mesure-demarrage.ps1 -Runs 20`

## Résultats

| Mesure | min | médiane | p95 | Objectif (marge 20 %) |
|---|---|---|---|---|
| Externe : lancement → pixels | 534 ms | **576 ms** | 719 ms | 240 ms |
| Interne : `main` Rust → pixels | 486 ms | 528 ms | 671 ms | — |
| 1er lancement après compilation (le plus froid) | | 1 245 à 1 332 ms | | — |

Deuxième série (avec les étapes intermédiaires), médianes depuis le début de `main` :

| Étape | Médiane | Ce qui se passe avant |
|---|---|---|
| `setup` | 501 ms | Tauri crée la fenêtre **et** l'environnement WebView2 |
| `page_started` | 518 ms | la WebView commence à charger `index.html` |
| `page_finished` | 548 ms | HTML + CSS + JS chargés |
| pixels (`startup_ready`) | 563 ms | montage Svelte + 2 images peintes |

La deuxième moitié de cette série était plus lente (~850 ms) sans raison visible (machine sur secteur). Le bruit est donc fort : il faudra toujours 20 lancements ou plus.

### Autres chiffres

| Mesure | Résultat | Objectif |
|---|---|---|
| Mémoire au repos (60 s, Nacre + 6 processus WebView2) | **80 Mo** | < 150 Mo ✅ |
| Taille de l'exe | 4,1 Mo | installateur < 20 Mo ✅ (à confirmer avec le bundle) |
| Bundle JS de démarrage | 13 Ko gzip | < 250 Ko ✅ |

## Analyse

- **~90 % du temps est la création de WebView2** (≈ 450 à 500 ms), avant même que notre code front ne tourne. Notre partie (charger la page, monter Svelte, peindre) prend ≈ 60 ms.
- Ce coût ne vient pas de notre code : il est le même pour une app Tauri vide. On ne peut pas l'optimiser par du code applicatif.
- Conclusion : **l'objectif « < 300 ms à froid jusqu'à l'éditeur utilisable » est impossible avec Tauri 2 + WebView2 sur cette machine.** C'est le risque R1 de `docs/RISQUES.md`, maintenant confirmé.
- Le message `Failed to unregister class Chrome_WidgetWin_0` vient de WebView2 quand l'app quitte très vite (mode mesure). Il est sans effet.

## Réglages testés (2026-11-27 après-midi)

Mesures **entrelacées** (les variantes alternent à chaque tour) pour que le bruit touche toutes les variantes de la même façon. Attention : la machine était nettement plus lente l'après-midi (WebView2 ≈ 850 à 1 000 ms au lieu de ≈ 480 ms le matin), sans charge CPU visible (16 %). Seules les comparaisons *dans une même série* ont un sens.

| Réglage | Résultat |
|---|---|
| Tauri lui-même avant la fenêtre | **13 à 36 ms**. Rien à gagner de ce côté. |
| Options WebView2 (`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`) : `--disable-gpu`, réseau de fond / sync / extensions coupés, `--renderer-process-limit=1 --in-process-gpu` | 5 variantes, 12 tours : médianes de 1 261 à 1 348 ms. **Aucun effet mesurable**, les écarts restent dans le bruit. Non retenu. |
| Fenêtre créée à la main dans `setup` au lieu de la config | Même temps que la création automatique. |
| **Démarrage en deux temps** : fenêtre native vide (fond du thème) tout de suite, WebView ajoutée ensuite | **Retenu.** Fenêtre visible à 127 ms (repère interne) / **313 ms** (médiane externe, 15 tours). Avant : rien à l'écran avant ~1 070 ms. L'interface complète arrive au même moment (1 081 contre 1 066 ms). |

Le démarrage en deux temps a été vérifié par captures d'écran : à ~700 ms, la fenêtre « Nacre » est affichée avec son fond sombre ; l'interface apparaît ensuite.

Ce changement améliore le temps **ressenti** : l'utilisateur voit tout de suite que l'app démarre. Il ne change pas le temps jusqu'à l'éditeur utilisable, qui reste fixé par WebView2. Il demande la fonction `unstable` de Tauri (`Window::add_child`).

## Décision (2026-11-27)

**Option 1 retenue** : on garde Tauri et l'objectif est redéfini (voir PERFORMANCE.md §2 bis) :
- fenêtre visible < 300 ms ;
- éditeur utilisable au premier lancement < 600 ms ;
- lancements suivants quasi instantanés grâce au processus résident de la barre système.

## Pistes étudiées

1. **Redéfinir l'objectif et garder Tauri** : fenêtre visible tout de suite, éditeur utilisable < 600 ms à froid, et démarrage « à chaud » quasi instantané grâce au processus résident de la barre système (prévu en phase 2 pour les rappels).
2. **Essayer d'abord des réglages WebView2** (une demi-journée) : arguments du navigateur, dossier de données, création de la fenêtre avant la WebView. Gain espéré : 50 à 150 ms. Insuffisant seul pour 240 ms.
3. **Changer de framework** (interface 100 % native) : démarrage < 100 ms possible, mais il faudrait réécrire l'éditeur riche, Mermaid, pdf.js, et le mobile devient très difficile (voir ADR-0001).

Non mesuré : macOS (WKWebView) et Linux (WebKitGTK). À faire en CI ou sur une autre machine.
