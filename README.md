# Burn.st

[![CI](https://github.com/l1m00ns/burn.st/actions/workflows/ci.yml/badge.svg)](https://github.com/l1m00ns/burn.st/actions/workflows/ci.yml)
[![Licence : MPL-2.0](https://img.shields.io/badge/licence-MPL--2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-8%20crates-dea584?logo=rust&logoColor=white)](Cargo.toml)
[![Next.js 16](https://img.shields.io/badge/Next.js-16-000000?logo=nextdotjs&logoColor=white)](apps/web/package.json)
[![Statut : expérimental](https://img.shields.io/badge/statut-expérimental-ff6b35)](docs/SECURITY.md)

Navigateur expérimental en **Rust** construit sur le moteur **Servo**, avec une interface graphite & braise dessinée sur mesure (egui + console web Next.js/React/Zustand), un bloqueur de publicité et de traceurs, un coffre de mots de passe local, une protection anti-hameçonnage, un analyseur de téléchargements, un panneau Tor et un convertisseur d'extensions Chrome/Firefox.

![Console web Burn.st — page d'accueil](docs/assets/web-home.png)

> **Statut : expérimental, non audité, pas prêt pour un usage quotidien sensible.**
> Les briques de sécurité décrites ici sont réelles et testées, mais aucune n'a fait l'objet d'un audit externe. Les limites sont détaillées dans [docs/SECURITY.md](docs/SECURITY.md) et [docs/CHROMIUM-GAP.md](docs/CHROMIUM-GAP.md). Lisez-les avant de confier des secrets au logiciel.

## Deux interfaces, un même design

| | Interface native egui | Console web (`apps/web`) |
|---|---|---|
| Rôle | Interface réelle du fork Servoshell et de `burnst-preview` | Reproduction fidèle de l'interface pour la présentation et les tests visuels |
| Stack | Rust, egui/eframe, IBM Plex embarqué | Next.js 16 (App Router), React 19, Zustand 5, Tailwind CSS 4, TypeScript 5.9, lucide-react |
| Navigation | Vraies pages Servo (dans Servoshell) ou pages simulées (`burnst-preview`) | Pages simulées uniquement — aucun moteur de rendu |
| Statut | Fonctionnelle, vérifiée dans Servoshell | Démonstration d'interface, build de production vérifié |

![Interface native Burn.st dans Servoshell](docs/assets/servoshell-home.png)

## Ce qui fonctionne réellement

| Brique | État | Où |
|---|---|---|
| Interface native complète (onglets, barre d'adresse, 8 panneaux, widgets page d'accueil) | Fonctionnelle, vérifiée par captures — graphite & braise, thème papier chaud, IBM Plex Sans/Mono embarqué | `crates/burnst-ui`, `burnst-preview` |
| Console web (même chrome, 8 panneaux, anti-hameçonnage porté, rapports d'extensions) | Fonctionnelle ; typecheck, lint et build Next.js propres ; 0 erreur console | `apps/web` |
| Intégration de l'interface Burn.st dans Servoshell (moteur Servo réel) | Fonctionnelle | `../servo/ports/servoshell/desktop/gui.rs` |
| Bloqueur ABP/uBO : règles réseau, exceptions, cosmétique, listes hosts, paramètres de suivi | Moteur fonctionnel + CLI ; listes réelles chargées (EasyList, EasyPrivacy, Liste FR, Peter Lowe) | `crates/burnst-shield` |
| Coffre de mots de passe : Argon2id + XChaCha20-Poly1305, enveloppe AEAD liée à l'en-tête, verrouillage auto, clavier aléatoire, effacement presse-papiers, DPAPI Windows | Fonctionnel, testé | `crates/burnst-vault` |
| Anti-hameçonnage local (homoglyphes, marques usurpées, domaines factices, userinfo trompeuse, TLD risqués) | Fonctionnel ; bloque les navigations lancées depuis l'interface Servo avec interstitiel | `crates/burnst-guard`, `gui.rs` |
| Analyse de téléchargements (magic bytes, double extension, macros, scripts, entropie, EICAR) + pont Microsoft Defender | Moteur fonctionnel + CLI ; branchement automatique sur les téléchargements Servo pas encore fait | `crates/burnst-guard` |
| Tor : sonde SOCKS5, client du port de contrôle (bootstrap, NEWNYM, circuits), lancement du démon | Fonctionnel + testé sans démon ; routage du trafic Servo via SOCKS pas encore câblé | `crates/burnst-net` |
| Convertisseur d'extensions Chrome MV2/MV3 et Firefox WebExtension | Fonctionnel ; manifeste normalisé, shim `chrome.*`/`browser.*`, règles de blocage, rapport honnête ; pas un moteur d'exécution | `crates/burnst-ext`, `examples/` |
| Favoris (dossiers, épinglage, recherche, édition, Ctrl+D) | Fonctionnel, persistant | `crates/burnst-core`, `apps/web` |
| Widgets page d'accueil (horloge, liens rapides, bouclier, favoris, note, Tor) | Fonctionnels dans `burnst-preview` et la console web ; pas encore injectés dans le `servo:newtab` du moteur | `crates/burnst-ui`, `apps/web` |
| Personnalisation (5 thèmes, accent hexadécimal, arrondis, densité, polices, moteurs de recherche) | Fonctionnelle des deux côtés | `crates/burnst-core`, `apps/web` |
| Export des issues Servo | 17 300 issues (2 924 ouvertes, 14 376 fermées) + stats | `docs/SERVO-ISSUES.md` |

## Démarrage rapide

### Console web

Prérequis : Node ≥ 22 et pnpm 12 (`packageManager` du dépôt).

```bash
pnpm install --frozen-lockfile
pnpm web:dev          # http://localhost:3000
pnpm web:check        # tsc --noEmit + eslint .
pnpm web:build        # build production
```

### Rust

Prérequis : Rust stable récent (toolchain Servo du dépôt `servo/`), Windows pour l'enveloppe DPAPI et le pont Defender.

```powershell
cargo test --workspace
cargo build --release -p burnst-cli

# Interface autonome (aperçu complet, pages simulées)
cargo build --release -p burnst-ui --features preview --bin burnst-preview
.\target\release\burnst-preview.exe
```

Ligne de commande (`burnst.exe`) :

```powershell
.\target\release\burnst.exe info
.\target\release\burnst.exe shield stats data\filterlists\easylist.txt data\filterlists\easyprivacy.txt data\filterlists\liste_fr.txt
.\target\release\burnst.exe shield stats data\filterlists\peter-lowe-hosts.txt --hosts
.\target\release\burnst.exe phish "https://paypa1-secure-login.xyz/verify" --json
.\target\release\burnst.exe scan "facture.pdf.exe"
$env:BURNST_MASTER = "un-mot-de-passe-maitre-solide"
.\target\release\burnst.exe vault init coffre.bst
.\target\release\burnst.exe tor status
.\target\release\burnst.exe ext convert examples\chrome-mv3-news-tidy sortie-ext
```

Navigateur Servo avec interface Burn.st (fork voisin `../servo`) :

```powershell
.\scripts\build-servoshell.ps1
# Puis, depuis servo\ :
.\target\debug\servoshell.exe https://servo.org/
```

Variables utiles : `BURNST_CONFIG_DIR` (dossier de `settings.json` / `bookmarks.json`), `BURNST_FILTER_DIR` (listes de filtres). Sans variable, les réglages vont dans `%APPDATA%\burnst\`.

## Structure

```
burn.st/
├── Cargo.toml                  workspace Rust (8 crates dont la CLI, + binaire d'aperçu)
├── package.json                scripts racine du monorepo web (pnpm)
├── apps/
│   └── web/                    console web Next.js 16 + React 19 + Zustand 5 + Tailwind 4
├── crates/
│   ├── burnst-core/            réglages, thèmes, moteurs de recherche, favoris
│   ├── burnst-shield/          moteur de filtrage ABP/uBO, cosmétique, hosts, suivi
│   ├── burnst-ext/             convertisseur Chrome/Firefox + shim JS
│   ├── burnst-vault/           coffre chiffré (Argon2id, XChaCha20-Poly1305, DPAPI)
│   ├── burnst-guard/           anti-hameçonnage, analyse de fichiers, pont Defender
│   ├── burnst-net/             Tor (SOCKS5, control port, lancement)
│   ├── burnst-ui/              chrome egui, panneaux, widgets, aperçu autonome
│   └── burnst-cli/             boîte à outils `burnst`
├── data/filterlists/           listes de filtres réelles (voir crédits)
├── docs/                       architecture, sécurité, extensions, écart Chromium, issues, web
│   └── assets/                 captures vérifiées (interface native + console web)
├── examples/                   extension Chrome MV3 d'exemple pour le convertisseur
├── scripts/                    export et analyse des issues Servo, build Servoshell
└── .github/                    CI, Dependabot, modèles d'issues et de PR
```

Le fork Servo se trouve dans `../servo` (branche `main`, commit de base `672bd9fc20`) ; l'intégration Burn.st vit dans `servo/ports/servoshell/desktop/gui.rs` et `servo/ports/servoshell/Cargo.toml`. Il reste **hors de ce dépôt** : ne jamais ouvrir de PR ni d'issue sur `servo/servo` (voir [CONTRIBUTING.md](CONTRIBUTING.md)).

## Documentation

- [docs/WEB.md](docs/WEB.md) — console web : stack, architecture, état Zustand, raccourcis, captures, limites.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — rôles des crates, flux de données, intégration Servoshell, threads.
- [docs/SECURITY.md](docs/SECURITY.md) — modèle de menace, cryptographie du coffre, limites RAT/keylogger/sandbox, Tor, téléchargements.
- [docs/EXTENSIONS.md](docs/EXTENSIONS.md) — pipeline de conversion, API couvertes, ce qui ne peut pas fonctionner.
- [docs/CHROMIUM-GAP.md](docs/CHROMIUM-GAP.md) — audit des modules manquants de Servo par rapport à Chromium, étayé par le code et les 2 924 issues ouvertes.
- [docs/SERVO-ISSUES.md](docs/SERVO-ISSUES.md) — export des 17 300 issues Servo, statistiques, pourquoi « tout corriger » est hors de portée.
- [CHANGELOG.md](CHANGELOG.md) — journal des versions.
- [CONTRIBUTING.md](CONTRIBUTING.md) · [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) · [SECURITY.md](SECURITY.md)

## Captures

| Bouclier | Hameçonnage bloqué |
|---|---|
| ![Bouclier](docs/assets/web-shield.png) | ![Interstitiel anti-hameçonnage](docs/assets/web-phishing.png) |

| Coffre (démonstration) | Apparence — thème Papier |
|---|---|
| ![Coffre](docs/assets/web-vault.png) | ![Thème Papier](docs/assets/web-appearance-paper.png) |

## Contribuer

Les contributions sont bienvenues sur le fork et sur ce dépôt, à condition de rester factuelles et de ne pas retirer les mentions « expérimental ». Voir [CONTRIBUTING.md](CONTRIBUTING.md). Les failles exploitables se signalent en privé via [SECURITY.md](SECURITY.md).

## Crédits et licences

- Code Burn.st : MPL-2.0 (compatible avec le fork Servo).
- [EasyList](https://easylist.to/) et [EasyPrivacy](https://easylist.to/) : © EasyList Authors, double licence CC BY-SA 3.0 / GPLv3.
- [Liste FR](https://github.com/easylist/listefr) : CC BY-SA 3.0 (voir l'en-tête du fichier).
- [Peter Lowe's Ad and tracking server list](https://pgl.yoyo.org/adservers/) : voir la page de l'auteur pour les conditions d'utilisation ; fichier conservé tel quel avec son en-tête.
- [Servo](https://servo.org/) : MPL-2.0, © The Servo Project Developers.
- Polices : IBM Plex Sans et IBM Plex Mono, © IBM Corp., distribuées sous SIL Open Font License 1.1 (`apps/web/public/fonts/OFL.txt`, `crates/burnst-ui/assets/fonts/OFL.txt`) ; polices CJK système chargées à la demande.

Avec les listes fournies au 31/12/2026 : **129 073 règles réseau**, 1 607 exceptions, 28 167 filtres cosmétiques, 682 règles non supportées (procédurales/scriptlets), 1 `badfilter`, plus **3 572 entrées hosts** (Peter Lowe). Vérification :

```powershell
.\target\release\burnst.exe shield stats data\filterlists\easylist.txt data\filterlists\easyprivacy.txt data\filterlists\liste_fr.txt
.\target\release\burnst.exe shield stats data\filterlists\peter-lowe-hosts.txt --hosts
```
