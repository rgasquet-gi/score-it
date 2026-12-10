# Format des fichiers de jeu

Chaque jeu est décrit par **un fichier YAML** dans le dossier `games/`. Ajouter
ou corriger un jeu ne demande aucune compilation : l'application charge le
dossier au démarrage (et le relit sans redémarrage, voir
[Ajouter un jeu](adding.md)).

Un fichier décrit **ce que l'on saisit** (les champs), **comment on compte**
(des formules) et **comment la partie se termine**. Il contient aussi des
**parties d'exemple** avec leur résultat attendu, rejouées par les tests à
chaque Pull Request : une formule fausse ne peut pas atteindre les joueurs.

## Exemple complet : Skyjo

```yaml
slug: skyjo
name: Skyjo
category: Cartes
description: Ayez le moins de points possible quand la partie s'arrête.
tags: [cartes, famille, rapide]
players: { min: 2, max: 8 }
winner: lowest
rounds:
  label: Manche
  end_when: "max_total >= 100"
round_inputs:
  - key: closer
    label: Qui a retourné toutes ses cartes ?
    type: player
    optional: true
player_inputs:
  - key: points
    label: Points de la manche
    type: int
    min: -24
    max: 144
    steps: [1, 5]
score: "if(is_closer and points > 0 and points >= others_min(points), points * 2, points)"
examples:
  - name: Le finisseur est doublé quand il n'a pas le plus petit score
    players: [Léa, Hugo, Inès]
    rounds:
      - round: { closer: Léa }
        players: { Léa: { points: 10 }, Hugo: { points: 25 }, Inès: { points: 30 } }
    expect:
      totals: { Léa: 10, Hugo: 25, Inès: 30 }
      winners: [Léa]
```

## Champs du fichier

| Champ | Obligatoire | Rôle |
|---|---|---|
| `slug` | oui | Identifiant stable : `a-z`, `0-9`, `-`. Ne jamais le changer une fois publié. |
| `name` | oui | Nom affiché. |
| `category`, `description`, `tags` | non | Affichage, recherche et recommandations. |
| `rules_url` | non | Lien vers les règles officielles. |
| `players` | oui | `{ min, max }` joueurs. |
| `mode` | non | `competitive` (défaut), `cooperative` ou `teams`. |
| `teams` | si `mode: teams` | `{ count, names }`. |
| `rating` | non | Mettre à jour l'ELO. Défaut : oui, sauf coopératif. |
| `winner` | non | `highest` (défaut) ou `lowest`. |
| `rounds` | non | `label` (« Manche », « Donne »…), `max` (nombre de manches), `end_when` (condition de fin). |
| `round_inputs` | non | Valeurs saisies **une fois par manche** (le preneur, le contrat…). |
| `player_inputs` | non | Valeurs saisies **pour chaque joueur** à chaque manche. |
| `vars` | non | Valeurs intermédiaires calculées une fois par manche, dans l'ordre. |
| `player_vars` | non | Valeurs intermédiaires calculées pour chaque joueur, dans l'ordre. |
| `score` | oui | Formule : points du joueur pour la manche. |
| `outcome` | si coopératif | Formule : la table a-t-elle gagné ? |
| `win_if` | non | Condition supplémentaire pour gagner (ex. `total > 0`). |
| `checks` | non | Contrôles de cohérence d'une manche, avec un message. |
| `help` | non | Astuce affichée pendant le comptage. |
| `examples` | oui (tests) | Parties d'exemple et résultat attendu. |

## Les champs de saisie

```yaml
- key: points            # nom utilisé dans les formules (snake_case)
  label: Points pris     # texte affiché
  type: int              # voir le tableau
  min: 0
  max: 250
  default: 0
  steps: [1, 5, 10]      # boutons rapides −10 −5 −1 +1 +5 +10
  optional: true         # peut rester vide (joueur, équipe)
  show_if: "players == 5"  # n'est demandé que si la condition est vraie
  help: Texte d'aide sous le champ.
```

| `type` | Saisie | Valeur dans les formules |
|---|---|---|
| `int` | entier, boutons ± et pavé numérique | nombre |
| `number` | décimal | nombre |
| `bool` | interrupteur oui / non | vrai / faux (1 / 0 dans un calcul) |
| `choice` | liste `options: [{ value, label }]` | la `value` choisie |
| `player` | un joueur de la table (manche uniquement) | `is_<key>` vrai pour ce joueur, `has_<key>` vrai si renseigné |
| `team` | une équipe (manche, mode `teams`) | `is_<key>` vrai pour les membres de l'équipe |

## Les formules

Les formules sont de petites expressions, volontairement limitées : pas de
boucle, pas de variable modifiable, aucun accès à autre chose que les valeurs
de la partie. Un fichier de jeu ne peut donc pas exécuter de code.

**Opérateurs** : `+ - * / %`, `== != < <= > >=`, `and or not` (ou `&& || !`),
parenthèses.

**Fonctions** :

| Fonction | Exemple | Résultat |
|---|---|---|
| `if(c, a, b)` | `if(won, 25, -25)` | `a` si `c` est vrai, sinon `b` |
| `min(…)`, `max(…)` | `min(tablets, compasses, gears)` | plus petit / plus grand |
| `abs`, `floor`, `ceil`, `round` | `floor(coins / 3)` | arrondis |
| `clamp(x, lo, hi)` | `clamp(points, 0, 100)` | borne `x` |
| `pick(i, a, b, …)` | `pick(bouts, 56, 51, 41, 36)` | la valeur n° `i` (à partir de 0) |

**Agrégats sur les joueurs** (dans `vars`, `player_vars`, `score`, `checks`,
`outcome`) : `sum_of(x)`, `min_of(x)`, `max_of(x)`, `count_of(condition)`,
et pour comparer un joueur aux autres : `others_min(x)`, `others_max(x)`,
`others_sum(x)`.

**Valeurs disponibles** :

| Nom | Où | Signification |
|---|---|---|
| `players` | partout | nombre de joueurs |
| `round` | manche, fin | numéro de la manche (à partir de 1) |
| `total` | joueur, `win_if` | total du joueur avant cette manche (après la partie pour `win_if`) |
| `team` | joueur | numéro d'équipe du joueur |
| `position` | joueur | place à table (à partir de 1) |
| `max_total`, `min_total` | `end_when` | plus grand / plus petit total après la manche |
| vos `key`, `vars`, `player_vars` | selon leur portée | valeurs saisies et calculées |

## Fin de partie et vainqueurs

- `rounds.max: 1` : une seule feuille de score (décompte final).
- `rounds.max: 10` : la partie se termine après 10 manches.
- `rounds.end_when: "max_total >= 66"` : vérifié après chaque manche.
- Sans l'un ni l'autre, les joueurs terminent la partie eux-mêmes.

Le classement suit `winner`. Les égalités partagent le même rang (1, 1, 3…) et
tous les premiers gagnent. En coopératif, toute la table gagne si `outcome` est
vrai sur la dernière manche.

## Parties d'exemple

```yaml
examples:
  - name: Garde gagnée à 4 joueurs
    players: [Léa, Hugo, Inès, Tom]
    teams: [1, 1, 2, 2]          # seulement en mode teams
    rounds:
      - round: { taker: Léa, contract: 2, bouts: 2, points: 51 }   # joueurs par leur nom
        players: { Léa: { petit: 0 } }
    expect:
      totals: { Léa: 210, Hugo: -70 }
      winners: [Léa]
      finished: false
      outcome: true              # seulement en coopératif
```

Chaque jeu doit avoir au moins un exemple. Choisissez des parties qui
exercent les règles délicates (doublement, égalités, départage, fin de
partie) : ce sont elles qui protègent le comptage contre les régressions.
