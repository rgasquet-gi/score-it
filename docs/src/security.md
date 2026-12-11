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
  Les inscriptions sont limitées par client de la même façon.
- Argon2 tourne hors de la boucle asynchrone : une rafale de connexions ne
  bloque pas les autres requêtes.
- Liens de réinitialisation à usage unique, valables une heure.

**Accès aux données**

- Chaque fonction serveur vérifie l'utilisateur ; une partie n'est visible que
  par son organisateur et ses joueurs, modifiable que par l'organisateur. Une
  partie inconnue et une partie interdite donnent la même réponse.
- Requêtes SQL toujours paramétrées.
- Le serveur recalcule les scores lui-même et valide chaque valeur saisie
  (bornes, types, choix possibles).
- Les erreurs internes ne sont jamais renvoyées au navigateur.

**Navigateur et HTTP**

- *Content-Security-Policy* stricte sur chaque page : scripts de l'origine ou
  portant le nonce de la réponse (aucun script en ligne sans nonce), pas
  d'objet, pas d'intégration dans un cadre (`frame-ancestors 'none'`). Les
  réponses de l'API ont une politique `default-src 'none'`.
- `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`,
  `Referrer-Policy: same-origin`, `Cross-Origin-Opener-Policy`,
  `Cross-Origin-Resource-Policy`, `Permissions-Policy` ; HSTS en HTTPS.
- Protection CSRF en plus de `SameSite` : une requête qui modifie quelque chose
  (POST…) venant d'une autre origine est refusée (403), d'après `Origin` ou,
  à défaut, `Sec-Fetch-Site`. L'origine de `PUBLIC_URL` est toujours acceptée ;
  derrière un proxy de confiance (`TRUST_PROXY`), `X-Forwarded-Host` aussi.
- Corps de requête limité à 256 Kio (413), requêtes limitées à 30 s (408).

**Fichiers de jeu**

- Le langage de formules n'a ni boucle, ni affectation, ni accès au système.
- Formules limitées à 1 000 caractères et 32 niveaux d'imbrication, fichiers
  à 256 Kio : un fichier piégé ne peut pas faire tomber le serveur.

**Déploiement**

- Image distroless, sans shell, utilisateur non-root ; compatible système de
  fichiers en lecture seule.
- Chart conforme au profil *restricted* et à la SCC `restricted-v2`
  d'OpenShift, avec NetworkPolicies.
- Dépendances vérifiées à chaque PR (cargo-deny) et chaque semaine ; image
  analysée par Trivy ; SBOM et provenance publiées.

## Tests d'intrusion

[`security/pentest.py`](https://github.com/rgasquet-gi/score-it/blob/main/security/pentest.py)
attaque une instance jetable en boîte noire (42 vérifications) : en-têtes,
cookies, énumération de comptes (réponses et temps), force brute,
réinitialisation, accès aux parties d'autrui (IDOR), falsification de scores,
injection SQL, CSRF, traversée de chemin, charges énormes, erreurs. Il tourne
dans le workflow E2E de chaque PR touchant le code.

```sh
pip install requests
python3 security/pentest.py --base http://127.0.0.1:3000
```

### Campagne v1 (décembre 2026)

Premier passage : 34/42. Après correction : 42/42, et les 25 jeux passent
toujours le test E2E avec la CSP active.

| Constat | Gravité | Correction |
| --- | --- | --- |
| POST d'une autre origine accepté avec le cookie de la victime (CSRF ; `SameSite=Lax` ne couvre pas les sous-domaines voisins) | Élevée | Vérification `Origin` / `Sec-Fetch-Site`, 403 |
| Pas de Content-Security-Policy : une faille XSS future serait exploitable | Moyenne | CSP avec nonce par réponse |
| Page intégrable dans un cadre (clickjacking) | Moyenne | `frame-ancestors 'none'`, `X-Frame-Options` |
| Corps de 5 Mo : erreur 500 après lecture complète | Moyenne | Limite à 256 Kio, 413 ; délai de 30 s |
| Argon2 exécuté sur la boucle asynchrone : quelques connexions simultanées ralentissent tout le serveur | Moyenne | `spawn_blocking` |
| Inscriptions illimitées (coût CPU d'Argon2, sondage d'adresses) | Faible | Même limite que la connexion |
| Formule profondément imbriquée : débordement de pile au chargement | Faible (fichiers de l'exploitant) | Bornes de longueur et de profondeur |
| `nosniff`, `Referrer-Policy` absents | Faible | Ajoutés |
| Écart de temps de connexion (compte connu / inconnu) | Faux positif | Mesure sur build debug ; écart dans le bruit. Le hash factice est précalculé au démarrage |

**Risque accepté** : l'inscription répond « adresse ou pseudo déjà utilisé »,
ce qui révèle qu'un compte existe. L'alternative (confirmation par e-mail
obligatoire) alourdirait l'inscription pour un gain faible ; la limite de
débit rend le sondage lent.
