use actix_web::{post, web, HttpResponse};
use std::collections::HashMap;
use std::io;
use std::process::Command;

fn execute_command(command: &str) -> io::Result<()> {
    let parts: Vec<&str> = command.split_whitespace().collect();
    if parts.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Empty command"));
    }

    Command::new(parts[0])
        .args(&parts[1..])
        .output()?;
    const ALLOWED_COMMANDS: &[&str] = &["ls", "whoami", "date", "hostname"];
    if parts.len() != 1 || !ALLOWED_COMMANDS.contains(&parts[0]) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Command not allowed"));
    }

    Ok(())
}

#[post("/CommandController04")]
pub async fn execute(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let action = match query.get("action") {
        Some(a) => a,
        None => return HttpResponse::BadRequest().body("{\"error\":\"No action specified\"}"),
    };

    match execute_command(action) {
        Ok(_) => HttpResponse::Ok().body("{\"message\":\"Command executed\"}"),
        Err(e) => HttpResponse::InternalServerError()
            .body(format!("{{\"error\":\"{}\"}}", e)),
    }
}
