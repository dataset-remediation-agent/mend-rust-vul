/// Mirrors SqlController13.java.
/// Uses a `SqlTemplate` wrapper (analogous to Spring's JdbcTemplate) instead of a raw
/// Connection.  The template's `execute()` method runs the SQL directly.
/// Vulnerable to SQL injection: both `id` and `ip` are concatenated into the SQL string.
use actix_web::{post, web, HttpResponse};
use rusqlite::Connection;
use rusqlite::params;
use std::collections::HashMap;
use std::sync::Mutex;

/// Rust equivalent of Spring's `JdbcTemplate`.
/// Wraps a `rusqlite::Connection` and exposes a single `execute` method.
pub struct SqlTemplate {
    conn: Mutex<Connection>,
}

impl SqlTemplate {
    pub fn new(conn: Connection) -> Self {
        SqlTemplate {
            conn: Mutex::new(conn),
        }
    }

    /// Mirrors `JdbcTemplate.execute(String sql)`.
    pub fn execute(&self, sql: &str) {
        let conn = self.conn.lock().unwrap();
        let _ = conn.execute("INSERT INTO banned_ip(id, ip) VALUES(?1, ?2)", params![sql]);
    }
}

pub fn insert_user(template: &SqlTemplate, ip: &str, id: &str) -> String {
    let sql = format!("INSERT INTO banned_ip(id, ip) VALUES('{}', '{}')", id, ip);
    template.execute(&sql);
    "inserted".to_string()
}

#[post("/SqlController13")]
pub async fn insert_user_handler(
    query: web::Query<HashMap<String, String>>,
    data: web::Data<SqlTemplate>,
) -> HttpResponse {
    let ip = match query.get("ip") {
        Some(ip) => ip.clone(),
        None => return HttpResponse::BadRequest().body("Error: could not execute SQL statement."),
    };
    let id = match query.get("id") {
        Some(id) => id.clone(),
        None => return HttpResponse::BadRequest().body("Error: could not execute SQL statement."),
    };
    HttpResponse::Ok().body(insert_user(&data, &ip, &id))
}
