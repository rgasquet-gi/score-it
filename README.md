<p align="center">
  <img src="branding/logo.png" alt="Score it" width="260">
</p>

<p align="center">
  <strong>Comptez les points de vos jeux de société, sur votre téléphone.</strong><br>
  WebApp mobile-first écrite en Rust · auto-hébergeable · Apache 2.0
</p>

<p align="center">
  <a href="https://github.com/rgasquet-gi/score-it/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/rgasquet-gi/score-it/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://rgasquet-gi.github.io/score-it/"><img alt="Documentation" src="https://img.shields.io/badge/docs-mdBook-FF5E56"></a>
  <a href="LICENSE"><img alt="Licence" src="https://img.shields.io/badge/licence-Apache%202.0-FFDB52"></a>
</p>

---

- **Pensé pour le pouce** : boutons ±1/±5, pavé numérique, totaux en direct.
- **25 jeux** avec leurs vraies règles de comptage : Tarot (contrats, bouts,
  appel à 5), Skull King (annonces), Skyjo (finisseur doublé), 7 Wonders
  (science calculée), jeux en équipes et coopératifs…
- **Un jeu = un fichier YAML** : champs à saisir, formules, fin de partie et
  parties d'exemple rejouées par les tests. Ajouter un jeu ne demande aucune
  compilation, même sur une instance en production.
- **Historique, classement ELO** global et par jeu, entre amis ou entre tous,
  **badges** et **récap annuel**.
- **Respect des données** : export et suppression du compte, aucun traceur.

## Installer

| | |
|---|---|
| Podman | `podman kube play deploy/podman/score-it.kube.yaml` |
| Quadlet | [`deploy/quadlet/`](deploy/quadlet/) |
| Helm (Kubernetes, K3s, RKE2, OpenShift) | `helm install score-it oci://ghcr.io/rgasquet-gi/charts/score-it` |

Image : `ghcr.io/rgasquet-gi/score-it` (amd64, arm64). Guide complet :
**[documentation](https://rgasquet-gi.github.io/score-it/)**.

## Développer

```sh
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --locked
export DATABASE_URL=postgres://scoreit:scoreit@localhost:5432/scoreit
cargo leptos watch
```

Architecture, conventions et circuit de publication :
[documentation développeur](https://rgasquet-gi.github.io/score-it/dev/architecture.html)
et [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

Code sous [Apache 2.0](LICENSE). Le nom **Score It**, le logo et les icônes
du dossier [`branding/`](branding/LICENSE) sont réservés au projet officiel :
un fork doit les remplacer. Police Poppins sous
[OFL 1.1](public/fonts/OFL.txt).
