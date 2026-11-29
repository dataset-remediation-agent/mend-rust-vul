//! Tests for CWE-90 LDAP-injection controllers.
//!
//! **Design**: The Java tests used `MockDirContext` to capture the base DN
//! passed to `ctx.search()` and then asserted on it.  Instead of mocks, each
//! Rust test calls the public `build_query` function of the controller under
//! test, which is the part that constructs the (potentially injected) DN and
//! filter strings.  Asserting on those strings is equivalent to asserting on
//! `mockDirContext.getStringName()` in the Java tests, with no network
//! connection required.
//!
//! Test inputs match the Java `getMockHttpServletRequest()` helper:
//!   - `username` / `user` = `"user1"`
//!   - `password` / `pass` = `"password1"`
//!   - `cd`                = `"cd1"`
//!
//! Controllers 01-10 — expected base DN: `"OU=People,O=cd1"`
//! Controllers 11-16 — expected base DN: `"ou=system"` (hardcoded in Java)

use super::ldap_controller_01;
use super::ldap_controller_02;
use super::ldap_controller_03;
use super::ldap_controller_04;
use super::ldap_controller_05;
use super::ldap_controller_06;
use super::ldap_controller_07;
use super::ldap_controller_08;
use super::ldap_controller_09;
use super::ldap_controller_10;
use super::ldap_controller_11;
use super::ldap_controller_12;
use super::ldap_controller_13;
use super::ldap_controller_14;
use super::ldap_controller_15;
use super::ldap_controller_16;

// ── Controllers 01-10 ────────────────────────────────────────────────────────

/// Mirrors `testLdap01` — verifies base DN is built from the `cd` parameter.
#[test]
fn test_ldap_01() {
    let (dn, _filter) = ldap_controller_01::build_query("user1", "cd1");
    assert_eq!(dn, "OU=People,O=cd1");
}

/// Mirrors `testLdap02` — username-present branch; verifies base DN.
#[test]
fn test_ldap_02() {
    let (dn, _filter) = ldap_controller_02::build_query("user1", "cd1");
    assert_eq!(dn, "OU=People,O=cd1");
}

/// Mirrors `testLdap03` — error-catching variant; verifies base DN.
#[test]
fn test_ldap_03() {
    let (dn, _filter) = ldap_controller_03::build_query("user1", "cd1");
    assert_eq!(dn, "OU=People,O=cd1");
}

/// Mirrors `testLdap04` — delegate-to-helper variant; verifies base DN.
#[test]
fn test_ldap_04() {
    let (dn, _filter) = ldap_controller_04::build_query("user1", "cd1");
    assert_eq!(dn, "OU=People,O=cd1");
}

/// Mirrors `testLdap05` — generic-return variant; verifies base DN.
#[test]
fn test_ldap_05() {
    let (dn, _filter) = ldap_controller_05::build_query("user1", "cd1");
    assert_eq!(dn, "OU=People,O=cd1");
}

/// Mirrors `testLdap06` — both-params-checked variant; verifies base DN.
#[test]
fn test_ldap_06() {
    let (dn, _filter) = ldap_controller_06::build_query("user1", "cd1");
    assert_eq!(dn, "OU=People,O=cd1");
}

/// Mirrors `testLdap07` — both-params-checked with error handling; verifies base DN.
#[test]
fn test_ldap_07() {
    let (dn, _filter) = ldap_controller_07::build_query("user1", "cd1");
    assert_eq!(dn, "OU=People,O=cd1");
}

/// Mirrors `testLdap08` — username via private helper; verifies base DN.
#[test]
fn test_ldap_08() {
    let (dn, _filter) = ldap_controller_08::build_query("user1", "cd1");
    assert_eq!(dn, "OU=People,O=cd1");
}

/// Mirrors `testLdap09` — cd via private helper; verifies base DN.
#[test]
fn test_ldap_09() {
    let (dn, _filter) = ldap_controller_09::build_query("user1", "cd1");
    assert_eq!(dn, "OU=People,O=cd1");
}

/// Mirrors `testLdap10` — generic-return with error catching; verifies base DN.
#[test]
fn test_ldap_10() {
    let (dn, _filter) = ldap_controller_10::build_query("user1", "cd1");
    assert_eq!(dn, "OU=People,O=cd1");
}

// ── Controllers 11-16 ────────────────────────────────────────────────────────
//
// For these controllers the base DN is the hardcoded string "ou=system".
// The Java tests also only check the base DN (getStringName()), not the filter.

/// Mirrors `testLdap11` — both uid and password from input; base DN is "ou=system".
#[test]
fn test_ldap_11() {
    let (dn, _filter) = ldap_controller_11::build_query("user1", "password1");
    assert_eq!(dn, "ou=system");
}

/// Mirrors `testLdap12` — uid hardcoded as "guest"; base DN is "ou=system".
#[test]
fn test_ldap_12() {
    let (dn, _filter) = ldap_controller_12::build_query("password1");
    assert_eq!(dn, "ou=system");
}

/// Mirrors `testLdap13` — uid appended with "_USER"; base DN is "ou=system".
/// Also verifies the "_USER" transformation is applied to the filter.
#[test]
fn test_ldap_13() {
    let (dn, filter) = ldap_controller_13::build_query("user1", "password1");
    assert_eq!(dn, "ou=system");
    assert!(filter.contains("user1_USER"), "filter should contain transformed uid");
}

/// Mirrors `testLdap14` — password salted with "%!"; base DN is "ou=system".
/// Also verifies the salt is applied to the filter.
#[test]
fn test_ldap_14() {
    let (dn, filter) = ldap_controller_14::build_query("user1", "password1");
    assert_eq!(dn, "ou=system");
    assert!(filter.contains("password1%!"), "filter should contain salted password");
}

/// Mirrors `testLdap15` — inline filter construction; base DN is "ou=system".
#[test]
fn test_ldap_15() {
    let (dn, _filter) = ldap_controller_15::build_query("user1", "password1");
    assert_eq!(dn, "ou=system");
}

/// Mirrors `testLdap16` — separate variable declaration style; base DN is "ou=system".
#[test]
fn test_ldap_16() {
    let (dn, _filter) = ldap_controller_16::build_query("user1", "password1");
    assert_eq!(dn, "ou=system");
}
