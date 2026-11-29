/// Mirrors HibernateController05.java.
///
/// The HQL string is built in two separate statements rather than a single `format!`:
///   let mut hql = "UPDATE Employee set salary = 100 WHERE id = '";
///   hql = hql + id + "'";
/// This mirrors the Java two-step string building:
///   String hql = "UPDATE Employee set salary = 100 WHERE id = '";
///   hql = hql + id + "'";
use actix_web::{post, web, HttpResponse};
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use std::collections::HashMap;
use std::sync::Mutex;

pub fn update_user(conn: &mut SqliteConnection, id: &str) -> QueryResult<usize> {
    // Mirrors the two-step Java string concatenation:
    let mut hql = String::from("UPDATE Employee SET salary = 100 WHERE id = '");
    hql = hql + id + "'";
    diesel::sql_query(hql).execute(conn)
}

#[post("/HibernateController05")]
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
