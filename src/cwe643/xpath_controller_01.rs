/// CWE-643: XPath Injection — mirror of XPathController01.java
///
/// User-supplied `pass` is directly concatenated into the XPath expression
/// without any escaping or validation.  The result is evaluated as a String.
///
/// Mirrors the Java: `String expression = "/users/user[@pass='" + pass + "']"`.
/// Equivalent of `xPath.evaluate(expression, doc)` → `evaluate_xpath` returning a string.
use actix_web::{get, web, HttpResponse};
use sxd_document::parser;
use sxd_xpath::evaluate_xpath;
use std::collections::HashMap;

const XML_DATA: &str =
    "<users><user pass='pass1'></user><user pass='pass2'></user></users>";

/// Core logic — mirrors the body of `XPathController01.evaluate()`.
/// VULNERABLE: `pass` is concatenated directly into the XPath expression.
pub fn evaluate(pass: &str) -> Result<String, String> {
    let package = parser::parse(XML_DATA)
        .map_err(|_| "Error: could not execute XPath statement.".to_string())?;
    let document = package.as_document();
    let expression = format!("/users/user[@pass='{}']", pass);
    evaluate_xpath(&document, &expression)
        .map(|v| v.string())
        .map_err(|_| "Error: could not execute XPath statement.".to_string())
}

#[get("/XPathController01")]
pub async fn evaluate_handler(
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let pass = match query.get("pass") {
        Some(p) => p.clone(),
        None => {
            return HttpResponse::BadRequest()
                .body("Error: could not execute XPath statement.")
        }
    };
    match evaluate(&pass) {
        Ok(result) => HttpResponse::Ok().body(result),
        Err(msg) => HttpResponse::BadRequest().body(msg),
    }
}
