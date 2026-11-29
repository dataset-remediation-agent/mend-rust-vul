/// Mirror of LDAPSetup.java.
///
/// Provides helpers that open an [`ldap3::LdapConn`] in the same way the Java
/// `LDAPSetup.getDirContext()` / `getDirContext(Hashtable env)` overloads did.
use ldap3::{LdapConn, LdapError};

pub const LDAP_URL: &str = "ldap://localhost:389";
pub const BIND_DN: &str = "cn=admin,dc=example,dc=com";
pub const BIND_PW: &str = "password";
pub const BASE_DN: &str = "dc=example,dc=com";

/// Mirror of `LDAPSetup.getDirContext()` — opens a connection to the default
/// URL and performs a simple bind with admin credentials.
pub fn get_ldap_conn() -> Result<LdapConn, LdapError> {
    let mut ldap = LdapConn::new(LDAP_URL)?;
    ldap.simple_bind(BIND_DN, BIND_PW)?.success()?;
    Ok(ldap)
}

/// Mirror of `LDAPSetup.getDirContext(Hashtable env)` — opens an anonymous
/// (unbound) connection to the given URL, matching the Java controllers that
/// pass a custom env map without credentials.
pub fn get_ldap_conn_with_url(url: &str) -> Result<LdapConn, LdapError> {
    LdapConn::new(url)
}
