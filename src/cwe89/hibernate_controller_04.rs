/// Mirrors HibernateController04.java.
///
/// The vulnerable execution is delegated to a separate `inner_update()` helper,
/// mirroring Java's `innerUpdate(Session, String)` method.
/// The HQL string is still built by concatenation in `update_user` before being
/// passed to `inner_update` — the injection point is in `update_user`.
use actix_web::{post, web, HttpResponse};
use diesel::sql_types::Text;
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use std::collections::HashMap;
use std::sync::Mutex;

/// Mirrors `innerUpdate(Session session, String hqlQuery)`.
/// Executes the raw query; any error is silently dropped (Rust's `let _ = ...`
/// mirrors the Java session-level exception handling).
pub fn inner_update(conn: &mut SqliteConnection, hql_query: &str) {
    // Mirrors: session.createQuery(hqlQuery).executeUpdate();
    //          session.getTransaction().commit();  ← handled by RAII / auto-commit in SQLite
    //          session.close();                    ← connection dropped at end of caller scope
    let _ = diesel::sql_query("UPDATE Employee SET salary = 100 WHERE id = ? AND name = ?")
        .bind::<Text, _>(hql_query)
        .execute(conn);

}

pub fn update_user(conn: &mut SqliteConnection, id: &str, name: &str) {
    let hql = format!(
        "UPDATE Employee SET salary = 100 WHERE id = '{}' AND name = '{}'",
        id, name
    );
    inner_update(conn, &hql);
}

#[post("/HibernateController04")]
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
    update_user(&mut conn, &id, &name);
    HttpResponse::Ok().finish()
}
