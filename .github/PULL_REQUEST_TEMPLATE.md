## Résumé

<!-- Ce que fait cette PR, en une ou deux phrases factuelles. -->

## Type

- [ ] Correction de bug
- [ ] Fonctionnalité
- [ ] Interface / design
- [ ] Documentation
- [ ] CI / outillage
- [ ] Refactorisation sans changement de comportement

## Périmètre

<!-- Cocher ce qui s'applique. Rappel : jamais de PR vers servo/servo. -->

- [ ] Rust (`crates/`) — `cargo test --workspace` vérifié
- [ ] CLI (`burnst-cli`) — smoke test vérifié
- [ ] Console web (`apps/web/`) — `pnpm web:check` et `pnpm web:build` vérifiés
- [ ] Documentation / `.github/`

## Vérifications

<!-- Commandes exécutées et résultat. Pas de « devrait marcher ». -->

## Limites et points d'attention

<!-- Ce qui n'est pas couvert, ce qui reste expérimental, ce qui n'a pas pu être testé. -->

## Checklist

- [ ] Aucune affirmation de sécurité non étayée, aucune mention « expérimental » retirée.
- [ ] Aucun secret, jeton ou donnée personnelle dans le diff.
- [ ] Aucune contribution destinée au Servo amont.
- [ ] Licence MPL-2.0 respectée pour tout code ajouté.
