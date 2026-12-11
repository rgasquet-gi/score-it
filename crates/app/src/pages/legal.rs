// SPDX-License-Identifier: Apache-2.0
//! Legal notice (LCEN art. 6-III), privacy policy (GDPR art. 13) and terms
//! of use.
//!
//! The built-in texts are filled from the operator's configuration; a
//! Markdown file in `LEGAL_DIR` replaces a page entirely.

use crate::api::legal::get_legal_page;
use crate::components::{ErrorBox, Loading};
use crate::model::{Legal, LegalPage, LegalPageKind};
use leptos::prelude::*;
use leptos_meta::Title;

const TODO: &str = "à compléter par l'exploitant";

/// A setting, or a visible placeholder when the operator left it empty.
fn val(v: &Option<String>) -> AnyView {
    match v {
        Some(v) => view! { <span>{v.clone()}</span> }.into_any(),
        None => view! { <span class="todo">{TODO}</span> }.into_any(),
    }
}

fn email(v: &Option<String>) -> AnyView {
    match v {
        Some(v) => view! { <a href=format!("mailto:{v}")>{v.clone()}</a> }.into_any(),
        None => val(v),
    }
}

fn duration(days: u32) -> String {
    match days {
        0 => "sans limite".into(),
        d if d % 365 == 0 => match d / 365 {
            1 => "1 an".into(),
            y => format!("{y} ans"),
        },
        d => format!("{d} jours"),
    }
}

/// Fetches a page and shows either the operator's text or the built-in one.
#[component]
fn LegalShell(
    kind: LegalPageKind,
    title: &'static str,
    builtin: fn(&Legal) -> AnyView,
) -> impl IntoView {
    let page = Resource::new(move || kind, get_legal_page);
    view! {
        <Title text=title/>
        <article class="legal">
            <h1>{title}</h1>
            <Suspense fallback=|| view! { <Loading/> }>
                {move || page.get().map(|r| match r {
                    Ok(LegalPage { custom_html: Some(html), .. }) => {
                        view! { <div class="legal-text" inner_html=html></div> }.into_any()
                    }
                    Ok(LegalPage { legal, .. }) => view! {
                        <div class="legal-text">
                            {builtin(&legal)}
                            {legal.last_updated.clone().map(|d| view! {
                                <p class="muted">"Dernière mise à jour : " {d}</p>
                            })}
                        </div>
                    }.into_any(),
                    Err(e) => view! { <ErrorBox error=e/> }.into_any(),
                })}
            </Suspense>
        </article>
    }
}

/// Links to the three legal pages, at the bottom of every screen.
#[component]
pub fn LegalLinks() -> impl IntoView {
    view! {
        <nav class="legal-links" aria-label="Informations légales">
            <a href="/mentions-legales">"Mentions légales"</a>
            <a href="/confidentialite">"Confidentialité"</a>
            <a href="/cgu">"CGU"</a>
        </nav>
    }
}

#[component]
pub fn Notice() -> impl IntoView {
    view! { <LegalShell kind=LegalPageKind::Notice title="Mentions légales" builtin=notice/> }
}

#[component]
pub fn Privacy() -> impl IntoView {
    view! { <LegalShell kind=LegalPageKind::Privacy title="Politique de confidentialité" builtin=privacy/> }
}

#[component]
pub fn Terms() -> impl IntoView {
    view! { <LegalShell kind=LegalPageKind::Terms title="Conditions générales d'utilisation" builtin=terms/> }
}

fn notice(l: &Legal) -> AnyView {
    let publisher = if l.publisher_is_company {
        view! {
            <ul>
                <li>"Raison sociale : " {val(&l.publisher_name)}</li>
                <li>"Forme et capital : " {val(&l.company_form)}</li>
                <li>"Siège : " {val(&l.publisher_address)}</li>
                <li>"Immatriculation (RCS / SIREN) : " {val(&l.company_registration)}</li>
                {l.company_vat.clone().map(|v| view! { <li>"TVA intracommunautaire : " {v}</li> })}
                <li>"E-mail : " {email(&l.publisher_email)}</li>
                {l.publisher_phone.clone().map(|v| view! { <li>"Téléphone : " {v}</li> })}
            </ul>
        }
        .into_any()
    } else {
        view! {
            <p>
                "Ce site est édité par un particulier, à titre non professionnel"
                {l.publisher_name.clone().map(|n| format!(" : {n}"))} "."
            </p>
            <ul>
                {l.publisher_address.clone().map(|v| view! { <li>"Adresse : " {v}</li> })}
                <li>"E-mail : " {email(&l.publisher_email.clone().or(l.privacy_email.clone()))}</li>
                {l.publisher_phone.clone().map(|v| view! { <li>"Téléphone : " {v}</li> })}
            </ul>
            {l.publisher_address.is_none().then(|| view! {
                <p class="muted">
                    "Conformément à l'article 6-III-2 de la loi n° 2004-575 du 21 juin 2004 (LCEN), "
                    "l'éditeur a communiqué ses coordonnées à l'hébergeur ci-dessous."
                </p>
            })}
        }
        .into_any()
    };
    view! {
        <p>
            "Informations prévues par l'article 6-III de la loi n° 2004-575 du 21 juin 2004 "
            "pour la confiance dans l'économie numérique (LCEN)."
        </p>
        <h2>"Éditeur"</h2>
        {publisher}
        <h2>"Directeur de la publication"</h2>
        <p>{if l.publisher_is_company { val(&l.director) } else {
            match l.director.clone().or(l.publisher_name.clone()) {
                Some(d) => view! { <span>{d}</span> }.into_any(),
                None => view! { <span>"L'éditeur"</span> }.into_any(),
            }
        }}</p>
        <h2>"Hébergeur"</h2>
        <ul>
            <li>"Nom : " {val(&l.host_name)}</li>
            <li>"Adresse : " {val(&l.host_address)}</li>
            <li>"Téléphone : " {val(&l.host_phone)}</li>
        </ul>
        <h2>"Site"</h2>
        <p>"Adresse : " {l.site_url.clone()}</p>
        <h2>"Propriété intellectuelle"</h2>
        <p>
            "Le logiciel Score It est libre, publié sous licence Apache 2.0 ("
            <a href="https://github.com/rgasquet-gi/score-it">"code source"</a>
            "). Le nom, le logo et les icônes Score It ne sont pas couverts par cette licence. "
            "Les noms de jeux cités appartiennent à leurs éditeurs respectifs ; Score It n'est "
            "affilié à aucun d'eux et ne fait que compter les points."
        </p>
        <h2>"Données personnelles"</h2>
        <p>
            "Voir la " <a href="/confidentialite">"politique de confidentialité"</a>
            ". Le site n'utilise qu'un cookie de session, strictement nécessaire."
        </p>
    }
    .into_any()
}

fn privacy(l: &Legal) -> AnyView {
    let controller = l
        .publisher_name
        .clone()
        .unwrap_or_else(|| "l'éditeur du site".into());
    let retention = duration(l.retention_days);
    let location = l.data_location.clone();
    view! {
        <p>
            "Score It sert à compter les points de jeux de société. Cette page décrit les données "
            "traitées, pourquoi, combien de temps, et comment exercer vos droits (règlement "
            "européen 2016/679, « RGPD », et loi n° 78-17 du 6 janvier 1978, « Informatique et Libertés »)."
        </p>

        <h2>"Responsable du traitement"</h2>
        <p>{controller} " — voir les " <a href="/mentions-legales">"mentions légales"</a> "."</p>
        <p>"Contact pour vos données : " {email(&l.privacy_email)}</p>
        {l.dpo.clone().map(|d| view! { <p>"Délégué à la protection des données : " {d}</p> })}

        <h2>"Données traitées"</h2>
        <div class="legal-data">
            <dl>
                <dt>"E-mail, pseudo, mot de passe (haché, jamais en clair)"</dt>
                <dd><span>"Finalité"</span>"Créer et sécuriser votre compte"</dd>
                <dd><span>"Base légale"</span>"Exécution des CGU (art. 6.1.b)"</dd>
                <dd><span>"Durée"</span>"Jusqu'à la suppression du compte, ou " {retention.clone()} " sans connexion"</dd>
            </dl>
            <dl>
                <dt>"Prénom, nom, date de naissance, avatar (facultatifs)"</dt>
                <dd><span>"Finalité"</span>"Personnaliser votre profil"</dd>
                <dd><span>"Base légale"</span>"Exécution des CGU (art. 6.1.b)"</dd>
                <dd><span>"Durée"</span>"Idem ; effaçables à tout moment dans le profil"</dd>
            </dl>
            <dl>
                <dt>"Parties, scores, classements, badges, amis, collections"</dt>
                <dd><span>"Finalité"</span>"Le service : compter, garder l'historique, comparer"</dd>
                <dd><span>"Base légale"</span>"Exécution des CGU (art. 6.1.b)"</dd>
                <dd><span>"Durée"</span>"Idem. Une partie partagée reste visible des autres joueurs, sous « Ancien joueur »"</dd>
            </dl>
            <dl>
                <dt>"Date d'acceptation des CGU, dernière visite"</dt>
                <dd><span>"Finalité"</span>"Preuve de l'acceptation ; suppression des comptes inactifs"</dd>
                <dd><span>"Base légale"</span>"Obligation légale et intérêt légitime (art. 6.1.c et f)"</dd>
                <dd><span>"Durée"</span>"Durée du compte"</dd>
            </dl>
            <dl>
                <dt>"Cookie de session"</dt>
                <dd><span>"Finalité"</span>"Vous garder connecté"</dd>
                <dd><span>"Base légale"</span>"Strictement nécessaire (art. 82 loi Informatique et Libertés)"</dd>
                <dd><span>"Durée"</span>"30 jours, ou jusqu'à la déconnexion"</dd>
            </dl>
            <dl>
                <dt>"Adresse IP et e-mail saisis lors d'une connexion échouée ou d'une inscription"</dt>
                <dd><span>"Finalité"</span>"Bloquer les attaques par force brute"</dd>
                <dd><span>"Base légale"</span>"Intérêt légitime : sécurité (art. 6.1.f)"</dd>
                <dd><span>"Durée"</span>"24 heures"</dd>
            </dl>
            <dl>
                <dt>"Lien de réinitialisation du mot de passe (empreinte seulement)"</dt>
                <dd><span>"Finalité"</span>"Vous permettre de changer de mot de passe"</dd>
                <dd><span>"Base légale"</span>"Exécution des CGU (art. 6.1.b)"</dd>
                <dd><span>"Durée"</span>"1 heure de validité, effacé après 1 jour"</dd>
            </dl>
            <dl>
                <dt>"Recherches de jeux absents du catalogue (texte seul, sans lien avec vous)"</dt>
                <dd><span>"Finalité"</span>"Savoir quels jeux ajouter"</dd>
                <dd><span>"Base légale"</span>"Intérêt légitime (art. 6.1.f)"</dd>
                <dd><span>"Durée"</span>"Données anonymes"</dd>
            </dl>
        </div>
        {(l.retention_days > 0).then(|| view! {
            <p>
                "Un compte sans connexion pendant " {retention.clone()} " est supprimé automatiquement. "
                {if l.mail_enabled {
                    "Un e-mail vous prévient avant : il suffit de vous connecter pour le garder."
                } else {
                    "Il suffit de vous connecter avant ce délai pour le garder."
                }}
            </p>
        })}
        <p>"Aucune décision automatisée, aucun profilage, aucune publicité, aucune revente."</p>

        <h2>"Cookies et traceurs"</h2>
        <p>
            "Un seul cookie, " <code>"score_it_session"</code> ", indispensable pour rester connecté : "
            "il est exempté de consentement, c'est pourquoi aucun bandeau ne s'affiche. "
            "Aucun outil de mesure d'audience, aucun traceur tiers, aucune police ou "
            "ressource chargée depuis un autre site."
        </p>

        <h2>"Destinataires et hébergement"</h2>
        <p>
            "Vos données ne sont ni vendues ni transmises. Seuls vos amis voient votre profil ; "
            "un profil public apparaît dans la recherche et le classement général. "
            "Elles sont hébergées par " {val(&l.host_name)}
            {location.map(|loc| format!(", {loc}"))}
            ", sous-traitant de l'éditeur"
            {l.mail_enabled.then_some(", et les e-mails passent par son prestataire d'envoi")}
            "."
        </p>

        <h2>"Vos droits"</h2>
        <p>
            "Vous pouvez accéder à vos données, les rectifier, les effacer, en limiter le "
            "traitement, vous y opposer, les récupérer (portabilité) et définir des directives "
            "sur leur sort après votre décès. Directement dans l'application :"
        </p>
        <ul>
            <li><strong>"Profil"</strong> " : corriger vos informations, rendre votre profil privé ;"</li>
            <li><strong>"Profil → Mes données → Exporter"</strong> " : toutes vos données au format JSON ;"</li>
            <li><strong>"Profil → Mes données → Supprimer mon compte"</strong> " : effacement immédiat."</li>
        </ul>
        <p>
            "Pour tout le reste, écrivez à " {email(&l.privacy_email)}
            ". Réponse sous un mois. Si vous estimez que vos droits ne sont pas respectés, vous "
            "pouvez saisir la CNIL ("
            <a href="https://www.cnil.fr/fr/plaintes">"www.cnil.fr/fr/plaintes"</a>
            ", 3 place de Fontenoy, TSA 80715, 75334 Paris Cedex 07)."
        </p>

        {(l.min_age > 0).then(|| view! {
            <h2>"Mineurs"</h2>
            <p>
                "L'inscription est réservée aux personnes de " {l.min_age} " ans ou plus "
                "(article 45 de la loi Informatique et Libertés). Un enfant plus jeune peut "
                "figurer dans une partie comme invité, sans compte : seul son prénom est noté."
            </p>
        })}

        <h2>"Sécurité"</h2>
        <p>
            "Mots de passe hachés (Argon2), connexion chiffrée, accès limité à vos parties, "
            "tentatives de connexion limitées. Le code est ouvert et "
            <a href="https://rgasquet-gi.github.io/score-it/security.html">"audité"</a> "."
        </p>
    }
    .into_any()
}

fn terms(l: &Legal) -> AnyView {
    let publisher = l
        .publisher_name
        .clone()
        .unwrap_or_else(|| "l'éditeur".into());
    view! {
        <h2>"1. Objet"</h2>
        <p>
            "Les présentes conditions encadrent l'utilisation du service Score It accessible à "
            {l.site_url.clone()} ", édité par " {publisher.clone()} " (voir les "
            <a href="/mentions-legales">"mentions légales"</a> "). Score It permet de compter "
            "les points de jeux de société, de garder l'historique des parties et de se comparer "
            "entre amis. En créant un compte, vous acceptez ces conditions."
        </p>

        <h2>"2. Accès et compte"</h2>
        <p>
            "Le service est gratuit. "
            {(l.min_age > 0).then(|| format!("Il faut avoir {} ans ou plus pour créer un compte. ", l.min_age))}
            "Vous fournissez une adresse e-mail valide, choisissez un pseudo qui ne porte "
            "atteinte à personne, et gardez votre mot de passe pour vous. Le compte est personnel."
        </p>

        <h2>"3. Bon usage"</h2>
        <p>
            "Vous vous engagez à ne pas perturber le service (automatisation abusive, tentatives "
            "d'intrusion), à ne pas usurper l'identité d'autrui et à n'ajouter comme joueurs "
            "invités que des personnes d'accord pour figurer dans vos parties. L'éditeur peut "
            "suspendre ou supprimer un compte qui ne respecte pas ces règles."
        </p>

        <h2>"4. Disponibilité et responsabilité"</h2>
        <p>
            "Le service est fourni tel quel, sans garantie de disponibilité ni d'exactitude des "
            "règles de comptage : en cas de doute, la règle du jeu fait foi. L'éditeur ne peut "
            "être tenu responsable d'une perte de données ou d'un litige autour d'une partie. "
            "Pensez à exporter vos données si elles vous sont précieuses."
        </p>

        <h2>"5. Fin du compte"</h2>
        <p>
            "Vous pouvez supprimer votre compte à tout moment depuis votre profil. "
            {(l.retention_days > 0).then(|| format!(
                "Un compte inutilisé pendant {} est supprimé, après un avertissement. ",
                duration(l.retention_days)
            ))}
            "Les parties partagées restent visibles des autres joueurs, sous « Ancien joueur »."
        </p>

        <h2>"6. Données personnelles"</h2>
        <p>"Voir la " <a href="/confidentialite">"politique de confidentialité"</a> "."</p>

        <h2>"7. Propriété intellectuelle"</h2>
        <p>
            "Le logiciel est libre (licence Apache 2.0). Le nom et le logo Score It, ainsi que "
            "les noms des jeux cités, appartiennent à leurs titulaires."
        </p>

        <h2>"8. Modification"</h2>
        <p>
            "Ces conditions peuvent évoluer ; la date de mise à jour figure en bas de page. "
            "Continuer d'utiliser le service vaut acceptation de la nouvelle version."
        </p>

        <h2>"9. Droit applicable"</h2>
        <p>
            "Ces conditions sont soumises au droit français. En cas de litige, une solution "
            "amiable est recherchée en priorité auprès de " {email(&l.publisher_email.clone().or(l.privacy_email.clone()))}
            " ; à défaut, les tribunaux français sont compétents."
        </p>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::duration;

    #[test]
    fn durations() {
        assert_eq!(duration(1095), "3 ans");
        assert_eq!(duration(365), "1 an");
        assert_eq!(duration(90), "90 jours");
        assert_eq!(duration(0), "sans limite");
    }
}
