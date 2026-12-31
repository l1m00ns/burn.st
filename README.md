# Burn.st

Navigateur expérimental en Rust construit sur le moteur **Servo**, avec une interface egui dessinée sur mesure, un bloqueur de publicité/traceurs, un coffre de mots de passe local, une protection anti-hameçonnage, un analyseur de téléchargements, un panneau Tor et un convertisseur d'extensions Chrome/Firefox.

> **Statut : expérimental, non audité, pas prêt pour un usage quotidien sensible.**
> Les briques de sécurité décrites ici sont réelles et testées, mais aucune n'a fait l'objet d'un audit externe. Les limites sont détaillées dans [docs/SECURITY.md](docs/SECURITY.md) et [docs/CHROMIUM-GAP.md](docs/CHROMIUM-GAP.md). Lisez-les avant de confier des secrets au logiciel.

## Ce qui fonctionne réellement

| Brique | État | Où |
|---|---|---|
| Interface complète (onglets, barre d'adresse, 8 panneaux, widgets page d'accueil) | Fonctionnelle, vérifiée par captures — système graphite & braise, thème papier chaud, IBM Plex Sans/Mono embarqué, retour visuel à chaque état | `crates/burnst-ui`, `burnst-preview` |
| Intégration de l'interface Burn.st dans Servoshell (moteur Servo réel) | Fonctionnelle | `servo/ports/servoshell/desktop/gui.rs` |
| Bloqueur ABP/uBO : règles réseau, exceptions, cosmétique, listes hosts, paramètres de suivi | Moteur fonctionnel + CLI ; listes réelles chargées (EasyList, EasyPrivacy, Liste FR, Peter Lowe) | `crates/burnst-shield`, `data/filterlists` |
| Coffre de mots de passe : Argon2id + XChaCha20-Poly1305, enveloppe AEAD liée à l'en-tête, verrouillage automatique, clavier aléatoire à l'écran, effacement presse-papiers, enveloppe DPAPI Windows | Fonctionnel, testé | `crates/burnst-vault` |
| Anti-hameçonnage local (homoglyphes, marques usurpées, domaines factices, userinfo trompeuse, TLD risqués) | Fonctionnel ; bloque les navigations lancées depuis l'interface Servo avec interstitiel | `crates/burnst-guard`, `gui.rs` |
| Analyse de téléchargements (magic bytes, double extension, macros, scripts, entropie, EICAR) + pont Microsoft Defender | Moteur fonctionnel + CLI ; branchement automatique sur les téléchargements Servo pas encore fait | `crates/burnst-guard` |
| Tor : sonde SOCKS5, client du port de contrôle (bootstrap, NEWNYM, circuits), lancement du démon | Fonctionnel + testé sans démon ; le routage du trafic Servo via SOCKS n'est pas encore câblé | `crates/burnst-net` |
| Convertisseur d'extensions Chrome MV2/MV3 et Firefox WebExtension | Fonctionnel ; produit manifeste normalisé, shim `chrome.*`/`browser.*`, règles de blocage et rapport honnête ; ce n'est pas un moteur d'exécution d'extensions | `crates/burnst-ext`, `examples/` |
| Favoris (dossiers, épinglage, recherche, édition, Ctrl+D) | Fonctionnel, persistant | `crates/burnst-core/src/bookmarks.rs`, `features/bookmarks.rs` |
| Widgets page d'accueil (horloge, liens rapides, bouclier, favoris, note, Tor) | Fonctionnels dans `burnst-preview` ; pas encore injectés dans le `servo:newtab` du moteur | `crates/burnst-ui/src/preview.rs` |
| Personnalisation (5 thèmes, accent hexadécimal, arrondis, densité, polices, ordre des widgets, moteurs de recherche, raccourcis) | Fonctionnelle | `crates/burnst-core/src/{theme,settings}.rs` |

## Démarrage rapide

Prérequis : Rust stable récent (toolchain Servo du dépôt `servo/`), Windows pour l'enveloppe DPAPI et le pont Defender.

```powershell
# Depuis D:\Téléchargements\Servo\burn.st
cargo test --workspace
cargo build --release -p burnst-cli

# Interface autonome (aperçu complet, pages simulées)
cargo build --release -p burnst-ui --features preview --bin burnst-preview
.\target\release\burnst-preview.exe

# Captures automatiques
$env:BURNST_PREVIEW_CONFIG_DIR = "D:\Téléchargements\Servo\shots\cfg"
$env:BURNST_PREVIEW_SHOT_FAST = "1"
$env:BURNST_PREVIEW_PANEL = "security"          # ou shield, vault, tor, bookmarks, appearance, extensions, settings, none
$env:BURNST_PREVIEW_SCREENSHOT = "D:\Téléchargements\Servo\shots\security.png"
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

Navigateur Servo avec interface Burn.st :

```powershell
# Construit le fork voisin (..\servo) avec la toolchain Servo (rust-toolchain.toml)
.\scripts\build-servoshell.ps1
# Puis, depuis servo\ :
.\target\debug\servoshell.exe https://servo.org/
```

Variables utiles : `BURNST_CONFIG_DIR` (dossier de `settings.json` / `bookmarks.json`), `BURNST_FILTER_DIR` (listes de filtres). Sans variable, les réglages vont dans `%APPDATA%\burnst\`.

## Structure

```
burn.st/
├── Cargo.toml                  workspace Rust (8 crates dont la CLI, + binaire d'aperçu)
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
├── docs/                       architecture, sécurité, extensions, écart Chromium, issues
├── examples/                   extension Chrome MV3 d'exemple pour le convertisseur
└── scripts/                    export et analyse des issues Servo
```

Le fork Servo se trouve dans `../servo` (branche `main`, commit de base `672bd9fc20`) ; l'intégration Burn.st vit dans `servo/ports/servoshell/desktop/gui.rs` et `servo/ports/servoshell/Cargo.toml`.

## Documentation

- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — rôles des crates, flux de données, intégration Servoshell, threads.
- [docs/SECURITY.md](docs/SECURITY.md) — modèle de menace, cryptographie du coffre, limites RAT/keylogger/sandbox, Tor, téléchargements.
- [docs/EXTENSIONS.md](docs/EXTENSIONS.md) — pipeline de conversion, API couvertes, ce qui ne peut pas fonctionner.
- [docs/CHROMIUM-GAP.md](docs/CHROMIUM-GAP.md) — audit des modules manquants de Servo par rapport à Chromium, étayé par le code et les 2 924 issues ouvertes.
- [docs/SERVO-ISSUES.md](docs/SERVO-ISSUES.md) — export des 17 300 issues Servo, statistiques, pourquoi « tout corriger » est hors de portée.

## Crédits et licences

- Code Burn.st : MPL-2.0 (compatible avec le fork Servo).
- [EasyList](https://easylist.to/) et [EasyPrivacy](https://easylist.to/) : © EasyList Authors, double licence CC BY-SA 3.0 / GPLv3.
- [Liste FR](https://github.com/easylist/listefr) : CC BY-SA 3.0 (voir l'en-tête du fichier).
- [Peter Lowe's Ad and tracking server list](https://pgl.yoyo.org/adservers/) : voir la page de l'auteur pour les conditions d'utilisation ; fichier conservé tel quel avec son en-tête.
- [Servo](https://servo.org/) : MPL-2.0, © The Servo Project Developers.
- Polices : IBM Plex Sans et IBM Plex Mono, © IBM Corp., distribuées sous SIL Open Font License 1.1 (`crates/burnst-ui/assets/fonts/OFL.txt`) ; polices CJK système chargées à la demande.

Avec les listes fournies au 31/12/2026 : **129 073 règles réseau**, 1 607 exceptions, 28 167 filtres cosmétiques, 682 règles non supportées (procédurales/scriptlets), 1 `badfilter`, plus **3 572 entrées hosts** (Peter Lowe). Vérification :

```powershell
.\target\release\burnst.exe shield stats data\filterlists\easylist.txt data\filterlists\easyprivacy.txt data\filterlists\liste_fr.txt
.\target\release\burnst.exe shield stats data\filterlists\peter-lowe-hosts.txt --hosts
```
