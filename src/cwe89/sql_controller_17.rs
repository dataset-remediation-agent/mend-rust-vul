/// Mirrors SqlController17.java.
/// Conditional SQL building based on `DB_IS_LOCAL_SQLITE`:
///   - true  → inject the user-supplied `ip` (vulnerable path).
///   - false → use the hardcoded "0.0.0.0" (safe path).
/// Since DB_IS_LOCAL_SQLITE is `true` the injectable branch is always taken.
use actix_web::{post, web, HttpResponse};
use rusqlite::Connection;
use std::collections::HashMap;
use std::sync::Mutex;

use crate::cwe89::db::DB_IS_LOCAL_SQLITE;

pub fn insert_user(conn: &Connection, ip: &str, id: &str) -> Result<String, String> {
    let mut sql = format!("INSERT INTO banned_ip(id, ip) VALUES('{}', '", id);
    if DB_IS_LOCAL_SQLITE {
        sql.push_str(ip);
        sql.push_str("')");
    } else {
        sql.push_str("0.0.0.0')");
    }
    conn.execute_batch(&sql)
        .map(|_| "inserted".to_string())
        .map_err(|_| "Error: could not execute SQL statement.".to_string())
}

#[post("/SqlController17")]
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
