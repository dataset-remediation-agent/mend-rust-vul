use actix_web::{get, web, HttpResponse};
use std::collections::HashMap;
use std::process::Command;

#[get("/CommandController01")]
pub async fn execute(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let action = match query.get("action") {
        Some(a) => a,
        None => return HttpResponse::BadRequest().body("No action specified"),
    };

    let parts: Vec<&str> = action.split_whitespace().collect();
    if parts.is_empty() {
        return HttpResponse::BadRequest().body("Empty command");
    }
    const ALLOWED_COMMANDS: &[&str] = &["ls", "whoami", "date", "hostname"];
    if parts.len() != 1 || !ALLOWED_COMMANDS.contains(&parts[0]) {
        return HttpResponse::BadRequest().body("Command not allowed");
    }

    let output = Command::new(parts[0]).output();

    match output {
        Ok(out) => {
            if out.status.success() {
                HttpResponse::Ok().json(out.status.code().unwrap_or(0))
            } else {
                HttpResponse::InternalServerError()
                    .body(format!("{}", out.status.code().unwrap_or(1)))
            }
        }
        Err(_) => HttpResponse::InternalServerError().body("Command execution failed"),
    }
}
