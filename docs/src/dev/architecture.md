# Architecture

Score It est écrit entièrement en **Rust**, côté serveur comme côté
navigateur (WebAssembly), avec [Leptos](https://leptos.dev/).

```text
crates/
├── core/       moteur de jeux : format YAML, formules, scores, classement, ELO
├── app/        interface Leptos + fonctions serveur (API)
│   ├── src/api/       fonctions serveur appelées par l'interface
│   └── src/backend/   (serveur uniquement) sessions, base, e-mail
├── frontend/   point d'entrée WebAssembly (hydratation)
└── server/     binaire `score-it` : Axum, migrations, configuration
games/          les fichiers de jeu
charts/         chart Helm
deploy/         Podman et Quadlet
docs/           cette documentation (mdBook)
```

## Rendu et interactivité

Chaque page est **rendue sur le serveur** (affichage immédiat, même sur un
téléphone lent), puis **hydratée** dans le navigateur par le module
WebAssembly, qui prend le relais pour l'interactivité. Le bundle WebAssembly
est compilé pour la taille (`opt-level = "z"`).

Les **fonctions serveur** (`#[server]`) sont l'API : l'interface les appelle
comme des fonctions Rust, Leptos les transforme en requêtes `POST /api/<nom>`.
Les types échangés sont partagés (`crates/app/src/model.rs`) : le serveur et
le navigateur ne peuvent pas diverger.

## Le moteur de jeux (`score-core`)

Bibliothèque pure, sans entrée/sortie (hors chargement d'un dossier), utilisée
par le serveur **et** par le navigateur :

1. `Game::from_yaml` lit un fichier, analyse chaque formule et vérifie que
   chaque nom utilisé existe ;
2. `score_round` calcule les points d'une manche : variables de manche,
   contrôles de cohérence, variables par joueur, puis la formule `score` ;
3. `standings` rejoue toutes les manches : totaux, classement (égalités
   partagées), gagnants, fin de partie, issue coopérative.

Le langage de formules est volontairement minuscule (pas de boucle, pas
d'affectation) : un fichier de jeu ne peut pas exécuter de code.

Le serveur **rejoue toujours** les manches avec le moteur avant d'enregistrer :
il ne fait jamais confiance aux totaux envoyés par le navigateur.

## Données

PostgreSQL, accédé avec [SQLx](https://github.com/launchbadge/sqlx) en
requêtes paramétrées. Les manches d'une partie sont stockées telles que
saisies (JSON), et les résultats (totaux, rangs, ELO) sont figés à la fin de
la partie. Migrations : `crates/server/migrations/`.

## Sessions

Un jeton aléatoire de 256 bits dans un cookie `HttpOnly`, `SameSite=Lax`
(`Secure` en HTTPS). La base ne garde que son empreinte SHA-256. Voir
[Sécurité](../security.md).
