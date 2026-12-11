# Conformité RGPD et mentions légales

Toute instance ouverte au public en France doit afficher des **mentions
légales** (loi pour la confiance dans l'économie numérique, LCEN, art. 6-III)
et informer les utilisateurs sur leurs données (**RGPD**, art. 13). Score It
fournit les trois pages, remplies à partir de votre configuration :

| Page | Adresse | Contenu |
|---|---|---|
| Mentions légales | `/mentions-legales` | éditeur, directeur de la publication, hébergeur |
| Politique de confidentialité | `/confidentialite` | données, finalités, bases légales, durées, droits, CNIL |
| Conditions d'utilisation | `/cgu` | règles du service, acceptées à l'inscription |

Un lien vers chacune figure en bas de chaque écran. L'inscription demande
d'accepter les CGU et de déclarer l'âge minimum ; la date d'acceptation est
enregistrée (preuve du consentement aux CGU).

> L'exploitant de l'instance (vous) est **responsable du traitement** au sens
> du RGPD. Les textes fournis couvrent ce que fait le logiciel ; vérifiez-les
> au regard de votre situation. Ce n'est pas un conseil juridique.

## Variables

Toutes sont lues au démarrage, depuis l'environnement (fichier `.env` de
Quadlet, ConfigMap de Podman ou Helm). Un champ requis vide est signalé dans
les journaux et affiché « à compléter par l'exploitant » sur la page. Dans les
adresses, écrivez `\n` pour un retour à la ligne.

| Variable | Requis | Rôle |
|---|---|---|
| `LEGAL_PUBLISHER_KIND` | | `individual` (particulier, défaut) ou `company` |
| `LEGAL_PUBLISHER_NAME` | société | nom ou raison sociale |
| `LEGAL_PUBLISHER_ADDRESS` | société | adresse ou siège social |
| `LEGAL_PUBLISHER_EMAIL` | société | contact |
| `LEGAL_PUBLISHER_PHONE` | | téléphone |
| `LEGAL_COMPANY_FORM` | société | forme et capital, ex. `SAS au capital de 1 000 €` |
| `LEGAL_COMPANY_REGISTRATION` | société | RCS / SIREN |
| `LEGAL_COMPANY_VAT` | | numéro de TVA intracommunautaire |
| `LEGAL_DIRECTOR` | société | directeur de la publication |
| `LEGAL_HOST_NAME` | oui | hébergeur (votre fournisseur cloud, ou vous-même) |
| `LEGAL_HOST_ADDRESS` | oui | adresse de l'hébergeur |
| `LEGAL_HOST_PHONE` | oui | téléphone de l'hébergeur |
| `LEGAL_DATA_LOCATION` | | lieu de stockage, ex. `en France` |
| `PRIVACY_CONTACT_EMAIL` | oui | adresse pour exercer ses droits RGPD |
| `PRIVACY_DPO` | | délégué à la protection des données, s'il y en a un |
| `LEGAL_LAST_UPDATED` | | date affichée « Dernière mise à jour » |
| `LEGAL_MIN_AGE` | | âge déclaré à l'inscription, `15` par défaut (`0` : aucun) |
| `ACCOUNT_RETENTION_DAYS` | | suppression des comptes inactifs, `1095` (3 ans) par défaut (`0` : jamais) |
| `LEGAL_DIR` | | dossier des textes personnalisés, `/app/legal` dans l'image |

**Particulier** : la LCEN (art. 6-III-2) permet à une personne qui publie à
titre non professionnel de ne pas afficher son nom ni son adresse, à
condition de les avoir communiqués à l'hébergeur. Seuls l'hébergeur et le
contact RGPD sont alors requis.

**Âge** : 15 ans est l'âge à partir duquel un mineur peut consentir seul au
traitement de ses données en France (loi Informatique et Libertés, art. 45).

## Textes personnalisés

Pour remplacer une page entière, déposez un fichier Markdown dans
`LEGAL_DIR` : `mentions-legales.md`, `confidentialite.md` ou `cgu.md`. Il est
relu à chaque affichage : une ConfigMap mise à jour s'applique sans
redémarrage. Le HTML brut est affiché comme du texte (la page est servie
sous une Content-Security-Policy stricte).

## Comptes inactifs

La CNIL recommande de ne pas conserver indéfiniment les comptes inutilisés.
Après `ACCOUNT_RETENTION_DAYS` jours sans connexion, le compte est supprimé
(mêmes effets qu'une suppression par l'utilisateur : les parties partagées
restent pour les autres joueurs, sous « Ancien joueur »). Si l'e-mail est
configuré, un avertissement part 30 jours avant ; se connecter annule la
suppression. Les administrateurs ne sont jamais supprimés automatiquement.

## Exemples

### Helm

```yaml
legal:
  publisherKind: company
  publisherName: Exemple SAS
  publisherAddress: "1 rue de l'Exemple\n75000 Paris"
  publisherEmail: contact@example.org
  companyForm: SAS au capital de 1 000 €
  companyRegistration: RCS Paris 123 456 789
  director: Camille Exemple
  hostName: OVH SAS
  hostAddress: 2 rue Kellermann, 59100 Roubaix
  hostPhone: "1007"
  dataLocation: en France
  privacyEmail: rgpd@example.org
  lastUpdated: 1er janvier 2027
  pages:
    cgu.md: |
      # Conditions générales d'utilisation
      ...
```

Le chart produit une ConfigMap `<release>-legal` (ou utilise
`legal.existingConfigMap`) et redémarre les pods quand elle change.

### Quadlet

Dans `~/.config/score-it/score-it.env` (voir `score-it.env.example`) :

```sh
LEGAL_PUBLISHER_KIND=individual
LEGAL_HOST_NAME=Scaleway SAS
LEGAL_HOST_ADDRESS=8 rue de la Ville l'Évêque, 75008 Paris
LEGAL_HOST_PHONE=+33 1 84 13 00 00
PRIVACY_CONTACT_EMAIL=rgpd@example.org
```

Pour des textes personnalisés, décommentez la ligne `Volume=…/legal` de
`score-it.container`.

### Podman

Remplissez la ConfigMap `score-it-legal` en tête de `score-it.kube.yaml`.

## Ce qui reste à votre charge

- **Registre des traitements** (RGPD art. 30) : une fiche « Score It » suffit,
  reprenant le tableau de la politique de confidentialité.
- **Contrat de sous-traitance** (art. 28) avec l'hébergeur et le prestataire
  d'e-mail : la plupart le proposent dans leurs conditions (« DPA »).
- **Demandes des utilisateurs** : répondre sous un mois à l'adresse
  `PRIVACY_CONTACT_EMAIL`. L'export et la suppression sont en libre-service
  dans le profil.
- **Violation de données** : notifier la CNIL sous 72 heures si elle présente
  un risque (art. 33).
- **Sauvegardes** : une sauvegarde contient des données personnelles ; une
  suppression de compte n'y est effective qu'à leur rotation. Gardez-les
  chiffrées et pas plus longtemps que nécessaire.
- **Journaux** : en `RUST_LOG=info`, ils ne contiennent ni mot de passe ni
  adresse IP ; sans SMTP, les liens de réinitialisation y sont écrits (à
  éviter en production).
