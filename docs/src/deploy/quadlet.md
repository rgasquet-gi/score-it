# Podman Quadlet

[Quadlet](https://docs.podman.io/en/latest/markdown/podman-systemd.unit.5.html)
transforme des fichiers `.container`, `.volume` et `.network` en services
systemd. Les fichiers sont dans
[`deploy/quadlet/`](https://github.com/rgasquet-gi/score-it/tree/main/deploy/quadlet).

| Fichier | Rôle |
|---|---|
| `score-it.network` | réseau privé entre l'application et sa base |
| `score-it-db.volume` | données PostgreSQL |
| `score-it-db.container` | PostgreSQL 17 |
| `score-it.container` | l'application, en lecture seule et sans capacités |
| `score-it.env.example` | réglages optionnels (adresse publique, e-mail) |

## Installation sans root

```sh
mkdir -p ~/.config/containers/systemd ~/.config/score-it
cp deploy/quadlet/score-it.network deploy/quadlet/score-it*.container \
   deploy/quadlet/score-it-db.volume ~/.config/containers/systemd/
cp deploy/quadlet/score-it.env.example ~/.config/score-it/score-it.env
$EDITOR ~/.config/score-it/score-it.env

openssl rand -hex 16 | podman secret create score-it-db-password -

systemctl --user daemon-reload
systemctl --user start score-it.service
loginctl enable-linger "$USER"     # garder les services après déconnexion
```

L'application est sur <http://localhost:8080>. Journaux :
`journalctl --user -u score-it -f`.

## Installation système

Copiez les fichiers dans `/etc/containers/systemd/`, le fichier d'environnement
où vous voulez (adaptez la ligne `EnvironmentFile=`), puis utilisez
`systemctl` sans `--user`.

## Mises à jour automatiques

Les deux conteneurs portent `AutoUpdate=registry` :

```sh
systemctl --user enable --now podman-auto-update.timer
```

Pour figer une version, remplacez `:latest` par `:X.Y.Z` dans
`score-it.container`.

## Derrière un proxy HTTPS

Exemple avec Caddy :

```text
scores.example.org {
    reverse_proxy localhost:8080
}
```

Puis dans `score-it.env` : `PUBLIC_URL=https://scores.example.org` et
`TRUST_PROXY=true`.
