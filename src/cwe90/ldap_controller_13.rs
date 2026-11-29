/// CWE-90: LDAP Injection — mirror of LDAPController13.java
///
/// Appends `"_USER"` to the `user` parameter before inserting it into the
/// filter, mirroring `String newU = user + "_USER"`.  The transformed value
/// is still injected without escaping (CWE-90).
use actix_web::{post, web, HttpResponse};
use ldap3::{LdapConn, ResultEntry, Scope};
use std::collections::HashMap;
use ldap3::ldap_escape;

use crate::cwe90::ldap_setup;

/// Builds the LDAP base DN and authentication filter from raw user input.
/// `user` is appended with `"_USER"` before use.
/// Uses `ldap3::ldap_escape` for RFC 4515-compliant filter value escaping.
pub fn build_query(user: &str, pass: &str) -> (String, String) {
     let safe_user = ldap_escape(user);
     let safe_pass = ldap_escape(pass);
     let new_user = format!("{}_USER", safe_user);
     let dn = "ou=system".to_string();
     let filter = format!("(&(uid={})(userPassword={}))", new_user, safe_pass);
     (dn, filter)
}

/// Mirror of `LDAPController13.getSearchResultNamingEnumeration`.
pub fn get_search_result(
    user: &str,
    pass: &str,
    ldap: &mut LdapConn,
) -> Result<Vec<ResultEntry>, ldap3::LdapError> {
    let (dn, filter) = build_query(user, pass);
    let (rs, _) = ldap.search(&dn, Scope::Subtree, &filter, vec!["*"])?.success()?;
    Ok(rs)
}

#[post("/search3")]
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
