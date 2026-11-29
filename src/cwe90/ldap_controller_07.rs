/// CWE-90: LDAP Injection — mirror of LdapController07.java
///
/// Validates both parameters *and* catches LDAP errors, mirroring the Java
/// code that returns 400 for missing params and 500 for LDAP errors. The
/// filter is still assembled from raw user input (CWE-90).
use actix_web::{get, web, HttpResponse};
use ldap3::{LdapConn, ResultEntry, Scope};
use ldap3::dn_escape;
use ldap3::ldap_escape;
use std::collections::HashMap;

use crate::cwe90::ldap_setup;

pub enum SearchError {
    MissingParam,
    LdapError(ldap3::LdapError),
}

/// Builds the LDAP base DN and filter from user input, escaping each value for its context.
pub fn build_query(username: &str, cd: &str) -> (String, String) {
    let dn = format!("OU=People,O={}", dn_escape(cd));
    let filter = format!("username={}", ldap_escape(username));
    (dn, filter)

}

/// Mirror of `LdapController07.getSearchResultNamingEnumeration`.
/// `Err(SearchError::MissingParam)` mirrors `sendError(400)`.
/// `Err(SearchError::LdapError(_))` mirrors `sendError(500)`.
pub fn get_search_result(
    username: &str,
    cd: &str,
    ldap: &mut LdapConn,
) -> Result<Vec<ResultEntry>, SearchError> {
    if username.is_empty() || cd.is_empty() {
        return Err(SearchError::MissingParam);
    }
    let (dn, filter) = build_query(username, cd);
    ldap.search(&dn, Scope::Subtree, &filter, vec!["*"])
        .and_then(|r| r.success())
        .map(|(rs, _)| rs)
        .map_err(SearchError::LdapError)
}

#[get("/LDAPController07")]
pub async fn search_handler(
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let username = query.get("username").cloned().unwrap_or_default();
    let cd = query.get("cd").cloned().unwrap_or_default();

    match ldap_setup::get_ldap_conn_with_url(ldap_setup::LDAP_URL) {
        Ok(mut ldap) => match get_search_result(&username, &cd, &mut ldap) {
            Ok(results) => HttpResponse::Ok().body(format!("{} results", results.len())),
            Err(SearchError::MissingParam) => {
                HttpResponse::BadRequest().body("Missing username or cd parameter")
            }
            Err(SearchError::LdapError(e)) => {
                HttpResponse::InternalServerError().body(format!("LDAP Error: {}", e))
            }
        },
        Err(_) => HttpResponse::InternalServerError().body(""),
    }
}
