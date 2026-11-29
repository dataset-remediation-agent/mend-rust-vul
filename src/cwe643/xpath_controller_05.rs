/// CWE-643: XPath Injection — mirror of XPathController05.java
///
/// Differences from earlier controllers:
///   1. Uses `"password"` as the HTTP parameter name (not `"pass"`).
///   2. Wraps the entire evaluation in a try/catch (Rust: maps all errors to JSON).
///
/// Mirrors: `String password = request.getParameter("password");
///           try { ... boolean isExist = xPath.evaluate(expression, doc, BOOLEAN); ... }
///           catch (Exception e) { return badRequest(...) }`
use actix_web::{get, web, HttpResponse};
use sxd_document::parser;
use sxd_xpath::evaluate_xpath;
use sxd_xpath::Context;
use sxd_xpath::Factory;
use sxd_xpath::Value;
use std::collections::HashMap;

const XML_DATA: &str =
    "<users><user pass='pass1'></user><user pass='pass2'></user></users>";

/// Core logic — mirrors `XPathController05.evaluate()`.
/// VULNERABLE: `password` is concatenated directly into the XPath expression.
pub fn evaluate(password: &str) -> Result<String, String> {
    let package = parser::parse(XML_DATA).map_err(|e| {
        format!(
            "{{ \"error\": \"An error occurred\", \"details\": \"{}\" }}",
            e
        )
    })?;
    let document = package.as_document();
    let factory = Factory::new();
    let xpath = factory
        .build("/users/user[@pass=$pass]")
        .map_err(|e| {
            format!(
                "{{ \"error\": \"An error occurred\", \"details\": \"{}\" }}",
                e
            )
        })?
        .ok_or_else(|| {
            "{ \"error\": \"An error occurred\", \"details\": \"Failed to build XPath expression\" }".to_string()
        })?;

    let mut context = Context::new();
    context.set_variable("pass", Value::String(password.to_string()));

    let is_exist = xpath
        .evaluate(&context, document.root())
        .map(|v| v.boolean())
        .map_err(|e| {
            format!(
                "{{ \"error\": \"An error occurred\", \"details\": \"{}\" }}",
                e
            )
        })?;
    Ok(format!("{{ \"data\": {} }}", is_exist))
}

#[get("/XPathController05")]
pub async fn evaluate_handler(
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let password = match query.get("password") {
        Some(p) => p.clone(),
        None => {
            return HttpResponse::BadRequest().body(
                "{ \"error\": \"An error occurred\", \"details\": \"password parameter missing\" }",
            )
        }
    };
    match evaluate(&password) {
        Ok(result) => HttpResponse::Ok().body(result),
        Err(msg) => HttpResponse::BadRequest().body(msg),
    }
}
