# Servo face à Chromium : audit des briques manquantes

Cet audit s'appuie sur trois sources vérifiables : le code du fork (`servo/`, commit de base `672bd9fc20`, version 0.9.0), l'export des 17 300 issues `servo/servo` réalisé le 31/12/2026 (`data/SUMMARY.md`), et les composants réellement présents dans `servo/components/`. Les numéros d'issue cités sont réels et ouverts au moment de l'export, sauf mention contraire.

Objectif : dire ce que Servo **n'a pas** par rapport à Chromium, ce que Burn.st a construit par-dessus, et ce qui reste hors de portée à court terme.

## 1. Vue d'ensemble des composants

Composants présents dans `servo/components/` :
`allocator`, `background_hang_monitor`, `bluetooth`, `canvas`, `config`, `constellation`, `default-resources`, `deny_public_fields`, `devtools`, `dom_struct`, `fonts`, `geometry`, `hyper_serde`, `jstraceable_derive`, `layout`, `malloc_size_of`, `media`, `metrics`, `net`, `paint`, `pixels`, `profile`, `script`, `script_bindings`, `script_webcrypto`, `script_webgpu`, `servo`, `servo_tracing`, `shared`, `storage`, `svg`, `timers`, `url`, `vedro`, `wakelock`, `webdriver_server`, `webgl`, `webgpu`, `webrtc`, `webvtt`, `webxr`, `xpath`.

Comparaison directe avec Chromium :

| Domaine Chromium | Équivalent Servo | État |
|---|---|---|
| Moteur de rendu + JS | Servo + SpiderMonkey (SM) | Présent ; compatibilité web en cours (voir `A-content/*`) |
| Réseau | `net` (hyper, rustls) | Présent, mais orienté spécification, sans bouclier de suivi intégré |
| Multi-processus | `constellation` + feature Cargo `multiprocess` | Compilé par défaut dans Servoshell, **désactivé à l'exécution** sauf `-M` (`ports/servoshell/prefs.rs`, `components/config/opts.rs`) |
| Sandbox de contenu | `components/constellation/sandboxing.rs` via `gaol` | Profils **macOS et Linux uniquement** ; sous Windows `Process::Unsandboxed` |
| Isolation par site | — | Absente |
| Extensions | — | Aucun composant ; 0 label `A-extensions` dans les issues |
| DevTools | `devtools` | Présent (protocole partiel) ; 64 issues ouvertes `A-devtools`, dont 49 titres « devtools » |
| Visionneuse PDF | — | Absente ; issues ouvertes #6098 (pdf.js), #38812 |
| Gestionnaire de mots de passe / autofill | — | Absents du moteur (0 issue sur le sujet) |
| Safe Browsing / anti-phishing | — | Absent ; 1 issue ouverte mentionnant « phishing » (#32443, barre d'URL masquée en plein écran) |
| Bloqueur de publicité | — | Issue ouverte #45934 « Integrate adblock-rust », #22404 « Tracking protection », #14307 « Implement content blocking in fetch » |
| Téléchargements | basique | 6 issues ouvertes sur le thème « download », dont #40210 |
| Impression | partielle | 1 issue ouverte sur le thème |
| Accessibilité | arbre a11y récent | 39 issues ouvertes `A-accessibility` (17 titres « accessibility ») |
| Synchronisation de compte | — | Aucune ; 21 issues ouvertes mentionnent « sync » |
| WebRTC | `webrtc` | Présent, incomplet (12 ouvertes `A-content/webrtc`) |
| WebGPU | `webgpu`, `script_webgpu` | En développement (26 ouvertes) |
| WebGL | `webgl` | Présent, 102 ouvertes `A-content/webgl` |
| WebXR | `webxr` | Présent, 44 ouvertes `A-webxr` |
| Mise à jour automatique | — | Absente (pas de mécanisme dans Servoshell) |

## 2. Ce qui manque, brique par brique

### 2.1 Isolation de processus et sandbox
- `content_process_sandbox_profile()` (macOS/Linux) construit un profil `gaol` autorisant des lectures/écritures limitées ; il n'existe pas de profil Windows équivalent dans le code lu. `spawn_multiprocess()` emploie `Process::Unsandboxed` sur les plateformes sans profil.
- Le multiprocessus n'est pas le défaut à l'exécution : `Opts::default()` met `multiprocess: false` et Servoshell exige `-M` ; l'issue #12868 demande justement « Enable sandboxing and multiprocess by default » (ouverte).
- Chromium a : isolation par site (SiteInstance), sandbox de tous les processus de rendu (AppContainer/Job Objects/LPAC sur Windows, seccomp-bpf/namespaces sur Linux), sandbox GPU et réseau séparés, site isolation stricte. Servo n'a aucune de ces garanties ici.
- Conséquence pour Burn.st : la page web tourne aujourd'hui dans le processus de l'interface. Un exploit du moteur compromet l'interface, les réglages et le coffre déverrouillé.

### 2.2 Extensions
- Servo n'a pas de moteur d'extensions. L'export ne contient aucun label `A-extensions` ni `A-content/extensions`, et un seul titre mentionne « WebExtension ».
- Burn.st a construit `burnst-ext` : conversion de manifestes Chrome MV2/MV3 et Firefox, shim JS `chrome.*`/`browser.*`, extraction des règles DNR, rapport honnête. **Ce n'est pas un runtime** : rien n'exécute encore le shim dans Servoshell (voir `docs/EXTENSIONS.md`).

### 2.3 Sécurité de navigation et protection de l'utilisateur
- Pas de liste de blocage de phishing, pas de Safe Browsing, pas de réputation de domaine, pas de mise à jour signée de listes.
- Pas de gestionnaire de mots de passe, pas de remplissage automatique, pas d'intégration presse-papiers.
- Pas de protection anti-suivi réseau dans le moteur ; le bouclier Burn.st (`burnst-shield`) est un moteur autonome testé et outillé en CLI, mais **aucun point d'interception réseau n'est câblé dans Servoshell**.
- Le réseau Servo utilise rustls ; plusieurs issues ouvertes portent sur les certificats (#34685 bouton « Allow certificate temporarily » cassé, #30080, #35227), sans interface complète de gestion des exceptions TLS.

### 2.4 Téléchargements, PDF, impression
- Servoshell télécharge, mais sans analyse ni quarantaine. Issues ouvertes #43421, #40210.
- Aucun lecteur PDF intégré ; #6098 et #38812 demandent pdf.js. Burn.st n'en fournit pas non plus.
- Impression non intégrée à l'interface Burn.st.

### 2.5 Conformité web et performance
- Issues ouvertes par domaine : `A-content/dom` 320, `A-content/script` 299, `A-content/bindings` 155, `A-network` 152, `A-content/media` 107, `A-content/webgl` 102, `A-content/css` 84, `A-layout/uncategorized` 66, `A-content/canvas` 48, `A-accessibility` 39, `A-content/svg` 31.
- Performance : 161 ouvertes `I-perf-slow`, 91 `I-panic`, 44 `I-crash`, 138 `I-intermittent`.
- Aucun benchmark Burn.st vs Chromium/Firefox n'a été réalisé ; le binaire debug de Servoshell pèse ~293 Mo.

### 2.6 Écosystème
- Pas de synchronisation, pas de compte, pas de thème natif du navigateur (Burn.st ajoute 5 thèmes), pas de lecteur de flux, pas de Web Store, pas de mise à jour automatique, pas de télémétrie (choix assumé côté Burn.st).

## 3. Ce que Burn.st apporte par-dessus, avec son statut

| Brique Burn.st | Emplacement | Statut réel |
|---|---|---|
| Chrome egui (onglets, barre d'adresse, 8 panneaux, widgets) | `burnst-ui`, `servoshell/desktop/gui.rs` | Fonctionnel dans Servoshell et l'aperçu autonome |
| Anti-hameçonnage local + interstitiel | `burnst-guard`, `gui.rs` | Actif sur les navigations initiées par l'interface ; pas sur les clics internes aux pages |
| Coffre de mots de passe | `burnst-vault` | Fonctionnel, testé, non audité ; clavier aléatoire à l'écran, verrouillage auto, effacement presse-papiers |
| Bloqueur pub/traceurs | `burnst-shield` + 4 listes réelles | Moteur fonctionnel (CLI, tests) ; pas encore branché sur le flux réseau Servo |
| Tor | `burnst-net` + panneau Tor | Sonde/contrôle/lancement fonctionnels ; routage du trafic Servo non câblé |
| Analyse des téléchargements | `burnst-guard::download`, `defender` | Fonctionnel en CLI/panneau ; pas branché automatiquement sur les téléchargements Servo |
| Convertisseur d'extensions | `burnst-ext` | Fonctionnel ; pas de runtime |
| Favoris, widgets, personnalisation | `burnst-core`, `burnst-ui` | Fonctionnels |

## 4. Pourquoi « tout corriger de A à Z » est hors de portée

L'export compte **17 300 issues** dont **2 924 ouvertes**. Les corriger supposerait :
- des dizaines de milliers d'heures d'ingénierie moteur (SpiderMonkey, Stylo, layout, WebRender, réseau) ;
- l'écriture d'un runtime d'extensions, d'un sandbox Windows multi-processus, d'un système de mise à jour signé, d'une équipe de sécurité ;
- des tests de conformité WPT et de non-régression à chaque changement.

Surtout, la charte Servo (`https://book.servo.org/policy/ai-usage.html`) **interdit les contributions générées par IA** sur le dépôt amont. Burn.st ne propose donc aucune correction upstream : il vit dans un fork privé (`l1m00ns/servo`) et un espace de travail séparé (`burn.st/`). Toute personne qui souhaite porter un correctif dans Servo doit le faire manuellement et respecter cette charte.

## 5. Feuille de route priorisée (hors travail déjà fait)

1. **Interception réseau dans Servo** : brancher `burnst-shield` (et le routage Tor) sur `components/net`, avec test de bout en bout.
2. **Multi-processus + sandbox Windows** : activer `-M` par défaut, concevoir un profil Windows (Job Objects/AppContainer) ou un lanceur isolé, et isoler le coffre.
3. **Toutes les navigations** : intercepter les clics de page (couche `constellation`/`embedder`) pour l'anti-hameçonnage et le bouclier.
4. **Téléchargements** : hook avant écriture, analyse, quarantaine, puis exécution seulement après confirmation.
5. **Runtime d'extensions** : pont natif `__burnst_native__` limité aux permissions déclarées, exécution des content scripts, pages d'extension isolées.
6. **Mises à jour signées** des listes et du convertisseur.
7. **Benchmarks et tests adversariaux** : profilage mémoire/CPU, fuzzing des parseurs, suivi des CVE Servo.
