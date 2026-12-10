# Contribuer

Le guide complet est dans
[`CONTRIBUTING.md`](https://github.com/rgasquet-gi/score-it/blob/main/CONTRIBUTING.md).
En bref :

- une branche courte par sujet (`feat/`, `fix/`, `game/`, `docs/`, `ci/`,
  `chore/`), jamais de commit direct sur `main` ;
- de **petits commits** au format
  [Conventional Commits](https://www.conventionalcommits.org/fr/) ;
- une Pull Request vers `main`, fusionnée par **« Rebase and merge »** une
  fois le check `ci` vert.

```text
main ──●────────────────────●──●──────────●  v0.2.0
        \                  /  /
         feat/mon-sujet ──●──●   (rebase and merge)
```
