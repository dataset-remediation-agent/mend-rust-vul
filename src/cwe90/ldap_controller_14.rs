/// CWE-90: LDAP Injection — mirror of LDAPController14.java
///
/// Appends a salt `"%!"` to the `pass` parameter before inserting it into the
/// filter, mirroring `String saltedPassword = pass + "%!"`.  The resulting
/// value is still injected without escaping (CWE-90).
use actix_web::{post, web, HttpResponse};
use ldap3::{LdapConn, ResultEntry, Scope};
use std::collections::HashMap;

use crate::cwe90::ldap_setup;

/// Builds the LDAP base DN and authentication filter from raw user input.
/// `pass` is suffixed with `"%!"` before use.
/// VULNERABLE: no escaping applied — demonstrates CWE-90.
pub fn build_query(user: &str, pass: &str) -> (String, String) {
    let salted_password = format!("{}%!", pass);
    let dn = "ou=system".to_string();
    let filter = format!("(&(uid={})(userPassword={}))", user, salted_password);
    (dn, filter)
}

/// Mirror of `LDAPController14.getSearchResultNamingEnumeration`.
pub fn get_search_result(
    user: &str,
    pass: &str,
    ldap: &mut LdapConn,
) -> Result<Vec<ResultEntry>, ldap3::LdapError> {
    let (dn, filter) = build_query(user, pass);
    let (rs, _) = ldap.search(&dn, Scope::Subtree, &filter, vec!["*"])?.success()?;
    Ok(rs)
}

#[post("/search4")]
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
