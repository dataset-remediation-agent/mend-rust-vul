/// Mirrors SqlController16.java.
/// Conditional LIKE: if `ip` starts with "127" a wildcard suffix ".%" is appended,
/// otherwise an exact match is used. Both branches concatenate `ip` directly.
/// Vulnerable to SQL injection in both branches.
use actix_web::{post, web, HttpResponse};
use rusqlite::Connection;
use std::collections::HashMap;
use std::sync::Mutex;

pub fn select_user(conn: &Connection, ip: &str) -> Result<String, String> {
    let ip_value = if ip.starts_with("127") {
        format!("{}.%", ip)
    } else {
        ip.to_string()
    };
    let sql = "SELECT * FROM users WHERE name='Guy' AND ip LIKE ?1 AND id=1";
    let mut stmt = conn
        .prepare(sql)
        .map_err(|_| "Error: could not execute SQL statement.".to_string())?;
    let _ = stmt
        .query(rusqlite::params![ip_value])
        .map_err(|_| "Error: could not execute SQL statement.".to_string())?;
    Ok("selected".to_string())
}

#[post("/SqlController16")]
pub async fn select_user_handler(
    query: web::Query<HashMap<String, String>>,
    data: web::Data<Mutex<Connection>>,
) -> HttpResponse {
    let ip = match query.get("ip") {
        Some(ip) => ip.clone(),
        None => return HttpResponse::BadRequest().body("Error: could not execute SQL statement."),
    };
    let conn = data.lock().unwrap();
    match select_user(&conn, &ip) {
        Ok(msg) => HttpResponse::Ok().body(msg),
        Err(msg) => HttpResponse::BadRequest().body(msg),
    }
}
