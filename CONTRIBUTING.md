# Contribuer à Score It

Merci de votre intérêt ! Score It est sous licence [Apache 2.0](LICENSE), à
l'exception du dossier [`branding/`](branding/LICENSE) (nom, logo, icônes), qui
reste réservé au projet officiel.

## Branches

`main` est toujours déployable et protégée : on n'y pousse jamais directement.

| Préfixe | Usage | Exemple |
|---|---|---|
| `feat/` | nouvelle fonctionnalité | `feat/tarot-chelem` |
| `fix/` | correction de bug | `fix/skyjo-double-score` |
| `game/` | ajout ou correction d'un fichier de jeu | `game/azul` |
| `docs/` | documentation | `docs/deploy-quadlet` |
| `ci/` | intégration continue, releases | `ci/release-helm` |
| `chore/` | maintenance, dépendances | `chore/bump-leptos` |

Une branche = un sujet, courte durée de vie, supprimée après fusion.

```sh
git switch main && git pull
git switch -c feat/mon-sujet
# ... petits commits ...
git push -u origin feat/mon-sujet
```

Puis ouvrez une Pull Request vers `main`.

## Commits

Petits commits, un changement cohérent chacun, au format
[Conventional Commits](https://www.conventionalcommits.org/fr/) :

```
feat(core): add per-round sanity checks
fix(ui): keep the keypad above the iOS keyboard
game(tarot): add the chelem bonus
docs: explain Quadlet deployment
```

Types acceptés : `feat`, `fix`, `game`, `docs`, `test`, `refactor`, `perf`,
`build`, `ci`, `chore`. Le changelog et le numéro de version sont calculés à
partir de ces messages.

## Pull Requests

- La CI (`ci`) doit être verte : formatage, clippy, tests, exemples de jeux,
  licences.
- Fusion par **« Rebase and merge »** : les petits commits restent visibles et
  l'historique reste linéaire. Pas de squash, pas de commit de fusion.
- Si `main` a avancé, rebasez votre branche (`git rebase origin/main`) plutôt
  que de fusionner `main` dedans.

## Releases

[release-please](https://github.com/googleapis/release-please) maintient une
PR « chore(main): release x.y.z » qui regroupe le changelog. La fusionner crée
le tag `vx.y.z`, qui publie l'image, le chart Helm et la release GitHub.

## Protection de `main` (mainteneurs)

Le fichier [`.github/rulesets/protect-main.json`](.github/rulesets/protect-main.json)
décrit les règles de `main` : PR obligatoire, CI `ci` verte, historique
linéaire, fusion par rebase uniquement, ni force-push ni suppression.

Pour l'appliquer : **Settings → Rules → Rulesets → New ruleset → Import a
ruleset**, puis choisir ce fichier. Dans **Settings → General → Pull
Requests**, cochez aussi « Allow rebase merging » (seul), « Automatically
delete head branches » et « Allow auto-merge ».

## Vérifier en local avant de pousser

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
