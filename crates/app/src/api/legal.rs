// SPDX-License-Identifier: Apache-2.0
//! Legal notice, privacy policy and terms of use.

use crate::model::{LegalPage, LegalPageKind};
use leptos::prelude::*;

/// What the legal pages need: the operator's settings, and their own text
/// for this page if they provided one. Public.
#[server(endpoint = "legal_page")]
pub async fn get_legal_page(kind: LegalPageKind) -> Result<LegalPage, ServerFnError> {
    use crate::backend::{legal, state};
    let state = state()?;
    Ok(LegalPage {
        legal: state.settings.legal.clone(),
        custom_html: legal::custom_html(&state.settings, kind),
    })
}
