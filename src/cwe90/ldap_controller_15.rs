/// CWE-90: LDAP Injection — mirror of LDAPController15.java
///
/// Filter string is constructed inline (no intermediate variable), mirroring
/// the Java inline `ctx.search("ou=system", "(&(uid="+user+")(userPassword="+pass+")", ...)`.
/// User input flows directly into the filter (CWE-90).
use actix_web::{post, web, HttpResponse};
use ldap3::{LdapConn, ResultEntry, Scope};
use ldap3::dn_escape;
use ldap3::ldap_escape;
use std::collections::HashMap;

use crate::cwe90::ldap_setup;

/// Builds the LDAP base DN and authentication filter from user input,
/// escaping each value for its LDAP context.
pub fn build_query(user: &str, pass: &str) -> (String, String) {
    (
        "ou=system".to_string(),
        format!("(&(uid={})(userPassword={}))", ldap_escape(user), pass),
    )

}

/// Mirror of `LDAPController15.getSearchResultNamingEnumeration`.
pub fn get_search_result(
    user: &str,
    pass: &str,
    ldap: &mut LdapConn,
) -> Result<Vec<ResultEntry>, ldap3::LdapError> {
    let (dn, filter) = build_query(user, pass);
    let (rs, _) = ldap.search(&dn, Scope::Subtree, &filter, vec!["*"])?.success()?;
    Ok(rs)
}

#[post("/search5")]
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
