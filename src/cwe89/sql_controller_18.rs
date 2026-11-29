/// Mirrors SqlController18.java.
/// Same conditional logic as SqlController17 but has no stored connection field —
/// the Java source calls `DbConnection.getJDBCConnection()` fresh on every request.
/// The Rust translation accepts the connection as a parameter for testability.
/// Returns an empty string on success (mirrors `ResponseEntity.ok("")`).
use actix_web::{post, web, HttpResponse};
use rusqlite::Connection;
use std::collections::HashMap;
use std::sync::Mutex;

use crate::cwe89::db::DB_IS_LOCAL_SQLITE;

pub fn sql_test_18(conn: &Connection, ip: &str, id: &str) -> Result<String, String> {
    let mut sql = format!("INSERT INTO banned_ip(id, ip) VALUES('{}', '", id);
    if DB_IS_LOCAL_SQLITE {
        sql.push_str(ip);
        sql.push_str("')");
    } else {
        sql.push_str("0.0.0.0')");
    }
    conn.execute_batch(&sql)
        .map(|_| "".to_string()) // mirrors ResponseEntity.ok("")
        .map_err(|_| "Error: could not execute SQL statement.".to_string())
}

#[post("/sqlTest18")]
pub async fn sql_test_18_handler(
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
    match sql_test_18(&conn, &ip, &id) {
        Ok(msg) => HttpResponse::Ok().body(msg),
        Err(msg) => HttpResponse::BadRequest().body(msg),
    }
}
