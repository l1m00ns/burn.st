# Architecture de Burn.st

## Vue d'ensemble

Burn.st sépare le **moteur web** (Servo, inchangé sur le fond) de la **couche navigateur** (interface, réglages, protections). Toute la logique propre à Burn.st vit dans le workspace `burn.st/` ; le fork Servo ne contient qu'un point d'intégration dans `ports/servoshell/desktop/gui.rs`.

```
┌──────────────────────────── servoshell (fork Servo) ───────────────────────────┐
│  WebView Servo (HTML/CSS/JS, rendu GL)        egui 0.38.1 (winit + glow)        │
│  ┌───────────────────────────┐   ┌──────────────────────────────────────────┐  │
│  │ constellation / script /  │   │ gui.rs                                   │  │
│  │ layout / net / paint      │   │  ├─ burnst_ui::show_chrome()             │  │
│  └───────────────────────────┘   │  ├─ WebViewWidget (rect restant)         │  │
│                                  │  ├─ interstitiel anti-hameçonnage        │  │
│                                  │  └─ ChromeAction -> UserInterfaceCommand │  │
│                                  └──────────────────────────────────────────┘  │
└────────────────────────────────────────────────────────────────────────────────┘
                    │ dépendances de chemin (Cargo)
                    ▼
┌──────────────────────────── burn.st workspace ────────────────────────────────┐
│ burnst-ui ── burnst-core, burnst-shield, burnst-ext, burnst-vault,            │
│              burnst-guard, burnst-net                                          │
│ burnst-cli ── toutes les crates métier (binaire `burnst`)                     │
│ burnst-preview ── burnst-ui avec la feature `preview` (eframe + image)        │
└────────────────────────────────────────────────────────────────────────────────┘
```

## Crates

### `burnst-core`
Modèle de données unique, sérialisé en JSON :
- `Settings` : général, apparence, bouclier, vie privée, sécurité, Tor, raccourcis, moteurs de recherche, exceptions de site, espaces de travail. Champs inconnus ignorés, `normalize()` répare et borne les valeurs, `validate()` signale les incohérences.
- `Theme` / `ThemeName` : 5 thèmes intégrés (`midnight` « Graphite et braise » par défaut, `amoled`, `paper` « Papier chaud », `nord`, `moss`), accent hexadécimal (braise `#ff6b35` par défaut), arrondis, densité, police, animations ; le texte sur accent est choisi par luminance.
- `SearchEngine` et `resolve_address_bar()` : une URL est reconnue si elle contient un schéma ou un hôte plausible ; sinon la requête part vers le moteur par défaut. Les moteurs personnalisés (`%s`) sont acceptés.
- `BookmarkStore` : favoris avec identifiants stables, dossiers, épinglage, recherche insensible à la casse, ajout par URL dédupliqué.
- Widgets de la page d'accueil : `WidgetConfig { id, enabled }`, ordre = ordre du vecteur, `WIDGET_IDS = ["clock", "quick_links", "shield", "bookmarks", "notes", "tor"]`.

### `burnst-shield`
Moteur de filtrage indépendant du moteur de rendu :
- parseur EasyList/uBlock : règles réseau (`||domaine^`, préfixes/suffixes, jokers, `^`, sous-chaînes), exceptions `@@`, options de type, `third-party`/`first-party`, `domain=a|~b`, `match-case`, `important`, `badfilter`, regex `/.../` ;
- filtres cosmétiques `##`, `#@#` avec domaines et exclusions (les filtres procéduraux `#?#`/`#$#` et les scriptlets ne sont pas appliqués et sont comptés comme non supportés) ;
- fichiers hosts `0.0.0.0 domain` ;
- liste de base intégrée (`DEFAULT_BLOCKLIST`) pour fonctionner hors ligne ;
- suppression des paramètres de suivi (`utm_*`, `fbclid`, `gclid`, `msclkid`, `mc_eid`, …) ;
- index par jetons (un jeton alphanumérique par règle) pour éviter de parcourir linéairement les 100 000+ règles à chaque requête.

Chargement réel : `data/filterlists/easylist.txt`, `easyprivacy.txt`, `liste_fr.txt`, `peter-lowe-hosts.txt`. Au 31/12/2026 : 129 073 règles réseau, 1 607 exceptions, 28 167 filtres cosmétiques, 682 règles non supportées et 3 572 entrées hosts. Les statistiques se lisent avec `burnst shield stats <fichiers>` et `burnst shield stats <fichier-hosts> --hosts` (les nombres bougent avec les listes téléchargées).

### `burnst-ext`
Convertisseur de paquets d'extensions :
1. lit `manifest.json` (MV2, MV3, Firefox `browser_specific_settings`) ;
2. produit `burnst-manifest.json` normalisé (permissions classées supportées / partielles / non supportées, content scripts, action, options, arrière-plan, règles DNR) ;
3. copie les fichiers utiles et écrit `shield/<id>.json` pour les `declarativeNetRequest` ;
4. embarque `burnst-ext-shim.js`, qui expose `chrome.*` (callbacks + promesses) et `browser.*` (promesses) au-dessus d'un pont natif ;
5. rédige `burnst-conversion-report.json` et `.md` avec un score de complétude, les clés non converties et les capacités manquantes.

Voir [EXTENSIONS.md](EXTENSIONS.md) pour le détail et la limite principale : **ce n'est pas un moteur d'exécution d'extensions**.

### `burnst-vault`
Coffre local d'un seul tenant :
- Argon2id (19 Mio, 2 passes, 1 voie par défaut), sel aléatoire de 16 octets ;
- XChaCha20-Poly1305, nonce aléatoire de 24 octets **régénéré à chaque sauvegarde** ;
- l'en-tête (version, paramètres KDF, sel, cipher) est lié au chiffré via les données authentifiées associées (AAD) : toute rétrogradation des paramètres ou substitution de sel casse l'authentification ;
- sur Windows, l'enveloppe entière est ensuite chiffrée par DPAPI (`CryptProtectData`, portée utilisateur, entropie spécifique Burn.st) sauf `--no-dpapi` ;
- zéroïsation des clés et tampons en mémoire ; le mot de passe maître n'est jamais écrit ;
- mauvais mot de passe et fichier altéré sont indiscernables.

Le vocabulaire « chiffrement custom » recouvre l'enveloppe et le protocole de scellement Burn.st, pas une primitive cryptographique maison.

### `burnst-guard`
- **Anti-hameçonnage** (`phishing.rs`) : score 0–100 et niveau `Safe` / `Suspicious` / `Dangerous`. Indices : marque connue dans un sous-domaine ou un label trompeur, homoglyphes et mélanges d'alphabets (punycode), domaine ressemblant à une marque (distance d'édition), userinfo `@` trompeuse, TLD à risque, mot-clé d'appât dans le chemin, profondeur/port/longueur anormaux, IP littérale, `http://` vers un service sensible. Aucune requête réseau.
- **Téléchargements** (`download.rs`) : détection de type par magic bytes (PE/MZ, ELF, Mach-O, PDF, ZIP, RAR, 7z, archives, scripts, bureautique, HTML), double extension, scripts et macros, raccourcis `.lnk`/`.url`, entropie élevée, URL embarquées, test EICAR. Limite d'analyse : 8 Mio.
- **Defender** (`defender.rs`) : pont optionnel vers `MpCmdRun.exe` si Microsoft Defender est installé, avec délai maximal. Rien n'est envoyé à un service Burn.st.

### `burnst-net`
- sonde SOCKS5 sans authentification vers `127.0.0.1:9050` (ou l'hôte/port configurés) ;
- client du port de contrôle Tor : `AUTHENTICATE`, `GETINFO status/bootstrap-phase`, `GETINFO circuit-status`, `SIGNAL NEWNYM` ;
- découverte et lancement optionnels d'un binaire `tor` local ;
- tests : les scénarios sans démon retournent une erreur explicite, jamais un faux succès.

### `burnst-ui`
Interface entièrement peinte avec egui 0.38 :
- `chrome.rs` : barre d'onglets (43 px), barre de navigation (54 px), bouton bouclier avec compteur de règles, champ d'adresse avec résolution immédiate, étoile de favori, bouton de panneau.
- `panels.rs` : en-tête + sélecteur 2×4 des huit panneaux (`Bouclier`, `Sécurité`, `Coffre`, `Tor`, `Favoris`, `Apparence`, `Extensions`, `Réglages`).
- `features/` : les quatre panneaux de protection.
  - `vault.rs` : création, déverrouillage, liste/recherche, copie avec effacement automatique du presse-papiers (20 s), génération, clavier aléatoire à l'écran pour la saisie du mot de passe maître, verrouillage après inactivité.
  - `security.rs` : anti-hameçonnage (avertir/bloquer), analyse de fichier local, quarantaine/restauration, pont Defender lancé dans un thread, réglages clavier/presse-papiers/verrouillage.
  - `tor.rs` : sonde en arrière-plan, connexion en un clic, nouveau circuit, réglages de routage.
  - `bookmarks.rs` : recherche, filtres par dossier, ajout/édition, épinglage, suppression avec confirmation, ouverture via `pending_navigation`.
- `preview.rs` : application `burnst-preview` (eframe) qui héberge la même interface avec des onglets et des pages simulées : page d'accueil à widgets, page de site, page bloquée par le bouclier, interstitiels anti-hameçonnage. Sert de banc de test visuel et de référence de conception.

#### Cycle de vie d'une action
1. `show_chrome()` peint l'interface et renvoie `ChromeOutput { actions, toolbar_bottom, panel_width }`.
2. Dans l'aperçu, `PreviewApp::handle()` applique les actions sur son propre état (onglets simulés, historique, navigation résolue, bouclier, anti-hameçonnage).
3. Dans Servoshell, `handle_chrome_action()` traduit chaque `ChromeAction` en `UserInterfaceCommand` (Go, Back, Forward, Reload, Stop, NewWebView, CloseWebView, NewWindow, activation d'onglet). Les navigations demandées par l'utilisateur passent d'abord par `BurnstUi::phishing_check()`.
4. Les tâches longues (sonde Tor, Defender, analyse de fichier, chargement des listes) tournent dans des threads et communiquent par `mpsc`. `poll_background()` / `poll_feature_workers()` sont appelés à chaque image ; `needs_background_tick()` demande une nouvelle image tant qu'un travail est en cours.

## Intégration Servoshell

Fichiers modifiés dans le fork (`servo/`) :
- `ports/servoshell/Cargo.toml` : dépendance de chemin vers `burnst-ui`.
- `ports/servoshell/desktop/gui.rs` :
  - `Gui` détient un `BurnstUi` et un `Option<PhishWarning>` ; les champs d'adresse historiques sont remplacés par `burnst.address_text` / `burnst.address_dirty` ;
  - `configure_fonts()` de Servoshell est remplacé par `burnst_ui::widgets::install_fonts()`, qui embarque IBM Plex Sans (Regular, Medium, SemiBold, Bold) et IBM Plex Mono (Medium) via `include_bytes!`, puis complète avec les polices CJK système chargées à la demande ;
  - `Gui::update()` appelle `burnst_ui::show_chrome()` sur l'`Ui` racine fourni par `EguiGlow::run`, récupère la zone restante `ctx.available_rect_before_wrap()` et y place les `WebViewWidget` et le callback de rendu GL de Servo ;
  - le panneau latéral droit retire sa largeur à la webview : Servo redimensionne le document au lieu de le recouvrir ;
  - plein écran demandé par la page : la barre Burn.st disparaît, `toolbar_height = 0` ;
  - les onglets sont identifiés par un hachage stable de `WebViewId` (`DefaultHasher`) ; titres, URL et favicons viennent directement de `WebView`.
- `ports/servoshell/desktop/gui.rs` — interstitiel anti-hameçonnage : zone `egui::Area` au premier plan au-dessus de la webview, carte avec score, hôte, URL, raisons pondérées et deux boutons. En mode « avertir » : *Retour en sécurité* / *Continuer quand même*. En mode « bloquer » : *Retour en sécurité* / *Panneau Sécurité*. Tant que l'interstitiel est ouvert, la navigation cible n'est pas envoyée à Servo.

Ce qui n'est **pas** câblé dans Servoshell à ce stade :
- interception des requêtes réseau pour appliquer `burnst-shield` à chaque chargement ;
- redirection du trafic Servo vers SOCKS5 quand Tor est activé ;
- hook de fin de téléchargement pour lancer `burnst-guard` automatiquement ;
- chargement et exécution des extensions converties ;
- interception des navigations déclenchées par les liens internes à une page (seules les navigations initiées par l'interface passent par le contrôle anti-hameçonnage) ;
- page d'accueil à widgets en remplacement de `servo:newtab`.

Ces points sont volontairement listés comme travail restant plutôt que simulés.

## Données et chemins

- Réglages : `burnst_ui::default_settings_path()` → `%BURNST_CONFIG_DIR%\burnst\settings.json`, sinon `%APPDATA%\burnst\settings.json` (Windows), `$XDG_CONFIG_HOME/burnst/settings.json` ou `~/.config/burnst/settings.json`.
- Favoris : `bookmarks.json` dans le même dossier.
- Listes de filtres : `BURNST_FILTER_DIR`, sinon `data/filterlists` du dossier de configuration, du répertoire courant ou du workspace (`crates/burnst-ui/../../data/filterlists`).
- Coffre : chemin choisi par l'utilisateur (aperçu : dossier de configuration) ; aucune donnée ne quitte la machine.

## Performances

L'interface évite les allocations par image dans les zones chaudes (peinture directe, `truncate` sans `format!` inutile, index par jetons des règles, chargement des listes hors du thread UI). En revanche, **aucun benchmark comparatif n'a été produit** : le binaire Servoshell de développement pèse ~293 Mo, et la consommation réelle dépend surtout du moteur Servo, pas de la couche Burn.st. Toute affirmation de « consommation extrêmement faible » ou de « meilleur navigateur » serait prématurée sans mesures sur une build release et une campagne de tests.

## Tests

- `burnst-core` : thèmes, réglages, normalisation, moteurs de recherche, favoris.
- `burnst-shield` : règles réseau, exceptions, options, cosmétique, hosts, suivi.
- `burnst-ext` : inspection et conversion de l'exemple MV3.
- `burnst-vault` : aller-retour, mauvais mot de passe, altération, rétrogradation KDF, DPAPI.
- `burnst-guard` : score d'hameçonnage, faux positifs de base, types de fichiers, EICAR, quarantaine.
- `burnst-net` : contrôle Tor sans démon.

Lancer : `cargo test --workspace` (85 tests au 31/12/2026). L'aperçu graphique n'a pas de tests automatisés ; il est vérifié par captures.
