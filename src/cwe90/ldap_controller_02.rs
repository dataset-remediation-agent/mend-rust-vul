/// CWE-90: LDAP Injection — mirror of LdapController02.java
///
/// Validates that `username` is present and non-empty before searching, but
/// still concatenates the value directly into the filter (CWE-90).
use actix_web::{get, web, HttpResponse};
use ldap3::{LdapConn, ResultEntry, Scope};
use ldap3::dn_escape;
use ldap3::ldap_escape;
use std::collections::HashMap;

use crate::cwe90::ldap_setup;

/// Builds the LDAP base DN and filter from user input, escaping each value for its context.
pub fn build_query(username: &str, cd: &str) -> (String, String) {
    let dn = format!("OU=People,O={}", dn_escape(cd));
    let filter = format!("username={}", ldap_escape(username));
    (dn, filter)

}

/// Mirror of `LdapController02.getSearchResultNamingEnumeration`.
/// Returns `None` when `username` is empty (mirrors `sendError(400)`).
pub fn get_search_result(
    username: &str,
    cd: &str,
    ldap: &mut LdapConn,
) -> Result<Option<Vec<ResultEntry>>, ldap3::LdapError> {
    if username.is_empty() {
        return Ok(None);
    }
    let (dn, filter) = build_query(username, cd);
    let (rs, _) = ldap.search(&dn, Scope::Subtree, &filter, vec!["*"])?.success()?;
    Ok(Some(rs))
}

#[get("/LDAPController02")]
pub async fn search_handler(
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let username = match query.get("username") {
        Some(u) => u.clone(),
        None => String::new(),
    };
    let cd = match query.get("cd") {
        Some(c) => c.clone(),
        None => return HttpResponse::BadRequest().body(""),
    };
    if username.is_empty() {
        return HttpResponse::BadRequest().body("Username parameter is missing");
    }
    match ldap_setup::get_ldap_conn_with_url(ldap_setup::LDAP_URL) {
        Ok(mut ldap) => match get_search_result(&username, &cd, &mut ldap) {
            Ok(Some(results)) => HttpResponse::Ok().body(format!("{} results", results.len())),
            Ok(None) => HttpResponse::BadRequest().body("Username parameter is missing"),
            Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
        },
        Err(_) => HttpResponse::InternalServerError().body(""),
    }
}
