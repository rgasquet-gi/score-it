# Ajouter un jeu

## 1. Écrire le fichier

Partez du jeu existant le plus proche dans
[`games/`](https://github.com/rgasquet-gi/score-it/tree/main/games) :

| Votre jeu ressemble à… | Partez de |
|---|---|
| une feuille de score finale (des points par joueur) | `oriflamme.yaml` |
| plusieurs catégories à additionner | `7-wonders.yaml` |
| des manches jusqu'à un score limite | `6-qui-prend.yaml` |
| un gagnant par manche | `love-letter.yaml` |
| des équipes | `codenames.yaml` |
| un jeu coopératif | `the-crew.yaml` |
| des contrats ou des annonces | `tarot.yaml`, `skull-king.yaml` |

Le [format](format.md) décrit tous les champs. Ajoutez au moins une **partie
d'exemple** qui exerce les règles délicates.

## 2. Vérifier

```sh
cargo test -p score-core --test games
```

Le test charge tous les fichiers et rejoue leurs exemples. Un message précis
indique le jeu, l'exemple et l'écart (« Léa: total 53 (expected 54) »).

## 3. Proposer

Branche `game/<slug>`, commit `game(<slug>): add <Nom>`, Pull Request : voir
[Contribuer](../dev/contributing.md).

## Sur une instance déjà installée

Pas besoin d'attendre une nouvelle version : le serveur lit plusieurs
dossiers de jeux (`GAMES_DIR=/app/games:/chemin/vers/mes-jeux`) et **recharge
les fichiers modifiés en 15 secondes**, sans redémarrage.

- **Podman / Quadlet** : montez votre dossier (voir la ligne `Volume=` en
  commentaire dans `score-it.container`).
- **Helm** : mettez vos fichiers dans `games.files` ; ils sont ajoutés au
  catalogue (ou le remplacent avec `games.replaceCatalog: true`).

Un fichier invalide n'empêche pas les autres de se charger : l'erreur est
écrite dans les journaux et affichée dans le tableau de bord admin.
