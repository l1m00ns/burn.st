# Extensions Chrome et Firefox

## Ce que fait le convertisseur

`burnst-ext` transforme un dossier d'extension Chrome (Manifest V2 ou V3) ou Firefox (WebExtension, `browser_specific_settings`) en **paquet Burn.st** :

```
source/                         destination/
├── manifest.json        ──►    ├── burnst-manifest.json
├── background.js               ├── burnst-ext-shim.js
├── content.js                  ├── burnst-conversion-report.json
├── popup.html                  ├── burnst-conversion-report.md
├── rules/news-ads.json         ├── shield/chrome-mv3-news-tidy.json
└── …                           └── … (fichiers copiés)
```

### 1. Normalisation du manifeste

- Détecte Chrome vs Firefox, MV2 vs MV3 (`background.scripts`, `service_worker`, `browser_action`, `action`, `page_action`, `options_ui`/`options_page`, `browser_specific_settings`).
- Produit un manifeste unique `burnst-manifest.json` (`BurnstManifest`) :
  - identité, icônes, description, auteur ;
  - capacités classées `full`, `partial`, `unsupported` via `permissions::translate()` ;
  - permissions d'hôte séparées ;
  - scripts de contenu, action, page d'options, ressources accessibles au web, CSP, mode navigation privée ;
  - ensembles de règles `declarativeNetRequest` statiques.
- Les clés reconnues mais sans équivalent Burn.st sont listées dans `unconverted_keys` avec leur raison (`commands`, `omnibox`, `chrome_url_overrides`, `devtools_page`, `side_panel`, `sidebar_action`, `theme`, `oauth2`, …).
- Les clés inconnues sont listées dans `dropped_manifest_keys` et signalées en avertissement.

### 2. Pont d'API

`burnst-ext-shim.js` est un shim JavaScript qui expose :

- `chrome.*` avec le style Chrome (callback en dernier argument, promesses quand Chrome les accepte) ;
- `browser.*` avec le style Firefox (promesses) ;
- les événements (`addListener`, `removeListener`, `hasListener`) ;
- `runtime.getManifest()`, `runtime.id`, `runtime.lastError`.

Il s'appuie sur un pont natif `globalThis.__burnst_native__` :

```js
__burnst_native__.invoke(api, method, args) -> Promise<any>
__burnst_native__.addEventListener(eventName) -> void
__burnst_native__.removeEventListener(eventName) -> void
```

Sans ce pont, le shim reste chargé mais aucun appel ne peut atteindre le navigateur.

### 3. Règles de blocage

Les règles `declarativeNetRequest` statiques (Chrome MV3) sont extraites vers `shield/<id>.json`, au format attendu par `burnst-shield` (liste de règles de blocage). Les règles dynamiques et les règles de session ne sont pas converties.

### 4. Rapport de conversion

`burnst-conversion-report.json` et `.md` contiennent :

- source, destination, navigateur et version de manifeste d'origine ;
- fichiers copiés et octets ;
- `capabilities`, `partial_capabilities`, `unsupported_permissions`, `unconverted_keys`, `dropped_manifest_keys`, `warnings` ;
- `completeness` (0–1) : estimation de la part de la surface de permissions déclarée qui est honorée par le runtime Burn.st ;
- `fully_supported` : vrai seulement si rien n'est partiel, non supporté, non converti ou supprimé.

Le rapport ne certifie pas qu'une extension fonctionnera : il indique ce qui a été traduit et ce qui ne l'a pas été.

## Table des permissions (extrait)

| Support | Permissions |
|---|---|
| Complètes (déclarées) | `activeTab`, `alarms`, `bookmarks`, `browsingData`, `clipboardRead/Write`, `contextMenus`/`menus`, `cookies`, `declarativeNetRequest*`, `downloads`, `history`, `idle`, `notifications`, `privacy`, `scripting`, `search`, `sessions`, `storage`, `tabs`, `topSites`, `webNavigation`, `theme`, `unlimitedStorage` |
| Partielles | `contentSettings`, `fontSettings`, `geolocation`, `management`, `offscreen`, `pageCapture`, `power`, `printing`, `sidePanel`/`sidebarAction`, `tabCapture`, `tabGroups`, `tts`, `webRequest`, `find`, `browserSettings`, `networkStatus`, `userScripts`, `dns`, `devtools`, `declarativeNetRequestFeedback` |
| Non supportées | `webRequestBlocking`, `webRequestFilterResponse`, `webRequestAuthProvider`, `proxy`, `debugger`, `nativeMessaging`, `identity`/`identity.email`, `gcm`, `printerProvider`, `certificateProvider`, `desktopCapture`, `vpnProvider`, `wallpaper`, `platformKeys`, `webAuthenticationProxy`, `readingList`, `processes`, `ttsEngine`, `loginState`, `contextualIdentities`, `pkcs11`, `captivePortal`, `activityLog`, `normandyAddonStudy`, `trials`, `geckoProfiler`, `mozillaAddons`, `telemetry`, `urlbar`, `system.*`, `enterprise.*`, `chromeos*`, `fileSystem*` |

Cette table décrit le **modèle de capacités** du convertisseur. Elle ne signifie pas que chaque méthode de chaque API est déjà disponible dans Servoshell : le runtime natif correspondant reste à écrire.

## Ce qui n'est pas fait — et pourquoi c'est important

1. **Aucun moteur d'exécution d'extensions n'est branché dans Servoshell.** Le paquet converti est inerte : rien n'injecte `burnst-ext-shim.js`, ne charge les content scripts, ne démarre le service worker ni ne fournit `__burnst_native__`.
2. **Pas de compatibilité Chromium/Firefox complète.** Même avec un runtime, les API propriétaires (debugger, nativeMessaging, proxy, identity, webRequestBlocking) ne sont pas traduisibles sans les implémenter une par une.
3. **Pas de pages d'extension** (`chrome-extension://`) ni de popup natif rendu dans l'interface Burn.st.
4. **Pas de `declarativeNetRequest` dynamique** ni de règles de session.
5. **Pas de scripts de fond persistants en arrière-plan** : MV2 `background.scripts` et MV3 `service_worker` sont décrits dans le manifeste normalisé, pas exécutés.
6. **`completeness` est une estimation déclarative**, pas une mesure de tests de bout en bout.

## Exemple fourni

`examples/chrome-mv3-news-tidy` est une extension MV3 minimaliste mais réaliste : service worker, content script CSS/JS, popup, page d'options, règles DNR. Elle sert de fixture de test et de démonstration.

```powershell
cargo run -p burnst-cli -- ext inspect examples\chrome-mv3-news-tidy\manifest.json
cargo run -p burnst-cli -- ext convert examples\chrome-mv3-news-tidy sortie-news-tidy
Get-Content sortie-news-tidy\burnst-conversion-report.md
```

## Feuille de route réaliste

1. Pont natif `__burnst_native__` dans le chrome egui pour `tabs`, `storage`, `runtime`, `action`, `notifications`, `alarms` — c'est le socle minimum de 80 % des extensions utiles.
2. Injection des content scripts via le moteur Servo (ou une passe d'injection côté embedder) et gestion d'un `browser.storage.local` par extension.
3. Isolation des privilèges : chaque extension déclare ses permissions, le pont refuse tout appel non déclaré, et les pages d'extension tournent dans une origine dédiée.
4. Import direct depuis le Chrome Web Store / Firefox Add-ons non prévu (conditions d'utilisation et signatures) ; l'import se fait depuis un dossier décompressé ou un `.crx`/`.xpi` que l'utilisateur fournit.
