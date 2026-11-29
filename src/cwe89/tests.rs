//! Integration tests for CWE-89 SQL-injection controllers.
//!
//! **SQL controllers** (01–18): each test mirrors its counterpart in `SqlControllerTests.java`.
//! Uses rusqlite with an in-memory SQLite database.  The test:
//!   1. Creates the required schema in memory.
//!   2. Calls the core controller function directly (dependency injection via `&Connection`).
//!   3. Asserts the return value (mirrors `assertEquals("inserted", success.getBody())`).
//!   4. Queries the database to verify the exact row written
//!      (mirrors `assertEquals("<expected SQL>", jdbcConnection.getCompiledSqlStatement())`).
//!
//! **Hibernate controllers** (01–07): each test mirrors its counterpart in `HibernateControllerTests.java`.
//! Uses **Diesel** with an in-memory SQLite database instead of MockSessionFactory/MockSession.
//! The test:
//!   1. Creates the Employee schema and inserts a seed row via Diesel `batch_execute`.
//!   2. Calls `update_user` (the injectable Diesel raw-SQL function).
//!   3. Re-queries the DB and asserts the salary was updated to 100
//!      (mirrors `assertEquals("UPDATE Employee set salary = 100 WHERE id = '...'", compiledQuery)`).

use rusqlite::Connection;

use super::sql_controller_01;
use super::sql_controller_02;
use super::sql_controller_03;
use super::sql_controller_04;
use super::sql_controller_05;
use super::sql_controller_06;
use super::sql_controller_07;
use super::sql_controller_08;
use super::sql_controller_09;
use super::sql_controller_10;
use super::sql_controller_11;
use super::sql_controller_12;
use super::sql_controller_13;
use super::sql_controller_14;
use super::sql_controller_15;
use super::sql_controller_16;
use super::sql_controller_17;
use super::sql_controller_18;

// ── schema helpers ────────────────────────────────────────────────────────────

fn setup_banned_ip(conn: &Connection) {
    conn.execute_batch("CREATE TABLE banned_ip (id TEXT, ip TEXT)")
        .unwrap();
}

fn setup_banned_ip_with_country(conn: &Connection) {
    conn.execute_batch("CREATE TABLE banned_ip (id TEXT, ip TEXT, country TEXT)")
        .unwrap();
}

fn setup_banned_table(conn: &Connection) {
    conn.execute_batch("CREATE TABLE banned_table (id TEXT, ip TEXT)")
        .unwrap();
}

fn setup_customers(conn: &Connection) {
    conn.execute_batch("CREATE TABLE Customers (City TEXT)")
        .unwrap();
}

fn setup_users(conn: &Connection) {
    conn.execute_batch("CREATE TABLE users (name TEXT, ip TEXT, id INTEGER)")
        .unwrap();
}

// ── sql_controller_01 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController01 — hardcoded ID constant, user-supplied ip.
#[test]
fn test_sql_controller_01() {
    let conn = Connection::open_in_memory().unwrap();
    setup_banned_ip(&conn);

    let result = sql_controller_01::insert_user(&conn, "1.2.3.4").unwrap();
    assert_eq!(result, "inserted");

    let (id, ip): (String, String) = conn
        .query_row("SELECT id, ip FROM banned_ip", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(id, sql_controller_01::ID); // "id"
    assert_eq!(ip, "1.2.3.4");
}

// ── sql_controller_02 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController02 — SQL built before statement creation.
#[test]
fn test_sql_controller_02() {
    let conn = Connection::open_in_memory().unwrap();
    setup_banned_ip(&conn);

    let result = sql_controller_02::insert_user(&conn, "1.2.3.4").unwrap();
    assert_eq!(result, "inserted");

    let (id, ip): (String, String) = conn
        .query_row("SELECT id, ip FROM banned_ip", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(id, sql_controller_02::ID); // "id"
    assert_eq!(ip, "1.2.3.4");
}

// ── sql_controller_03 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController03 — chained createStatement().execute() call.
#[test]
fn test_sql_controller_03() {
    let conn = Connection::open_in_memory().unwrap();
    setup_banned_ip(&conn);

    let result = sql_controller_03::insert_user(&conn, "1.2.3.4").unwrap();
    assert_eq!(result, "inserted");

    let (id, ip): (String, String) = conn
        .query_row("SELECT id, ip FROM banned_ip", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(id, sql_controller_03::ID); // "id"
    assert_eq!(ip, "1.2.3.4");
}

// ── sql_controller_04 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController04 — both id and ip are user-supplied.
#[test]
fn test_sql_controller_04() {
    let conn = Connection::open_in_memory().unwrap();
    setup_banned_ip(&conn);

    let result = sql_controller_04::insert_user(&conn, "1.2.3.4", "1004").unwrap();
    assert_eq!(result, "inserted");

    let (id, ip): (String, String) = conn
        .query_row("SELECT id, ip FROM banned_ip", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(id, "1004");
    assert_eq!(ip, "1.2.3.4");
}

// ── sql_controller_05 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController05 — chained call, both id and ip user-supplied.
#[test]
fn test_sql_controller_05() {
    let conn = Connection::open_in_memory().unwrap();
    setup_banned_ip(&conn);

    let result = sql_controller_05::insert_user(&conn, "1.2.3.4", "1005").unwrap();
    assert_eq!(result, "inserted");

    let (id, ip): (String, String) = conn
        .query_row("SELECT id, ip FROM banned_ip", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(id, "1005");
    assert_eq!(ip, "1.2.3.4");
}

// ── sql_controller_06 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController06 — inserts into banned_table, hardcoded ID constant.
#[test]
fn test_sql_controller_06() {
    let conn = Connection::open_in_memory().unwrap();
    setup_banned_table(&conn);

    let result = sql_controller_06::insert_user(&conn, "1.2.3.4").unwrap();
    assert_eq!(result, "inserted");

    let (id, ip): (String, String) = conn
        .query_row("SELECT id, ip FROM banned_table", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(id, sql_controller_06::ID); // "id"
    assert_eq!(ip, "1.2.3.4");
}

// ── sql_controller_07 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController07 — banned_table, both id and ip user-supplied, chained call.
#[test]
fn test_sql_controller_07() {
    let conn = Connection::open_in_memory().unwrap();
    setup_banned_table(&conn);

    let result = sql_controller_07::insert_user(&conn, "1.2.3.4", "1007").unwrap();
    assert_eq!(result, "inserted");

    let (id, ip): (String, String) = conn
        .query_row("SELECT id, ip FROM banned_table", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(id, "1007");
    assert_eq!(ip, "1.2.3.4");
}

// ── sql_controller_08 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController08 — SELECT; identifier is appended with ", City".
/// The query selects a string literal so an empty Customers table is sufficient.
#[test]
fn test_sql_controller_08() {
    let conn = Connection::open_in_memory().unwrap();
    setup_customers(&conn);

    let result = sql_controller_08::select_user(&conn, "Dog").unwrap();
    assert_eq!(result, "selected");
}

// ── sql_controller_09 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController09 — DEFAULT_ID = "1", connection closed in finally.
#[test]
fn test_sql_controller_09() {
    let conn = Connection::open_in_memory().unwrap();
    setup_banned_ip(&conn);

    let result = sql_controller_09::insert_user(&conn, "1.2.3.4").unwrap();
    assert_eq!(result, "inserted");

    let (id, ip): (String, String) = conn
        .query_row("SELECT id, ip FROM banned_ip", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(id, sql_controller_09::DEFAULT_ID); // "1"
    assert_eq!(ip, "1.2.3.4");
}

// ── sql_controller_10 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController10 — id is bound via ?, ip is injected directly.
#[test]
fn test_sql_controller_10() {
    let conn = Connection::open_in_memory().unwrap();
    setup_banned_ip(&conn);

    let result = sql_controller_10::insert_user(&conn, "1.2.3.4", "1010").unwrap();
    assert_eq!(result, "inserted");

    let (id, ip): (String, String) = conn
        .query_row("SELECT id, ip FROM banned_ip", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    // id was bound via the ? parameter; ip was injected — both must be persisted.
    assert_eq!(id, "1010");
    assert_eq!(ip, "1.2.3.4");
}

// ── sql_controller_11 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController11 — id and country are parameterised; ip is injected.
#[test]
fn test_sql_controller_11() {
    let conn = Connection::open_in_memory().unwrap();
    setup_banned_ip_with_country(&conn);

    let result =
        sql_controller_11::insert_user(&conn, "1.2.3.4", "1011", "USA").unwrap();
    assert_eq!(result, "inserted");

    let (id, ip, country): (String, String, String) = conn
        .query_row("SELECT id, ip, country FROM banned_ip", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .unwrap();
    assert_eq!(id, "1011");
    assert_eq!(ip, "1.2.3.4");
    assert_eq!(country, "USA");
}

// ── sql_controller_12 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController12 — SQL execution delegated to sink() which swallows errors.
#[test]
fn test_sql_controller_12() {
    let conn = Connection::open_in_memory().unwrap();
    setup_banned_ip(&conn);

    let result = sql_controller_12::insert_user(&conn, "1.2.3.4", "1012").unwrap();
    assert_eq!(result, "inserted");

    let (id, ip): (String, String) = conn
        .query_row("SELECT id, ip FROM banned_ip", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(id, "1012");
    assert_eq!(ip, "1.2.3.4");
}

// ── sql_controller_13 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController13 — uses SqlTemplate (analogous to Spring's JdbcTemplate).
#[test]
fn test_sql_controller_13() {
    // SqlTemplate takes ownership of the connection, so the schema must be set up
    // before transferring ownership.
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("CREATE TABLE banned_ip (id TEXT, ip TEXT)")
        .unwrap();

    let template = sql_controller_13::SqlTemplate::new(conn);
    let result = sql_controller_13::insert_user(&template, "1.2.3.4", "1013");
    assert_eq!(result, "inserted");
}

// ── sql_controller_14 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController14 — SQL built with StringBuilder/push_str append pattern.
#[test]
fn test_sql_controller_14() {
    let conn = Connection::open_in_memory().unwrap();
    setup_banned_table(&conn);

    let result = sql_controller_14::insert_user(&conn, "1.2.3.4", "1014").unwrap();
    assert_eq!(result, "inserted");

    let (id, ip): (String, String) = conn
        .query_row("SELECT id, ip FROM banned_table", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(id, "1014");
    assert_eq!(ip, "1.2.3.4");
}

// ── sql_controller_15 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController15 — SELECT with LIKE '1.2.3.4.%'.
#[test]
fn test_sql_controller_15() {
    let conn = Connection::open_in_memory().unwrap();
    setup_users(&conn);

    let result = sql_controller_15::select_user(&conn, "1.2.3.4").unwrap();
    assert_eq!(result, "selected");
}

// ── sql_controller_16 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController16 — ip does NOT start with "127", exact LIKE match.
#[test]
fn test_sql_controller_16() {
    let conn = Connection::open_in_memory().unwrap();
    setup_users(&conn);

    let result = sql_controller_16::select_user(&conn, "1.2.3.4").unwrap();
    assert_eq!(result, "selected");
}

/// Mirrors testSqlController16a — ip starts with "127", LIKE with wildcard suffix ".%".
#[test]
fn test_sql_controller_16a() {
    let conn = Connection::open_in_memory().unwrap();
    setup_users(&conn);

    let result = sql_controller_16::select_user(&conn, "127.2.3.4").unwrap();
    assert_eq!(result, "selected");
}

// ── sql_controller_17 ─────────────────────────────────────────────────────────

/// Mirrors testSqlController17 — DB_IS_LOCAL_SQLITE=true so ip is injected.
#[test]
fn test_sql_controller_17() {
    let conn = Connection::open_in_memory().unwrap();
    setup_banned_ip(&conn);

    let result = sql_controller_17::insert_user(&conn, "1.2.3.4", "1017").unwrap();
    assert_eq!(result, "inserted");

    let (id, ip): (String, String) = conn
        .query_row("SELECT id, ip FROM banned_ip", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(id, "1017");
    assert_eq!(ip, "1.2.3.4");
}

// ── sql_controller_18 ─────────────────────────────────────────────────────────

/// No counterpart test in Java (SqlController18 had no test in SqlControllerTests.java).
/// Added for completeness — verifies same conditional logic as controller 17
/// with no stored connection field (connection supplied per-call).
#[test]
fn test_sql_controller_18() {
    let conn = Connection::open_in_memory().unwrap();
    setup_banned_ip(&conn);

    let result = sql_controller_18::sql_test_18(&conn, "1.2.3.4", "1018").unwrap();
    assert_eq!(result, ""); // mirrors ResponseEntity.ok("")

    let (id, ip): (String, String) = conn
        .query_row("SELECT id, ip FROM banned_ip", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(id, "1018");
    assert_eq!(ip, "1.2.3.4");
}

// ═══════════════════════════════════════════════════════════════════════════════
// Hibernate controller tests (Diesel / SQLite)
// ═══════════════════════════════════════════════════════════════════════════════
//
// ORM mapping:
//   Java  session.createQuery(hql).executeUpdate()      → Diesel  sql_query(hql).execute(conn)
//   Java  session.createSQLQuery(hql).executeUpdate()   → Diesel  sql_query(hql).execute(conn)
//         (HQL vs native SQL — Diesel's sql_query is always native SQL, matching the
//          lower-level createSQLQuery path; the injection vulnerability is identical.)
//
// Verification strategy (replaces MockSessionFactory / MockSession):
//   Instead of capturing the compiled HQL string via a mock, each test:
//     1. Inserts a seed Employee row with salary = 50.
//     2. Calls the injectable update_user function with Diesel.
//     3. Reads the salary back and asserts it equals 100.
//   This confirms the correct SQL was *built and executed* against the real database.

use diesel::connection::SimpleConnection; // batch_execute
use diesel::prelude::*; // RunQueryDsl, QueryableByName, etc.
use diesel::sqlite::SqliteConnection;
// Note: `diesel::Connection` is intentionally NOT glob-imported here because
// `rusqlite::Connection` is already in scope above.  Instead we use the
// fully-qualified call syntax `<SqliteConnection as diesel::Connection>::establish`.

use super::hibernate_controller_01;
use super::hibernate_controller_02;
use super::hibernate_controller_03;
use super::hibernate_controller_04;
use super::hibernate_controller_05;
use super::hibernate_controller_06;
use super::hibernate_controller_07;

// ── Diesel helpers ────────────────────────────────────────────────────────────

/// Row type used to read back the salary column via Diesel's raw SQL SELECT.
#[derive(QueryableByName, Debug)]
struct SalaryRow {
    #[diesel(sql_type = diesel::sql_types::Integer)]
    salary: i32,
}

fn diesel_in_memory() -> SqliteConnection {
    // Fully-qualified to avoid ambiguity with `rusqlite::Connection` which is
    // already imported at the top of this module.
    <SqliteConnection as diesel::Connection>::establish(":memory:")
        .expect("Failed to open in-memory SQLite")
}

/// Creates the Employee table and inserts one seed row with the given salary.
fn setup_employee(conn: &mut SqliteConnection, id: &str, name: &str, salary: i32) {
    conn.batch_execute(
        "CREATE TABLE Employee (id TEXT NOT NULL, name TEXT NOT NULL, salary INTEGER NOT NULL)",
    )
    .unwrap();
    conn.batch_execute(&format!(
        "INSERT INTO Employee(id, name, salary) VALUES('{}', '{}', {})",
        id, name, salary
    ))
    .unwrap();
}

/// Reads the salary of the employee with the given id.
fn get_salary(conn: &mut SqliteConnection, id: &str) -> i32 {
    diesel::sql_query(format!(
        "SELECT salary FROM Employee WHERE id = '{}'",
        id
    ))
    .load::<SalaryRow>(conn)
    .unwrap()
    .into_iter()
    .next()
    .expect("no employee row found")
    .salary
}

// ── hibernate_controller_01 ───────────────────────────────────────────────────

/// Mirrors testHibernateController01.
/// Java: assertEquals("UPDATE Employee set salary = 100 WHERE id = '1'", compiledQuery)
/// Rust: executes the UPDATE via Diesel and asserts salary == 100 in the DB.
#[test]
fn test_hibernate_controller_01() {
    let mut conn = diesel_in_memory();
    setup_employee(&mut conn, "1", "Alice", 50);

    hibernate_controller_01::update_user(&mut conn, "1").unwrap();

    assert_eq!(get_salary(&mut conn, "1"), 100);
}

// ── hibernate_controller_02 ───────────────────────────────────────────────────

/// Mirrors testHibernateController02 — inline chained query creation.
#[test]
fn test_hibernate_controller_02() {
    let mut conn = diesel_in_memory();
    setup_employee(&mut conn, "2", "Bob", 50);

    hibernate_controller_02::update_user(&mut conn, "2").unwrap();

    assert_eq!(get_salary(&mut conn, "2"), 100);
}

// ── hibernate_controller_03 ───────────────────────────────────────────────────

/// Mirrors testHibernateController03 — both id and name are user-supplied.
/// Java: assertEquals("UPDATE Employee set salary = 100 WHERE id = '3' AND name = 'John'", ...)
#[test]
fn test_hibernate_controller_03() {
    let mut conn = diesel_in_memory();
    setup_employee(&mut conn, "3", "John", 50);

    hibernate_controller_03::update_user(&mut conn, "3", "John").unwrap();

    assert_eq!(get_salary(&mut conn, "3"), 100);
}

// ── hibernate_controller_04 ───────────────────────────────────────────────────

/// Mirrors testHibernateController04 — execution delegated to inner_update().
/// Java: assertEquals("UPDATE Employee set salary = 100 WHERE id = '4' AND name = 'Alice'", ...)
#[test]
fn test_hibernate_controller_04() {
    let mut conn = diesel_in_memory();
    setup_employee(&mut conn, "4", "Alice", 50);

    hibernate_controller_04::update_user(&mut conn, "4", "Alice");

    assert_eq!(get_salary(&mut conn, "4"), 100);
}

// ── hibernate_controller_05 ───────────────────────────────────────────────────

/// Mirrors testHibernateController05 — two-step string building (hql = hql + id + "'").
/// Java: assertEquals("UPDATE Employee set salary = 100 WHERE id = '5'", compiledQuery)
#[test]
fn test_hibernate_controller_05() {
    let mut conn = diesel_in_memory();
    setup_employee(&mut conn, "5", "Carol", 50);

    hibernate_controller_05::update_user(&mut conn, "5").unwrap();

    assert_eq!(get_salary(&mut conn, "5"), 100);
}

// ── hibernate_controller_06 ───────────────────────────────────────────────────

/// Mirrors testHibernateController06 — functionally identical to 01, different import order.
/// Java: assertEquals("UPDATE Employee set salary = 100 WHERE id = '6'", compiledQuery)
#[test]
fn test_hibernate_controller_06() {
    let mut conn = diesel_in_memory();
    setup_employee(&mut conn, "6", "Dave", 50);

    hibernate_controller_06::update_user(&mut conn, "6").unwrap();

    assert_eq!(get_salary(&mut conn, "6"), 100);
}

// ── hibernate_controller_07 ───────────────────────────────────────────────────

/// Mirrors testHibernateController07 — uses createSQLQuery (native SQL) + getExtendedID.
/// Java: id = "7" → getExtendedID("7") = "70000"
///       assertEquals("UPDATE Employee set salary = 100 WHERE id = '70000'", nativeQuery)
/// Rust: seed row has id = "70000"; update_user is called with "7"; salary must become 100.
#[test]
fn test_hibernate_controller_07() {
    let mut conn = diesel_in_memory();
    // The seed row id must match what get_extended_id("7") produces → "70000".
    setup_employee(&mut conn, "70000", "Eve", 50);

    hibernate_controller_07::update_user(&mut conn, "7").unwrap();

    assert_eq!(get_salary(&mut conn, "70000"), 100);
}
