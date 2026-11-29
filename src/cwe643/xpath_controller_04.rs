/// CWE-643: XPath Injection — mirror of XPathController04.java
///
/// The password is obtained through a helper `get_password()` method before being
/// concatenated into the XPath expression.  This mirrors the Java pattern where a
/// private method (`getPassword`) extracts the HTTP parameter.
///
/// Mirrors: `String pass = getPassword(request); ... "/users/user[@pass='" + pass + "']"`
use actix_web::{get, web, HttpResponse};
use sxd_document::parser;
use sxd_xpath::evaluate_xpath;
use sxd_xpath::Context;
use sxd_xpath::Factory;
use sxd_xpath::Value;
use std::collections::HashMap;

const XML_DATA: &str =
    "<users><user pass='pass1'></user><user pass='pass2'></user></users>";

/// Mirrors `getPassword(HttpServletRequest request)` — returns the `pass` query parameter.
pub fn get_password<'a>(params: &'a HashMap<String, String>) -> Option<&'a str> {
    params.get("pass").map(|s| s.as_str())
}

/// Core logic — mirrors `XPathController04.evaluate()`.
/// VULNERABLE: `pass` is concatenated directly into the XPath expression.
pub fn evaluate(pass: &str) -> Result<String, String> {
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

#[get("/XPathController04")]
pub async fn evaluate_handler(
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let pass = match get_password(&query) {
        Some(p) => p.to_string(),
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
