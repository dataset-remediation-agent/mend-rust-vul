/// CWE-90: LDAP Injection — mirror of LDAPController16.java
///
/// Declares `user` and `pass` separately before assignment, mirroring the
/// Java pattern `String user; user = request.getParameter("user")`.
/// Both values flow into the filter without escaping (CWE-90).
use actix_web::{post, web, HttpResponse};
use ldap3::{LdapConn, ResultEntry, Scope};
use ldap3::ldap_escape;
use std::collections::HashMap;

use crate::cwe90::ldap_setup;

/// Builds the LDAP base DN and authentication filter from raw user input.
/// Variables are declared separately before assignment (mirrors Java style).
/// Builds the LDAP base DN and authentication filter from user input, escaping values for the filter context.
pub fn build_query(user: &str, pass: &str) -> (String, String) {
    // Mirrors `String user; user = request.getParameter("user");`, then escapes for the LDAP filter.
    let user_val = ldap_escape(user);
    let pass_val = ldap_escape(pass);
    let dn = "ou=system".to_string();
    let filter = format!("(&(uid={})(userPassword={}))", user_val, pass_val);
    (dn, filter)

}

/// Mirror of `LDAPController16.getSearchResultNamingEnumeration`.
pub fn get_search_result(
    user: &str,
    pass: &str,
    ldap: &mut LdapConn,
) -> Result<Vec<ResultEntry>, ldap3::LdapError> {
    let (dn, filter) = build_query(user, pass);
    let (rs, _) = ldap.search(&dn, Scope::Subtree, &filter, vec!["*"])?.success()?;
    Ok(rs)
}

#[post("/search6")]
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
