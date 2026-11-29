/// Mirrors SqlController14.java.
/// SQL is built using a `StringBuilder` append pattern (translated to `String::new()` + `push_str`).
/// Uses `banned_table`. Vulnerable to SQL injection: both `id` and `ip` are concatenated.
use actix_web::{post, web, HttpResponse};
use rusqlite::Connection;
use std::collections::HashMap;
use std::sync::Mutex;

pub fn insert_user(conn: &Connection, ip: &str, id: &str) -> Result<String, String> {
    // Mirrors: new StringBuilder("INSERT INTO banned_table(id, ip) VALUE('")
    //              .append(id).append("', '").append(ip).append("')")
    let mut sql = String::from("INSERT INTO banned_table(id, ip) VALUES('");
    sql.push_str(id);
    sql.push_str("', '");
    sql.push_str(ip);
    sql.push_str("')");

    conn.execute_batch(&sql)
        .map(|_| "inserted".to_string())
        .map_err(|_| "Error: could not execute SQL statement.".to_string())
}

#[post("/SqlController14")]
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
