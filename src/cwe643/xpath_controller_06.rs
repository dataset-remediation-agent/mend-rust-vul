/// CWE-643: XPath Injection — mirror of XPathController06.java
///
/// The XML parsing and XPath evaluation are delegated to a helper `execute_xpath()` method,
/// mirroring Java's `public Boolean executeXPath(String password)`.
///
/// Mirrors: `Boolean result = executeXPath(password);
///           return ResponseEntity.ok("{ \"data\": " + result + " }")`
use actix_web::{get, web, HttpResponse};
use sxd_document::parser;
use sxd_xpath::evaluate_xpath;
use std::collections::HashMap;

const XML_DATA: &str =
    "<users><user pass='pass1'></user><user pass='pass2'></user></users>";

/// Mirrors `executeXPath(String password)` — performs XML parsing and XPath evaluation.
/// VULNERABLE: `password` is concatenated directly into the XPath expression.
pub fn execute_xpath(password: &str) -> Result<bool, String> {
    let package = parser::parse(XML_DATA)
        .map_err(|_| "Error: could not execute XPath statement.".to_string())?;
    let document = package.as_document();
    let expression = format!("/users/user[@pass='{}']", password);
    evaluate_xpath(&document, &expression)
        .map(|v| v.boolean())
        .map_err(|_| "Error: could not execute XPath statement.".to_string())
}

/// Core logic — mirrors `XPathController06.evaluate()`.
pub fn evaluate(password: &str) -> Result<String, String> {
    let result = execute_xpath(password)?;
    Ok(format!("{{ \"data\": {} }}", result))
}

#[get("/XPathController06")]
pub async fn evaluate_handler(
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let password = match query.get("password") {
        Some(p) => p.clone(),
        None => {
            return HttpResponse::BadRequest()
                .body("Error: could not execute XPath statement.")
        }
    };
    match evaluate(&password) {
        Ok(result) => HttpResponse::Ok().body(result),
        Err(msg) => HttpResponse::BadRequest().body(msg),
    }
}
