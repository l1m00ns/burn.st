# Contribuer à Burn.st

Merci de l'intérêt porté au projet. Burn.st est un projet **expérimental** : les contributions sont bienvenues, à condition de respecter l'honnêteté technique du dépôt.

## Règle d'or : le fork Servo

Burn.st s'appuie sur un fork local de [Servo](https://github.com/servo/servo) (`l1m00ns/servo`), placé à côté de ce dépôt (`../servo`). **La politique de Servo amont interdit les contributions assistées par IA.** En conséquence :

- ne jamais ouvrir de PR ni d'issue sur `servo/servo` pour du code Burn.st ou produit avec de l'IA ;
- toute modification de l'intégration Servoshell reste sur le fork ;
- les signalements de sécurité concernant le fork vont sur le fork, pas en amont.

## Avant de proposer une modification

1. Ouvrir une issue (modèle prévu) ou vérifier qu'une issue existante couvre le sujet.
2. Rester factuel : ce qui est implémenté, ce qui est testé, ce qui ne l'est pas. Pas de promesse de « protection totale », pas de benchmark inventé, pas de fonctionnalité annoncée sans code.
3. Pour une faille de sécurité : suivre [SECURITY.md](SECURITY.md), jamais d'issue publique.

## Environnement

| Outil | Version | Usage |
|---|---|---|
| Rust | stable récente | crates `burnst-*` (Windows pour DPAPI/Defender) |
| Node.js | ≥ 22 | console web |
| pnpm | 12.6.0 (`packageManager`) | workspace web |

```bash
# Rust
cargo test --workspace
cargo build --release -p burnst-cli

# Web
pnpm install --frozen-lockfile
pnpm web:check
pnpm web:build
```

La CI GitHub exécute ces mêmes commandes sur `windows-latest` (Rust) et `ubuntu-latest` (web).

## Style

- **Rust** : `rustfmt` par défaut, 4 espaces, avertissements évités, pas de `unsafe` non justifié, commentaires qui expliquent le *pourquoi*.
- **TypeScript/React** : composants fonctionnels, alias `@/*`, Tailwind utilitaire + tokens CSS de `globals.css`, textes d'interface en français, accessibilité (`aria-label`, focus visible, contrastes).
- **Design** : palette graphite & braise (`#ff6b35`), polices IBM Plex locales, surfaces plates, pas d'emoji dans l'interface, pas de dépendance à un CDN.
- **Honnêteté** : toute simulation ou maquette doit être étiquetée comme telle dans l'interface et la documentation. Ne jamais persister un secret dans la démo web.
- **Commits** : messages courts, impératifs, en français ou anglais, préfixe de zone (`UI:`, `web:`, `shield:`, `docs:`…).

## Structure du dépôt

| Chemin | Rôle |
|---|---|
| `crates/` | workspace Rust (8 crates) |
| `apps/web/` | console web Next.js |
| `docs/` | architecture, sécurité, extensions, écart Chromium, issues Servo, console web |
| `data/filterlists/` | listes de filtres réelles (EasyList, EasyPrivacy, Liste FR, Peter Lowe) |
| `examples/` | extension Chrome MV3 d'exemple pour le convertisseur |
| `scripts/` | build Servoshell, export/analyse des issues Servo |
| `.github/` | CI, modèles d'issues et de PR, Dependabot |

## Ce qui n'est pas accepté

- Code copié sans licence compatible (le projet est MPL-2.0).
- Fausses affirmations de sécurité, résultats de tests non reproductibles, captures retouchées.
- Suppression des mentions « expérimental » ou des limites documentées.
- Contributions envoyées au Servo amont.

En ouvrant une PR, vous acceptez que votre contribution soit publiée sous licence MPL-2.0.
