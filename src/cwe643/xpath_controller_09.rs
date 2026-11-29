/// CWE-643: XPath Injection — mirror of XPathController09.java
///
/// Outer try/catch wraps an inner null/empty check.
/// If the password is null/empty → 400 "Password not provided".
/// Otherwise evaluates XPath — VULNERABLE.
///
/// Mirrors:
///   `try {
///     if (password != null && !password.isEmpty()) {
///       boolean isExist = xPath.evaluate(expression, doc, BOOLEAN);
///       return ok("{ \"data\": " + isExist + " }");
///     } else {
///       return badRequest("{ \"error\": \"Password not provided\" }");
///     }
///   } catch (Exception e) { return badRequest("{ \"error\": ..., \"details\": ... }") }`
use actix_web::{get, web, HttpResponse};
use sxd_document::parser;
use sxd_xpath::Context;
use sxd_xpath::Factory;
use sxd_xpath::Value;
use std::collections::HashMap;

const XML_DATA: &str =
    "<users><user pass='pass1'></user><user pass='pass2'></user></users>";

/// Core logic — mirrors `XPathController09.evaluate()`.
/// VULNERABLE: `password` is concatenated directly into the XPath expression.
pub fn evaluate(password: &str) -> Result<String, String> {
    if password.is_empty() {
        return Err("{ \"error\": \"Password not provided\" }".to_string());
    }
    let package = parser::parse(XML_DATA).map_err(|e| {
        format!(
            "{{ \"error\": \"An error occurred\", \"details\": \"{}\" }}",
            e
        )
    })?;
    let document = package.as_document();
    let factory = Factory::new();
    let xpath = match factory.build("/users/user[@pass=$pass]") {
        Ok(Some(xpath)) => xpath,
        _ => {
            return Err(
                "{ \"error\": \"An error occurred\", \"details\": \"Failed to compile XPath\" }"
                    .to_string(),
            );
        }
    };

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
    Ok(format!("{{ \"data\": {} }}", is_exist))
}

#[get("/XPathController09")]
pub async fn evaluate_handler(
    query: web::Query<HashMap<String, String>>,
) -> HttpResponse {
    let password = match query.get("password") {
        Some(p) => p.clone(),
        None => {
            return HttpResponse::BadRequest()
                .body("{ \"error\": \"Password not provided\" }")
        }
    };
    match evaluate(&password) {
        Ok(result) => HttpResponse::Ok().body(result),
        Err(msg) => HttpResponse::BadRequest().body(msg),
    }
}
