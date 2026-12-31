# Sécurité et modèle de menace

> **Avertissement.** Burn.st est un projet expérimental, non audité. Les mécanismes ci-dessous sont implémentés et testés contre des scénarios précis, mais aucun ne doit être présenté comme une garantie absolue. Un logiciel ne peut pas promettre d'être « protégé contre les RAT » ou « contre les keyloggers » de façon générale ; cette page explique ce qui est réellement couvert, comment, et où sont les angles morts.

## 1. Coffre de mots de passe (`burnst-vault`)

### Ce qui est fait

| Élément | Choix |
|---|---|
| Dérivation de clé | Argon2id v0x13, 19 Mio de mémoire, 2 passes, 1 voie (minimum OWASP 2024), sel aléatoire de 16 octets par coffre |
| Chiffrement | XChaCha20-Poly1305 (AEAD, clé 256 bits, nonce 24 octets) |
| Nonce | régénéré aléatoirement à **chaque** sauvegarde |
| Intégrité | l'en-tête complet (magic, version, paramètres KDF, sel, cipher) est placé dans les données authentifiées associées (AAD) ; le modifier invalide le tag Poly1305 |
| Anti-rétrogradation | réduire les paramètres KDF ou échanger le sel change l'AAD et fait échouer le déchiffrement (test dédié) |
| Mémoire | tampons de mots de passe et clés dérivées zéroïsés à la libération ; le mot de passe maître n'est jamais stocké |
| Échec | mauvais mot de passe et fichier altéré donnent le même échec générique |
| Windows | le fichier scellé est enveloppé par DPAPI (`CryptProtectData`, portée utilisateur, entropie propre à Burn.st), sauf `--no-dpapi` |
| Interface | verrouillage automatique après inactivité, effacement du presse-papiers après 20 s, clavier aléatoire à l'écran pour la saisie du mot de passe maître, révélation à la demande |

Les primitives sont celles de `RustCrypto` (`argon2`, `chacha20poly1305`, `zeroize`), pas une cryptographie inventée. Le caractère « custom » porte sur le format de coffre, la liaison AAD et l'enveloppe DPAPI.

### Limites honnêtes face à un RAT ou un keylogger

- **RAT avec exécution de code sous votre session Windows** : il peut lire la mémoire du processus Burn.st quand le coffre est déverrouillé, poser un hook clavier global avant la saisie, capturer l'écran, ou appeler DPAPI à votre place (l'entropie est dans le code source ouvert). DPAPI protège le fichier au repos contre la copie hors de votre compte, pas contre un code malveillant qui tourne sous votre compte.
- **Keylogger noyau / pilote / matériel** : aucun logiciel en espace utilisateur ne peut l'empêcher. Le clavier aléatoire à l'écran complique les keyloggers naïfs qui lisent les codes de touches ; il ne résiste ni à la capture d'écran répétée, ni à l'analyse de la mémoire.
- **Presse-papiers** : un logiciel malveillant qui surveille le presse-papiers peut lire un mot de passe copié avant l'effacement. L'effacement à 20 s réduit la fenêtre, il ne l'annule pas.
- **Verrouillage automatique** : protège contre un accès physique après inactivité, pas contre un code qui contrôle déjà la session.
- **Coffre unique** : pas de partage multi-appareils, pas de synchronisation, pas de récupération si le mot de passe maître est perdu. Un seul fichier corrompu = coffre perdu sauf sauvegarde.
- **Pas d'audit** : le format et l'implémentation n'ont pas été relus par un cryptographe indépendant.

## 2. Anti-hameçonnage (`burnst-guard::phishing`)

Analyse **entièrement locale**, sans appel réseau ni liste de réputation en ligne. Le score (0–100) additionne des indices pondérés :

- marque connue (Microsoft, PayPal, banques françaises, etc.) présente dans un sous-domaine ou un label qui n'appartient pas au domaine officiel ;
- homoglyphes / alphabets mixtes / punycode (`unicode_host` affiché à côté de l'hôte) ;
- distance d'édition faible entre le domaine et une marque (typosquatting) ;
- userinfo trompeuse (`https://banque.fr@attaquant.tld`) ;
- TLD à risque, IP littérale, port inhabituel, chemin très profond ou très long, mots-clés d'appât (`verify`, `login`, `secure`, `compte`, …), absence de TLS vers un service sensible.

Seuils : `Suspicious` ≥ 25, `Dangerous` ≥ 60.

### Intégration

- **Servoshell** : chaque navigation demandée par l'utilisateur (barre d'adresse, favoris, panneaux) passe par `BurnstUi::phishing_check()`. Si le rapport est risqué, la navigation est retenue et un interstitiel s'affiche :
  - mode « avertir » : *Retour en sécurité* ou *Continuer quand même* ;
  - mode « bloquer » : *Retour en sécurité* ou *Panneau Sécurité*, pas de poursuite.
- **Aperçu** : même logique avec des onglets simulés.
- **CLI** : `burnst phish <url> [--json]`.

### Limites

- Heuristiques : un site d'hameçonnage ciblé sur un domaine neuf, sans marque connue et sans mot-clé, passe. Inversement, un site légitime au nom proche d'une marque peut déclencher un faux positif.
- **Les liens cliqués à l'intérieur d'une page web ne sont pas interceptés** dans Servoshell aujourd'hui : ils sont chargés directement par le moteur. Seules les navigations initiées par l'interface Burn.st sont contrôlées.
- Pas de mise à jour automatique de listes de réputation, pas de vérification TLS/certificat, pas de réputation de domaine.
- La barre d'adresse peut être masquée en plein écran demandé par la page ; l'interstitiel ne s'applique pas aux liens internes.

## 3. Analyse des téléchargements (`burnst-guard::download`, `defender`)

- **Statique uniquement** : le fichier n'est jamais exécuté. Détection par magic bytes, extension réelle vs annoncée (double extension type `facture.pdf.exe`), scripts, macros Office, raccourcis, HTML/JS, archives, entropie de Shannon élevée, URL embarquées, test EICAR.
- **Taille** : les 8 premiers Mio sont analysés ; au-delà, l'analyse est partielle et doit être signalée comme telle.
- **Quarantaine** : déplacement dans un dossier de quarantaine + métadonnées JSON ; restauration explicite.
- **Defender** : appel optionnel à `MpCmdRun.exe` si présent, avec délai maximal ; aucune télémétrie Burn.st.
- **Limites** : un binaire chiffré/packé ou une nouvelle famille de malware passe sans difficulté. Ce n'est pas un moteur antivirus complet : pas d'émulation, pas de signatures, pas de cloud, pas de protection comportementale.
- **Servoshell** : l'analyse n'est **pas encore branchée automatiquement** sur les téléchargements du moteur ; elle existe dans le panneau Sécurité, la CLI et les tests.

## 4. Tor (`burnst-net`)

- Burn.st **n'embarque pas Tor**. Il pilote un démon Tor local existant (Tor Browser, Expert Bundle, service système) :
  - sonde SOCKS5 sur `127.0.0.1:9050` par défaut ;
  - port de contrôle 9051 : `AUTHENTICATE`, état de bootstrap, liste des circuits, `SIGNAL NEWNYM` ;
  - lancement optionnel d'un binaire `tor` configuré.
- L'interface propose connexion en un clic, nouveau circuit, réglages d'hôte/ports/mot de passe.
- **Limites** :
  - le routage du trafic Servo via SOCKS5 n'est **pas câblé** : activer Tor dans l'interface enregistre le réglage, mais le moteur continue à utiliser sa configuration réseau propre ;
  - aucune garantie d'étanchéité (DNS, WebRTC, préconnexions, fuites de taille) tant que le proxy n'est pas appliqué au niveau du moteur et vérifié ;
  - le port de contrôle Tor parle en clair sur la boucle locale ; utiliser un mot de passe de contrôle fort ;
  - `--launch` exécute un binaire présent sur la machine ; vérifiez son chemin.

## 5. Sandboxing et isolation

Burn.st n'ajoute pas encore de bac à sable propre. Il hérite de ce que Servo fournit :

- compilation multiprocessus activée par défaut dans Servoshell, mais l'exécution multiprocessus est demandée par l'option `-M` (l'option `opts.multiprocess` vaut `false` par défaut dans `components/config/opts.rs`) ;
- le bac à sable de contenu (`-S`, `components/constellation/sandboxing.rs`) repose sur `gaol` et n'a de profil que pour **macOS et Linux** ;
- sur **Windows**, `spawn_multiprocess()` lance un processus enfant « unsandboxed » (`Process::Unsandboxed`), et `content_process_sandbox_profile()` journalise « Sandboxed multiprocess is not supported on this platform » puis termine le processus ;
- il n'y a pas d'équivalent Chromium de la isolation de site par processus, du partitionnement strict par origine ou du sandbox de GPU/réseau.

Voir [CHROMIUM-GAP.md](CHROMIUM-GAP.md) pour l'audit détaillé. Toute personne souhaitant utiliser Burn.st sur des sites hostiles doit considérer le poste comme exposé au même niveau que le moteur Servo de développement.

## 6. Extensions

Le convertisseur produit des fichiers et un shim JavaScript, mais **aucun runtime d'extension n'est branché dans Servoshell**. Un paquet converti n'exécute donc rien dans le navigateur à ce jour. Les permissions dangereuses sont classées et signalées, pas neutralisées. Voir [EXTENSIONS.md](EXTENSIONS.md).

## 7. Données locales

- Réglages et favoris : JSON en clair dans le dossier de configuration (non chiffrés). Ne pas y mettre de secrets.
- Listes de filtres : fichiers téléchargés manuellement dans `data/filterlists` ; il n'y a pas encore de mise à jour automatique signée.
- Aucune télémétrie, aucun compte, aucun serveur Burn.st.
- L'application `burnst-preview` et la CLI n'ouvrent aucun port d'écoute ; le client de contrôle Tor se connecte uniquement vers l'hôte configuré.

## 8. Ce qu'il faudrait avant de parler de sécurité « avancée »

1. Audit cryptographique externe du format de coffre et de l'enveloppe DPAPI.
2. Interception réseau dans Servo (ou proxy local obligatoire) pour appliquer réellement le bouclier, Tor et les règles d'extension.
3. Interception de toutes les navigations (pas seulement celles de l'interface) avant chargement.
4. Hook de téléchargement + analyse avant écriture/exécution.
5. Profils de sandbox Windows (AppContainer/Job Objects/LPAC) et isolation par site.
6. Mises à jour signées des listes de filtres et du convertisseur.
7. Tests adversariaux, fuzzing des parseurs de listes/manifests/archives, et suivi des CVE du moteur.
