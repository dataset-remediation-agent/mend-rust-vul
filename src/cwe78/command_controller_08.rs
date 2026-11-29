use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::process::Command;

#[post("/CommandController08")]
pub async fn execute(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let command = match query.get("command") {
        Some(c) => c,
        None => return HttpResponse::BadRequest().body("{\"error\":\"No command specified\"}"),
    };

    let formatted_command = format!("{}", command);

    let parts: Vec<&str> = formatted_command.split_whitespace().collect();
    if parts.is_empty() {
        return HttpResponse::BadRequest().body("{\"error\":\"Empty command\"}");
    }

    match Command::new(parts[0]).args(&parts[1..]).output() {
        Ok(_) => HttpResponse::Ok().body("{\"message\":\"Command executed\"}"),
        Err(e) => HttpResponse::InternalServerError()
            .body(format!("{{\"error\":\"{}\"}}", e)),
    }
}
