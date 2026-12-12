# Revue du comptage, jeu par jeu

Chaque jeu est vérifié à deux niveaux, automatiquement :

1. **Logique** — `cargo test` rejoue les parties d'exemple de chaque fichier
   avec le moteur (`crates/core/tests/games.rs`).
2. **Interface** — `e2e/test_games.py` joue la première partie d'exemple de
   chaque jeu **dans un navigateur à taille de téléphone** (390 × 844) :
   placement des joueurs (et des équipes), saisie de chaque manche avec les
   vrais contrôles (puces, boutons ±, pavé numérique, interrupteurs), puis
   comparaison des totaux affichés et des gagnants de l'écran de résultats
   avec ceux attendus. Une capture de chaque jeu est enregistrée.

Les deux tournent dans la CI à chaque Pull Request.

## Résultat (première version)

**25 / 25 jeux** passent les deux niveaux.

Ajout de décembre 2026 : 13 jeux de plus (Belote, Celestia, Cerbère, Emblèmes,
Flip 7, Kronologic, Le Roi des Nains, Occupation, Odin, Petite Mer, Présages,
Traîtres à bord !, Usual Crapules) ; **38 / 38** passent les deux niveaux.
La saisie la plus longue est Flip 7 (5 champs par joueur), qui reste lisible
à 390 px.

| Jeu | Saisie | Remarques |
|---|---|---|
| 6 qui prend ! | 1 nombre par joueur | fin automatique à 66 |
| 7 Wonders | 9 nombres par joueur | la plus longue feuille ; voir « Constats » |
| Bang! | rôle (puces) + camp vainqueur | « un seul Shérif » vérifié |
| Carcassonne | 1 nombre par décompte | |
| Citadelles | 1 nombre, 3 interrupteurs, 1 bonus | « un seul premier » vérifié |
| Codenames | équipe gagnante | placement en équipes avant la partie |
| Courtisans, Oriflamme | 1 nombre | |
| Dune : Imperium | PV + épice | l'épice départage |
| Exploding Kittens, Trio | gagnant (puces) | |
| Fiesta de los Muertos | esprits apaisés | coopératif |
| Galèrapagos | interrupteur « survivant » | personne ne gagne si personne ne survit |
| Les Aventuriers du Rail | 3 nombres + interrupteur | |
| Les Cinq Rois, Papayoo, Rami | 1 nombre, pas de 1/5/10 | Papayoo : total 250 vérifié |
| Love Letter | gagnant de la manche | fin selon le nombre de joueurs |
| Saboteur | pépites | 3 manches |
| Skull King | annonce, plis, bonus | total des plis vérifié |
| Skyjo | points + finisseur | doublement du finisseur |
| Tarot | preneur, contrat, bouts, points, petit, poignée | partenaire demandé seulement à 5 |
| Terraforming Mars | 6 nombres | |
| The Crew | mission + réussite | coopératif |
| Time Bomb | camp vainqueur | équipes Sherlock / Moriarty |

## Constats et corrections

| Constat | Gravité | Correction |
|---|---|---|
| À Galèrapagos, quand un joueur ne saisissait rien, les valeurs des joueurs suivants glissaient d'une place (l'encodage des formulaires supprimait les saisies vides). | **bloquant** — mauvais gagnant | Les manches sont envoyées en JSON. Couvert par le test e2e. |
| Le fichier Love Letter n'était lu que par l'analyseur YAML du serveur (« ? » non protégé). | moyenne — fichier non portable | Libellé entre guillemets ; le test e2e relit tous les fichiers avec un second analyseur. |
| Feuilles longues : 7 Wonders demandait ~4 500 px de défilement pour 3 joueurs. | ergonomie | Les champs à un seul pas tiennent sur une ligne (libellé, −, valeur, +) : hauteur divisée par deux. |
| Au Tarot, tant que le preneur n'est pas choisi, le bouton de validation est grisé et la raison s'affiche sous les joueurs. | faible | Conservé ; message à remonter près du bouton dans une prochaine version. |
| Rami : pas de fin automatique (les règles maison varient). | faible | Fin de partie manuelle, documentée. |

## Pistes pour la suite

- **Saisie en colonnes** pour les jeux à nombreuses catégories (7 Wonders,
  Terraforming Mars) : une catégorie à la fois pour tous les joueurs, comme
  sur le carnet de score papier.
- **Variantes** de règles par jeu (Skyjo à 50 points, Tarot sans poignée…).
- **Annuler** la dernière manche d'un geste depuis l'écran de comptage.
