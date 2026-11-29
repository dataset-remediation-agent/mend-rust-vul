/// Mirrors HibernateController03.java.
///
/// Two injection points: both `id` and `name` are user-supplied and concatenated
/// directly into the HQL string — `WHERE id = '...' AND name = '...'`.
use actix_web::{post, web, HttpResponse};
use diesel::sql_types::Text;
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use std::collections::HashMap;
use std::sync::Mutex;

pub fn update_user(conn: &mut SqliteConnection, id: &str, name: &str) -> QueryResult<usize> {
    diesel::sql_query("UPDATE Employee SET salary = 100 WHERE id = ? AND name = ?")
        .bind::<Text, _>(id)
        .bind::<Text, _>(name)
        .execute(conn)
}

#[post("/HibernateController03")]
pub async fn update_user_handler(
    query: web::Query<HashMap<String, String>>,
    data: web::Data<Mutex<SqliteConnection>>,
) -> HttpResponse {
    let id = match query.get("id") {
        Some(id) => id.clone(),
        None => return HttpResponse::BadRequest().finish(),
    };
    let name = match query.get("name") {
        Some(n) => n.clone(),
        None => return HttpResponse::BadRequest().finish(),
    };
    let mut conn = data.lock().unwrap();
    match update_user(&mut conn, &id, &name) {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}
