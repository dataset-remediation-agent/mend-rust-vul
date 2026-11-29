/// CWE-643: XPath Injection — mirror of XPathController03.java
///
/// Wraps the entire evaluation in a try/catch (Rust: errors mapped to JSON error body).
/// No explicit null/empty check — evaluates regardless of `pass` value.
/// Evaluates as Boolean and wraps result in JSON.
///
/// Mirrors: `try { ... boolean isExist = xPath.evaluate(expression, doc, BOOLEAN); ... }
///           catch (Exception e) { return badRequest("{ \"error\": ... \"details\": ... }") }`
use actix_web::{get, web, HttpResponse};
use sxd_document::parser;
use sxd_xpath::evaluate_xpath;
use std::collections::HashMap;

const XML_DATA: &str =
    "<users><user pass='pass1'></user><user pass='pass2'></user></users>";

/// Core logic — mirrors `XPathController03.evaluate()`.
/// VULNERABLE: `pass` is concatenated directly into the XPath expression.
pub fn evaluate(pass: &str) -> Result<String, String> {
    let package = parser::parse(XML_DATA).map_err(|e| {
        format!(
            "{{ \"error\": \"An error occurred\", \"details\": \"{}\" }}",
            e
        )
    })?;
    let document = package.as_document();
    let expression = format!("/users/user[@pass='{}']", pass);
    let is_exist = evaluate_xpath(&document, &expression)
        .map(|v| v.boolean())
        .map_err(|e| {
            format!(
                "{{ \"error\": \"An error occurred\", \"details\": \"{}\" }}",
                e
            )
        })?;
    Ok(format!("{{ \"data\": {} }}", is_exist))
}

#[get("/XPathController03")]
pub async fn evaluate_handler(
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let pass = match query.get("pass") {
        Some(p) => p.clone(),
        None => {
            return HttpResponse::BadRequest().body(
                "{ \"error\": \"An error occurred\", \"details\": \"pass parameter missing\" }",
            )
        }
    };
    match evaluate(&pass) {
        Ok(result) => HttpResponse::Ok().body(result),
        Err(msg) => HttpResponse::BadRequest().body(msg),
    }
}
