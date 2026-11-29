/// Mirrors SqlController09.java.
/// Uses a hardcoded DEFAULT_ID = "1". Has a `finally` block that closes the connection.
/// In Rust the connection is closed automatically when it goes out of scope (RAII).
/// Vulnerable to SQL injection: `ip` is concatenated directly into the SQL string.
use actix_web::{post, web, HttpResponse};
use rusqlite::params;
use rusqlite::Connection;
use std::collections::HashMap;
use std::sync::Mutex;

pub const DEFAULT_ID: &str = "1";

pub fn insert_user(conn: &Connection, ip: &str) -> Result<String, String> {
    let sql = "INSERT INTO banned_ip(id, ip) VALUES(?1, ?2)";
    conn.execute(sql, params![DEFAULT_ID, ip])
        .map(|_| "inserted".to_string())
        .map_err(|_| "Error: could not execute SQL statement.".to_string())

}

#[post("/SqlController09")]
pub async fn insert_user_handler(
    query: web::Query<HashMap<String, String>>,
    data: web::Data<Mutex<Connection>>,
) -> HttpResponse {
    let ip = match query.get("ip") {
        Some(ip) => ip.clone(),
        None => return HttpResponse::BadRequest().body("Error: could not execute SQL statement."),
    };
    let conn = data.lock().unwrap();
    match insert_user(&conn, &ip) {
        Ok(msg) => HttpResponse::Ok().body(msg),
        Err(msg) => HttpResponse::BadRequest().body(msg),
    }
}
