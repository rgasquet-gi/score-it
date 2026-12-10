# Score It

**Score It** compte les points de vos jeux de société, sur téléphone, et garde
la mémoire de vos parties : historique, classements entre amis, badges et
récapitulatif de l'année.

- **Pensé pour le téléphone** : de gros boutons ±1/±5 au pouce, le pavé
  numérique quand il faut, les totaux qui se mettent à jour en direct.
- **25 jeux prêts à l'emploi**, du Skyjo au Tarot en passant par Skull King,
  avec leurs vraies règles de comptage (contrats, annonces, équipes,
  coopératif…).
- **Ajouter un jeu sans programmer** : un fichier YAML décrit les champs à
  saisir et les formules de calcul.
- **Classement ELO** global et par jeu, entre amis ou entre tous les joueurs.
- **Auto-hébergeable** : une image conteneur, des fichiers Podman et Quadlet,
  un chart Helm pour Kubernetes, K3s, RKE2 et OpenShift.
- **Libre** : code sous licence [Apache 2.0](license.md), écrit en Rust.

## Par où commencer ?

| Vous voulez… | Lisez |
|---|---|
| utiliser l'application | [Premiers pas](guide/getting-started.md) |
| l'installer chez vous | [Vue d'ensemble de l'installation](deploy/overview.md) |
| ajouter un jeu | [Ajouter un jeu](games/adding.md) |
| contribuer au code | [Environnement de développement](dev/setup.md) |

## Essayer en une commande

```sh
curl -LO https://raw.githubusercontent.com/rgasquet-gi/score-it/main/deploy/podman/score-it.kube.yaml
sed -i "s/CHANGE-ME/$(openssl rand -hex 16)/" score-it.kube.yaml
podman kube play score-it.kube.yaml
```

Puis ouvrez <http://localhost:8080>.
