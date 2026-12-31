# Changelog

Toutes les modifications notables de Burn.st sont consignées ici. Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et le projet adhère au [versionnage sémantique](https://semver.org/lang/fr/) à partir de la version 1.0 ; les versions `0.x` sont expérimentales et peuvent casser sans préavis.

## [Non publié]

### À venir

- Branchement du bloqueur `burnst-shield` dans le réseau Servoshell.
- Interception anti-hameçonnage des clics internes aux pages.
- Routage du trafic Servo via Tor (SOCKS5).
- Analyse automatique des téléchargements Servo.

## [0.1.0] — 2026-12-31

Première version expérimentale publique.

### Ajouté

- **Workspace Rust `burnst`** (8 crates) : `burnst-core`, `burnst-shield`, `burnst-ext`, `burnst-vault`, `burnst-guard`, `burnst-net`, `burnst-ui`, `burnst-cli` (85 tests).
- **Interface egui graphite & braise** : onglets, barre d'adresse, 8 panneaux, widgets de page d'accueil, thèmes multiples, polices IBM Plex embarquées, aperçu autonome `burnst-preview`.
- **Intégration Servoshell** dans le fork `l1m00ns/servo` : chrome Burn.st à la place de l'interface par défaut, interstitiel anti-hameçonnage sur les navigations lancées depuis l'interface.
- **Bouclier** : moteur ABP/uBO (règles réseau, exceptions, cosmétique, listes hosts, paramètres de suivi) ; listes réelles EasyList, EasyPrivacy, Liste FR et Peter Lowe (129 073 règles réseau, 1 607 exceptions, 28 167 filtres cosmétiques, 3 572 entrées hosts).
- **Coffre de mots de passe** : Argon2id + XChaCha20-Poly1305, en-tête lié en AAD, nonce par sauvegarde, zéroïsation mémoire, enveloppe DPAPI Windows, verrouillage automatique, clavier aléatoire à l'écran, effacement du presse-papiers.
- **Anti-hameçonnage local** : score 0–100 (marques usurpées, homoglyphes, typosquatting, userinfo, TLD risqués, IP littérale, mots-clés d'appât).
- **Analyse des téléchargements** : magic bytes, double extension, macros, scripts, entropie, EICAR, pont Microsoft Defender.
- **Tor** : sonde SOCKS5, client du port de contrôle (bootstrap, NEWNYM, circuits), lancement du démon local.
- **Convertisseur d'extensions** Chrome MV2/MV3 et Firefox WebExtension : manifeste normalisé, shim `chrome.*`/`browser.*`, règles de blocage, rapport de compatibilité honnête.
- **Favoris et personnalisation** : dossiers, épinglage, recherche, édition, 5 thèmes, accent hexadécimal, arrondis, densité, moteurs de recherche, widgets, note locale.
- **Console web `apps/web`** : Next.js 16, React 19, Zustand 5, Tailwind CSS 4, TypeScript ; chrome complet simulé, 8 panneaux, anti-hameçonnage porté en TypeScript, rapports d'extensions, captures desktop.
- **Export des issues Servo** : 17 300 issues (2 924 ouvertes, 14 376 fermées), statistiques et audit d'écart Chromium.
- **Documentation** : README, architecture, sécurité, extensions, écart Chromium, console web, suivi de projet GitHub (CI, modèles d'issues/PR, Dependabot, code de conduite, contribution, sécurité).

### Limites connues

- Non audité ; aucune garantie de sécurité générale.
- Le routage Tor du trafic Servo et le branchement réseau du bouclier ne sont pas encore câblés dans Servoshell.
- Les liens cliqués dans une page ne passent pas par l'anti-hameçonnage.
- Le convertisseur d'extensions ne fournit pas de moteur d'exécution d'extensions.
- La console web est une démonstration d'interface, sans moteur de rendu.

[Non publié]: https://github.com/l1m00ns/burn.st/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/l1m00ns/burn.st/releases/tag/v0.1.0
