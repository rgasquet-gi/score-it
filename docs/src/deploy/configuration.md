# Configuration

Score It se règle par variables d'environnement. Les secrets acceptent aussi
une variante `_FILE` qui pointe vers un fichier (secrets Podman et
Kubernetes) : `DB_PASSWORD_FILE=/run/secrets/db-password`.

## Base de données

Soit une URL complète :

| Variable | Exemple |
|---|---|
| `DATABASE_URL` (`_FILE`) | `postgres://scoreit:motdepasse@db:5432/scoreit?sslmode=require` |

Soit ses morceaux (le mot de passe peut alors vivre seul dans un secret) :

| Variable | Défaut |
|---|---|
| `DB_HOST` | — (obligatoire) |
| `DB_PORT` | `5432` |
| `DB_USER` | `scoreit` |
| `DB_PASSWORD` (`_FILE`) | — (obligatoire) |
| `DB_NAME` | `scoreit` |
| `DB_SSLMODE` | `prefer` |
| `DATABASE_MAX_CONNECTIONS` | `10` |

Le schéma est créé et mis à jour automatiquement au démarrage.

## Application

| Variable | Défaut | Rôle |
|---|---|---|
| `PUBLIC_URL` | `http://localhost:3000` | adresse publique, utilisée dans les e-mails ; son origine est toujours acceptée par la protection CSRF |
| `SECURE_COOKIES` | `true` si `PUBLIC_URL` est en `https` | cookies de session `Secure` et en-tête HSTS |
| `TRUST_PROXY` | `false` | lire l'adresse du client dans `X-Forwarded-For` et l'hôte dans `X-Forwarded-Host` (uniquement derrière un proxy de confiance) |
| `GAMES_DIR` | `/app/games` | dossiers de jeux, séparés par `:` |
| `BRANDING_DIR` | `/app/branding` | logo et icônes (voir [Logo et marque](branding.md)) |
| `LEPTOS_SITE_ADDR` | `0.0.0.0:8080` | adresse d'écoute |
| `RUST_LOG` | `info` | niveau de journalisation |

## Mentions légales et RGPD

Éditeur, hébergeur, contact RGPD, âge minimum et durée de conservation des
comptes inactifs : variables `LEGAL_*`, `PRIVACY_*` et
`ACCOUNT_RETENTION_DAYS`, détaillées dans
[Conformité RGPD et mentions légales](legal.md).

## E-mail (réinitialisation du mot de passe, avertissement d'inactivité)

| Variable | Exemple |
|---|---|
| `SMTP_URL` (`_FILE`) | `smtps://utilisateur:motdepasse@smtp.example.org` (ou `smtp://…:587?tls=required`) |
| `MAIL_FROM` | `Score It <scores@example.org>` |

Sans SMTP, les liens de réinitialisation sont seulement écrits dans les
journaux du serveur : pratique pour tester, **à éviter en production**.

## Administrateur

Le premier compte créé est un joueur ordinaire. Pour lui donner accès au
tableau de bord :

```sql
UPDATE users SET is_admin = true WHERE email = 'vous@example.org';
```

## Points de santé

| Chemin | Répond 200 quand |
|---|---|
| `/healthz` | le serveur tourne |
| `/readyz` | le serveur joint sa base de données |

`score-it healthcheck` interroge `/healthz` depuis l'intérieur du conteneur
(l'image n'a pas de `curl`).
