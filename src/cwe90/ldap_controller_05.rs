/// CWE-90: LDAP Injection — mirror of LdapController05.java
///
/// Returns a generic `Result<Vec<ResultEntry>, String>` (mirroring Java's
/// `Object` return type). A private `ldap_search` helper catches LDAP errors
/// and converts them to a `String`, but the filter still contains raw input.
use actix_web::{get, web, HttpResponse};
use ldap3::{LdapConn, ResultEntry, Scope};
use std::collections::HashMap;

use ldap3::dn_escape;
use ldap3::ldap_escape;
use crate::cwe90::ldap_setup;

fn ldap_search(
    ldap: &mut LdapConn,
    dn: &str,
    filter: &str,
) -> Result<Vec<ResultEntry>, String> {
    ldap.search(dn, Scope::Subtree, filter, vec!["*"])
        .and_then(|r| r.success())
        .map(|(rs, _)| rs)
        .map_err(|e| format!("Error in LDAP search: {}", e))
}

/// Builds the LDAP base DN and filter from user input, escaping each value for its context.
pub fn build_query(username: &str, cd: &str) -> (String, String) {
    let dn = format!("OU=People,O={}", dn_escape(cd));
    let filter = format!("username={}", ldap_escape(username));
    (dn, filter)
}

/// Mirror of `LdapController05.getSearchResultNamingEnumeration`.
pub fn get_search_result(
    username: &str,
    cd: &str,
    ldap: &mut LdapConn,
) -> Result<Vec<ResultEntry>, String> {
    let (dn, filter) = build_query(username, cd);
    ldap_search(ldap, &dn, &filter)
}

#[get("/LDAPController05")]
pub async fn search_handler(
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let username = match query.get("username") {
        Some(u) => u.clone(),
        None => return HttpResponse::BadRequest().body(""),
    };
    let cd = match query.get("cd") {
        Some(c) => c.clone(),
        None => return HttpResponse::BadRequest().body(""),
    };
    match ldap_setup::get_ldap_conn_with_url(ldap_setup::LDAP_URL) {
        Ok(mut ldap) => match get_search_result(&username, &cd, &mut ldap) {
            Ok(results) => HttpResponse::Ok().body(format!("{} results", results.len())),
            Err(msg) => HttpResponse::InternalServerError().body(msg),
        },
        Err(_) => HttpResponse::InternalServerError().body(""),
    }
}
