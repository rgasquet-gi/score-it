# Versions et publication

Score It suit le [versionnage sémantique](https://semver.org/lang/fr/). Le
numéro de version est le même pour l'application, l'image et le chart Helm.

## Le circuit

1. Chaque Pull Request fusionnée sur `main` publie l'image `:edge` et
   l'installe sur un cluster K3s de test.
2. [release-please](https://github.com/googleapis/release-please) tient à
   jour une Pull Request « chore(main): release X.Y.Z » : changelog en
   français généré à partir des messages de commit, et numéro de version
   calculé (`fix:` → correctif, `feat:` → version mineure tant que la
   version est en 0.x).
3. **Fusionner cette Pull Request** crée le tag `vX.Y.Z` et la release
   GitHub, ce qui déclenche la publication :
   - image `ghcr.io/rgasquet-gi/score-it:X.Y.Z` (+ `X.Y`, `latest`), amd64
     et arm64, avec SBOM et attestation de provenance ;
   - chart `oci://ghcr.io/rgasquet-gi/charts/score-it` en version `X.Y.Z`,
     aussi attaché à la release.

## Workflows

| Fichier | Déclencheur | Rôle |
|---|---|---|
| `ci.yml` | Pull Request | formatage, clippy, tests, WebAssembly, licences |
| `helm.yml` | changement de `charts/` | lint et validation pour les 4 plateformes |
| `edge.yml` | fusion sur `main` | image `:edge` + installation sur K3s |
| `release-please.yml` | fusion sur `main` | Pull Request de release |
| `release.yml` | release publiée | images multi-architecture, chart |
| `pages.yml` | changement de `docs/` | cette documentation |
| `security.yml` | chaque semaine | failles connues (dépendances, image) |
