//! Tests for CWE-643 XPath Injection controllers.
//!
//! **Design**: The Java tests used `MockHttpServletRequest` to pass parameters and
//! then asserted on the HTTP status code returned by `controller.evaluate(request)`.
//! Instead of an HTTP layer, each Rust test calls the public `evaluate` (or helper)
//! function of the controller under test directly — this is the part that constructs
//! and evaluates the (potentially injected) XPath expression.
//!
//! Test inputs match the Java `XPathTests` helper:
//!   - `pass` / `password` = `"qwerty"` (does not match any XML node → boolean false)
//!   - `pass` / `password` = `"pass1"`  (matches first XML node → boolean true)
//!
//! Additional tests cover the validation branches (empty / None password) present in
//! controllers 02, 07, 09 and 10.

use super::xpath_controller_01;
use super::xpath_controller_02;
use super::xpath_controller_03;
use super::xpath_controller_04;
use super::xpath_controller_05;
use super::xpath_controller_06;
use super::xpath_controller_07;
use super::xpath_controller_08;
use super::xpath_controller_09;
use super::xpath_controller_10;

// ── Controller 01 ────────────────────────────────────────────────────────────

/// Mirrors `testXpath01` — valid pass returns Ok (HTTP 200 equivalent).
#[test]
fn test_xpath_01_valid_pass() {
    let result = xpath_controller_01::evaluate("qwerty");
    assert!(result.is_ok());
}

/// Controller01 evaluates as String; a non-matching pass yields an empty string
/// (the string value of an empty nodeset).
#[test]
fn test_xpath_01_no_match_returns_empty_string() {
    let result = xpath_controller_01::evaluate("qwerty");
    assert_eq!(result.unwrap(), "");
}

/// Controller01 with a matching pass — the `<user>` element has no text content,
/// so the string value is still an empty string.
#[test]
fn test_xpath_01_match_returns_empty_string() {
    let result = xpath_controller_01::evaluate("pass1");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "");
}

// ── Controller 02 ────────────────────────────────────────────────────────────

/// Mirrors `testXpath02` — valid pass returns Ok with boolean false JSON body.
#[test]
fn test_xpath_02_valid_pass() {
    let result = xpath_controller_02::evaluate("qwerty");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": false }");
}

/// Controller02 with a matching pass — boolean result is true.
#[test]
fn test_xpath_02_match_returns_true() {
    let result = xpath_controller_02::evaluate("pass1");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": true }");
}

/// Controller02 with an empty pass — returns the "Password not provided" error.
#[test]
fn test_xpath_02_empty_pass_returns_error() {
    let result = xpath_controller_02::evaluate("");
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "{ \"error\": \"Password not provided\" }");
}

// ── Controller 03 ────────────────────────────────────────────────────────────

/// Mirrors `testXpath03` — valid pass returns Ok with boolean false JSON body.
#[test]
fn test_xpath_03_valid_pass() {
    let result = xpath_controller_03::evaluate("qwerty");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": false }");
}

/// Controller03 with a matching pass — boolean result is true.
#[test]
fn test_xpath_03_match_returns_true() {
    let result = xpath_controller_03::evaluate("pass1");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": true }");
}

// ── Controller 04 ────────────────────────────────────────────────────────────

/// Mirrors `testXpath04` — valid pass returns Ok with boolean false JSON body.
#[test]
fn test_xpath_04_valid_pass() {
    let result = xpath_controller_04::evaluate("qwerty");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": false }");
}

/// Controller04 with a matching pass — boolean result is true.
#[test]
fn test_xpath_04_match_returns_true() {
    let result = xpath_controller_04::evaluate("pass1");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": true }");
}

// ── Controller 05 ────────────────────────────────────────────────────────────

/// Mirrors `testXpath05` — valid password returns Ok with boolean false JSON body.
#[test]
fn test_xpath_05_valid_pass() {
    let result = xpath_controller_05::evaluate("qwerty");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": false }");
}

/// Controller05 with a matching password — boolean result is true.
#[test]
fn test_xpath_05_match_returns_true() {
    let result = xpath_controller_05::evaluate("pass1");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": true }");
}

// ── Controller 06 ────────────────────────────────────────────────────────────

/// Mirrors `testXpath06` — valid password returns Ok with boolean false JSON body.
#[test]
fn test_xpath_06_valid_pass() {
    let result = xpath_controller_06::evaluate("qwerty");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": false }");
}

/// Controller06 `execute_xpath` helper with a matching password returns true.
#[test]
fn test_xpath_06_execute_xpath_match() {
    let result = xpath_controller_06::execute_xpath("pass1");
    assert!(result.is_ok());
    assert!(result.unwrap());
}

/// Controller06 `execute_xpath` helper with a non-matching password returns false.
#[test]
fn test_xpath_06_execute_xpath_no_match() {
    let result = xpath_controller_06::execute_xpath("qwerty");
    assert!(result.is_ok());
    assert!(!result.unwrap());
}

// ── Controller 07 ────────────────────────────────────────────────────────────

/// Mirrors `testXpath07` — valid password returns Ok with boolean false JSON body.
#[test]
fn test_xpath_07_valid_pass() {
    let result = xpath_controller_07::evaluate(Some("qwerty"));
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": false }");
}

/// Controller07 with `None` (null parameter) — returns "Password is missing" error.
#[test]
fn test_xpath_07_null_pass_returns_missing_error() {
    let result = xpath_controller_07::evaluate(None);
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "{ \"error\": \"Password is missing\" }");
}

/// Controller07 with an empty string — returns "Password cannot be empty" error.
#[test]
fn test_xpath_07_empty_pass_returns_empty_error() {
    let result = xpath_controller_07::evaluate(Some(""));
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err(),
        "{ \"error\": \"Password cannot be empty\" }"
    );
}

/// Controller07 with a matching password — boolean result is true.
#[test]
fn test_xpath_07_match_returns_true() {
    let result = xpath_controller_07::evaluate(Some("pass2"));
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": true }");
}

// ── Controller 08 ────────────────────────────────────────────────────────────

/// Mirrors `testXpath08` — valid password returns Ok with boolean false JSON body.
#[test]
fn test_xpath_08_valid_pass() {
    let result = xpath_controller_08::evaluate("qwerty");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": false }");
}

/// Controller08 `get_expression` builds the correct injected XPath string.
#[test]
fn test_xpath_08_get_expression_embeds_password() {
    let expr = xpath_controller_08::get_expression("pass1");
    assert_eq!(expr, "/users/user[@pass='pass1']");
}

/// Controller08 with a matching password — boolean result is true.
#[test]
fn test_xpath_08_match_returns_true() {
    let result = xpath_controller_08::evaluate("pass1");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": true }");
}

// ── Controller 09 ────────────────────────────────────────────────────────────

/// Mirrors `testXpath09` — valid password returns Ok with boolean false JSON body.
#[test]
fn test_xpath_09_valid_pass() {
    let result = xpath_controller_09::evaluate("qwerty");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": false }");
}

/// Controller09 with an empty string — returns "Password not provided" error.
#[test]
fn test_xpath_09_empty_pass_returns_error() {
    let result = xpath_controller_09::evaluate("");
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "{ \"error\": \"Password not provided\" }");
}

/// Controller09 with a matching password — boolean result is true.
#[test]
fn test_xpath_09_match_returns_true() {
    let result = xpath_controller_09::evaluate("pass2");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": true }");
}

// ── Controller 10 ────────────────────────────────────────────────────────────

/// Mirrors `testXpath10` — valid password returns Ok with boolean false JSON body.
#[test]
fn test_xpath_10_valid_pass() {
    let result = xpath_controller_10::evaluate("qwerty");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": false }");
}

/// Controller10 with an empty string — returns the required error.
#[test]
fn test_xpath_10_empty_pass_returns_error() {
    let result = xpath_controller_10::evaluate("");
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err(),
        "{ \"error\": \"Password is required and cannot be empty\" }"
    );
}

/// Controller10 with a matching password — boolean result is true.
#[test]
fn test_xpath_10_match_returns_true() {
    let result = xpath_controller_10::evaluate("pass1");
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "{ \"data\": true }");
}
