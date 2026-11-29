use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::process::Command;

#[post("/CommandController02")]
pub async fn execute(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let action = match query.get("action") {
        Some(a) if !a.is_empty() => a,
        Some(_) => {
            return HttpResponse::BadRequest()
                .body("{\"error\":\"No command specified\"}");
        }
        None => {
            return HttpResponse::BadRequest()
                .body("{\"error\":\"No command specified\"}");
        }
    };

    let parts: Vec<&str> = action.split_whitespace().collect();
    if parts.is_empty() {
        return HttpResponse::BadRequest()
            .body("{\"error\":\"No command specified\"}");
    }

    let output = Command::new(parts[0])
        .args(&parts[1..])
        .output();

    match output {
        Ok(out) if out.status.success() => {
            HttpResponse::Ok().body("{\"message\":\"Command executed\"}")
        }
        _ => HttpResponse::InternalServerError()
            .body("{\"error\":\"Command execution failed\"}"),
    }
}
