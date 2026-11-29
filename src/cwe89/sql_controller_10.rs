/// Mirrors SqlController10.java.
/// Mixed parameterisation: `id` is bound via a `?` placeholder (safe),
/// but `ip` is still concatenated directly into the SQL template (vulnerable).
use actix_web::{post, web, HttpResponse};
use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::sync::Mutex;

pub fn insert_user(conn: &Connection, ip: &str, id: &str) -> Result<String, String> {
    // `ip` is injected; `id` is parameterised with `?` — mirrors prepareStatement + setString(1, id).
    let sql = format!("INSERT INTO banned_ip(id, ip) VALUES(?, '{}')", ip);
    conn.execute(&sql, params![id])
        .map(|_| "inserted".to_string())
        .map_err(|_| "Error: could not execute SQL statement.".to_string())
}

#[post("/SqlController10")]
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
