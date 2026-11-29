/// Mirrors SqlController07.java.
/// Uses `banned_table`. Both `id` and `ip` are user-supplied — two injection points.
/// Uses a chained createStatement().execute() call.
use actix_web::{post, web, HttpResponse};
use rusqlite::Connection;
use std::collections::HashMap;
use std::sync::Mutex;

pub fn insert_user(conn: &Connection, ip: &str, id: &str) -> Result<String, String> {
    let sql = format!("INSERT INTO banned_table(id, ip) VALUES('{}', '{}')", id, ip);
    // Mirrors jdbcConnection.createStatement().execute(sql) — chained inline call.
    conn.execute_batch(&sql)
        .map(|_| "inserted".to_string())
        .map_err(|_| "Error: could not execute SQL statement.".to_string())
}

#[post("/SqlController07")]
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
