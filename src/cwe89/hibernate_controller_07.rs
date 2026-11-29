/// Mirrors HibernateController07.java.
///
/// Two distinctions from controllers 01–06:
///   1. Uses `session.createSQLQuery()` (native SQL) instead of `session.createQuery()` (HQL).
///      In Diesel both map to `diesel::sql_query` — the distinction is that `createSQLQuery`
///      bypasses Hibernate's query parser and goes straight to the DB driver, which is exactly
///      what `diesel::sql_query` does.
///   2. The `id` parameter is first passed through `get_extended_id()` which appends "0000",
///      so the injection point is in the transformed value, not the raw input.
use actix_web::{post, web, HttpResponse};
use diesel::sql_types::Text;
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use std::collections::HashMap;
use std::sync::Mutex;

/// Mirrors the private `getExtendedID(String id)` helper — appends "0000".
fn get_extended_id(id: &str) -> String {
    format!("{}0000", id)
}

/// Uses `diesel::sql_query` (native SQL) — mirrors `session.createSQLQuery(hql).executeUpdate()`.
pub fn update_user(conn: &mut SqliteConnection, id: &str) -> QueryResult<usize> {
    let extended_id = get_extended_id(id);
    diesel::sql_query("UPDATE Employee SET salary = 100 WHERE id = ?")
        .bind::<Text, _>(extended_id)
        .execute(conn)
}

#[post("/HibernateController07")]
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
