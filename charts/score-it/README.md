# Score It Helm chart

Deploys Score It and, by default, a single-instance PostgreSQL.

```sh
helm install score-it oci://ghcr.io/rgasquet-gi/charts/score-it \
  --namespace score-it --create-namespace \
  --set publicUrl=https://scores.example.org
```

## One chart, four platforms

| Platform | What to set |
|---|---|
| **Kubernetes** | `ingress.enabled=true`, `ingress.className=<your controller>` |
| **K3s** | `ingress.enabled=true`, `ingress.className=traefik` (storage uses `local-path` by default) |
| **RKE2** | `ingress.enabled=true`, `ingress.className=nginx` |
| **OpenShift / OKD** | `route.enabled=true` (OpenShift is detected automatically) |

Every pod follows the **restricted** Pod Security Standard (RKE2's CIS
profile enforces it): non-root, no privilege escalation, all capabilities
dropped, `RuntimeDefault` seccomp, read-only root filesystem. On OpenShift
the chart does not set `runAsUser` / `fsGroup`, so the `restricted-v2` SCC
assigns them from the namespace range. Force the detection with
`openshift=true|false` (useful with `helm template`).

## Examples

K3s with Traefik and Let's Encrypt (cert-manager):

```yaml
publicUrl: https://scores.example.org
ingress:
  enabled: true
  className: traefik
  host: scores.example.org
  annotations:
    cert-manager.io/cluster-issuer: letsencrypt
  tls:
    enabled: true
```

OpenShift:

```yaml
publicUrl: https://scores.apps.example.org
route:
  enabled: true
  host: scores.apps.example.org
```

External database (e.g. CloudNativePG):

```yaml
postgresql:
  enabled: false
externalDatabase:
  host: score-it-db-rw
  existingSecret: score-it-db-app   # key "password"
```

Extra games without rebuilding the image:

```yaml
games:
  files:
    azul.yaml: |
      slug: azul
      name: Azul
      ...
```

Legal notice and GDPR contact (required by French law for a public instance;
see the [documentation](https://rgasquet-gi.github.io/score-it/deploy/legal.html)):

```yaml
legal:
  hostName: OVH SAS
  hostAddress: 2 rue Kellermann, 59100 Roubaix
  hostPhone: "1007"
  privacyEmail: rgpd@example.org
```

## Values

See [`values.yaml`](values.yaml); every value is documented there.

## Notes

- The generated database password is kept across upgrades, and its Secret is
  kept on uninstall (`helm.sh/resource-policy: keep`) together with the
  data volume.
- `networkPolicy.enabled` (default) restricts the app to its database, DNS
  and SMTP, and the database to the app. Set
  `networkPolicy.ingressNamespaceSelector` to only accept traffic from your
  ingress controller's namespace.
- `helm test score-it` checks that the application answers and reaches its
  database.
