/// CWE-90: LDAP Injection — mirror of LdapController06.java
///
/// Validates that *both* `username` and `cd` are present and non-empty before
/// searching, but the values are still concatenated directly (CWE-90).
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

/// Mirror of `LdapController06.getSearchResultNamingEnumeration`.
/// Returns `None` when either parameter is missing (mirrors `sendError(400)`).
pub fn get_search_result(
    username: &str,
    cd: &str,
    ldap: &mut LdapConn,
) -> Result<Option<Vec<ResultEntry>>, ldap3::LdapError> {
    if username.is_empty() || cd.is_empty() {
        return Ok(None);
    }
    let (dn, filter) = build_query(username, cd);
    let (rs, _) = ldap.search(&dn, Scope::Subtree, &filter, vec!["*"])?.success()?;
    Ok(Some(rs))
}

#[get("/LDAPController06")]
pub async fn search_handler(
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let username = query.get("username").cloned().unwrap_or_default();
    let cd = query.get("cd").cloned().unwrap_or_default();

    if username.is_empty() || cd.is_empty() {
        return HttpResponse::BadRequest().body("Missing username or cd parameter");
    }
    match ldap_setup::get_ldap_conn_with_url(ldap_setup::LDAP_URL) {
        Ok(mut ldap) => match get_search_result(&username, &cd, &mut ldap) {
            Ok(Some(results)) => HttpResponse::Ok().body(format!("{} results", results.len())),
            Ok(None) => HttpResponse::BadRequest().body("Missing username or cd parameter"),
            Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
        },
        Err(_) => HttpResponse::InternalServerError().body(""),
    }
}
