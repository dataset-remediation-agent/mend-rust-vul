/// Mirrors SqlController11.java.
/// Mixed parameterisation: `id` and `country` are bound via `?` placeholders (safe),
/// but `ip` is still concatenated directly into the SQL template (vulnerable).
use actix_web::{post, web, HttpResponse};
use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::sync::Mutex;

pub fn insert_user(
    conn: &Connection,
    ip: &str,
    id: &str,
    country: &str,
) -> Result<String, String> {
    // `ip` is injected; `id` and `country` are parameterised — mirrors setString(1, id) / setString(2, country).
    let sql = format!("INSERT INTO banned_ip(id, ip, country) VALUES(?, '{}', ?)", ip);
    conn.execute(&sql, params![id, country])
        .map(|_| "inserted".to_string())
        .map_err(|_| "Error: could not execute SQL statement.".to_string())
}

#[post("/SqlController11")]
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
    let country = match query.get("country") {
        Some(c) => c.clone(),
        None => return HttpResponse::BadRequest().body("Error: could not execute SQL statement."),
    };
    let conn = data.lock().unwrap();
    match insert_user(&conn, &ip, &id, &country) {
        Ok(msg) => HttpResponse::Ok().body(msg),
        Err(msg) => HttpResponse::BadRequest().body(msg),
    }
}
