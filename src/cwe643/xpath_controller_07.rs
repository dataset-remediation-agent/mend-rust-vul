/// CWE-643: XPath Injection — mirror of XPathController07.java
///
/// Explicit null and empty checks with distinct error messages:
///   - null  (None)  → "Password is missing"
///   - empty ("")    → "Password cannot be empty"
///   - valid         → evaluate XPath (VULNERABLE)
///
/// Mirrors:
///   `if (password == null)    { return badRequest("{ \"error\": \"Password is missing\" }") }
///    else if (password.isEmpty()) { return badRequest("{ \"error\": \"Password cannot be empty\" }") }
///    else { ... boolean isExist = xPath.evaluate(expression, doc, BOOLEAN); ... }`
use actix_web::{get, web, HttpResponse};
use sxd_document::parser;
use sxd_xpath::evaluate_xpath;
use std::collections::HashMap;
use sxd_xpath::Context;
use sxd_xpath::Factory;
use sxd_xpath::Value;

const XML_DATA: &str =
    "<users><user pass='pass1'></user><user pass='pass2'></user></users>";

/// Core logic — mirrors `XPathController07.evaluate()`.
/// `password` is `None` when the HTTP parameter is absent (mirrors Java's null).
/// VULNERABLE: when a non-empty password is supplied it is concatenated directly.
pub fn evaluate(password: Option<&str>) -> Result<String, String> {
    match password {
        None => Err("{ \"error\": \"Password is missing\" }".to_string()),
        Some("") => Err("{ \"error\": \"Password cannot be empty\" }".to_string()),
        Some(pwd) => {
            let package = parser::parse(XML_DATA)
                .map_err(|_| "Error: could not execute XPath statement.".to_string())?;
            let document = package.as_document();
            let factory = Factory::new();
            let xpath = factory
                .build("/users/user[@pass=$pass]")
                .map_err(|_| "Error: could not execute XPath statement.".to_string())?
                .ok_or_else(|| "Error: could not execute XPath statement.".to_string())?;

            let mut context = Context::new();
            context.set_variable("pass", Value::String(pwd.to_string()));

            let is_exist = xpath
                .evaluate(&context, document.root())
                .map(|v| v.boolean())
                .map_err(|_| "Error: could not execute XPath statement.".to_string())?;
            Ok(format!("{{ \"data\": {} }}", is_exist))
        }
    }
}

#[get("/XPathController07")]
pub async fn evaluate_handler(
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let password = query.get("password").map(|s| s.as_str());
    match evaluate(password) {
        Ok(result) => HttpResponse::Ok().body(result),
        Err(msg) => HttpResponse::BadRequest().body(msg),
    }
}
