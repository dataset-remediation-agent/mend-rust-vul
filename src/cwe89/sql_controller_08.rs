/// Mirrors SqlController08.java.
/// SELECT operation: `identifier` is appended with ", City" then injected into the query.
/// Vulnerable to SQL injection: `identifier` is concatenated directly into the SQL string.
use actix_web::{post, web, HttpResponse};
use rusqlite::Connection;
use std::collections::HashMap;
use std::sync::Mutex;

pub fn select_user(conn: &Connection, identifier: &str) -> Result<String, String> {
    // Mirrors:  identifier = identifier + ", City";
    let identifier = format!("{}, City", identifier);
    let sql = "SELECT name FROM Customers WHERE city = ?1";
    let mut stmt = conn
        .prepare(sql)
        .map_err(|_| "Error: could not execute SQL statement.".to_string())?;
    let _ = stmt
        .query([&identifier])
        .map_err(|_| "Error: could not execute SQL statement.".to_string())?;
    Ok("selected".to_string())
}

#[post("/SqlController08")]
pub async fn select_user_handler(
    query: web::Query<HashMap<String, String>>,
    data: web::Data<Mutex<Connection>>,
) -> HttpResponse {
    let identifier = match query.get("identifier") {
        Some(v) => v.clone(),
        None => return HttpResponse::BadRequest().body("Error: could not execute SQL statement."),
    };
    let conn = data.lock().unwrap();
    match select_user(&conn, &identifier) {
        Ok(msg) => HttpResponse::Ok().body(msg),
        Err(msg) => HttpResponse::BadRequest().body(msg),
    }
}
