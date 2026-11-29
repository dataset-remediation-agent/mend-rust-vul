/// CWE-90: LDAP Injection — mirror of LdapController01.java
///
/// User-supplied `cd` and `username` are directly concatenated into the LDAP
/// base DN and filter without any escaping or validation.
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

/// Performs the LDAP search using the injected connection.
/// Mirror of `LdapController01.getSearchResultNamingEnumeration`.
pub fn get_search_result(
    username: &str,
    cd: &str,
    ldap: &mut LdapConn,
) -> Result<Vec<ResultEntry>, ldap3::LdapError> {
    let (dn, filter) = build_query(username, cd);
    let (rs, _res) = ldap.search(&dn, Scope::Subtree, &filter, vec!["*"])?.success()?;
    Ok(rs)
}

#[get("/LDAPController01")]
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
            Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
        },
        Err(_) => HttpResponse::InternalServerError().body(""),
    }
}
