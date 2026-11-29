use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::process::Command;

#[post("/CommandController03")]
pub async fn execute(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let action = match query.get("action") {
        Some(a) => a.clone(),
        None => return HttpResponse::BadRequest().body("{\"error\":\"No action specified\"}"),
    };

    let parts: Vec<&str> = action.split_whitespace().collect();
    if parts.is_empty() {
        return HttpResponse::InternalServerError()
            .body("{\"error\":\"Empty command\"}");
    }
    const ALLOWED_ACTIONS: &[&str] = &["ls", "whoami", "date", "hostname"];
    if parts.len() != 1 || !ALLOWED_ACTIONS.contains(&parts[0]) {
        return HttpResponse::BadRequest()
            .body("{\"error\":\"Action not allowed\"}");
    }

    match Command::new(parts[0]).args(&parts[1..]).output() {
        Ok(_) => HttpResponse::Ok().body("{\"message\":\"Command executed\"}"),
        Err(e) => HttpResponse::InternalServerError()
            .body(format!("{{\"error\":\"{}\"}}", e)),
    }
}
