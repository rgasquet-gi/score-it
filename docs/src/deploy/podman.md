# Podman

## En une commande (`podman kube play`)

Le fichier
[`deploy/podman/score-it.kube.yaml`](https://github.com/rgasquet-gi/score-it/blob/main/deploy/podman/score-it.kube.yaml)
décrit un pod avec Score It et PostgreSQL.

```sh
curl -LO https://raw.githubusercontent.com/rgasquet-gi/score-it/main/deploy/podman/score-it.kube.yaml
# Remplacez CHANGE-ME par un vrai mot de passe :
sed -i "s/CHANGE-ME/$(openssl rand -hex 16)/" score-it.kube.yaml
podman kube play score-it.kube.yaml
```

Ouvrez <http://localhost:8080>. Arrêt : `podman kube down score-it.kube.yaml`
(les données restent dans le volume `score-it-db`).

## Avec `podman run`

```sh
podman network create score-it
openssl rand -hex 16 | podman secret create score-it-db-password -

podman run -d --name score-it-db --network score-it \
  -v score-it-db:/var/lib/postgresql/data \
  -e POSTGRES_USER=scoreit -e POSTGRES_DB=scoreit \
  -e PGDATA=/var/lib/postgresql/data/pgdata \
  -e POSTGRES_PASSWORD_FILE=/run/secrets/score-it-db-password \
  --secret score-it-db-password \
  docker.io/library/postgres:17

podman run -d --name score-it --network score-it -p 8080:8080 \
  -e DB_HOST=score-it-db -e DB_USER=scoreit -e DB_NAME=scoreit \
  -e DB_PASSWORD_FILE=/run/secrets/score-it-db-password \
  --secret score-it-db-password \
  --read-only --cap-drop=ALL --security-opt=no-new-privileges \
  ghcr.io/rgasquet-gi/score-it:latest
```

Pour un service qui redémarre avec la machine, préférez [Quadlet](quadlet.md).
