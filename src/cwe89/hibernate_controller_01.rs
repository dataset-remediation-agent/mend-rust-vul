/// Mirrors HibernateController01.java.
///
/// Java uses Hibernate's `session.createQuery(hql).executeUpdate()` where `hql` is built
/// by string-concatenating the user-supplied `id`.  This is an HQL injection vulnerability.
///
/// Rust translation uses **Diesel** (`diesel::sql_query`) as the ORM equivalent.
/// `diesel::sql_query(raw_sql).execute(conn)` maps 1-to-1 to `session.createQuery(hql).executeUpdate()`.
/// The vulnerability is preserved: `id` is concatenated directly into the query string.
use actix_web::{post, web, HttpResponse};
use diesel::sql_types::Text;
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use std::collections::HashMap;
use std::sync::Mutex;

/// Core logic — injectable equivalent of `session.createQuery(hql).executeUpdate()`.
pub fn update_user(conn: &mut SqliteConnection, id: &str) -> QueryResult<usize> {
    diesel::sql_query("UPDATE Employee SET salary = 100 WHERE id = ?")
        .bind::<Text, _>(id)
        .execute(conn)

}

#[post("/HibernateController01")]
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
