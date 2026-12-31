# Burn.st Web Console

Interface web **Burn.st Web Console** (`apps/web`) : une reproduction fidèle du chrome et des panneaux du navigateur Burn.st, construite avec **Next.js 16 (App Router)**, **React 19**, **Zustand 5**, **Tailwind CSS 4**, **TypeScript 5.9** et **lucide-react**.

> **Démonstration honnête.** Cette application ne charge aucun site réel et n'exécute aucun moteur de rendu. Le rendu des pages, le moteur Servo, le bloqueur réseau, le coffre chiffré et le démon Tor vivent dans les crates Rust (`crates/burnst-*`) et dans le fork Servoshell. La console sert à présenter et tester l'interface : chaque page non-`newtab` est un aperçu simulé qui l'affiche clairement.

![Console web Burn.st — page d'accueil](assets/web-home.png)

## Lancer

Depuis la racine du dépôt (Node ≥ 22, pnpm 12) :

```bash
pnpm install
pnpm web:dev        # http://localhost:3000
```

Ou depuis `apps/web/` : `pnpm dev`, `pnpm build`, `pnpm start`.

| Script racine | Effet |
|---|---|
| `pnpm web:dev` | Serveur de développement Next.js |
| `pnpm web:build` | Build de production (Turbopack) |
| `pnpm web:start` | Sert le build de production |
| `pnpm web:typecheck` | `tsc --noEmit` |
| `pnpm web:lint` | ESLint 9 (config plate `eslint-config-next`) |
| `pnpm web:check` | Typecheck + lint |

## Ce que fait la console

| Fonction | Comportement dans la console |
|---|---|
| Onglets | Nouvel onglet, fermeture, activation, `Ctrl+T` / `Ctrl+W` |
| Barre d'adresse | Résolution identique au Rust (`resolveInput`) : URL, domaine, `localhost`, sinon recherche ; suggestions ; `Ctrl+L` |
| Anti-hameçonnage | Portage TypeScript de `burnst-guard::phishing` : score 0–100, signaux détaillés, interstitiel « avertir » ou « bloquer », bandeau de risque accepté |
| Bouclier | Statistiques des règles réelles (129 073 règles réseau, etc.), listes activables, paramètres de suivi |
| Sécurité | Réglages, testeur d'URL local, état des protections |
| Coffre | Déverrouillage de démonstration en mémoire uniquement, générateur `crypto.getRandomValues`, jamais de secret persisté |
| Tor | Simulation des 4 étapes de bootstrap et des réglages du démon local ; état de session seulement |
| Favoris | Ajout, édition, suppression, épinglage, dossiers, filtre, recherche, `Ctrl+D` ; persistés en `localStorage` |
| Apparence | 5 thèmes (Minuit, AMOLED, Papier, Nord, Mousse), accents prédéfinis ou hexadécimal, arrondis, densité |
| Extensions | Analyse d'un manifeste Chrome/Firefox (exemple MV3 + import de fichier), rapport de compatibilité par classes de permissions |
| Réglages | Moteur de recherche, page d'accueil, confidentialité, réinitialisation, statistiques d'issues Servo |

Pages simulées disponibles : résultats de recherche, `servo.org`, `book.servo.org`, GitHub, MDN, Rust, Hacker News, Wikipédia, Example Domain, et une page générique explicite pour toute autre adresse.

## Architecture

```
apps/web/
├── src/app/
│   ├── layout.tsx            métadonnées FR, viewport, icône
│   ├── page.tsx              rend <BrowserShell />
│   └── globals.css           tokens, thèmes, polices IBM Plex, utilitaires
├── src/components/
│   ├── browser/              Brand, TabStrip, AddressBar, WebView, HomePage,
│   │                         PhishOverlay, SidePanel, StatusBar, Toasts, BrowserShell
│   ├── pages/                SimulatedPages (pages de démonstration + RiskBanner)
│   ├── panels/               PanelFrame + 8 panneaux (Shield, Security, Vault, Tor,
│   │                         Bookmarks, Appearance, Extensions, Settings)
│   └── ui/                   Button, Card, Badge, Toggle, Segmented
├── src/lib/
│   ├── data.ts               thèmes, accents, moteurs, panneaux, stats, défauts
│   ├── phishing.ts           portage local de l'anti-hameçonnage Rust
│   ├── extension-report.ts   portage des classes de permissions burnst-ext
│   ├── resolve.ts            résolution de saisie (URL / recherche)
│   ├── cn.ts, types.ts       helpers et types partagés
├── src/store/useBurnst.ts    store Zustand + persistance ciblée
└── public/                   burnst.svg, polices IBM Plex + licence OFL
```

### État et persistance

`useBurnst` est un store Zustand unique. La persistance utilise `persist` avec `skipHydration: true` et `createJSONStorage` : seuls les champs listés dans `partialize` (onglets, favoris, réglages, apparence, note, statut des listes) vont dans `localStorage`. Les états sensibles ou éphémères — coffre déverrouillé, mot de passe généré, navigation en attente, Tor, toasts — restent en mémoire et disparaissent au rechargement. `BrowserShell` déclenche `useBurnst.persist.rehydrate()` au montage et affiche un écran de chargement jusqu'à `hydrated` pour éviter tout décalage d'hydratation SSR.

Les variables de thème (`--bg`, `--surface`, `--accent`, `--radius`, …) sont injectées sur la racine de `BrowserShell` à partir de `THEMES` et des réglages ; `color-scheme` suit le thème clair/sombre.

### Thèmes et polices

Les palettes reprennent celles de `crates/burnst-core/src/theme.rs` : Minuit graphite/braise (défaut), AMOLED, Papier chaud, Nord, Mousse. Les polices IBM Plex Sans et IBM Plex Mono sont servies localement depuis `public/fonts` (OFL 1.1), sans requête externe.

## Raccourcis

| Raccourci | Action |
|---|---|
| `Ctrl+L` | Focus barre d'adresse, texte sélectionné |
| `Enter` | Naviguer (avec analyse anti-hameçonnage) |
| `Ctrl+T` | Nouvel onglet |
| `Ctrl+W` | Fermer l'onglet actif |
| `Ctrl+D` | Ajouter/retirer le favori de la page courante |
| `Échap` | Fermer le panneau ou l'interstitiel de risque |

## Captures

| Bouclier | Hameçonnage bloqué |
|---|---|
| ![Bouclier](assets/web-shield.png) | ![Interstitiel anti-hameçonnage](assets/web-phishing.png) |

| Coffre (démo) | Apparence — thème Papier |
|---|---|
| ![Coffre](assets/web-vault.png) | ![Thème Papier](assets/web-appearance-paper.png) |

| Accueil mobile (390 px) | Panneau mobile (surcouche) |
|---|---|
| ![Accueil mobile](assets/web-home-mobile.png) | ![Apparence mobile](assets/web-appearance-paper-mobile.png) |

Vérifié en 390×844 : aucun débordement horizontal, barre d'adresse compactée (précédent/recharger, favori, panneaux), panneaux en surcouche avec fond assombri.

## Vérification

```bash
pnpm install --frozen-lockfile
pnpm web:check
pnpm web:build
```

Dernière vérification locale (31/12/2026) : typecheck et lint propres, build Next.js 16.5.3 réussi, 0 erreur console navigateur. Captures desktop 1440×900 via Chrome headless ; la mise en page mobile (< 1024 px) affiche les panneaux en surcouche avec fond assombri.

## Limites assumées

- **Pas de moteur de rendu** : aucune page réelle n'est chargée ; la console est une démonstration d'interface.
- **Analyse anti-hameçonnage** : heuristiques identiques au Rust, aucun appel réseau, aucune liste de réputation en ligne.
- **Coffre** : déverrouillage et génération de mot de passe de démonstration ; aucun stockage de secret. Le vrai coffre est `burnst-vault` (Argon2id + XChaCha20-Poly1305 + DPAPI).
- **Tor** : animation de bootstrap et formulaire de réglages ; le vrai contrôle du démon est dans `burnst-net`, et le routage du trafic Servo via Tor n'est pas encore câblé.
- **Extensions** : rapport d'analyse de manifeste ; ce n'est pas un moteur d'exécution d'extensions.
- **Persistance** : `localStorage` uniquement, par navigateur et par origine.
