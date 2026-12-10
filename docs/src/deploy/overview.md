# Installer Score It

Score It est **une seule image conteneur** (le serveur et l'application web)
plus une base **PostgreSQL** (version 14 ou plus récente).

```text
 navigateur ──HTTPS──▶ proxy / Ingress / Route ──▶ score-it :8080 ──▶ PostgreSQL :5432
```

| Méthode | Pour | Guide |
|---|---|---|
| `podman kube play` | essayer en une commande | [Podman](podman.md) |
| Podman Quadlet | un serveur personnel, géré par systemd | [Quadlet](quadlet.md) |
| Helm | Kubernetes, K3s, RKE2, OpenShift | [Helm](helm.md) |

## Images

| Tag | Contenu |
|---|---|
| `ghcr.io/rgasquet-gi/score-it:X.Y.Z` | une version précise (recommandé en production) |
| `…:X.Y` | dernière correction de la version X.Y |
| `…:latest` | dernière version publiée |
| `…:edge` | dernier état de la branche `main` (tests) |

Les images sont publiées pour **amd64** et **arm64** (Raspberry Pi 4/5,
serveurs ARM), avec une nomenclature logicielle (SBOM) et une attestation de
provenance vérifiable :

```sh
gh attestation verify oci://ghcr.io/rgasquet-gi/score-it:0.1.0 --owner rgasquet-gi
```

L'image tourne sans privilèges : utilisateur non-root, aucun shell, système de
fichiers en lecture seule possible.

## Exposer l'application

Score It écoute en HTTP sur le port 8080. En production, placez-le derrière un
proxy HTTPS (Caddy, Traefik, nginx, Ingress, Route OpenShift) et réglez :

- `PUBLIC_URL=https://votre.domaine` (active les cookies `Secure`) ;
- `TRUST_PROXY=true` si le proxy transmet `X-Forwarded-For`.

Toutes les options : [Configuration](configuration.md).
