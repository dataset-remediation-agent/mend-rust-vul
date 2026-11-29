/// Mirrors SqlController12.java.
/// The vulnerable SQL execution is delegated to a `sink()` helper that silently
/// swallows all errors — the outer function always returns "inserted".
use actix_web::{post, web, HttpResponse};
use rusqlite::params;
use rusqlite::Connection;
use std::collections::HashMap;
use std::sync::Mutex;

/// Mirrors the `sink(String sql, Statement statement)` method.
/// Errors are intentionally ignored (mirrors `catch (SQLException ignored) {}`).
pub fn sink(conn: &Connection, sql: &str, id: &str, ip: &str) {
    let _ = conn.execute(sql, params![id, ip]);
}

pub fn insert_user(conn: &Connection, ip: &str, id: &str) -> Result<String, String> {
    let sql = "INSERT INTO banned_ip(id, ip) VALUES(?1, ?2)";
    // Errors from sink() are swallowed; "inserted" is always returned on this path.
    sink(conn, sql, id, ip);
    Ok("inserted".to_string())

}

#[post("/SqlController12")]
pub async fn insert_user_handler(
    query: web::Query<HashMap<String, String>>,
    data: web::Data<Mutex<Connection>>,
) -> HttpResponse {
    let ip = match query.get("ip") {
        Some(ip) => ip.clone(),
        None => return HttpResponse::BadRequest().body("Error: could not execute SQL statement."),
    };
    let id = match query.get("id") {
        Some(id) => id.clone(),
        None => return HttpResponse::BadRequest().body("Error: could not execute SQL statement."),
    };
    let conn = data.lock().unwrap();
    match insert_user(&conn, &ip, &id) {
        Ok(msg) => HttpResponse::Ok().body(msg),
        Err(msg) => HttpResponse::BadRequest().body(msg),
    }
}
