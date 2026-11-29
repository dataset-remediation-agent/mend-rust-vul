/// CWE-643: XPath Injection — mirror of XPathController10.java
///
/// Differs from 09 in control-flow order: the null/empty check is the *outer* gate,
/// and the try/catch wraps *only* the XPath evaluation inside.
///
/// Mirrors:
///   `if (password != null && !password.isEmpty()) {
///     try {
///       boolean isExist = xPath.evaluate(expression, doc, BOOLEAN);
///       return ok("{ \"data\": " + isExist + " }");
///     } catch (Exception e) { return badRequest("{ \"error\": ..., \"details\": ... }") }
///   } else {
///     return badRequest("{ \"error\": \"Password is required and cannot be empty\" }");
///   }`
use actix_web::{get, web, HttpResponse};
use sxd_document::parser;
use sxd_xpath::evaluate_xpath;
use std::collections::HashMap;

const XML_DATA: &str =
    "<users><user pass='pass1'></user><user pass='pass2'></user></users>";

/// Core logic — mirrors `XPathController10.evaluate()`.
/// VULNERABLE: `password` is concatenated directly into the XPath expression.
pub fn evaluate(password: &str) -> Result<String, String> {
    if password.is_empty() {
        return Err(
            "{ \"error\": \"Password is required and cannot be empty\" }".to_string(),
        );
    }
    let package = parser::parse(XML_DATA).map_err(|e| {
        format!(
            "{{ \"error\": \"An error occurred\", \"details\": \"{}\" }}",
            e
        )
    })?;
    let document = package.as_document();
    let expression = format!("/users/user[@pass='{}']", password);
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

#[get("/XPathController10")]
pub async fn evaluate_handler(
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let password = match query.get("password") {
        Some(p) => p.clone(),
        None => {
            return HttpResponse::BadRequest()
                .body("{ \"error\": \"Password is required and cannot be empty\" }")
        }
    };
    match evaluate(&password) {
        Ok(result) => HttpResponse::Ok().body(result),
        Err(msg) => HttpResponse::BadRequest().body(msg),
    }
}
