# Logo et marque

Le nom **Score It**, le logo, l'icône et les motifs sont dans le dossier
[`branding/`](https://github.com/rgasquet-gi/score-it/tree/main/branding). Ils
**ne sont pas** sous licence Apache 2.0 : tous droits réservés, réservés au
projet officiel (voir
[`branding/LICENSE`](https://github.com/rgasquet-gi/score-it/blob/main/branding/LICENSE)).

## Images officielles

Les images publiées sur `ghcr.io/rgasquet-gi/` contiennent la marque : vous
pouvez les héberger telles quelles.

## Forks et versions modifiées

Si vous modifiez Score It et publiez votre version :

1. supprimez ou remplacez le contenu de `branding/` ;
2. changez le nom de l'application.

Sans dossier de marque, l'application affiche un simple logotype texte et
continue de fonctionner. Pour utiliser vos propres images sans reconstruire,
montez un dossier et indiquez-le dans `BRANDING_DIR` :

| Fichier | Usage |
|---|---|
| `logo.png` | en-tête de l'application |
| `icon-512.png`, `icon-192.png`, `icon-180.png`, `icon-32.png` | icônes (écran d'accueil, onglet) |
