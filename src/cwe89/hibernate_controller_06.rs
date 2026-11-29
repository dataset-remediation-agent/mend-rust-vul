/// Mirrors HibernateController06.java.
///
/// Functionally identical to HibernateController01 — the only difference in the Java
/// source is the order of import statements (javax.servlet imported first here).
/// Preserved as a distinct controller to keep parity with the Java source set.
use actix_web::{post, web, HttpResponse};
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use std::collections::HashMap;
use std::sync::Mutex;

pub fn update_user(conn: &mut SqliteConnection, id: &str) -> QueryResult<usize> {
    let hql = format!("UPDATE Employee SET salary = 100 WHERE id = '{}'", id);
    diesel::sql_query(hql).execute(conn)
}

#[post("/HibernateController06")]
pub async fn update_user_handler(
    query: web::Query<HashMap<String, String>>,
    data: web::Data<Mutex<SqliteConnection>>,
) -> HttpResponse {
    let id = match query.get("id") {
        Some(id) => id.clone(),
        None => return HttpResponse::BadRequest().finish(),
    };
    let mut conn = data.lock().unwrap();
    match update_user(&mut conn, &id) {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}
