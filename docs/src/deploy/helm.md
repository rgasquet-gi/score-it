# Kubernetes, K3s, RKE2 et OpenShift (Helm)

Le chart est publié sur ghcr.io en OCI :

```sh
helm install score-it oci://ghcr.io/rgasquet-gi/charts/score-it \
  --version 0.1.0 --namespace score-it --create-namespace \
  -f my-values.yaml
```

Un même chart, sans modification, pour les quatre plateformes :

| Plateforme | Valeurs à indiquer |
|---|---|
| Kubernetes | `ingress.enabled: true`, `ingress.className: <votre contrôleur>` |
| K3s | `ingress.enabled: true`, `ingress.className: traefik` |
| RKE2 | `ingress.enabled: true`, `ingress.className: nginx` |
| OpenShift / OKD | `route.enabled: true` |

## Sécurité des pods

Tous les pods respectent le profil **restricted** des
[Pod Security Standards](https://kubernetes.io/docs/concepts/security/pod-security-standards/) :
non-root, pas d'escalade de privilèges, toutes les capacités retirées, seccomp
`RuntimeDefault`, système de fichiers racine en lecture seule, jeton de compte
de service non monté. C'est ce qu'impose RKE2 avec le profil CIS.

Sur **OpenShift**, le chart détecte la plateforme (API `route.openshift.io`)
et ne fixe ni `runAsUser` ni `fsGroup` : la SCC `restricted-v2` les attribue
dans la plage du projet. Avec `helm template` (pas d'accès au cluster),
forcez la détection : `--set openshift=true`.

## Exemples

### K3s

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

Le stockage utilise la classe par défaut (`local-path` sur K3s).

### RKE2

```yaml
publicUrl: https://scores.example.org
ingress:
  enabled: true
  className: nginx
  host: scores.example.org
  tls:
    enabled: true
    secretName: scores-tls
networkPolicy:
  ingressNamespaceSelector:
    matchLabels:
      kubernetes.io/metadata.name: kube-system   # rke2-ingress-nginx
```

### OpenShift

```yaml
publicUrl: https://scores.apps.example.org
route:
  enabled: true
  host: scores.apps.example.org
networkPolicy:
  ingressNamespaceSelector:
    matchLabels:
      network.openshift.io/policy-group: ingress
```

### Base de données externe (CloudNativePG, service managé…)

```yaml
postgresql:
  enabled: false
externalDatabase:
  host: score-it-db-rw
  database: app
  username: app
  existingSecret: score-it-db-app    # clé "password"
  sslmode: require
```

## Ce que crée le chart

- `Deployment` de l'application (sondes `/healthz` et `/readyz`) et son `Service` ;
- `StatefulSet` PostgreSQL et son volume (si `postgresql.enabled`) ; le mot
  de passe est généré à l'installation, conservé aux mises à jour et le
  Secret est gardé à la désinstallation ;
- `Ingress` ou `Route` ;
- `NetworkPolicy` : l'application ne parle qu'à sa base, au DNS et au SMTP ;
  la base n'accepte que l'application ;
- en option : `HorizontalPodAutoscaler`, `PodDisruptionBudget`, `ConfigMap`
  de jeux supplémentaires.

`helm test score-it -n score-it` vérifie que l'application répond et joint sa
base.

## Validation

À chaque modification, la CI rend le chart pour chacune des quatre
plateformes et le valide avec kubeconform. Après chaque fusion, elle
l'installe sur un vrai cluster K3s dont le namespace impose le profil
*restricted*.

Toutes les valeurs sont commentées dans
[`values.yaml`](https://github.com/rgasquet-gi/score-it/blob/main/charts/score-it/values.yaml).
