/// CWE-643: XPath Injection — mirror of XPathController02.java
///
/// Difference from 01: evaluates as Boolean and wraps result in JSON.
/// Also checks that `pass` is not null/empty before evaluating — returns 400 if so.
///
/// Mirrors: `if (pass != null && !pass.isEmpty()) { ... xPath.evaluate(expression, doc, BOOLEAN) }`
use actix_web::{get, web, HttpResponse};
use sxd_document::parser;
use sxd_xpath::Context;
use sxd_xpath::Factory;
use sxd_xpath::Value;
use sxd_xpath::evaluate_xpath;
use std::collections::HashMap;

const XML_DATA: &str =
    "<users><user pass='pass1'></user><user pass='pass2'></user></users>";

/// Core logic — mirrors `XPathController02.evaluate()`.
/// Returns `Err` if `pass` is empty (mirrors Java null/empty check).
/// VULNERABLE: `pass` is concatenated directly into the XPath expression.
pub fn evaluate(pass: &str) -> Result<String, String> {
    if pass.is_empty() {
        return Err("{ \"error\": \"Password not provided\" }".to_string());
    }
    let package = parser::parse(XML_DATA)
        .map_err(|_| "Error: could not execute XPath statement.".to_string())?;
    let document = package.as_document();
    let factory = Factory::new();
    let xpath = factory
        .build("/users/user[@pass=$pass]")
        .map_err(|_| "Error: could not execute XPath statement.".to_string())?
        .ok_or_else(|| "Error: could not execute XPath statement.".to_string())?;
    let mut context = Context::new();
    context.set_variable("pass", Value::String(pass.to_string()));
    let is_exist = xpath
        .evaluate(&context, document.root())
        .map(|v| v.boolean())
        .map_err(|_| "Error: could not execute XPath statement.".to_string())?;
    Ok(format!("{{ \"data\": {} }}", is_exist))
}

#[get("/XPathController02")]
pub async fn evaluate_handler(
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let pass = match query.get("pass") {
        Some(p) => p.clone(),
        None => {
            return HttpResponse::BadRequest()
                .body("{ \"error\": \"Password not provided\" }")
        }
    };
    match evaluate(&pass) {
        Ok(result) => HttpResponse::Ok().body(result),
        Err(msg) => HttpResponse::BadRequest().body(msg),
    }
}
