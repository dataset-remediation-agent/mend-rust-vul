use actix_web::{post, HttpRequest, HttpResponse};
use std::process::Command;

fn get_command(req: &HttpRequest) -> Option<String> {
    let query_string = req.query_string();
    for pair in query_string.split('&') {
        if let Some(eq_pos) = pair.find('=') {
            let key = &pair[..eq_pos];
            if key == "command" {
                let value = &pair[eq_pos + 1..];
                return Some(value.to_string());
            }
        }
    }
    None
}

#[post("/CommandController07")]
pub async fn execute(req: HttpRequest) -> HttpResponse {
    let command = match get_command(&req) {
        Some(c) => c,
        None => return HttpResponse::BadRequest().body("{\"error\":\"No command specified\"}"),
    };

    let parts: Vec<&str> = command.split_whitespace().collect();
    if parts.is_empty() {
        return HttpResponse::BadRequest().body("{\"error\":\"Empty command\"}");
    }
    const ALLOWED_COMMANDS: &[&str] = &["ls", "whoami", "date", "hostname"];
    if parts.len() != 1 || !ALLOWED_COMMANDS.contains(&parts[0]) {
        return HttpResponse::BadRequest().body("{\"error\":\"Command not allowed\"}");
    }

    match Command::new(parts[0]).args(&parts[1..]).output() {
        Ok(_) => HttpResponse::Ok().body("{\"message\":\"Command executed\"}"),
        Err(e) => HttpResponse::InternalServerError()
            .body(format!("{{\"error\":\"{}\"}}", e)),
    }
}
