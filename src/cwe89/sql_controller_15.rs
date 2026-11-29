/// Mirrors SqlController15.java.
/// SELECT with a LIKE operator — `ip` is injected directly into the pattern.
/// Vulnerable to SQL injection: `ip` is concatenated into the LIKE clause.
use actix_web::{post, web, HttpResponse};
use rusqlite::Connection;
use std::collections::HashMap;
use std::sync::Mutex;

pub fn select_user(conn: &Connection, ip: &str) -> Result<String, String> {
    // Mirrors: "SELECT FROM users WHERE name='Guy' and ip LIKE '" + ip + ".%'"
    // Note: "SELECT FROM" in the Java source is invalid SQL in all major databases;
    // translated to "SELECT *" which preserves the injection-via-LIKE vulnerability.
    let sql = format!(
        "SELECT * FROM users WHERE name='Guy' AND ip LIKE '{}.%'",
        ip
    );
    let mut stmt = conn
        .prepare(&sql)
        .map_err(|_| "Error: could not execute SQL statement.".to_string())?;
    let _ = stmt
        .query([])
        .map_err(|_| "Error: could not execute SQL statement.".to_string())?;
    Ok("selected".to_string())
}

#[post("/SqlController15")]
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
