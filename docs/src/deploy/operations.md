# Mises à jour et sauvegardes

## Mettre à jour

Les migrations de base de données s'appliquent au démarrage : changer de
version suffit.

- **Podman / Quadlet** : `podman auto-update` (ou changez le tag et
  redémarrez le service).
- **Helm** : `helm upgrade score-it oci://ghcr.io/rgasquet-gi/charts/score-it --version X.Y.Z --reuse-values`.

Lisez le [changelog](https://github.com/rgasquet-gi/score-it/blob/main/CHANGELOG.md)
avant une mise à jour de version mineure (0.**X**.0) : les changements
incompatibles y sont signalés.

## Sauvegarder

Tout est dans PostgreSQL. Une sauvegarde logique quotidienne suffit :

```sh
# Podman
podman exec score-it-db pg_dump -U scoreit -Fc scoreit > score-it-$(date +%F).dump

# Kubernetes
kubectl -n score-it exec statefulset/score-it-db -- \
  pg_dump -U scoreit -Fc scoreit > score-it-$(date +%F).dump
```

Restauration :

```sh
pg_restore -U scoreit -d scoreit --clean --if-exists score-it-AAAA-MM-JJ.dump
```

Les jeux ajoutés par ConfigMap ou dossier monté font partie de votre
configuration : versionnez-les avec elle.
