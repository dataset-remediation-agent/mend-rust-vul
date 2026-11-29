/// Mirrors HibernateController02.java.
///
/// Difference from 01: the query is created inline in a single chained expression —
/// `session.createQuery("... '" + id + "'").executeUpdate()` — rather than being
/// assigned to an intermediate variable first.
/// Translated to a single chained `diesel::sql_query(format!(...)).execute(conn)`.
use actix_web::{post, web, HttpResponse};
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use std::collections::HashMap;
use std::sync::Mutex;

pub fn update_user(conn: &mut SqliteConnection, id: &str) -> QueryResult<usize> {
    // Mirrors: session.createQuery("UPDATE Employee set salary = 100 WHERE id = '" + id + "'")
    //                 .executeUpdate();
    diesel::sql_query(format!(
        "UPDATE Employee SET salary = 100 WHERE id = '{}'",
        id
    ))
    .execute(conn)
}

#[post("/HibernateController02")]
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
