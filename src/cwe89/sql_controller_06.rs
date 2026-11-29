/// Mirrors SqlController06.java.
/// Uses `banned_table` (not `banned_ip`). `id` is a hardcoded constant; `ip` is user-supplied.
/// Vulnerable to SQL injection: `ip` is concatenated directly into the SQL string.
use actix_web::{post, web, HttpResponse};
use rusqlite::params;
use rusqlite::Connection;
use std::collections::HashMap;
use std::sync::Mutex;

pub const ID: &str = "id";

pub fn insert_user(conn: &Connection, ip: &str) -> Result<String, String> {
    let sql = "INSERT INTO banned_table(id, ip) VALUES(?1, ?2)";
    conn.execute(sql, params![ID, ip])
        .map(|_| "inserted".to_string())
        .map_err(|_| "Error: could not execute SQL statement.".to_string())
}

#[post("/SqlController06")]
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
