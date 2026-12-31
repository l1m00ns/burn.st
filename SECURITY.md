# Sécurité

Burn.st est un projet **expérimental, non audité**. Le modèle de menace complet, les choix cryptographiques du coffre, les limites face aux RATs/keyloggers, le statut de Tor et de l'analyse des téléchargements vivent dans **[docs/SECURITY.md](docs/SECURITY.md)**. L'écart avec Chromium est documenté dans **[docs/CHROMIUM-GAP.md](docs/CHROMIUM-GAP.md)**.

## Signaler une vulnérabilité

Merci de **ne pas ouvrir d'issue publique** pour une faille exploitable.

1. Utilisez l'onglet **Security → Report a vulnerability** du dépôt (`l1m00ns/burn.st`) pour ouvrir un avis privé (GitHub Private Vulnerability Reporting).
2. Décrivez : version/commit, système, étapes de reproduction, impact réel observé, correctif éventuel.
3. Aucun délai contractuel n'est promis — c'est un projet personnel — mais chaque signalement est lu et traité.

Les rapports concernant **le fork Servo** (`l1m00ns/servo`) ne doivent pas être envoyés à l'équipe Servo amont : signalez-les sur le fork, ou en amont uniquement s'ils reproduisent sur `servo/servo` sans code Burn.st.

## Périmètre

| Dans le périmètre | Hors périmètre |
|---|---|
| Contournement du coffre `burnst-vault` sans mot de passe maître | RAT/keylogger déjà en exécution sous la session utilisateur |
| Fuite de secrets via journaux, presse-papiers, fichiers temporaires | Attaques matérielles, accès physique, keylogger noyau |
| Faux négatifs/faux positifs de l'anti-hameçonnage exploités en scénario réaliste | « Garantie » de protection générale |
| Évasion du moteur de filtres `burnst-shield` | Fuites réseau de Servo/Tor non câblées (voir CHROMIUM-GAP) |
| XSS/injection dans la console web de démonstration | La console web ne charge aucun site réel : ce n'est pas un moteur de rendu |

## Version supportée

Seule la branche `main` reçoit des correctifs. Version actuelle : `0.1.0` (expérimentale).
