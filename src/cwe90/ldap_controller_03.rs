/// CWE-90: LDAP Injection — mirror of LdapController03.java
///
/// Wraps the search in error handling that swallows LDAP errors and maps them
/// to a 500 response, but the filter is still built from raw input (CWE-90).
use actix_web::{get, web, HttpResponse};
use ldap3::{LdapConn, ResultEntry, Scope};
use std::collections::HashMap;
use ldap3::dn_escape;
use ldap3::ldap_escape;

use crate::cwe90::ldap_setup;

/// Builds the LDAP base DN and filter from user input, escaping each value for its context.
pub fn build_query(username: &str, cd: &str) -> (String, String) {
    let dn = format!("OU=People,O={}", dn_escape(cd));
    let filter = format!("username={}", ldap_escape(username));
    (dn, filter)
}

/// Mirror of `LdapController03.getSearchResultNamingEnumeration`.
/// Catches LDAP errors and returns `None` (mirrors `sendError(500)`).
pub fn get_search_result(
    username: &str,
    cd: &str,
    ldap: &mut LdapConn,
) -> Option<Vec<ResultEntry>> {
    let (dn, filter) = build_query(username, cd);
    match ldap
        .search(&dn, Scope::Subtree, &filter, vec!["*"])
        .and_then(|r| r.success())
        .map(|(rs, _)| rs)
    {
        Ok(rs) => Some(rs),
        Err(_) => None,
    }
}

#[get("/LDAPController03")]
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
            Some(results) => HttpResponse::Ok().body(format!("{} results", results.len())),
            None => HttpResponse::InternalServerError().body("LDAP Error"),
        },
        Err(_) => HttpResponse::InternalServerError().body(""),
    }
}
