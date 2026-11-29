/// CWE-643: XPath Injection — mirror of XPathController08.java
///
/// The XPath expression is constructed via a helper `get_expression()` method,
/// mirroring Java's `public String getExpression(String password)`.
/// The vulnerability lives in `get_expression` — direct string concatenation.
///
/// Mirrors: `String expression = getExpression(password);
///           boolean isExist = xPath.evaluate(expression, doc, BOOLEAN);`
use actix_web::{get, web, HttpResponse};
use sxd_document::parser;
use sxd_xpath::Context;
use sxd_xpath::Factory;
use sxd_xpath::Value;
use std::collections::HashMap;

const XML_DATA: &str =
    "<users><user pass='pass1'></user><user pass='pass2'></user></users>";

/// Mirrors `getExpression(String password)` — builds the XPath expression.
/// VULNERABLE: `password` is concatenated directly into the returned string.
pub fn get_expression(password: &str) -> String {
    format!("/users/user[@pass='{}']", password)
}

/// Core logic — mirrors `XPathController08.evaluate()`.
pub fn evaluate(password: &str) -> Result<String, String> {
    let package = parser::parse(XML_DATA)
        .map_err(|_| "Error: could not execute XPath statement.".to_string())?;
    let document = package.as_document();

    let factory = Factory::new();
    let xpath = factory
        .build("/users/user[@pass=$pass]")
        .map_err(|_| "Error: could not execute XPath statement.".to_string())?
        .ok_or_else(|| "Error: could not execute XPath statement.".to_string())?;

    let mut context = Context::new();
    context.set_variable("pass", Value::String(password.to_string()));

    let is_exist = xpath
        .evaluate(&context, document.root())
        .map(|v| v.boolean())
        .map_err(|_| "Error: could not execute XPath statement.".to_string())?;
    Ok(format!("{{ \"data\": {} }}", is_exist))
}

#[get("/XPathController08")]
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
