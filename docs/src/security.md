# Sécurité

## Signaler une faille

N'ouvrez pas d'issue publique : utilisez
[« Report a vulnerability »](https://github.com/rgasquet-gi/score-it/security/advisories/new)
(signalement privé GitHub). Voir aussi
[`SECURITY.md`](https://github.com/rgasquet-gi/score-it/blob/main/SECURITY.md).

## Mesures en place

**Comptes et sessions**

- Mots de passe hachés avec Argon2id, 10 caractères minimum.
- Session : jeton aléatoire de 256 bits dans un cookie `HttpOnly`,
  `SameSite=Lax`, `Secure` en HTTPS ; seule son empreinte SHA-256 est stockée.
  Changer ou réinitialiser le mot de passe ferme toutes les sessions.
- Connexion : même réponse et même temps de calcul que le compte existe ou
  non ; tentatives limitées par couple (adresse, client) et par client.
- Liens de réinitialisation à usage unique, valables une heure.

**Accès aux données**

- Chaque fonction serveur vérifie l'utilisateur ; une partie n'est visible que
  par son organisateur et ses joueurs, modifiable que par l'organisateur. Une
  partie inconnue et une partie interdite donnent la même réponse.
- Requêtes SQL toujours paramétrées.
- Le serveur recalcule les scores lui-même et valide chaque valeur saisie
  (bornes, types, choix possibles).
- Les erreurs internes ne sont jamais renvoyées au navigateur.

**Fichiers de jeu**

- Le langage de formules n'a ni boucle, ni affectation, ni accès au système.

**Déploiement**

- Image distroless, sans shell, utilisateur non-root ; compatible système de
  fichiers en lecture seule.
- Chart conforme au profil *restricted* et à la SCC `restricted-v2`
  d'OpenShift, avec NetworkPolicies.
- Dépendances vérifiées à chaque PR (cargo-deny) et chaque semaine ; image
  analysée par Trivy ; SBOM et provenance publiées.
