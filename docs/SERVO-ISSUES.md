# Issues Servo : export et analyse

## Ce qui a été téléchargé

- **17 300 issues** de `servo/servo` (ouvertes et fermées), numéros 1 à 51258, exportées par l'API GraphQL GitHub le 31/12/2026.
- **2 924 ouvertes**, **14 376 fermées** (COMPLETED 13 278, NOT_PLANNED 903, DUPLICATE 195).
- Scripts : `scripts/fetch_issues.py` (reprise après interruption) et `scripts/analyze_issues.py`.
- Données complètes : `D:\Téléchargements\Servo\data\issues.jsonl` (1 ligne JSON par issue) et `data\issues.csv` (tableau lisible). Le résumé statistique complet est dans `data\SUMMARY.md` et `docs/servo-issues-summary.md`.

## Chiffres clés (issues ouvertes)

| Thème | Label ou titre | Ouvertes |
|---|---|---:|
| DOM | `A-content/dom` | 320 |
| Script | `A-content/script` | 299 |
| Bindings | `A-content/bindings` | 155 |
| Réseau | `A-network` | 152 |
| Tests | `A-testing` | 113 |
| Média | `A-content/media` | 107 |
| WebGL | `A-content/webgl` | 102 |
| CSS | `A-content/css` | 84 |
| Layout (non classé) | `A-layout/uncategorized` | 66 |
| Embedding | `A-embedding` | 64 |
| DevTools | `A-devtools` | 64 |
| Servoshell | `A-servoshell` | 63 |
| Sécurité | `A-security` | 44 |
| WebXR | `A-webxr` | 44 |
| Accessibilité | `A-accessibility` | 39 |
| WebGPU | `A-content/webgpu` (label de zone) / titres « webgpu » | 26 / 21 |
| WebRTC | `A-content/webrtc` | 12 |
| Stockage | `A-storage` | 10 |
| Formulaires | `A-forms` | 8 |
| Multidisciplinaire | `A-multiprocess` | 3 |
| Extensions | `A-extensions` (absent) | 0 |
| Bon premier ticket | `good first issue` | 5 |
| Performance | `I-perf-slow` | 161 |
| Paniques | `I-panic` | 91 |
| Crashs | `I-crash` | 44 |
| Intermittents | `I-intermittent` | 138 |

Recherches par titre : « sandbox » 16 ouvertes (64 au total), « process » 28 (92), « https » 39 (229), « webrtc » 9 (5), « accessibility » 17 (13), « devtools » 49 (168), « download » 6 (55), « pdf » 2 (7), « csp » 16 (34), « tracking » 26 (14), « phishing » 1 (#32443), « adblock » 1 (#45934, Integrate adblock-rust), « fuzz » 1 (#45946, Automated Fuzzing), « webextension » 0.

Quelques issues ouvertes marquantes :
- #12868 — *Enable sandboxing and multiprocess by default*
- #913 — *Act on iframe sandboxing restrictions*
- #12791 — *Crash with sandboxing enabled on linux* ; #12840 — *Assertion failed (unshare)…*
- #45934 — *Integrate adblock-rust* ; #22404 — *Tracking protection* ; #14307 — *Implement content blocking in fetch*
- #6098 — *Get pdf.js working in Servo* ; #38812 — *Display pdfs on servoshell with legacy pdf.js viewer*
- #32443 — *Minibrowser: Hiding URL bar in fullscreen is a phishing risk*
- #45946 — *Automated Fuzzing*
- #34685 — *« Allow certificate temporarily » button is broken*
- #40210 — *servoshell cannot download nightly of servo* ; #43421 — *Progressive downloading interferes with media playback…*

## Ce que Burn.st a fait avec ces issues

L'analyse des issues a guidé les priorités : sécurité (`A-security`, sandbox, HTTPS/certificats), réseau/tracking, téléchargements, embedding/servoshell, accessibilité et performance. Aucune issue n'a été modifiée ni commentée : la charte Servo interdit les contributions assistées par IA sur le dépôt amont, et corriger 2 924 issues relève de plusieurs années d'équipe moteur. Le détail des manques par rapport à Chromium est dans [CHROMIUM-GAP.md](CHROMIUM-GAP.md).

## Reproduire

```powershell
# Depuis D:\Téléchargements\Servo\burn.st (gh authentifié)
# Par défaut les scripts lisent/écrivent dans le dossier voisin ..\data
# (surcharge possible avec $env:BURNST_ISSUES_DIR = "D:\chemin\data")
python scripts\fetch_issues.py      # reprend là où il s'est arrêté, écrit ..\data\issues.jsonl
python scripts\analyze_issues.py    # régénère ..\data\issues.csv et ..\data\SUMMARY.md
```

L'export complet (37 Mo) n'est pas versionné dans `burn.st` : il reste dans `D:\Téléchargements\Servo\data`. Le fichier `docs/servo-issues-summary.md` en est un instantané.
