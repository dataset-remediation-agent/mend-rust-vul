use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::process::Command;

#[post("/CommandController05")]
pub async fn execute(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let command = match query.get("command") {
        Some(c) if !c.is_empty() => c,
        _ => return HttpResponse::Ok().body("{\"message\":\"Command executed\"}"),
    };

    let parts: Vec<&str> = command.split_whitespace().collect();
    const ALLOWED_COMMANDS: &[&str] = &["ls", "whoami", "date", "hostname"];
    if parts.len() != 1 || !ALLOWED_COMMANDS.contains(&parts[0]) {
        return HttpResponse::BadRequest()
            .body("{\"error\":\"Command not allowed\"}");
    }
    if !parts.is_empty() {
        let _ = Command::new(parts[0])
            .args(&parts[1..])
            .output();
    }

    HttpResponse::Ok().body("{\"message\":\"Command executed\"}")
}
