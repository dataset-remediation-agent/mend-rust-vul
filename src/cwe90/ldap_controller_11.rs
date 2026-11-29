/// CWE-90: LDAP Injection — mirror of LDAPController11.java
///
/// Builds an authentication filter `(&(uid=<user>)(userPassword=<pass>))` from
/// user-supplied `user` and `pass` parameters without any escaping (CWE-90).
/// Uses SUBTREE scope, matching `SearchControls.SUBTREE_SCOPE` in the Java source.
use actix_web::{post, web, HttpResponse};
use ldap3::{LdapConn, ResultEntry, Scope};
use std::collections::HashMap;

use crate::cwe90::ldap_setup;

/// Builds the LDAP base DN and authentication filter from raw user input.
/// VULNERABLE: no escaping applied — demonstrates CWE-90.
pub fn build_query(user: &str, pass: &str) -> (String, String) {
    let dn = "ou=system".to_string();
    let filter = format!("(&(uid={})(userPassword={}))", user, pass);
    (dn, filter)
}

/// Mirror of `LDAPController11.getSearchResultNamingEnumeration`.
pub fn get_search_result(
    user: &str,
    pass: &str,
    ldap: &mut LdapConn,
) -> Result<Vec<ResultEntry>, ldap3::LdapError> {
    let (dn, filter) = build_query(user, pass);
    let (rs, _) = ldap.search(&dn, Scope::Subtree, &filter, vec!["*"])?.success()?;
    Ok(rs)
}

#[post("/search1")]
pub async fn search_handler(
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let user = match query.get("user") {
        Some(u) => u.clone(),
        None => return HttpResponse::BadRequest().body(""),
    };
    let pass = match query.get("pass") {
        Some(p) => p.clone(),
        None => return HttpResponse::BadRequest().body(""),
    };
    match ldap_setup::get_ldap_conn() {
        Ok(mut ldap) => match get_search_result(&user, &pass, &mut ldap) {
            Ok(results) => HttpResponse::Ok().body(format!("{} results", results.len())),
            Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
        },
        Err(_) => HttpResponse::InternalServerError().body(""),
    }
}
