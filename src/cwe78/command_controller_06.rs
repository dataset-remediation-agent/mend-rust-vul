use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;

use super::command_executor;

#[post("/CommandController06")]
pub async fn execute(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let command = match query.get("action") {
        Some(c) => c,
        None => return HttpResponse::BadRequest().body("{\"error\":\"No action specified\"}"),
    };

    match command_executor::execute(command) {
        Ok(_) => HttpResponse::Ok().body("{\"message\":\"Command executed\"}"),
        Err(e) => HttpResponse::InternalServerError()
            .body(format!("{{\"error\":\"{}\"}}", e)),
    }
}
