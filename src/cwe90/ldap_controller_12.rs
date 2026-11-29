/// CWE-90: LDAP Injection — mirror of LDAPController12.java
///
/// The `uid` is hardcoded to `"guest"` but the `userPassword` value is taken
/// directly from the request without escaping (CWE-90).
use actix_web::{post, web, HttpResponse};
use ldap3::{LdapConn, ResultEntry, Scope};
use ldap3::ldap_escape;
use std::collections::HashMap;

use crate::cwe90::ldap_setup;

/// Builds the LDAP base DN and authentication filter.
/// `user` is hardcoded as `"guest"`; only `pass` is user-supplied.
/// VULNERABLE: `pass` is not escaped — demonstrates CWE-90.
pub fn build_query(pass: &str) -> (String, String) {
    let user = "guest";
    let dn = "ou=system".to_string();
    let filter = format!("(&(uid={})(userPassword={}))", user, pass);
    (dn, filter)

}

/// Mirror of `LDAPController12.getSearchResultNamingEnumeration`.
pub fn get_search_result(
    pass: &str,
    ldap: &mut LdapConn,
) -> Result<Vec<ResultEntry>, ldap3::LdapError> {
    let (dn, filter) = build_query(pass);
    let (rs, _) = ldap.search(&dn, Scope::Subtree, &filter, vec!["*"])?.success()?;
    Ok(rs)
}

#[post("/search2")]
pub async fn search_handler(
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let pass = match query.get("pass") {
        Some(p) => p.clone(),
        None => return HttpResponse::BadRequest().body(""),
    };
    match ldap_setup::get_ldap_conn() {
        Ok(mut ldap) => match get_search_result(&pass, &mut ldap) {
            Ok(results) => HttpResponse::Ok().body(format!("{} results", results.len())),
            Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
        },
        Err(_) => HttpResponse::InternalServerError().body(""),
    }
}
